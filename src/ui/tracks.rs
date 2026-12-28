#[derive(Clone, Copy, PartialEq)]
pub(super) enum Op {
    Select,
    Stop,
    Period,
    Wavelength,
    Position,
    Colour,
    Alpha,
    Light,
    Insert,
    Remove,
    AddPart,
    RemovePart,
    ShowKeys,
    DrawPath,
    ReversePath,
    Map,
    Radial,
    Snake,
    SetPeriod,
    SetWave,
    ReverseRamp,
    Distribute,
    Solid,
    Palette,
    ApplyPath,
    CancelPath,
    PopKey,
    ReverseWave,
    Distance,
    Mask,
    Duplicate,
    Limit,
    Curve,
    Phase,
    Copy,
    Paste,
    Move,
}
use super::*;
use scene::{Composition, Part};
use std::sync::Arc;
impl App {
    pub(super) fn source_name(&self, i: usize, idle: bool) -> String {
        let l = self.studio.layer(i);
        let id = if idle { l.scene.idle } else { l.scene.base };
        if id != scene::LOCAL {
            return self.recipe_name(id);
        }
        l.local[idle as usize].as_ref().map_or_else(
            || "Composition".into(),
            |c| {
                let mut name = String::new();
                for (i, ch) in c.name.chars().enumerate() {
                    if i > 0 && ch.is_ascii_uppercase() {
                        name.push(' ')
                    }
                    name.push(if i == 0 { ch.to_ascii_uppercase() } else { ch });
                }
                name
            },
        )
    }
    pub(super) fn part_summary(&self) -> String {
        let l = self.studio.layer(self.slot);
        if l.scene.base != scene::LOCAL {
            return "Choose a paint fill to reveal painted keys.".into();
        }
        let Some(c) = &l.local[0] else {
            return String::new();
        };
        let mut labels = vec![];
        for (r, label) in ["colour", "mask", "background"].iter().enumerate() {
            let n = c.parts.iter().filter(|p| p.role as usize == r).count();
            if n > 0 {
                labels.push(format!("{n} {label}{}", if n > 1 { "s" } else { "" }));
            }
        }
        labels.join("  +  ")
    }
    fn composition(&self) -> Option<&Composition> {
        let l = self.studio.layer(self.slot);
        let i = self.track_idle as usize;
        if [l.scene.base, l.scene.idle][i] != scene::LOCAL {
            return None;
        }
        l.local[i].as_deref()
    }
    pub(super) fn track_data(&self) -> Option<(usize, usize, Part)> {
        let c = self.composition()?;
        let p = c.parts.get(self.group)?;
        Some((p.role as usize, c.parts.len(), p.clone()))
    }
    pub(super) fn edit_part<'a>(&self, s: &'a mut studio::Studio) -> Option<&'a mut Part> {
        Arc::make_mut(s.layer_mut(self.slot).local[self.track_idle as usize].as_mut()?)
            .parts
            .get_mut(self.group)
    }
    fn parts_mut(&mut self) -> &mut Vec<Part> {
        &mut Arc::make_mut(
            self.studio.layer_mut(self.slot).local[self.track_idle as usize]
                .as_mut()
                .unwrap(),
        )
        .parts
    }
    pub(super) fn part_menu(&self, menu: Menu) -> Vec<(String, Action, bool)> {
        let Some(c) = self.composition() else {
            return vec![];
        };
        let Some(p) = c.parts.get(self.group) else {
            return vec![];
        };
        let mut out = vec![];
        let mut add =
            |name: &str, code, d, active| out.push((name.into(), Action::Adjust(code, d), active));
        match menu {
            Menu::Interpolation => {
                for (i, name) in scene::CURVES.iter().enumerate().take(if p.role == 1 {
                    3
                } else {
                    scene::CURVES.len()
                }) {
                    add(name, Op::Curve, i as i32, p.curve as usize == i);
                }
            }
            Menu::Parts => {
                for (i, q) in c.parts.iter().enumerate() {
                    add(
                        &format!("{}   {}", i + 1, q.label()),
                        Op::Select,
                        i as i32,
                        i == self.group,
                    )
                }
            }
            Menu::AddPart => {
                for (i, name) in [
                    "Add colour",
                    "Add opacity / brightness mask",
                    "Add background",
                    "Duplicate part",
                ]
                .iter()
                .enumerate()
                {
                    add(name, Op::AddPart, i as i32, false);
                }
                add("Copy part", Op::Copy, 0, false);
                if let Some(copy) = &self.copied_part {
                    add("Paste layout only", Op::Paste, 0, false);
                    add("Paste timing only", Op::Paste, 1, false);
                    if (copy.role == 1) == (p.role == 1) {
                        add("Paste gradient only", Op::Paste, 2, false);
                    }
                    if c.parts.len() < scene::MAX_PARTS {
                        add("Paste as new part", Op::Paste, 3, false);
                    }
                }
                if self.group > 0 {
                    add("Move earlier", Op::Move, -1, false);
                }
                if self.group + 1 < c.parts.len() {
                    add("Move later", Op::Move, 1, false);
                }
                if c.parts.len() > 1 {
                    add("Remove current part", Op::RemovePart, 0, false)
                }
            }
            Menu::Spatial => {
                add("Select this part’s keys", Op::ShowKeys, 0, false);
                add("Limit to selected keys", Op::Limit, 0, false);

                add("Draw path…", Op::DrawPath, 0, false);
                if p.path {
                    add("Edit path…", Op::DrawPath, 1, false);
                    add("Reverse path", Op::ReversePath, 0, false);
                }
                for (i, name) in ["Across", "Down", "Radial", "Mirror", "Diagonal"]
                    .iter()
                    .enumerate()
                {
                    add(
                        &format!("{name} on selected keys"),
                        Op::Map,
                        i as i32,
                        false,
                    );
                }
                add(
                    "Radial from one selected key on whole board",
                    Op::Radial,
                    0,
                    false,
                );
                add("Snake through selected rows", Op::Snake, 0, false);
            }
            Menu::Clock => {
                for d in [
                    0, 30, 60, 100, 250, 500, 1000, 1500, 2000, 3000, 4000, 5000, 7500, 10000,
                    15000, 30000, 60000,
                ] {
                    add(
                        &if d == 0 {
                            "Freeze".into()
                        } else {
                            format!("{d} ms")
                        },
                        Op::SetPeriod,
                        d,
                        p.period as i32 == d,
                    )
                }
            }
            Menu::Wave => {
                for d in [0, 1, 2, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128] {
                    add(
                        &if d == 0 {
                            "Cycle together".into()
                        } else {
                            format!("{d} units")
                        },
                        Op::SetWave,
                        d,
                        p.wave as i32 == d,
                    )
                }
            }
            Menu::Stops => {
                add("Duplicate stop", Op::Duplicate, 0, false);
                add("Reverse colours", Op::ReverseRamp, 0, false);
                add("Distribute evenly", Op::Distribute, 0, false);
                add("Solid from current stop", Op::Solid, 0, false);
                if p.role == 1 {
                    for (i, name) in ["Opacity fade", "Brightness pulse", "Fully visible", "Hide"]
                        .iter()
                        .enumerate()
                    {
                        add(name, Op::Mask, i as i32, false);
                    }
                } else {
                    for (i, (name, _)) in studio::PALETTES.iter().enumerate() {
                        add(name, Op::Palette, i as i32, false)
                    }
                }
            }
            _ => (),
        }
        let entry = match menu {
            Menu::Spatial => Some(("Set distance on selected keys…", Op::Distance)),
            Menu::Clock => Some(("Enter period in ms…", Op::Period)),
            Menu::Wave => Some(("Enter wavelength…", Op::Wavelength)),
            _ => None,
        };
        if let Some((label, code)) = entry {
            out.insert(0, (label.into(), Action::Numeric(code), false));
        }
        out
    }
    pub(super) fn select_stop(&mut self, x: i32) {
        if let Some((_, _, p)) = self.track_data() {
            self.node = (0..p.stops.len())
                .min_by_key(|&j| (56 + 3 * p.stops[j].0 as i32 - x).abs())
                .unwrap_or(0);
            self.sliding = Some(false);
        }
    }
    pub(super) fn slide_stop(&mut self, x: i32) {
        if let Some((_, _, p)) = self.track_data()
            && self.node > 0
            && self.node < p.stops.len()
        {
            let d = (x - 55).clamp(0, 765) / 3 - p.stops[self.node].0 as i32;
            if d != 0 {
                self.adjust(Op::Position, d);
            }
        }
    }
    pub(super) fn adjust(&mut self, code: Op, d: i32) {
        let Some((_, count, mut p)) = self.track_data() else {
            return;
        };
        let n = p.stops.len();
        let j = self.node.min(n - 1);
        let (pos, c) = p.stops[j];
        let selected = self.selected;
        let keys = layout();
        let ids: Vec<_> = keys.iter().filter(|k| selected[k.id]).collect();
        match code {
            Op::Select => {
                self.group = (d as usize).min(count - 1);
                self.node = 0;
                self.route = None;
                return;
            }
            Op::Stop => {
                self.node = (j as i32 + d).rem_euclid(n as i32) as usize;
                return;
            }
            Op::Period => p.period = (p.period as i32 + d).clamp(0, 65535) as u16,
            Op::Wavelength => p.wave = (p.wave as i32 + d).clamp(-32768, 32767) as i16,
            Op::Position if j > 0 => {
                p.stops[j].0 = (pos as i32 + d).clamp(
                    p.stops[j - 1].0 as i32,
                    p.stops.get(j + 1).map_or(255, |e| e.0 as i32),
                ) as u8
            }
            Op::Colour => p.stops[j].1 = d as u32,
            Op::Alpha | Op::Light => {
                let shift = if code == Op::Alpha { 16 } else { 8 };
                let v = (((c >> shift) & 255) as i32 + d).clamp(0, 255) as u32;
                p.stops[j].1 = (c & !(255 << shift)) | (v << shift);
            }
            Op::Insert if n < 64 => {
                let mut i = j;
                if pos == 255 && j > 0 {
                    i -= 1;
                }
                let (start, a) = p.stops[i];
                let (end, b) = p.stops.get(i + 1).copied().unwrap_or((255, a));
                if end - start < 2 {
                    self.status = "Choose a wider gap between stops.".into();
                    return;
                }
                let x = if n == 1 {
                    255
                } else {
                    start + (end - start) / 2
                };
                p.stops.insert(
                    i + 1,
                    (
                        x,
                        studio::mix(a, b, (x - start) as f32 / (end - start) as f32),
                    ),
                );
                self.node = i + 1;
            }
            Op::Insert => {
                self.status = "This gradient already has 64 stops.".into();
                return;
            }
            Op::Remove if n > 1 => {
                p.stops.remove(j);
                p.stops[0].0 = 0;
                self.node = j.saturating_sub(1);
            }
            Op::AddPart => {
                if count >= scene::MAX_PARTS {
                    self.status = "Part limit reached.".into();
                    return;
                }
                if d != 3 {
                    p = Part::new(d as u8);
                    if !ids.is_empty() {
                        p.map(0, 41, &selected);
                    }
                }
                self.checkpoint();
                self.parts_mut().push(p);
                self.group = count;
                self.node = 0;
                self.route = None;
                return;
            }
            Op::RemovePart if count > 1 => {
                self.checkpoint();
                let g = self.group;
                self.parts_mut().remove(g);
                self.group = g.min(count - 2);
                self.node = 0;
                self.route = None;
                return;
            }
            Op::ShowKeys => {
                self.selected.fill(false);
                for (id, _) in p.keys {
                    self.selected[id as usize] = true;
                }
                return;
            }
            Op::DrawPath => {
                self.route = Some(if d == 0 {
                    vec![]
                } else {
                    p.keys.iter().map(|k| k.0).collect()
                });
                return;
            }
            Op::ReversePath => {
                let wave = p.wave;
                p.route(&p.keys.iter().rev().map(|k| k.0).collect::<Vec<_>>());
                p.wave = wave;
            }
            Op::Map | Op::Radial | Op::Snake if ids.is_empty() => {
                self.status = "Select keys on the keyboard first.".into();
                return;
            }
            Op::Map => p.map(d as u8, if d == 2 || d == 3 { 10 } else { 41 }, &selected),
            Op::Radial if ids.len() == 1 => p.map(2, ids[0].id, &[true; 256]),
            Op::Radial => {
                self.status = "Select exactly one key for the centre.".into();
                return;
            }
            Op::Snake => {
                let mut ids = ids;
                ids.sort_by_key(|k| (k.y, if k.y % 2 == 0 { k.x } else { -k.x }));
                p.route(&ids.iter().map(|k| k.id as u8).collect::<Vec<_>>());
            }
            Op::SetPeriod => p.period = d as u16,
            Op::SetWave => p.wave = d as i16,
            Op::ReverseRamp => {
                let colours: Vec<_> = p.stops.iter().rev().map(|s| s.1).collect();
                for (s, v) in p.stops.iter_mut().zip(colours) {
                    s.1 = v;
                }
            }
            Op::Distribute if n > 1 => {
                for (i, s) in p.stops.iter_mut().enumerate() {
                    s.0 = (i * 255 / (n - 1)) as u8;
                }
            }
            Op::Solid => {
                p.stops = vec![(0, c)];
                self.node = 0;
            }
            Op::Palette => {
                p.stops = studio::PALETTES[d as usize]
                    .1
                    .iter()
                    .enumerate()
                    .map(|(i, &v)| ((i * 255 / 6) as u8, v))
                    .collect();
                self.node = 0;
            }
            Op::ApplyPath => {
                let Some(route) = self.route.take() else {
                    return;
                };
                if route.is_empty() {
                    return;
                }
                p.route(&route);
            }
            Op::CancelPath => {
                self.route = None;
                return;
            }
            Op::PopKey => {
                if let Some(route) = &mut self.route {
                    route.pop();
                }
                return;
            }
            Op::Duplicate if n < 64 => {
                p.stops.insert(j + 1, (pos, c));
                self.node = j + 1;
            }
            Op::ReverseWave => p.wave = p.wave.saturating_neg(),
            Op::Curve => p.curve = d as u8,
            Op::Phase => p.offset = d as u16,
            Op::Copy => {
                self.copied_part = Some(p);
                self.status =
                    "Part copied. Use + Part to reuse its layout, timing or gradient.".into();
                return;
            }
            Op::Paste => {
                let Some(copy) = self.copied_part.clone() else {
                    return;
                };
                match d {
                    0 => {
                        p.keys = copy.keys;
                        p.path = copy.path;
                    }
                    1 => {
                        p.period = copy.period;
                        p.wave = copy.wave;
                        p.offset = copy.offset;
                    }
                    2 => {
                        p.stops = copy.stops;
                        p.curve = copy.curve;
                        self.node = 0;
                    }
                    _ => {
                        self.checkpoint();
                        self.parts_mut().push(copy);
                        self.group = count;
                        self.node = 0;
                        self.route = None;
                        return;
                    }
                }
            }
            Op::Move => {
                let i = self.group;
                let j = i.saturating_add_signed(d as isize);
                if j < count {
                    self.checkpoint();
                    self.parts_mut().swap(i, j);
                    self.group = j;
                }
                return;
            }
            Op::Limit => {
                p.keys.retain(|(id, _)| selected[*id as usize]);
                if p.keys.is_empty() {
                    self.status = "Select at least one key in this part.".into();
                    return;
                }
                p.path = false;
            }
            Op::Distance => {
                if ids.is_empty() {
                    self.status = "Select keys first.".into();
                    return;
                }
                p.keys.retain(|(id, _)| !selected[*id as usize]);
                if p.keys.len() + ids.len() > 106 {
                    self.status = "Too many keys in part.".into();
                    return;
                }
                p.keys.extend(ids.iter().map(|k| (k.id as u8, d)));
                p.path = false;
            }
            Op::Mask => {
                p.stops = match d {
                    0 => Part::new(1).stops,
                    1 => vec![(0, 0xff0000), (128, 0xffff00), (255, 0xff0000)],
                    2 => vec![(0, 0xffff00)],
                    _ => vec![(0, 0x00ff00)],
                };
                self.node = 0;
            }

            _ => return,
        }
        let g = self.group;
        if self.composition().unwrap().parts[g] == p {
            return;
        }
        if self.sliding != Some(true) {
            self.checkpoint();
        }
        if self.sliding.is_some() {
            self.sliding = Some(true);
        }
        self.parts_mut()[g] = p;
    }
    pub(super) fn commit_number(&mut self) {
        let Some((code, text)) = self.numeric.take() else {
            return;
        };
        let Some((_, _, p)) = self.track_data() else {
            return;
        };
        let Some(v) = text.parse::<i32>().ok().filter(|v| match code {
            Op::Period => (0..=65535).contains(v),
            Op::Phase => (0..=360).contains(v),
            Op::Wavelength => (-32768..=32767).contains(v),
            Op::Distance => (-65535..=65535).contains(v),
            _ => (0..=255).contains(v),
        }) else {
            self.status = "Number outside the allowed range. Value unchanged.".into();
            return;
        };
        let (x, c) = p.stops[self.node.min(p.stops.len() - 1)];
        match code {
            Op::Period => self.adjust(Op::SetPeriod, v),
            Op::Phase => self.adjust(Op::Phase, (v * 65536 + 180) / 360 % 65536),
            Op::Wavelength => self.adjust(Op::SetWave, v),
            Op::Distance => self.adjust(Op::Distance, v),
            Op::Position => self.adjust(Op::Position, v - x as i32),
            Op::Alpha => self.adjust(Op::Alpha, v - (c >> 16) as i32),
            Op::Light => self.adjust(Op::Light, v - ((c >> 8) & 255) as i32),
            _ => (),
        }
    }
    pub(super) fn route_overlay(&self, p: &Paint) {
        let Some(route) = &self.route else { return };
        let mut last: Option<(i32, i32)> = None;
        let mut pts = vec![];
        for id in route {
            if let Some(&((x, y, w, h), _)) = self
                .controls
                .iter()
                .find(|(_, a)| *a == Action::Key(*id as usize))
            {
                let (x, y) = (x + w / 2, y + h / 2 + 9);
                if let Some((a, b)) = last {
                    let n = ((x - a).abs().max((y - b).abs()) / 6).max(1);
                    for i in 1..n {
                        p.fill(
                            (a + (x - a) * i / n - 1, b + (y - b) * i / n - 1, 3, 3),
                            INK,
                            4,
                        );
                    }
                }
                last = Some((x, y));
                pts.push((x, y));
            }
        }
        for (i, (x, y)) in pts.into_iter().enumerate() {
            let rect = (x - 10, y - 7, 21, 14);
            p.fill(rect, if i == 0 { MINT } else { INK }, 6);
            p.label(rect, &(i + 1).to_string(), 11, BG, true);
        }
    }
}

