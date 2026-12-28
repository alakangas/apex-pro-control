#![allow(unsafe_op_in_unsafe_fn)]
use crate::device::{self, Request};
use apex_pro_control::*;
use std::{
    cell::RefCell,
    ptr::null_mut,
    sync::mpsc::{self, Receiver},
    time::Instant,
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    w,
};
const W: i32 = 1080;
const H: i32 = 640;
const BG: u32 = 0x10141b;
const PANEL: u32 = 0x1b222d;
const INK: u32 = 0xeef3f9;
const DIM: u32 = 0xa3b1c6;
const MINT: u32 = 0x64edc1;
const PALETTE: [u32; 10] = [
    0xff646e, 0xff9958, 0xffda73, 0x93ea74, MINT, 0x61cbff, 0x6786ff, 0xbd92ff, 0xff83c7, 0xffffff,
];
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Tab(usize),
    Switch(usize),
    SwitchGroup(bool),
    Step(i8),
    Track,
    SetKeys,
    UnsetKeys,
    KeyUndo,
    ImportBase,
    UseSlot(usize),
    LinkSlot(usize),
    Preview(bool),
    Key(usize),
    Group(usize),
    Color(u32),
    Custom,
    File(bool),
    Apply,
    Restore,
    Refresh,
    Firmware,
    Slots,
    Clear,
    Invert,
    Bitmap,
}
type Area = (i32, i32, i32, i32);
struct App {
    base: Option<(preview::Snapshot, Vec<u8>)>,
    keys: actuation::Editor,
    pending_preview: bool,
    sending_preview: bool,
    tracking: bool,
    tab: usize,
    colors: Colors,
    selected: [bool; 256],
    pixels: [u8; 640],
    slots: Vec<profiles::Summary>,
    links: Vec<Option<preview::Snapshot>>,
    status: String,
    controls: Vec<(Area, Action)>,
    focus: Option<usize>,
    job: Option<(Instant, Receiver<Result<device::Reply, String>>)>,
    drawing: Option<bool>,
    point: (i32, i32),
    undo: Vec<(Colors, [u8; 640])>,
    custom: [u32; 16],
}
thread_local! {
    static APP: RefCell<App> = const { RefCell::new(App {
        keys:actuation::Editor::new(),tracking:false,base:None,pending_preview:false, sending_preview:false,
        tab: 0,
        colors: [0x60baff; 256],
        selected: [true; 256],
        pixels: [0; 640],
        slots:Vec::new(),links:Vec::new(),
        status: String::new(),
        controls: Vec::new(),
        focus: None,
        job: None,
        drawing: None,
        point:(0,0),
        undo:Vec::new(),
        custom: [0; 16],
    }) };
}
fn bgr(c: u32) -> u32 {
    (c & 255) << 16 | (c & 0xff00) | c >> 16
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn inside((x, y, w, h): Area, a: i32, b: i32) -> bool {
    a >= x && a < x + w && b >= y && b < y + h
}
struct Paint {
    dc: HDC,
    scale: f32,
}
impl Paint {
    fn n(&self, v: i32) -> i32 {
        (v as f32 * self.scale).round() as i32
    }
    fn rect(&self, (x, y, w, h): Area) -> RECT {
        RECT {
            left: self.n(x),
            top: self.n(y),
            right: self.n(x + w),
            bottom: self.n(y + h),
        }
    }
    fn fill(&self, a: Area, c: u32, r: i32) {
        unsafe {
            let b = CreateSolidBrush(bgr(c));
            let old = SelectObject(self.dc, b);
            let pen = SelectObject(self.dc, GetStockObject(NULL_PEN));
            let t = self.rect(a);
            RoundRect(
                self.dc,
                t.left,
                t.top,
                t.right + 1,
                t.bottom + 1,
                self.n(r),
                self.n(r),
            );
            SelectObject(self.dc, pen);
            SelectObject(self.dc, old);
            DeleteObject(b);
        }
    }
    fn label(&self, a: Area, s: &str, size: i32, c: u32, center: bool) {
        unsafe {
            let font = CreateFontW(
                -self.n(size),
                0,
                0,
                0,
                if size >= 20 || center { 600 } else { 400 },
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                w!("Segoe UI"),
            );
            let old = SelectObject(self.dc, font);
            SetTextColor(self.dc, bgr(c));
            SetBkMode(self.dc, TRANSPARENT as _);
            let buf = wide(s);
            DrawTextW(
                self.dc,
                buf.as_ptr(),
                -1,
                &mut self.rect(a),
                DT_SINGLELINE
                    | DT_VCENTER
                    | DT_NOPREFIX
                    | DT_END_ELLIPSIS
                    | if center { DT_CENTER } else { 0 },
            );
            SelectObject(self.dc, old);
            DeleteObject(font);
        }
    }
}
impl App {
    fn button(&mut self, p: &Paint, a: Area, title: &str, action: Action, active: bool) {
        p.fill(a, if active { MINT } else { 0x293342 }, 12);
        p.label(a, title, 15, if active { BG } else { INK }, true);
        self.controls.push((a, action))
    }
    fn render(&mut self, p: &Paint) {
        self.controls.clear();
        p.fill((0, 0, W, H), BG, 0);
        for i in 0..3 {
            p.fill((36 + i * 10, 34 - i * 4, 6, 16 + i * 4), MINT, 4);
        }
        p.label((80, 17, 350, 42), "Apex Pro Control", 26, INK, false);
        p.label(
            (600, 20, 440, 36),
            "2019     /     FULL SIZE     /     NORDIC ISO     /     1038:1610",
            14,
            DIM,
            true,
        );
        for (i, name) in ["Lighting", "OLED", "Actuation", "Profiles"]
            .iter()
            .enumerate()
        {
            self.button(
                p,
                (36 + i as i32 * 139, 80, 129, 38),
                name,
                Action::Tab(i),
                self.tab == i,
            )
        }
        self.button(
            p,
            (623, 80, 132, 38),
            if self.tab == 2 {
                "Load keys"
            } else {
                "Load design"
            },
            Action::File(false),
            false,
        );
        self.button(
            p,
            (765, 80, 132, 38),
            if self.tab == 2 {
                "Save keys"
            } else {
                "Save design"
            },
            Action::File(true),
            false,
        );
        self.button(p, (914, 80, 130, 38), "Refresh USB", Action::Refresh, false);
        match self.tab {
            0 => self.lighting(p),
            1 => self.display(p),
            3 => self.profiles(p),
            _ => self.actuation(p),
        }
        p.fill((36, 575, 1008, 1), 0x344151, 0);
        p.label((36, 583, 1008, 40), &self.status, 16, DIM, false);
        if let Some(&((x, y, w, h), _)) = self.focus.and_then(|i| self.controls.get(i)) {
            for a in [
                (x, y, w, 2),
                (x, y + h - 2, w, 2),
                (x, y, 2, h),
                (x + w - 2, y, 2, h),
            ] {
                p.fill(a, 0xffffff, 0)
            }
        }
    }
    fn lighting(&mut self, p: &Paint) {
        let keys = layout();
        let count = keys.iter().filter(|k| self.selected[k.id]).count();
        p.label(
            (36, 132, 215, 36),
            &format!("{count} keys selected"),
            19,
            INK,
            false,
        );
        p.label((257,132,780,36),"Click a key to select it. Ctrl + click to add or remove. Pick a colour, then apply the full layout.",16,DIM,false);
        p.fill((36, 179, 1008, 299), PANEL, 20);
        for k in keys {
            let a = (
                57 + k.x * 10,
                193 + 37 * k.y + if k.y > 0 { 5 } else { 0 },
                k.width * 10 - 4,
                37 * k.height - 5,
            );
            let (x, y, w, h) = a;
            let color = self.colors[k.id];
            p.fill(
                a,
                if self.selected[k.id] {
                    0x536779
                } else {
                    0x2a3442
                },
                9,
            );
            p.fill((x + 4, y + h - 6, w - 8, 3), color, 3);
            p.label(
                (x, y, w, h - 3),
                k.label,
                if k.label.len() > 3 { 11 } else { 14 },
                INK,
                true,
            );
            self.controls.push((a, Action::Key(k.id)));
        }
        for (i, s) in ["All", "WASD", "Arrows", "Pad"].iter().enumerate() {
            self.button(
                p,
                (42 + i as i32 * 79, 429, 72, 35),
                s,
                Action::Group(i),
                false,
            )
        }
        for (i, c) in PALETTE.iter().enumerate() {
            let a = (395 + i as i32 * 39, 432, 30, 30);
            p.fill(a, *c, 30);
            self.controls.push((a, Action::Color(*c)))
        }
        self.button(p, (795, 429, 79, 35), "Off", Action::Color(0), false);
        self.button(
            p,
            (884, 429, 144, 35),
            "Custom colour",
            Action::Custom,
            false,
        );
        p.label(
            (36, 502, 550, 43),
            "Temporary colours  /  Reconnect USB to return to onboard lighting.",
            16,
            DIM,
            false,
        );
        self.button(
            p,
            (602, 502, 222, 43),
            "Use onboard lighting",
            Action::Restore,
            false,
        );
        self.button(
            p,
            (838, 502, 206, 43),
            "Apply lighting",
            Action::Apply,
            true,
        );
    }
    fn display(&mut self, p: &Paint) {
        p.label(
            (36, 135, 950, 36),
            "128 × 40 pixels     /     Drag to draw. Start on a lit pixel to erase.",
            18,
            INK,
            false,
        );
        p.fill((36, 179, 1008, 299), PANEL, 20);
        p.fill((92, 188, 896, 280), 0x0b0f14, 0);
        for y in 0..40 {
            for x in 0..128 {
                if self.pixels[(16 * y + x / 8) as usize] & (128 >> (x % 8)) != 0 {
                    p.fill((92 + x * 7, 188 + y * 7, 7, 7), INK, 0)
                }
            }
        }
        self.button(p, (36, 502, 110, 43), "Clear", Action::Clear, false);
        self.button(p, (157, 502, 110, 43), "Invert", Action::Invert, false);
        p.label(
            (452, 502, 370, 43),
            "Temporary  /  128 × 40 monochrome",
            16,
            DIM,
            false,
        );
        self.button(p, (278, 502, 150, 43), "Import BMP", Action::Bitmap, false);
        self.button(p, (838, 502, 206, 43), "Send to OLED", Action::Apply, true);
    }
    fn profiles(&mut self, p: &Paint) {
        p.label(
            (36, 136, 1000, 36),
            "Onboard profiles     /     Read-only     /     Distances from linked GG snapshots",
            18,
            INK,
            false,
        );
        p.fill((36, 179, 1008, 299), PANEL, 20);
        for i in 0..5 {
            let y = 192 + 55 * i as i32;
            p.label(
                (65, y, 110, 42),
                &format!("Slot 0{}", i + 1),
                17,
                MINT,
                false,
            );
            if let Some(slot) = self.slots.get(i) {
                p.label((180, y, 234, 42), &slot.title, 18, INK, false);
                p.label((420, y, 252, 42), &slot.detail, 15, DIM, false);
                if let Some(Some(snap)) = self.links.get(i) {
                    p.label((680, y, 115, 42), &snap.summary(), 17, MINT, true);
                    self.button(
                        p,
                        (805, y + 3, 144, 36),
                        "Edit actuation",
                        Action::UseSlot(i),
                        false,
                    );
                    self.button(p, (956, y + 3, 66, 36), "Link", Action::LinkSlot(i), false);
                } else {
                    self.button(
                        p,
                        (805, y + 3, 217, 36),
                        "Link GG snapshot",
                        Action::LinkSlot(i),
                        false,
                    );
                }
            } else {
                p.label((180, y, 760, 42), "Not read", 16, DIM, false);
            }
        }
        p.label(
            (36, 494, 540, 58),
            "Switch on the keyboard via Configs → Load Config.",
            16,
            DIM,
            false,
        );
        self.button(
            p,
            (602, 502, 210, 43),
            "Read firmware",
            Action::Firmware,
            false,
        );
        self.button(
            p,
            (829, 502, 215, 43),
            "Read all slots",
            Action::Slots,
            true,
        );
    }
    fn actuation(&mut self, p: &Paint) {
        let n = self.keys.count();
        let selection = if n == 1 {
            let k = layout()
                .into_iter()
                .find(|k| self.keys.contains(k.id))
                .unwrap();
            let side = match k.id {
                224..=227 => "Left ",
                228 | 229 | 231 => "Right ",
                _ => "",
            };
            format!("{side}{}", k.label)
        } else {
            format!("{n} keys")
        };
        p.label(
            (36, 131, 660, 38),
            "Primary actuation     /     Ctrl + click to select multiple keys",
            18,
            INK,
            false,
        );
        self.button(
            p,
            (740, 132, 90, 35),
            "All 62",
            Action::SwitchGroup(false),
            false,
        );
        self.button(
            p,
            (842, 132, 90, 35),
            "WASD",
            Action::SwitchGroup(true),
            false,
        );
        self.button(p, (944, 132, 100, 35), "Undo", Action::KeyUndo, false);
        p.fill((36, 179, 690, 337), PANEL, 18);
        for k in layout().into_iter().filter(|k| actuation::adjustable(k.id)) {
            let a = (
                52 + k.x * 11,
                197 + (k.y - 1) * 61,
                k.width * 11 - 4,
                k.height * 61 - 5,
            );
            let (x, y, w, h) = a;
            let selected = self.keys.contains(k.id);
            let value = self.keys.draft.tenths(k.id);
            let cached = self.base.as_ref().and_then(|(base, _)| base.value(k.id));
            p.fill(
                a,
                if selected {
                    MINT
                } else if value.is_some() {
                    0x294350
                } else {
                    0x293342
                },
                12,
            );
            p.label(
                (x, y + 3, w, 25),
                k.label,
                15,
                if selected { BG } else { INK },
                true,
            );
            let lower = value
                .or(cached)
                .map(|v| format!("{}.{}", v / 10, v % 10))
                .unwrap_or_else(|| "–".into());
            p.label(
                (x, y + h - 27, w, 23),
                &lower,
                14,
                if selected {
                    BG
                } else if value.is_some() {
                    MINT
                } else {
                    DIM
                },
                true,
            );
            self.controls.push((a, Action::Switch(k.id)));
        }
        p.fill((742, 179, 302, 337), PANEL, 18);
        p.label(
            (762, 197, 262, 26),
            &format!("Selected    /    {selection}"),
            17,
            INK,
            false,
        );
        let v = self.keys.target;
        let mm = format!("{}.{} mm", v / 10, v % 10);
        self.button(p, (762, 243, 45, 43), "−", Action::Step(-1), false);
        p.label((812, 234, 162, 58), &mm, 30, INK, true);
        self.button(p, (979, 243, 45, 43), "+", Action::Step(1), false);
        p.fill((768, 316, 249, 5), 0x44526b, 4);
        let pos = 768 + (v as i32 - 1) * 249 / 39;
        p.fill((768, 316, pos - 768, 5), MINT, 4);
        p.fill((pos - 7, 311, 15, 15), MINT, 15);
        self.controls.push(((760, 301, 266, 36), Action::Track));
        p.label((760, 337, 112, 23), "0.1  /  Light", 14, DIM, false);
        p.label((929, 337, 96, 23), "4.0  /  Deep", 14, DIM, true);
        self.button(
            p,
            (762, 381, 262, 44),
            "Set selected keys",
            Action::SetKeys,
            false,
        );
        self.button(
            p,
            (762, 437, 262, 44),
            "Clear selected edits",
            Action::UnsetKeys,
            false,
        );
        let count = self.keys.draft.edits().count();
        self.button(
            p,
            (36, 527, 164, 37),
            "Load GG snapshot",
            Action::ImportBase,
            false,
        );
        if let Some((b, _)) = &self.base {
            p.label(
                (213, 527, 390, 37),
                &format!("Config {}  /  {} edits  /  Grey = cached", b.slot, count),
                15,
                DIM,
                false,
            );
            self.button(
                p,
                (608, 527, 209, 37),
                "Reapply GG snapshot",
                Action::Preview(true),
                false,
            );
            self.button(
                p,
                (829, 527, 215, 37),
                "Temporary preview",
                Action::Preview(false),
                true,
            );
        } else {
            p.label((214,527,826,37),&format!("{count} local edits   /   For experimental preview, load an .apexbase file exported from GG."),16,DIM,false);
        }
    }
    fn draw(&mut self, x: i32, y: i32, start: bool) {
        if self.tab != 1 || !inside((92, 188, 896, 280), x, y) {
            return;
        }
        let x = (x - 92) / 7;
        let y = (y - 188) / 7;
        if start {
            self.checkpoint();
            self.drawing = Some(self.pixels[(16 * y + x / 8) as usize] & (128 >> (x % 8)) == 0);
            self.point = (x, y);
        }
        let Some(on) = self.drawing else { return };
        let (ax, ay) = self.point;
        let steps = (x - ax).abs().max((y - ay).abs()).max(1);
        for i in 0..=steps {
            let px = ax + (x - ax) * i / steps;
            let py = ay + (y - ay) * i / steps;
            let byte = &mut self.pixels[(16 * py + px / 8) as usize];
            let mask = 128 >> (px % 8);
            if on { *byte |= mask } else { *byte &= !mask }
        }
        self.point = (x, y);
    }
    fn checkpoint(&mut self) {
        if self.undo.len() >= 32 {
            self.undo.remove(0);
        }
        self.undo.push((self.colors, self.pixels));
    }
    fn undo(&mut self) {
        if let Some((colors, pixels)) = self.undo.pop() {
            self.colors = colors;
            self.pixels = pixels;
            self.status = "Preview edit undone. No USB changes.".into();
        }
    }
    fn submit(&mut self, h: HWND, r: Request) {
        if self.job.is_some() {
            return;
        }
        if matches!(r, Request::Slots | Request::Detect) {
            self.slots.clear();
            self.links.clear();
        }
        self.sending_preview = matches!(r, Request::Preview { .. });
        self.status = if matches!(
            r,
            Request::Preview {
                stored: Some(_),
                ..
            }
        ) {
            "Checking the stored slot before sending…".into()
        } else if matches!(r, Request::Slots) {
            "Reading all five slots twice… Keep GG closed and the keyboard connected.".into()
        } else {
            "Checking USB…".into()
        };
        let (tx, rx) = mpsc::channel();
        self.job = Some((Instant::now(), rx));
        std::thread::spawn(move || {
            let _ = tx.send(device::run(r));
        });
        unsafe {
            SetTimer(h, 1, 50, None);
        }
    }
    fn poll(&mut self, h: HWND) {
        let Some((t, rx)) = &self.job else { return };
        match rx.try_recv() {
            Ok(Ok(device::Reply::Slots(slots))) => {
                self.links = slots.iter().map(|slot| read_link(slot.stored)).collect();
                self.slots = slots;
                self.status =
                    "Verified two matching reads per slot. Active slot is unknown.".into();
            }
            Ok(Ok(device::Reply::Reapplied)) => {
                self.pending_preview = false;
                self.status =
                    "Snapshot sent. Verify the setting on the keyboard. No profile saved.".into();
            }
            Ok(Ok(device::Reply::Message(s))) => {
                self.pending_preview |= self.sending_preview;
                self.status = s;
            }
            Ok(Err(e)) => {
                self.slots.clear();
                self.links.clear();
                self.pending_preview |= e == device::TRANSFER_UNCERTAIN;
                if !self.pending_preview {
                    self.base = None;
                }
                self.status = e
            }
            Err(mpsc::TryRecvError::Empty) if t.elapsed().as_secs() < 24 => return,
            _ => {
                self.status = "USB did not respond. Check the keyboard and restart the app.".into();
                unsafe {
                    KillTimer(h, 1);
                }
                return;
            }
        }
        self.sending_preview = false;
        self.job = None;
        unsafe {
            KillTimer(h, 1);
        }
    }
    fn action(&mut self, h: HWND, a: Action) {
        if matches!(a, Action::Color(_) | Action::Clear | Action::Invert) {
            self.checkpoint();
        }
        match a {
            Action::Tab(t) => {
                self.tab = t;
                self.focus = None;
                self.drawing = None
            }
            Action::Switch(id) => self.keys.select(id, unsafe { GetKeyState(17) } < 0),
            Action::SwitchGroup(wasd) => self.keys.group(wasd),
            Action::Step(n) => {
                self.keys.target = self.keys.target.saturating_add_signed(n).clamp(1, 40)
            }
            Action::Track => (),
            Action::SetKeys => self.keys.assign(self.keys.target),
            Action::UnsetKeys => self.keys.assign(0),
            Action::UseSlot(i) => {
                if self.pending_preview || self.job.is_some() {
                    self.status = "Finish your current operation before switching.".into();
                    return;
                }
                let Some(Some(snap)) = self.links.get(i) else {
                    return;
                };
                match device::identity() {
                    Ok(id) => {
                        self.base = Some((snap.clone(), id));
                        self.tab = 2;
                        self.focus = None;
                        if self.keys.draft.edits().next().is_some() {
                            self.status =
                                "Linked snapshot loaded. Your staged edits are still present."
                                    .into();
                            return;
                        }
                        self.keys = actuation::Editor::new();
                        self.keys.target = snap.value(4).unwrap_or(20);
                        self.status = format!(
                            "Linked Config {}. Confirm the active slot on the OLED before previewing.",
                            snap.slot
                        );
                    }
                    Err(e) => self.status = e,
                }
            }
            Action::LinkSlot(i) => unsafe {
                if self.pending_preview || self.job.is_some() {
                    self.status = "Finish your current operation before linking.".into();
                    return;
                }
                PostMessageW(h, WM_APP + 5, i, 0);
            },
            Action::ImportBase => unsafe {
                if self.job.is_none() {
                    PostMessageW(h, WM_APP + 3, 0, 0);
                }
            },
            Action::Preview(restore) => unsafe {
                PostMessageW(h, WM_APP + 4, restore as usize, 0);
            },
            Action::KeyUndo => self.keys.undo(),
            Action::Key(id) => {
                if unsafe { GetKeyState(17) } < 0 {
                    self.selected[id] = !self.selected[id]
                } else {
                    self.selected.fill(false);
                    self.selected[id] = true
                }
            }
            Action::Group(g) => {
                for (id, s) in self.selected.iter_mut().enumerate() {
                    *s = match g {
                        0 => true,
                        1 => [26, 4, 22, 7].contains(&id),
                        2 => (79..=82).contains(&id),
                        _ => (83..=99).contains(&id),
                    }
                }
            }
            Action::Color(c) => {
                for (key, on) in self.colors.iter_mut().zip(self.selected) {
                    if on {
                        *key = c
                    }
                }
            }
            Action::File(save) => unsafe {
                PostMessageW(h, WM_APP + 1, save as usize, 0);
            },
            Action::Bitmap => unsafe {
                PostMessageW(h, WM_APP + 2, 0, 0);
            },
            Action::Custom => unsafe {
                PostMessageW(h, WM_APP, 0, 0);
            },
            Action::Clear => self.pixels.fill(0),
            Action::Invert => self.pixels.iter_mut().for_each(|v| *v = !*v),
            Action::Slots => self.submit(h, Request::Slots),
            Action::Firmware => self.submit(h, Request::Firmware),
            Action::Refresh => self.submit(h, Request::Detect),
            Action::Apply => self.submit(
                h,
                Request::Feature(Box::new(if self.tab == 0 {
                    rgb(&self.colors)
                } else {
                    oled(&self.pixels)
                })),
            ),
            Action::Restore => self.submit(h, Request::Restore),
        }
    }
}
unsafe fn scale(h: HWND) -> f32 {
    let mut rc = RECT::default();
    GetClientRect(h, &mut rc);
    (rc.right as f32 / W as f32)
        .min(rc.bottom as f32 / H as f32)
        .max(0.1)
}
// The window and all GDI objects stay on the UI thread. USB workers only return strings.
unsafe extern "system" fn window(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => APP.with_borrow_mut(|s| s.submit(h, Request::Detect)),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            let buf = CreateCompatibleDC(dc);
            let bmp = CreateCompatibleBitmap(dc, r.right, r.bottom);
            let prev = SelectObject(buf, bmp);
            let p = Paint {
                dc: buf,
                scale: scale(h),
            };
            let brush = CreateSolidBrush(bgr(BG));
            FillRect(buf, &r, brush);
            DeleteObject(brush);
            APP.with_borrow_mut(|s| s.render(&p));
            BitBlt(dc, 0, 0, r.right, r.bottom, buf, 0, 0, SRCCOPY);
            SelectObject(buf, prev);
            DeleteObject(bmp);
            DeleteDC(buf);
            EndPaint(h, &ps);
            return 0;
        }
        WM_DPICHANGED => {
            let rect = &*(lp as *const RECT);
            SetWindowPos(
                h,
                null_mut(),
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        WM_ERASEBKGND => return 1,
        WM_TIMER => APP.with_borrow_mut(|s| s.poll(h)),
        n if n == WM_APP + 1 => file_dialog(h, wp != 0),
        n if n == WM_APP + 2 => bitmap_dialog(h),
        n if n == WM_APP + 3 => import_base(h, None),
        n if n == WM_APP + 5 => import_base(h, Some(wp)),
        n if n == WM_APP + 4 => confirm_preview(h, wp != 0),
        WM_DEVICECHANGE => APP.with_borrow_mut(|s| {
            s.slots.clear();
            s.links.clear();
            if s.base.take().is_some() {
                s.status =
                    "Device change detected. Reload the snapshot and check the active slot.".into();
            }
        }),
        WM_APP => {
            let mut colors = APP.with_borrow(|s| s.custom);
            let mut cc = CHOOSECOLORW {
                lStructSize: size_of::<CHOOSECOLORW>() as u32,
                hwndOwner: h,
                lpCustColors: colors.as_mut_ptr(),
                Flags: CC_FULLOPEN | CC_RGBINIT,
                rgbResult: bgr(MINT),
                ..Default::default()
            };
            if ChooseColorW(&mut cc) != 0 {
                APP.with_borrow_mut(|s| {
                    s.custom = colors;
                    s.action(h, Action::Color(bgr(cc.rgbResult)))
                })
            }
        }
        WM_KEYDOWN => APP.with_borrow_mut(|s| {
            let n = s.controls.len();
            if n == 0 {
                return;
            }
            match wp {
                90 if GetKeyState(17) < 0 => {
                    if s.tab == 2 {
                        s.keys.undo()
                    } else {
                        s.undo()
                    }
                }
                37 | 39 if s.tab == 2 => s.action(h, Action::Step(if wp == 37 { -1 } else { 1 })),
                9 => {
                    let backwards = GetKeyState(16) < 0;
                    s.focus = Some(match s.focus {
                        Some(i) => (i + if backwards { n - 1 } else { 1 }) % n,
                        None => {
                            if backwards {
                                n - 1
                            } else {
                                0
                            }
                        }
                    })
                }
                13 | 32 if lp & (1 << 30) == 0 => {
                    if let Some(&(_, a)) = s.focus.and_then(|i| s.controls.get(i)) {
                        s.action(h, a)
                    }
                }
                27 => s.focus = None,
                _ => (),
            }
        }),
        WM_LBUTTONDOWN | WM_MOUSEMOVE => {
            let x = (lp as i16 as f32 / scale(h)) as i32;
            let y = ((lp >> 16) as i16 as f32 / scale(h)) as i32;
            if msg == WM_MOUSEMOVE
                && (wp & 1 == 0 || APP.with_borrow(|s| s.drawing.is_none() && !s.tracking))
            {
                let cur = APP.with_borrow(|s| {
                    if s.controls.iter().any(|(a, _)| inside(*a, x, y)) {
                        IDC_HAND
                    } else if s.tab == 1 && inside((92, 188, 896, 280), x, y) {
                        IDC_CROSS
                    } else {
                        IDC_ARROW
                    }
                });
                SetCursor(LoadCursorW(null_mut(), cur));
                return 0;
            }
            APP.with_borrow_mut(|s| {
                if msg == WM_LBUTTONDOWN {
                    s.focus = None;
                    match s
                        .controls
                        .iter()
                        .find(|(area, _)| inside(*area, x, y))
                        .map(|(_, a)| *a)
                    {
                        Some(Action::Track) => s.tracking = true,
                        Some(a) => {
                            s.action(h, a);
                            return;
                        }
                        None => (),
                    }
                }
                if s.tracking {
                    s.keys.target = (1 + ((x - 768).clamp(0, 249) * 39 + 124) / 249) as u8;
                } else {
                    s.draw(x, y, msg == WM_LBUTTONDOWN);
                }
            });
            if msg == WM_LBUTTONDOWN && APP.with_borrow(|s| s.drawing.is_some() || s.tracking) {
                SetCapture(h);
            }
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            APP.with_borrow_mut(|s| {
                s.drawing = None;
                s.tracking = false;
            });
        }
        WM_CAPTURECHANGED => APP.with_borrow_mut(|s| {
            s.drawing = None;
            s.tracking = false;
        }),
        WM_CLOSE if APP.with_borrow(|s| s.pending_preview || s.sending_preview) => {
            if MessageBoxW(
                h,
                w!(
                    "A temporary actuation preview may still be active. Exiting sends no commands. Choose No to return and reapply the confirmed snapshot, or Yes to exit."
                ),
                w!("Exit Apex Pro Control?"),
                MB_ICONWARNING | MB_YESNO | MB_DEFBUTTON2,
            ) == IDYES
            {
                DestroyWindow(h);
            }
            return 0;
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    InvalidateRect(h, null_mut(), 0);
    0
}
pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst = GetModuleHandleW(null_mut());
        let cls = WNDCLASSW {
            lpfnWndProc: Some(window),
            hInstance: inst,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: w!("ApexControlWindow"),
            style: CS_HREDRAW | CS_VREDRAW,
            ..Default::default()
        };
        if RegisterClassW(&cls) == 0 {
            return;
        }
        let mut area = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0);
        let ratio = (GetDpiForSystem() as f32 / 96.)
            .min((area.right - area.left - 32) as f32 / W as f32)
            .min((area.bottom - area.top - 80) as f32 / H as f32)
            .max(0.5);
        let mut r = RECT {
            right: (W as f32 * ratio) as i32,
            bottom: (H as f32 * ratio) as i32,
            ..Default::default()
        };
        let style = WS_OVERLAPPEDWINDOW & !(WS_THICKFRAME | WS_MAXIMIZEBOX);
        AdjustWindowRectExForDpi(&mut r, style, 0, 0, GetDpiForSystem());
        let h = CreateWindowExW(
            0,
            cls.lpszClassName,
            w!("Apex Pro Control"),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            r.right - r.left,
            r.bottom - r.top,
            null_mut(),
            null_mut(),
            inst,
            null_mut(),
        );
        if h.is_null() {
            return;
        }
        let dark = 1i32;
        DwmSetWindowAttribute(
            h,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&dark as *const i32).cast(),
            4,
        );
        ShowWindow(h, SW_SHOW);
        let mut m = MSG::default();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

unsafe fn file_dialog(h: HWND, save: bool) {
    use std::os::windows::ffi::OsStringExt;
    let mut path = [0u16; 1024];
    let keys = APP.with_borrow(|s| s.tab == 2);
    let filter = if keys {
        wide("Actuation draft\0*.apexkeys\0")
    } else {
        wide("Apex Pro design\0*.apexdesign\0")
    };
    let mut of = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: h,
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        lpstrFilter: filter.as_ptr(),
        lpstrDefExt: if keys {
            w!("apexkeys")
        } else {
            w!("apexdesign")
        },
        Flags: OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | if save {
                OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST
            },
        ..Default::default()
    };
    let ok = if save {
        GetSaveFileNameW(&mut of)
    } else {
        GetOpenFileNameW(&mut of)
    };
    if ok == 0 {
        return;
    }
    let path = std::ffi::OsString::from_wide(
        &path[..path.iter().position(|v| *v == 0).unwrap_or(path.len())],
    );
    APP.with_borrow_mut(|s| {
        s.status = if save {
            let bytes = if keys {
                s.keys.draft.encode()
            } else {
                design(&s.colors, &s.pixels)
            };
            match std::fs::write(path, bytes) {
                Ok(()) if keys => "Actuation draft saved locally.".into(),
                Ok(()) => "Lighting and OLED design saved locally.".into(),
                Err(e) => e.to_string(),
            }
        } else {
            use std::io::Read;
            let mut bytes = Vec::new();
            match std::fs::File::open(path).and_then(|f| f.take(2049).read_to_end(&mut bytes)) {
                Ok(_) if keys => match actuation::Draft::decode(&bytes) {
                    Some(draft) => {
                        s.keys.replace(draft);
                        "Actuation draft loaded locally.".into()
                    }
                    None => "Invalid actuation draft.".into(),
                },
                Ok(_) => match load_design(&bytes) {
                    Some((c, p)) => {
                        s.checkpoint();
                        s.colors = c;
                        s.pixels = p;
                        "Design loaded into preview. Apply each display separately.".into()
                    }
                    None => "Invalid design or unsupported version.".into(),
                },
                Err(e) => e.to_string(),
            }
        }
    });
}

