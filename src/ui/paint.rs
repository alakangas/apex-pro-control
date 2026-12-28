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
    IdleMotion,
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
const PAINT: [&str; 3] = ["Solid", "Linear", "Radial"];
type Choices = Vec<(String, Action, bool)>;
fn list(labels: &[&str], selected: usize, op: impl Fn(usize) -> Action) -> Choices {
    labels
        .iter()
        .enumerate()
        .map(|(i, name)| (name.to_string(), op(i), selected == i))
        .collect()
}
pub(super) unsafe fn popup(h: HWND, index: usize) {
    let Some((area, menu, options)) = APP.with_borrow(|s| {
        let &(area, Action::Drop(menu)) = s.controls.get(index)? else {
            return None;
        };
        Some((area, menu, s.choices(menu)))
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
            MF_STRING
                | if *checked { MF_CHECKED } else { 0 }
                | if menu == Menu::IdleMotion && matches!(i, 11 | 21) {
                    MF_MENUBARBREAK
                } else {
                    0
                },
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
            IdleMotion => {
                let mut out = vec![("Reverse".into(), Action::Flip, a.reverse)];
                for (n, title) in [(0, "Speed"), (1, "Scale"), (8, "Opacity")] {
                    out.extend(
                        self.choices(Number(n))
                            .into_iter()
                            .map(|(value, op, on)| (format!("{title}   {value}"), op, on)),
                    );
                }
                out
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
        if a.base == 0 && a.idle != 0 {
            self.dropdown(p, (1080, 716, 121, 28), "Idle motion", Menu::IdleMotion);
        } else {
            p.label((1081, 717, 126, 28), "Layer idle fill", 14, DIM, false);
        }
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
        if a.base == 0 {
            self.static_editor(p);
            self.reactions(p);
            self.transport(p);
            return;
        }
        p.fill((36, 430, 535, 197), PANEL, 18);
        p.fill((583, 430, 461, 197), PANEL, 18);
        p.label((52, 440, 92, 32), "Colour", 18, INK, false);
        let title = if a.base == 8 {
            "Animated gradient"
        } else {
            "Animation"
        };
        self.dropdown(p, (150, 440, 206, 32), title, Menu::Fill);
        if a.base == 8 {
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
        if a.base == 8 {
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
        }
        p.label((600, 440, 94, 32), "Motion", 18, INK, false);
        let l = self.studio.layer(self.slot);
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
                        let b = (195 + i as i32 * 24, 694, 21, 21);
                        p.fill(b, 0x58596b, 21);
                        p.fill((b.0 + 1, b.1 + 1, 19, 19), *c, 19);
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
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Tool {
    Sat,
    Value,
    Dial,
    Angle,
    Offset,
    Hue,
    Strip(usize),
    Ramp,
    Insert,
    Remove,
    Reverse,
}
impl Tool {
    pub(super) fn hint(self) -> String {
        match self{
 Self::Sat=>"Drag to adjust saturation. Scroll to fine-tune.",Self::Value=>"Set brightness for this colour. The keyboard brightness above affects every layer.",
 Self::Angle|Self::Dial=>"Drag to rotate. Scroll for 1° steps or Shift + scroll for 10°. Zero points right.",
 Self::Offset=>"Move the centre along the arrow. Zero centres the gradient on the selected keys.",
 Self::Hue=>"Drag to choose a pure hue. Click the hex colour for shade, saturation and precise values.",
 Self::Strip(i)=>return format!("{}   ·   Click or drag to sample one colour from this palette.",studio::PALETTES[i].0),
 Self::Ramp=>"Click a stop to edit its colour. Drag an inner stop to move it. Click the bar to select the closest stop.",
 Self::Insert=>"Insert a colour halfway across the widest gap.",
 Self::Remove=>"Remove the selected stop. A gradient needs at least two stops.",
 Self::Reverse=>"Reverse the gradient, including stop positions.",
 }.into()
    }
}
pub(super) struct Gesture {
    tool: Tool,
    start: i32,
    original: u32,
    changed: bool,
    open: bool,
}
const RAMP_X: i32 = 60;
const RAMP_W: i32 = 500;
const SLIDER_X: i32 = 824;
const SLIDER_W: i32 = 192;
fn strip(i: usize, t: f32) -> u32 {
    let f = t.clamp(0., 1.) * 6.;
    let j = (f as usize).min(5);
    let colours = studio::PALETTES[i].1;
    studio::mix(colours[j], colours[j + 1], f - j as f32)
}
fn hue(x: i32) -> u32 {
    let f = (x - 54).clamp(0, 648) as f32 / 54.;
    let i = (f as usize).min(11);
    studio::mix(PALETTE[i], PALETTE[(i + 1) % 12], f - i as f32)
}
impl App {
    pub(super) fn paint_choice(&self, action: Action) -> Option<(studio::Brush, usize)> {
        if !matches!(
            action,
            Action::Mode(_)
                | Action::Color(_)
                | Action::Preset(_)
                | Action::PaintTool(Tool::Insert | Tool::Remove | Tool::Reverse)
        ) {
            return None;
        }
        let mut b = self.brush;
        b.modernize(self.studio.slot(self.slot));
        let mut j = self.stop;
        match action {
            Action::Mode(mode) => {
                if mode == 0 || b.mode == 0 {
                    j = 0;
                }
                b.mode = mode;
            }
            Action::Color(c) => b.set_colour(j, c),
            Action::Preset(i) => {
                b.ramp.as_mut()?.palette(i);
                b.preset = i;
                j = 0;
            }
            Action::PaintTool(tool) => {
                let r = b.ramp.as_mut()?;
                match tool {
                    Tool::Insert => j = r.insert()?,
                    Tool::Remove if r.len > 2 => {
                        r.remove(j);
                        j = j.min(r.len - 1);
                    }
                    Tool::Reverse => {
                        r.stops[..r.len].reverse();
                        for s in &mut r.stops[..r.len] {
                            s.0 = 255 - s.0;
                        }
                        j = r.len - 1 - j;
                    }
                    _ => return None,
                }
            }
            _ => return None,
        }
        Some((b, j))
    }
    pub(super) fn paint_key(&mut self, tool: Tool) {
        match tool {
            Tool::Angle | Tool::Offset | Tool::Dial | Tool::Sat | Tool::Value => {
                self.adjust_paint(tool, 5)
            }
            Tool::Hue | Tool::Ramp => {
                self.effect_picker = false;
                self.begin_colour();
            }
            Tool::Strip(i) => {
                self.brush.set_colour(0, strip(i, 0.5));
                self.action(null_mut(), Action::Fill);
            }
            _ => (),
        }
    }
    pub(super) fn adjust_paint(&mut self, t: Tool, delta: i32) {
        if !layout().iter().any(|k| self.selected[k.id]) {
            return;
        }
        self.brush.modernize(self.studio.slot(self.slot));
        let r = self.brush.ramp.as_mut().unwrap();
        match t {
            Tool::Angle | Tool::Dial => r.angle = (r.angle as i32 + delta).rem_euclid(360) as u16,
            Tool::Offset => r.offset = (r.offset as i32 + delta).clamp(0, 100) as u8,
            Tool::Sat | Tool::Value => {
                let q = picker::Picker::new(self.brush.stops[0]);
                let v = if t == Tool::Sat { q.sat } else { q.value };
                self.brush.stops[0] = tone(&q, t, (v + delta as f32 / 100.).clamp(0., 1.));
            }
            _ => return,
        }
        self.action(null_mut(), Action::Fill);
    }
    pub(super) fn begin_paint(&mut self, tool: Tool, x: i32, y: i32, h: HWND) {
        if matches!(tool, Tool::Insert | Tool::Remove | Tool::Reverse) {
            self.action(h, Action::PaintTool(tool));
            return;
        }
        if !layout().iter().any(|k| self.selected[k.id]) {
            self.status = "Select keys on the layout first.".into();
            return;
        }
        self.brush.modernize(self.studio.slot(self.slot));
        let mut open = false;
        if tool == Tool::Ramp {
            let r = self.brush.ramp.unwrap();
            let distance = |j: usize| (RAMP_X + r.stops[j].0 as i32 * RAMP_W / 255 - x).abs();
            self.stop = (0..r.len).min_by_key(|&j| distance(j)).unwrap();
            open = distance(self.stop) <= 9;
        }
        self.painting = Some(Gesture {
            tool,
            start: x,
            original: self.brush.stops[0],
            changed: false,
            open,
        });
        if tool != Tool::Ramp {
            self.drag_paint(x, y);
        }
    }
    pub(super) fn drag_paint(&mut self, x: i32, y: i32) {
        let Some(g) = &self.painting else { return };
        let mut b = self.brush;
        let Some(r) = b.ramp.as_mut() else { return };
        let value = |max: i32| ((x - SLIDER_X).clamp(0, SLIDER_W) * max + SLIDER_W / 2) / SLIDER_W;
        match g.tool {
            Tool::Angle => r.angle = value(360) as u16,
            Tool::Dial => {
                r.angle = ((y - 484) as f32)
                    .atan2((x - 770) as f32)
                    .to_degrees()
                    .round()
                    .rem_euclid(360.) as u16
            }
            Tool::Sat | Tool::Value => {
                b.stops[0] = tone(
                    &picker::Picker::new(g.original),
                    g.tool,
                    value(100) as f32 / 100.,
                )
            }
            Tool::Offset => r.offset = value(100) as u8,
            Tool::Hue => b.set_colour(0, hue(x)),
            Tool::Strip(i) => b.set_colour(0, strip(i, (x - 54 - 82 * i as i32) as f32 / 72.)),
            Tool::Ramp => {
                let j = self.stop;
                if j == 0 || j + 1 >= r.len || !g.open || !g.changed && (x - g.start).abs() < 3 {
                    return;
                }
                r.stops[j].0 = (((x - RAMP_X) * 255 + RAMP_W / 2) / RAMP_W)
                    .clamp(r.stops[j - 1].0 as i32 + 1, r.stops[j + 1].0 as i32 - 1)
                    as u8;
            }
            _ => return,
        }
        if self.studio.layer(self.slot).brush == Some(b) && g.changed {
            return;
        }
        if !g.changed {
            self.checkpoint();
            self.painting.as_mut().unwrap().changed = true;
        }
        self.brush = b;
        b.apply(self.studio.layer_mut(self.slot), &self.selected);
    }
    pub(super) fn finish_paint(&mut self, h: HWND) {
        if let Some(g) = self.painting.take() {
            if g.open && !g.changed {
                self.action(h, Action::EditColour(0, false));
            } else if g.changed {
                self.status = "Selection updated. Ctrl+Z undoes the entire drag.".into();
            }
        }
    }
    fn paint_slider(&mut self, p: &Paint, t: Tool, y: i32, value: i32, max: i32) {
        let x = SLIDER_X;
        let w = SLIDER_W;
        let k = x + value * w / max;
        p.fill((x, y - 2, w, 4), 0x454954, 4);
        if k > x {
            p.fill((x, y - 2, k - x, 4), MINT, 4);
        }
        p.fill((k - 7, y - 7, 14, 14), INK, 14);
        self.controls
            .push(((x - 8, y - 13, w + 16, 26), Action::PaintTool(t)));
    }
    fn compass(&self, p: &Paint, r: &studio::PaintRamp) {
        let (x, y) = (770, 484);
        p.fill((x - 28, y - 28, 56, 56), 0x444653, 56);
        p.fill((x - 27, y - 27, 54, 54), BG, 54);
        let (sn, cs) = (r.angle as f32).to_radians().sin_cos();
        let point = |u: f32, v: f32| {
            (
                x + (u * cs - v * sn).round() as i32,
                y + (u * sn + v * cs).round() as i32,
            )
        };
        let vertex = |u, v| {
            let (a, b) = point(u, v);
            POINT {
                x: p.n(a),
                y: p.n(b),
            }
        };
        let pts = [
            vertex(-18., -1.5),
            vertex(8., -1.5),
            vertex(8., -7.),
            vertex(21., 0.),
            vertex(8., 7.),
            vertex(8., 1.5),
            vertex(-18., 1.5),
        ];
        unsafe {
            let brush = CreateSolidBrush(bgr(MINT));
            let old = SelectObject(p.dc, brush);
            let pen = SelectObject(p.dc, GetStockObject(NULL_PEN));
            Polygon(p.dc, pts.as_ptr(), pts.len() as i32);
            SelectObject(p.dc, pen);
            SelectObject(p.dc, old);
            DeleteObject(brush);
        }
        if self.brush.mode == 2 {
            let (a, b) = point(r.offset as f32 * 0.19, 0.);
            p.fill((a - 4, b - 4, 9, 9), INK, 9);
        }
    }
    fn static_editor(&mut self, p: &Paint) {
        let (mut b, active) = self
            .hover
            .filter(|a| matches!(a, Action::Color(_) | Action::Preset(_)))
            .and_then(|a| self.paint_choice(a))
            .unwrap_or((self.brush, self.stop));
        b.modernize(self.studio.slot(self.slot));
        let r = b.ramp.unwrap();
        let solid = b.mode == 0;
        let j = active.min(r.len - 1);
        let c = b.colour(j);
        p.fill((36, 430, 682, 197), PANEL, 18);
        p.fill((730, 430, 314, 197), PANEL, 18);
        p.label((53, 441, 79, 34), "Colour", 18, INK, false);
        p.fill((133, 440, 267, 36), BG, 11);
        for (i, title) in PAINT.iter().enumerate() {
            self.button(
                p,
                (135 + i as i32 * 88, 442, 87, 32),
                title,
                Action::Mode(i),
                b.mode == i,
            );
        }
        self.button(
            p,
            (412, 441, 141, 34),
            if self.studio.layer(self.slot).local[0].is_some() {
                "Resume parts"
            } else {
                "New composition"
            },
            Action::EditTracks(0),
            false,
        );
        self.button(
            p,
            (562, 441, 139, 34),
            "Browse presets",
            Action::Recipe(false),
            false,
        );
        self.button(
            p,
            (53, 486, 157, 36),
            &format!("       Edit  #{c:06X}"),
            Action::EditColour(0, false),
            false,
        );
        p.fill((62, 493, 23, 22), c, 6);
        for (i, &v) in PALETTE.iter().enumerate() {
            let x = 220 + i as i32 * 35;
            let hot = self.hover == Some(Action::Color(v));
            if c == v || hot {
                p.fill((x + 1, 488, 32, 32), if hot { INK } else { MINT }, 32);
                p.fill((x + 3, 490, 28, 28), PANEL, 28);
            }
            if v == 0 {
                p.fill((x + 4, 491, 26, 26), 0x737685, 26);
            }
            p.fill((x + 5, 492, 24, 24), v, 24);
            self.controls.push(((x, 487, 34, 34), Action::Color(v)));
        }
        if solid {
            for i in 0..324 {
                p.fill((54 + i * 2, 536, 2, 20), hue(54 + i * 2), 0);
            }
            let picker = picker::Picker::new(c);
            if picker.sat > 0. {
                let x = 54 + (picker.hue * 648.).round() as i32;
                p.fill((x - 6, 531, 13, 30), INK, 7);
                p.fill((x - 4, 534, 9, 24), c, 5);
            }
            self.controls
                .push(((52, 529, 652, 34), Action::PaintTool(Tool::Hue)));
        } else {
            for i in 0..250 {
                p.fill((RAMP_X + i * 2, 537, 2, 18), r.sample(i as f32 / 249.), 0);
            }
            for (i, &(q, v)) in r.stops[..r.len].iter().enumerate() {
                let x = RAMP_X + q as i32 * RAMP_W / 255;
                p.fill((x - 8, 531, 16, 30), if i == j { INK } else { BG }, 8);
                p.fill((x - 5, 534, 10, 24), v, 5);
            }
            self.controls
                .push(((51, 528, 519, 36), Action::PaintTool(Tool::Ramp)));
            for (i, (tool, title)) in [
                (Tool::Insert, "+"),
                (Tool::Remove, "−"),
                (Tool::Reverse, "⇄"),
            ]
            .into_iter()
            .enumerate()
            {
                let area = (578 + i as i32 * 42, 530, 38, 32);
                if i == 1 && r.len == 2 || i == 0 && r.len == 64 {
                    p.label(area, title, 16, 0x646677, true);
                } else {
                    self.button(p, area, title, Action::PaintTool(tool), false);
                }
            }
        }
        for (i, (name, _)) in studio::PALETTES.iter().enumerate() {
            let x = 54 + i as i32 * 82;
            let a = if solid {
                Action::PaintTool(Tool::Strip(i))
            } else {
                Action::Preset(i)
            };
            let rect = (x - 2, 572, 76, 45);
            let hot = self.hover == Some(a);
            if hot
                || !solid
                    && r.len == 7
                    && r.stops[..7].iter().map(|s| s.1).eq(studio::PALETTES[i].1)
            {
                p.fill(rect, 0x403859, 9);
            }
            for n in 0..36 {
                p.fill((x + n * 2, 577, 2, 14), strip(i, n as f32 / 35.), 0);
            }
            p.label(
                (x, 593, 72, 22),
                name,
                13,
                if hot { INK } else { DIM },
                true,
            );
            self.controls.push((rect, a));
        }
        if solid {
            let q = picker::Picker::new(c);
            p.fill((747, 453, 55, 61), c, 14);
            for (tool, name, v, y) in [
                (Tool::Sat, "Saturation", q.sat, 472),
                (Tool::Value, "Brightness", q.value, 519),
            ] {
                let percent = (v * 100.).round() as i32;
                p.label((823, y - 35, 115, 23), name, 15, INK, false);
                p.label(
                    (955, y - 35, 77, 23),
                    &format!("{percent}%"),
                    14,
                    MINT,
                    true,
                );
                self.paint_slider(p, tool, y, percent, 100);
            }
            self.controls
                .push(((747, 453, 55, 61), Action::EditColour(0, false)));
        } else {
            self.controls
                .push(((740, 454, 60, 60), Action::PaintTool(Tool::Dial)));
            self.compass(p, &r);
            p.label(
                (823, 436, 118, 26),
                if b.mode == 2 { "Centre angle" } else { "Angle" },
                15,
                INK,
                false,
            );
            p.label((955, 436, 77, 26), &format!("{}°", r.angle), 15, MINT, true);
            self.paint_slider(p, Tool::Angle, 472, r.angle as i32, 360);
            if b.mode == 2 {
                p.label((823, 485, 112, 23), "Offset", 14, INK, false);
                p.label(
                    (955, 485, 77, 23),
                    &format!("{}%", r.offset),
                    14,
                    MINT,
                    true,
                );
                self.paint_slider(p, Tool::Offset, 519, r.offset as i32, 100);
            } else {
                p.label(
                    (823, 489, 206, 32),
                    "Drag to rotate the gradient",
                    14,
                    DIM,
                    false,
                );
            }
        }
        p.fill((747, 536, 280, 1), 0x363743, 0);
        let l = self.studio.layer(self.slot);
        let (effect, reverse) = (l.effect, l.reverse);
        p.label((747, 546, 74, 32), "Motion", 16, INK, false);
        self.dropdown(
            p,
            (823, 547, 205, 31),
            MOTION[effect as usize],
            Menu::Motion,
        );
        if effect != 0 {
            self.button(
                p,
                (746, 585, 150, 30),
                "Reverse pulse",
                Action::Reverse,
                reverse,
            );
            self.value(p, 905, 585, 123, 10);
        } else {
            p.label(
                (747, 584, 280, 32),
                if solid {
                    "Drag any strip to sample a colour."
                } else {
                    "Click a stop to edit it. Drag to move."
                },
                14,
                DIM,
                false,
            );
        }
    }
}
fn tone(q: &picker::Picker, t: Tool, v: f32) -> u32 {
    if t == Tool::Sat {
        picker::hsv(q.hue, v, q.value)
    } else {
        picker::hsv(q.hue, q.sat, v)
    }
}

#[test]
fn direct_paint_and_gesture_history() {
    APP.with_borrow_mut(|s| {
        let h = null_mut();
        s.welcome();
        let initial = s.studio.clone();
        s.action(h, Action::Group(1));
        s.hover = Some(Action::Mode(0));
        let preview = s.preview_design();
        assert_eq!(s.studio, initial);
        s.hover = None;
        s.action(h, Action::Mode(0));
        assert_eq!(s.studio, preview);
        assert!(layout().iter().all(|k| s.studio.layer(0).paint[k.id]
            == if s.selected[k.id] {
                0xff0000
            } else {
                initial.layer(0).paint[k.id]
            }));
        for c in PALETTE {
            s.action(h, Action::Color(c));
            assert_eq!(s.studio.layer(0).paint[4], c);
        }
        s.begin_paint(Tool::Strip(1), 136, 583, h);
        s.drag_paint(208, 583);
        s.finish_paint(h);
        assert_eq!(s.studio.layer(0).paint[4], studio::PALETTES[1].1[6]);
        s.action(h, Action::Mode(1));
        s.action(h, Action::Preset(4));
        let linear = s.studio.clone();
        s.begin_paint(Tool::Angle, 900, 472, h);
        s.drag_paint(956, 472);
        s.drag_paint(920, 472);
        s.finish_paint(h);
        assert_eq!(s.brush.ramp.unwrap().angle, 180);
        assert_ne!(s.studio, linear);
        s.undo();
        assert_eq!(s.studio, linear);
        let x = RAMP_X + s.brush.ramp.unwrap().stops[2].0 as i32 * RAMP_W / 255;
        s.begin_paint(Tool::Ramp, x, 546, h);
        s.drag_paint(x + 20, 546);
        s.drag_paint(x + 37, 546);
        s.finish_paint(h);
        assert!(s.picker.is_none());
        assert_ne!(s.studio, linear);
        s.undo();
        assert_eq!(s.studio, linear);
        s.action(h, Action::Mode(2));
        let radial = s.studio.clone();
        s.action(h, Action::Preset(6));
        assert_eq!(s.brush.mode, 2);
        s.undo();
        assert_eq!(s.studio, radial);
        s.action(h, Action::Group(7));
        s.action(h, Action::Mode(0));
        assert_eq!(s.studio, radial);
    });
}