impl App {
    fn nudge(&mut self, p: &Paint, a: Area, code: Op, text: &str) {
        let (x, y, w, h) = a;
        self.button(p, (x, y, 33, h), "−", Action::Adjust(code, -1), false);
        self.button(
            p,
            (x + w - 33, y, 33, h),
            "+",
            Action::Adjust(code, 1),
            false,
        );
        let rect = (x + 38, y, w - 76, h);
        if code == Op::Period || code == Op::Wavelength {
            self.dropdown(
                p,
                rect,
                text,
                if code == Op::Period {
                    Menu::Clock
                } else {
                    Menu::Wave
                },
            );
        } else {
            if code != Op::Stop {
                p.fill(rect, 0x282b35, 9);
                self.controls.push((rect, Action::Numeric(code)));
            }
            p.label(rect, text, 15, INK, true);
        }
    }
    pub(super) fn track_editor(&mut self, p: &Paint) {
        let Some((kind, count, part)) = self.track_data() else {
            return;
        };
        let j = self.node.min(part.stops.len() - 1);
        let (pos, c) = part.stops[j];
        p.fill((36, 430, 1008, 188), PANEL, 18);
        let mut part = part;
        if let Some(ids) = &self.route
            && !ids.is_empty()
        {
            part.route(ids);
        }
        let title = self.source_name(self.slot, self.track_idle);
        p.label(
            (54, 442, 207, 34),
            &if self.track_idle {
                format!("Idle · {title}")
            } else {
                title
            },
            18,
            INK,
            false,
        );
        self.dropdown(
            p,
            (270, 442, 338, 34),
            &format!("{} / {}    {}", self.group + 1, count, part.label()),
            Menu::Parts,
        );
        self.dropdown(p, (618, 442, 129, 34), "+ Part", Menu::AddPart);
        self.button(
            p,
            (757, 442, 131, 34),
            "Show keys",
            Action::Adjust(Op::ShowKeys, 0),
            false,
        );
        self.button(
            p,
            (898, 442, 128, 34),
            "Layer settings",
            Action::Tracks,
            true,
        );
        if let Some(Action::Adjust(Op::Palette, i)) = self.hover
            && let Some((_, palette)) = studio::PALETTES.get(i as usize)
        {
            part.stops = palette
                .iter()
                .enumerate()
                .map(|(i, &c)| ((i * 255 / 6) as u8, c))
                .collect();
        }
        for x in 0..256 {
            let v = part.swatch(x as u8);
            if kind == 1 {
                p.fill(
                    (55 + x * 3, 500, 3, 11),
                    studio::mix(0x282237, MINT, (v >> 16) as f32 / 255.),
                    0,
                );
                p.fill(
                    (55 + x * 3, 512, 3, 11),
                    studio::mix(0, INK, ((v >> 8) & 255) as f32 / 255.),
                    0,
                );
            } else {
                p.fill((55 + x * 3, 500, 3, 23), v, 0);
            }
        }
        self.controls.push(((48, 487, 784, 50), Action::SlideStop));
        for &(q, _) in &part.stops {
            let x = 56 + 3 * q as i32;
            p.fill((x - 6, 495, 13, 34), BG, 7);
            p.fill((x - 4, 497, 9, 30), if q == pos { INK } else { DIM }, 6);
            p.fill(
                (x - 2, 501, 5, 22),
                if q == pos { 0x7652de } else { PANEL },
                4,
            );
        }
        self.dropdown(
            p,
            (840, 484, 186, 29),
            if kind == 1 {
                "Mask stops"
            } else {
                "Gradient tools"
            },
            Menu::Stops,
        );
        self.dropdown(
            p,
            (840, 517, 186, 29),
            &format!(
                "Blend · {}",
                ["RGB", "Smooth", "Hold", "Linear light", "Hue ↻", "Hue ↺"][part.curve as usize]
            ),
            Menu::Interpolation,
        );
        self.nudge(
            p,
            (54, 554, 180, 35),
            Op::Stop,
            &format!("Stop {} / {}", j + 1, part.stops.len()),
        );
        self.nudge(
            p,
            (248, 554, 186, 35),
            Op::Position,
            &format!("{} / 255", pos),
        );
        self.button(
            p,
            (449, 554, 111, 35),
            "Add stop",
            Action::Adjust(Op::Insert, 0),
            false,
        );
        self.button(
            p,
            (568, 554, 108, 35),
            "Remove",
            Action::Adjust(Op::Remove, 0),
            false,
        );
        if kind == 1 {
            self.nudge(
                p,
                (692, 554, 158, 35),
                Op::Alpha,
                &format!("Alpha {}", c >> 16),
            );
            self.nudge(
                p,
                (858, 554, 168, 35),
                Op::Light,
                &format!("Light {}", (c >> 8) & 255),
            );
        } else {
            self.button(
                p,
                (694, 554, 332, 35),
                &format!("Edit colour     #{c:06X}"),
                Action::Custom,
                false,
            );
            p.fill((709, 560, 39, 23), c, 8);
        }
        p.fill((36, 630, 487, 157), PANEL, 18);
        p.fill((535, 630, 509, 157), PANEL, 18);
        p.label((54, 640, 180, 32), "Motion", 18, INK, false);
        p.label(
            (144, 640, 226, 32),
            if part.stops.len() == 1 {
                "Solid colour"
            } else if part.period == 0 {
                "Frozen"
            } else if part.wave == 0 {
                "Colour cycle"
            } else {
                "Travelling colour"
            },
            15,
            MINT,
            true,
        );
        self.button(
            p,
            (375, 640, 132, 30),
            &format!("Phase  {}°", (part.offset as u32 * 360 + 32768) / 65536),
            Action::Numeric(Op::Phase),
            false,
        );
        p.label((54, 679, 119, 35), "Period", 15, DIM, false);
        p.label((54, 728, 119, 35), "Wavelength", 15, DIM, false);
        self.nudge(
            p,
            (172, 679, 251, 35),
            Op::Period,
            &if part.period == 0 {
                "Frozen".into()
            } else {
                format!("{} ms", part.period)
            },
        );
        self.nudge(
            p,
            (172, 728, 251, 35),
            Op::Wavelength,
            &if part.wave == 0 {
                "Cycle".into()
            } else {
                format!("{} units", part.wave)
            },
        );
        self.button(
            p,
            (432, 679, 75, 35),
            if part.period == 0 { "Start" } else { "Freeze" },
            Action::Adjust(Op::SetPeriod, if part.period == 0 { 4000 } else { 0 }),
            false,
        );
        self.button(
            p,
            (432, 728, 75, 35),
            "Reverse",
            Action::Adjust(Op::ReverseWave, 0),
            false,
        );
        if let Some(route) = &self.route {
            let len = route.len();
            p.label(
                (553, 640, 454, 32),
                &format!("Draw path    ·    {len} keys"),
                18,
                INK,
                false,
            );
            p.label(
                (553, 677, 465, 35),
                "Click or drag in order. Click again to remove a key.",
                15,
                DIM,
                false,
            );
            self.button(
                p,
                (553, 728, 144, 35),
                "Undo last",
                Action::Adjust(Op::PopKey, 0),
                false,
            );
            self.button(
                p,
                (708, 728, 144, 35),
                "Cancel",
                Action::Adjust(Op::CancelPath, 0),
                false,
            );
            self.button(
                p,
                (862, 728, 164, 35),
                "Use path",
                Action::Adjust(Op::ApplyPath, 0),
                true,
            );
        } else {
            p.label((553, 640, 260, 32), "Key layout", 18, INK, false);
            self.dropdown(
                p,
                (553, 679, 268, 35),
                if part.path { "Ordered path" } else { "Key map" },
                Menu::Spatial,
            );
            self.button(
                p,
                (832, 679, 194, 35),
                if part.path { "Edit path" } else { "Draw path" },
                Action::Adjust(Op::DrawPath, part.path as i32),
                false,
            );
            p.label(
                (553, 723, 473, 48),
                if kind == 1 {
                    "Top strip controls opacity. Bottom controls brightness."
                } else if part.path {
                    "Each key is one step. Wavelength sets the loop length."
                } else {
                    "Choose a shape for selected keys or trace your own route."
                },
                15,
                DIM,
                false,
            );
        }
        if let Some((code, text)) = &self.numeric {
            p.fill((36, 798, 1008, 42), 0x30264b, 12);
            let name = match code {
                Op::Period => "Period in ms   ·   0 to 65535",
                Op::Phase => "Starting phase   ·   0 to 360 degrees",
                Op::Wavelength => "Wavelength   ·   −32768 to 32767",
                Op::Distance => "Key distance   ·   32 per unit   ·   ±65535",
                Op::Position => "Stop position   ·   0 to 255",
                Op::Alpha => "Opacity   ·   0 to 255",
                _ => "Brightness   ·   0 to 255",
            };
            p.label((56, 799, 435, 40), name, 16, INK, false);
            p.fill((500, 803, 180, 32), BG, 8);
            p.label((500, 803, 180, 32), &format!("{text}│"), 17, INK, true);
            p.label(
                (700, 799, 320, 40),
                "Enter to apply    ·    Esc to cancel",
                15,
                INK,
                true,
            );
        } else {
            self.transport(p)
        }
    }
}

