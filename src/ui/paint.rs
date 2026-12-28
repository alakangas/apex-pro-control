use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Menu {
    Fill,
    Parts,
    Interpolation,
    AddPart,
    Spatial,
    Clock,
    Wave,
    Stops,
    Direction,
    Motion,
    Shape,
    Reaction,
    Edge,
    Colour,
    Blend,
    Line,
    Keys(usize),
    Number(usize),
    Idle,
    Delay,
    Timing(bool),
}
const MOTION: [&str; 5] = ["Steady", "Breathe", "Sweep across", "Sweep down", "Ripple"];
const REACTION: [&str; 5] = ["Off", "Fade", "Line", "Ripple", "Flash"];
const SHAPE: [&str; 6] = ["Across", "Down", "Radial", "Slant", "Spin", "Mirror"];
const EDGE: [&str; 3] = ["Press", "Release", "Both"];
const COLOUR: [&str; 3] = ["Solid", "Two colours", "Gradient"];
const LINE: [&str; 4] = ["Row", "Column", "Across", "Down"];
const BLEND: [&str; 3] = ["Normal", "Add", "Screen"];
const PAINT: [&str; 6] = [
    "Solid",
    "Linear",
    "Radial",
    "Presets",
    "Gradient · linear",
    "Gradient · radial",
];
const DIR: [&str; 4] = ["Across", "Down", "Diagonal", "Rising"];

