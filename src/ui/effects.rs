use super::*;

pub(super) unsafe fn board_input(lp: LPARAM) -> Option<(usize, bool)> {
    let mut raw = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    let n = GetRawInputData(
        lp as _,
        RID_INPUT,
        (&mut raw as *mut RAWINPUT).cast(),
        &mut size,
        size_of::<RAWINPUTHEADER>() as u32,
    );
    if n == u32::MAX
        || n < (size_of::<RAWINPUTHEADER>() + size_of::<RAWKEYBOARD>()) as u32
        || raw.header.dwType != RIM_TYPEKEYBOARD
    {
        return None;
    }
    let mut path = [0u16; 512];
    let mut len = path.len() as u32;
    let n = GetRawInputDeviceInfoW(
        raw.header.hDevice,
        RIDI_DEVICENAME,
        path.as_mut_ptr().cast(),
        &mut len,
    );
    let name = String::from_utf16_lossy(path.get(..n as usize)?).to_ascii_lowercase();
    if !name.contains("vid_1038&pid_1610&") {
        return None;
    }
    let k = raw.data.keyboard;
    let code = k.MakeCode as usize | if k.Flags & 2 != 0 { 256 } else { 0 };
    Some((scan_key(code)?, k.Flags & 1 == 0))
}
impl App {
    pub(super) fn input_mode(&mut self, h: HWND) {
        let enabled = self.background && self.stream.is_some();
        let device = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 6,
            dwFlags: if enabled {
                RIDEV_INPUTSINK
            } else {
                RIDEV_REMOVE
            },
            hwndTarget: if enabled { h } else { null_mut() },
        };
        self.held.fill(false);
        if unsafe { RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32) } == 0
            && enabled
        {
            self.background = false;
            self.status = "Apex background reactions unavailable. Using focused input.".into();
        }
    }
    pub(super) fn trigger(&mut self, id: usize, down: bool) {
        if down != self.held[id]
            && (down
                || (0..self.studio.count()).any(|i| {
                    self.studio.layer(i).visible
                        && self.studio.slot(i).edge != 0
                        && self.studio.slot(i).triggers[id]
                }))
        {
            self.events.event(self.time(), id, !down);
        }
        self.held[id] = down;
    }
    pub(super) fn stop_test(&mut self, h: HWND) {
        if self.testing && !h.is_null() {
            unsafe {
                KillTimer(h, 4);
            }
        }
        self.gauge = None;
        self.testing = false;
        self.test_clock = None;
        self.held.fill(false);
        self.since.fill(0);
        self.released.fill(0);
    }
    pub(super) fn test_ms(&self) -> u64 {
        self.test_clock
            .map_or(1, |t| 1 + t.elapsed().as_millis() as u64)
    }
    pub(super) fn live_test(&self, p: &Paint) {
        let now = self.test_ms();
        let held = self.held.iter().filter(|v| **v).count();
        p.label(
            (245, 588, 220, 34),
            &format!("{held} held    ·    Esc exits"),
            17,
            INK,
            false,
        );
        p.label(
            (245, 621, 240, 38),
            "Digital input   /   last 2 seconds",
            14,
            DIM,
            false,
        );
        let mut keys: Vec<_> = layout()
            .into_iter()
            .filter(|k| {
                self.since[k.id] > 0
                    && (self.held[k.id] || now.saturating_sub(self.released[k.id]) < 2000)
            })
            .collect();
        keys.sort_by_key(|k| (!self.held[k.id], std::cmp::Reverse(self.since[k.id])));
        if keys.is_empty() {
            p.label(
                (506, 598, 506, 55),
                "Press a switch to see its hold time and release.",
                16,
                DIM,
                true,
            );
        }
        for (i, k) in keys.iter().take(3).enumerate() {
            let y = 589 + i as i32 * 25;
            let id = k.id;
            let end = if self.held[id] {
                now
            } else {
                self.released[id]
            };
            let x = |t: u64| 934 - (now.saturating_sub(t).min(2000) * 174 / 1000) as i32;
            p.label((485, y, 82, 23), k.label, 14, INK, true);
            p.fill((586, y + 8, 348, 7), 0x313341, 5);
            p.fill(
                (
                    x(self.since[id]),
                    y + 7,
                    (x(end) - x(self.since[id])).max(2),
                    9,
                ),
                if self.held[id] { 0xffcf78 } else { MINT },
                6,
            );
            p.label(
                (939, y, 96, 23),
                &format!("{} ms", end.saturating_sub(self.since[id])),
                14,
                INK,
                true,
            );
        }
    }
    pub(super) fn recipe_name(&self, id: u8) -> String {
        if id < 9 {
            return scene::BUILTINS[id as usize].into();
        }
        let Some(r) = self.library.entries.get(id as usize - 9) else {
            return "Missing library".into();
        };
        if r.name == "heatmap" {
            return "Heatmap (presses)".into();
        }
        let mut name = String::new();
        for (i, c) in r.name.chars().enumerate() {
            if i == 0 {
                name.push(c.to_ascii_uppercase())
            } else {
                if c.is_ascii_uppercase() {
                    name.push(' ')
                }
                name.push(c)
            }
        }
        name
    }
    fn knob(&mut self, p: &Paint, x: i32, y: i32, i: usize) {
        let a = *self.studio.slot(self.slot);
        let (title, value) = match i {
            0 => ("Speed", format!("{}%", a.speed)),
            1 => ("Scale", format!("{}%", a.scale)),
            2 => ("Duration", format!("{:.1} s", a.duration as f32 / 10.)),
            3 => ("Repeats", a.repeat.to_string()),
            4 => ("Range", format!("{} keys", a.radius)),
            5 => ("Strength", format!("{}%", a.strength)),
            7 => ("Position", format!("{}%", a.points[self.gradient_stop])),
            9 => ("Width", format!("{:.1} keys", a.width as f32 * 0.5)),
            8 => ("Opacity", format!("{}%", a.opacity)),
            _ => ("Wait", format!("{} s", a.timeout)),
        };
        p.label((x, y, 86, 32), title, 15, DIM, false);
        self.button(p, (x + 88, y, 32, 32), "−", Action::Knob(i, -1), false);
        p.label((x + 122, y, 80, 32), &value, 14, INK, true);
        self.button(p, (x + 204, y, 32, 32), "+", Action::Knob(i, 1), false);
    }
    pub(super) fn scope(&self) -> [bool; 256] {
        let a = self.studio.slot(self.slot);
        match self.panel {
            4 => a.triggers,
            1 | 2 => a.mask[self.panel],
            _ => a.mask[0],
        }
    }
    pub(super) fn scene_editor(&mut self, p: &Paint) {
        if self.tracks && self.track_data().is_some() {
            self.track_editor(p);
            return;
        }
        self.tracks = false;
        let a = *self.studio.slot(self.slot);
        for rect in [
            (36, 430, 200, 197),
            (248, 430, 536, 197),
            (796, 430, 248, 197),
        ] {
            p.fill(rect, PANEL, 22)
        }
        for (i, name) in ["Base", "Reactive", "Idle", "Gradient", "Triggers"]
            .iter()
            .enumerate()
        {
            self.button(
                p,
                (50, 435 + i as i32 * 31, 172, 30),
                name,
                Action::Panel(i),
                self.panel == i,
            );
        }
        let mask = self.scope();
        let count = layout().iter().filter(|k| mask[k.id]).count();
        let suffix = if self.panel == 4 {
            "triggers"
        } else {
            "affected keys"
        };
        self.button(
            p,
            (50, 593, 172, 28),
            &format!("{count} {suffix}"),
            Action::Recall,
            false,
        );
        if self.panel == 4 {
            p.label(
                (266, 440, 488, 33),
                "Start this layer’s reaction on",
                17,
                INK,
                false,
            );
            for (i, name) in ["Press", "Release", "Both"].iter().enumerate() {
                self.button(
                    p,
                    (264 + i as i32 * 170, 481, 162, 36),
                    name,
                    Action::Edge(i as u8),
                    a.edge == i as u8,
                );
            }
            p.label(
                (265, 533, 500, 28),
                "Triggers choose which switches start an effect.",
                16,
                DIM,
                false,
            );
            p.label(
                (265, 562, 500, 28),
                "Reactive chooses which LEDs respond.",
                16,
                DIM,
                false,
            );
            if a.kind == 0 {
                p.label(
                    (265, 589, 500, 27),
                    "Choose an effect under Reactive to enable triggers.",
                    14,
                    0xffcf78,
                    false,
                );
            }
        } else if self.panel == 3 {
            for (i, name) in ["Across", "Down", "Radial", "Slant", "Spin", "Mirror"]
                .iter()
                .enumerate()
            {
                self.button(
                    p,
                    (263 + i as i32 * 85, 441, 80, 32),
                    name,
                    Action::Shape(i as u8),
                    a.shape == i as u8,
                );
            }
            self.controls.push(((259, 477, 514, 36), Action::SlideStop));
            for i in 0..250 {
                p.fill(
                    (266 + i * 2, 487, 2, 16),
                    a.sample(i as f32 * 100. / 249.),
                    0,
                )
            }
            for i in 0..5 {
                let x = 266 + a.points[i] as i32 * 5;
                p.fill((x - 6, 481, 12, 28), BG, 7);
                p.fill(
                    (x - 4, 483, 8, 24),
                    if i == self.gradient_stop { INK } else { DIM },
                    6,
                );
                let x = 265 + i as i32 * 80;
                let b = (x, 519, 72, 33);
                if self.gradient_stop == i {
                    p.fill(b, INK, 12)
                }
                p.fill((x + 3, 522, 66, 27), a.stops[i], 9);
                self.controls.push((b, Action::Point(i)));
            }
            self.button(p, (670, 519, 96, 33), "Colour", Action::Custom, false);
            self.knob(p, 265, 569, 7);
            self.knob(p, 527, 569, 8);
        } else if self.panel == 1 && self.dynamics {
            self.reaction_options(p);
        } else if self.panel == 1 {
            for (i, name) in ["Off", "Fade", "Line", "Ripple", "Flash"]
                .iter()
                .enumerate()
            {
                self.button(
                    p,
                    (261 + i as i32 * 103, 443, 98, 32),
                    name,
                    Action::React(i as u8),
                    a.kind == i as u8,
                );
            }
            for (i, &c) in PALETTE.iter().enumerate() {
                let x = 269 + i as i32 * 41;
                if c == a.tint {
                    p.fill((x - 4, 482, 36, 36), INK, 36);
                    p.fill((x - 2, 484, 32, 32), PANEL, 32)
                }
                p.fill((x, 486, 28, 28), c, 28);
                self.controls.push(((x, 486, 28, 28), Action::Tint(c)));
            }
            self.button(p, (677, 483, 89, 34), "Custom", Action::Custom, false);
            for i in 0..4 {
                self.knob(
                    p,
                    265 + (i % 2) as i32 * 262,
                    528 + (i / 2) as i32 * 44,
                    2 + i,
                );
            }
        } else {
            let idle = self.panel == 2;
            let id = if idle { a.idle } else { a.base };
            let name = if idle && id == 0 {
                "No idle change".into()
            } else {
                self.recipe_name(id)
            };
            let has_tracks = id >= 9 && self.track_data().is_some();
            if has_tracks {
                self.button(p, (630, 446, 137, 39), "Edit tracks", Action::Tracks, false);
            }
            self.button(
                p,
                (265, 446, if has_tracks { 355 } else { 502 }, 39),
                &format!("{name}      ▾"),
                Action::Recipe(idle),
                false,
            );
            if idle {
                self.knob(p, 265, 500, 6);
                self.button(
                    p,
                    (530, 500, 237, 33),
                    if self.events.idle {
                        "End idle preview"
                    } else {
                        "Preview idle"
                    },
                    Action::IdleTest,
                    self.events.idle,
                );
                p.label(
                    (265, 551, 502, 51),
                    "A key press returns to the base scene. Timing follows playback.",
                    15,
                    DIM,
                    false,
                );
            } else {
                self.knob(p, 265, 500, 0);
                self.knob(p, 529, 500, 1);
                self.button(p, (265, 553, 145, 38), "Reverse", Action::Flip, a.reverse);
                p.label(
                    (425, 550, 343, 44),
                    "Speed and scale apply to both scenes.",
                    15,
                    DIM,
                    false,
                );
            }
        }
        self.button(
            p,
            (810, 445, 220, 36),
            if self.panel == 4 {
                "Trigger from selection"
            } else {
                "Use selected keys"
            },
            Action::Scope(false),
            false,
        );
        self.button(
            p,
            (810, 489, 220, 36),
            if self.panel == 4 {
                "Trigger from any key"
            } else {
                "Use entire keyboard"
            },
            Action::Scope(true),
            false,
        );
        if self.panel == 1 {
            self.button(
                p,
                (810, 533, 220, 36),
                if self.dynamics {
                    "Back to reaction"
                } else {
                    "Colour & motion"
                },
                Action::Dynamics,
                self.dynamics,
            );
        } else if self.panel == 3 {
            self.button(
                p,
                (810, 533, 220, 36),
                "Origin from selection",
                Action::SetOrigin,
                false,
            );
        } else {
            self.button(
                p,
                (810, 533, 220, 36),
                if self.background {
                    "Apex in background"
                } else {
                    "Focused window only"
                },
                Action::Background,
                self.background,
            );
        }
        if self.panel == 3 {
            self.button(p, (810, 577, 220, 35), "Reverse", Action::Flip, a.reverse);
        } else {
            self.button(
                p,
                (810, 577, 220, 35),
                if a.edge == 1 {
                    "Test release"
                } else {
                    "Trigger test press"
                },
                Action::TryHit,
                false,
            );
        }
        self.transport(p);
    }
}