#[test]
fn paths_numbers_and_undo() {
    APP.with_borrow_mut(|s| {
        let h = null_mut();
        s.action(h, Action::EditTracks(0));
        assert!(s.tracks);
        let saved = s.studio.clone();
        s.adjust(Op::DrawPath, 0);
        for id in [4, 5, 6, 5, 7] {
            s.action(h, Action::Key(id));
        }
        assert_eq!(s.route, Some(vec![4, 6, 7]));
        let shown = s.preview_design();
        assert_ne!(shown, saved);
        s.adjust(Op::CancelPath, 0);
        assert_eq!(s.studio, saved);
        s.adjust(Op::DrawPath, 0);
        for id in [4, 6, 7] {
            s.action(h, Action::Key(id));
        }
        s.adjust(Op::ApplyPath, 0);
        assert_eq!(s.studio, shown);
        s.undo();
        assert!(s.tracks);
        assert_eq!(s.studio, saved);
        s.action(h, Action::Redo);
        assert_eq!(s.studio, shown);
        s.numeric = Some((Op::Period, "3185".into()));
        s.commit_number();
        s.numeric = Some((Op::Wavelength, "-32".into()));
        s.commit_number();
        let p = s.track_data().unwrap().2;
        assert_eq!((p.period, p.wave), (3185, -32));
        s.numeric = Some((Op::Period, "99999".into()));
        s.commit_number();
        assert_eq!(s.track_data().unwrap().2, p);
        s.adjust(Op::Copy, 0);
        s.adjust(Op::AddPart, 1);
        s.adjust(Op::Paste, 0);
        assert_eq!(s.track_data().unwrap().2.keys, p.keys);
        assert_eq!(s.track_data().unwrap().2.period, 4000);
        s.adjust(Op::Mask, 1);
        s.adjust(Op::AddPart, 2);
        s.adjust(Op::Select, 1);
        assert_eq!(s.part_summary(), "1 colour  +  1 mask  +  1 background");
        assert_eq!(s.track_data().unwrap().2.stops[0].1, 0xff0000);
        assert_eq!(
            studio::Studio::decode(&s.studio.encode(&s.pixels))
                .unwrap()
                .0,
            s.studio
        );
    });
}
#[test]
#[ignore = "local recipe library"]
fn rebuild_from_controls() {
    let lib = scene::Library::parse(&std::fs::read("target/Scenes.apexrgb").unwrap()).unwrap();
    let blank = scene::Library::default();
    let mut events = scene::Events::default();
    events.hit(10, 4);
    APP.with_borrow_mut(|s| {
        let h = null_mut();
        for (i, r) in lib.entries.iter().enumerate() {
            let id = i as u8 + 9;
            let mut original = studio::Studio::default();
            original.slot_mut(0).base = id;
            original.slot_mut(0).library = lib.id;
            s.studio = studio::Studio::default();
            s.studio.layer_mut(0).paint.fill(0);
            s.selected.fill(true);
            s.tracks = false;
            if r.activity() {
                s.gallery = Some((false, 0, Instant::now()));
                s.action(h, Action::Choose(7));
            } else {
                s.action(h, Action::EditTracks(0));
                let reference = r.expand(id, &scene::DEFAULT);
                for (g, part) in reference.parts.iter().enumerate() {
                    s.selected.fill(false);
                    for &(id, _) in &part.keys {
                        s.selected[id as usize] = true;
                    }
                    if g > 0 {
                        s.adjust(Op::AddPart, part.role as i32);
                    } else {
                        s.adjust(Op::Limit, 0);
                    }
                    s.adjust(Op::SetPeriod, part.period as i32);
                    s.adjust(Op::SetWave, part.wave as i32);
                    s.adjust(Op::Solid, 0);
                    for (j, &(x, c)) in part.stops.iter().enumerate() {
                        if j > 0 {
                            s.adjust(Op::Duplicate, 0);
                            s.adjust(Op::Position, x as i32 - part.stops[j - 1].0 as i32);
                        }
                        if part.role == 1 {
                            let prev = s.track_data().unwrap().2.stops[j].1;
                            for (code, shift) in [(Op::Alpha, 16), (Op::Light, 8)] {
                                s.adjust(
                                    code,
                                    ((c >> shift) & 255u32) as i32
                                        - ((prev >> shift) & 255u32) as i32,
                                );
                            }
                        } else {
                            s.adjust(Op::Colour, c as i32);
                        }
                    }
                    for &(id, d) in &part.keys {
                        s.selected.fill(false);
                        s.selected[id as usize] = true;
                        s.adjust(Op::Distance, d);
                    }
                }
            }
            let (saved, _) = studio::Studio::decode(&s.studio.encode(&s.pixels)).unwrap();
            assert!(saved.compatible(&blank));
            for t in [0, 12, 30, 137, 721, 2354, 9876] {
                let current = saved.render(t, &blank, &events);
                let expected = original.render(t, &lib, &events);
                for key in layout() {
                    assert_eq!(
                        current[key.id], expected[key.id],
                        "{} key {} at {t}",
                        r.name, key.label
                    );
                }
            }
        }
    });
}
