//! Editable RGB layers. Only the flattened frame crosses the USB boundary.
use crate::{Colors, layout, load_design};
pub const CLEAR: u32 = 0x1000000;
use crate::scene::{Composition, LOCAL, Library, Scene};
use std::sync::Arc;
// Keep old versions readable, including their separate paint and scene stacks.
pub const MAX_LAYERS: usize = 1024;
pub const FILE_LIMIT: u64 = 8 * 1024 * 1024;
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub paint: Colors,
    pub brush: Option<Brush>,
    pub scene: Scene,
    pub local: [Option<Arc<Composition>>; 2],
    pub name: String,
    pub visible: bool,
    pub opacity: u8,
    pub effect: u8,
    pub period: u8,
    pub reverse: bool,
}
impl Layer {
    pub fn select_source(&mut self, id: u8, idle: bool, lib: &Library) {
        let idx = idle as usize;
        let mut target = id;
        self.local[idx] = None;
        if let Some(r) = id.checked_sub(9).and_then(|i| lib.entries.get(i as usize)) {
            if r.activity() {
                target = 7;
            } else {
                self.local[idx] = Some(Arc::new(r.expand(id, &self.scene)));
                target = LOCAL;
            }
        }
        if idle {
            self.scene.idle = target
        } else {
            self.scene.base = target
        }
        if ![self.scene.base, self.scene.idle]
            .iter()
            .any(|id| (9..=72).contains(id))
            && self.scene.edits.iter().all(|e| e.recipe == 0)
        {
            self.scene.library = [0; 16];
        }
    }
    pub fn detach(&mut self, lib: &Library) {
        let ids = [self.scene.base, self.scene.idle];
        for (i, id) in ids.into_iter().enumerate() {
            if (9..=72).contains(&id) {
                self.select_source(id, i == 1, lib);
            }
        }
        for e in &mut self.scene.edits {
            if e.recipe != 0
                && ids.contains(&e.recipe)
                && lib.entries.get(e.recipe as usize - 9).is_some()
            {
                *e = Default::default();
            }
        }
        if self.scene.edits.iter().all(|e| e.recipe == 0) {
            self.scene.library = [0; 16];
        }
    }
}
impl Default for Layer {
    fn default() -> Self {
        Self {
            paint: [CLEAR; 256],
            brush: None,
            scene: crate::scene::DEFAULT,
            local: [None, None],
            name: String::new(),
            visible: true,
            opacity: 100,
            effect: 0,
            period: 4,
            reverse: false,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Studio {
    stack: Vec<Arc<Layer>>,
    pub brightness: u8,
    /// None preserves independent legacy timers. Otherwise (seconds, idle brightness %).
    pub idle: Option<(u8, u8)>,
}
impl Default for Studio {
    fn default() -> Self {
        Self {
            stack: vec![Arc::new(Layer {
                paint: [0x60baff; 256],
                ..Layer::default()
            })],
            brightness: 100,
            idle: None,
        }
    }
}
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let mut c = 0;
    for shift in [0, 8, 16] {
        let start = ((a >> shift) & 255) as f32;
        let end = ((b >> shift) & 255) as f32;
        c |= ((start + (end - start) * t.clamp(0., 1.)).round() as u32) << shift;
    }
    c
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brush {
    pub mode: usize,
    pub stops: [u32; 2],
    pub direction: usize,
    pub preset: usize,
}
pub const PALETTES: [(&str, [u32; 7]); 8] = [
    (
        "Prism",
        [
            0xff3864, 0xffb52b, 0x93f43e, 0x14dfc4, 0x368aff, 0x9743ff, 0xff41bc,
        ],
    ),
    (
        "Aurora",
        [
            0x5139dd, 0x494ef6, 0x1786ed, 0x22dacf, 0x79ffa6, 0x2aceaa, 0x174491,
        ],
    ),
    (
        "Ember",
        [
            0x381236, 0x951a40, 0xf32a37, 0xff5922, 0xff922c, 0xffbc53, 0xffe6a1,
        ],
    ),
    (
        "Lagoon",
        [
            0x001d63, 0x0044cc, 0x0677fe, 0x09a3ff, 0x27e4ec, 0x6dfaf9, 0xc1faff,
        ],
    ),
    (
        "Dusk",
        [
            0x232065, 0x48259a, 0x8633b3, 0xda4396, 0xfa7168, 0xff9d61, 0xffd396,
        ],
    ),
    (
        "Bloom",
        [
            0x782fac, 0xba49e6, 0xea68ef, 0xfc98d7, 0xffc7ea, 0xe29aff, 0xa482ff,
        ],
    ),
    (
        "Frost",
        [
            0xa3e8ff, 0xd1faff, 0xd5e6ff, 0xd9d3ff, 0xbbefff, 0xc0cbff, 0xe29cff,
        ],
    ),
    (
        "Copper",
        [
            0x6a191d, 0xc7441d, 0xff8849, 0xffdfa1, 0xf79354, 0xc74519, 0x6b1819,
        ],
    ),
];
impl Brush {
    pub fn sample(self, t: f32) -> u32 {
        if self.mode == 0 {
            return self.stops[0];
        }
        if self.mode == 3 {
            let wheel = PALETTES[self.preset].1;
            let f = t.clamp(0., 1.) * 6.;
            let i = (f as usize).min(5);
            return mix(wheel[i], wheel[i + 1], f - i as f32);
        }
        mix(self.stops[0], self.stops[1], t)
    }
    pub fn apply(self, layer: &mut Layer, mask: &[bool; 256]) {
        layer.brush = Some(self);
        if self.mode >= 4 {
            self.fill(&mut layer.paint, mask, |t| layer.scene.sample(t * 100.));
        } else {
            self.paint(&mut layer.paint, mask);
        }
    }
    pub fn paint(self, layer: &mut Colors, mask: &[bool; 256]) {
        self.fill(layer, mask, |t| self.sample(t))
    }
    fn fill(self, layer: &mut Colors, mask: &[bool; 256], sample: impl Fn(f32) -> u32) {
        let keys: Vec<_> = layout()
            .into_iter()
            .filter(|k| mask[k.id])
            .map(|k| {
                (
                    k.id,
                    (2 * k.x + k.width) as f32,
                    (2 * k.y + k.height) as f32,
                )
            })
            .collect();
        if keys.is_empty() {
            return;
        }
        let (mut l, mut r, mut u, mut d) = (200f32, 0f32, 20f32, 0f32);
        for &(_, x, y) in &keys {
            l = l.min(x);
            r = r.max(x);
            u = u.min(y);
            d = d.max(y);
        }
        let mut points = Vec::new();
        for (id, x, y) in keys {
            let a = if r == l { 0.5 } else { (x - l) / (r - l) };
            let b = if d == u { 0.5 } else { (y - u) / (d - u) };
            let v = if self.mode == 2 || self.mode == 5 {
                (a - 0.5).hypot(b - 0.5)
            } else {
                match self.direction {
                    0 => a,
                    1 => b,
                    2 => a + b,
                    _ => a - b,
                }
            };
            points.push((id, v));
        }
        let lo = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let hi = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        for (id, v) in points {
            layer[id] = sample((v - lo) / (hi - lo).max(f32::EPSILON))
        }
    }
}
impl Studio {
    pub fn count(&self) -> usize {
        self.stack.len()
    }
    pub fn layer(&self, i: usize) -> &Layer {
        &self.stack[i]
    }
    pub fn layer_mut(&mut self, i: usize) -> &mut Layer {
        Arc::make_mut(&mut self.stack[i])
    }
    pub fn slot(&self, i: usize) -> &Scene {
        &self.layer(i).scene
    }
    pub fn slot_mut(&mut self, i: usize) -> &mut Scene {
        &mut self.layer_mut(i).scene
    }
    pub fn append(&mut self, scene: Scene) -> bool {
        if self.count() >= MAX_LAYERS {
            return false;
        }
        self.stack.push(Arc::new(Layer {
            scene,
            ..Layer::default()
        }));
        true
    }
    pub fn insert(&mut self, i: usize, copy: bool) -> bool {
        if self.count() >= MAX_LAYERS || i >= self.count() {
            return false;
        }
        let layer = if copy {
            self.stack[i].clone()
        } else {
            Arc::new(Layer::default())
        };
        self.stack.insert(i + 1, layer);
        true
    }
    pub fn swap(&mut self, i: usize, j: usize) {
        self.stack.swap(i, j);
    }
    pub fn remove(&mut self, i: usize) {
        if self.count() > 1 && i < self.count() {
            self.stack.remove(i);
        }
    }
    pub fn isolate(&mut self, i: usize) {
        let mut a = self.stack[i].clone();
        let k = Arc::make_mut(&mut a);
        k.visible = true;
        k.scene.composite = 0;
        self.stack = vec![a];
    }
    pub fn compatible(&self, lib: &Library) -> bool {
        (0..self.count()).all(|i| self.slot(i).compatible(lib))
    }
    pub fn scenes_active(&self) -> bool {
        if self.idle.is_some_and(|(_, level)| level < 100) {
            return true;
        }
        (0..self.count())
            .any(|i| self.layer(i).visible && self.layer(i).opacity > 0 && self.slot(i).animated())
    }
    pub fn lifetime(&self) -> u64 {
        (0..self.count())
            .map(|i| {
                let a = self.slot(i);
                a.duration_ms as u64 * a.repeat as u64 + a.delay_ms as u64
            })
            .max()
            .unwrap_or(0)
            .max(1500)
    }
    pub fn frame(&self) -> Colors {
        self.at(0)
    }
    pub fn animated(&self) -> bool {
        self.scenes_active() || self.stack.iter().any(|k| k.visible && k.effect != 0)
    }
    pub fn at(&self, ms: u64) -> Colors {
        self.render(
            ms,
            &crate::scene::Library::default(),
            &crate::scene::Events::default(),
        )
    }
    pub fn render(
        &self,
        ms: u64,
        library: &crate::scene::Library,
        events: &crate::scene::Events,
    ) -> Colors {
        let mut frame = [0; 256];
        let keys = layout();
        for layer in &self.stack {
            if !layer.visible || layer.opacity == 0 {
                continue;
            }
            let before = frame;
            for k in &keys {
                let c = layer.paint[k.id];
                if c != CLEAR {
                    frame[k.id] = crate::scene::composite(frame[k.id], c, layer.scene.composite);
                }
            }
            if let Some((delay, _)) = self.idle
                && layer.scene.idle != 0
            {
                let mut scene = layer.scene;
                scene.timeout = delay;
                scene.render_parts(library, events, ms, &mut frame, &layer.local);
            } else {
                layer
                    .scene
                    .render_parts(library, events, ms, &mut frame, &layer.local);
            }
            if layer.opacity == 100 && layer.effect == 0 {
                continue;
            }
            let period = layer.period as u64 * 1000;
            let time = (ms % period) as f32 / period as f32;
            for k in &keys {
                let id = k.id;
                let x = (k.x * 2 + k.width) as f32 / 184.;
                let y = (k.y * 2 + k.height) as f32 / 12.;
                let alpha = if layer.effect == 0 {
                    1.
                } else {
                    let phase = match layer.effect {
                        1 => 0.,
                        2 => x,
                        3 => y,
                        _ => 2. * (x - 0.5).hypot(y - 0.5),
                    };
                    let angle = if layer.reverse {
                        phase + time
                    } else {
                        phase - time
                    };
                    0.55 + 0.45 * (std::f32::consts::TAU * angle).cos()
                };
                frame[id] = mix(before[id], frame[id], alpha * layer.opacity as f32 / 100.);
            }
        }
        let brightness = match self.idle {
            Some((delay, level))
                if events.idle || ms.saturating_sub(events.last) >= delay as u64 * 1000 =>
            {
                (self.brightness as u16 * level as u16 / 100) as u8
            }
            _ => self.brightness,
        };
        if brightness != 100 {
            for c in &mut frame {
                *c = mix(0, *c, brightness as f32 / 100.);
            }
        }
        frame
    }
    pub fn encode(&self, oled: &[u8; 640]) -> Vec<u8> {
        let owned = self
            .stack
            .iter()
            .any(|l| l.local.iter().any(Option::is_some));
        let extended = owned
            || self.idle.is_some()
            || self.stack.iter().any(|l| {
                l.brush.is_some()
                    || !l.scene.duration_ms.is_multiple_of(100)
                    || l.scene.delay_ms != 0
                    || l.scene.curve.is_some()
            });
        let mut b = if extended {
            let (delay, level) = self.idle.unwrap_or((0, 100));
            let mut b = if owned { b"APC1610vA" } else { b"APC1610v9" }.to_vec();
            b.extend([delay, level]);
            b
        } else {
            b"APC1610v8".to_vec()
        };
        b.extend((self.count() as u16).to_le_bytes());
        b.push(self.brightness);
        for layer in &self.stack {
            if owned {
                for c in &layer.local {
                    if let Some(c) = c {
                        c.encode(&mut b)
                    } else {
                        b.push(0);
                    }
                }
            }
            let a = &layer.scene;
            b.extend([
                layer.visible as u8,
                layer.opacity,
                layer.effect,
                layer.period,
                layer.reverse as u8,
                layer.name.len() as u8,
            ]);
            b.extend(layer.name.as_bytes());
            if extended {
                b.extend(a.duration_ms.to_le_bytes());
                b.extend(a.delay_ms.to_le_bytes());
                b.push(a.curve.unwrap_or(127) as u8);
                if let Some(brush) = layer.brush {
                    b.extend([brush.mode as u8, brush.preset as u8, brush.direction as u8]);
                    for c in brush.stops {
                        b.extend(c.to_be_bytes());
                    }
                } else {
                    b.push(255);
                }
            }
            for c in layer.paint {
                b.extend(c.to_be_bytes());
            }
            b.extend([a.composite, a.edge]);
            for chunk in a.triggers.as_chunks::<8>().0 {
                b.push(
                    chunk
                        .iter()
                        .enumerate()
                        .fold(0, |bits, (j, &on)| bits | ((on as u8) << j)),
                );
            }
            a.encode(&mut b);
            a.encode_edits(&mut b);
            b.extend(a.end_tint.to_be_bytes());
            b.extend([a.colour_mode, a.direction, a.width, a.blend]);
        }
        b.extend(oled);
        b
    }
    pub fn decode(bytes: &[u8]) -> Option<(Self, [u8; 640])> {
        if bytes.len() as u64 > FILE_LIMIT {
            return None;
        }
        if let Some((colors, pixels)) = load_design(bytes) {
            let mut s = Self::default();
            s.layer_mut(0).paint = colors;
            return Some((s, pixels));
        }
        let mut s = Self {
            stack: Vec::new(),
            brightness: 100,
            idle: None,
        };
        let owned = bytes.starts_with(b"APC1610vA");
        let global = owned || bytes.starts_with(b"APC1610v9");
        let unified = global || bytes.starts_with(b"APC1610v8");
        let compositing = unified || bytes.starts_with(b"APC1610v7");
        let multi = compositing || bytes.starts_with(b"APC1610v6");
        let body = if multi || bytes.starts_with(b"APC1610v5") {
            let mut tail = &bytes[9..];
            if global {
                let (cfg, r) = tail.split_at_checked(2)?;
                if cfg[0] == 0 && cfg[1] != 100 || cfg[1] > 100 {
                    return None;
                }
                s.idle = (cfg[0] != 0).then_some((cfg[0], cfg[1]));
                tail = r;
            }
            let n = if unified {
                let (header, r) = tail.split_at_checked(3)?;
                tail = r;
                s.brightness = header[2];
                if s.brightness > 100 {
                    return None;
                }
                u16::from_le_bytes([header[0], header[1]]) as usize
            } else if multi {
                let (v, r) = tail.split_first()?;
                tail = r;
                *v as usize
            } else {
                1
            };
            if n == 0 || n > if unified { MAX_LAYERS } else { 4 } {
                return None;
            }
            for _ in 0..n {
                let mut timing = None;
                let mut layer = Layer::default();
                if owned {
                    for c in &mut layer.local {
                        if *tail.first()? == 0 {
                            tail = &tail[1..];
                        } else {
                            *c = Some(Arc::new(Composition::decode(&mut tail)?));
                        }
                    }
                }
                if multi {
                    let (cfg, r) = tail.split_at_checked(2)?;
                    tail = r;
                    if cfg[0] > 1 || cfg[1] > 100 {
                        return None;
                    }
                    layer.visible = cfg[0] == 1;
                    layer.opacity = cfg[1];
                }
                if unified {
                    let (cfg, r) = tail.split_at_checked(4)?;
                    if cfg[0] > 4 || !(1..=16).contains(&cfg[1]) || cfg[2] > 1 || cfg[3] > 96 {
                        return None;
                    }
                    layer.effect = cfg[0];
                    layer.period = cfg[1];
                    layer.reverse = cfg[2] == 1;
                    let (name, r) = r.split_at_checked(cfg[3] as usize)?;
                    layer.name = std::str::from_utf8(name).ok()?.to_owned();
                    if layer.name.chars().any(char::is_control) {
                        return None;
                    }
                    tail = r;
                    if global {
                        let (data, r) = tail.split_at_checked(5)?;
                        tail = r;
                        let duration = u16::from_le_bytes([data[0], data[1]]);
                        let delay = u16::from_le_bytes([data[2], data[3]]);
                        let curve = data[4] as i8;
                        if !(10..=3000).contains(&duration)
                            || delay > 3000
                            || curve != 127 && !(-100..=100).contains(&curve)
                        {
                            return None;
                        }
                        timing = Some((duration, delay, (curve != 127).then_some(curve)));
                        let (&mode, r) = tail.split_first()?;
                        tail = r;
                        if mode != 255 {
                            let (cfg, r) = tail.split_at_checked(10)?;
                            tail = r;
                            let stops = [
                                u32::from_be_bytes(cfg[2..6].try_into().ok()?),
                                u32::from_be_bytes(cfg[6..10].try_into().ok()?),
                            ];
                            if mode > 5
                                || cfg[0] as usize >= PALETTES.len()
                                || cfg[1] > 3
                                || stops.iter().any(|&v| v > 0xffffff)
                            {
                                return None;
                            }
                            layer.brush = Some(Brush {
                                mode: mode as usize,
                                preset: cfg[0] as usize,
                                direction: cfg[1] as usize,
                                stops,
                            });
                        }
                    }
                    let (paint, r) = tail.split_at_checked(1024)?;
                    tail = r;
                    for (dst, c) in layer.paint.iter_mut().zip(paint.as_chunks::<4>().0) {
                        *dst = u32::from_be_bytes(*c);
                        if *dst > CLEAR {
                            return None;
                        }
                    }
                }
                let mode = if compositing {
                    let (v, r) = tail.split_first()?;
                    if *v as usize >= crate::scene::MODES.len() {
                        return None;
                    }
                    tail = r;
                    *v
                } else {
                    0
                };
                let trigger = if multi {
                    let (cfg, r) = tail.split_at_checked(33)?;
                    tail = r;
                    Some(cfg)
                } else {
                    None
                };
                let mut a = Scene::decode(&mut tail)?;
                a.composite = mode;
                if let Some(cfg) = trigger {
                    if cfg[0] > 2 {
                        return None;
                    }
                    a.edge = cfg[0];
                    a.triggers = std::array::from_fn(|j| cfg[1 + j / 8] & (1 << (j % 8)) != 0);
                }
                a.decode_edits(&mut tail)?;
                let (options, r) = tail.split_at_checked(8)?;
                tail = r;
                a.end_tint = u32::from_be_bytes(options[..4].try_into().ok()?);
                [a.colour_mode, a.direction, a.width, a.blend] = options[4..].try_into().ok()?;
                if a.end_tint > 0xffffff
                    || a.colour_mode > 2
                    || a.direction > 3
                    || !(1..=16).contains(&a.width)
                    || a.blend > 2
                {
                    return None;
                }
                if let Some((duration, delay, curve)) = timing {
                    a.duration_ms = duration;
                    a.delay_ms = delay;
                    a.curve = curve;
                }
                if a.base == LOCAL && layer.local[0].is_none()
                    || a.idle == LOCAL && layer.local[1].is_none()
                {
                    return None;
                }
                layer.scene = a;
                s.stack.push(Arc::new(layer));
            }
            tail
        } else if let Some(mut tail) = bytes.strip_prefix(b"APC1610v4") {
            let mut a = Scene::decode(&mut tail)?;
            if a.base == LOCAL || a.idle == LOCAL {
                return None;
            }
            a.decode_edits(&mut tail)?;
            s.append(a);
            tail
        } else if let Some(mut tail) = bytes.strip_prefix(b"APC1610v3") {
            let a = Scene::decode(&mut tail)?;
            if a.base == LOCAL || a.idle == LOCAL {
                return None;
            }
            s.append(a);
            tail
        } else {
            bytes.strip_prefix(b"APC1610v2")?
        };
        if unified {
            return Some((s, body.try_into().ok()?));
        }
        let mut b = body.iter().copied();
        s.brightness = b.next()?;
        if s.brightness > 100 {
            return None;
        }
        let mut paints = Vec::new();
        for i in 0..3 {
            let opacity = b.next()?;
            let visible = b.next()?;
            let effect = b.next()?;
            let period = b.next()?;
            let reverse = b.next()?;
            if opacity > 100
                || visible > 1
                || effect > 4
                || !(1..=16).contains(&period)
                || reverse > 1
            {
                return None;
            }
            let mut k = Layer {
                opacity,
                visible: visible == 1,
                effect,
                period,
                reverse: reverse == 1,
                ..Layer::default()
            };
            for c in &mut k.paint {
                *c = u32::from_be_bytes([b.next()?, b.next()?, b.next()?, b.next()?]);
                if *c > CLEAR {
                    return None;
                }
            }
            if i == 0 || k != Layer::default() {
                paints.push(Arc::new(k));
            }
        }
        // Old files applied all scenes above the entire paint stack.
        if s.count() == 1 && *s.stack[0] == Layer::default() {
            s.stack.clear();
        }
        paints.append(&mut s.stack);
        s.stack = paints;
        Some((s, b.collect::<Vec<_>>().try_into().ok()?))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn composite_modes() {
        let mut st = Studio::default();
        st.layer_mut(0).paint.fill(0x804020);
        st.insert(0, false);
        st.slot_mut(1).base = 1;
        st.slot_mut(1).mask[0].fill(false);
        st.slot_mut(1).mask[0][4] = true;
        st.slot_mut(1).composite = 3;
        let frame = st.frame();
        assert_eq!(frame[4], 0);
        assert_eq!(frame[7], 0x804020);
        for mode in 1..=6 {
            st.slot_mut(1).composite = mode;
            let mut data = st.encode(&[0; 640]);
            assert_eq!(data[8], b'8');
            assert_eq!(Studio::decode(&data).unwrap().0, st);
            data[18 + 1024] = 7;
            assert!(Studio::decode(&data).is_none());
        }
        st.slot_mut(1).composite = 1;
        assert_eq!(st.frame()[4], 0x804020);
    }
    #[test]
    fn independent_effect_layers() {
        let mut st = Studio::default();
        st.slot_mut(0).base = 1;
        let mut a = crate::scene::DEFAULT;
        a.kind = 4;
        a.tint = 0xff0000;
        a.triggers.fill(false);
        a.triggers[4] = true;
        a.mask[1].fill(false);
        a.mask[1][22] = true;
        a.edge = 1;
        st.append(a);
        st.layer_mut(1).opacity = 50;
        let lib = Library::default();
        let mut events = crate::scene::Events::default();
        events.hit(10, 4);
        events.event(12, 7, true);
        assert_eq!(st.render(12, &lib, &events)[22], 0);
        events.event(14, 4, true);
        let frame = st.render(14, &lib, &events);
        assert_eq!((frame[4], frame[22]), (0, 0x800000));
        st.swap(0, 1);
        assert_eq!(st.render(14, &lib, &events)[22], 0);
        st.layer_mut(1).visible = false;
        assert_ne!(st.render(14, &lib, &events)[22], 0);
        for _ in 0..2 {
            assert!(st.append(a));
        }
        assert!(st.append(a));
        st.remove(4);
        st.slot_mut(3).duration_ms = 3000;
        st.slot_mut(3).repeat = 4;
        assert_eq!(st.lifetime(), 12000);
        let mut b = st.encode(&[9; 640]);
        assert_eq!(&b[..9], b"APC1610v8");
        assert_eq!(Studio::decode(&b).unwrap().0, st);
        for (i, v) in [(9, 0), (9, 5), (12, 2), (13, 101), (14, 5)] {
            let original = b[i];
            b[i] = v;
            assert!(Studio::decode(&b).is_none());
            b[i] = original;
        }
        st.slot_mut(3).base = 9;
        assert!(!st.compatible(&lib));
        st.remove(3);
        assert!(st.compatible(&lib));
        assert!(Studio::decode(&b[..b.len() - 1]).is_none());
    }
    #[test]
    fn static_output_does_not_pulse() {
        for c in [0xff646e, 0] {
            let mut st = Studio::default();
            st.layer_mut(0).paint.fill(c);
            let expected = crate::rgb(&[c; 256]);
            for ms in (0..=12000).step_by(50) {
                assert_eq!(crate::rgb(&st.at(ms)), expected);
            }
        }
    }
    #[test]
    fn reaction_options_preserve_legacy_defaults() {
        let mut st = Studio::default();
        st.slot_mut(0).shape = 5;
        st.slot_mut(0).direction = 3;
        st.slot_mut(0).colour_mode = 2;
        st.slot_mut(0).width = 9;
        st.slot_mut(0).blend = 1;
        let mut b = st.encode(&[0; 640]);
        assert_eq!(Studio::decode(&b).unwrap().0, st);
        let last = b.len() - 640;
        b[last - 2] = 0;
        assert!(Studio::decode(&b).is_none());
    }
    #[test]
    fn scene_round_trip() {
        let mut st = Studio::default();
        st.append(crate::scene::DEFAULT);
        let a = st.slot_mut(1);
        a.kind = 3;
        a.mask[1][4] = false;
        a.points[2] = 63;
        a.base = 8;
        let bytes = st.encode(&[77; 640]);
        assert_eq!(Studio::decode(&bytes), Some((st.clone(), [77; 640])));
        for version in 2..=7 {
            let mut old = format!("APC1610v{version}").into_bytes();
            if version >= 6 {
                old.extend([1, 1, 100]);
                if version == 7 {
                    old.push(0);
                }
                old.push(0);
                old.extend([255; 32]);
            }
            let a = st.slot(1);
            if version >= 3 {
                a.encode(&mut old);
            }
            if version >= 4 {
                a.encode_edits(&mut old);
            }
            if version >= 5 {
                old.extend(a.end_tint.to_be_bytes());
                old.extend([a.colour_mode, a.direction, a.width, a.blend]);
            }
            old.push(100);
            for i in 0..3 {
                old.extend([100, 1, 0, 4, 0]);
                for _ in 0..256 {
                    old.extend(if i == 0 { 0x60baffu32 } else { CLEAR }.to_be_bytes());
                }
            }
            old.extend([77; 640]);
            assert_eq!(
                Studio::decode(&old),
                Some((
                    if version == 2 {
                        Studio::default()
                    } else {
                        st.clone()
                    },
                    [77; 640]
                ))
            );
        }
        for n in [0, 12, 134, bytes.len() - 1] {
            assert!(Studio::decode(&bytes[..n]).is_none());
        }
    }
    #[test]
    fn stack() {
        let mut s = Studio::default();
        s.insert(0, false);
        s.insert(1, false);
        s.layer_mut(0).paint[4] = 0xff0000;
        s.layer_mut(1).paint[4] = 0x0000ff;
        s.layer_mut(1).opacity = 50;
        assert_eq!(s.frame()[4], 0x800080);
        s.layer_mut(1).visible = false;
        s.brightness = 50;
        assert_eq!(s.frame()[4], 0x800000);
        s.layer_mut(2).paint[4] = 0;
        assert_eq!(s.frame()[4], 0);
        let mut bytes = s.encode(&[5; 640]);
        assert_eq!(Studio::decode(&bytes), Some((s, [5; 640])));
        assert!(Studio::decode(&bytes[1..]).is_none());
        bytes[13] = 101;
        assert!(Studio::decode(&bytes).is_none());
        assert_eq!(
            Studio::decode(&crate::design(&[9; 256], &[0; 640]))
                .unwrap()
                .0
                .frame()[4],
            9
        );
    }
    #[test]
    fn periodic_layers() {
        let mut s = Studio::default();
        s.layer_mut(0).effect = 2;
        s.layer_mut(0).period = 3;
        assert_ne!(s.at(0), s.at(750));
        assert_eq!(s.at(0), s.at(3000));
        s.layer_mut(0).reverse = true;
        let mut forward = s.clone();
        forward.layer_mut(0).reverse = false;
        assert_eq!(s.at(750), forward.at(2250));
        assert_eq!(Studio::decode(&s.encode(&[0; 640])).unwrap().0, s);
    }
    #[test]
    fn spatial() {
        let mut l = [CLEAR; 256];
        let mut mask = [false; 256];
        for i in [4, 22, 7] {
            mask[i] = true
        }
        let mut b = Brush {
            mode: 1,
            stops: [0, 0xffffff],
            direction: 0,
            preset: 0,
        };
        b.paint(&mut l, &mask);
        assert_eq!([l[4], l[22], l[7], l[26]], [0, 0x808080, 0xffffff, CLEAR]);
        b.mode = 2;
        b.paint(&mut l, &mask);
        assert_eq!([l[4], l[22], l[7]], [0xffffff, 0, 0xffffff]);
    }
}

#[test]
fn keyboard_idle_obeys_activity_and_preserves_layer_timers() {
    let mut s = Studio::default();
    s.slot_mut(0).idle = 1;
    s.slot_mut(0).timeout = 3;
    s.idle = Some((10, 100));
    assert_ne!(s.at(9999)[4], 0);
    assert_eq!(s.at(10000)[4], 0);
    let mut events = crate::scene::Events::default();
    events.hit(10001, 4);
    assert_eq!(s.render(10001, &Library::default(), &events), s.frame());
    s.slot_mut(0).idle = 0;
    s.idle = Some((10, 20));
    assert_eq!(s.at(10000)[4], mix(0, s.frame()[4], 0.2));
    let mut file = s.encode(&[0; 640]);
    assert_eq!(Studio::decode(&file).unwrap().0, s);
    file[10] = 101;
    assert!(Studio::decode(&file).is_none());
    file[10] = 0;
    file[9] = 0;
    assert!(Studio::decode(&file).is_none());
}

#[test]
fn precise_timing_round_trip() {
    let mut s = Studio::default();
    let a = s.slot_mut(0);
    a.kind = 1;
    a.duration_ms = 37;
    a.delay_ms = 121;
    a.curve = Some(-53);
    let mut bytes = s.encode(&[0; 640]);
    assert_eq!(Studio::decode(&bytes).unwrap().0, s);
    bytes[20] = 9;
    assert!(Studio::decode(&bytes).is_none());
}
