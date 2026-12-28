use super::*;
use windows_sys::Win32::System::{DataExchange::*, Memory::*};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pick {
    Sample(usize),
    Field,
    Hue,
    Channel(usize),
    Hex,
    Reset,
    Recent(u32),
    Accept,
    Cancel,
}
pub(super) struct Picker {
    colour: u32,
    original: u32,
    pub(super) hue: f32,
    pub(super) sat: f32,
    pub(super) value: f32,
    hex: String,
    replace: bool,
    pub drag: Option<Pick>,
}
pub(super) fn hsv(h: f32, s: f32, v: f32) -> u32 {
    let f = |i: f32| {
        let k = (i + h * 6.).rem_euclid(6.);
        (255. * v * (1. - s * k.min(4. - k).clamp(0., 1.))).round() as u32
    };
    (f(5.) << 16) | (f(3.) << 8) | f(1.)
}
impl Picker {
    pub fn new(c: u32) -> Self {
        let mut a = Self {
            colour: c,
            original: c,
            hue: 0.,
            sat: 0.,
            value: 0.,
            hex: String::new(),
            replace: true,
            drag: None,
        };
        a.set(c);
        a
    }
    fn set(&mut self, c: u32) {
        self.colour = c;
        self.hex = format!("{c:06X}");
        self.replace = true;
        let [_, r, g, b] = c.to_be_bytes().map(f32::from);
        let v = r.max(g).max(b);
        let d = v - r.min(g).min(b);
        if d > 0. {
            self.hue = (if v == r {
                (g - b) / d
            } else if v == g {
                2. + (b - r) / d
            } else {
                4. + (r - g) / d
            })
            .rem_euclid(6.)
                / 6.;
        }
        self.sat = if v == 0. { 0. } else { d / v };
        self.value = v / 255.;
    }
    pub fn input(&mut self, c: char) {
        if c == '\u{8}' {
            self.hex.pop();
            self.replace = false;
            return;
        }
        if c == '#' {
            self.hex.clear();
            self.replace = false;
            return;
        }
        if !c.is_ascii_hexdigit() {
            return;
        }
        if self.replace {
            self.hex.clear();
            self.replace = false;
        }
        if self.hex.len() < 6 {
            self.hex.push(c.to_ascii_uppercase());
        }
        if self.hex.len() == 6 {
            self.set(u32::from_str_radix(&self.hex, 16).unwrap());
        }
    }
    pub fn slide(&mut self, x: i32, y: i32) {
        let Some(op) = self.drag else { return };
        match op {
            Pick::Sample(i) => {
                let x0 = 53 + (i % 4) as i32 * 246;
                let b = studio::Brush {
                    ramp: None,
                    mode: 3,
                    preset: i,
                    direction: 0,
                    stops: [0; 2],
                };
                self.set(b.sample((x - x0) as f32 / 227.));
                return;
            }
            Pick::Field => {
                self.sat = (x - 56).clamp(0, 359) as f32 / 359.;
                self.value = 1. - (y - 450).clamp(0, 169) as f32 / 169.;
            }
            Pick::Hue => self.hue = (x - 56).clamp(0, 359) as f32 / 359.,
            Pick::Channel(i) => {
                let shift = 16 - i * 8;
                let v = ((x - 517).clamp(0, 206) * 255 + 103) / 206;
                self.set((self.colour & !(255 << shift)) | ((v as u32) << shift));
                return;
            }
            _ => return,
        }
        self.colour = hsv(self.hue, self.sat, self.value);
        self.hex = format!("{:06X}", self.colour);
        self.replace = true;
    }
}
// The clipboard is only inspected on Ctrl+V in the colour panel.
pub(super) fn pasted_hex(h: HWND) -> Option<u32> {
    unsafe {
        if OpenClipboard(h) == 0 {
            return None;
        }
        let data = GetClipboardData(13);
        let mut result = None;
        if !data.is_null() {
            let len = (GlobalSize(data) / 2).min(16);
            let ptr = GlobalLock(data) as *const u16;
            if !ptr.is_null() {
                let chars = std::slice::from_raw_parts(ptr, len);
                if let Some(end) = chars.iter().position(|v| *v == 0) {
                    let text = String::from_utf16_lossy(&chars[..end]);
                    let hex = text.trim().strip_prefix('#').unwrap_or(text.trim());
                    if hex.len() == 6 && hex.bytes().all(|c| c.is_ascii_hexdigit()) {
                        result = u32::from_str_radix(hex, 16).ok();
                    }
                }
                GlobalUnlock(data);
            }
        }
        CloseClipboard();
        result
    }
}
impl App {
    pub(super) fn begin_colour(&mut self) {
        let a = self.studio.slot(self.slot);
        let c = if !self.effect_picker {
            self.brush.colour(self.stop)
        } else if self.tracks {
            self.track_data()
                .map_or(0, |(_, _, e)| e.stops[self.node.min(e.stops.len() - 1)].1)
        } else if self.panel == 3 {
            a.stops[self.gradient_stop]
        } else if self.reaction_target && self.panel == 1 {
            a.end_tint
        } else {
            a.tint
        };
        self.picker = Some(Picker::new(c));
        self.focus = None;
        self.hover = None;
    }
    pub(super) fn preview_colour(&self, copy: &mut studio::Studio) {
        let Some(pick) = &self.picker else { return };
        let c = pick.colour;
        let a = copy.slot_mut(self.slot);
        if !self.effect_picker {
            let mut brush = self.brush;
            brush.modernize(a);
            brush.set_colour(self.stop, c);
            brush.apply(copy.layer_mut(self.slot), &self.selected);
        } else if self.tracks {
            if let Some(part) = self.edit_part(copy) {
                let j = self.node.min(part.stops.len() - 1);
                part.stops[j].1 = c;
            }
        } else if self.panel == 3 {
            a.stops[self.gradient_stop] = c;
            if !self.reaction_target && self.brush.mode >= 4 && a.base == 0 {
                self.brush.apply(copy.layer_mut(self.slot), &self.selected);
            } else if a.colour_mode != 2 || a.kind == 0 {
                a.base = 8;
            }
        } else if self.reaction_target && self.panel == 1 {
            a.end_tint = c;
            a.colour_mode = 1;
        } else {
            a.tint = c;
        }
    }
    pub(super) fn choose_colour(&mut self, h: HWND, op: Pick) {
        use Pick::*;
        let Some(a) = self.picker.as_mut() else {
            return;
        };
        match op {
            Cancel => self.picker = None,
            Accept if a.hex.len() == 6 => {
                let c = a.colour;
                self.picker = None;
                self.recent.retain(|v| *v != c);
                self.recent.insert(0, c);
                self.recent.truncate(5);
                let action = if !self.effect_picker {
                    Action::Color(c)
                } else if self.tracks {
                    Action::Adjust(Op::Colour, c as i32)
                } else {
                    Action::Tint(c)
                };
                self.action(h, action);
            }
            Accept => return,
            Reset => a.set(a.original),
            Hex => a.replace = true,
            Recent(c) => a.set(c),
            _ => a.drag = Some(op),
        }
        self.hover = None;
        self.focus = None;
    }
    pub(super) fn colour_view(&mut self, p: &Paint) {
        use Pick::*;
        let a = self.picker.as_ref().unwrap();
        let c = a.colour;
        self.controls.clear();
        p.fill((36, 430, 400, 249), PANEL, 20);
        p.fill((448, 430, 340, 249), PANEL, 20);
        p.fill((800, 430, 244, 249), PANEL, 20);
        let mut field = Vec::with_capacity(360 * 170);
        for y in 0..170 {
            for x in 0..360 {
                field.push(hsv(a.hue, x as f32 / 359., 1. - y as f32 / 169.));
            }
        }
        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = 360;
        info.bmiHeader.biHeight = -170;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biPlanes = 1;
        unsafe {
            StretchDIBits(
                p.dc,
                p.n(56),
                p.n(450),
                p.n(360),
                p.n(170),
                0,
                0,
                360,
                170,
                field.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
        let x = 56 + (359. * a.sat).round() as i32;
        let y = 450 + (169. * (1. - a.value)).round() as i32;
        p.fill((x - 8, y - 8, 16, 16), BG, 16);
        p.fill((x - 7, y - 7, 14, 14), INK, 14);
        p.fill((x - 5, y - 5, 10, 10), c, 10);
        self.controls
            .push(((56, 450, 360, 170), Action::Pick(Field)));
        for i in 0..360 {
            p.fill((56 + i, 638, 1, 20), hsv(i as f32 / 359., 1., 1.), 0);
        }
        let x = 56 + (a.hue * 359.).round() as i32;
        p.fill((x - 4, 634, 8, 28), BG, 7);
        p.fill((x - 2, 636, 4, 24), INK, 4);
        self.controls.push(((53, 631, 367, 32), Action::Pick(Hue)));
        p.label((470, 447, 76, 37), "Hex", 16, DIM, false);
        p.fill(
            (520, 445, 247, 41),
            if a.hex.len() == 6 { MINT } else { 0xffb16c },
            12,
        );
        p.fill((521, 446, 245, 39), 0x21222e, 11);
        p.label(
            (525, 445, 235, 41),
            &format!("#{}{}", a.hex, "_".repeat(6 - a.hex.len())),
            19,
            INK,
            true,
        );
        self.controls.push(((520, 445, 247, 41), Action::Pick(Hex)));
        for (i, name) in ["R", "G", "B"].iter().enumerate() {
            let y = 505 + 42 * i as i32;
            let shift = 16 - i * 8;
            let v = (c >> shift) & 255;
            p.label((470, y, 26, 28), name, 16, DIM, false);
            p.label((729, y, 46, 28), &v.to_string(), 15, INK, true);
            for j in 0..207 {
                p.fill(
                    (517 + j, y + 8, 1, 12),
                    (c & !(255 << shift)) | (((j * 255 / 206) as u32) << shift),
                    0,
                );
            }
            let x = 517 + (v as i32 * 206 + 127) / 255;
            p.fill((x - 4, y + 2, 8, 24), BG, 6);
            p.fill((x - 2, y + 4, 4, 20), INK, 4);
            self.controls
                .push(((510, y - 3, 220, 34), Action::Pick(Channel(i))));
        }
        p.label(
            (460, 632, 320, 31),
            "Type six hex digits or paste with Ctrl+V",
            14,
            DIM,
            true,
        );
        p.label((816, 443, 99, 29), "Original", 14, DIM, true);
        p.label((926, 443, 99, 29), "New", 14, DIM, true);
        p.fill((819, 477, 99, 47), a.original, 12);
        p.fill((926, 477, 99, 47), c, 12);
        self.controls
            .push(((819, 477, 99, 47), Action::Pick(Reset)));
        p.label(
            (819, 535, 198, 28),
            if self.recent.is_empty() {
                "Quick colours"
            } else {
                "Recent colours"
            },
            15,
            DIM,
            false,
        );
        for (i, &v) in self
            .recent
            .iter()
            .chain([0xff0000, 0x00ff00, 0x0000ff, 0xffffff, 0].iter())
            .take(5)
            .enumerate()
        {
            let area = (822 + i as i32 * 43, 570, 30, 30);
            p.fill(area, v, 30);
            self.controls.push((area, Action::Pick(Recent(v))));
        }
        self.button(p, (815, 624, 90, 38), "Cancel", Action::Pick(Cancel), false);
        self.button(
            p,
            (913, 624, 115, 38),
            "Use colour",
            Action::Pick(Accept),
            true,
        );
        p.fill((36, 688, 1008, 148), PANEL, 18);
        p.label(
            (52, 695, 948, 30),
            "Sample a colour from a preset",
            16,
            INK,
            false,
        );
        for (i, (name, _)) in studio::PALETTES.iter().enumerate() {
            let x = 53 + (i % 4) as i32 * 246;
            let y = 727 + (i / 4) as i32 * 51;
            p.label((x, y, 229, 22), name, 14, DIM, false);
            let mut brush = self.brush;
            brush.mode = 3;
            brush.preset = i;
            for j in 0..228 {
                p.fill((x + j, y + 24, 1, 16), brush.sample(j as f32 / 227.), 0);
            }
            self.controls
                .push(((x, y + 22, 228, 21), Action::Pick(Pick::Sample(i))));
        }
    }
}
#[test]
fn exact_colour_input() {
    let mut a = Picker::new(0);
    for c in "#ff646e".chars() {
        a.input(c);
    }
    assert_eq!(a.colour, 0xff646e);
    for c in [
        0xff646e, 0, 0xffffff, 0x35485a, 0xff00ff, 0xffff00, 0x00ffff,
    ] {
        a.set(c);
        assert_eq!(hsv(a.hue, a.sat, a.value), c);
    }
}
