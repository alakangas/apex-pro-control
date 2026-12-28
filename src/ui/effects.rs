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
            if self.gallery.is_none() {
                self.mirror(None);
            }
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
    pub(super) fn scope(&self) -> [bool; 256] {
        let a = self.studio.slot(self.slot);
        match self.panel {
            4 => a.triggers,
            1 | 2 => a.mask[self.panel],
            _ => a.mask[0],
        }
    }
    pub(super) fn activate_gradient(&mut self) {
        if !self.reaction_target && self.brush.mode >= 4 && self.studio.slot(self.slot).base == 0 {
            self.brush
                .apply(self.studio.layer_mut(self.slot), &self.selected);
            return;
        }
        if self.studio.slot(self.slot).colour_mode != 2 || self.studio.slot(self.slot).kind == 0 {
            self.studio.slot_mut(self.slot).base = 8;
        }
    }
    pub(super) fn pick_gradient(&mut self, x: i32) {
        self.gradient_stop = (0..5)
            .min_by_key(|&j| {
                (self.ramp_x + self.studio.slot(self.slot).points[j] as i32 * self.ramp_w / 100 - x)
                    .abs()
            })
            .unwrap_or(0);
        self.sliding = Some(false);
    }
    pub(super) fn move_gradient(&mut self, x: i32) {
        let j = self.gradient_stop;
        if !(1..4).contains(&j) {
            return;
        }
        let pts = self.studio.slot(self.slot).points;
        let v = ((((x - self.ramp_x).clamp(0, self.ramp_w) * 100 + self.ramp_w / 2) / self.ramp_w)
            as u8)
            .clamp(pts[j - 1] + 1, pts[j + 1] - 1);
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
}
