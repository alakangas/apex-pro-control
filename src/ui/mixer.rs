use super::*;
const ROWS: usize = 6;
const TOP: i32 = 139;
const STEP: i32 = 52;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mix {
    Pick(usize),
    New,
    Copy,
    Remove,
    Move(i8),
    Select,
    Solo,
    Blend(i8),
    Rename,
    Scroll(i8),
    Menu,
}
impl App {
    pub(super) fn layer_keys(&self, i: usize) -> [bool; 256] {
        let l = self.studio.layer(i);
        std::array::from_fn(|j| {
            l.paint[j] != studio::CLEAR
                || l.scene.base != 0 && l.scene.mask[0][j]
                || l.scene.kind != 0 && l.scene.mask[1][j]
                || l.scene.idle != 0 && l.scene.mask[2][j]
        })
    }
    pub(super) fn layer_name(&self, i: usize) -> String {
        let l = self.studio.layer(i);
        if !l.name.is_empty() {
            return l.name.clone();
        }
        if l.scene.base > 0 {
            return self.source_name(i, false);
        }
        if i == 0 {
            "Base".into()
        } else {
            format!("Layer {}", i + 1)
        }
    }
    pub(super) fn show_slot(&mut self) {
        let n = self.studio.count();
        self.slot = self.slot.min(n - 1);
        if let Some(brush) = self.studio.layer(self.slot).brush {
            self.brush = brush;
            self.brush.modernize(self.studio.slot(self.slot));
            self.stop = 0;
        }
        let pos = n - 1 - self.slot;
        self.row_offset = self
            .row_offset
            .min(pos)
            .max((pos + 1).saturating_sub(ROWS))
            .min(n.saturating_sub(ROWS));
        self.route = None;
        self.tracks = false;
        self.reaction_target = false;
        self.group = 0;
        self.node = 0;
        self.hover = None;
        self.focus = None;
    }
    pub(super) fn finish_name(&mut self, commit: bool) {
        if let Some(name) = self.rename.take()
            && commit
        {
            let trimmed = name.trim();
            if !trimmed.is_empty() && trimmed != self.layer_name(self.slot) {
                self.checkpoint();
                self.studio.layer_mut(self.slot).name = trimmed.to_owned();
            }
        }
        self.focus = None;
    }
    pub(super) fn move_to(&mut self, j: usize) {
        if j == self.slot || j >= self.studio.count() {
            return;
        }
        self.checkpoint();
        while self.slot != j {
            let next = if j < self.slot {
                self.slot - 1
            } else {
                self.slot + 1
            };
            self.studio.swap(self.slot, next);
            self.slot = next;
        }
        self.show_slot();
    }
    pub(super) fn row_index(&self, y: i32) -> usize {
        let n = self.studio.count();
        (n - 1).saturating_sub(
            self.row_offset + ((y - TOP).max(0) / STEP).min(ROWS as i32 - 1) as usize,
        )
    }
    pub(super) fn mix_action(&mut self, h: HWND, op: Mix) {
        use Mix::*;
        let i = self.slot;
        let n = self.studio.count();
        match op {
            Pick(j) if j < n => {
                self.slot = j;
                self.show_slot();
                self.status = format!("Editing {}", self.layer_name(j));
            }
            Solo => {
                self.solo = !self.solo;
                self.status = if self.solo {
                    "Solo • Only the selected layer is shown."
                } else {
                    "Showing the full stack."
                }
                .into();
            }
            Blend(dir) => {
                self.checkpoint();
                let a = self.studio.slot_mut(i);
                a.composite = (a.composite as i8 + dir).rem_euclid(scene::MODES.len() as i8) as u8;
            }
            New | Copy => {
                if n >= studio::MAX_LAYERS {
                    self.status = "This design has reached the layer limit.".into();
                    return;
                }
                let name = self.layer_name(i);
                self.checkpoint();
                self.studio.insert(i, op == Copy);
                self.slot = i + 1;
                self.show_slot();
                let layer = self.studio.layer_mut(self.slot);
                if op == Copy {
                    layer.name = format!("{} copy", name.chars().take(22).collect::<String>());
                } else {
                    layer.scene.mask = if self.selected.iter().any(|&v| v) {
                        [self.selected; 3]
                    } else {
                        [[true; 256]; 3]
                    };
                }
                self.status = if op == Copy {
                    "Layer duplicated. Edits are independent."
                } else {
                    "New transparent layer. Choose a colour or preset to paint the selection."
                }
                .into();
            }
            Remove if n > 1 => {
                self.checkpoint();
                self.studio.remove(i);
                self.show_slot();
                self.status = "Layer removed. Ctrl+Z restores it.".into();
            }
            Move(d) => self.move_to(i.saturating_add_signed(d as isize)),
            Rename => {
                self.show_slot();
                self.rename = Some(String::new());
                self.focus = None;
                self.status = "Type a layer name. Enter saves it and Esc cancels.".into();
            }
            Scroll(d) => {
                self.row_offset = self
                    .row_offset
                    .saturating_add_signed(d as isize)
                    .min(n.saturating_sub(ROWS));
                self.hover = None;
                self.focus = None;
            }
            Select => self.selected = self.layer_keys(i),
            Menu => unsafe {
                PostMessageW(h, WM_APP + 6, 0, 0);
            },
            _ => (),
        }
    }
    pub(super) fn rail(&mut self, p: &Paint) {
        use Mix::*;
        let n = self.studio.count();
        let i = self.slot;
        let blocked = self.picker.is_some() || self.gallery.is_some();
        let begin = self.controls.len();
        p.fill((1064, 80, 272, 548), PANEL, 20);
        p.label(
            (1081, 90, 116, 34),
            &format!("Layers   {n}"),
            18,
            INK,
            false,
        );
        self.button(p, (1223, 91, 99, 33), "+  Layer", Action::Mix(New), false);
        if n > ROWS {
            self.button(p, (1160, 91, 28, 33), "‹", Action::Mix(Scroll(-1)), false);
            self.button(p, (1190, 91, 28, 33), "›", Action::Mix(Scroll(1)), false);
        }
        p.fill((1078, 131, 244, 1), 0x343542, 0);
        let keys = layout();
        for (r, j) in (0..n).rev().skip(self.row_offset).take(ROWS).enumerate() {
            let y = TOP + STEP * r as i32;
            let l = self.studio.layer(j);
            let area = (1110, y, 209, 48);
            let active = j == i;
            let visible = l.visible;
            let target = self
                .move_row
                .is_some_and(|(from, to)| from != to && to == j);
            if active || target || self.hover == Some(Action::Mix(Pick(j))) {
                p.fill(
                    (1073, y, 249, 48),
                    if active { 0x38304f } else { 0x2a2a36 },
                    10,
                );
            }
            if active {
                p.fill((1074, y + 9, 3, 30), MINT, 3);
            }
            let mut sample = l.paint;
            for c in &mut sample {
                if *c == studio::CLEAR {
                    *c = 0;
                }
            }
            let mut a = l.scene;
            a.composite = 0;
            a.render_parts(
                &self.library,
                &self.events,
                self.time(),
                &mut sample,
                &l.local,
            );
            let mask = self.layer_keys(j);
            let mut ids = keys.iter().filter(|k| mask[k.id]).collect::<Vec<_>>();
            ids.sort_by_key(|k| k.x);
            let count = ids.len();
            if a.base == 0 && ids.iter().any(|k| l.paint[k.id] != studio::CLEAR) {
                ids.retain(|k| l.paint[k.id] != studio::CLEAR);
            }
            p.fill((1113, y + 8, 35, 32), 0x111117, 7);
            for t in 0..6 {
                let c = ids
                    .get(t * ids.len() / 6)
                    .map_or(if t % 2 == 0 { 0x40404a } else { 0x282832 }, |k| {
                        sample[k.id]
                    });
                p.fill((1116 + 5 * t as i32, y + 11, 5, 26), c, 1);
            }
            let name = self.layer_name(j);
            let motion = ["Steady", "Breathe", "Across", "Down", "Ripple"][l.effect as usize];
            let sub = if let Some(c) = &l.local[0]
                && l.scene.base == scene::LOCAL
            {
                format!(
                    "{count} keys   ·   {} {}",
                    c.parts.len(),
                    if c.parts.len() == 1 { "part" } else { "parts" }
                )
            } else if count == 0 {
                "Empty".into()
            } else {
                format!(
                    "{} {}   ·   {}",
                    count,
                    if count == 1 { "key" } else { "keys" },
                    if l.scene.kind > 0 && l.effect == 0 {
                        "Reactive"
                    } else if l.scene.base > 1 && l.effect == 0 {
                        "Scene"
                    } else {
                        motion
                    }
                )
            };
            let ink = if visible { INK } else { 0x898798 };
            if active && let Some(text) = &self.rename {
                p.fill((1155, y + 6, 159, 36), BG, 7);
                p.label(
                    (1161, y + 6, 149, 36),
                    if text.is_empty() {
                        "Type name…"
                    } else {
                        text
                    },
                    15,
                    INK,
                    false,
                );
            } else {
                p.label((1157, y + 2, 159, 24), &name, 15, ink, false);
                p.label(
                    (1157, y + 24, 159, 21),
                    &sub,
                    13,
                    if visible { DIM } else { 0x898798 },
                    false,
                );
            }
            if target {
                p.fill((1079, if j > i { y } else { y + 47 }, 239, 2), MINT, 2);
            }
            self.button(
                p,
                (1079, y, 30, 48),
                "Visibility",
                Action::Visibility(j),
                false,
            );
            self.controls.push((area, Action::Mix(Pick(j))));
        }
        if n == 1 {
            p.label(
                (1080, 221, 240, 26),
                "Add a layer for another effect",
                15,
                DIM,
                true,
            );
            p.label(
                (1080, 247, 240, 23),
                "or a different set of keys.",
                14,
                DIM,
                true,
            );
        }
        p.fill((1078, 452, 244, 1), 0x343542, 0);
        for (t, (op, glyph, enabled)) in [
            (Move(1), "\u{e74a}", i + 1 < n),
            (Move(-1), "\u{e74b}", i > 0),
            (Copy, "\u{e8c8}", true),
            (Rename, "\u{e8ac}", true),
            (Remove, "\u{e74d}", n > 1),
        ]
        .iter()
        .enumerate()
        {
            let rect = (1080 + t as i32 * 49, 459, 44, 32);
            if *enabled && self.hover == Some(Action::Mix(*op)) {
                p.fill(rect, 0x353544, 8);
            }
            p.icon(rect, glyph, 16, if *enabled { INK } else { 0x555562 });
            if *enabled {
                self.controls.push((rect, Action::Mix(*op)));
            }
        }
        self.button(p, (1080, 498, 85, 32), "Solo", Action::Mix(Solo), self.solo);
        self.button(
            p,
            (1172, 498, 148, 32),
            "Select keys",
            Action::Mix(Select),
            false,
        );
        p.label((1082, 538, 78, 32), "Blend", 15, DIM, false);
        self.button(p, (1156, 538, 31, 32), "‹", Action::Mix(Blend(-1)), false);
        self.button(
            p,
            (1190, 538, 96, 32),
            scene::MODES[self.studio.slot(i).composite as usize],
            Action::Mix(Blend(1)),
            false,
        );
        self.button(p, (1289, 538, 31, 32), "›", Action::Mix(Blend(1)), false);
        self.slider(
            p,
            0,
            (1082, 576, 234),
            "Opacity",
            self.studio.layer(i).opacity,
        );
        if !blocked {
            self.idle_card(p);
        }
        if blocked {
            self.controls.truncate(begin);
        }
        let live = self.stream.is_some();
        let area = (1064, 798, 232, 42);
        let hot = self.hover == Some(Action::Stream);
        p.fill(
            area,
            if live {
                0x183f38
            } else if hot {
                0x393348
            } else {
                0x292a36
            },
            11,
        );
        p.label(
            (1078, 798, 157, 42),
            "Mirror keyboard",
            16,
            if live { 0x8bf5d7 } else { INK },
            false,
        );
        p.fill(
            (1241, 809, 40, 20),
            if live { 0x79efd1 } else { 0x5b5c6e },
            20,
        );
        p.fill(
            (if live { 1263 } else { 1243 }, 811, 16, 16),
            if live { 0x16352d } else { INK },
            16,
        );
        self.controls.push((area, Action::Stream));
        self.button(p, (1300, 798, 36, 42), "•••", Action::Mix(Menu), false);
    }
    pub(super) fn slider(
        &mut self,
        p: &Paint,
        i: usize,
        (x, y, w): (i32, i32, i32),
        title: &str,
        v: u8,
    ) {
        p.label((x, y, w - 52, 22), title, 14, DIM, false);
        p.label((x + w - 47, y, 50, 22), &format!("{v}%"), 14, MINT, true);
        let pos = w * v as i32 / 100;
        p.fill((x, y + 31, w, 4), 0x424354, 4);
        if pos > 0 {
            p.fill((x, y + 31, pos, 4), MINT, 4);
        }
        p.fill((x + pos - 7, y + 26, 14, 14), INK, 14);
        self.controls
            .push(((x - 7, y + 21, w + 14, 24), Action::Level(i)));
    }
}

pub(super) unsafe fn output_menu(h: HWND) {
    if APP.with_borrow(|s| s.job.is_some()) {
        APP.with_borrow_mut(|s| {
            s.status =
                "Turn off mirroring before sending a still or restoring onboard lighting.".into()
        });
        return;
    }
    let m = CreatePopupMenu();
    if m.is_null() {
        return;
    }
    AppendMenuW(m, MF_STRING, 1, w!("Send current frame once"));
    AppendMenuW(m, MF_STRING, 2, w!("Restore onboard lighting"));
    let mut pt = POINT::default();
    GetCursorPos(&mut pt);
    let cmd = TrackPopupMenu(
        m,
        TPM_RETURNCMD | TPM_NONOTIFY,
        pt.x,
        pt.y,
        0,
        h,
        std::ptr::null(),
    );
    DestroyMenu(m);
    APP.with_borrow_mut(|s| match cmd {
        1 => s.submit(h, Request::Feature(Box::new(rgb(&s.preview_frame())))),
        2 => s.submit(h, Request::Restore),
        _ => (),
    });
}