// Load through Windows' bitmap decoder and resample to the OLED grid.
unsafe fn bitmap_dialog(h: HWND) {
    let mut path = [0u16; 1024];
    let filter = wide("Windows bitmap\0*.bmp\0");
    let mut of = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: h,
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        lpstrFilter: filter.as_ptr(),
        Flags: OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST,
        ..Default::default()
    };
    if GetOpenFileNameW(&mut of) == 0 {
        return;
    }
    let bitmap = LoadImageW(
        null_mut(),
        path.as_ptr(),
        IMAGE_BITMAP,
        128,
        40,
        LR_LOADFROMFILE | LR_CREATEDIBSECTION,
    );
    if bitmap.is_null() {
        APP.with_borrow_mut(|s| s.status = "Unable to load BMP.".into());
        return;
    }
    let dc = CreateCompatibleDC(null_mut());
    let old = SelectObject(dc, bitmap);
    let mut pixels = [0; 640];
    for y in 0..40 {
        for x in 0..128 {
            let [r, g, b, _] = GetPixel(dc, x, y).to_le_bytes();
            if (r as u32 * 3 + g as u32 * 6 + b as u32) >= 1280 {
                pixels[(16 * y + x / 8) as usize] |= 128 >> (x % 8);
            }
        }
    }
    SelectObject(dc, old);
    DeleteObject(bitmap);
    DeleteDC(dc);
    APP.with_borrow_mut(|s| {
        s.checkpoint();
        s.pixels = pixels;
        s.status = "Bitmap resized to 128 × 40. Preview only.".into()
    });
}

