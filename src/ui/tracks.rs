use super::*;
impl App {
    pub(super) fn track_data(&self) -> Option<(usize, usize, scene::Edit)> {
        let scene = self.studio.slot(self.slot);
        let id = if self.panel == 2 {
            scene.idle
        } else {
            scene.base
        };
        let r = self.library.entries.get(id.checked_sub(9)? as usize)?;
        let (kind, original) = r.template(id, self.group)?;
        let edit = scene
            .edits
            .iter()
            .find(|e| e.recipe == id && e.group == original.group)
            .copied()
            .unwrap_or(original);
        Some((kind, r.group_count(), edit))
    }
    pub(super) fn select_stop(&mut self, x: i32) {
        if let Some((_, _, e)) = self.track_data() {
            self.node = (0..e.len as usize)
                .min_by_key(|&j| (56 + 3 * e.stops[j].0 as i32 - x).abs())
                .unwrap_or(0);
            self.sliding = Some(false);
        }
    }
    pub(super) fn slide_stop(&mut self, x: i32) {
        if let Some((_, _, e)) = self.track_data()
            && self.node > 0
            && self.node < e.len as usize
        {
            let delta = ((x - 55).clamp(0, 765) / 3) - e.stops[self.node].0 as i32;
            if delta != 0 {
                self.adjust(4, delta);
            }
        }
    }
    pub(super) fn adjust(&mut self, code: u8, d: i32) {
        let Some((_, count, mut edit)) = self.track_data() else {
            return;
        };
        let n = edit.len as usize;
        let j = self.node.min(n - 1);
        let (pos, c) = edit.stops[j];
        match code {
            0 => {
                self.group = (self.group as i32 + d).rem_euclid(count as i32) as usize;
                self.node = 0;
                return;
            }
            1 => {
                self.node = (j as i32 + d).rem_euclid(n as i32) as usize;
                return;
            }
            2 => edit.period = (edit.period as i32 + d).clamp(0, 65535) as u16,
            3 => edit.wave = (edit.wave as i32 + d).clamp(-32768, 32767) as i16,
            4 if j > 0 => {
                let min = edit.stops[j - 1].0;
                let max = if j + 1 < n { edit.stops[j + 1].0 } else { 255 };
                edit.stops[j].0 = (pos as i32 + d).clamp(min as i32, max as i32) as u8;
            }
            5 => edit.stops[j].1 = d as u32,
            6 | 7 => {
                let shift = if code == 6 { 16 } else { 8 };
                let value = (((c >> shift) & 255) as i32 + d).clamp(0, 255) as u32;
                edit.stops[j].1 = (c & !(255 << shift)) | (value << shift);
            }
            8 if n < 24 => {
                let end = if j + 1 < n { edit.stops[j + 1].0 } else { 255 };
                if end.saturating_sub(pos) < 2 {
                    self.status = "Choose a stop with space to its right.".into();
                    return;
                }
                edit.stops.copy_within(j + 1..n, j + 2);
                edit.stops[j + 1] = (pos + (end - pos) / 2, c);
                edit.len += 1;
            }
            9 if n > 1 && j != 0 => {
                edit.stops.copy_within(j + 1..n, j);
                edit.stops[n - 1] = (0, 0);
                edit.len -= 1;
            }
            10 => {
                self.node = 0;
            }
            _ => return,
        }
        let all = &self.studio.slot(self.slot).edits;
        let Some(slot) = all
            .iter()
            .position(|x| x.recipe == edit.recipe && x.group == edit.group)
            .or_else(|| all.iter().position(|x| x.recipe == 0))
        else {
            self.status = "This design has 16 edited tracks. Reset a track to free a slot.".into();
            return;
        };
        if code != 10 && self.studio.slot(self.slot).edits[slot] == edit {
            return;
        }
        if self.sliding != Some(true) {
            self.checkpoint();
        }
        if self.sliding.is_some() {
            self.sliding = Some(true);
        }
        self.studio.slot_mut(self.slot).edits[slot] = if code == 10 {
            scene::Edit::default()
        } else {
            edit
        };
        if code == 8 {
            self.node = j + 1;
        } else if code == 9 {
            self.node = j - 1;
        }
    }
    fn pair(&mut self, p: &Paint, x: i32, y: i32, code: u8, label: &str, value: String) {
        p.label((x, y, 104, 34), label, 15, DIM, false);
        let step = match code {
            2 => 100,
            6 | 7 => 5,
            _ => 1,
        };
        self.button(
            p,
            (x + 104, y, 32, 34),
            "−",
            Action::Adjust(code, -step),
            false,
        );
        p.label((x + 137, y, 89, 34), &value, 14, INK, true);
        self.button(
            p,
            (x + 227, y, 32, 34),
            "+",
            Action::Adjust(code, step),
            false,
        );
    }
    pub(super) fn track_editor(&mut self, p: &Paint) {
        let Some((kind, count, edit)) = self.track_data() else {
            self.tracks = false;
            return;
        };
        let j = self.node.min(edit.len as usize - 1);
        let (pos, c) = edit.stops[j];
        let name = ["Foreground", "Mask", "Background"][kind];
        p.fill((36, 430, 1008, 197), PANEL, 20);
        self.pair(
            p,
            55,
            444,
            0,
            name,
            format!("{} / {}", self.group + 1, count),
        );
        self.pair(p, 55, 494, 2, "Cycle", format!("{} ms", edit.period));
        self.pair(p, 55, 544, 3, "Wavelength", edit.wave.to_string());
        self.pair(p, 351, 444, 1, "Stop", format!("{} / {}", j + 1, edit.len));
        self.pair(p, 351, 494, 4, "Position", format!("{pos} / 255"));
        self.button(
            p,
            (351, 544, 124, 34),
            "Insert after",
            Action::Adjust(8, 0),
            false,
        );
        self.button(
            p,
            (486, 544, 124, 34),
            "Remove",
            Action::Adjust(9, 0),
            false,
        );
        if kind == 1 {
            self.pair(p, 641, 444, 6, "Opacity", (c >> 16).to_string());
            self.pair(p, 641, 494, 7, "Brightness", ((c >> 8) & 255).to_string());
        } else {
            self.button(
                p,
                (641, 444, 253, 84),
                &format!("       Edit colour    #{c:06X}"),
                Action::Custom,
                false,
            );
            p.fill((663, 470, 32, 32), c, 30);
        }
        self.button(
            p,
            (641, 544, 253, 34),
            "Reset track",
            Action::Adjust(10, 0),
            false,
        );
        self.button(p, (917, 444, 110, 40), "Done", Action::Tracks, true);
        for x in 0..256 {
            let mut last = (0, edit.stops[0].1);
            let mut value = last.1;
            for &(q, v) in &edit.stops[1..edit.len as usize] {
                if x < q as i32 {
                    value =
                        studio::mix(last.1, v, (x - last.0 as i32) as f32 / (q - last.0) as f32);
                    break;
                }
                last = (q, v);
                value = v;
            }
            if kind == 1 {
                value = studio::mix(0x08080d, 0xc0adff, (value >> 16) as f32 / 255.);
            }
            p.fill((55 + x * 3, 596, 3, 12), value, 0);
        }
        self.controls.push(((48, 585, 784, 35), Action::SlideStop));
        for &(q, _) in &edit.stops[..edit.len as usize] {
            let x = 56 + q as i32 * 3;
            p.fill((x - 5, 591, 11, 22), 0x11111a, 6);
            p.fill((x - 3, 593, 7, 18), if q == pos { INK } else { DIM }, 4);
        }
        p.label((834, 585, 192, 32), "Drag a stop to move it", 14, DIM, true);
        self.transport(p)
    }
}
