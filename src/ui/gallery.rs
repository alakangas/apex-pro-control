use super::*;
impl App {
    pub(super) fn close_gallery(&mut self, h: HWND) {
        self.gallery = None;
        self.hover = None;
        self.focus = None;
        unsafe {
            KillTimer(h, 5);
        }
    }
    pub(super) fn audition(&self, id: u8, idle: bool, ms: u64) -> Colors {
        let mut copy = self.studio.clone();
        copy.enabled[self.slot] = true;
        let a = copy.slot_mut(self.slot);
        if !idle || id != 0 {
            a.base = id;
            if idle {
                a.mask[0] = a.mask[2];
            }
        }
        a.kind = 0;
        a.idle = 0;
        let mut events = scene::Events::default();
        for (i, key) in [26, 4, 22, 7, 44, 40, 82, 80].iter().enumerate() {
            let age = (ms + i as u64 * 260) % 2100;
            if age < 1500 && age <= ms {
                events.hit(ms - age, *key);
            }
        }
        copy.render(ms, &self.library, &events)
    }
    pub(super) fn gallery_view(&mut self, p: &Paint) {
        let Some((idle, page, start)) = self.gallery else {
            return;
        };
        let count = scene::BUILTINS.len() + self.library.entries.len();
        let pages = count.div_ceil(9);
        let ms = start.elapsed().as_millis() as u64;
        let name = if idle { "Idle scenes" } else { "Base scenes" };
        p.fill((36, 430, 200, 197), PANEL, 20);
        p.label((51, 442, 168, 30), name, 19, INK, true);
        p.label(
            (51, 479, 168, 30),
            &format!("Page {} of {}", page + 1, pages),
            15,
            DIM,
            true,
        );
        if pages > 1 {
            self.button(p, (49, 521, 80, 36), "Previous", Action::Browse(-1), false);
            self.button(p, (141, 521, 80, 36), "Next", Action::Browse(1), false);
        }
        self.button(p, (49, 572, 172, 40), "Cancel", Action::CancelBrowse, false);
        let mask = self.studio.slot(self.slot).mask[if idle { 2 } else { 0 }];
        let mut keys = layout();
        keys.retain(|k| mask[k.id]);
        keys.sort_by_key(|k| k.x * 2 + k.width);
        for i in 0..9 {
            let id = page * 9 + i;
            if id >= count {
                break;
            }
            let id = id as u8;
            let x = 248 + (i % 3) as i32 * 268;
            let y = 430 + (i / 3) as i32 * 68;
            let a = (x, y, 260, 61);
            let current = if idle {
                self.studio.slot(self.slot).idle
            } else {
                self.studio.slot(self.slot).base
            };
            let hot = self.hover == Some(Action::Choose(id));
            p.fill(a, if hot { 0x413660 } else { PANEL }, 15);
            let title = if idle && id == 0 {
                "No idle change".into()
            } else {
                self.recipe_name(id)
            };
            p.label(
                (x + 14, y + 3, 210, 29),
                &title,
                16,
                if hot || current == id { MINT } else { INK },
                false,
            );
            if current == id {
                p.icon((x + 222, y + 4, 28, 26), "\u{e73e}", 15, MINT);
            }
            let frame = self.audition(id, idle, ms);
            for j in 0..21 {
                let c = keys.get(j * keys.len() / 21).map_or(0, |k| frame[k.id]);
                p.fill((x + 14 + j as i32 * 11, y + 36, 10, 13), c, 3);
            }
            self.controls.push((a, Action::Choose(id)));
        }
        p.label((36,637,1008,42),"Hover to preview on the keyboard above. Click to use a scene. Esc cancels. No USB output.",16,DIM,true);
    }
    pub(super) fn transport(&mut self, p: &Paint) {
        let ms = self.time();
        let live = self.stream.is_some();
        let active = self.playing.is_some();
        if live {
            self.button(p, (36, 638, 124, 41), "Restart", Action::Restart, false);
            p.label((168, 638, 62, 41), "LIVE", 15, MINT, true);
        } else {
            self.button(
                p,
                (36, 638, 124, 41),
                if active { "Pause" } else { "Play preview" },
                Action::Play,
                active,
            );
            self.button(p, (168, 638, 62, 41), "+0.1 s", Action::StepTime, false);
        }
        p.fill((244, 656, 346, 5), 0x383949, 4);
        let w = ((ms % 12000) * 346 / 12000) as i32;
        let tint = if live { 0x68e4c2 } else { MINT };
        if w > 0 {
            p.fill((244, 656, w, 5), tint, 5)
        }
        p.fill((238 + w, 652, 13, 13), tint, 13);
        if !live {
            self.controls.push(((235, 639, 363, 39), Action::Seek));
        }
        p.label(
            (599, 638, 91, 41),
            &format!("{:.1} s", ms as f64 / 1000.),
            15,
            tint,
            true,
        );
        self.button(
            p,
            (695, 638, 111, 41),
            if self.glow {
                "Key labels"
            } else {
                "Full colour"
            },
            Action::Glow,
            self.glow,
        );
        self.button(
            p,
            (816, 638, 228, 41),
            if live {
                "Stop and restore RGB"
            } else {
                "Play on keyboard"
            },
            Action::Stream,
            true,
        );
    }
}
