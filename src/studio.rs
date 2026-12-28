//! Editable RGB layers. Only the flattened frame crosses the USB boundary.
use crate::{Colors, layout, load_design};
pub const CLEAR: u32 = 0x1000000;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Studio {
    pub scene: crate::scene::Scene,
    pub layers: [Colors; 3],
    pub opacity: [u8; 3],
    pub visible: [bool; 3],
    pub brightness: u8,
    pub effect: [u8; 3],
    pub period: [u8; 3],
    pub reverse: [bool; 3],
}
pub const INITIAL: Studio = Studio {
    scene: crate::scene::DEFAULT,
    layers: [[0x60baff; 256], [CLEAR; 256], [CLEAR; 256]],
    opacity: [100; 3],
    visible: [true; 3],
    brightness: 100,
    effect: [0; 3],
    period: [4; 3],
    reverse: [false; 3],
};
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let mut c = 0;
    for shift in [0, 8, 16] {
        let start = ((a >> shift) & 255) as f32;
        let end = ((b >> shift) & 255) as f32;
        c |= ((start + (end - start) * t.clamp(0., 1.)).round() as u32) << shift;
    }
    c
}
#[derive(Clone, Copy)]
pub struct Brush {
    pub mode: usize,
    pub stops: [u32; 2],
    pub direction: usize,
    pub preset: usize,
}
pub const PALETTES: [(&str, [u32; 7]); 6] = [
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
    pub fn paint(self, layer: &mut Colors, mask: &[bool; 256]) {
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
            let v = if self.mode == 2 {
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
            layer[id] = self.sample((v - lo) / (hi - lo).max(f32::EPSILON))
        }
    }
}
impl Studio {
    pub fn frame(&self) -> Colors {
        self.at(0)
    }
    pub fn animated(&self) -> bool {
        self.scene.animated() || (0..3).any(|i| self.visible[i] && self.effect[i] != 0)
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
        for k in layout() {
            let id = k.id;
            let x = (k.x * 2 + k.width) as f32 / 184.;
            let y = (k.y * 2 + k.height) as f32 / 12.;
            let mut c = 0;
            for i in 0..3 {
                let v = self.layers[i][id];
                if self.visible[i] && v != CLEAR {
                    let alpha = if self.effect[i] == 0 {
                        1.
                    } else {
                        let period = self.period[i] as u64 * 1000;
                        let time = (ms % period) as f32 / period as f32;
                        let phase = match self.effect[i] {
                            1 => 0.,
                            2 => x,
                            3 => y,
                            _ => 2. * (x - 0.5).hypot(y - 0.5),
                        };
                        let angle = if self.reverse[i] {
                            phase + time
                        } else {
                            phase - time
                        };
                        0.55 + 0.45 * (std::f32::consts::TAU * angle).cos()
                    };
                    c = mix(c, v, alpha * self.opacity[i] as f32 / 100.)
                }
            }
            frame[id] = c;
        }
        self.scene.render(library, events, ms, &mut frame);
        if self.brightness != 100 {
            for c in &mut frame {
                *c = mix(0, *c, self.brightness as f32 / 100.);
            }
        }
        frame
    }
    pub fn encode(&self, oled: &[u8; 640]) -> Vec<u8> {
        let mut b = b"APC1610v5".to_vec();
        self.scene.encode(&mut b);
        self.scene.encode_edits(&mut b);
        let a = &self.scene;
        b.extend(a.end_tint.to_be_bytes());
        b.extend([a.colour_mode, a.direction, a.width, a.blend]);
        b.push(self.brightness);
        for i in 0..3 {
            b.extend([
                self.opacity[i],
                self.visible[i] as u8,
                self.effect[i],
                self.period[i],
                self.reverse[i] as u8,
            ]);
            for c in self.layers[i] {
                b.extend(c.to_be_bytes())
            }
        }
        b.extend(oled);
        b
    }
    pub fn decode(bytes: &[u8]) -> Option<(Self, [u8; 640])> {
        let mut s = INITIAL;
        if let Some((colors, pixels)) = load_design(bytes) {
            s.layers[0] = colors;
            return Some((s, pixels));
        }
        let body = if let Some(mut tail) = bytes.strip_prefix(b"APC1610v5") {
            s.scene = crate::scene::Scene::decode(&mut tail)?;
            s.scene.decode_edits(&mut tail)?;
            let (options, body) = tail.split_at_checked(8)?;
            let a = &mut s.scene;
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
            body
        } else if let Some(mut tail) = bytes.strip_prefix(b"APC1610v4") {
            s.scene = crate::scene::Scene::decode(&mut tail)?;
            s.scene.decode_edits(&mut tail)?;
            tail
        } else if let Some(mut tail) = bytes.strip_prefix(b"APC1610v3") {
            s.scene = crate::scene::Scene::decode(&mut tail)?;
            tail
        } else {
            bytes.strip_prefix(b"APC1610v2")?
        };
        let mut b = body.iter().copied();
        s.brightness = b.next()?;
        if s.brightness > 100 {
            return None;
        }
        for i in 0..3 {
            s.opacity[i] = b.next()?;
            if s.opacity[i] > 100 {
                return None;
            }
            s.visible[i] = match b.next()? {
                0 => false,
                1 => true,
                _ => return None,
            };
            s.effect[i] = b.next()?;
            s.period[i] = b.next()?;
            if s.effect[i] > 4 || !(1..=16).contains(&s.period[i]) {
                return None;
            }
            s.reverse[i] = match b.next()? {
                0 => false,
                1 => true,
                _ => return None,
            };
            for c in &mut s.layers[i] {
                *c = u32::from_be_bytes([b.next()?, b.next()?, b.next()?, b.next()?]);
                if *c > CLEAR {
                    return None;
                }
            }
        }
        Some((s, b.collect::<Vec<_>>().try_into().ok()?))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn static_output_does_not_pulse() {
        for c in [0xff646e, 0] {
            let mut st = INITIAL;
            st.layers[0].fill(c);
            let expected = crate::rgb(&[c; 256]);
            for ms in (0..=12000).step_by(50) {
                assert_eq!(crate::rgb(&st.at(ms)), expected);
            }
        }
    }
    #[test]
    fn reaction_options_preserve_legacy_defaults() {
        let mut st = INITIAL;
        st.scene.shape = 5;
        st.scene.direction = 3;
        st.scene.colour_mode = 2;
        st.scene.width = 9;
        st.scene.blend = 1;
        let mut b = st.encode(&[0; 640]);
        assert_eq!(Studio::decode(&b).unwrap().0, st);
        let tail = b.len() - (1 + 3 * (5 + 1024) + 640);
        b[tail - 2] = 0;
        assert!(Studio::decode(&b).is_none());
        let mut legacy = INITIAL.encode(&[0; 640]);
        legacy.drain(tail - 8..tail);
        legacy[8] = b'4';
        assert_eq!(Studio::decode(&legacy).unwrap().0, INITIAL);
    }
    #[test]
    fn scene_round_trip() {
        let mut st = INITIAL;
        st.scene.kind = 3;
        st.scene.mask[1][4] = false;
        st.scene.points[2] = 63;
        st.scene.base = 8;
        let bytes = st.encode(&[77; 640]);
        assert_eq!(Studio::decode(&bytes), Some((st, [77; 640])));
        let mut legacy = b"APC1610v3".to_vec();
        st.scene.encode(&mut legacy);
        legacy.extend_from_slice(&bytes[bytes.len() - (1 + 3 * (5 + 1024) + 640)..]);
        assert_eq!(Studio::decode(&legacy), Some((st, [77; 640])));
        let mut old = b"APC1610v2".to_vec();
        old.extend_from_slice(&bytes[bytes.len() - (1 + 3 * (5 + 1024) + 640)..]);
        assert_eq!(Studio::decode(&old), Some((INITIAL, [77; 640])));
        for n in [0, 12, 134, bytes.len() - 1] {
            assert!(Studio::decode(&bytes[..n]).is_none());
        }
    }
    #[test]
    fn stack() {
        let mut s = INITIAL;
        s.layers[0][4] = 0xff0000;
        s.layers[1][4] = 0x0000ff;
        s.opacity[1] = 50;
        assert_eq!(s.frame()[4], 0x800080);
        s.visible[1] = false;
        s.brightness = 50;
        assert_eq!(s.frame()[4], 0x800000);
        s.layers[2][4] = 0;
        assert_eq!(s.frame()[4], 0);
        let mut bytes = s.encode(&[5; 640]);
        assert_eq!(Studio::decode(&bytes), Some((s, [5; 640])));
        assert!(Studio::decode(&bytes[1..]).is_none());
        bytes[9 + 16 + 9] = 101;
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
        let mut s = INITIAL;
        s.effect = [2, 0, 0];
        s.period[0] = 3;
        assert_ne!(s.at(0), s.at(750));
        assert_eq!(s.at(0), s.at(3000));
        s.reverse[0] = true;
        let mut forward = s;
        forward.reverse[0] = false;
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