// The modal prompts are outside the RefCell borrow: Windows may reenter the window proc.
fn link_path(slot: u8) -> Option<std::path::PathBuf> {
    Some(
        std::env::current_exe()
            .ok()?
            .parent()?
            .join("Profiles")
            .join(format!("Slot-{slot}.apexlink")),
    )
}
fn read_link(stored: profiles::StoredSlot) -> Option<preview::Snapshot> {
    use std::io::Read;
    let mut data = Vec::new();
    std::fs::File::open(link_path(stored.number)?)
        .ok()?
        .take(2304)
        .read_to_end(&mut data)
        .ok()?;
    preview::Snapshot::paired(&data, stored)
}
unsafe fn import_base(h: HWND, index: Option<usize>) {
    use std::io::Read;
    use std::os::windows::ffi::OsStringExt;
    if APP.with_borrow(|s| s.pending_preview && s.base.is_some()) {
        APP.with_borrow_mut(|s| {
            s.status = "Reapply your current snapshot before loading another.".into()
        });
        return;
    }
    let mut path = [0u16; 1024];
    let filter = wide("GG primary threshold snapshot\0*.apexbase\0");
    let mut of = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: h,
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        lpstrFilter: filter.as_ptr(),
        Flags: OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST,
        ..Default::default()
    };
    if GetOpenFileNameW(&mut of) == 0 {
        return;
    }
    let path = std::ffi::OsString::from_wide(
        &path[..path.iter().position(|v| *v == 0).unwrap_or(path.len())],
    );
    let mut bytes = Vec::new();
    let snap = std::fs::File::open(path)
        .and_then(|f| f.take(2049).read_to_end(&mut bytes))
        .ok()
        .filter(|_| bytes.len() <= 2048)
        .and_then(|_| preview::Snapshot::parse(&bytes));
    if let Some(i) = index {
        let Some(stored) = APP.with_borrow(|s| s.slots.get(i).map(|p| p.stored)) else {
            return;
        };
        let Some(data) = preview::Snapshot::pair(&bytes, stored) else {
            APP.with_borrow_mut(|s| {
                s.status = "Snapshot does not match the slot number or format.".into()
            });
            return;
        };
        let Some(snapshot) = snap else { return };
        let Some(path) = link_path(stored.number) else {
            return;
        };
        let msg = format!(
            "Link Config {} ({}) exported {} to this stored slot?\n\nConfirm these settings match the keyboard. This replaces any previous local link. No keyboard changes.",
            snapshot.slot,
            snapshot.summary(),
            snapshot.exported
        );
        if MessageBoxW(
            h,
            wide(&msg).as_ptr(),
            w!("Confirm local snapshot"),
            MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
        ) != IDYES
        {
            return;
        }
        APP.with_borrow_mut(|s| {
            if s.slots.get(i).map(|p| p.stored) != Some(stored) {
                return;
            }
            s.status = match std::fs::create_dir_all(path.parent().unwrap())
                .and_then(|_| std::fs::write(&path, data))
            {
                Ok(()) => {
                    s.links[i] = read_link(stored);
                    if s.links[i].is_some() {
                        "Linked locally. Editing never selects a slot on the keyboard.".into()
                    } else {
                        "Cannot verify saved link.".into()
                    }
                }
                Err(e) => format!("Unable to save link next to the executable: {e}"),
            };
        });
        return;
    }
    APP.with_borrow_mut(|s| {
        s.base = None;
        s.status = match snap {
            Some(b) => match device::identity() {
                Ok(id) => {
                    s.base = Some((b, id));
                    "GG snapshot loaded. Values in grey are cached, not read from the keyboard."
                        .into()
                }
                Err(e) => e,
            },
            None => "Incomplete or unsupported GG snapshot. No preview available.".into(),
        };
    });
}

