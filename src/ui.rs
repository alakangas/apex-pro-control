#![allow(unsafe_op_in_unsafe_fn)]
use crate::device::{self, Request};
use apex_pro_control::*;
use std::{
    cell::RefCell,
    ptr::null_mut,
    sync::mpsc::{self, Receiver},
    time::Instant,
};
use windows_sys::Win32::UI::Input::*;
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
const H: i32 = 740;
const BG: u32 = 0x0d0e12;
const PANEL: u32 = 0x191b22;
const INK: u32 = 0xeef3f9;
const DIM: u32 = 0xa2a6b6;
const MINT: u32 = 0xb6a1ff;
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
    Layer(usize),
    Visibility(usize),
    Mode(usize),
    Preset(usize),
    Stop(usize),
    Direction(usize),
    Level(usize),
    Erase,
    Fill,
    Undo,
    Redo,
    Test,
    Hall,
    CaptureBottom,
    ForgetBottom,
    Motion,
    Scenes(bool),
    Mix(Mix),
    Panel(usize),
    Recipe(bool),
    Browse(i8),
    Choose(u8),
    CancelBrowse,
    Seek,
    SlideStop,
    Dynamics,
    Style(u8, u8),
    Glow,
    Tilt(i8),
    Tracks,
    Adjust(u8, i32),
    React(u8),
    Tint(u32),
    Knob(usize, i8),
    Scope(bool),
    Edge(u8),
    Recall,
    TryHit,
    IdleTest,
    Flip,
    Background,
    Shape(u8),
    Point(usize),
    SetOrigin,
    Effect(u8),
    Period(i8),
    Reverse,
    Play,
    StepTime,
    Restart,
    Stream,
    Same,
    Custom,
    Pick(Pick),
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
    gradient_stop: usize,
    scenes: bool,
    panel: usize,
    slot: usize,
    mixer: bool,
    solo: bool,
    library: scene::Library,
    events: scene::Events,
    background: bool,
    gauge: Option<hall::Gauge>,
    test_clock: Option<Instant>,
    since: [u64; 256],
    released: [u64; 256],
    gallery: Option<(bool, usize, Instant)>,
    scrub: bool,
    sliding: Option<bool>,
    glow: bool,
    tilt: u8,
    board: Option<board::Board>,
    tracks: bool,
    dynamics: bool,
    group: usize,
    node: usize,
    motion: bool,
    playing: Option<Instant>,
    elapsed: u64,
    stream: Option<mpsc::SyncSender<Colors>>,
    stopping: bool,
    saved: studio::Studio,
    saved_pixels: [u8; 640],
    saved_keys: actuation::Draft,
    studio: studio::Studio,
    brush: studio::Brush,
    stop: usize,
    layer: usize,
    level: Option<usize>,
    drag: Option<(i32, i32, [bool; 256], bool)>,
    hover: Option<Action>,
    testing: bool,
    held: [bool; 256],
    redo: Vec<(studio::Studio, [u8; 640], usize)>,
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
    undo: Vec<(studio::Studio, [u8; 640], usize)>,
    picker: Option<picker::Picker>,
    recent: Vec<u32>,
}
thread_local! {
    static APP: RefCell<App> = const { RefCell::new(App {
        keys:actuation::Editor::new(),tracking:false,base:None,pending_preview:false, sending_preview:false,
        tab: 0,
        gradient_stop:1,scenes:false,panel:0,slot:0,solo:false,mixer:false,library:scene::Library{entries:Vec::new(),id:[0;16]},events:scene::Events{hits:Vec::new(),last:0,idle:false},background:false,
        gauge:None,test_clock:None,since:[0;256],released:[0;256],gallery:None,scrub:false,sliding:None,glow:false,tilt:40,board:None,tracks:false,dynamics:false,group:0,node:0,motion:false,playing:None,elapsed:0,stream:None,stopping:false,saved:studio::INITIAL,saved_pixels:[0;640],saved_keys:actuation::Draft::EMPTY,studio:studio::INITIAL,brush:studio::Brush{mode:0,stops:[MINT,0x9664ff],direction:0,preset:0},
        layer:0,stop:0,level:None,drag:None,hover:None,testing:false,held:[false;256],redo:Vec::new(),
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
        picker:None,recent:Vec::new(),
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
        self.text(a, s, size, c, center, false);
    }
    fn icon(&self, a: Area, s: &str, size: i32, c: u32) {
        self.text(a, s, size, c, true, true)
    }
    fn text(&self, a: Area, s: &str, size: i32, c: u32, center: bool, icon: bool) {
        unsafe {
            let font = CreateFontW(
                -self.n(size),
                0,
                0,
                0,
                if icon {
                    400
                } else if size >= 20 || (center && size <= 14) {
                    600
                } else {
                    400
                },
                0,
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                if icon {
                    w!("Segoe Fluent Icons")
                } else {
                    w!("Segoe UI")
                },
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
mod board;
mod effects;
mod gallery;
mod mixer;
mod picker;
use mixer::Mix;
use picker::Pick;
mod hall;
mod tracks;
use effects::*;
impl App {
    fn hit(&self, x: i32, y: i32) -> Option<Action> {
        if self.tab == 0
            && self.picker.is_none()
            && self.gallery.is_none()
            && let Some(id) = self.board.as_ref().and_then(|b| b.pick(x, y))
        {
            return Some(Action::Key(id));
        }
        self.controls
            .iter()
            .find(|(area, _)| inside(*area, x, y))
            .map(|(_, a)| *a)
    }
    fn button(&mut self, p: &Paint, a: Area, title: &str, action: Action, active: bool) {
        let hot = self.hover == Some(action);
        let subtle = matches!(
            action,
            Action::Group(_)
                | Action::Scenes(_)
                | Action::Panel(_)
                | Action::React(_)
                | Action::Mode(_)
                | Action::Effect(_)
                | Action::Direction(_)
                | Action::Visibility(_)
                | Action::Tab(_)
                | Action::Layer(_)
                | Action::Undo
                | Action::Redo
        );
        let (x, y, w, h) = a;
        if let Action::Tab(i) = action {
            let color = if active {
                MINT
            } else if hot {
                INK
            } else {
                DIM
            };
            if active || hot {
                p.fill(a, if active { 0x2b263d } else { PANEL }, 15)
            }
            p.icon(
                (x + 9, y, 26, h),
                ["\u{e706}", "\u{e7f4}", "\u{e9d9}", "\u{e8b7}"][i],
                17,
                color,
            );
            p.label((x + 36, y, w - 44, h), title, 15, color, true);
            self.controls.push((a, action));
            return;
        }
        let icon = match action {
            Action::File(true) => Some("\u{e74e}"),
            Action::File(false) => Some("\u{e8e5}"),
            Action::Refresh => Some("\u{e72c}"),
            Action::Undo => Some("\u{e7a7}"),
            Action::Redo => Some("\u{e7a6}"),
            Action::Visibility(i) => Some(if self.studio.visible[i] {
                "\u{e7b3}"
            } else {
                "\u{ed1a}"
            }),
            _ => None,
        };
        if let Some(glyph) = icon {
            if hot || matches!(action, Action::File(_)) {
                p.fill(a, if hot { 0x343644 } else { 0x20222b }, 14)
            }
            if matches!(action, Action::File(_)) {
                p.icon((x + 8, y, 27, h), glyph, 16, DIM);
                p.label((x + 36, y, w - 41, h), title, 14, INK, true);
            } else {
                p.icon(a, glyph, 17, if hot { INK } else { DIM })
            }
            self.controls.push((a, action));
            return;
        }
        let primary = active && !subtle && !matches!(action, Action::Stop(_));
        if active || hot || !subtle {
            p.fill(
                a,
                if primary {
                    if hot { 0xcbbcff } else { MINT }
                } else if active {
                    0x37304f
                } else if hot {
                    0x343744
                } else {
                    0x282b35
                },
                10,
            )
        }
        p.label(
            a,
            title,
            15,
            if primary {
                BG
            } else if active {
                MINT
            } else if subtle && !hot {
                DIM
            } else {
                INK
            },
            true,
        );
        self.controls.push((a, action))
    }
    fn frame(&self, studio: &studio::Studio) -> Colors {
        studio.render(self.time(), &self.library, &self.events)
    }
    fn load_library(&mut self) {
        use std::io::Read;
        let Ok(path) = std::env::current_exe() else {
            return;
        };
        if let Ok(file) = std::fs::File::open(path.with_file_name("Scenes.apexrgb")) {
            let mut bytes = Vec::new();
            if file.take(1048577).read_to_end(&mut bytes).is_ok()
                && let Some(lib) = scene::Library::parse(&bytes)
            {
                self.library = lib;
            }
        }
    }
    fn welcome(&mut self) {
        self.brush.mode = 3;
        self.brush.preset = 1;
        self.brush.paint(&mut self.studio.layers[0], &self.selected);
        self.saved = self.studio.clone();
    }
    fn dirty_design(&self) -> bool {
        self.saved != self.studio || self.saved_pixels != self.pixels
    }
    fn render(&mut self, p: &Paint) {
        self.controls.clear();
        p.fill((0, 0, W, H), BG, 0);
        p.fill((0, 0, W, 68), 0x13141a, 0);
        p.fill((0, 67, W, 1), 0x24262f, 0);
        for i in 0..3 {
            p.fill(
                (36 + i * 10, 24 - i * 4, 7, 21 + i * 4),
                [0x8872ff, MINT, 0xe3daff][i as usize],
                6,
            )
        }
        p.label((77, 10, 165, 47), "Apex Pro", 24, INK, false);
        for (i, title) in ["Lighting", "OLED", "Actuation", "Profiles"]
            .iter()
            .enumerate()
        {
            self.button(
                p,
                (251 + i as i32 * 134, 14, 126, 40),
                title,
                Action::Tab(i),
                self.tab == i,
            )
        }
        p.label((815, 12, 175, 42), "2019    ·    Nordic ISO", 14, DIM, true);
        if self.gauge.is_none() {
            self.button(p, (1002, 14, 42, 40), "Refresh", Action::Refresh, false);
        }
        if self.tab == 0 {
            self.button(
                p,
                (460, 81, 138, 35),
                "Paint layers",
                Action::Scenes(false),
                !self.scenes,
            );
            self.button(
                p,
                (604, 81, 165, 35),
                "Scenes & reactions",
                Action::Scenes(true),
                self.scenes,
            );
        }
        let dirty = if self.tab == 2 {
            self.keys.draft != self.saved_keys
        } else {
            self.dirty_design()
        };
        let title = [
            "Lighting studio",
            "OLED canvas",
            "Actuation",
            "Onboard profiles",
        ][self.tab];
        if self.tab == 0 && self.scenes && self.gallery.is_none() {
            self.button(
                p,
                (36, 80, 224, 37),
                &format!(
                    "Effect layers     {} / {}     {}",
                    self.slot + 1,
                    self.studio.count(),
                    if self.mixer { "▴" } else { "▾" }
                ),
                Action::Mix(Mix::Toggle),
                self.mixer,
            );
        } else {
            p.label((36, 76, 250, 42), title, 24, INK, false);
        }
        if self.tab != 3 && self.gauge.is_none() {
            if dirty {
                p.label((282, 82, 160, 32), "Unsaved changes", 14, 0xe6bf88, false)
            }
            self.button(p, (802, 81, 106, 35), "Open", Action::File(false), false);
            self.button(
                p,
                (918, 81, 126, 35),
                if self.tab == 2 {
                    "Save keys"
                } else {
                    "Save design"
                },
                Action::File(true),
                false,
            );
        }
        match self.tab {
            0 => self.lighting(p),
            1 => self.display(p),
            3 => self.profiles(p),
            _ => self.actuation(p),
        }
        p.fill((36, 691, 1008, 1), 0x2a2d37, 0);
        let hint=match self.hover {
            _ if self.picker.is_some()=>Some("Preview only. Enter uses the colour. Esc cancels. Click Original to reset.".into()),
            Some(Action::Tilt(_))=>Some("Scroll over the keyboard to tilt it. Click the angle to return to 40°. Lighting stays unchanged.".into()),
            Some(Action::Glow)=>Some("Switch between black and full-colour key tops without moving the keys.".into()),
            Some(Action::Recall)=>Some("Click to select these keys on the layout.".into()),
            Some(Action::Mix(Mix::Solo))=>Some("Preview just this layer against black. Playback on the keyboard keeps the full mix.".into()),
            Some(Action::Mix(Mix::Blend(_)))=>Some("Cycle the Base and Idle blend mode. Reactions have their own blend setting.".into()),
            Some(Action::ForgetBottom)=>Some("Remove this switch’s local calibration. Keyboard settings stay unchanged.".into()),
            Some(Action::Mix(Mix::Toggle))=>Some("Stack up to four scenes. Higher layers draw over lower layers.".into()),
            Some(Action::Mix(Mix::Show(_)))=>Some("Hide or show this entire effect layer.".into()),
            Some(Action::Mix(Mix::Pick(_)))=>Some("Choose a layer to edit. Key counts show the base mask.".into()),
            Some(Action::Mix(Mix::Select))=>Some("Select the keys assigned to this layer’s base effect.".into()),
            Some(Action::Background)=>Some("Opt in to Apex Pro presses outside this window during USB playback. No text or input history is saved.".into()),
            Some(Action::React(_))=>Some("Fade lights one key, Line follows its row, Ripple spreads outward and Flash lights the whole area.".into()),
            Some(Action::Undo)=>Some("Undo the last display edit    Ctrl+Z".into()),
            Some(Action::Redo)=>Some("Redo the display edit    Ctrl+Y".into()),
            Some(Action::Refresh)=>Some("Refresh the USB connection".into()),
            Some(Action::Same)=>Some("Select all keys matching the selected colour.".into()),
            Some(Action::Visibility(i))=>Some(if self.studio.visible[i]{"Hide this layer"}else{"Show this layer"}.into()),
            Some(Action::Key(id)) if self.tab==0=>layout().iter().find(|k|k.id==id).map(|k|format!("{}   ·   #{:06X}   ·   Right-click to sample the final colour",k.label,self.frame(&self.studio)[id])),
            Some(Action::Color(_)|Action::Preset(_)|Action::Direction(_))=>Some("Click to fill the selection in this layer. Ctrl+Z undoes a fill.".into()),
            Some(Action::Mode(_))=>Some("Previewing this brush. Choose a colour or use Fill selection to keep it.".into()),
            Some(Action::Fill)=>Some("Previewing the fill. Click to keep it in this layer.".into()),
            Some(Action::Apply) if self.tab==0=>Some("Send the entire lighting design to the keyboard temporarily. Close GG and Prism first.".into()),
            Some(Action::Erase)=>Some("Reveal the layers underneath. For unlit keys, fill with black instead.".into()),
            Some(Action::Hall)=>Some("Keep all switches released while the monitor learns rest. Esc stops sampling.".into()),
            Some(Action::Test) if self.gauge.is_some()=>Some("Stop polling and discard live history. Saved references stay on this PC.".into()),
            Some(Action::Test)=>Some("Show digital key events and hold times in this window.".into()),
            _=>None,
        };
        p.label(
            (36, 696, 1008, 40),
            hint.as_deref().unwrap_or(&self.status),
            16,
            DIM,
            false,
        );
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
    fn time(&self) -> u64 {
        self.elapsed + self.playing.map_or(0, |t| t.elapsed().as_millis() as u64)
    }
    fn pause(&mut self, h: HWND) {
        self.elapsed = self.time();
        self.playing = None;
        self.held.fill(false);
        if self.stream.is_some() {
            self.events.hits.clear();
        }
        if self.stream.take().is_some() {
            self.input_mode(h);
            if let Some((t, _)) = &mut self.job {
                *t = Instant::now();
            }
            self.stopping = true;
            self.status = "Returning control to the keyboard…".into();
        }
        unsafe {
            KillTimer(h, 2);
        }
    }
    fn play(&mut self, h: HWND) {
        if self.playing.is_none() {
            self.playing = Some(Instant::now());
            unsafe {
                SetTimer(h, 2, 50, None);
            }
        }
    }
    fn motion_editor(&mut self, p: &Paint) {
        let i = self.layer;
        for (j, name) in ["Still", "Breathe", "Across", "Down", "Ripple"]
            .iter()
            .enumerate()
        {
            self.button(
                p,
                (305 + j as i32 * 86, 444, 82, 33),
                name,
                Action::Effect(j as u8),
                self.studio.effect[i] == j as u8,
            );
        }
        p.label((310, 488, 100, 34), "Cycle", 16, INK, false);
        self.button(p, (392, 488, 40, 34), "−", Action::Period(-1), false);
        p.label(
            (435, 488, 93, 34),
            &format!("{} sec", self.studio.period[i]),
            16,
            INK,
            true,
        );
        self.button(p, (531, 488, 40, 34), "+", Action::Period(1), false);
        self.button(
            p,
            (588, 488, 138, 34),
            "Reverse",
            Action::Reverse,
            self.studio.reverse[i],
        );
        let duration = self.studio.period[i] as u64 * 1000;
        p.fill((310, 540, 416, 4), 0x393c4b, 3);
        p.fill(
            (
                310,
                540,
                (self.time() % duration * 416 / duration) as i32,
                4,
            ),
            MINT,
            3,
        );
        self.button(
            p,
            (308, 563, 140, 43),
            if self.playing.is_some() {
                "Pause"
            } else {
                "Preview"
            },
            Action::Play,
            false,
        );
        self.button(p, (456, 563, 85, 43), "+0.1 s", Action::StepTime, false);
        if self.stream.is_some() {
            p.label((550, 563, 178, 43), "Live on keyboard", 16, MINT, true);
        } else {
            self.button(
                p,
                (550, 563, 178, 43),
                "Play on keyboard",
                Action::Stream,
                true,
            );
        }
    }
    fn lighting(&mut self, p: &Paint) {
        let keys = layout();
        let count = keys.iter().filter(|k| self.selected[k.id]).count();
        p.label(
            (36, 128, 134, 34),
            &format!("{count} keys selected"),
            15,
            INK,
            false,
        );
        for (i, title) in [
            "All", "WASD", "Arrows", "Pad", "F keys", "Letters", "Invert", "None",
        ]
        .iter()
        .enumerate()
        {
            self.button(
                p,
                (175 + i as i32 * 67, 129, 65, 32),
                title,
                Action::Group(i),
                false,
            );
        }
        self.button(p, (948, 129, 42, 32), "Undo", Action::Undo, false);
        self.button(p, (1002, 129, 42, 32), "Redo", Action::Redo, false);
        self.button(
            p,
            (720, 129, 93, 32),
            if self.glow {
                "Black caps"
            } else {
                "Full colour"
            },
            Action::Glow,
            false,
        );
        self.button(p, (820, 129, 32, 32), "−", Action::Tilt(-5), false);
        self.button(
            p,
            (854, 129, 49, 32),
            &format!("{}°", self.tilt),
            Action::Tilt(0),
            false,
        );
        self.button(p, (905, 129, 32, 32), "+", Action::Tilt(5), false);
        let mut preview = self.studio.clone();
        let mut brush = self.brush;
        match self.hover {
            Some(Action::Color(c)) => brush.stops[self.stop] = c,
            Some(Action::Preset(i)) => brush.preset = i,
            Some(Action::Direction(i)) => brush.direction = i,
            Some(Action::Mode(i)) => brush.mode = i,
            _ => (),
        }
        if matches!(
            self.hover,
            Some(
                Action::Fill
                    | Action::Color(_)
                    | Action::Mode(_)
                    | Action::Preset(_)
                    | Action::Direction(_)
            )
        ) {
            brush.paint(&mut preview.layers[self.layer], &self.selected)
        }
        self.preview_colour(&mut preview);
        if self.solo && self.mixer && self.scenes {
            preview.enabled = [false; 4];
            preview.enabled[self.slot] = true;
            preview.layers[0].fill(0);
            preview.visible = [false; 3];
            preview.slot_mut(self.slot).composite = 0;
        }
        let frame = if let Some((idle, page, start)) = self.gallery {
            let id = match self.hover {
                Some(Action::Choose(i)) => i,
                _ => {
                    let current = if idle {
                        self.studio.slot(self.slot).idle
                    } else {
                        self.studio.slot(self.slot).base
                    };
                    if current as usize / 9 == page {
                        current
                    } else {
                        page as u8 * 9
                    }
                }
            };
            self.audition(id, idle, start.elapsed().as_millis() as u64)
        } else {
            self.frame(&preview)
        };
        let inspect = match self.hover {
            Some(Action::Recall) => Some(self.scope()),
            Some(Action::Mix(Mix::Pick(i))) if i < self.studio.count() => {
                Some(self.studio.slot(i).mask[0])
            }
            _ => None,
        };
        let all = count == keys.len();
        let mut colours = frame;
        let mut marked = [false; 256];
        for k in &keys {
            if inspect.as_ref().is_some_and(|m| !m[k.id]) {
                colours[k.id] = 0;
            }
            marked[k.id] = inspect
                .as_ref()
                .map_or(self.selected[k.id] && !all, |m| m[k.id]);
        }
        let angle = self.tilt;
        if self.board.as_ref().is_none_or(|b| b.angle != angle) {
            self.board = Some(board::Board::new(angle));
        }
        let board = self.board.as_mut().unwrap();
        board.paint(p, &colours, &marked, self.hover, &self.pixels, self.glow);
        board.controls(&mut self.controls);
        if let Some((x, y, _, _)) = self.drag {
            let (a, b) = self.point;
            let (l, t, w, h) = (x.min(a), y.min(b), (x - a).abs(), (y - b).abs());
            for rect in [
                (l, t, w, 1),
                (l, t + h, w, 1),
                (l, t, 1, h),
                (l + w, t, 1, h),
            ] {
                p.fill(rect, MINT, 0)
            }
        }
        if self.picker.is_some() {
            self.colour_view(p);
            return;
        }
        if self.gallery.is_some() {
            self.gallery_view(p);
            return;
        }
        if self.scenes && self.mixer {
            self.mixer_view(p);
            return;
        }
        if self.scenes {
            self.scene_editor(p);
            return;
        }
        for area in [
            (36, 430, 245, 197),
            (293, 430, 451, 197),
            (756, 430, 288, 197),
        ] {
            let (x, y, w, h) = area;
            p.fill(area, 0x2a2c36, 24);
            p.fill((x + 1, y + 1, w - 2, h - 2), PANEL, 23)
        }
        p.label((53, 439, 210, 29), "Layers", 17, INK, false);
        for i in 0..3 {
            let y = 471 + (2 - i as i32) * 38;
            let n = self.studio.layers[i]
                .iter()
                .filter(|c| **c != studio::CLEAR)
                .count();
            let title = format!(
                "{}  ·  {}",
                ["Base", "Accent", "Top"][i],
                if n == 0 {
                    "Empty".into()
                } else {
                    format!("{}%", self.studio.opacity[i])
                }
            );
            self.button(
                p,
                (50, y, 169, 32),
                &title,
                Action::Layer(i),
                self.layer == i,
            );
            self.button(
                p,
                (224, y, 43, 32),
                if self.studio.visible[i] {
                    "Hide"
                } else {
                    "Show"
                },
                Action::Visibility(i),
                false,
            );
        }
        self.button(
            p,
            (50, 586, 217, 30),
            "Erase selection",
            Action::Erase,
            false,
        );
        if self.motion {
            self.motion_editor(p)
        } else {
            for (i, name) in ["Solid", "Linear", "Radial", "Presets"].iter().enumerate() {
                self.button(
                    p,
                    (307 + i as i32 * 106, 444, 100, 33),
                    name,
                    Action::Mode(i),
                    self.brush.mode == i,
                )
            }
            if self.brush.mode != 3 {
                for i in 0..if self.brush.mode == 0 { 1 } else { 2 } {
                    let x = 307 + i as i32 * 126;
                    let c = self.brush.stops[i];
                    self.button(
                        p,
                        (x, 487, 120, 33),
                        &format!("      #{c:06X}"),
                        Action::Stop(i),
                        self.stop == i,
                    );
                    p.fill((x + 9, 494, 19, 19), c, 18);
                }
                self.button(p, (560, 487, 87, 33), "Custom", Action::Custom, false);
                self.button(p, (654, 487, 76, 33), "Black", Action::Color(0), false);
                for (i, c) in PALETTE.iter().enumerate() {
                    let a = (309 + i as i32 * 43, 531, 30, 30);
                    p.fill(a, *c, 30);
                    self.controls.push((a, Action::Color(*c)));
                }
            } else {
                for (i, (name, _)) in studio::PALETTES.iter().enumerate() {
                    let x = 307 + (i as i32 % 4) * 106;
                    let y = 484 + (i as i32 / 4) * 44;
                    let a = (x, y, 101, 40);
                    if self.brush.preset == i || self.hover == Some(Action::Preset(i)) {
                        p.fill(a, 0x36324b, 8)
                    }
                    p.label((x, y, 101, 27), name, 14, INK, true);
                    let mut sample = self.brush;
                    sample.preset = i;
                    for j in 0..28 {
                        p.fill(
                            (x + 8 + j * 3, y + 28, 3, 6),
                            sample.sample(j as f32 / 27.),
                            0,
                        )
                    }
                    self.controls.push((a, Action::Preset(i)));
                }
            }
            for i in 0..140 {
                p.fill(
                    (308 + i * 3, 575, 3, 7),
                    self.brush.sample(i as f32 / 139.),
                    0,
                )
            }
            if matches!(self.brush.mode, 1 | 3) {
                for (i, name) in ["Across", "Down", "Diagonal", "Rising"].iter().enumerate() {
                    self.button(
                        p,
                        (307 + i as i32 * 106, 589, 100, 28),
                        name,
                        Action::Direction(i),
                        self.brush.direction == i,
                    )
                }
            } else {
                p.label(
                    (307, 588, 420, 30),
                    "Pick a colour to fill the selection.",
                    14,
                    DIM,
                    false,
                );
            }
        }
        for (i, (name, v)) in [
            ("Layer opacity", self.studio.opacity[self.layer]),
            ("Overall brightness", self.studio.brightness),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 442 + i as i32 * 58;
            p.label((775, y, 176, 25), name, 16, INK, false);
            p.label((966, y, 62, 25), &format!("{v}%"), 16, MINT, true);
            p.fill((779, y + 37, 240, 5), 0x393c4b, 4);
            let w = v as i32 * 240 / 100;
            if w > 0 {
                p.fill((779, y + 37, w, 5), MINT, 4)
            }
            p.fill((771 + w, y + 31, 17, 17), 0xe5deff, 17);
            self.controls
                .push(((769, y + 25, 262, 28), Action::Level(i)));
        }
        if self.motion {
            self.button(
                p,
                (771, 568, 258, 45),
                "Restart from beginning",
                Action::Restart,
                false,
            );
        } else {
            self.button(
                p,
                (771, 568, 258, 45),
                "Fill selection",
                Action::Fill,
                false,
            );
        }
        self.button(
            p,
            (36, 637, 162, 42),
            if self.motion {
                "Edit colours"
            } else {
                "Motion effects"
            },
            Action::Motion,
            false,
        );
        self.button(p, (208, 637, 150, 42), "Select same", Action::Same, false);
        p.label(
            (372, 637, 211, 42),
            if self.stream.is_some() {
                "Live on keyboard"
            } else if self.playing.is_some() {
                "Local preview"
            } else {
                "Drag to select keys"
            },
            15,
            DIM,
            false,
        );
        self.button(
            p,
            (585, 637, 226, 42),
            "Restore onboard RGB",
            Action::Restore,
            false,
        );
        self.button(
            p,
            (823, 637, 221, 42),
            if self.stream.is_some() {
                "Stop playback"
            } else if self.studio.animated() {
                "Apply one frame"
            } else {
                "Apply lighting"
            },
            if self.stream.is_some() {
                Action::Stream
            } else {
                Action::Apply
            },
            !self.motion || self.stream.is_some(),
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
        p.fill((92, 188, 896, 280), 0x0b0c11, 0);
        for x in (0..128).step_by(4) {
            for y in (0..40).step_by(4) {
                p.fill((95 + x * 7, 191 + y * 7, 2, 2), 0x30313e, 2)
            }
        }
        p.fill((36, 569, 1008, 95), PANEL, 20);
        p.label((58, 583, 220, 30), "OLED preview", 17, INK, false);
        p.label(
            (58, 615, 490, 28),
            "The guide dots only appear in the editor.",
            15,
            DIM,
            false,
        );
        p.fill((867, 593, 144, 56), 0x060609, 10);
        self.button(p, (571, 594, 114, 42), "Undo", Action::Undo, false);
        self.button(p, (699, 594, 114, 42), "Redo", Action::Redo, false);
        for y in 0..40 {
            for x in 0..128 {
                if self.pixels[(16 * y + x / 8) as usize] & (128 >> (x % 8)) != 0 {
                    p.fill((875 + x, 601 + y, 1, 1), INK, 0);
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
            "Stored mode and global label    /    Purple distances come from linked snapshots",
            18,
            INK,
            false,
        );
        p.fill((36, 179, 1008, 299), PANEL, 20);
        if self.slots.is_empty() {
            p.icon((480, 214, 120, 72), "\u{e8b7}", 46, MINT);
            p.label(
                (90, 291, 900, 42),
                "Read your five saved profiles",
                23,
                INK,
                true,
            );
            p.label((90,337,900,31),"Close GG and Prism, then choose Read all slots. Your keyboard settings stay unchanged.",16,DIM,true);
        } else {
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
        if let Some(g) = &self.gauge {
            p.label((36,131,695,38),&format!("Live travel    /    {} calibrated    ·    ≈ mm or +counts    ·    Amber = key down",g.calibrated()),16,MINT,false);
            p.label(
                (727, 131, 308, 38),
                "Esc to stop    /    Foreground only",
                16,
                DIM,
                true,
            );
        } else {
            p.label(
                (36, 131, 660, 38),
                "Ctrl-click to select multiple switches",
                18,
                INK,
                false,
            );
            self.button(
                p,
                (740, 132, 90, 35),
                "All 61",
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
        }
        p.fill((36, 179, 690, 337), PANEL, 18);
        for k in layout().into_iter().filter(|k| actuation::adjustable(k.id)) {
            let a = (
                52 + k.x * 11,
                197 + (k.y - 1) * 61,
                k.width * 11 - 4,
                k.height * 61 - 5,
            );
            let (x, y, w, h) = a;
            if let Some(g) = &self.gauge {
                g.key(
                    p,
                    k.id,
                    k.label,
                    a,
                    self.held[k.id],
                    self.hover == Some(Action::Switch(k.id)),
                );
                self.controls.push((a, Action::Switch(k.id)));
                continue;
            }
            let selected = self.keys.contains(k.id) && !self.testing;
            let down = self.held[k.id];
            let value = self.keys.draft.tenths(k.id);
            let cached = self.base.as_ref().and_then(|(base, _)| base.value(k.id));
            p.fill(
                a,
                if down {
                    0xffcf78
                } else if selected {
                    MINT
                } else if self.hover == Some(Action::Switch(k.id)) {
                    0x484658
                } else if let Some(depth) = value {
                    studio::mix(0x173e46, 0x513463, depth as f32 / 40.)
                } else {
                    0x282b35
                },
                12,
            );
            p.label(
                (x, y + 3, w, 25),
                k.label,
                15,
                if selected || down { BG } else { INK },
                true,
            );
            if self.testing
                && (down
                    || self.released[k.id] != 0
                        && self.test_ms().saturating_sub(self.released[k.id]) < 600)
            {
                let length = if down {
                    self.test_ms().saturating_sub(self.since[k.id]).min(1000)
                } else {
                    1000 - self.test_ms().saturating_sub(self.released[k.id]) * 1000 / 600
                };
                p.fill(
                    (x + 3, y + h - 5, ((w - 6) as u64 * length / 1000) as i32, 3),
                    if down { BG } else { 0xffcf78 },
                    3,
                );
            }
            let lower = if k.id == 227 {
                "Locked".to_string()
            } else {
                value
                    .or(cached)
                    .map(|v| format!("{}.{}", v / 10, v % 10))
                    .unwrap_or_else(|| "–".into())
            };
            p.label(
                (x, y + h - 27, w, 23),
                &lower,
                14,
                if selected || down {
                    BG
                } else if value.is_some() {
                    INK
                } else {
                    DIM
                },
                true,
            );
            if k.id != 227 {
                self.controls.push((a, Action::Switch(k.id)));
            }
        }
        if let Some(g) = &self.gauge {
            let id = g.id;
            let target = self
                .keys
                .draft
                .tenths(id)
                .or_else(|| self.base.as_ref()?.0.value(id));
            g.render(p, target);
            let saved = g.saved();
            let ready = g.ready();
            self.button(
                p,
                (759, 457, if saved { 175 } else { 268 }, 41),
                if saved {
                    "Update full press"
                } else {
                    "Save full press"
                },
                Action::CaptureBottom,
                ready,
            );
            if saved {
                self.button(p, (941, 457, 86, 41), "Reset", Action::ForgetBottom, false);
            }
            self.button(p, (54, 603, 168, 45), "Stop monitor", Action::Test, true);
            return;
        }
        p.fill((742, 179, 302, 337), PANEL, 18);
        p.label(
            (762, 197, 262, 26),
            &format!("Target for {selection}"),
            17,
            INK,
            false,
        );
        let v = self.keys.target;
        let mm = format!("{}.{} mm", v / 10, v % 10);
        self.button(p, (762, 243, 45, 43), "−", Action::Step(-1), false);
        p.label((812, 234, 162, 58), &mm, 30, INK, true);
        self.button(p, (979, 243, 45, 43), "+", Action::Step(1), false);
        p.fill((768, 316, 249, 5), 0x393c4b, 4);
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
            true,
        );
        self.button(
            p,
            (762, 437, 262, 44),
            "Clear selected edits",
            Action::UnsetKeys,
            false,
        );
        let count = self.keys.draft.edits().count();
        p.fill((36, 581, 1008, 90), PANEL, 16);
        self.button(
            p,
            (54, 603, 168, 45),
            if self.testing {
                "Stop testing"
            } else {
                "Test keys"
            },
            Action::Test,
            self.testing,
        );
        if self.testing {
            self.live_test(p);
            p.label((36,527,980,38),"Amber keys are down. Numbers are configured distances. Bars show hold time, not analog travel.",16,DIM,false);
            return;
        }
        p.label(
            (247, 590, 570, 34),
            "Digital timing or live Hall signal",
            18,
            INK,
            false,
        );
        p.label(
            (247, 626, 570, 30),
            "Release all keys when starting. Click any switch to inspect it.",
            15,
            DIM,
            false,
        );
        self.button(
            p,
            (828, 603, 198, 45),
            "Monitor all keys",
            Action::Hall,
            true,
        );
        self.button(
            p,
            (36, 527, 164, 37),
            "Load snapshot",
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
            if can_preview(self, b) {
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
                p.label(
                    (608, 527, 430, 37),
                    "Local only   /   Requires a matching per-key slot",
                    15,
                    DIM,
                    true,
                );
            }
        } else {
            p.label((214,527,826,37),&format!("{count} local edits   /   Open a linked slot in Profiles or load a GG snapshot to compare values."),16,DIM,false);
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
        self.redo.clear();
        self.undo
            .push((self.studio.clone(), self.pixels, self.slot));
    }
    fn undo(&mut self) {
        if let Some((colors, pixels, slot)) = self.undo.pop() {
            self.redo
                .push((self.studio.clone(), self.pixels, self.slot));
            self.studio = colors;
            self.slot = slot.min(self.studio.count() - 1);
            self.pixels = pixels;
            self.status = "Display edit undone.".into();
        }
    }
    fn submit(&mut self, h: HWND, r: Request) {
        if self.job.is_some() {
            self.status = "USB is busy. Finish the current operation first.".into();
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
            Err(mpsc::TryRecvError::Empty)
                if self.stream.is_some() || self.gauge.is_some() || t.elapsed().as_secs() < 24 =>
            {
                return;
            }
            _ => {
                self.stopping = false;
                self.stream = None;
                self.events.hits.clear();
                self.input_mode(h);
                self.status = "USB did not respond. Check the keyboard and restart the app.".into();
                unsafe {
                    KillTimer(h, 1);
                }
                return;
            }
        }
        if self.stream.is_some() {
            self.stream = None;
            self.events.hits.clear();
            self.input_mode(h);
            self.pause(h);
        }
        self.stopping = false;
        if self.gauge.is_some() {
            self.stop_test(h);
        }
        self.sending_preview = false;
        self.job = None;
        unsafe {
            KillTimer(h, 1);
        }
    }
    fn action(&mut self, h: HWND, a: Action) {
        if self.picker.is_some() && !matches!(a, Action::Pick(_)) {
            return;
        }
        if self.gauge.is_some()
            && !matches!(
                a,
                Action::Test
                    | Action::Tab(_)
                    | Action::CaptureBottom
                    | Action::ForgetBottom
                    | Action::Switch(_)
            )
        {
            return;
        }
        if self.gallery.is_some()
            && !matches!(
                a,
                Action::CancelBrowse | Action::Browse(_) | Action::Choose(_)
            )
        {
            self.close_gallery(h);
            if !matches!(a, Action::Tab(_) | Action::Scenes(_)) {
                return;
            }
        }
        if matches!(a, Action::Fill | Action::Erase)
            && !layout().iter().any(|k| self.selected[k.id])
        {
            self.status = "Select keys on the layout first.".into();
            return;
        }
        if matches!(
            a,
            Action::Fill | Action::Erase | Action::Visibility(_) | Action::Clear | Action::Invert
        ) {
            self.checkpoint();
        }
        match a {
            Action::Tab(t) => {
                if t != 0 {
                    self.board = None;
                }
                if t != 0 && self.playing.is_some() {
                    self.pause(h);
                }
                self.held.fill(false);
                self.stop_test(h);
                self.hover = None;
                if self.tab == 0 && t != 0 {
                    self.events.hits.clear();
                    self.background = false;
                }
                self.tab = t;
                self.focus = None;
                self.drawing = None
            }
            Action::ForgetBottom => {
                if let Some(g) = self.gauge.as_mut() {
                    self.status = g.clear();
                }
            }
            Action::Switch(id) => {
                if let Some(g) = self.gauge.as_mut() {
                    g.id = id;
                    self.status="Selected switch changed. Choose Save full press only while holding it down.".into();
                    return;
                }
                self.keys.select(id, unsafe { GetKeyState(17) } < 0);
                if self.keys.count() == 1
                    && let Some(v) = self
                        .keys
                        .draft
                        .tenths(id)
                        .or_else(|| self.base.as_ref()?.0.value(id))
                {
                    self.keys.target = v;
                }
            }
            Action::SwitchGroup(wasd) => {
                self.keys.group(wasd);
                let mut values = layout()
                    .into_iter()
                    .filter(|k| self.keys.contains(k.id))
                    .map(|k| {
                        self.keys
                            .draft
                            .tenths(k.id)
                            .or_else(|| self.base.as_ref()?.0.value(k.id))
                    });
                if let Some(Some(value)) = values.next()
                    && values.all(|v| v == Some(value))
                {
                    self.keys.target = value;
                }
            }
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
                if self.scenes
                    && (self.mixer || self.panel == 1 || self.studio.slot(self.slot).base == 7)
                {
                    self.play(h);
                    self.events
                        .event(self.time(), id, self.studio.slot(self.slot).edge == 1);
                }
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
                        3 => (83..=99).contains(&id),
                        4 => (58..=69).contains(&id),
                        5 => (4..=29).contains(&id),
                        6 => !*s,
                        _ => false,
                    }
                }
            }
            Action::Mix(op) => self.mix_action(h, op),
            Action::Scenes(v) => {
                self.solo = false;
                self.mixer = false;
                self.tracks = false;
                self.scenes = v;
                if !v && self.studio.slot(self.slot).base != 0 {
                    self.status="A scene covers painted keys. Choose Painted layers in Base to see the underlying design.".into();
                }
                self.focus = None;
            }
            Action::Panel(i) => {
                if i != 2 {
                    self.events.idle = false;
                    self.events.last = self.time();
                }
                self.group = 0;
                self.node = 0;
                self.dynamics = false;
                self.panel = i;
                self.focus = None;
            }
            Action::Recipe(idle) => {
                if self.stream.is_some() {
                    self.status = "Stop keyboard playback before browsing local previews.".into();
                    return;
                }
                let id = if idle {
                    self.studio.slot(self.slot).idle
                } else {
                    self.studio.slot(self.slot).base
                };
                self.gallery = Some((idle, id as usize / 9, Instant::now()));
                self.focus = None;
                unsafe {
                    SetTimer(h, 5, 66, None);
                }
            }
            Action::CancelBrowse => self.close_gallery(h),
            Action::Browse(d) => {
                if let Some((_, page, _)) = &mut self.gallery {
                    let pages = (9 + self.library.entries.len()).div_ceil(9);
                    *page = (*page as isize + d as isize).rem_euclid(pages as isize) as usize;
                }
            }
            Action::Choose(id) => {
                if let Some((idle, ..)) = self.gallery {
                    self.close_gallery(h);
                    self.checkpoint();
                    let a = self.studio.slot_mut(self.slot);
                    if idle {
                        a.idle = id;
                    } else {
                        a.base = id;
                    }
                    a.library =
                        if a.base >= 9 || a.idle >= 9 || a.edits.iter().any(|e| e.recipe != 0) {
                            self.library.id
                        } else {
                            [0; 16]
                        };
                    self.events = scene::Events {
                        idle: idle && id != 0,
                        ..Default::default()
                    };
                    self.elapsed = 0;
                    self.playing = None;
                    self.play(h);
                    self.status =
                        "Previewing in the app. Play on keyboard starts temporary USB output."
                            .into();
                }
            }
            Action::Tracks => {
                self.tracks = !self.tracks;
                self.group = 0;
                self.node = 0;
                self.focus = None;
            }
            Action::Adjust(code, d) => self.adjust(code, d),
            Action::Glow => self.glow = !self.glow,
            Action::Tilt(step) => {
                self.tilt = if step == 0 {
                    40
                } else {
                    self.tilt.saturating_add_signed(step).min(55)
                };
            }
            Action::Seek | Action::SlideStop => (),

            Action::Scope(all) => {
                if !all && !layout().iter().any(|k| self.selected[k.id]) {
                    self.status = "Select keys first.".into();
                    return;
                }
                self.checkpoint();
                let m = if all { [true; 256] } else { self.selected };
                let a = self.studio.slot_mut(self.slot);
                match self.panel {
                    4 => a.triggers = m,
                    1 | 2 => a.mask[self.panel] = m,
                    _ => a.mask[0] = m,
                }
            }
            Action::Edge(edge) => {
                self.checkpoint();
                self.studio.slot_mut(self.slot).edge = edge;
            }
            Action::Recall => self.selected = self.scope(),
            Action::Point(i) => {
                self.gradient_stop = i;
            }
            Action::Shape(i) => {
                self.checkpoint();
                self.studio.slot_mut(self.slot).shape = i;
                self.studio.slot_mut(self.slot).base = 8;
                self.play(h);
            }
            Action::SetOrigin => {
                let mut selected = layout().into_iter().filter(|k| self.selected[k.id]);
                let Some(k) = selected.next() else { return };
                if selected.next().is_some() {
                    self.status = "Select one key as the gradient origin.".into();
                    return;
                }
                self.checkpoint();
                self.studio.slot_mut(self.slot).origin = k.id as u8;
                self.studio.slot_mut(self.slot).base = 8;
                self.play(h);
            }
            Action::Flip => {
                self.checkpoint();
                self.studio.slot_mut(self.slot).reverse ^= true;
            }
            Action::Knob(i, d) => {
                self.checkpoint();
                let a = self.studio.slot_mut(self.slot);
                let j = self.gradient_stop;
                if i == 7 {
                    if j > 0 && j < 4 {
                        a.points[j] = a.points[j]
                            .saturating_add_signed(d)
                            .clamp(a.points[j - 1] + 1, a.points[j + 1] - 1);
                    }
                    return;
                }
                let (v, step, min, max) = match i {
                    9 => (&mut a.width, 1, 1, 16),
                    8 => (&mut a.opacity, 5, 0, 100),
                    0 => (&mut a.speed, 25, 25, 250),
                    1 => (&mut a.scale, 25, 25, 250),
                    2 => (&mut a.duration, 1, 1, 30),
                    3 => (&mut a.repeat, 1, 1, 4),
                    4 => (&mut a.radius, 1, 1, 24),
                    5 => (&mut a.strength, 5, 0, 100),
                    _ => (&mut a.timeout, 5, 5, 240),
                };
                *v = v.saturating_add_signed(d * step).clamp(min, max);
            }
            Action::IdleTest => {
                if self.studio.slot(self.slot).idle == 0 {
                    self.status = "Choose an idle scene first.".into();
                    return;
                }
                self.events.idle = !self.events.idle;
                self.events.last = self.time();
                self.play(h);
            }
            Action::Background => {
                self.background = !self.background;
                self.status = if self.background {
                    "Only during USB playback, use Apex Pro presses outside this window. No text is saved.".into()
                } else {
                    "React only while this window is focused.".into()
                };
                if self.stream.is_some() {
                    self.input_mode(h);
                }
            }
            Action::Dynamics => {
                self.dynamics = !self.dynamics;
                self.focus = None;
            }
            Action::Style(field, value) => {
                self.checkpoint();
                let a = self.studio.slot_mut(self.slot);
                match field {
                    0 => a.colour_mode = value,
                    1 => a.direction = value,
                    2 => a.blend = value,
                    _ => return,
                }
                if a.kind != 0 {
                    self.action(h, Action::TryHit);
                }
            }
            Action::React(i) => {
                self.checkpoint();
                self.studio.slot_mut(self.slot).kind = i;
                self.events.hits.clear();
                if i != 0 {
                    self.action(h, Action::TryHit)
                }
            }
            Action::Tint(c) => {
                self.checkpoint();
                if self.panel == 3 {
                    self.studio.slot_mut(self.slot).stops[self.gradient_stop] = c;
                    self.activate_gradient();
                    self.play(h);
                    return;
                }
                if self.dynamics && self.panel == 1 {
                    self.studio.slot_mut(self.slot).end_tint = c;
                    self.studio.slot_mut(self.slot).colour_mode = 1;
                } else {
                    self.studio.slot_mut(self.slot).tint = c;
                }
                self.action(h, Action::TryHit);
            }
            Action::TryHit => {
                if self.studio.slot(self.slot).kind == 0 && self.studio.slot(self.slot).base != 7 {
                    self.status =
                        "Choose Fade, Line, Ripple or Flash under Reactive to test a press.".into();
                }
                self.play(h);
                let mask = &self.studio.slot(self.slot).triggers;
                let id = layout()
                    .into_iter()
                    .filter(|k| mask[k.id])
                    .min_by_key(|k| (!self.selected[k.id], k.id != 10))
                    .map_or(10, |k| k.id);
                self.events
                    .event(self.time(), id, self.studio.slot(self.slot).edge == 1);
            }
            Action::Motion => {
                self.motion = !self.motion;
                self.focus = None;
            }
            Action::Play => {
                if self.playing.is_some() {
                    self.pause(h)
                } else {
                    self.play(h)
                }
            }
            Action::Restart => {
                self.events = scene::Events::default();
                self.elapsed = 0;
                if self.playing.is_some() {
                    self.playing = Some(Instant::now())
                }
            }
            Action::StepTime => {
                if self.playing.is_some() {
                    self.pause(h);
                }
                self.elapsed += 100;
            }
            Action::Effect(i) => {
                if i != 0
                    && self.studio.layers[self.layer]
                        .iter()
                        .all(|c| *c == studio::CLEAR)
                {
                    self.status =
                        "Fill this layer with colour first, or select a painted layer.".into();
                    return;
                }
                self.checkpoint();
                self.studio.effect[self.layer] = i;
                if i != 0 {
                    self.play(h)
                } else if !self.studio.animated() {
                    self.pause(h)
                }
            }
            Action::Period(delta) => {
                self.checkpoint();
                self.studio.period[self.layer] = self.studio.period[self.layer]
                    .saturating_add_signed(delta)
                    .clamp(1, 16)
            }
            Action::Reverse => {
                self.checkpoint();
                self.studio.reverse[self.layer] ^= true;
            }
            Action::Stream => {
                if self.stream.is_some() {
                    self.pause(h)
                } else if self.job.is_none() {
                    if !self.studio.animated() {
                        self.status = "Choose a motion effect on a visible layer first.".into();
                        return;
                    }
                    let (tx, rx) = mpsc::sync_channel(1);
                    self.submit(h, Request::Playback(rx));
                    self.stream = Some(tx);
                    self.play(h);
                    self.status =
                        "Playback requested. Edits go live until you stop or leave Lighting."
                            .into();
                    self.input_mode(h);
                }
            }
            Action::Same => {
                let frame = self.frame(&self.studio);
                let mut selected = layout()
                    .into_iter()
                    .filter(|k| self.selected[k.id])
                    .map(|k| frame[k.id]);
                let Some(c) = selected.next() else {
                    self.status = "Pick a key to match its colour.".into();
                    return;
                };
                if selected.any(|v| v != c) {
                    self.status = "Select one colour first, then use Select same.".into();
                    return;
                }

                self.selected = frame.map(|v| v == c);
            }
            Action::CaptureBottom => {
                if let Some(g) = self.gauge.as_mut() {
                    self.status = g.capture();
                }
            }
            Action::Hall => {
                if self.job.is_some() || self.pending_preview || self.testing {
                    self.status = "Finish the current operation before monitoring.".into();
                    return;
                }
                let id = layout()
                    .into_iter()
                    .find(|k| self.keys.contains(k.id))
                    .map_or(4, |k| k.id);
                let (tx, rx) = mpsc::sync_channel(3);
                self.action(h, Action::Test);
                self.gauge = Some(hall::Gauge::new(id, rx));
                self.submit(h, Request::Hall { tx });
                self.status="Live Hall signal   /   Esc stops   /   Ends after 60 seconds or when this window loses focus".into();
            }
            Action::Test => {
                if self.testing {
                    self.stop_test(h)
                } else {
                    self.testing = true;
                    self.since.fill(0);
                    self.released.fill(0);
                    self.test_clock = Some(Instant::now());
                    unsafe {
                        SetTimer(h, 4, 50, None);
                    }
                }
                self.held.fill(false);
                self.focus = None;
            }
            Action::Undo => self.undo(),
            Action::Redo => {
                if let Some((studio, pixels, slot)) = self.redo.pop() {
                    self.undo
                        .push((self.studio.clone(), self.pixels, self.slot));
                    self.studio = studio;
                    self.slot = slot.min(self.studio.count() - 1);
                    self.pixels = pixels;
                    self.status = "Preview edit redone.".into()
                }
            }
            Action::Color(c) => {
                self.brush.stops[self.stop] = c;
                self.action(h, Action::Fill)
            }
            Action::Preset(i) => {
                self.brush.preset = i;
                self.action(h, Action::Fill)
            }
            Action::Layer(i) => self.layer = i,
            Action::Visibility(i) => self.studio.visible[i] = !self.studio.visible[i],
            Action::Stop(i) => self.stop = i,
            Action::Mode(i) => {
                self.brush.mode = i;
                self.stop = 0
            }
            Action::Direction(i) => {
                self.brush.direction = i;
                self.action(h, Action::Fill)
            }
            Action::Level(i) => {
                self.checkpoint();
                if self.focus.is_some() {
                    let v = if i == 0 {
                        &mut self.studio.opacity[self.layer]
                    } else {
                        &mut self.studio.brightness
                    };
                    *v = if *v == 100 { 0 } else { (*v + 5).min(100) };
                } else {
                    self.level = Some(i)
                }
            }
            Action::Fill | Action::Erase => {
                let layer = &mut self.studio.layers[self.layer];
                if a == Action::Fill {
                    self.brush.paint(layer, &self.selected)
                } else {
                    for (id, on) in self.selected.iter().enumerate() {
                        if *on {
                            layer[id] = studio::CLEAR
                        }
                    }
                }
                self.status = if self.stream.is_some() {
                    "Live playback. Changes go to the keyboard until you stop.".into()
                } else if !self.studio.visible[self.layer] {
                    "Edited a hidden layer. Click its eye icon to see it.".into()
                } else {
                    "Local design updated. Use Apply to send the combined frame.".into()
                };
            }
            Action::File(_) if self.stream.is_some() => {
                self.status = "Stop keyboard playback before opening files.".into()
            }
            Action::File(save) => unsafe {
                PostMessageW(h, WM_APP + 1, save as usize, 0);
            },
            Action::Bitmap => unsafe {
                PostMessageW(h, WM_APP + 2, 0, 0);
            },
            Action::Custom => self.begin_colour(),
            Action::Pick(op) => self.choose_colour(h, op),
            Action::Clear => self.pixels.fill(0),
            Action::Invert => self.pixels.iter_mut().for_each(|v| *v = !*v),
            Action::Slots => self.submit(h, Request::Slots),
            Action::Firmware => self.submit(h, Request::Firmware),
            Action::Refresh => self.submit(h, Request::Detect),
            Action::Apply => self.submit(
                h,
                Request::Feature(Box::new(if self.tab == 0 {
                    rgb(&self.frame(&self.studio))
                } else {
                    oled(&self.pixels)
                })),
            ),
            Action::Restore => {
                if self.stream.is_some() {
                    self.pause(h)
                } else {
                    self.submit(h, Request::Restore)
                }
            }
        }
    }
}
// Set 1 make codes carried by focused Win32 key messages, including the E0 flag.
fn scan_key(code: usize) -> Option<usize> {
    Some(match code {
        1 => 41,
        59..=68 => code - 1,
        87 | 88 => code - 19,
        0x137 => 70,
        70 => 71,
        0x152 => 73,
        0x147 => 74,
        0x149 => 75,
        0x153 => 76,
        0x14f => 77,
        0x151 => 78,
        0x14d => 79,
        0x14b => 80,
        0x150 => 81,
        0x148 => 82,
        69 => 83,
        0x135 => 84,
        55 => 85,
        74 => 86,
        78 => 87,
        0x11c => 88,
        79..=81 => code + 10,
        75..=77 => code + 17,
        71..=73 => code + 24,
        82 => 98,
        83 => 99,
        2..=11 => code + 28,
        12 => 45,
        13 => 46,
        14 => 42,
        15 => 43,
        16..=27 => [20, 26, 8, 21, 23, 28, 24, 12, 18, 19, 47, 48][code - 16],
        28 => 40,
        29 => 224,
        30..=41 => [4, 22, 7, 9, 10, 11, 13, 14, 15, 51, 52, 53][code - 30],
        42 => 225,
        43 => 50,
        44..=53 => [29, 27, 6, 25, 5, 17, 16, 54, 55, 56][code - 44],
        54 => 229,
        56 => 226,
        57 => 44,
        58 => 57,
        86 => 100,
        0x11d => 228,
        0x138 => 230,
        0x15b => 227,
        0x15c => 231,
        _ => return None,
    })
}
unsafe fn reduce(dest: HDC, src: HDC, w: i32, h: i32) {
    SetStretchBltMode(dest, HALFTONE);
    SetBrushOrgEx(dest, 0, 0, null_mut());
    StretchBlt(dest, 0, 0, w / 2, h / 2, src, 0, 0, w, h, SRCCOPY);
}
unsafe fn viewport(h: HWND) -> (f32, i32, i32) {
    let mut rc = RECT::default();
    GetClientRect(h, &mut rc);
    let factor = (rc.right as f32 / W as f32)
        .min(rc.bottom as f32 / H as f32)
        .max(0.1);
    (
        factor,
        (rc.right - (W as f32 * factor).round() as i32) / 2,
        (rc.bottom - (H as f32 * factor).round() as i32) / 2,
    )
}
unsafe fn mouse(h: HWND, lp: LPARAM) -> (i32, i32) {
    let (scale, x, y) = viewport(h);
    (
        ((lp as i16 as i32 - x) as f32 / scale) as i32,
        (((lp >> 16) as i16 as i32 - y) as f32 / scale) as i32,
    )
}
// The window and all GDI objects stay on the UI thread. USB workers only return strings.
unsafe extern "system" fn window(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_GETMINMAXINFO => {
            let mm = &mut *(lp as *mut MINMAXINFO);
            mm.ptMinTrackSize = POINT { x: 810, y: 600 };
            return 0;
        }
        WM_CREATE => APP.with_borrow_mut(|s| {
            s.welcome();
            s.load_library();
            s.submit(h, Request::Detect)
        }),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            let factor = if viewport(h).0 <= 1.35 && r.right * r.bottom <= 1_650_000 {
                2
            } else {
                1
            };
            r.right *= factor;
            r.bottom *= factor;
            let buf = CreateCompatibleDC(dc);
            let bmp = CreateCompatibleBitmap(dc, r.right, r.bottom);
            let prev = SelectObject(buf, bmp);
            let p = Paint {
                dc: buf,
                scale: viewport(h).0 * factor as f32,
            };
            let brush = CreateSolidBrush(bgr(BG));
            FillRect(buf, &r, brush);
            DeleteObject(brush);
            let (_, x, y) = viewport(h);
            SetViewportOrgEx(buf, x * factor, y * factor, null_mut());
            APP.with_borrow_mut(|s| s.render(&p));
            SetViewportOrgEx(buf, 0, 0, null_mut());
            if factor == 2 {
                reduce(dc, buf, r.right, r.bottom)
            } else {
                BitBlt(dc, 0, 0, r.right, r.bottom, buf, 0, 0, SRCCOPY);
            }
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
        WM_TIMER if wp == 4 => APP.with_borrow_mut(|s| {
            if let Some(g) = &mut s.gauge {
                g.tick(&s.held);
            }
        }),
        WM_TIMER if wp == 5 => (),
        WM_TIMER if wp == 3 => {
            if !APP.with_borrow(|s| s.stopping) {
                KillTimer(h, 3);
                PostMessageW(h, WM_CLOSE, 0, 0);
            }
            return 0;
        }
        WM_TIMER if wp == 2 => APP.with_borrow_mut(|s| {
            let time = s.time();
            let lifetime = s.studio.lifetime();
            s.events
                .hits
                .retain(|e| time.saturating_sub(e.at) < lifetime);
            if let Some(tx) = &s.stream {
                let _ = tx.try_send(s.frame(&s.studio));
            }
        }),
        WM_TIMER => {
            APP.with_borrow_mut(|s| s.poll(h));
            if APP.with_borrow(|s| s.job.is_some()) {
                return 0;
            }
        }
        n if n == WM_APP + 1 => file_dialog(h, wp != 0),
        n if n == WM_APP + 2 => bitmap_dialog(h),
        n if n == WM_APP + 3 => import_base(h, None),
        n if n == WM_APP + 5 => import_base(h, Some(wp)),
        n if n == WM_APP + 4 => confirm_preview(h, wp != 0),
        WM_DEVICECHANGE => APP.with_borrow_mut(|s| {
            if s.gauge.is_some() {
                s.stop_test(h);
            }
            if s.stream.is_some() {
                s.pause(h);
            }
            s.slots.clear();
            s.links.clear();
            if s.base.take().is_some() {
                s.status =
                    "Device change detected. Reload the snapshot and check the active slot.".into();
            }
        }),
        WM_CHAR if APP.with_borrow(|s| s.picker.is_some()) => APP.with_borrow_mut(|s| {
            if let Some(c) = char::from_u32(wp as u32) {
                s.picker.as_mut().unwrap().input(c);
            }
        }),
        WM_KEYDOWN if APP.with_borrow(|s| s.picker.is_some()) => {
            let pasted = if wp == 86 && GetKeyState(17) < 0 {
                picker::pasted_hex(h)
            } else {
                None
            };
            APP.with_borrow_mut(|s| match wp {
                13 => s.choose_colour(h, Pick::Accept),
                27 => s.choose_colour(h, Pick::Cancel),
                65 if GetKeyState(17) < 0 => s.choose_colour(h, Pick::Hex),
                _ => {
                    if let Some(c) = pasted {
                        s.choose_colour(h, Pick::Recent(c));
                    }
                }
            })
        }
        0x02a3 => APP.with_borrow_mut(|s| s.hover = None),
        WM_KILLFOCUS => APP.with_borrow_mut(|s| {
            if s.testing {
                s.stop_test(h);
            } else if !s.background || s.stream.is_none() {
                s.held.fill(false);
            }
            s.hover = None;
        }),
        WM_KEYDOWN if APP.with_borrow(|s| s.gallery.is_some()) && matches!(wp, 27 | 37 | 39) => APP
            .with_borrow_mut(|s| {
                s.action(
                    h,
                    match wp {
                        27 => Action::CancelBrowse,
                        37 => Action::Browse(-1),
                        _ => Action::Browse(1),
                    },
                )
            }),
        WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP if APP.with_borrow(|s| s.testing) => {
            if wp == 0x73 && msg == WM_SYSKEYDOWN {
                return DefWindowProcW(h, msg, wp, lp);
            }
            APP.with_borrow_mut(|s| {
                if wp == 27 {
                    s.stop_test(h)
                } else if let Some(id) =
                    scan_key(((lp >> 16) & 511) as usize).filter(|id| actuation::adjustable(*id))
                {
                    let down = matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN);
                    let now = s.test_ms();
                    if down && !s.held[id] {
                        s.since[id] = now;
                        s.released[id] = 0;
                    }
                    if !down && s.held[id] {
                        s.released[id] = now;
                    }
                    s.held[id] = down;
                }
            })
        }
        WM_INPUT => {
            if APP.with_borrow(|s| s.background && s.stream.is_some())
                && let Some((id, down)) = board_input(lp)
            {
                APP.with_borrow_mut(|s| s.trigger(id, down));
            }
            return DefWindowProcW(h, msg, wp, lp);
        }
        WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP
            if APP.with_borrow(|s| {
                s.tab == 0
                    && s.picker.is_none()
                    && s.gallery.is_none()
                    && s.playing.is_some()
                    && s.studio.scenes_active()
                    && !(s.focus.is_some() && matches!(wp, 13 | 32) || wp == 9)
            }) =>
        {
            if wp == 0x73 && msg == WM_SYSKEYDOWN {
                return DefWindowProcW(h, msg, wp, lp);
            }
            APP.with_borrow_mut(|s| {
                if (!s.background || s.stream.is_none())
                    && let Some(id) = scan_key(((lp >> 16) & 511) as usize)
                {
                    s.trigger(id, matches!(msg, WM_KEYDOWN | WM_SYSKEYDOWN));
                }
                if msg == WM_KEYDOWN && wp == 27 {
                    s.pause(h);
                }
                if msg == WM_KEYDOWN && GetKeyState(17) < 0 && lp & (1 << 30) == 0 {
                    match wp {
                        90 => s.undo(),
                        89 => s.action(h, Action::Redo),
                        83 | 79 => s.action(h, Action::File(wp == 83)),
                        65 => s.action(h, Action::Group(0)),
                        _ => (),
                    }
                }
            });
        }
        WM_KEYDOWN => APP.with_borrow_mut(|s| {
            let n = s.controls.len();
            if n == 0 {
                return;
            }
            match wp {
                89 if s.tab < 2 && GetKeyState(17) < 0 => s.action(h, Action::Redo),
                83 | 79 if s.tab < 3 && GetKeyState(17) < 0 && lp & (1 << 30) == 0 => {
                    s.action(h, Action::File(wp == 83))
                }
                65 if s.tab == 0 && GetKeyState(17) < 0 => s.action(h, Action::Group(0)),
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
        WM_MOUSEWHEEL => {
            let mut pt = POINT {
                x: lp as i16 as i32,
                y: (lp >> 16) as i16 as i32,
            };
            ScreenToClient(h, &mut pt);
            let (scale, dx, dy) = viewport(h);
            let x = ((pt.x - dx) as f32 / scale) as i32;
            let y = ((pt.y - dy) as f32 / scale) as i32;
            APP.with_borrow_mut(|s| {
                if s.tab == 0
                    && s.gallery.is_none()
                    && s.picker.is_none()
                    && s.drag.is_none()
                    && inside((36, 166, 1008, 256), x, y)
                {
                    let delta = (wp >> 16) as i16;
                    s.action(h, Action::Tilt(5 * delta.signum() as i8));
                    s.hover = None;
                }
            })
        }
        WM_RBUTTONDOWN => APP.with_borrow_mut(|s| {
            let (x, y) = mouse(h, lp);
            if let Some(Action::Key(id)) = s.hit(x, y) {
                if s.brush.mode == 3 {
                    s.brush.mode = 0;
                }
                s.brush.stops[s.stop] = s.frame(&s.studio)[id];
            }
        }),
        WM_LBUTTONDOWN | WM_MOUSEMOVE => {
            let (x, y) = mouse(h, lp);
            if msg == WM_MOUSEMOVE
                && (wp & 1 == 0
                    || APP.with_borrow(|s| {
                        !s.scrub
                            && s.picker.as_ref().is_none_or(|a| a.drag.is_none())
                            && s.sliding.is_none()
                            && s.drag.is_none()
                            && s.level.is_none()
                            && s.drawing.is_none()
                            && !s.tracking
                    }))
            {
                APP.with_borrow_mut(|s| {
                    let next = s.hit(x, y);
                    if next != s.hover {
                        if next.is_some() {
                            let mut ev = TRACKMOUSEEVENT {
                                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                                dwFlags: TME_LEAVE,
                                hwndTrack: h,
                                dwHoverTime: 0,
                            };
                            TrackMouseEvent(&mut ev);
                        }
                        s.hover = next;
                        InvalidateRect(h, null_mut(), 0);
                    }
                });
                let cur = APP.with_borrow(|s| {
                    if s.hit(x, y).is_some() {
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
                    s.hover = None;
                    match s.hit(x, y) {
                        Some(Action::Pick(op)) => {
                            s.choose_colour(h, op);
                            if s.picker.is_none() {
                                return;
                            }
                        }
                        Some(Action::SlideStop) => {
                            if s.tracks {
                                s.select_stop(x);
                            } else {
                                s.pick_gradient(x);
                            }
                            return;
                        }
                        Some(Action::Seek) => {
                            if s.stream.is_some() {
                                return;
                            }
                            s.pause(h);
                            s.scrub = true;
                        }
                        Some(Action::Track) => s.tracking = true,
                        Some(Action::Level(i)) => s.action(h, Action::Level(i)),
                        Some(Action::Key(id)) => {
                            s.drag = Some((x, y, s.selected, GetKeyState(17) < 0));
                            s.action(h, Action::Key(id));
                            return;
                        }
                        Some(a) => {
                            s.action(h, a);
                            return;
                        }
                        None => (),
                    }
                }
                if let Some(a) = &mut s.picker {
                    a.slide(x, y);
                } else if s.sliding.is_some() {
                    if s.tracks {
                        s.slide_stop(x);
                    } else {
                        s.move_gradient(x);
                    }
                } else if s.scrub {
                    s.elapsed = ((x - 244).clamp(0, 346) as u64 * 12000) / 346;
                    s.events.last = s.elapsed;
                } else if let Some((ax, ay, original, ctrl)) = s.drag {
                    s.point = (x, y);
                    let (l, r, t, b) = (ax.min(x), ax.max(x), ay.min(y), ay.max(y));
                    s.selected = if ctrl { original } else { [false; 256] };
                    for &((kx, ky, w, h), a) in &s.controls {
                        if let Action::Key(id) = a
                            && kx <= r
                            && ky <= b
                            && kx + w > l
                            && ky + h > t
                        {
                            s.selected[id] = !(ctrl && original[id]);
                        }
                    }
                } else if let Some(i) = s.level {
                    let v = (((x - 779).clamp(0, 240) * 100 + 120) / 240) as u8;
                    if i == 0 {
                        s.studio.opacity[s.layer] = v
                    } else {
                        s.studio.brightness = v
                    }
                } else if s.tracking {
                    s.keys.target = (1 + ((x - 768).clamp(0, 249) * 39 + 124) / 249) as u8;
                } else {
                    s.draw(x, y, msg == WM_LBUTTONDOWN);
                }
            });
            if msg == WM_LBUTTONDOWN
                && APP.with_borrow(|s| {
                    s.scrub
                        || s.picker.as_ref().is_some_and(|a| a.drag.is_some())
                        || s.sliding.is_some()
                        || s.drag.is_some()
                        || s.level.is_some()
                        || s.drawing.is_some()
                        || s.tracking
                })
            {
                SetCapture(h);
            }
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            APP.with_borrow_mut(|s| {
                s.drawing = None;
                s.sliding = None;
                if let Some(a) = &mut s.picker {
                    a.drag = None;
                }
                s.scrub = false;
                s.tracking = false;
                s.level = None;
                s.drag = None;
            });
        }
        WM_CAPTURECHANGED => APP.with_borrow_mut(|s| {
            s.drawing = None;
            s.sliding = None;
            if let Some(a) = &mut s.picker {
                a.drag = None;
            }
            s.scrub = false;
            s.tracking = false;
            s.level = None;
            s.drag = None;
        }),
        WM_CLOSE if APP.with_borrow(|s| s.stream.is_some() || s.stopping) => {
            APP.with_borrow_mut(|s| s.pause(h));
            SetTimer(h, 3, 80, None);
            return 0;
        }
        WM_CLOSE => {
            APP.with_borrow_mut(|s| s.stop_test(h));
            let (preview, dirty) = APP.with_borrow(|s| {
                (
                    s.pending_preview || s.sending_preview,
                    s.dirty_design() || s.keys.draft != s.saved_keys,
                )
            });
            if preview
                && MessageBoxW(
                    h,
                    w!(
                        "A temporary actuation preview may still be active. Exit without reapplying the original snapshot?"
                    ),
                    w!("Exit Apex Pro Control?"),
                    MB_ICONWARNING | MB_YESNO | MB_DEFBUTTON2,
                ) != IDYES
            {
                return 0;
            }
            if dirty
                && MessageBoxW(
                    h,
                    w!(
                        "Discard unsaved changes and close? Choose No to return and save your work."
                    ),
                    w!("Unsaved changes"),
                    MB_ICONWARNING | MB_YESNO | MB_DEFBUTTON2,
                ) != IDYES
            {
                return 0;
            }
            DestroyWindow(h);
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
unsafe fn app_icon(instance: HINSTANCE) -> HICON {
    let mut image = [0u32; 32 * 32];
    for y in 0..32 {
        for x in 0..32 {
            let i = (x / 10).min(2);
            let edge = (x as i32 - 16).abs().min(16);
            let inside = edge < 14 || (4..28).contains(&y);
            if inside {
                image[(31 - y) * 32 + x] =
                    if (3 + i * 10..9 + i * 10).contains(&x) && (13 - i * 4..25).contains(&y) {
                        [0xff8872ff, 0xffb6a1ff, 0xffe3daff][i]
                    } else {
                        0xff191822
                    }
            }
        }
    }
    CreateIcon(
        instance,
        32,
        32,
        1,
        32,
        [0u8; 128].as_ptr(),
        image.as_ptr().cast(),
    )
}
pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst = GetModuleHandleW(null_mut());
        let cls = WNDCLASSW {
            lpfnWndProc: Some(window),
            hInstance: inst,
            hIcon: app_icon(inst),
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
        let style = WS_OVERLAPPEDWINDOW;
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
    if !save
        && APP.with_borrow(|s| {
            if keys {
                s.keys.draft != s.saved_keys
            } else {
                s.dirty_design()
            }
        })
        && MessageBoxW(
            h,
            w!("Replace unsaved edits with another file?"),
            w!("Open file"),
            MB_ICONWARNING | MB_YESNO | MB_DEFBUTTON2,
        ) != IDYES
    {
        return;
    }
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
                s.studio.encode(&s.pixels)
            };
            match std::fs::write(path, bytes) {
                Ok(()) if keys => {
                    s.saved_keys = s.keys.draft.clone();
                    "Actuation draft saved locally.".into()
                }
                Ok(()) => {
                    s.saved = s.studio.clone();
                    s.saved_pixels = s.pixels;
                    "Lighting and OLED design saved locally.".into()
                }
                Err(e) => e.to_string(),
            }
        } else {
            use std::io::Read;
            let mut bytes = Vec::new();
            match std::fs::File::open(path).and_then(|f| f.take(16385).read_to_end(&mut bytes)) {
                Ok(_) if keys => match actuation::Draft::decode(&bytes) {
                    Some(draft) => {
                        s.saved_keys = draft.clone();
                        s.keys.replace(draft);
                        "Actuation draft loaded locally.".into()
                    }
                    None => "Invalid actuation draft.".into(),
                },
                Ok(_) => match studio::Studio::decode(&bytes) {
                    Some((c, _)) if !c.compatible(&s.library) => {
                        "Missing or changed Scenes.apexrgb library. Design unchanged.".into()
                    }
                    Some((c, p)) => {
                        s.events = scene::Events::default();
                        s.panel = 0;
                        s.tracks = false;
                        s.group = 0;
                        s.scenes = c.count() > 1 || c.scene.animated();
                        s.checkpoint();
                        s.slot = 0;
                        s.solo = false;
                        s.mixer = c.count() > 1;
                        s.saved = c.clone();
                        s.saved_pixels = p;
                        s.studio = c;
                        s.pause(h);
                        s.elapsed = 0;
                        s.layer = 0;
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

fn can_preview(s: &App, b: &preview::Snapshot) -> bool {
    s.slots.iter().any(|slot| {
        Some(slot.stored) == b.stored && b.prepare(None).is_ok_and(|map| slot.primary.matches(&map))
    })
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
    msg.push_str("\nFirmware skips Left Win and selects per-key mode. Only proceed if the active configuration is already in per-key mode. Reapplying thresholds cannot restore global mode.\n\n");
    msg.push_str(if reapply{"Reapply this full GG snapshot? This cannot verify physical restoration."}else{"Send these temporary settings? Reapply the same snapshot before switching slots. No onboard save."});
    Some((msg, id.clone(), map))
}
unsafe fn confirm_preview(h: HWND, reapply: bool) {
    if !APP.with_borrow(|s| s.base.as_ref().is_some_and(|(b, _)| can_preview(s, b))) {
        return;
    }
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
            let Some(baseline) = s.base.as_ref().and_then(|(b, _)| b.prepare(None).ok()) else {
                return;
            };
            s.submit(
                h,
                Request::Preview {
                    baseline: Box::new(baseline),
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
            assert!(!s.keys.contains(227));
            assert!(!can_preview(s, &s.base.as_ref().unwrap().0));
            let stored = profiles::StoredSlot {
                number: 1,
                digest: [42; 32],
            };
            s.base.as_mut().unwrap().0.stored = Some(stored);
            s.slots.push(profiles::Summary {
                primary: profiles::Primary {
                    selector: 0,
                    index: 10,
                    values: [(50, 46); 68],
                },
                stored,
                title: String::new(),
                detail: String::new(),
            });
            assert!(!can_preview(s, &s.base.as_ref().unwrap().0));
            s.slots[0].primary.selector = 1;
            assert!(can_preview(s, &s.base.as_ref().unwrap().0));
            s.slots[0].primary.values[29] = (82, 76);
            assert!(!can_preview(s, &s.base.as_ref().unwrap().0));
        });
    }
    #[test]
    fn layer_workflow() {
        APP.with_borrow_mut(|s| {
            s.welcome();
            assert!(!s.dirty_design());
            let frame = s.studio.frame();
            let h = null_mut();
            for a in [
                Action::Group(1),
                Action::Layer(1),
                Action::Mode(0),
                Action::Color(0xff00ff),
            ] {
                s.action(h, a)
            }
            assert!(s.dirty_design());
            assert_eq!(s.studio.frame()[4], 0xff00ff);
            s.action(h, Action::Visibility(1));
            assert_eq!(s.studio.frame(), frame);
            s.undo();
            s.undo();
            assert!(!s.dirty_design());
            s.action(h, Action::Redo);
            s.action(h, Action::Group(7));
            s.selected[4] = true;
            s.action(h, Action::Same);
            assert_eq!(s.selected.iter().filter(|v| **v).count(), 4);
            s.action(h, Action::Erase);
            assert_eq!(s.studio.frame(), frame);
        })
    }
    #[test]
    fn native_window_routes_input_and_resizes() {
        unsafe {
            let inst = GetModuleHandleW(null_mut());
            // Use a separate test class. Avoid WM_CREATE hardware discovery.
            unsafe extern "system" fn test_window(
                h: HWND,
                msg: u32,
                wp: WPARAM,
                lp: LPARAM,
            ) -> LRESULT {
                if matches!(msg, WM_CREATE | WM_DESTROY) {
                    return 0;
                }
                window(h, msg, wp, lp)
            }
            let cls = WNDCLASSW {
                lpfnWndProc: Some(test_window),
                hInstance: inst,
                lpszClassName: w!("ApexHiddenTest"),
                ..Default::default()
            };
            assert_ne!(RegisterClassW(&cls), 0);
            let h = CreateWindowExW(
                0,
                cls.lpszClassName,
                w!("Test"),
                WS_POPUP,
                0,
                0,
                W,
                H,
                null_mut(),
                null_mut(),
                inst,
                null_mut(),
            );
            assert!(!h.is_null());
            for (w, height) in [(W, H), (1440, 810), (980, 820)] {
                SetWindowPos(
                    h,
                    null_mut(),
                    0,
                    0,
                    w,
                    height,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
                let (factor, x, y) = viewport(h);
                let click = |a: i32, b: i32| {
                    SendMessageW(h, WM_PAINT, 0, 0);
                    let lp =
                        (((b as f32 * factor) as i32 + y) << 16) | ((a as f32 * factor) as i32 + x);
                    SendMessageW(h, WM_LBUTTONDOWN, 1, lp as isize);
                    SendMessageW(h, WM_LBUTTONUP, 0, lp as isize);
                };
                click(580, 38);
                assert_eq!(APP.with_borrow(|s| s.tab), 2);
                click(120, 620);
                SendMessageW(h, WM_KEYDOWN, 65, 30 << 16);
                SendMessageW(h, WM_KEYDOWN, 87, 17 << 16);
                assert!(APP.with_borrow(|s| s.testing && s.held[4] && s.held[26]));
                SendMessageW(h, WM_KEYUP, 65, 30 << 16);
                assert!(APP.with_borrow(|s| !s.held[4] && s.held[26]));
                SendMessageW(h, WM_KILLFOCUS, 0, 0);
                assert!(APP.with_borrow(|s| !s.testing && !s.held.iter().any(|v| *v)));
                APP.with_borrow_mut(|s| {
                    s.testing = true;
                    s.gauge = Some(hall::Gauge::example());
                });
                click(350, 465);
                assert_eq!(APP.with_borrow(|s| s.gauge.as_ref().unwrap().id), 44);
                click(133, 345);
                assert_eq!(APP.with_borrow(|s| s.gauge.as_ref().unwrap().id), 4);
                SendMessageW(h, WM_KILLFOCUS, 0, 0);
                assert!(APP.with_borrow(|s| !s.testing && s.gauge.is_none()));
                click(300, 38);
                assert_eq!(APP.with_borrow(|s| s.tab), 0);
                let before = APP.with_borrow(|s| s.frame(&s.studio));
                click(764, 145);
                click(920, 145);
                assert!(
                    APP.with_borrow(|s| s.glow && s.tilt == 45 && before == s.frame(&s.studio))
                );
                click(880, 145);
                click(764, 145);
                assert!(
                    APP.with_borrow(|s| !s.glow && s.tilt == 40 && before == s.frame(&s.studio))
                );
                click(688, 95);
                click(122, 491);
                click(613, 457);
                assert!(APP.with_borrow(|s| s.scenes && s.studio.scene.kind == 3));
                SendMessageW(h, WM_KEYDOWN, 65, 30 << 16);
                SendMessageW(h, WM_KEYDOWN, 65, (30 << 16) | (1 << 30));
                SendMessageW(h, WM_KEYUP, 65, 30 << 16);
                assert_eq!(
                    APP.with_borrow(|s| s.events.hits.iter().filter(|e| e.id == 4).count()),
                    1
                );
                APP.with_borrow_mut(|s| {
                    s.pause(h);
                    s.events.hits.clear();
                });
            }
            DestroyWindow(h);
            UnregisterClassW(cls.lpszClassName, inst);
        }
    }
    #[test]
    fn scan_codes_follow_the_physical_layout() {
        let mut ids = std::collections::BTreeSet::new();
        for code in 0..512 {
            if let Some(id) = scan_key(code) {
                assert!(layout().iter().any(|k| k.id == id));
                assert!(ids.insert(id));
            }
        }
        assert_eq!(
            ids.iter().filter(|id| actuation::adjustable(**id)).count(),
            61
        );
        assert_eq!(scan_key(30), Some(4));
        assert_eq!(scan_key(86), Some(100));
        assert_eq!(scan_key(0x11d), Some(228));
    }
    #[test]
    fn controls_clear_the_keyboard() {
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            APP.with_borrow_mut(|s| {
                for page in 0usize..12 {
                    let tab = [1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0][page];
                    s.scenes = page >= 8;
                    s.panel = page.saturating_sub(8);
                    if tab == 0 {
                        if s.brush.mode == 3 {
                            s.motion = true;
                        }
                        s.brush.mode = (s.brush.mode + 1) % 4;
                    }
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
                s.brush.mode = 0;
                s.motion = false;
                s.scenes = false;
                s.action(null_mut(), Action::Group(1));
                s.action(null_mut(), Action::Color(0xff0000));
                assert_eq!(
                    s.studio.frame().iter().filter(|v| **v == 0xff0000).count(),
                    4
                );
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

#[cfg(test)]
fn sample_track(s: &mut App) {
    let mut data = b"APCRGB01".to_vec();
    data.extend([
        1, 1, 1, b'A', 4, 0, 0, 0, 1, 255, 160, 15, 32, 0, 0, 0, 3, 0, 139, 92, 255, 128, 255, 84,
        93, 255, 139, 92, 255,
    ]);
    s.library = scene::Library::parse(&data).unwrap();
    s.studio.scene.base = 9;
    s.studio.scene.library = s.library.id;
}
#[test]
fn mixer_selection_history_and_picker() {
    APP.with_borrow_mut(|s| {
        let h = null_mut();
        s.scenes = true;
        s.mixer = true;
        s.playing = Some(Instant::now());
        s.action(h, Action::Group(1));
        s.mix_action(h, Mix::New);
        assert_eq!(s.slot, 1);
        assert_eq!(s.studio.slot(1).mask[0], s.selected);
        let saved = s.studio.clone();
        s.mix_action(h, Mix::Solo);
        assert!(s.solo);
        assert_eq!(saved, s.studio);
        s.mix_action(h, Mix::Solo);
        s.mix_action(h, Mix::Blend(-1));
        assert_eq!(s.studio.slot(1).composite, 6);
        s.mix_action(h, Mix::Copy);
        assert_eq!(s.studio.slot(2).composite, 6);
        s.mix_action(h, Mix::Move(-1));
        s.mix_action(h, Mix::Remove);
        s.undo();
        assert_eq!((s.slot, s.studio.count()), (1, 3));
        s.action(h, Action::Redo);
        assert_eq!(s.studio.count(), 2);
        s.panel = 4;
        s.action(h, Action::Scope(false));
        s.action(h, Action::Edge(1));
        assert_eq!(s.studio.slot(1).triggers, s.selected);
        s.trigger(4, true);
        s.trigger(4, true);
        s.trigger(4, false);
        assert_eq!(s.events.hits.len(), 2);
        s.mixer = false;
        s.scenes = false;
        s.brush.mode = 0;
        let old = s.studio.clone();
        s.begin_colour();
        s.choose_colour(h, Pick::Recent(0xff646e));
        let mut copy = s.studio.clone();
        s.preview_colour(&mut copy);
        assert_eq!(copy.layers[0][4], 0xff646e);
        s.choose_colour(h, Pick::Cancel);
        assert_eq!(s.studio, old);
        s.begin_colour();
        s.choose_colour(h, Pick::Recent(0xff646e));
        s.choose_colour(h, Pick::Accept);
        assert_eq!(s.studio, copy);
        s.undo();
        assert_eq!(s.studio, old);
        assert!(s.job.is_none());
    })
}
#[test]
fn preview_and_edit_are_local() {
    APP.with_borrow_mut(|s| {
        let before = s.studio.clone();
        assert_ne!(s.audition(2, false, 0), s.audition(2, false, 1000));
        assert_eq!(before, s.studio);
        sample_track(s);
        s.pick_gradient(391);
        s.move_gradient(466);
        s.move_gradient(700);
        assert_eq!(s.studio.scene.points[1], 49);
        s.sliding = None;
        s.undo();
        assert_eq!(s.studio.scene.points[1], 25);
        s.select_stop(440);
        s.slide_stop(505);
        s.slide_stop(535);
        s.sliding = None;
        assert_eq!(s.track_data().unwrap().2.stops[1].0, 160);
        s.undo();
        assert_eq!(s.track_data().unwrap().2.stops[1].0, 128);
        s.adjust(5, 0xab1234);
        s.adjust(8, 0);
        let edit = s.track_data().unwrap().2;
        assert_eq!(edit.len, 4);
        assert_eq!(edit.stops[1].1, 0xab1234);
        let (loaded, _) = studio::Studio::decode(&s.studio.encode(&[0; 640])).unwrap();
        assert_eq!(loaded, s.studio);
        assert!(loaded.scene.compatible(&s.library));
        assert!(s.stream.is_none() && s.job.is_none());
    });
}
#[test]
#[ignore = "render editor for visual review"]
fn render_review() {
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let mut info = BITMAPINFO::default();
        info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = W;
        info.bmiHeader.biHeight = -H;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        let mut ptr = null_mut();
        let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
        assert!(!ptr.is_null());
        let old = SelectObject(dc, bmp);
        APP.with_borrow_mut(|s| {
            s.welcome();
            let mut example = s.studio.clone();
            example.scene.base = 2;
            example.scene.kind = 3;
            example.scene.tint = 0xffbdec;
            example.scene.radius = 16;
            example.scene.idle = 1;
            example.scene.timeout = 60;
            example.scene.speed = 50;
            example.scene.opacity = 85;
            example.brightness = 64;
            let file = example.encode(&[0; 640]);
            assert_eq!(studio::Studio::decode(&file), Some((example, [0; 640])));
            std::fs::write("target/Aurora Ripple.apexdesign", file).unwrap();
            let big = CreateCompatibleDC(null_mut());
            let large = CreateCompatibleBitmap(dc, W * 2, H * 2);
            let previous = SelectObject(big, large);
            s.status = "Offline design   ·   Example layout".into();
            let frames = if std::env::var_os("APEX_ANIMATION").is_some() {
                80
            } else {
                20
            };
            for i in 0..frames {
                s.tab = i % 4;
                if i >= 9 {
                    s.scenes = true;
                    s.tab = 0;
                    s.panel = (i - 9) % 4;
                    if i == 13 {
                        s.gallery = Some((false, 0, Instant::now()));
                        s.hover = Some(Action::Choose(5));
                    }
                    s.studio.scene.kind = 3;
                    s.studio.scene.base = if i == 12 { 8 } else { 2 };
                    s.studio.scene.idle = 1;
                    s.elapsed = 280;
                    s.events.hit(0, 10);
                    s.status = "Example scene   ·   Local preview".into();
                }
                if i == 14 {
                    s.gallery = None;
                    s.panel = 0;
                    s.hover = None;
                    sample_track(s);
                    s.tracks = true;
                    s.node = 1;
                }
                if i == 15 {
                    s.tracks = false;
                    s.panel = 1;
                    s.dynamics = true;
                    s.studio.scene.base = 2;
                    s.studio.scene.kind = 2;
                    s.studio.scene.colour_mode = 1;
                    s.glow = false;
                }
                if i == 16 {
                    s.tab = 2;
                    s.testing = true;
                    s.gauge = Some(hall::Gauge::example());
                    s.held.fill(false);
                    s.held[4] = true;
                    s.held[26] = true;
                    s.held[44] = true;
                    s.status = "Simulated Hall signal   /   Example only".into();
                }
                if i == 17 {
                    s.held.fill(false);
                    s.tab = 0;
                    s.scenes = true;
                    s.mixer = true;
                    s.gauge = None;
                    s.testing = false;
                    s.studio = studio::INITIAL;
                    s.studio.scene.base = 2;
                    s.studio.scene.kind = 3;
                    s.studio.scene.idle = 1;
                    s.studio.scene.triggers =
                        std::array::from_fn(|id| matches!(id, 4 | 7 | 22 | 26));
                    s.studio.scene.edge = 2;
                    s.studio.scene.tint = 0x9a8aff;
                    s.studio.scene.strength = 55;
                    s.studio.append(scene::Scene {
                        base: 3,
                        speed: 150,
                        reverse: true,
                        mask: [std::array::from_fn(|id| (83..=99).contains(&id)); 3],
                        ..scene::DEFAULT
                    });
                    s.studio.append(scene::Scene {
                        base: 5,
                        kind: 1,
                        mask: [std::array::from_fn(|id| matches!(id, 4 | 7 | 22 | 26)); 3],
                        ..scene::DEFAULT
                    });
                    s.slot = 1;
                    s.studio.amount[1] = 85;
                    s.glow = false;
                    s.status = "Example layers   /   Local preview".into();
                    std::fs::write("target/Three-Zones.apexdesign", s.studio.encode(&[0; 640]))
                        .unwrap();
                }
                if i == 18 {
                    s.tab = 0;
                    s.mixer = false;
                    s.panel = 4;
                    s.slot = 0;
                    s.studio.scene.triggers = s.selected;
                    s.studio.scene.edge = 2;
                    s.hover = Some(Action::Recall);
                }
                if i == 19 {
                    s.tab = 0;
                    s.scenes = false;
                    s.motion = false;
                    s.hover = None;
                    s.brush.mode = 0;
                    s.stop = 0;
                    s.studio = studio::INITIAL;
                    s.begin_colour();
                    s.choose_colour(null_mut(), Pick::Recent(0xff646e));
                }
                if i >= 20 {
                    s.picker = None;
                    s.hover = None;
                    s.slot = 1;
                    s.mixer = true;
                    s.glow = false;
                    s.dynamics = false;
                    s.tracks = false;
                    s.panel = 0;
                    s.studio = studio::Studio::decode(
                        &std::fs::read("target/Three-Zones.apexdesign").unwrap(),
                    )
                    .unwrap()
                    .0;
                    s.elapsed = (i - 20) as u64 * 100;
                    s.events = scene::Events::default();
                    for (at, id) in [(500, 26), (2500, 4), (4500, 7)] {
                        if at <= s.elapsed {
                            s.events.hit(at, id);
                        }
                        if at + 400 <= s.elapsed {
                            s.events.event(at + 400, id, true);
                        }
                    }
                    s.playing = Some(Instant::now());
                    s.status = "Three zones   /   Simulated key presses".into();
                }
                if i == 7 {
                    s.status = "Example profiles".into();
                    for n in 1..=5 {
                        s.slots.push(profiles::Summary {
                            primary: profiles::Primary {
                                selector: 1,
                                index: 10,
                                values: [(50, 46); 68],
                            },
                            title: format!("Config {n}"),
                            detail: "Per-key".into(),
                            stored: profiles::StoredSlot {
                                number: n,
                                digest: [0; 32],
                            },
                        });
                        let mut file = format!(
                            "APC1610-GG-PRIMARY-v1\n1038:1610,4.16.8,{n},2026-01-02T03:04:05Z\n"
                        );
                        for id in preview::usages() {
                            file.push_str(&format!("{id},50,46\n"));
                        }
                        s.links.push(preview::Snapshot::parse(file.as_bytes()));
                    }
                }
                if i == 8 {
                    s.motion = false;
                    s.brush.mode = 1;
                    s.layer = 1;
                }
                if i == 6 {
                    s.keys.group(true);
                    s.keys.target = 14;
                    s.keys.assign(14);
                    s.status = "Simulated key test".into();
                    s.testing = true;
                    s.test_clock =
                        Instant::now().checked_sub(std::time::Duration::from_millis(1200));
                    s.since[26] = 320;
                    s.since[4] = 880;
                    s.held[26] = true;
                    s.held[4] = true;
                }
                if i == 5 {
                    s.tab = 0;
                    s.motion = true;
                    s.studio.effect[0] = 2;
                    s.layer = 0;
                }
                if i == 4 {
                    s.brush.mode = 3;
                    s.brush.preset = 4;
                    s.action(null_mut(), Action::Fill);
                    s.action(null_mut(), Action::Group(1));
                    s.layer = 1;
                }
                if i == 8 {
                    s.scenes = false;
                    s.studio = studio::INITIAL;
                    s.layer = 0;
                    s.brush.mode = 3;
                    s.selected.fill(true);
                    s.brush.preset = 6;
                    s.brush.direction = 0;
                    s.brush.paint(&mut s.studio.layers[0], &s.selected);
                    s.status = "Frost   /   Local preview".into();
                }
                if i == 4 {
                    s.glow = true;
                    s.tilt = 40;
                }
                if i == 8 {
                    s.glow = false;
                    s.tilt = 40;
                }
                if i == 9 {
                    s.action(null_mut(), Action::Group(1));
                    s.tilt = 55;
                }
                if i == 10 {
                    s.tilt = 40;
                }
                if i >= 20 {
                    let step = i - 20;
                    s.glow = (25..45).contains(&step);
                    s.tilt = match step {
                        0..=7 => 40,
                        8..=15 => 5 * (15 - step),
                        16..=18 => 0,
                        19..=29 => 5 * (step - 18),
                        30..=36 => 55,
                        37..=39 => 55 - 5 * (step - 36),
                        _ => 40,
                    } as u8;
                }
                s.render(&Paint {
                    dc: big,
                    scale: 2.0,
                });
                reduce(dc, big, W * 2, H * 2);
                GdiFlush();
                let bytes = std::slice::from_raw_parts(ptr.cast::<u8>(), (W * H * 4) as usize);
                let mut data = format!("P6\n{W} {H}\n255\n").into_bytes();
                for px in bytes.as_chunks::<4>().0 {
                    data.extend([px[2], px[1], px[0]])
                }
                std::fs::write(format!("target/ui{i}.ppm"), data).unwrap();
            }
            SelectObject(big, previous);
            DeleteObject(large);
            DeleteDC(big);
        });
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
    }
}
