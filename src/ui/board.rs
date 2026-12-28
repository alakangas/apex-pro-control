//! Orthographic lighting mock-up. Geometry is in mm, not RGB recipe coordinates.
use super::*;

const PITCH: f32 = 19.05;
const WIDTH: f32 = 436.7;
const DEPTH: f32 = 139.2;
const W0: i32 = 1008;
const H0: i32 = 256;
const X: i32 = 36;
const Y: i32 = 166;
const SS: i32 = 2;
const STRIDE: usize = (SS * W0) as usize;
const N: usize = STRIDE * (SS * H0) as usize;

#[derive(Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}
impl Rect {
    fn area(self) -> Area {
        (
            X + (self.x - self.w / 2.).round() as i32,
            Y + (self.y - self.h / 2.).round() as i32,
            self.w.round() as i32,
            self.h.round() as i32,
        )
    }
}
struct Projection {
    scale: f32,
    cos: f32,
    sin: f32,
}
impl Projection {
    fn new(angle: u8) -> Self {
        let (sin, cos) = (angle as f32).to_radians().sin_cos();
        let scale = (972. / WIDTH).min(246. / (DEPTH * cos + 15. * sin));
        Self { scale, cos, sin }
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, z: f32) -> Rect {
        Rect {
            x: 504. + x * self.scale,
            y: 124. + (y * self.cos + (4. - z) * self.sin) * self.scale,
            w: w * self.scale,
            h: h * self.scale * self.cos,
        }
    }
    fn key(&self, k: &Key) -> Cap {
        // ISO Caps is 1.75u. Return has a 1.5u head and a 1.25u stem.
        // Leave the original model intact for existing gradient and ripple origins.
        let mut x = k.x as f32 / 4.;
        if x >= 19. {
            x -= 0.5;
        } else if x >= 15.5 {
            x -= 0.25;
        }
        if k.y == 3 && k.x > 0 && k.x < 60 {
            x += 0.25;
        }
        let width = if k.id == 57 {
            1.75
        } else {
            k.width as f32 / 4.
        };
        let h = k.height as f32;
        let y = if k.y == 0 { 0. } else { k.y as f32 + 0.25 };
        let cx = (x + width / 2. - 11.25) * PITCH;
        let cy = (y + h / 2. - 3.05) * PITCH;
        let z = [11.6, 11.3, 10.4, 9.7, 10.1, 10.8][k.y as usize];
        let base = self.rect(cx, cy, width * PITCH - 1.05, h * PITCH - 1.05, 0.);
        let top = self.rect(cx, cy, width * PITCH - 4.9, h * PITCH - 4.3, z);
        // The top of the next row occludes the front wall at higher angles.
        let mut hit = self.rect(cx, cy, width * PITCH - 0.8, h * PITCH - 0.8, 10.6);
        if k.y + k.height == 6 || k.y == 0 || matches!(k.id, 76..=78) {
            let extension = ((base.y + base.h / 2.) - (hit.y + hit.h / 2.)).min(if k.y == 0 {
                0.23 * PITCH * self.cos * self.scale
            } else {
                f32::MAX
            });
            hit.y += extension / 2.;
            hit.h += extension;
        }
        Cap {
            id: k.id,
            label: k.label,
            base,
            top,
            hit,
            notch: if k.id == 40 {
                self.scale * PITCH * 0.25
            } else {
                0.
            },
        }
    }
}
struct Cap {
    id: usize,
    label: &'static str,
    base: Rect,
    top: Rect,
    hit: Rect,
    notch: f32,
}
impl Cap {
    fn step(&self) -> Option<(f32, f32)> {
        // The lower stem is behind the adjacent ISO key. Clip the hidden
        // inside wall so it cannot steal pointer hits at steep angles.
        (self.notch > 0.).then_some((self.top.y, self.notch))
    }
    fn hits(&self) -> [Area; 2] {
        let (x, y, w, h) = self.hit.area();
        if self.notch == 0. {
            return [(x, y, w, h), (0, 0, 0, 0)];
        }
        let n = self.notch.round() as i32;
        [(x, y, w, h / 2), (x + n, y + h / 2, w - n, h - h / 2)]
    }
    fn legend(&self, p: &Paint, ink: u32) {
        let (x, y, w, h) = self.top.area();
        let (text, size) = match self.id {
            41 => ("ESC", 11),
            42 => ("⟵", 16),
            43 => ("⇥", 17),
            44 => ("━", 13),
            40 | 88 => ("↵", 17),
            57 => ("CAPS", 11),
            225 | 229 => ("⇧", 17),
            224 | 228 => ("CTRL", 10),
            226 => ("ALT", 11),
            230 => ("ALT GR", 9),
            70 => ("PRT", 10),
            71 => ("SCR", 10),
            72 => ("PAUSE", 8),
            73 => ("INS", 10),
            74 => ("HOME", 9),
            75 => ("PGUP", 9),
            76 => ("DEL", 10),
            77 => ("END", 10),
            78 => ("PGDN", 9),
            83 => ("NUM", 10),
            227 | 231 => {
                let d = (h / 5).clamp(3, 5);
                for i in 0..4 {
                    p.fill(
                        (
                            x + w / 2 - d + (d + 1) * (i % 2),
                            y + h / 3 - d + (d + 1) * (i / 2),
                            d,
                            d,
                        ),
                        ink,
                        0,
                    );
                }
                return;
            }
            240 => ("◎", 16),
            30 => ("1 !", 12),
            31 => ("2 @", 11),
            32 => ("3 £", 11),
            33 => ("4 $", 11),
            34 => ("5 %", 11),
            35 => ("6 &", 11),
            36 => ("7 /", 12),
            37 => ("8 (", 12),
            38 => ("9 )", 12),
            39 => ("0 =", 11),
            51 => ("Ö Ø", 11),
            52 => ("Ä Æ", 11),
            100 => ("< >", 11),
            54 => (", ;", 13),
            55 => (". :", 13),
            56 => ("- _", 12),
            58..=69 => (self.label, 11),
            79..=82 => (self.label, 16),
            _ => (self.label, 14),
        };
        let size = if w < 26 && text.len() > 2 {
            size - 1
        } else {
            size
        };
        let cy = if matches!(self.id, 40 | 87 | 88) {
            y + h / 2
        } else {
            y + h * 41 / 100
        };
        let n = self.notch.round() as i32;
        p.label(
            (x + n - 1, cy - size / 2 - 2, w - n + 2, size + 4),
            text,
            size,
            ink,
            true,
        );
    }
}

