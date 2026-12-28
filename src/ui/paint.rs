use super::*;

impl App {
    pub(super) fn paint_editor(&mut self, p: &Paint) {
        p.fill((36, 430, 535, 197), PANEL, 20);
        p.fill((583, 430, 461, 197), PANEL, 20);
        if self.studio.slot(self.slot).base != 0 {
            self.button(p, (50, 441, 110, 32), "Use paint", Action::UsePaint, true);
        } else {
            p.label((53, 441, 95, 31), "Colour", 18, INK, false);
        }
        for (i, name) in ["Solid", "Linear", "Radial", "Presets"].iter().enumerate() {
            self.button(
                p,
                (170 + i as i32 * 97, 441, 94, 32),
                name,
                Action::Mode(i),
                self.brush.mode == i,
            );
        }
        if self.brush.mode == 3 {
            for (i, (name, _)) in studio::PALETTES.iter().enumerate() {
                let x = 51 + (i % 4) as i32 * 126;
                let y = 480 + (i / 4) as i32 * 40;
                let area = (x, y, 121, 37);
                if self.brush.preset == i || self.hover == Some(Action::Preset(i)) {
                    p.fill(area, 0x353048, 8);
                }
                p.label((x, y, 121, 23), name, 14, INK, true);
                let mut sample = self.brush;
                sample.preset = i;
                for t in 0..34 {
                    p.fill(
                        (x + 9 + t * 3, y + 25, 3, 6),
                        sample.sample(t as f32 / 33.),
                        0,
                    );
                }
                self.controls.push((area, Action::Preset(i)));
            }
        } else {
            for i in 0..if self.brush.mode == 0 { 1 } else { 2 } {
                let x = 52 + i as i32 * 132;
                let c = self.brush.stops[i];
                self.button(
                    p,
                    (x, 483, 126, 33),
                    &format!("     #{c:06X}"),
                    Action::Stop(i),
                    self.stop == i,
                );
                p.fill((x + 9, 490, 19, 19), c, 18);
            }
            self.button(
                p,
                (318, 483, 137, 33),
                "Custom colour",
                Action::Custom,
                false,
            );
            self.button(p, (462, 483, 92, 33), "Black", Action::Color(0), false);
            for (i, c) in PALETTE.iter().enumerate() {
                let a = (57 + i as i32 * 51, 526, 30, 30);
                p.fill(a, *c, 30);
                self.controls.push((a, Action::Color(*c)));
            }
        }
        for i in 0..166 {
            p.fill(
                (54 + i * 3, 564, 3, 6),
                self.brush.sample(i as f32 / 165.),
                0,
            );
        }
        if matches!(self.brush.mode, 1 | 3) {
            for (i, name) in ["Across", "Down", "Diagonal", "Rising"].iter().enumerate() {
                self.button(
                    p,
                    (51 + i as i32 * 90, 581, 87, 33),
                    name,
                    Action::Direction(i),
                    self.brush.direction == i,
                );
            }
        } else {
            p.label(
                (54, 581, 345, 33),
                "Hover to try a colour. Click to keep it.",
                14,
                DIM,
                false,
            );
        }
        self.button(p, (416, 581, 138, 33), "Fill selection", Action::Fill, true);
        p.label((600, 441, 120, 31), "Motion", 18, INK, false);
        let l = self.studio.layer(self.slot);
        let (effect, period, reverse) = (l.effect, l.period, l.reverse);
        let duration = period as u64 * 1000;
        if effect != 0 {
            let w = (self.time() % duration * 264 / duration) as i32;
            p.fill((751, 456, 264, 3), 0x383949, 3);
            p.fill((750 + w, 452, 10, 10), MINT, 10);
        }
        for (i, title) in ["Still", "Breathe", "Across", "Down", "Ripple"]
            .iter()
            .enumerate()
        {
            self.button(
                p,
                (598 + i as i32 * 87, 480, 84, 34),
                title,
                Action::Effect(i as u8),
                effect == i as u8,
            );
        }
        p.label((601, 525, 81, 32), "Cycle", 15, DIM, false);
        self.button(p, (679, 525, 38, 32), "−", Action::Period(-1), false);
        p.label((720, 525, 94, 32), &format!("{period} sec"), 16, INK, true);
        self.button(p, (817, 525, 38, 32), "+", Action::Period(1), false);
        self.button(p, (877, 525, 150, 32), "Reverse", Action::Reverse, reverse);
        self.slider(
            p,
            1,
            (602, 571, 420),
            "Keyboard brightness",
            self.studio.brightness,
        );
        self.transport(p)
    }
}