fn pending_preview(s: &mut App, reapply: bool) -> Option<(String, Vec<u8>, preview::Map)> {
    if s.job.is_some() {
        return None;
    }
    let (b, id) = s.base.as_ref()?;
    let map = match b.prepare(if reapply { None } else { Some(&s.keys.draft) }) {
        Ok(m) => m,
        Err(e) => {
            s.status = e;
            return None;
        }
    };
    let mut groups = std::collections::BTreeMap::new();
    let keyboard = layout();
    for (usage, t) in map.records() {
        let label = match usage {
            224..=231 => format!("{usage:02X}"),
            _ => keyboard
                .iter()
                .find(|k| k.id == usage as usize)
                .map(|k| k.label.to_owned())
                .unwrap_or_else(|| format!("{usage:02X}")),
        };
        groups
            .entry(t.tenths()?)
            .or_insert_with(Vec::new)
            .push(label);
    }
    let mut msg = format!(
        "Confirm Config {} is active on the OLED.\nGG export {}\n\nThis sends ALL 68 logical entries temporarily. The current slot and live values cannot be read. The snapshot may be stale.\n\n",
        b.slot, b.exported
    );
    for (value, keys) in groups {
        msg.push_str(&format!(
            "{}.{} mm    {}\n",
            value / 10,
            value % 10,
            keys.join(" ")
        ));
    }
    msg.push_str(&format!("\n{}\n", b.secondary_note()));
    let v = b.value(227)?;
    msg.push_str(&format!("\nLeft Win (E3) uses the file value {}.{} mm. 31 and 87–8B are regional positions. E0–E7 are modifiers.\n\n",v/10,v%10));
    msg.push_str(if reapply{"Reapply this full GG snapshot? This cannot verify physical restoration."}else{"Send these temporary settings? Reapply the same snapshot before switching slots. No onboard save."});
    Some((msg, id.clone(), map))
}
unsafe fn confirm_preview(h: HWND, reapply: bool) {
    let action = APP.with_borrow_mut(|s| pending_preview(s, reapply));
    let Some((msg, id, map)) = action else { return };
    if MessageBoxW(
        h,
        wide(&msg).as_ptr(),
        w!("Experimental actuation preview"),
        MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
    ) != IDYES
    {
        return;
    }
    APP.with_borrow_mut(|s| {
        if s.base.as_ref().is_some_and(|(_, path)| *path == id) {
            s.submit(
                h,
                Request::Preview {
                    reapply,
                    expected_path: id,
                    stored: s.base.as_ref().and_then(|(base, _)| base.stored),
                    map: Box::new(map),
                },
            );
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preview_requires_base_and_never_uses_unrelated_drafts() {
        APP.with_borrow_mut(|s| {
            s.keys.assign(21);
            assert!(pending_preview(s, false).is_none());
            let mut file =
                String::from("APC1610-GG-PRIMARY-v1\n1038:1610,4.16.8,1,2026-01-02T03:04:05Z\n");
            for id in preview::usages() {
                file.push_str(&format!("{id},50,46\n"))
            }
            let b = preview::Snapshot::parse(file.as_bytes()).unwrap();
            s.base = Some((b, vec![42]));
            let (msg, id, edit) = pending_preview(s, false).unwrap();
            assert!(msg.contains("Config 1") && msg.contains("1.8 mm") && msg.contains("2.1 mm"));
            assert_eq!(id, [42]);
            let (_, _, original) = pending_preview(s, true).unwrap();
            assert_eq!(&edit.frame()[6..], &original.frame()[6..]);
            assert_eq!(&original.frame()[4..6], &[50, 46]);
            s.keys.select(227, false);
            s.keys.assign(22);
            assert!(pending_preview(s, false).is_none());
        });
    }
    #[test]
    fn controls_clear_the_keyboard() {
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            APP.with_borrow_mut(|s| {
                for tab in [1, 2, 3, 0] {
                    s.action(null_mut(), Action::Tab(tab));
                    s.render(&Paint { dc, scale: 1.0 });
                    for (i, (a, _)) in s.controls.iter().enumerate() {
                        let &(x, y, w, h) = a;
                        assert!(x >= 0 && y >= 0 && x + w <= W && y + h <= H);
                        for ((l, t, bw, bh), _) in &s.controls[i + 1..] {
                            assert!(
                                x + w <= *l || *l + *bw <= x || y + h <= *t || *t + *bh <= y,
                                "overlapping controls at {x},{y}"
                            );
                        }
                    }
                }
                s.action(null_mut(), Action::Group(1));
                s.action(null_mut(), Action::Color(0xff0000));
                assert_eq!(s.colors.iter().filter(|v| **v == 0xff0000).count(), 4);
                s.action(null_mut(), Action::Tab(1));
                s.draw(92, 188, true);
                s.draw(987, 467, false);
                assert!(s.pixels[0] & 128 != 0 && s.pixels[639] & 1 != 0);
                assert_eq!(s.pixels.iter().map(|b| b.count_ones()).sum::<u32>(), 128);
                s.undo();
                assert_eq!(s.pixels, [0; 640]);
            });
            DeleteDC(dc);
        }
    }
}
