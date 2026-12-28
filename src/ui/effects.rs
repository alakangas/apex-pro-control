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
        if down && !self.held[id] {
            self.events.hit(self.time(), id);
        }
        self.held[id] = down;
    }
    pub(super) fn stop_test(&mut self, h: HWND) {
        if self.testing && !h.is_null() {
            unsafe {
                KillTimer(h, 4);
            }
        }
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
    fn recipe_name(&self, id: u8) -> String {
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
        let a = self.studio.scene;
        let (title, value) = match i {
            0 => ("Speed", format!("{}%", a.speed)),
            1 => ("Scale", format!("{}%", a.scale)),
            2 => ("Duration", format!("{:.1} s", a.duration as f32 / 10.)),
            3 => ("Repeats", a.repeat.to_string()),
            4 => ("Range", format!("{} keys", a.radius)),
            5 => ("Strength", format!("{}%", a.strength)),
            7 => ("Position", format!("{}%", a.points[self.gradient_stop])),
            8 => ("Opacity", format!("{}%", a.opacity)),
            _ => ("Wait", format!("{} s", a.timeout)),
        };
        p.label((x, y, 86, 32), title, 15, DIM, false);
        self.button(p, (x + 88, y, 32, 32), "−", Action::Knob(i, -1), false);
        p.label((x + 122, y, 80, 32), &value, 14, INK, true);
        self.button(p, (x + 204, y, 32, 32), "+", Action::Knob(i, 1), false);
    }
    pub(super) fn scene_editor(&mut self, p: &Paint) {
        let a = self.studio.scene;
        for rect in [
            (36, 430, 200, 197),
            (248, 430, 536, 197),
            (796, 430, 248, 197),
        ] {
            p.fill(rect, PANEL, 22)
        }
        for (i, name) in ["Base", "Reactive", "Idle", "Gradient"].iter().enumerate() {
            self.button(
                p,
                (50, 440 + i as i32 * 35, 172, 32),
                name,
                Action::Panel(i),
                self.panel == i,
            );
        }
        let count = layout()
            .iter()
            .filter(|k| a.mask[if self.panel == 3 { 0 } else { self.panel }][k.id])
            .count();
        p.label(
            (50, 579, 172, 34),
            &format!("{count} affected keys"),
            14,
            DIM,
            true,
        );
        if self.panel == 3 {
            for (i, name) in ["Across", "Down", "Radial"].iter().enumerate() {
                self.button(
                    p,
                    (264 + i as i32 * 101, 441, 95, 31),
                    name,
                    Action::Shape(i as u8),
                    a.shape == i as u8,
                );
            }
            self.button(
                p,
                (574, 441, 194, 31),
                "Origin from selection",
                Action::SetOrigin,
                false,
            );
            for i in 0..250 {
                p.fill(
                    (266 + i * 2, 487, 2, 16),
                    a.sample(i as f32 * 100. / 249.),
                    0,
                )
            }
            for i in 0..5 {
                let x = 266 + a.points[i] as i32 * 5;
                p.fill((x - 2, 482, 4, 26), INK, 3);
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
            self.button(
                p,
                (265, 446, 502, 39),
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
            "Use selected keys",
            Action::Scope(false),
            false,
        );
        self.button(
            p,
            (810, 489, 220, 36),
            "Use entire keyboard",
            Action::Scope(true),
            false,
        );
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
        self.button(
            p,
            (810, 577, 220, 35),
            "Trigger test press",
            Action::TryHit,
            false,
        );
        self.button(
            p,
            (36, 638, 155, 41),
            if self.playing.is_some() {
                "Pause"
            } else {
                "Preview"
            },
            Action::Play,
            false,
        );
        self.button(p, (202, 638, 106, 41), "+0.1 s", Action::StepTime, false);
        self.button(p, (319, 638, 110, 41), "Restart", Action::Restart, false);
        p.label(
            (445, 638, 347, 41),
            if self.stream.is_some() {
                "Live output   ·   Esc stops"
            } else if self.panel == 1 {
                "Press keys or click the layout to test"
            } else {
                "Local preview   ·   No USB output"
            },
            15,
            DIM,
            true,
        );
        self.button(
            p,
            (807, 638, 237, 41),
            if self.stream.is_some() {
                "Stop playback"
            } else {
                "Play on keyboard"
            },
            Action::Stream,
            true,
        );
    }
}
pub(super) unsafe fn recipe_menu(h: HWND, idle: bool) {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    APP.with_borrow(|s| {
        let current = if idle {
            s.studio.scene.idle
        } else {
            s.studio.scene.base
        };
        for id in 0..9 + s.library.entries.len() {
            let label = if idle && id == 0 {
                "No idle change".into()
            } else {
                s.recipe_name(id as u8).replace('&', "&&")
            };
            let flags = if current as usize == id {
                MF_CHECKED
            } else {
                0
            } | if id > 0 && id % 12 == 0 {
                MF_MENUBARBREAK
            } else {
                0
            };
            AppendMenuW(menu, flags, id + 1, wide(&label).as_ptr());
        }
    });
    let (f, x, y) = viewport(h);
    let mut pos = POINT {
        x: x + (265. * f) as i32,
        y: y + (445. * f) as i32,
    };
    ClientToScreen(h, &mut pos);
    let choice = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_NONOTIFY,
        pos.x,
        pos.y,
        0,
        h,
        null_mut(),
    );
    DestroyMenu(menu);
    if choice > 0 {
        APP.with_borrow_mut(|s| {
            s.checkpoint();
            let id = (choice - 1) as u8;
            let a = &mut s.studio.scene;
            if idle {
                a.idle = id;
            } else {
                a.base = id;
            }
            a.library = if a.base >= 9 || a.idle >= 9 {
                s.library.id
            } else {
                [0; 16]
            };
            s.events = scene::Events {
                idle: idle && id != 0,
                ..Default::default()
            };
            s.elapsed = 0;
            s.playing = Some(Instant::now());
            SetTimer(h, 2, 50, None);
            s.status = "Scene selected. Save design to keep it.".into();
        })
    }
}