// One cached 16-bit index per subpixel. The high byte selects a switch and
// the low byte describes material and light intensity. No meshes or bitmaps
// are loaded. Only the small material palette changes during animation.
pub(super) struct Board {
    pub angle: u8,
    caps: Vec<Cap>,
    map: Vec<u16>,
    lut: Vec<u32>,
    rgb: Vec<u32>,
    deck: Rect,
}
impl Board {
    pub fn new(angle: u8) -> Self {
        let cam = Projection::new(angle);
        let caps: Vec<_> = layout().iter().map(|k| cam.key(k)).collect();
        let deck = cam.rect(9.25 * PITCH, -2.65 * PITCH, 74., 18., 7.);
        let mut map = vec![0; N];
        // Anodised plate, lower lip and soft light spill on the exposed metal.
        let plate = cam.rect(0., 0., WIDTH, DEPTH, 0.);
        let mut lip = plate;
        lip.y += cam.sin * cam.scale * 7.;
        raster(&mut map, lip, None, 8., |_, v, _| 12 + (v * 8.) as u16);
        raster(&mut map, plate, None, 9., |u, v, edge| {
            let highlight = if edge < 0.9 { 23. } else { 0. };
            (39. + highlight + 13. * (1. - u) - 9. * v) as u16
        });
        for k in &caps {
            let mut halo = k.base;
            halo.w += 26.;
            halo.h += 22.;
            raster(&mut map, halo, None, 10., |u, v, _| {
                let dx = ((u - 0.5).abs() * halo.w - k.base.w / 2.).max(0.);
                let dy = ((v - 0.5).abs() * halo.h - k.base.h / 2.).max(0.);
                let fall = (1. - (dx * dx + dy * dy) / 155.).clamp(0., 1.);
                ((k.id as u16) << 8) + 1 + (fall * fall * 43.) as u16
            });
        }
        // Painter's order matters for the two-row caps at oblique angles.
        for k in &caps {
            let id = (k.id as u16) << 8;
            let mut shadow = k.base;
            shadow.y += 1.2;
            raster(&mut map, shadow, k.step(), 3., |_, _, _| id + 45);
            // Stack contours of a tapered cap. The lower skirt is translucent,
            // the upper lip and slightly dished crown are dark.
            let steps = ((k.base.y - k.top.y) * 2.).ceil() as i32 + 5;
            for step in 0..steps {
                let f = step as f32 / steps as f32;
                let b = k.base;
                let t = k.top;
                let r = Rect {
                    x: b.x,
                    y: b.y + (t.y - b.y) * f,
                    w: b.w + (t.w - b.w) * f,
                    h: b.h + (t.h - b.h) * f,
                };
                raster(&mut map, r, k.step(), 3., |u, v, _| {
                    if f > 0.79 {
                        return id + 140 + (f * 12. + u * 4.) as u16;
                    }
                    let side = (2. * u - 1.).abs();
                    let light = 0.41 + 0.27 * (1. - f) + 0.20 * (1. - side * side) + 0.12 * v;
                    id + 46 + (light * 90.) as u16
                });
            }
            raster(&mut map, k.top, k.step(), 3., |u, v, edge| {
                let soft = 9. * (2. * u - 1.).powi(2) + 6. * (1. - v);
                let rim = if edge < 0.72 {
                    if v < 0.3 { 34. } else { 11. }
                } else {
                    0.
                };
                id + if edge < 1.6 { 210 } else { 160 } + (soft + rim).min(45.) as u16
            });
        }
        let mut lut = vec![0; 65536];
        lut[0] = BG;
        for (i, pixel) in lut.iter_mut().enumerate().take(96).skip(1) {
            *pixel = (i as u32 * 0x010101) + 0x00020a;
        }
        Self {
            angle,
            caps,
            map,
            lut,
            rgb: vec![0; N],
            deck,
        }
    }
    // Use the actually visible part of each cap for pointer input. This also
    // disambiguates the stepped Return and the two-row numpad caps.
    pub fn pick(&self, x: i32, y: i32) -> Option<usize> {
        if !inside((X, Y, W0, H0), x, y) {
            return None;
        }
        let idx = ((y - Y) * SS + 1) as usize * STRIDE + ((x - X) * SS + 1) as usize;
        let material = self.map[idx];
        (material > 255 && material & 255 > 45).then_some((material >> 8) as usize)
    }
    pub fn controls(&self, controls: &mut Vec<(Area, Action)>) {
        for k in &self.caps {
            for a in k.hits() {
                if a.2 > 0 {
                    controls.push((a, Action::Key(k.id)));
                }
            }
        }
    }

