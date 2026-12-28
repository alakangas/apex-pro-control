//! Host-side spatial lighting. No input collection or device access.
use crate::{
    Colors, layout,
    studio::{PALETTES, mix},
};
mod composition;
pub use composition::*;
use sha2::{Digest, Sha256};
#[derive(Default)]
pub struct Library {
    pub entries: Vec<Recipe>,
    pub id: [u8; 16],
}
pub struct Recipe {
    pub name: String,
    zones: Vec<Zone>,
    groups: Vec<(usize, usize)>,
}
struct Zone {
    id: usize,
    color: u32,
    kind: u8,
    alpha: u8,
    tracks: Vec<Track>,
}
struct Track {
    group: usize,
    period: u16,
    wave: i16,
    distance: u16,
    stops: Vec<(u8, u32)>,
}
fn blend(a: u32, b: u32, w: u32) -> u32 {
    let mut c = 0;
    for s in [0, 8, 16] {
        let x = ((a >> s) & 255) as i32;
        let y = ((b >> s) & 255) as i32;
        c |= ((x + (y - x) * w as i32 / 255) as u32) << s;
    }
    c
}
fn take<const N: usize>(b: &mut &[u8]) -> Option<[u8; N]> {
    b.split_off(..N)?.try_into().ok()
}
fn byte(b: &mut &[u8]) -> Option<u8> {
    Some(take::<1>(b)?[0])
}
fn color(b: &mut &[u8]) -> Option<u32> {
    let [r, g, v] = take(b)?;
    Some(u32::from_be_bytes([0, r, g, v]))
}
impl Library {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > 1024 * 1024 {
            return None;
        }
        let mut b = bytes.strip_prefix(b"APCRGB01")?;
        let [count, n] = take(&mut b)?;
        if !(1..=64).contains(&count) || !(1..=106).contains(&n) {
            return None;
        }
        let mut entries = Vec::new();
        for _ in 0..count {
            let len = byte(&mut b)? as usize;
            if !(1..=48).contains(&len) {
                return None;
            }
            let name = std::str::from_utf8(b.split_off(..len)?).ok()?;
            if !name.bytes().all(|c| (32..127).contains(&c)) {
                return None;
            }
            let mut zones = Vec::new();
            let mut seen = [false; 256];
            for _ in 0..n {
                let id = byte(&mut b)? as usize;
                if std::mem::replace(&mut seen[id], true) {
                    return None;
                }
                let color0 = color(&mut b)?;
                let kind = byte(&mut b)?;
                if kind > 4 {
                    return None;
                }
                let mut tracks = Vec::new();
                let mut alpha = 255;
                if (1..=3).contains(&kind) {
                    alpha = byte(&mut b)?;
                    for _ in 0..kind {
                        let period = u16::from_le_bytes(take(&mut b)?);
                        let wave = i16::from_le_bytes(take(&mut b)?);
                        let distance = u16::from_le_bytes(take(&mut b)?);
                        let size = byte(&mut b)?;
                        if !(1..=64).contains(&size) {
                            return None;
                        }
                        let mut stops = Vec::new();
                        for _ in 0..size {
                            stops.push((byte(&mut b)?, color(&mut b)?));
                        }
                        if stops[0].0 != 0 || !stops.is_sorted_by_key(|s| s.0) {
                            return None;
                        }
                        tracks.push(Track {
                            group: 0,
                            period,
                            wave,
                            distance,
                            stops,
                        });
                    }
                }
                zones.push(Zone {
                    id,
                    color: color0,
                    kind,
                    alpha,
                    tracks,
                });
            }
            let mut groups: Vec<(usize, usize)> = Vec::new();
            for z in 0..zones.len() {
                for k in 0..zones[z].tracks.len() {
                    let a = &zones[z].tracks[k];
                    let id = groups
                        .iter()
                        .position(|&(i, j)| {
                            let r = &zones[i].tracks[j];
                            j == k && r.wave == a.wave && r.period == a.period && r.stops == a.stops
                        })
                        .unwrap_or_else(|| {
                            groups.push((z, k));
                            groups.len() - 1
                        });
                    zones[z].tracks[k].group = id;
                }
            }
            entries.push(Recipe {
                groups,
                name: name.into(),
                zones,
            });
        }
        if !b.is_empty() {
            return None;
        }
        Some(Self {
            entries,
            id: Sha256::digest(bytes)[..16].try_into().ok()?,
        })
    }
}
impl Track {
    fn at(&self, time: u64, scale: u8, reverse: bool, edit: Option<&Edit>) -> u32 {
        let (period, wave, stops) = match edit {
            Some(e) => (e.period, e.wave, &e.stops[..e.len as usize]),
            None => (self.period, self.wave, self.stops.as_slice()),
        };
        let phase = phase_at(time, scale, reverse, period, wave, self.distance.into());
        ramp(stops, phase, 0)
    }
}
fn phase_at(time: u64, scale: u8, reverse: bool, period: u16, wave: i16, distance: i32) -> u32 {
    let t = if period == 0 {
        0
    } else {
        (time as u32 as f64 * (65536. / period as f64)) as i64
    };
    let k = if wave == 0 {
        0
    } else {
        134217728 / wave as i64
    };
    let space = k * distance as i64 * 100 / scale.max(1) as i64;
    ((if reverse { -t } else { t }) << 16).wrapping_sub(space) as u32 >> 16
}
fn ramp(stops: &[(u8, u32)], phase: u32, curve: u8) -> u32 {
    let (mut pos, mut c) = stops[0];
    for &(next, v) in &stops[1..] {
        if phase < (next as u32) * 256 {
            let step = phase - pos as u32 * 256;
            let width = (next - pos) as u32;
            return if curve == 0 {
                blend(c, v, step / width)
            } else {
                interpolate(c, v, step as f32 / (width * 256) as f32, curve)
            };
        }
        pos = next;
        c = v;
    }
    c
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edit {
    pub recipe: u8,
    pub group: u16,
    pub period: u16,
    pub wave: i16,
    pub len: u8,
    pub stops: [(u8, u32); 24],
}
pub type Edits = [Edit; 16];
pub const EMPTY_EDITS: Edits = [Edit {
    recipe: 0,
    group: 0,
    period: 0,
    wave: 0,
    len: 0,
    stops: [(0, 0); 24],
}; 16];
impl Recipe {
    pub fn group_count(&self) -> usize {
        self.groups.len()
    }
    pub fn template(&self, recipe: u8, group: usize) -> Option<(usize, Edit)> {
        let &(z, k) = self.groups.get(group)?;
        let tr = &self.zones[z].tracks[k];
        if tr.stops.len() > 24 {
            return None;
        }
        let mut edit = Edit {
            recipe,
            group: group as u16,
            period: tr.period,
            wave: tr.wave,
            len: tr.stops.len() as u8,
            ..Edit::default()
        };
        edit.stops[..tr.stops.len()].copy_from_slice(&tr.stops);
        Some((k, edit))
    }
    fn render(&self, time: u64, settings: &Scene, recipe: u8, frame: &mut Colors) {
        for z in &self.zones {
            let sample = |i: usize| {
                let tr = &z.tracks[i];
                let edit = settings
                    .edits
                    .iter()
                    .find(|e| e.recipe == recipe && e.group as usize == tr.group);
                tr.at(time, settings.scale, settings.reverse, edit)
            };
            let mut c = z.color;
            if !z.tracks.is_empty() {
                let mut fg = sample(0);
                let mut opacity = 255;
                if z.kind >= 2 {
                    let m = sample(1);
                    opacity = m >> 16;
                    let light = (m >> 8) & 255;
                    if z.kind == 3 {
                        fg = blend(sample(2), fg, opacity);
                        opacity = 255;
                    }
                    if light != 255 {
                        fg = ((((fg & 0xff00ff) * light) >> 8) & 0xff00ff)
                            | ((((fg & 0xff00) * light) >> 8) & 0xff00);
                    }
                }
                c = blend(c, fg, z.alpha as u32 * opacity / 255);
            }
            frame[z.id] = c;
        }
    }
}

pub const MODES: [&str; 7] = [
    "Normal",
    "Add",
    "Screen",
    "Multiply",
    "Lighten",
    "Darken",
    "Difference",
];
pub(crate) fn composite(base: u32, colour: u32, mode: u8) -> u32 {
    if mode == 0 {
        return colour;
    }
    [0, 8, 16].into_iter().fold(0, |out, shift: u32| {
        let a = (base >> shift) & 255;
        let b = (colour >> shift) & 255;
        let c = match mode {
            1 => (a + b).min(255),
            2 => 255 - (255 - a) * (255 - b) / 255,
            3 => a * b / 255,
            4 => a.max(b),
            5 => a.min(b),
            6 => a.abs_diff(b),
            _ => b,
        };
        out | (c << shift)
    })
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scene {
    pub edits: Edits,
    pub library: [u8; 16],
    pub base: u8,
    pub idle: u8,
    pub timeout: u8,
    pub speed: u8,
    pub scale: u8,
    pub reverse: bool,
    pub triggers: [bool; 256],
    pub edge: u8,
    pub kind: u8,
    pub tint: u32,
    pub end_tint: u32,
    pub colour_mode: u8,
    pub direction: u8,
    pub width: u8,
    pub blend: u8,
    pub composite: u8,
    pub duration_ms: u16,
    pub delay_ms: u16,
    pub curve: Option<i8>,
    pub repeat: u8,
    pub strength: u8,
    pub radius: u8,
    pub mask: [[bool; 256]; 3],
    pub stops: [u32; 5],
    pub points: [u8; 5],
    pub shape: u8,
    pub origin: u8,
    pub opacity: u8,
}
pub const DEFAULT: Scene = Scene {
    edits: EMPTY_EDITS,
    library: [0; 16],
    base: 0,
    idle: 0,
    timeout: 30,
    speed: 100,
    scale: 100,
    reverse: false,
    triggers: [true; 256],
    edge: 0,
    kind: 0,
    tint: 0xffffff,
    end_tint: 0x8562ff,
    colour_mode: 0,
    direction: 0,
    width: 4,
    blend: 0,
    composite: 0,
    duration_ms: 800,
    delay_ms: 0,
    curve: None,
    repeat: 1,
    strength: 100,
    radius: 12,
    mask: [[true; 256]; 3],
    stops: [0x3423ba, 0x378dfb, 0x3cebc0, 0x973ee8, 0x3423ba],
    points: [0, 25, 50, 75, 100],
    shape: 0,
    origin: 4,
    opacity: 100,
};
pub const BUILTINS: [&str; 9] = [
    "Painted layers",
    "Lights off",
    "Borealis",
    "Embers",
    "Lagoon",
    "Dusk",
    "Bloom",
    "Activity",
    "Custom gradient",
];
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    release: bool,
    pub at: u64,
    pub id: usize,
}
#[derive(Default, Clone)]
pub struct Events {
    pub hits: Vec<Hit>,
    pub last: u64,
    pub idle: bool,
}
impl Events {
    pub fn hit(&mut self, at: u64, id: usize) {
        self.event(at, id, false);
    }
    pub fn event(&mut self, at: u64, id: usize, release: bool) {
        if id >= 256 {
            return;
        }
        self.last = at;
        self.idle = false;
        self.hits.retain(|e| at.saturating_sub(e.at) < 15000);
        if self.hits.len() >= 64 {
            self.hits.remove(0);
        }
        self.hits.push(Hit { at, id, release });
    }
}
impl Scene {
    /// Negative values drop quickly. Positive values hold brightness longer.
    pub fn envelope(&self, t: f32) -> f32 {
        let t = t.clamp(0., 1.);
        match self.curve {
            None if matches!(self.kind, 2 | 3) => 1. - t * t,
            None | Some(0) => 1. - t,
            Some(value) => {
                let k = 99. * (value as f32 / 100.).powi(2);
                if value < 0 {
                    1. - (k * t).ln_1p() / k.ln_1p()
                } else {
                    (k * (1. - t)).ln_1p() / k.ln_1p()
                }
            }
        }
    }
    pub fn encode_edits(&self, b: &mut Vec<u8>) {
        for e in self.edits {
            b.push(e.recipe);
            b.extend(e.group.to_le_bytes());
            b.extend(e.period.to_le_bytes());
            b.extend(e.wave.to_le_bytes());
            b.push(e.len);
            for (p, c) in e.stops.iter().take(e.len as usize) {
                b.push(*p);
                b.extend(c.to_be_bytes());
            }
        }
    }
    pub fn decode_edits(&mut self, b: &mut &[u8]) -> Option<()> {
        for e in &mut self.edits {
            e.recipe = byte(b)?;
            e.group = u16::from_le_bytes(take(b)?);
            e.period = u16::from_le_bytes(take(b)?);
            e.wave = i16::from_le_bytes(take(b)?);
            e.len = byte(b)?;
            if e.len > 24
                || e.recipe != 0 && (!(9..=72).contains(&e.recipe) || e.len == 0)
                || e.recipe == 0 && e.len != 0
            {
                return None;
            }
            let stops = &mut e.stops[..e.len as usize];
            for v in stops.iter_mut() {
                *v = (byte(b)?, u32::from_be_bytes(take(b)?));
                if v.1 > 0xffffff {
                    return None;
                }
            }
            if !stops.is_sorted_by_key(|s| s.0) || e.stops[0].0 != 0 {
                return None;
            }
        }
        Some(())
    }
    pub fn compatible(&self, lib: &Library) -> bool {
        for e in self.edits.iter().filter(|e| e.recipe != 0) {
            if lib.id != self.library
                || lib
                    .entries
                    .get(e.recipe as usize - 9)
                    .and_then(|r| r.template(e.recipe, e.group as usize))
                    .is_none()
            {
                return false;
            }
        }
        let id = [self.base, self.idle]
            .into_iter()
            .filter(|&v| v != LOCAL)
            .max()
            .unwrap_or(0) as usize;
        id < BUILTINS.len() || (self.library == lib.id && id - BUILTINS.len() < lib.entries.len())
    }
    pub fn animated(&self) -> bool {
        self.base != 0 || self.idle != 0 || self.kind != 0
    }
    pub fn encode(self, b: &mut Vec<u8>) {
        b.extend(self.library);
        b.extend([
            self.base,
            self.idle,
            self.timeout,
            self.speed,
            self.scale,
            self.reverse as u8,
            self.kind,
            (self.duration_ms / 100).clamp(1, 30) as u8,
            self.repeat,
            self.strength,
            self.radius,
        ]);
        b.extend(self.tint.to_be_bytes());
        for c in self.stops {
            b.extend(c.to_be_bytes())
        }
        b.extend(self.points);
        b.extend([self.shape, self.origin, self.opacity]);
        for panel in self.mask {
            for group in panel.as_chunks::<8>().0 {
                b.push(
                    group
                        .iter()
                        .enumerate()
                        .fold(0, |v, (i, on)| v | ((*on as u8) << i)),
                )
            }
        }
    }
    pub fn decode(b: &mut &[u8]) -> Option<Self> {
        let library = take(b)?;
        let [
            base,
            idle,
            timeout,
            speed,
            scale,
            rev,
            kind,
            duration,
            repeat,
            strength,
            radius,
        ] = take(b)?;
        let tint = u32::from_be_bytes(take(b)?);
        if base > LOCAL
            || idle > LOCAL
            || rev > 1
            || kind > 4
            || tint > 0xffffff
            || strength > 100
            || timeout == 0
            || speed == 0
            || scale == 0
            || !(1..=30).contains(&duration)
            || !(1..=4).contains(&repeat)
            || radius == 0
        {
            return None;
        }
        let mut stops = [0; 5];
        for c in &mut stops {
            *c = u32::from_be_bytes(take(b)?);
            if *c > 0xffffff {
                return None;
            }
        }
        let points = take::<5>(b)?;
        let [shape, origin, opacity] = take(b)?;
        // Legacy media-button origins follow the nearest key on the Nordic map.
        let origin = if origin == 251 { 86 } else { origin };
        if points[0] != 0
            || points[4] != 100
            || points.windows(2).any(|p| p[0] >= p[1])
            || shape > 5
            || opacity > 100
            || !layout().iter().any(|k| k.id == origin as usize)
        {
            return None;
        }
        let mut mask = [[false; 256]; 3];
        for panel in &mut mask {
            let bits = take::<32>(b)?;
            *panel = std::array::from_fn(|i| bits[i / 8] & (1 << (i % 8)) != 0);
        }
        Some(Self {
            edits: EMPTY_EDITS,
            library,
            base,
            idle,
            timeout,
            speed,
            scale,
            reverse: rev == 1,
            kind,
            tint,
            duration_ms: duration as u16 * 100,
            repeat,
            strength,
            radius,
            mask,
            stops,
            points,
            shape,
            origin,
            opacity,
            ..DEFAULT
        })
    }
    pub fn sample(&self, p: f32) -> u32 {
        for i in 1..5 {
            if p <= self.points[i] as f32 {
                return mix(
                    self.stops[i - 1],
                    self.stops[i],
                    (p - self.points[i - 1] as f32) / (self.points[i] - self.points[i - 1]) as f32,
                );
            }
        }
        self.stops[4]
    }
    pub fn render(&self, lib: &Library, events: &Events, ms: u64, frame: &mut Colors) {
        self.render_parts(lib, events, ms, frame, &[None, None])
    }
    pub fn render_parts(
        &self,
        lib: &Library,
        events: &Events,
        ms: u64,
        frame: &mut Colors,
        parts: &[Option<std::sync::Arc<Composition>>; 2],
    ) {
        if !self.animated() {
            return;
        }
        let idle = self.idle != 0
            && (events.idle || ms.saturating_sub(events.last) >= self.timeout as u64 * 1000);
        let index = if idle { self.idle } else { self.base };
        let time = ms * self.speed as u64 / 100;
        let mut bg = *frame;
        let keys = layout();
        let activity = index == 7
            || index >= 9
                && lib
                    .entries
                    .get((index - 9) as usize)
                    .is_some_and(|r| r.zones.iter().any(|z| z.kind == 4));
        if index == LOCAL {
            if let Some(c) = &parts[idle as usize] {
                c.render(time, self, &mut bg);
            }
        } else if index == 1 {
            bg.fill(0)
        } else if (2..=6).contains(&index) {
            let stops = PALETTES[index as usize - 1].1;
            for k in &keys {
                let phase = (time % 6000) as f32 / 6000.;
                let x = (k.x * 2 + k.width) as f32 / 184. * 100. / self.scale.max(1) as f32;
                let f = (x + if self.reverse { phase } else { -phase }).rem_euclid(1.) * 7.;
                let i = f as usize % 7;
                bg[k.id] = mix(stops[i], stops[(i + 1) % 7], f - i as f32);
            }
        } else if index == 8 {
            if let Some(o) = keys.iter().find(|k| k.id == self.origin as usize) {
                for k in &keys {
                    let x = ((k.x - o.x) * 2 + k.width - o.width) as f32 / 8.;
                    let y = ((k.y - o.y) * 2 + k.height - o.height) as f32 / 2.;
                    let d = match self.shape {
                        0 => x / 22.,
                        1 => y / 6.,
                        2 => x.hypot(y) / 12.,
                        3 => (x / 22. + y / 6.) * 0.5,
                        4 => y.atan2(x) / std::f32::consts::TAU,
                        _ => x.abs() / 11.,
                    };
                    let phase = (time % 6000) as f32 / 6000.;
                    let p = (d * 100. / self.scale.max(1) as f32
                        + if self.reverse { phase } else { -phase })
                    .rem_euclid(1.);
                    bg[k.id] = self.sample(p * 100.);
                }
            }
        } else if index >= 9
            && let Some(recipe) = lib.entries.get((index - 9) as usize)
        {
            recipe.render(time, self, index, &mut bg);
        }
        if activity {
            bg.fill(0x101833)
        }
        for k in &keys {
            if self.mask[if idle { 2 } else { 0 }][k.id] {
                let base = frame[k.id];
                let colour = if index == 0 {
                    base
                } else {
                    composite(base, bg[k.id], self.composite)
                };
                frame[k.id] = mix(base, colour, self.opacity as f32 / 100.)
            }
        }
        if idle || (!activity && self.kind == 0) {
            return;
        }
        let duration = self.duration_ms.max(1) as u64;
        for e in &events.hits {
            let Some(age) = ms.checked_sub(e.at) else {
                continue;
            };
            if e.id >= 256 {
                continue;
            }
            if activity && !e.release && age < 1500 && self.mask[0][e.id] {
                frame[e.id] = mix(frame[e.id], 0xff642f, 1. - age as f32 / 1500.);
            }
            let Some(age) = age.checked_sub(self.delay_ms as u64) else {
                continue;
            };
            if !self.triggers[e.id]
                || (self.edge < 2 && e.release != (self.edge == 1))
                || self.kind == 0
                || age >= duration * self.repeat as u64
            {
                continue;
            }
            let Some(origin) = keys.iter().find(|k| k.id == e.id) else {
                continue;
            };
            let t = (age % duration) as f32 / duration as f32;
            let envelope = self.envelope(t);
            let tint = match self.colour_mode {
                1 => mix(self.tint, self.end_tint, t),
                2 => self.sample(t * 100.),
                _ => self.tint,
            };
            let width = self.width.max(1) as f32 * 0.5;
            for k in &keys {
                if !self.mask[1][k.id] {
                    continue;
                }
                let x = ((k.x - origin.x) * 2 + k.width - origin.width) as f32 / 8.;
                let y = ((k.y - origin.y) * 2 + k.height - origin.height) as f32 / 2.;
                let power = match self.kind {
                    1 if k.id == e.id => envelope,
                    2 | 3 => {
                        let distance = match (self.kind, self.direction) {
                            (3, _) => x.hypot(y),
                            (_, 0) if k.y == origin.y => x.abs(),
                            (_, 1) if x.abs() < 0.6 => y.abs(),
                            (_, 2) => x.abs(),
                            (_, 3) => y.abs(),
                            _ => continue,
                        };
                        (1. - (distance - t * self.radius as f32).abs() / width).max(0.) * envelope
                    }
                    4 => envelope,
                    _ => 0.,
                };
                if power > 0. {
                    let base = frame[k.id];
                    let colour = composite(base, tint, self.blend);
                    frame[k.id] = mix(base, colour, power * self.strength as f32 / 100.)
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn line_direction_blend_and_colour_progression() {
        let mut a = Scene {
            kind: 2,
            radius: 2,
            width: 4,
            colour_mode: 1,
            tint: 0xff0000,
            end_tint: 0x0000ff,
            ..DEFAULT
        };
        let mut events = Events::default();
        events.hit(0, 4);
        let draw = |a: Scene| {
            let mut f = [0x002000; 256];
            a.render(&Library::default(), &events, 400, &mut f);
            f
        };
        let row = draw(a);
        assert_ne!(row[22], 0x002000);
        assert_eq!(row[20], 0x002000);
        a.direction = 1;
        a.blend = 1;
        let column = draw(a);
        assert_eq!(column[22], 0x002000);
        assert_ne!(column[20], 0x002000);
        assert_eq!(column[20] & 0xff00, 0x2000);
        assert!((column[20] & 255) > 0 && column[20] >> 16 > 0);
        a.colour_mode = 2;
        a.blend = 2;
        assert_ne!(draw(a), column);
    }
    #[test]
    fn independent_masks_and_idle() {
        let mut s = Scene {
            base: 1,
            idle: 1,
            kind: 4,
            ..DEFAULT
        };
        for m in &mut s.mask {
            m.fill(false)
        }
        s.mask[0][4] = true;
        s.mask[1][7] = true;
        s.mask[2][8] = true;
        let mut events = Events::default();
        events.hit(12, 4);
        let mut frame = [123; 256];
        s.render(&Library::default(), &events, 12, &mut frame);
        assert_eq!([frame[4], frame[7], frame[8]], [0, 0xffffff, 123]);
        let mut frame = [123; 256];
        s.render(&Library::default(), &events, 30012, &mut frame);
        assert_eq!([frame[4], frame[7], frame[8]], [123, 123, 0]);
        for i in 0..100 {
            events.hit(31000 + i, 4)
        }
        assert_eq!(events.hits.len(), 64);
    }
    #[test]
    fn library_bounds() {
        let mut data = b"APCRGB01".to_vec();
        data.extend([1, 1, 1, b'A', 4, 0, 0, 0, 0]);
        let lib = Library::parse(&data).unwrap();
        for n in 0..data.len() {
            assert!(Library::parse(&data[..n]).is_none());
        }
        let mut s = Scene { base: 8, ..DEFAULT };
        assert!(s.compatible(&Library::default()));
        s.base = 9;
        assert!(!s.compatible(&lib));
        s.library = lib.id;
        assert!(s.compatible(&lib));
        s.idle = 10;
        assert!(!s.compatible(&lib));
    }
    #[test]
    fn decay() {
        let mut s = Scene { kind: 1, ..DEFAULT };
        let mut e = Events::default();
        e.hit(10, 4);
        let draw = |s: Scene, t| {
            let mut f = [0; 256];
            s.render(&Library::default(), &e, t, &mut f);
            f
        };
        assert_eq!(draw(s, 10)[4], 0xffffff);
        assert_eq!(draw(s, 810)[4], 0);
        s.kind = 3;
        assert_ne!(draw(s, 80)[22], 0);
        s.mask[1][22] = false;
        assert_eq!(draw(s, 80)[22], 0);
    }
    #[test]
    #[ignore = "local scene reference files"]
    fn scene_reference() {
        let bytes = std::fs::read("target/Scenes.apexrgb").unwrap();
        let lib = Library::parse(&bytes).unwrap();
        assert_eq!(lib.entries.len(), 27);
        let s = Scene {
            base: 35,
            idle: 9,
            library: lib.id,
            ..DEFAULT
        };
        assert!(s.compatible(&lib));
        let mut out: Vec<u8> = vec![];
        for r in lib.entries {
            for t in [0, 137, 721, 2354, 9876] {
                let mut f = [0; 256];
                r.render(t, &DEFAULT, 9, &mut f);
                for z in &r.zones {
                    out.extend(&f[z.id].to_be_bytes()[1..]);
                }
            }
        }
        let reference = std::fs::read("target/oracle.bin").unwrap();
        assert_eq!(out.len(), reference.len());
        assert_eq!(
            out.iter().zip(reference).filter(|(a, b)| **a != *b).count(),
            0
        );
    }
}

#[test]
fn reaction_envelope_delay_and_repeat() {
    let mut scene = Scene {
        kind: 1,
        duration_ms: 35,
        delay_ms: 13,
        repeat: 2,
        tint: 0xffffff,
        ..DEFAULT
    };
    let mut events = Events::default();
    events.hit(0, 4);
    for (time, lit) in [
        (12, false),
        (13, true),
        (47, true),
        (48, true),
        (82, true),
        (83, false),
    ] {
        let mut frame = [0; 256];
        scene.render(&Library::default(), &events, time, &mut frame);
        assert_eq!(frame[4] != 0, lit);
    }
    for i in -100..=100 {
        scene.curve = Some(i);
        assert_eq!(scene.envelope(0.), 1.);
        assert_eq!(scene.envelope(1.), 0.);
        assert!(
            (0..100)
                .all(|n| scene.envelope(n as f32 / 100.) >= scene.envelope((n + 1) as f32 / 100.))
        );
        assert_eq!(scene.envelope(0.5).partial_cmp(&0.5), Some(i.cmp(&0)));
    }
}