impl App {
    pub(super) fn activate_gradient(&mut self) {
        if self.studio.slot(self.slot).colour_mode != 2 || self.studio.slot(self.slot).kind == 0 {
            self.studio.slot_mut(self.slot).base = 8;
        }
    }
    pub(super) fn pick_gradient(&mut self, x: i32) {
        self.gradient_stop = (0..5)
            .min_by_key(|&j| (266 + self.studio.slot(self.slot).points[j] as i32 * 5 - x).abs())
            .unwrap_or(0);
        self.sliding = Some(false);
    }
    pub(super) fn move_gradient(&mut self, x: i32) {
        let j = self.gradient_stop;
        if !(1..4).contains(&j) {
            return;
        }
        let pts = self.studio.slot(self.slot).points;
        let v = (((x - 264).clamp(0, 500) / 5) as u8).clamp(pts[j - 1] + 1, pts[j + 1] - 1);
        if v == pts[j] {
            return;
        }
        if self.sliding != Some(true) {
            self.checkpoint();
            self.sliding = Some(true);
        }
        self.studio.slot_mut(self.slot).points[j] = v;
        self.activate_gradient();
    }
    fn reaction_options(&mut self, p: &Paint) {
        let a = *self.studio.slot(self.slot);
        let modes = ["Solid", "Two colours", "Gradient"];
        let directions = ["Row", "Column", "Across", "Down"];
        let blends = ["Normal", "Add", "Screen"];
        for (field, title, y, labels, current) in [
            (0, "Colour", 441, &modes[..], a.colour_mode),
            (2, "Blend", 485, &blends[..], a.blend),
            (1, "Line", 529, &directions[..], a.direction),
        ] {
            p.label((265, y, 90, 32), title, 15, DIM, false);
            if field == 1 && a.kind != 2 {
                p.label(
                    (360, y, 400, 32),
                    "Select Line to change its direction.",
                    15,
                    DIM,
                    false,
                );
                continue;
            }
            let w = 410 / labels.len() as i32;
            for (i, label) in labels.iter().enumerate() {
                self.button(
                    p,
                    (359 + i as i32 * w, y, w - 5, 32),
                    label,
                    Action::Style(field, i as u8),
                    current == i as u8,
                );
            }
        }
        if a.colour_mode == 1 {
            self.button(
                p,
                (265, 574, 237, 34),
                &format!("       End colour   #{:06X}", a.end_tint),
                Action::Custom,
                false,
            );
            p.fill((280, 580, 22, 22), a.end_tint, 22);
        } else if a.colour_mode == 2 {
            for i in 0..235 {
                p.fill((265 + i, 583, 1, 16), a.sample(i as f32 * 100. / 234.), 0);
            }
        } else {
            p.label(
                (265, 574, 235, 34),
                "Uses the reaction swatch",
                15,
                DIM,
                false,
            );
        }
        if matches!(a.kind, 2 | 3) {
            self.knob(p, 528, 574, 9);
        }
    }
}
