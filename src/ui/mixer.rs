use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mix {
    Toggle,
    Pick(usize),
    Show(usize),
    Edit,
    New,
    Copy,
    Remove,
    Move(i8),
    Amount(i8),
    Select,
    Solo,
    Blend(i8),
}
impl App {
    pub(super) fn mix_action(&mut self, h: HWND, op: Mix) {
        use Mix::*;
        let i = self.slot;
        let n = self.studio.count();
        self.focus = None;
        self.hover = None;
        self.tracks = false;
        self.dynamics = false;
        self.node = 0;
        self.group = 0;
        match op {
            Toggle => {
                self.solo = false;
                self.mixer = !self.mixer;
            }
            Solo => {
                self.solo = !self.solo;
                self.status = if self.solo {
                    "Solo preview on black. USB output keeps the full mix."
                } else {
                    "Full mix preview."
                }
                .into();
            }
            Blend(dir) => {
                self.checkpoint();
                let a = self.studio.slot_mut(i);
                a.composite = (a.composite as i8 + dir).rem_euclid(scene::MODES.len() as i8) as u8;
                self.status =
                    "Blend affects Base and Idle. Set reaction blending in Colour & motion.".into();
            }
            Pick(j) if j < n => {
                self.slot = j;
                self.panel = 0;
            }
            Show(j) if j < n => {
                self.checkpoint();
                self.studio.enabled[j] ^= true;
            }
            New | Copy if n < 4 => {
                let mut a = scene::DEFAULT;
                if op == Copy {
                    a = *self.studio.slot(i);
                } else {
                    if !layout().iter().any(|k| self.selected[k.id]) {
                        self.status = "Choose some keys for the new layer first.".into();
                        return;
                    }
                    a.mask = [self.selected; 3];
                    a.base = 2 + n as u8;
                }
                self.checkpoint();
                self.studio.append(a);
                if op == Copy {
                    self.studio.amount[n] = self.studio.amount[i];
                }
                self.slot = n;
                self.panel = 0;
                self.status =
                    "Layer added on top. Choose Edit layer to customise its effects.".into();
                self.play(h);
            }
            Edit => {
                self.solo = false;
                self.mixer = false;
                self.panel = 0;
                self.status = if !self.studio.enabled[i] {
                    "This layer is hidden. Show it in Effect layers to see changes.".into()
                } else {
                    "Choose a base, reaction or idle effect for this layer.".into()
                };
            }
            Remove if n > 1 => {
                self.checkpoint();
                self.studio.remove(i);
                self.slot = i.min(n - 2);
                self.status = "Layer removed. Ctrl+Z restores it.".into();
            }
            Move(d) => {
                let j = i.saturating_add_signed(d as isize);
                if j < n && i != j {
                    self.checkpoint();
                    self.studio.swap(i, j);
                    self.slot = j;
                }
            }
            Amount(d) => {
                let value = self.studio.amount[i].saturating_add_signed(d).min(100);
                if value != self.studio.amount[i] {
                    self.checkpoint();
                    self.studio.amount[i] = value;
                }
            }
            Select => self.selected = self.studio.slot(i).mask[0],
            _ => (),
        }
    }
    pub(super) fn mixer_view(&mut self, p: &Paint) {
        use Mix::*;
        let n = self.studio.count();
        let i = self.slot;
        p.fill((36, 430, 657, 197), PANEL, 20);
        p.fill((705, 430, 339, 197), PANEL, 20);
        for j in (0..n).rev() {
            let y = 438 + 45 * (n - 1 - j) as i32;
            let a = *self.studio.slot(j);
            let visible = self.studio.enabled[j];
            let hot = self.hover == Some(Action::Mix(Pick(j)));
            let row = (91, y, 590, 41);
            if j == i || hot {
                p.fill(row, if j == i { 0x37304f } else { 0x282b35 }, 11);
            }
            let eye = (45, y, 42, 41);
            p.icon(
                eye,
                if visible { "\u{e7b3}" } else { "\u{ed1a}" },
                17,
                if visible { MINT } else { DIM },
            );
            self.controls.push((eye, Action::Mix(Show(j))));
            let ink = if visible { INK } else { DIM };
            p.label((96, y, 33, 41), &(j + 1).to_string(), 15, MINT, true);
            let mut sample = [0; 256];
            let mut a = a;
            a.composite = 0;
            a.render(&self.library, &self.events, self.time(), &mut sample);
            let mut colours = layout()
                .into_iter()
                .filter(|k| a.mask[0][k.id])
                .collect::<Vec<_>>();
            colours.sort_by_key(|k| k.x);
            for k in 0..8 {
                let colour = colours
                    .get(k * colours.len() / 8)
                    .map_or(0, |key| sample[key.id]);
                p.fill((137 + 8 * k as i32, y + 12, 7, 17), colour, 3);
            }
            let name = if a.base == 0 {
                "Pass through".to_owned()
            } else {
                self.recipe_name(a.base)
            };
            p.label((216, y, 172, 41), &name, 16, ink, false);
            let react = ["", "Fade", "Line", "Ripple", "Flash"][a.kind as usize];
            let desc = match (a.kind, a.idle) {
                (0, 0) => "Base only".into(),
                (0, _) => "Idle".into(),
                (_, 0) => react.to_owned(),
                _ => format!("{react} + idle"),
            };
            p.label((394, y, 115, 41), &desc, 14, DIM, false);
            let count = colours.len();
            p.label((515, y, 89, 41), &format!("{count} keys"), 14, DIM, true);
            p.label(
                (604, y, 69, 41),
                &format!("{}%", self.studio.amount[j]),
                15,
                ink,
                true,
            );
            self.controls.push((row, Action::Mix(Pick(j))));
        }
        if n < 4 {
            self.button(
                p,
                (51, 440 + 45 * n as i32, 626, 37),
                "+  Add effect on selected keys",
                Action::Mix(New),
                false,
            );
        }
        self.button(
            p,
            (719, 440, 165, 36),
            "Edit layer",
            Action::Mix(Edit),
            true,
        );
        self.button(
            p,
            (891, 440, 139, 36),
            "Select keys",
            Action::Mix(Select),
            false,
        );
        self.button(p, (719, 480, 88, 31), "Solo", Action::Mix(Solo), self.solo);
        self.button(p, (813, 480, 36, 31), "‹", Action::Mix(Blend(-1)), false);
        self.button(
            p,
            (853, 480, 137, 31),
            scene::MODES[self.studio.slot(i).composite as usize],
            Action::Mix(Blend(1)),
            false,
        );
        self.button(p, (994, 480, 36, 31), "›", Action::Mix(Blend(1)), false);
        p.label((726, 515, 102, 30), "Opacity", 15, DIM, false);
        self.button(p, (840, 515, 38, 30), "−", Action::Mix(Amount(-5)), false);
        p.label(
            (881, 515, 107, 30),
            &format!("{}%", self.studio.amount[i]),
            16,
            INK,
            true,
        );
        self.button(p, (992, 515, 38, 30), "+", Action::Mix(Amount(5)), false);
        for (x, name, op, ok) in [
            (719, "Move up", Move(1), i + 1 < n),
            (877, "Move down", Move(-1), i > 0),
            (719, "Duplicate", Copy, n < 4),
            (877, "Remove", Remove, n > 1),
        ] {
            let area = (x, if matches!(op, Move(_)) { 550 } else { 586 }, 152, 31);
            if ok {
                self.button(p, area, name, Action::Mix(op), false);
            } else {
                p.label(area, name, 15, 0x818397, true);
            }
        }
        self.transport(p)
    }
}