    pub fn paint(
        &mut self,
        p: &Paint,
        frame: &Colors,
        selected: &[bool; 256],
        hover: Option<Action>,
        pixels: &[u8; 640],
        full: bool,
    ) {
        for k in &self.caps {
            let c = frame[k.id];
            let hot = hover == Some(Action::Key(k.id));
            let selected = selected[k.id];
            let pal = &mut self.lut[k.id * 256..][..256];
            let white = peak(c);
            let light_face = full && (c >> 16) * 3 + ((c >> 8) & 255) * 6 + (c & 255) > 1550;
            let ring = if light_face {
                0x161328
            } else if hot {
                0xffffff
            } else {
                0xe3fff9
            };
            for (i, pixel) in pal.iter_mut().enumerate() {
                *pixel = match i {
                    0..=44 => studio::mix(0x282a33, c, 0.72 * (i as f32 / 44.).powi(2)),
                    45 => studio::mix(0x12131a, c, 0.31),
                    46..=139 => {
                        let a = (i - 46) as f32 / 90.;
                        studio::mix(0x3e3d45, studio::mix(c, white, 0.28), a.clamp(0., 1.))
                    }
                    140..=159 => studio::mix(0x08090e, c, if full { 0.56 } else { 0.04 }),
                    _ if i >= 210 && (hot || selected) => ring,
                    _ => {
                        let b = if i >= 210 { i - 210 } else { i - 160 };
                        let top = 0x111218 + b as u32 * 0x010101;
                        if full {
                            studio::mix(c, 0xffffff, b as f32 / 320.)
                        } else {
                            studio::mix(
                                top,
                                c,
                                if hot {
                                    0.28
                                } else if selected {
                                    0.15
                                } else {
                                    0.026
                                },
                            )
                        }
                    }
                };
            }
        }
        for (dest, &idx) in self.rgb.iter_mut().zip(&self.map) {
            *dest = self.lut[idx as usize];
        }
        unsafe {
            let mut info = BITMAPINFO::default();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = W0 * SS;
            info.bmiHeader.biHeight = -H0 * SS;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biPlanes = 1;
            let old = SetStretchBltMode(p.dc, HALFTONE);
            SetBrushOrgEx(p.dc, 0, 0, null_mut());
            StretchDIBits(
                p.dc,
                p.n(X),
                p.n(Y),
                p.n(W0),
                p.n(H0),
                0,
                0,
                W0 * SS,
                H0 * SS,
                self.rgb.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
            SetStretchBltMode(p.dc, old);
        }
        for k in &self.caps {
            let c = frame[k.id];
            let ink = if full {
                if (c >> 16) * 3 + ((c >> 8) & 255) * 6 + (c & 255) > 1340 {
                    BG
                } else {
                    INK
                }
            } else {
                studio::mix(
                    0x9a9ba8,
                    studio::mix(c, peak(c), 0.72),
                    0.40 + 0.58 * ((peak(c) & 255) as f32 / 255.),
                )
            };
            k.legend(p, ink);
        }
        self.hardware(p, pixels);
    }
    fn hardware(&self, p: &Paint, pixels: &[u8; 640]) {
        let (x, y, w, h) = self.deck.area();
        let sw = w * 65 / 100;
        p.fill((x, y, sw, h), 0x111216, 6);
        p.fill((x + 2, y + 2, sw - 4, h - 4), 0x050608, 4);
        if pixels.iter().all(|v| *v == 0) {
            p.label((x, y, sw, h), "A P E X   P R O", 10, 0xd1d4e4, true);
        } else {
            // Match the draft's MSB-first raster in one GDI call. Each 128-bit
            // scanline is already DWORD aligned.
            unsafe {
                let fg = SetTextColor(p.dc, bgr(0x050608));
                let bg = SetBkColor(p.dc, bgr(INK));
                let bitmap = CreateBitmap(128, 40, 1, 1, pixels.as_ptr().cast());
                let src = CreateCompatibleDC(p.dc);
                let prev = SelectObject(src, bitmap);
                let old = SetStretchBltMode(p.dc, HALFTONE);
                SetBrushOrgEx(p.dc, 0, 0, null_mut());
                StretchBlt(
                    p.dc,
                    p.n(x + 5),
                    p.n(y + 3),
                    p.n(sw - 10),
                    p.n(h - 6),
                    src,
                    0,
                    0,
                    128,
                    40,
                    SRCCOPY,
                );
                SetStretchBltMode(p.dc, old);
                SelectObject(src, prev);
                DeleteDC(src);
                DeleteObject(bitmap);
                SetTextColor(p.dc, fg);
                SetBkColor(p.dc, bg);
            }
        }
        let x = x + sw + 6;
        let w = w - sw - 7;
        p.fill((x, y, w, h), 0x19191e, 7);
        p.fill((x + 3, y, w - 6, h / 2), 0x07080a, 4);
        for i in 0..w - 10 {
            p.fill(
                (x + 5 + i, y + 1, 1, h / 2 - 2),
                [0x1d1e26, 0x44464e, 0x818490, 0x37373e][i as usize % 4],
                0,
            );
        }
        p.fill((x + 3, y + h / 2 + 2, w - 6, h / 2 - 3), 0x09090d, 8);
        p.fill((x + w / 2 - 7, y + 3 * h / 4, 14, 2), 0xc7c8d8, 2);
    }
}
fn peak(c: u32) -> u32 {
    (c >> 16).max((c >> 8) & 255).max(c & 255) * 0x10101
}

fn raster(
    map: &mut [u16],
    r: Rect,
    notch: Option<(f32, f32)>,
    radius: f32,
    paint: impl Fn(f32, f32, f32) -> u16,
) {
    let s = SS as f32;
    let (left, right, top, bottom) = (
        r.x - r.w / 2.,
        r.x + r.w / 2.,
        r.y - r.h / 2.,
        r.y + r.h / 2.,
    );
    for j in ((top * s).round() as i32).max(0)..((bottom * s).round() as i32).min(SS * H0) {
        let y = (j as f32 + 0.5) / s;
        let dy = (y - top).min(bottom - y);
        let curve = if dy < radius {
            radius - (radius * radius - (radius - dy).powi(2)).max(0.).sqrt()
        } else {
            0.
        };
        let l = left
            + notch
                .filter(|(cut, _)| y > *cut)
                .map_or(0., |(_, amount)| amount)
            + curve;
        let rr = right - curve;
        let row = &mut map[j as usize * STRIDE..][..STRIDE];
        let first = ((l * s).round() as usize).min(STRIDE);
        let end = ((rr * s).round() as usize).min(STRIDE);
        for (i, dest) in row[first..end.max(first)].iter_mut().enumerate() {
            let x = ((first + i) as f32 + 0.5) / s;
            let edge = dy.min((x - l).min(rr - x));
            let value = paint((x - left) / r.w, (y - top) / r.h, edge);
            if value > 255
                && value & 255 <= 44
                && (*dest == 0 || (*dest > 255 && (*dest & 255) > (value & 255)))
            {
                continue;
            }
            *dest = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_scales_and_hits() {
        for angle in (0..=55).step_by(5) {
            let cam = Projection::new(angle);
            let caps: Vec<_> = layout().iter().map(|k| cam.key(k)).collect();
            let key = |id| caps.iter().find(|k| k.id == id).unwrap();
            assert!(((key(44).base.w + 1.05 * cam.scale) / cam.scale - 6.25 * PITCH).abs() < 0.001);
            assert!(((key(4).base.x - key(57).base.x) / cam.scale - 1.375 * PITCH).abs() < 0.001);
            let mut areas = Vec::new();
            for k in &caps {
                for (x, y, w, h) in k.hits() {
                    if w == 0 {
                        continue;
                    }
                    assert!(x >= X && x + w <= X + W0 && y >= Y && y + h <= Y + H0);
                    for &(i, a, b, c, d) in &areas {
                        assert!(
                            x + w <= a || a + c <= x || y + h <= b || b + d <= y,
                            "angle {angle} keys {} {i}",
                            k.id
                        );
                    }
                    areas.push((k.id, x, y, w, h));
                }
            }
        }
        for angle in [0, 40, 55] {
            let board = Board::new(angle);
            for k in &board.caps {
                let (x, y, w, h) = k.top.area();
                for dy in [h / 4, h * 3 / 4] {
                    assert_eq!(
                        board.pick(x + w / 2, y + dy),
                        Some(k.id),
                        "angle {angle} key {}",
                        k.id
                    );
                }
            }
            let enter = board.caps.iter().find(|k| k.id == 40).unwrap();
            let (x, y, _, h) = enter.top.area();
            assert_eq!(board.pick(x + 2, y + h / 4), Some(40));
            assert_ne!(board.pick(x + 2, y + h * 3 / 4), Some(40), "angle {angle}");
        }
    }
}