type Choices = Vec<(String, Action, bool)>;
fn list(labels: &[&str], selected: usize, op: impl Fn(usize) -> Action) -> Choices {
    labels
        .iter()
        .enumerate()
        .map(|(i, name)| (name.to_string(), op(i), selected == i))
        .collect()
}
pub(super) unsafe fn popup(h: HWND, index: usize) {
    let Some((area, options)) = APP.with_borrow(|s| {
        let &(area, Action::Drop(menu)) = s.controls.get(index)? else {
            return None;
        };
        Some((area, s.choices(menu)))
    }) else {
        return;
    };
    let m = CreatePopupMenu();
    if m.is_null() {
        return;
    }
    for (i, (name, _, checked)) in options.iter().enumerate() {
        AppendMenuW(
            m,
            MF_STRING | if *checked { MF_CHECKED } else { 0 },
            i + 1,
            wide(name).as_ptr(),
        );
    }
    let (scale, x, y) = viewport(h);
    let mut pt = POINT {
        x: x + (area.0 as f32 * scale) as i32,
        y: y + ((area.1 + area.3) as f32 * scale) as i32,
    };
    ClientToScreen(h, &mut pt);
    let id = TrackPopupMenu(
        m,
        TPM_RETURNCMD | TPM_NONOTIFY,
        pt.x,
        pt.y,
        0,
        h,
        null_mut(),
    );
    DestroyMenu(m);
    if id > 0
        && let Some((_, action, _)) = options.get(id as usize - 1)
    {
        APP.with_borrow_mut(|s| {
            s.hover = None;
            s.focus = None;
            s.action(h, *action);
        });
    }
}
fn number(i: usize, v: u8) -> String {
    match i {
        2 => format!("{:.1} s", v as f32 / 10.),
        3 => format!("{v}×"),
        4 => format!("{v} keys"),
        6 | 10 => format!("{v} s"),
        9 => format!("{:.1} keys", v as f32 / 2.),
        _ => format!("{v}%"),
    }
}
impl App {
    fn number_value(&self, i: usize) -> u8 {
        let l = self.studio.layer(self.slot);
        let a = &l.scene;
        [
            a.speed, a.scale, 0, a.repeat, a.radius, a.strength, a.timeout, 0, a.opacity, a.width,
            l.period,
        ][i]
    }
    fn choices(&self, menu: Menu) -> Choices {
        use Menu::*;
        let l = self.studio.layer(self.slot);
        let a = &l.scene;
        match menu {
            Parts | AddPart | Spatial | Clock | Wave | Stops | Interpolation => {
                self.part_menu(menu)
            }
            Fill => {
                let mut out = list(
                    &PAINT,
                    if a.base == 0 { self.brush.mode } else { 99 },
                    Action::Mode,
                );
                out.push((
                    "Animated gradient".into(),
                    Action::Shape(a.shape),
                    a.base == 8,
                ));
                out.push((
                    if l.local[0].is_some() && a.base < 9 {
                        "Resume composition…"
                    } else if a.base >= 9 {
                        "Edit parts…"
                    } else {
                        "New composition…"
                    }
                    .into(),
                    Action::EditTracks(0),
                    false,
                ));
                out.push((
                    "Browse presets…".into(),
                    Action::Recipe(false),
                    a.base != 0 && a.base != 8,
                ));
                out
            }
            Direction => list(&DIR, self.brush.direction, Action::Direction),
            Motion => list(&MOTION, l.effect as usize, |i| Action::Effect(i as u8)),
            Shape => list(&SHAPE, a.shape as usize, |i| Action::Shape(i as u8)),
            Reaction => list(&REACTION, a.kind as usize, |i| Action::React(i as u8)),
            Edge => list(&EDGE, a.edge as usize, |i| Action::Edge(i as u8)),
            Colour => list(&COLOUR, a.colour_mode as usize, |i| {
                Action::Style(0, i as u8)
            }),
            Line => list(&LINE, a.direction as usize, |i| Action::Style(1, i as u8)),
            Blend => list(&BLEND, a.blend as usize, |i| Action::Style(2, i as u8)),
            Keys(i) => vec![
                (
                    "Use selected keys".into(),
                    Action::Assign(i, Some(false)),
                    false,
                ),
                ("Use all keys".into(), Action::Assign(i, Some(true)), false),
                ("Show assigned keys".into(), Action::Assign(i, None), false),
            ],
            Number(i) => {
                let (min, max, step) = match i {
                    0 | 1 => (25, 250, 25),
                    2 => (1, 30, 1),
                    3 => (1, 4, 1),
                    4 => (1, 24, 1),
                    5 | 8 => (0, 100, 5),
                    6 => (5, 240, 5),
                    _ => (1, 16, 1),
                };
                (min..=max)
                    .step_by(step)
                    .map(|v| (number(i, v), Action::Value(i, v), self.number_value(i) == v))
                    .collect()
            }
            Idle => {
                let delay = self.studio.idle.map_or(60, |v| v.0);
                let mut out = vec![(
                    "Use layer timers".into(),
                    Action::SetIdle(None),
                    self.studio.idle.is_none(),
                )];
                for (name, level) in [
                    ("Shared timer", 100),
                    ("Dim to 50%", 50),
                    ("Dim to 20%", 20),
                    ("Lights off", 0),
                ] {
                    out.push((
                        name.into(),
                        Action::SetIdle(Some((delay, level))),
                        self.studio.idle == Some((delay, level)),
                    ));
                }
                out
            }
            Timing(delay) => {
                let current = if delay { a.delay_ms } else { a.duration_ms };
                [
                    0, 10, 15, 20, 25, 30, 35, 40, 45, 50, 60, 70, 75, 80, 90, 100, 125, 150, 175,
                    200, 250, 300, 400, 500, 600, 700, 800, 900, 1000, 1250, 1500, 2000, 2500,
                    3000,
                ]
                .into_iter()
                .filter(|&v| delay || v > 0)
                .map(|v| (format!("{v} ms"), Action::Timing(delay, v), v == current))
                .collect()
            }
            Delay => [5, 10, 15, 30, 45, 60, 90, 120, 180, 240]
                .into_iter()
                .map(|v| {
                    let settings = Some((v, self.studio.idle.map_or(100, |x| x.1)));
                    (
                        number(6, v),
                        Action::SetIdle(settings),
                        self.studio.idle == settings,
                    )
                })
                .collect(),
        }
    }
    pub(super) fn dropdown(&mut self, p: &Paint, area: Area, title: &str, menu: Menu) {
        let (x, y, w, h) = area;
        let action = Action::Drop(menu);
        p.fill(
            area,
            if self.hover == Some(action) {
                0x393745
            } else {
                0x282b35
            },
            10,
        );
        p.label((x + 10, y, w - 31, h), title, 15, INK, false);
        p.label((x + w - 24, y - 1, 20, h), "▾", 15, MINT, true);
        self.controls.push((area, action));
    }
    fn value(&mut self, p: &Paint, x: i32, y: i32, w: i32, i: usize) {
        self.dropdown(
            p,
            (x, y, w, 31),
            &number(i, self.number_value(i)),
            Menu::Number(i),
        )
    }
    fn keys_menu(&mut self, p: &Paint, area: Area, i: usize) {
        let a = self.studio.slot(self.slot);
        let m = if i == 4 { a.triggers } else { a.mask[i] };
        let n = layout().iter().filter(|k| m[k.id]).count();
        let name = if n == 105 {
            "All keys".into()
        } else if n == 1 {
            "1 key".into()
        } else {
            format!("{n} keys")
        };
        self.dropdown(p, area, &name, Menu::Keys(i));
    }
    pub(super) fn keyboard_settings(&mut self, p: &Paint) {
        self.slider(p, 1, (428, 76, 157), "Brightness", self.studio.brightness);
        self.button(
            p,
            (604, 81, 184, 35),
            if self.background {
                "Apex in background"
            } else {
                "Focused window only"
            },
            Action::Background,
            self.background,
        );
    }
    pub(super) fn idle_now(&self) -> bool {
        let age = self.time().saturating_sub(self.events.last) / 1000;
        self.events.idle
            || if let Some((delay, level)) = self.studio.idle {
                age >= delay as u64
                    && (level < 100
                        || (0..self.studio.count()).any(|i| self.studio.slot(i).idle != 0))
            } else {
                (0..self.studio.count()).any(|i| {
                    let a = self.studio.slot(i);
                    a.idle != 0 && age >= a.timeout as u64
                })
            }
    }
    pub(super) fn idle_card(&mut self, p: &Paint) {
        p.fill((1064, 638, 272, 149), PANEL, 18);
        let idle = self.studio.idle;
        let a = *self.studio.slot(self.slot);
        let name = match idle {
            None => "Layer timers",
            Some((_, 0)) => "Lights off",
            Some((_, 20)) => "Dim to 20%",
            Some((_, 50)) => "Dim to 50%",
            _ => "Shared timer",
        };
        p.label((1080, 644, 154, 32), "Keyboard idle", 17, INK, false);
        let active = self.idle_now();
        self.button(
            p,
            (1235, 646, 84, 28),
            if active { "Wake" } else { "Test" },
            Action::IdleTest,
            active,
        );
        self.dropdown(p, (1080, 682, 139, 32), name, Menu::Idle);
        if let Some((delay, _)) = idle {
            self.dropdown(p, (1226, 682, 93, 32), &number(6, delay), Menu::Delay)
        } else {
            self.value(p, 1226, 682, 93, 6)
        }
        p.label((1081, 717, 126, 28), "Layer idle fill", 14, DIM, false);
        self.keys_menu(p, (1208, 716, 111, 28), 2);
        let name = if a.idle == 0 {
            "No change".into()
        } else {
            self.source_name(self.slot, true)
        };
        self.button(
            p,
            (1080, 746, if a.idle >= 9 { 151 } else { 239 }, 31),
            &format!("{name}  ▾"),
            Action::Recipe(true),
            false,
        );
        if a.idle >= 9 {
            self.button(
                p,
                (1238, 746, 81, 31),
                "Parts",
                Action::EditTracks(2),
                false,
            );
        }
    }
    fn ramp(&mut self, p: &Paint, x: i32, y: i32, w: i32) {
        let a = self.studio.slot(self.slot);
        for i in 0..w {
            p.fill(
                (x + i, y + 8, 1, 16),
                a.sample(i as f32 * 100. / (w - 1) as f32),
                0,
            );
        }
        for i in 0..5 {
            let u = x + a.points[i] as i32 * w / 100;
            p.fill(
                (u - 6, y + 1, 12, 30),
                if i == self.gradient_stop { INK } else { BG },
                6,
            );
            p.fill((u - 4, y + 4, 8, 24), a.stops[i], 4);
        }
        self.controls
            .push(((x - 7, y, w + 14, 32), Action::SlideStop));
    }
    fn colour_button(&mut self, p: &Paint, area: Area, c: u32, op: Action) {
        let (x, y, w, h) = area;
        self.button(p, area, &format!("      #{c:06X}"), op, false);
        p.fill((x + 8, y + (h - 18) / 2, 18, 18), c, 12);
        if w > 140 {
            p.label((x + w - 27, y, 22, h), "…", 16, DIM, true);
        }
    }
    pub(super) fn paint_editor(&mut self, p: &Paint) {
        let a = *self.studio.slot(self.slot);
        p.fill((36, 430, 535, 197), PANEL, 18);
        p.fill((583, 430, 461, 197), PANEL, 18);
        p.label((52, 440, 92, 32), "Colour", 18, INK, false);
        let title = if a.base == 0 {
            PAINT[self.brush.mode]
        } else if a.base == 8 {
            "Animated gradient"
        } else {
            "Animation"
        };
        self.dropdown(p, (150, 440, 206, 32), title, Menu::Fill);
        if a.base == 0 || a.base == 8 {
            self.button(
                p,
                (365, 440, 188, 32),
                "Browse presets",
                Action::Recipe(false),
                false,
            );
        } else {
            self.keys_menu(p, (365, 440, 188, 32), 0);
        }
        if a.base == 8 || a.base == 0 && self.brush.mode >= 4 {
            self.ramp(p, 60, 481, 486);
            for (i, &colour) in a.stops.iter().enumerate() {
                let b = (52 + i as i32 * 72, 521, 65, 31);
                if self.gradient_stop == i {
                    p.fill(b, INK, 9)
                }
                p.fill((b.0 + 3, b.1 + 3, 59, 25), colour, 7);
                self.controls.push((b, Action::Point(i)));
            }
            self.colour_button(
                p,
                (417, 521, 136, 31),
                a.stops[self.gradient_stop],
                Action::EditColour(3, false),
            );
            if a.base == 8 {
                self.dropdown(p, (52, 573, 145, 33), SHAPE[a.shape as usize], Menu::Shape);
                self.button(
                    p,
                    (206, 573, 184, 33),
                    "Origin from selection",
                    Action::SetOrigin,
                    false,
                );
                self.keys_menu(p, (398, 573, 155, 33), 0);
            } else {
                if self.brush.mode == 4 {
                    self.dropdown(
                        p,
                        (52, 573, 147, 33),
                        DIR[self.brush.direction],
                        Menu::Direction,
                    );
                }
                p.label(
                    (206, 573, 167, 33),
                    &format!(
                        "Stop {}   ·   {}%",
                        self.gradient_stop + 1,
                        a.points[self.gradient_stop]
                    ),
                    14,
                    DIM,
                    true,
                );
                self.button(p, (391, 573, 162, 33), "Fill selection", Action::Fill, true);
            }
        } else if a.base != 0 {
            let name = self.source_name(self.slot, false);
            self.button(
                p,
                (52, 488, 501, 35),
                &format!("{name}    ▾"),
                Action::Recipe(false),
                false,
            );

            let mut ids = layout();
            ids.retain(|k| a.mask[0][k.id]);
            ids.sort_by_key(|k| k.x);
            for i in 0..50 {
                let c = ids
                    .get(i * ids.len() / 50)
                    .map_or(0, |k| self.displayed[k.id]);
                p.fill((53 + i as i32 * 10, 537, 9, 13), c, 3);
            }
            if a.base >= 9 {
                self.button(
                    p,
                    (52, 570, 165, 33),
                    "Edit parts",
                    Action::EditTracks(0),
                    false,
                );
            }
            p.label(
                (if a.base >= 9 { 226 } else { 52 }, 570, 328, 33),
                &self.part_summary(),
                14,
                DIM,
                false,
            );
        } else {
            self.brush_controls(p);
        }
        p.label((600, 440, 94, 32), "Motion", 18, INK, false);
        let l = self.studio.layer(self.slot);
        let resume = l.local[0].is_some();
        let (effect, reverse) = (l.effect, l.reverse);
        self.dropdown(
            p,
            (696, 440, 202, 32),
            MOTION[effect as usize],
            Menu::Motion,
        );
        if effect != 0 {
            self.value(p, 908, 440, 119, 10);
            self.button(
                p,
                (600, 484, 150, 31),
                "Reverse pulse",
                Action::Reverse,
                reverse,
            );
            p.label(
                (760, 484, 267, 31),
                "Pulse changes layer brightness.",
                14,
                DIM,
                false,
            );
        } else {
            p.label(
                (600, 482, 427, 31),
                "Choose a pulse to vary brightness over time.",
                15,
                DIM,
                false,
            );
        }
        p.fill((600, 525, 425, 1), 0x363743, 0);
        if a.base != 0 || a.idle != 0 {
            for (i, title) in ["Speed", "Scale", "Opacity"].into_iter().enumerate() {
                let x = 600 + i as i32 * 109;
                p.label((x, 534, 100, 26), title, 14, DIM, false);
                self.value(p, x, 564, 101, [0, 1, 8][i]);
            }
            self.button(p, (927, 564, 100, 31), "Reverse", Action::Flip, a.reverse);
            p.label(
                (600, 597, 421, 26),
                "Animation and idle artwork",
                13,
                DIM,
                false,
            );
        } else {
            p.label(
                (600, 534, 420, 29),
                "Build gradients, paths and masks from scratch.",
                15,
                DIM,
                false,
            );
            self.button(
                p,
                (600, 573, 192, 32),
                if resume {
                    "Resume composition"
                } else {
                    "New composition"
                },
                Action::EditTracks(0),
                false,
            );
            self.keys_menu(p, (800, 573, 227, 32), 0);
        }
        self.reactions(p);
        self.transport(p)
    }
    fn reactions(&mut self, p: &Paint) {
        let a = *self.studio.slot(self.slot);
        p.fill((36, 638, 1008, 149), PANEL, 18);
        p.label((52, 647, 115, 32), "Reaction", 18, INK, false);
        self.dropdown(
            p,
            (170, 647, 138, 32),
            REACTION[a.kind as usize],
            Menu::Reaction,
        );
        if a.kind == 0 {
            p.label(
                (52, 691, 592, 32),
                "Choose an effect to respond to key presses or releases.",
                16,
                DIM,
                false,
            );
            p.label(
                (52, 731, 592, 32),
                "The keys that start the effect can differ from the keys that light up.",
                14,
                DIM,
                false,
            );
        } else {
            self.dropdown(
                p,
                (316, 647, 138, 32),
                COLOUR[a.colour_mode as usize],
                Menu::Colour,
            );
            self.dropdown(p, (462, 647, 111, 32), BLEND[a.blend as usize], Menu::Blend);
            self.button(p, (581, 647, 101, 32), "Test", Action::TryHit, false);
            if a.colour_mode == 2 {
                self.ramp(p, 60, 690, 323);
                self.colour_button(
                    p,
                    (400, 690, 132, 31),
                    a.stops[self.gradient_stop],
                    Action::EditColour(3, true),
                );
            } else {
                self.colour_button(p, (52, 690, 135, 31), a.tint, Action::EditColour(1, false));
                if a.colour_mode == 1 {
                    self.colour_button(
                        p,
                        (397, 690, 135, 31),
                        a.end_tint,
                        Action::EditColour(1, true),
                    );
                    for i in 0..194 {
                        p.fill(
                            (195 + i, 699, 1, 13),
                            studio::mix(a.tint, a.end_tint, i as f32 / 193.),
                            0,
                        );
                    }
                } else {
                    for (i, c) in PALETTE.iter().enumerate() {
                        let b = (199 + i as i32 * 34, 692, 26, 26);
                        p.fill(b, *c, 26);
                        self.controls.push((b, Action::EditTint(*c)));
                    }
                }
            }
            if a.kind == 2 {
                self.dropdown(
                    p,
                    (544, 690, 138, 31),
                    LINE[a.direction as usize],
                    Menu::Line,
                );
            }
            for (j, (title, i)) in [
                ("Duration", 2),
                ("Delay", 7),
                ("Repeat", 3),
                ("Strength", 5),
                ("Range", 4),
                ("Width", 9),
            ]
            .into_iter()
            .enumerate()
            {
                if j >= 4 && !matches!(a.kind, 2 | 3) {
                    break;
                }
                let x = 52 + j as i32 * 106;
                p.label((x, 723, 100, 24), title, 13, DIM, false);
                if matches!(i, 2 | 7) {
                    let v = if i == 2 { a.duration_ms } else { a.delay_ms };
                    self.dropdown(
                        p,
                        (x, 747, 101, 31),
                        &format!("{v} ms"),
                        Menu::Timing(i == 7),
                    );
                } else {
                    self.value(p, x, 747, 101, i);
                }
            }
        }
        p.fill((702, 653, 1, 117), 0x363743, 0);
        for (j, title) in ["Start on", "From keys", "Light up"]
            .into_iter()
            .enumerate()
        {
            let y = 647 + j as i32 * 48;
            p.label((715, y, 81, 32), title, 15, DIM, false);
            if j == 0 {
                self.dropdown(
                    p,
                    (798, y, if a.kind == 0 { 229 } else { 102 }, 32),
                    EDGE[a.edge as usize],
                    Menu::Edge,
                );
            } else {
                self.keys_menu(
                    p,
                    (798, y, if a.kind == 0 { 229 } else { 102 }, 32),
                    if j == 1 { 4 } else { 1 },
                );
            }
        }
        if a.kind != 0 {
            let value = a.curve.unwrap_or(0);
            let name = match a.curve {
                None if matches!(a.kind, 2 | 3) => "Wave".into(),
                Some(v) if v < 0 => format!("Fast {}%", -v),
                Some(v) if v > 0 => format!("Slow {v}%"),
                _ => "Linear".into(),
            };
            let samples = self.sampling.markers(&a).count();
            let caption = if self.sampling.hardware {
                match samples {
                    0 => "Missed pulse".into(),
                    1 => "1 sample".into(),
                    _ => format!("{samples} samples"),
                }
            } else {
                "Fade curve".into()
            };
            p.label(
                (911, 640, 120, 28),
                &caption,
                14,
                if self.sampling.hardware && samples == 0 {
                    0xffad6a
                } else {
                    DIM
                },
                true,
            );
            p.fill((913, 670, 116, 53), BG, 9);
            for j in 0..110 {
                let y = (a.envelope(j as f32 / 109.) * 43.).round() as i32;
                p.fill((916 + j, 718 - y, 1, y + 1), 0x302a49, 0);
                p.fill((916 + j, 716 - y, 1, 3), MINT, 0);
            }
            if self.sampling.hardware {
                let size = if samples < 16 {
                    6
                } else if samples < 36 {
                    3
                } else {
                    1
                };
                for phase in self.sampling.markers(&a) {
                    let x = 916 + (phase * 109.).round() as i32;
                    let y = 717 - (a.envelope(phase) * 43.).round() as i32;
                    p.fill((x - size / 2, y - size / 2, size, size), 0x73ffe0, size);
                }
            }
            p.label((911, 724, 120, 24), &name, 14, INK, true);
            p.fill((918, 762, 106, 4), 0x494958, 3);
            p.fill((969, 758, 3, 12), DIM, 1);
            p.fill(
                (911 + (value as i32 + 100) * 106 / 200, 757, 14, 14),
                MINT,
                14,
            );
            self.controls.push(((908, 669, 126, 109), Action::Level(2)));
        }
    }
    fn brush_controls(&mut self, p: &Paint) {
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
                Action::EditColour(0, false),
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
            self.dropdown(
                p,
                (52, 581, 180, 33),
                DIR[self.brush.direction],
                Menu::Direction,
            );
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
    }
}
