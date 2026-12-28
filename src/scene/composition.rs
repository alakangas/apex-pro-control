//! A composition owns its gradients, clocks and sparse keyboard coordinates.
use super::*;
pub const LOCAL: u8 = 73;
pub const MAX_PARTS: usize = 318;
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub role: u8,
    pub period: u16,
    pub wave: i16,
    pub stops: Vec<(u8, u32)>,
    pub keys: Vec<(u8, i32)>,
    pub path: bool,
    pub curve: u8,
    pub offset: u16,
}
pub const CURVES: [&str; 6] = [
    "RGB",
    "Smooth",
    "Hold",
    "Linear light",
    "Hue clockwise",
    "Hue counterclockwise",
];
pub(super) fn interpolate(a: u32, b: u32, t: f32, mode: u8) -> u32 {
    match mode {
        1 => mix(a, b, t * t * (3. - 2. * t)),
        2 => a,
        3 => {
            let linear = |x: f32| {
                if x <= 0.04045 {
                    x / 12.92
                } else {
                    ((x + 0.055) / 1.055).powf(2.4)
                }
            };
            let encode = |x: f32| {
                if x <= 0.0031308 {
                    x * 12.92
                } else {
                    1.055 * x.powf(1. / 2.4) - 0.055
                }
            };
            let mut c = 0;
            for shift in [0u32, 8, 16] {
                let component = |x: u32| linear(((x >> shift) & 255) as f32 / 255.);
                let f = component(a) * (1. - t) + component(b) * t;
                c |= ((encode(f) * 255.).round().clamp(0., 255.) as u32) << shift;
            }
            c
        }
        4 | 5 => {
            let wheel = |c: u32| {
                let [_, r, g, b] = c.to_be_bytes().map(f32::from);
                let v = r.max(g).max(b);
                let d = v - r.min(g).min(b);
                let h = if d == 0. {
                    0.
                } else if v == r {
                    (g - b) / d
                } else if v == g {
                    2. + (b - r) / d
                } else {
                    4. + (r - g) / d
                };
                (h, if v == 0. { 0. } else { d / v }, v)
            };
            let (mut h, s, v) = wheel(a);
            let (mut h2, s2, v2) = wheel(b);
            if s == 0. {
                h = h2;
            }
            if s2 == 0. {
                h2 = h;
            }
            let delta = if mode == 4 {
                (h2 - h).rem_euclid(6.)
            } else {
                -(h - h2).rem_euclid(6.)
            };
            let channel = |i: f32| {
                let k = (i + h + t * delta).rem_euclid(6.);
                ((v + t * (v2 - v)) * (1. - (s + t * (s2 - s)) * k.min(4. - k).clamp(0., 1.)))
                    .round()
                    .clamp(0., 255.) as u32
            };
            channel(5.) << 16 | channel(3.) << 8 | channel(1.)
        }
        _ => mix(a, b, t),
    }
}
impl Part {
    pub fn swatch(&self, x: u8) -> u32 {
        ramp(&self.stops, x as u32 * 256, self.curve)
    }

    pub fn new(role: u8) -> Self {
        let stops = match role {
            1 => vec![(0, 0x00ff00), (128, 0xffff00), (255, 0x00ff00)],
            2 => vec![(0, 0x131033)],
            _ => vec![
                (0, 0x6341ed),
                (90, 0x19e4e6),
                (176, 0xff6497),
                (255, 0x6341ed),
            ],
        };
        let mut p = Self {
            role,
            period: if role == 2 { 0 } else { 4000 },
            wave: 24,
            stops,
            keys: vec![],
            path: false,
            curve: 0,
            offset: 0,
        };
        p.map(0, 41, &[true; 256]);
        p
    }
    pub fn map(&mut self, shape: u8, origin: usize, selected: &[bool; 256]) {
        let keys = layout();
        let Some(o) = keys.iter().find(|k| k.id == origin) else {
            return;
        };
        self.keys = keys
            .iter()
            .filter(|k| selected[k.id])
            .map(|k| {
                let x = ((k.x - o.x) * 2 + k.width - o.width) as f32 / 8.;
                let y = ((k.y - o.y) * 2 + k.height - o.height) as f32 / 2.;
                let d = match shape {
                    0 => x,
                    1 => y,
                    2 => x.hypot(y),
                    3 => x.abs(),
                    4 => x + y,
                    _ => 0.,
                };
                (k.id as u8, (d * 32.).round() as i32)
            })
            .collect();
        self.path = false;
    }
    pub fn route(&mut self, ids: &[u8]) {
        let fit = !self.path || self.wave == self.keys.len() as i16;
        self.keys = ids
            .iter()
            .enumerate()
            .map(|(i, &id)| (id, i as i32 * 32))
            .collect();
        self.path = true;
        if fit {
            self.wave = ids.len() as i16;
        }
    }
    pub fn label(&self) -> String {
        let role = ["Colour", "Mask", "Background"][self.role as usize];
        let mode = if self.stops.len() == 1 {
            "Solid"
        } else if self.period == 0 {
            "Static"
        } else if self.wave == 0 {
            "Cycle"
        } else if self.path {
            "Path"
        } else {
            "Travel"
        };
        format!(
            "{role} · {mode} · {} key{}",
            self.keys.len(),
            if self.keys.len() == 1 { "" } else { "s" }
        )
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Composition {
    pub name: String,
    pub parts: Vec<Part>,
    under: Colors,
    alpha: [u8; 256],
}
impl Default for Composition {
    fn default() -> Self {
        Self {
            name: "Custom".into(),
            parts: vec![Part::new(0)],
            under: [CLEAR; 256],
            alpha: [255; 256],
        }
    }
}
use crate::studio::CLEAR;
impl Recipe {
    pub fn activity(&self) -> bool {
        self.zones.iter().any(|z| z.kind == 4)
    }
    pub fn expand(&self, id: u8, scene: &Scene) -> Composition {
        let mut c = Composition {
            name: self.name.clone(),
            parts: vec![],
            under: [CLEAR; 256],
            alpha: [255; 256],
        };
        for (g, &(z, k)) in self.groups.iter().enumerate() {
            let t = &self.zones[z].tracks[k];
            let mut p = Part {
                role: k as u8,
                period: t.period,
                wave: t.wave,
                stops: t.stops.clone(),
                keys: vec![],
                path: false,
                curve: 0,
                offset: 0,
            };
            if let Some(e) = scene
                .edits
                .iter()
                .find(|e| e.recipe == id && e.group as usize == g)
            {
                p.stops = e.stops[..e.len as usize].to_vec();
                p.period = e.period;
                p.wave = e.wave;
            }
            c.parts.push(p);
        }
        for z in &self.zones {
            if z.tracks.is_empty() {
                let i = c
                    .parts
                    .iter()
                    .enumerate()
                    .skip(self.groups.len())
                    .find(|(_, p)| p.stops[0].1 == z.color)
                    .map(|(i, _)| i)
                    .unwrap_or_else(|| {
                        c.parts.push(Part {
                            role: 0,
                            period: 0,
                            wave: 0,
                            stops: vec![(0, z.color)],
                            keys: vec![],
                            path: false,
                            curve: 0,
                            offset: 0,
                        });
                        c.parts.len() - 1
                    });
                c.parts[i].keys.push((z.id as u8, 0));
            } else {
                c.under[z.id] = z.color;
                c.alpha[z.id] = z.alpha;
                for t in &z.tracks {
                    c.parts[t.group].keys.push((z.id as u8, t.distance.into()));
                }
            }
        }
        c
    }
}
impl Composition {
    pub(super) fn render(&self, time: u64, s: &Scene, frame: &mut Colors) {
        let mut channels = [[CLEAR; 256]; 3];
        for p in &self.parts {
            for &(id, d) in &p.keys {
                channels[p.role as usize][id as usize] = ramp(
                    &p.stops,
                    (phase_at(time, s.scale, s.reverse, p.period, p.wave, d) + p.offset as u32)
                        & 65535,
                    p.curve,
                );
            }
        }
        for (i, pixel) in frame.iter_mut().enumerate() {
            let mut fg = channels[0][i];
            let bg = channels[2][i];
            if fg == CLEAR {
                if bg != CLEAR {
                    *pixel = bg;
                }
                continue;
            }
            let m = channels[1][i];
            let mut weight = 255;
            if m != CLEAR {
                weight = m >> 16;
                if bg != CLEAR {
                    fg = blend(bg, fg, weight);
                    weight = 255;
                }
                let light = (m >> 8) & 255;
                if light != 255 {
                    fg = ((((fg & 0xff00ff) * light) >> 8) & 0xff00ff)
                        | ((((fg & 0xff00) * light) >> 8) & 0xff00);
                }
            }
            let under = if self.under[i] == CLEAR {
                *pixel
            } else {
                self.under[i]
            };
            *pixel = blend(under, fg, self.alpha[i] as u32 * weight / 255);
        }
    }
    pub(crate) fn encode(&self, b: &mut Vec<u8>) {
        b.push(self.name.len() as u8);
        b.extend(self.name.as_bytes());
        for (&c, &a) in self.under.iter().zip(&self.alpha) {
            b.extend(c.to_be_bytes());
            b.push(a);
        }
        b.extend((self.parts.len() as u16).to_le_bytes());
        for p in &self.parts {
            b.extend([p.role, p.path as u8, p.curve]);
            b.extend(p.offset.to_le_bytes());
            b.extend(p.period.to_le_bytes());
            b.extend(p.wave.to_le_bytes());
            b.push(p.stops.len() as u8);
            for &(x, c) in &p.stops {
                b.push(x);
                b.extend(&c.to_be_bytes()[1..]);
            }
            b.push(p.keys.len() as u8);
            for &(id, d) in &p.keys {
                b.push(id);
                b.extend(d.to_le_bytes());
            }
        }
    }
    pub(crate) fn decode(b: &mut &[u8]) -> Option<Self> {
        let n = byte(b)? as usize;
        if !(1..=48).contains(&n) {
            return None;
        }
        let name = std::str::from_utf8(b.split_off(..n)?).ok()?;
        if !name.bytes().all(|v| (32..127).contains(&v)) {
            return None;
        }
        let mut c = Self {
            name: name.into(),
            parts: vec![],
            under: [CLEAR; 256],
            alpha: [255; 256],
        };
        for (v, a) in c.under.iter_mut().zip(&mut c.alpha) {
            *v = u32::from_be_bytes(take(b)?);
            if *v > CLEAR {
                return None;
            }
            *a = byte(b)?;
        }
        let n = u16::from_le_bytes(take(b)?) as usize;
        if !(1..=MAX_PARTS).contains(&n) {
            return None;
        }
        for _ in 0..n {
            let [role, path, curve] = take(b)?;
            let offset = u16::from_le_bytes(take(b)?);
            if curve as usize >= CURVES.len() || role == 1 && curve > 2 {
                return None;
            }
            if role > 2 || path > 1 {
                return None;
            }
            let period = u16::from_le_bytes(take(b)?);
            let wave = i16::from_le_bytes(take(b)?);
            let mut stops = vec![];
            let count = byte(b)?;
            if !(1..=64).contains(&count) {
                return None;
            }
            for _ in 0..count {
                stops.push((byte(b)?, color(b)?));
            }
            if stops[0].0 != 0 || !stops.is_sorted_by_key(|s| s.0) {
                return None;
            }
            let count = byte(b)?;
            if !(1..=106).contains(&count) {
                return None;
            }
            let mut seen = [false; 256];
            let mut keys = vec![];
            for _ in 0..count {
                let id = byte(b)?;
                if std::mem::replace(&mut seen[id as usize], true) {
                    return None;
                }
                let distance = i32::from_le_bytes(take(b)?);
                if !(-65535..=65535).contains(&distance) {
                    return None;
                }
                keys.push((id, distance));
            }
            c.parts.push(Part {
                role,
                path: path == 1,
                curve,
                offset,
                period,
                wave,
                stops,
                keys,
            });
        }
        Some(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::Studio;
    #[test]
    #[ignore = "local recipe library"]
    fn scene_reference_portable() {
        let lib = Library::parse(&std::fs::read("target/Scenes.apexrgb").unwrap()).unwrap();
        assert_eq!(lib.entries.len(), 27);
        let mut events = Events::default();
        events.hit(12, 4);
        for (i, r) in lib.entries.iter().enumerate() {
            let mut original = Studio::default();
            let a = original.slot_mut(0);
            a.base = i as u8 + 9;
            a.library = lib.id;
            let mut portable = original.clone();
            portable.layer_mut(0).detach(&lib);
            let (loaded, _) = Studio::decode(&portable.encode(&[0; 640])).unwrap();
            assert_eq!(loaded, portable);
            assert!(loaded.compatible(&Library::default()));
            let mut times = vec![0, 1, 12, 29, 30, 31, 137, 721, 2354, 9876, 65535, 65536];
            for &(z, k) in &r.groups {
                let t = &r.zones[z].tracks[k];
                for &(stop, _) in &t.stops {
                    let at = t.period as u64 * stop as u64 / 256;
                    times.extend([at.saturating_sub(1), at, at + 1]);
                }
                times.extend([t.period as u64, t.period as u64 + 1]);
            }
            times.sort();
            times.dedup();
            for t in times {
                assert_eq!(
                    original.render(t, &lib, &events),
                    loaded.render(t, &Library::default(), &events),
                    "{} at {}",
                    r.name,
                    t
                );
            }
        }
    }
    #[test]
    fn interpolation() {
        assert_eq!(interpolate(0, 0xffffff, 0.5, 3), 0xbcbcbc);
        assert_eq!(interpolate(0xff0000, 0x00ff00, 0.5, 4), 0xffff00);
        assert_eq!(interpolate(0xff0000, 0x00ff00, 0.5, 5), 0x0000ff);
        assert_eq!(interpolate(0xaa, 0xff, 0.99, 2), 0xaa);
        for curve in 0..6 {
            let stops = [(0, 0), (100, 0x111111), (100, 0x123456), (255, 0xffffff)];
            assert_eq!(ramp(&stops, 25600, curve), 0x123456);
        }
    }
    #[test]
    fn owned_roundtrip() {
        let mut s = Studio::default();
        let l = s.layer_mut(0);
        l.scene.base = LOCAL;
        l.scene.idle = LOCAL;
        let mut c = Composition::default();
        c.parts[0].route(&[4, 5, 6]);
        c.parts[0].curve = 5;
        c.parts[0].offset = 33000;
        c.parts[0].stops = (0..64).map(|i| (i * 4, i as u32 * 100)).collect();
        c.parts.push(Part::new(1));
        c.parts.push(Part::new(2));
        l.local = [Some(c.into()), Some(Composition::default().into())];
        let bytes = s.encode(&[14; 640]);
        assert_eq!(Studio::decode(&bytes), Some((s.clone(), [14; 640])));
        for i in [8, 12, 15, 1555, bytes.len() - 1] {
            assert!(Studio::decode(&bytes[..i]).is_none());
        }
        let mut invalid = bytes.clone();
        invalid[14] = 255;
        assert!(Studio::decode(&invalid).is_none());
        let mut copy = s.clone();
        std::sync::Arc::make_mut(copy.layer_mut(0).local[0].as_mut().unwrap()).parts[0].period =
            1300;
        assert_ne!(s, copy);
    }
}
