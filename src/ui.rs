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
const W: i32 = 1360;
const H: i32 = 900;
const BG: u32 = 0x0d0e12;
const PANEL: u32 = 0x191b22;
const INK: u32 = 0xeef3f9;
const DIM: u32 = 0xa2a6b6;
const MINT: u32 = 0xb6a1ff;
const PALETTE: [u32; 14] = [
    0xff0000, 0xff8000, 0xffff00, 0x80ff00, 0x00ff00, 0x00ff80, 0x00ffff, 0x0080ff, 0x0000ff,
    0x8000ff, 0xff00ff, 0xff0080, 0xffffff, 0,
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
    Visibility(usize),
    Mode(usize),
    Preset(usize),
    PaintTool(Tool),
    Level(usize),
    Erase,
    Fill,
    Undo,
    Redo,
    Test,
    Hall,
    CaptureBottom,
    ForgetBottom,
    Drop(Menu),
    SetIdle(Option<(u8, u8)>),
    EditColour(usize, bool),
    EditTracks(usize),
    Assign(usize, Option<bool>),
    Value(usize, u8),
    Timing(bool, u16),
    Mix(Mix),

    Recipe(bool),
    Browse(i8),
    Choose(u8),
    CancelBrowse,
    Seek,
    SlideStop,

    Style(u8, u8),
    Glow,
    Tilt(i8),
    Tracks,
    Adjust(Op, i32),
    Numeric(Op),
    React(u8),
    Tint(u32),
    EditTint(u32),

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

    Reverse,
    Play,
    StepTime,
    Sampling(bool),
    Restart,
    Stream,

    Same,
    Custom,
    Pick(Pick),
    File(bool),
    Apply,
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
    ramp_x: i32,
    ramp_w: i32,
    gradient_stop: usize,
    effect_picker: bool,
    panel: usize,
    slot: usize,
    solo: bool,
    library: std::sync::Arc<scene::Library>,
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
    track_idle: bool,
    numeric: Option<(Op, String)>,
    copied_part: Option<scene::Part>,
    tracing: bool,
    route: Option<Vec<u8>>,
    reaction_target: bool,
    group: usize,
    node: usize,
    rename: Option<String>,
    row_offset: usize,
    move_row: Option<(usize, usize)>,
    playing: Option<Instant>,
    elapsed: u64,
    sampling: sampling::Sampling,
    displayed: Colors,
    stream: Option<mpsc::SyncSender<device::PlaybackFrame>>,
    stopping: bool,
    saved: studio::Studio,
    saved_pixels: [u8; 640],
    saved_keys: actuation::Draft,
    studio: studio::Studio,
    brush: studio::Brush,
    painting: Option<paint::Gesture>,
    stop: usize,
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
    static APP: RefCell<App> = RefCell::new(App {
        keys:actuation::Editor::new(),tracking:false,base:None,pending_preview:false, sending_preview:false,
        tab: 0,
        ramp_x:266,ramp_w:500,gradient_stop:1,effect_picker:false,panel:0,slot:0,solo:false,library:Default::default(),events:scene::Events{hits:Vec::new(),last:0,idle:false},background:false,
        gauge:None,test_clock:None,since:[0;256],released:[0;256],gallery:None,scrub:false,sliding:None,glow:false,tilt:40,board:None,tracks:false,track_idle:false,numeric:None,copied_part:None,tracing:false,route:None,reaction_target:false,group:0,node:0,rename:None,row_offset:0,move_row:None,playing:None,elapsed:0,sampling:Default::default(),displayed:[0;256],stream:None,stopping:false,saved:studio::Studio::default(),saved_pixels:[0;640],saved_keys:actuation::Draft::EMPTY,studio:studio::Studio::default(),painting:None,brush:studio::Brush{ramp:None,mode:0,stops:[0xff0000,0x0000ff],direction:0,preset:0},
        stop:0,level:None,drag:None,hover:None,testing:false,held:[false;256],redo:Vec::new(),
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
    });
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
mod paint;
mod sampling;
use paint::{Menu, Tool};
mod picker;
use mixer::Mix;
use picker::Pick;
mod hall;
mod tracks;
use effects::*;
use tracks::Op;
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
                | Action::React(_)
                | Action::Mode(_)
                | Action::Effect(_)
                | Action::Visibility(_)
                | Action::Tab(_)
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
            Action::Visibility(i) => Some(if self.studio.layer(i).visible {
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
        let primary = active && !subtle;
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
                self.library = lib.into();
            }
        }
    }
    fn welcome(&mut self) {
        self.brush.mode = 3;
        self.studio.idle = Some((60, 100));
        self.brush.preset = 1;
        self.brush.apply(self.studio.layer_mut(0), &self.selected);
        self.brush.modernize(self.studio.slot(self.slot));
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
        p.label(
            (1094, 12, 183, 42),
            "2019    ·    Nordic ISO",
            14,
            DIM,
            true,
        );
        if self.gauge.is_none() {
            self.button(p, (1288, 14, 42, 40), "Refresh", Action::Refresh, false);
        }
        if self.tab != 0 {
            unsafe {
                OffsetViewportOrgEx(p.dc, p.n(140), 0, null_mut());
            }
        }
        if self.tab == 0 {
            self.keyboard_settings(p);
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
        p.label((36, 76, 250, 42), title, 24, INK, false);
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
            0 => {
                self.lighting(p);
                self.rail(p);
                if self.gallery.is_none() && self.picker.is_none() {
                    self.sampling_controls(p);
                }
            }
            1 => self.display(p),
            3 => self.profiles(p),
            _ => self.actuation(p),
        }
        p.fill((36, 851, 1008, 1), 0x2a2d37, 0);
        let hint=match self.hover {
            _ if self.numeric.is_some()=>Some("Enter accepts the number. Esc cancels.".into()),
            _ if self.picker.is_some()=>Some("Enter uses this colour. Esc cancels. Click Original to reset.".into()),
            Some(Action::Adjust(Op::Palette,i))=>studio::PALETTES.get(i as usize).map(|p|format!("{}   ·   Click to replace this gradient. Motion and key layout stay the same.",p.0)),
            Some(Action::Drop(Menu::Interpolation))=>Some("How adjacent stops blend. Hold creates sharp stripes. Hue follows the colour wheel in the chosen direction.".into()),
            Some(Action::Numeric(Op::Phase))=>Some("Shift the starting point of this part without changing its period or key layout.".into()),
            Some(Action::Drop(Menu::Clock))=>Some("One full cycle in milliseconds. Scroll to fine-tune or hold Shift for steps of 10. Zero freezes the pattern.".into()),
            Some(Action::Drop(Menu::Wave))=>Some("Distance per repeat. Set zero for a colour cycle. Scroll by one unit or Shift + scroll by ten.".into()),
            Some(Action::Drop(Menu::Parts))=>Some("Each part has independent colours, keys and timing. Later parts take priority within the same role.".into()),
            Some(Action::Drop(Menu::AddPart))=>Some("Add a colour, mask or background on the selected keys. Duplicate to start from this part.".into()),
            Some(Action::SlideStop) if self.tracks=>Some("Drag to move a stop. The first stays at zero. Add stop samples the gradient to the right.".into()),
            _ if self.route.is_some()=>Some("Click or drag over keys in order. Click again to remove. Use path commits the route in one undo step.".into()),
            Some(Action::Tilt(_))=>Some("Scroll over the keyboard to tilt it. Click the angle to return to 40°. Lighting stays unchanged.".into()),
            Some(Action::Drop(Menu::Timing(_)))=>Some("Scroll for 1 ms steps or Shift + scroll for 10 ms. Very short reactions may show only one frame.".into()),
            Some(Action::Sampling(true))=>Some("Estimate one colour update every 30 ms. The real keyboard’s timing may differ.".into()),
            Some(Action::Sampling(false))=>Some("Show the animation at the current timeline position.".into()),
            Some(Action::Level(3))=>Some("Offset the simulated update clock. Drag or scroll to see how a short reaction can miss an update.".into()),
            Some(Action::Level(2)) if self.sampling.hardware=>Some("Dots show the first fade for a press at 0 ms. Drag to adjust decay. Change offset to test the timing.".into()),
            Some(Action::Level(2))=>Some("Drag left for fast decay or right for a longer hold. Centre is linear. Scroll to fine-tune.".into()),
            Some(Action::Drop(Menu::Idle|Menu::Delay))=>Some("After no detected key activity during playback, dim all layers or turn the lights off. A key press wakes them.".into()),
            Some(Action::Drop(Menu::Keys(4)))=>Some("Choose which keys start this reaction. Use the selection on the keyboard above.".into()),
            Some(Action::Drop(Menu::Keys(1)))=>Some("Choose which LEDs light up when a reaction starts.".into()),
            Some(Action::Drop(Menu::Keys(2)))=>Some("Choose the keys that show this layer’s idle animation.".into()),
            Some(Action::Drop(Menu::Keys(0)))=>Some("Choose where this layer’s animation appears.".into()),
            Some(Action::Drop(Menu::Motion))=>Some("Vary brightness over time, independently of the colours moving underneath.".into()),
            Some(Action::Drop(Menu::Colour))=>Some("Gradient follows the layer’s five colour stops over the lifetime of the reaction.".into()),
            Some(Action::SlideStop) if !self.tracks=>Some("Select a stop and click its hex colour to edit it. Drag an inner stop to move it. The ramp is shared within this layer.".into()),
            Some(Action::Glow)=>Some("Switch between black and full-colour key tops without moving the keys.".into()),
            Some(Action::Recall)=>Some("Click to select these keys on the layout.".into()),
            Some(Action::Mix(Mix::Solo))=>Some("Isolate the selected layer on black. Mirroring follows Solo.".into()),
            Some(Action::Mix(Mix::Blend(_)))=>Some("Cycle layer blending. Reactions have their own blend setting.".into()),
            Some(Action::ForgetBottom)=>Some("Remove this switch’s local calibration. Keyboard settings stay unchanged.".into()),

            Some(Action::Stream)=>Some("Mirror the displayed lighting, including auditions. Switch off to restore onboard RGB.".into()),
            Some(Action::Mix(Mix::Move(1)))=>Some("Move layer up".into()),
            Some(Action::Mix(Mix::Move(_)))=>Some("Move layer down".into()),
            Some(Action::Mix(Mix::Copy))=>Some("Duplicate the selected layer".into()),
            Some(Action::Mix(Mix::Remove))=>Some("Remove layer. Ctrl+Z restores it.".into()),
            Some(Action::Mix(Mix::Rename))=>Some("Rename the layer · F2".into()),
            Some(Action::Mix(Mix::Menu))=>Some("Send a still frame or restore onboard RGB".into()),
            Some(Action::Mix(Mix::New))=>Some("Add a transparent layer above the selection.".into()),

            Some(Action::Mix(Mix::Pick(_)))=>Some("Click to edit. Drag to move the layer. F2 renames it.".into()),
            Some(Action::Mix(Mix::Select))=>Some("Select keys painted or targeted by this layer.".into()),
            Some(Action::Background)=>Some("Opt in to Apex Pro presses outside this window during USB playback. No text or input history is saved.".into()),
            Some(Action::Drop(Menu::Reaction))=>Some("Fade lights one key, Line follows its row, Ripple spreads outward and Flash lights the whole area.".into()),
            Some(Action::Undo)=>Some("Undo the last display edit    Ctrl+Z".into()),
            Some(Action::Redo)=>Some("Redo the display edit    Ctrl+Y".into()),
            Some(Action::Refresh)=>Some("Refresh the USB connection".into()),
            Some(Action::Same)=>Some("Select all keys matching the selected colour.".into()),
            Some(Action::Visibility(i)) if i<self.studio.count()=>Some(if self.studio.layer(i).visible{"Hide this layer"}else{"Show this layer"}.into()),
            Some(Action::Key(id)) if self.tracks && self.tab==0=>layout().iter().find(|k|k.id==id).map(|k|{
              let distance=self.track_data().and_then(|(_,_,p)|p.keys.into_iter().find(|v|v.0 as usize==id)).map_or("Outside this part".into(),|(_,d)|format!("Distance {d}  ·  {:.3} units",d as f32/32.));
              format!("{}   ·   #{:06X}   ·   {distance}",k.label,self.displayed[id])
            }),
            Some(Action::Key(id)) if self.tab==0=>layout().iter().find(|k|k.id==id).map(|k|format!("{}   ·   #{:06X}   ·   Right-click to sample the final colour",k.label,self.displayed[id])),
            Some(Action::Color(c))=>Some(format!("#{c:06X}   ·   Click to apply to the selected keys.")),
            Some(Action::Preset(i))=>Some(format!("{}   ·   Apply this palette to the current gradient.",studio::PALETTES[i].0)),
            Some(Action::PaintTool(t))=>Some(t.hint()),
            Some(Action::EditColour(0,_))=>Some("Open the colour picker. Paste a hex code or choose a colour visually.".into()),
            Some(Action::Mode(_))=>Some("Click to paint the selected keys immediately. Ctrl+Z undoes the fill.".into()),
            Some(Action::Drop(Menu::Fill))=>Some("Choose a fill for the selected keys or edit an animation.".into()),


            Some(Action::Erase)=>Some("Reveal the layers underneath. For unlit keys, fill with black instead.".into()),
            Some(Action::Hall)=>Some("Keep all switches released while the monitor learns rest. Esc stops sampling.".into()),
            Some(Action::Test) if self.gauge.is_some()=>Some("Stop polling and discard live history. Saved references stay on this PC.".into()),
            Some(Action::Test)=>Some("Show digital key events and hold times in this window.".into()),
            _=>None,
        };
        p.label(
            (36, 856, 1008, 40),
            hint.as_deref().unwrap_or(&self.status),
            16,
            DIM,
            false,
        );
        if self.tab != 0 {
            unsafe {
                OffsetViewportOrgEx(p.dc, -p.n(140), 0, null_mut());
            }
        }
        if let Some(&((x, y, w, h), _)) = self.focus.and_then(|i| self.controls.get(i)) {
            let x = x + if self.tab != 0 && y >= 68 { 140 } else { 0 };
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
        if self.stream.is_none() {
            unsafe {
                KillTimer(h, 2);
            }
        }
    }
    fn unmirror(&mut self, h: HWND) {
        if self.stream.take().is_some() {
            self.input_mode(h);
            if let Some((t, _)) = &mut self.job {
                *t = Instant::now();
            }
            self.stopping = true;
            self.status = "Returning control to the keyboard…".into();
        }
        if self.playing.is_none() {
            unsafe {
                KillTimer(h, 2);
            }
        }
    }
    fn play(&mut self, h: HWND) {
        if self.playing.is_none() {
            self.playing = Some(Instant::now());
            unsafe {
                SetTimer(h, 2, 16, None);
            }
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
        let frame = self.preview_frame();
        let inspect = match self.hover {
            Some(Action::Recall) => Some(self.scope()),
            Some(Action::Mix(Mix::Select)) => Some(self.layer_keys(self.slot)),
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
        self.displayed = colours;
        self.mirror(
            (self.gallery.is_some() || inspect.is_some() || self.playing.is_none())
                .then_some(colours),
        );
        let angle = self.tilt;
        if self.board.as_ref().is_none_or(|b| b.angle != angle) {
            self.board = Some(board::Board::new(angle));
        }
        let board = self.board.as_mut().unwrap();
        board.paint(p, &colours, &marked, self.hover, &self.pixels, self.glow);
        board.controls(&mut self.controls);
        self.route_overlay(p);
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
        if self.tracks && self.track_data().is_some() {
            self.track_editor(p);
        } else {
            self.route = None;
            self.tracks = false;
            self.paint_editor(p);
        }
    }
    fn preview_design(&self) -> studio::Studio {
        let mut preview = self.studio.clone();
        if let Some(route) = &self.route
            && !route.is_empty()
            && let Some(part) = self.edit_part(&mut preview)
        {
            part.route(route);
        }
        if self.tracks
            && let Some(Action::Adjust(Op::Palette, i)) = self.hover
            && let Some((_, palette)) = studio::PALETTES.get(i as usize)
            && let Some(part) = self.edit_part(&mut preview)
        {
            part.stops = palette
                .iter()
                .enumerate()
                .map(|(i, &c)| ((i * 255 / 6) as u8, c))
                .collect();
        }
        if let Some(action @ (Action::Color(_) | Action::Preset(_) | Action::Mode(_))) = self.hover
            && let Some((brush, _)) = self.paint_choice(action)
        {
            brush.apply(preview.layer_mut(self.slot), &self.selected);
        }
        self.preview_colour(&mut preview);
        if self.solo {
            preview.isolate(self.slot);
        }
        preview
    }
    fn mirror(&self, still: Option<Colors>) {
        let Some(tx) = &self.stream else { return };
        if let Some(colours) = still {
            let _ = tx.try_send(colours.into());
            return;
        }
        let design = self.preview_design();
        let at = self.time();
        let clock = Instant::now();
        let colours = design.render(at, &self.library, &self.events);
        let motion = (self.playing.is_some() && design.animated()).then(|| device::Motion {
            design,
            library: self.library.clone(),
            events: self.events.clone(),
            at,
            clock,
        });
        let _ = tx.try_send(device::PlaybackFrame { colours, motion });
    }
    fn preview_frame(&self) -> Colors {
        if let Some((idle, page, start)) = self.gallery {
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
            self.sampling.render(
                &self.preview_design(),
                self.time(),
                &self.library,
                &self.events,
            )
        }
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
    fn restore_editor(&mut self) {
        let (editing, part, node, stop) = (self.tracks, self.group, self.node, self.stop);
        self.show_slot();
        if self.brush.mode != 0
            && let Some(r) = self.brush.ramp
        {
            self.stop = stop.min(r.len - 1);
        }
        if editing && let Some((_, count, _)) = self.track_data() {
            self.tracks = true;
            self.group = part.min(count - 1);
            self.node = node.min(self.track_data().unwrap().2.stops.len() - 1);
        }
    }
    fn undo(&mut self) {
        if let Some((colors, pixels, slot)) = self.undo.pop() {
            self.redo
                .push((self.studio.clone(), self.pixels, self.slot));
            self.studio = colors;
            self.slot = slot.min(self.studio.count() - 1);
            self.restore_editor();
            self.pixels = pixels;
            self.status = "Edit undone.".into();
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
        if self.route.is_some() && matches!(a, Action::File(true)) {
            self.adjust(Op::ApplyPath, 0);
        }
        if self.picker.is_some() && !matches!(a, Action::Pick(_) | Action::Stream) {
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
                Action::CancelBrowse
                    | Action::Browse(_)
                    | Action::Choose(_)
                    | Action::Stream
                    | Action::Play
                    | Action::Restart
                    | Action::StepTime
                    | Action::Seek
            )
        {
            self.close_gallery(h);
            if !matches!(a, Action::Tab(_)) {
                return;
            }
        }
        if matches!(
            a,
            Action::Fill
                | Action::Erase
                | Action::Color(_)
                | Action::Mode(_)
                | Action::Preset(_)
                | Action::PaintTool(_)
        ) && !layout().iter().any(|k| self.selected[k.id])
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
                self.route = None;
                if t != 0 {
                    self.board = None;
                }
                if t != 0 && (self.playing.is_some() || self.stream.is_some()) {
                    self.unmirror(h);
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
                if let Some(route) = &mut self.route {
                    if let Some(i) = route.iter().position(|k| *k == id as u8) {
                        route.remove(i);
                    } else {
                        route.push(id as u8);
                    }
                    return;
                }
                if self.studio.slot(self.slot).kind != 0 || self.studio.slot(self.slot).base == 7 {
                    self.play(h);
                    self.events
                        .event(self.time(), id, self.studio.slot(self.slot).edge == 1);
                    self.mirror(None);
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
            Action::Drop(_) => {
                if let Some(i) = self.controls.iter().position(|(_, op)| *op == a) {
                    unsafe {
                        PostMessageW(h, WM_APP + 7, i, 0);
                    }
                }
            }
            Action::SetIdle(settings) => {
                self.checkpoint();
                self.studio.idle = settings;
                self.events.last = self.time();
                self.events.idle = false;
                if settings.is_some() {
                    self.play(h);
                }
            }
            Action::Assign(panel, all) => {
                self.panel = panel;
                self.action(h, all.map_or(Action::Recall, Action::Scope));
            }
            Action::EditColour(panel, end) => {
                self.effect_picker = panel != 0;
                self.panel = panel;
                self.reaction_target = end;
                self.begin_colour();
            }
            Action::EditTracks(panel) => {
                self.track_idle = panel == 2;
                self.events.idle = self.track_idle;
                let id = if self.track_idle {
                    self.studio.slot(self.slot).idle
                } else {
                    self.studio.slot(self.slot).base
                };
                if id != scene::LOCAL {
                    self.checkpoint();
                    let l = self.studio.layer_mut(self.slot);
                    l.detach(&self.library);
                    if id < 9 && l.local[0].is_some() {
                        l.scene.base = scene::LOCAL;
                        self.play(h);
                    } else if id < 9 {
                        let mut c = scene::Composition::default();
                        if layout().iter().any(|k| self.selected[k.id]) {
                            c.parts[0].map(0, 41, &self.selected);
                        }
                        l.local[0] = Some(c.into());
                        l.scene.base = scene::LOCAL;
                        l.scene.mask[0].fill(true);
                        self.play(h);
                    }
                }
                self.tracks = false;
                self.effect_picker = true;
                self.panel = panel;
                self.action(h, Action::Tracks);
            }
            Action::Recipe(idle) => {
                let id = if idle {
                    self.studio.slot(self.slot).idle
                } else {
                    self.studio.slot(self.slot).base
                };
                self.gallery = Some((
                    idle,
                    if id == scene::LOCAL {
                        0
                    } else {
                        id as usize / 9
                    },
                    Instant::now(),
                ));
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
                    let l = self.studio.layer_mut(self.slot);
                    l.detach(&self.library);
                    l.select_source(id, idle, &self.library);
                    self.tracks = id >= 9 && l.local[idle as usize].is_some();
                    self.track_idle = idle;
                    self.effect_picker = true;
                    self.node = 0;
                    self.group = 0;
                    self.route = None;
                    self.events = scene::Events {
                        idle: idle && id != 0,
                        ..Default::default()
                    };
                    self.elapsed = 0;
                    self.playing = None;
                    self.play(h);
                    self.status =
                        "Preset applied to this layer. Undo restores the previous fill.".into();
                }
            }
            Action::Tracks => {
                if self.route.is_some() {
                    self.adjust(Op::ApplyPath, 0);
                }
                self.tracks = !self.tracks;
                if !self.tracks && self.track_idle {
                    self.events.idle = false;
                    self.events.last = self.time();
                }
                self.group = 0;
                self.node = 0;
                self.focus = None;
            }
            Action::Numeric(code) => self.numeric = Some((code, String::new())),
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
                self.action(h, Action::EditColour(3, false));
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
            Action::Timing(delay, v) => {
                self.checkpoint();
                let a = self.studio.slot_mut(self.slot);
                if delay {
                    a.delay_ms = v.min(3000);
                } else {
                    a.duration_ms = v.clamp(10, 3000);
                }
                self.action(h, Action::TryHit);
            }
            Action::Value(i, v) => {
                self.checkpoint();
                if i == 10 {
                    self.studio.layer_mut(self.slot).period = v;
                    return;
                }
                let a = self.studio.slot_mut(self.slot);
                match i {
                    0 => a.speed = v,
                    1 => a.scale = v,
                    3 => a.repeat = v,
                    4 => a.radius = v,
                    5 => a.strength = v,
                    6 => a.timeout = v,
                    8 => a.opacity = v,
                    9 => a.width = v,
                    _ => (),
                }
                if matches!(i, 2..=5 | 9) && a.kind != 0 {
                    self.action(h, Action::TryHit);
                }
            }
            Action::IdleTest => {
                if self.studio.idle.is_none_or(|(_, level)| level == 100)
                    && !(0..self.studio.count()).any(|i| self.studio.slot(i).idle != 0)
                {
                    self.status = "Choose Dim, Lights off or an idle animation first.".into();
                    return;
                }
                self.events.idle = !self.idle_now();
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
            Action::EditTint(c) => {
                self.panel = 1;
                self.reaction_target = false;
                self.action(h, Action::Tint(c));
            }
            Action::Tint(c) => {
                self.checkpoint();
                if self.panel == 3 {
                    self.studio.slot_mut(self.slot).stops[self.gradient_stop] = c;
                    self.activate_gradient();
                    if self.reaction_target {
                        self.action(h, Action::TryHit);
                    } else if self.studio.slot(self.slot).base != 0 {
                        self.play(h);
                    }
                    return;
                }
                if self.reaction_target && self.panel == 1 {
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
                        "Choose Fade, Line, Ripple or Flash under Reaction to test a press.".into();
                }
                self.play(h);
                let mask = &self.studio.slot(self.slot).triggers;
                let id = layout()
                    .into_iter()
                    .filter(|k| mask[k.id])
                    .min_by_key(|k| (!self.selected[k.id], k.id != 10))
                    .map_or(10, |k| k.id);
                self.events.hits.retain(|e| e.id != id);
                self.events
                    .event(self.time(), id, self.studio.slot(self.slot).edge == 1);
                self.mirror(None);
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
            Action::Sampling(hardware) => {
                self.sampling.hardware = hardware;
                self.status=if hardware{"Hardware estimate   ·   30 ms colour updates   ·   Adjust offset to test short reactions."}else{"Smooth preview   ·   Continuous animation time."}.into();
            }
            Action::StepTime => {
                if self.playing.is_some() {
                    self.pause(h);
                }
                self.elapsed += self.sampling.step();
            }
            Action::Effect(i) => {
                self.checkpoint();
                self.studio.layer_mut(self.slot).effect = i;
                if i != 0 {
                    self.play(h)
                } else if !self.studio.animated() {
                    self.pause(h)
                }
            }
            Action::Reverse => {
                self.checkpoint();
                self.studio.layer_mut(self.slot).reverse ^= true;
            }
            Action::Stream => {
                if self.stream.is_some() {
                    self.unmirror(h);
                } else if self.job.is_none() {
                    let (tx, rx) = mpsc::sync_channel(1);
                    self.submit(h, Request::Playback(rx));
                    self.stream = Some(tx);
                    unsafe {
                        SetTimer(h, 2, 16, None);
                    }
                    self.status =
                        "Mirroring the preview, including temporary colour and scene changes."
                            .into();
                    self.input_mode(h);
                } else {
                    self.status = "USB is busy. Wait for the current operation to finish.".into();
                }
            }
            Action::Same => {
                let frame = self.preview_frame();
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
                    self.restore_editor();
                    self.pixels = pixels;
                    self.status = "Preview edit redone.".into()
                }
            }
            Action::Color(_) | Action::Preset(_) | Action::Mode(_) | Action::PaintTool(_) => {
                if let Some((brush, stop)) = self.paint_choice(a) {
                    self.brush = brush;
                    self.stop = stop;
                    self.action(h, Action::Fill);
                } else if let Action::PaintTool(tool) = a {
                    self.paint_key(tool);
                }
            }
            Action::Visibility(i) if i < self.studio.count() => {
                self.studio.layer_mut(i).visible ^= true
            }
            Action::Visibility(_) => (),
            Action::Level(3) => {
                if self.focus.is_some() {
                    self.sampling.offset = (self.sampling.offset + 1) % sampling::TICK;
                } else {
                    self.level = Some(3);
                }
            }
            Action::Level(i) => {
                self.checkpoint();
                if i == 2 && self.focus.is_some() {
                    self.studio.slot_mut(self.slot).curve = Some(0);
                    self.action(h, Action::TryHit);
                    return;
                }
                if self.focus.is_some() {
                    let v = if i == 0 {
                        &mut self.studio.layer_mut(self.slot).opacity
                    } else {
                        &mut self.studio.brightness
                    };
                    *v = if *v == 100 { 0 } else { (*v + 5).min(100) };
                } else {
                    self.level = Some(i)
                }
            }
            Action::Fill | Action::Erase => {
                if a == Action::Fill {
                    self.studio.slot_mut(self.slot).base = 0;
                    self.brush
                        .apply(self.studio.layer_mut(self.slot), &self.selected)
                } else {
                    let layer = &mut self.studio.layer_mut(self.slot).paint;
                    for (id, on) in self.selected.iter().enumerate() {
                        if *on {
                            layer[id] = studio::CLEAR
                        }
                    }
                }
                self.status = if self.stream.is_some() {
                    "Mirroring changes to the keyboard.".into()
                } else if !self.studio.layer(self.slot).visible {
                    "Edited a hidden layer. Click its eye icon to see it.".into()
                } else {
                    "Layer updated. Ctrl+Z undoes the change.".into()
                };
            }
            Action::File(false) if self.stream.is_some() => {
                self.status = "Turn off mirroring before opening a different design.".into()
            }
            Action::File(save) => unsafe {
                PostMessageW(h, WM_APP + 1, save as usize, 0);
            },
            Action::Bitmap => unsafe {
                PostMessageW(h, WM_APP + 2, 0, 0);
            },
            Action::Custom => {
                self.effect_picker = true;
                self.begin_colour()
            }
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
    let y = (((lp >> 16) as i16 as i32 - y) as f32 / scale) as i32;
    let x = ((lp as i16 as i32 - x) as f32 / scale) as i32;
    (
        x - if y >= 68 && APP.with_borrow(|s| s.tab != 0) {
            140
        } else {
            0
        },
        y,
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
        WM_TIMER if wp == 2 => {
            if !APP.with_borrow_mut(|s| {
                let time = s.time();
                let lifetime = s.studio.lifetime() + sampling::TICK;
                s.events
                    .hits
                    .retain(|e| time.saturating_sub(e.at) < lifetime);
                if s.playing.is_none() {
                    s.mirror(Some(s.displayed));
                }
                s.playing.is_some()
            }) {
                return 0;
            }
        }
        WM_TIMER => {
            APP.with_borrow_mut(|s| s.poll(h));
            if APP.with_borrow(|s| s.job.is_some()) {
                return 0;
            }
        }
        n if n == WM_APP + 6 => mixer::output_menu(h),
        n if n == WM_APP + 7 => paint::popup(h, wp),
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
                s.unmirror(h);
            }
            s.slots.clear();
            s.links.clear();
            if s.base.take().is_some() {
                s.status =
                    "Device change detected. Reload the snapshot and check the active slot.".into();
            }
        }),
        WM_CHAR if APP.with_borrow(|s| s.numeric.is_some()) => APP.with_borrow_mut(|s| {
            if let Some((code, text)) = &mut s.numeric {
                if wp == 8 {
                    text.pop();
                } else if let Some(c) = char::from_u32(wp as u32)
                    && text.len() < 6
                    && (c.is_ascii_digit()
                        || c == '-'
                            && text.is_empty()
                            && matches!(code, Op::Wavelength | Op::Distance))
                {
                    text.push(c);
                }
            }
        }),
        WM_KEYDOWN if APP.with_borrow(|s| s.numeric.is_some()) => APP.with_borrow_mut(|s| {
            if wp == 13 {
                s.commit_number();
            } else if wp == 27 {
                s.numeric = None;
            }
        }),
        WM_CHAR if APP.with_borrow(|s| s.rename.is_some()) => APP.with_borrow_mut(|s| {
            if let Some(name) = &mut s.rename {
                if wp == 8 {
                    name.pop();
                } else if let Some(c) = char::from_u32(wp as u32)
                    && !c.is_control()
                    && name.chars().count() < 24
                {
                    name.push(c);
                }
            }
        }),
        WM_KEYDOWN if APP.with_borrow(|s| s.rename.is_some()) => APP.with_borrow_mut(|s| {
            if wp == 13 || wp == 27 {
                s.finish_name(wp == 13);
            }
        }),
        WM_KEYDOWN
            if wp == 113
                && APP.with_borrow(|s| s.tab == 0 && s.picker.is_none() && s.gallery.is_none()) =>
        {
            APP.with_borrow_mut(|s| s.mix_action(h, Mix::Rename))
        }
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
            if APP.with_borrow(|s| {
                s.numeric.is_none()
                    && s.rename.is_none()
                    && s.playing.is_some()
                    && s.background
                    && s.stream.is_some()
            }) && let Some((id, down)) = board_input(lp)
            {
                APP.with_borrow_mut(|s| s.trigger(id, down));
            }
            return DefWindowProcW(h, msg, wp, lp);
        }
        WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP
            if APP.with_borrow(|s| {
                s.tab == 0
                    && s.rename.is_none()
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
                    s.route = None;
                    s.unmirror(h);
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
                27 => {
                    s.route = None;
                    s.focus = None;
                    s.unmirror(h);
                }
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
                if s.numeric.is_some() {
                    return;
                }
                if s.tab == 0 && s.gallery.is_none() && s.picker.is_none() {
                    let step =
                        ((wp >> 16) as i16).signum() * if GetKeyState(16) < 0 { 10 } else { 1 };
                    if let Some(Action::PaintTool(
                        t @ (Tool::Angle | Tool::Offset | Tool::Dial | Tool::Sat | Tool::Value),
                    )) = s.hit(x, y)
                    {
                        s.adjust_paint(t, step as i32);
                        return;
                    }
                    if s.tracks
                        && let Some(action) = s.hit(x, y)
                    {
                        let code = match action {
                            Action::Drop(Menu::Clock) => Op::Period,
                            Action::Drop(Menu::Wave) => Op::Wavelength,
                            Action::Adjust(
                                i @ (Op::Stop
                                | Op::Period
                                | Op::Wavelength
                                | Op::Position
                                | Op::Alpha
                                | Op::Light),
                                _,
                            ) => i,
                            _ => Op::Select,
                        };
                        if code != Op::Select {
                            s.adjust(code, step as i32);
                            return;
                        }
                    }
                    if let Some(Action::Drop(Menu::Timing(delay))) = s.hit(x, y) {
                        let a = s.studio.slot(s.slot);
                        let v = if delay { a.delay_ms } else { a.duration_ms };
                        s.action(h, Action::Timing(delay, v.saturating_add_signed(step)));
                        return;
                    }
                    if s.hit(x, y) == Some(Action::Level(3)) {
                        s.sampling.offset = s
                            .sampling
                            .offset
                            .saturating_add_signed(step as i64)
                            .min(sampling::TICK - 1);
                        return;
                    }
                    if s.hit(x, y) == Some(Action::Level(2)) {
                        s.checkpoint();
                        let a = s.studio.slot_mut(s.slot);
                        a.curve = Some((a.curve.unwrap_or(0) as i16 + step).clamp(-100, 100) as i8);
                        s.action(h, Action::TryHit);
                        return;
                    }
                }
                if s.tab == 0
                    && s.gallery.is_none()
                    && s.picker.is_none()
                    && s.move_row.is_none()
                    && inside((1064, 80, 272, 548), x, y)
                {
                    s.finish_name(true);
                    s.mix_action(h, Mix::Scroll(-((wp >> 16) as i16).signum() as i8));
                    return;
                }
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
        WM_RBUTTONDOWN => {
            let (x, y) = mouse(h, lp);
            APP.with_borrow_mut(|s| {
                if let Some(Action::Key(id)) = s.hit(x, y) {
                    if s.brush.mode >= 3 {
                        s.brush.mode = 0;
                    }
                    let c = s.preview_frame()[id];
                    s.brush.set_colour(s.stop, c);
                    s.status = format!("Sampled #{c:06X}. Click the fill style to use it.");
                }
            })
        }
        WM_LBUTTONDOWN | WM_MOUSEMOVE => {
            let (x, y) = mouse(h, lp);
            if msg == WM_MOUSEMOVE
                && (wp & 1 == 0
                    || APP.with_borrow(|s| {
                        s.painting.is_none()
                            && !s.tracing
                            && !s.scrub
                            && s.picker.as_ref().is_none_or(|a| a.drag.is_none())
                            && s.sliding.is_none()
                            && s.move_row.is_none()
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
                    s.numeric = None;
                    s.finish_name(true);
                    s.focus = None;
                    s.hover = None;
                    match s.hit(x, y) {
                        Some(Action::Mix(Mix::Pick(i))) if i < s.studio.count() => {
                            s.mix_action(h, Mix::Pick(i));
                            s.move_row = Some((i, i));
                            return;
                        }
                        Some(Action::Pick(op)) => {
                            s.choose_colour(h, op);
                            if s.picker.is_none() {
                                return;
                            }
                        }
                        Some(Action::PaintTool(tool)) => {
                            s.begin_paint(tool, x, y, h);
                            return;
                        }
                        Some(Action::SlideStop) => {
                            if s.tracks {
                                s.select_stop(x);
                            } else {
                                s.reaction_target = y >= 638;
                                (s.ramp_x, s.ramp_w) = if y >= 638 { (60, 323) } else { (60, 486) };
                                s.pick_gradient(x);
                            }
                            return;
                        }
                        Some(Action::Seek) => {
                            s.pause(h);
                            s.scrub = true;
                        }
                        Some(Action::Track) => s.tracking = true,
                        Some(Action::Level(i)) => s.action(h, Action::Level(i)),
                        Some(Action::Key(id)) => {
                            s.tracing = s
                                .route
                                .as_ref()
                                .is_some_and(|route| !route.contains(&(id as u8)));
                            if s.route.is_none() {
                                s.drag = Some((x, y, s.selected, GetKeyState(17) < 0));
                            }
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
                if msg == WM_MOUSEMOVE
                    && s.tracing
                    && let Some(Action::Key(id)) = s.hit(x, y)
                    && let Some(route) = &mut s.route
                    && !route.contains(&(id as u8))
                {
                    route.push(id as u8);
                }
                if s.painting.is_some() {
                    s.drag_paint(x, y);
                    return;
                }
                if let Some((from, _)) = s.move_row {
                    s.move_row = Some((
                        from,
                        if (1064..1336).contains(&x) {
                            s.row_index(y)
                        } else {
                            from
                        },
                    ));
                } else if let Some(a) = &mut s.picker {
                    a.slide(x, y);
                } else if s.sliding.is_some() {
                    if s.tracks {
                        s.slide_stop(x);
                    } else {
                        s.move_gradient(x);
                    }
                } else if s.scrub {
                    s.elapsed = ((x - 305).clamp(0, 405) as u64 * 11999) / 405;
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
                } else if s.level == Some(3) {
                    s.sampling.slide(x);
                } else if s.level == Some(2) {
                    let v = (((x - 918).clamp(0, 106) * 200 + 53) / 106 - 100) as i8;
                    s.studio.slot_mut(s.slot).curve = Some(if v.abs() <= 3 { 0 } else { v });
                } else if let Some(i) = s.level {
                    let (start, width) = if i == 0 { (1082, 234) } else { (428, 157) };
                    let v = (((x - start).clamp(0, width) * 100 + width / 2) / width) as u8;
                    if i == 0 {
                        s.studio.layer_mut(s.slot).opacity = v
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
                    s.painting.is_some()
                        || s.tracing
                        || s.scrub
                        || s.picker.as_ref().is_some_and(|a| a.drag.is_some())
                        || s.sliding.is_some()
                        || s.move_row.is_some()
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
            APP.with_borrow_mut(|s| {
                s.finish_paint(h);
                if s.level == Some(2) {
                    s.action(h, Action::TryHit);
                }
                if let Some((_, to)) = s.move_row.take() {
                    s.move_to(to);
                }
            });
            ReleaseCapture();
            APP.with_borrow_mut(|s| {
                s.drawing = None;
                s.sliding = None;
                if let Some(a) = &mut s.picker {
                    a.drag = None;
                }
                s.tracing = false;
                s.scrub = false;
                s.tracking = false;
                s.level = None;
                s.drag = None;
            });
        }
        WM_CAPTURECHANGED => APP.with_borrow_mut(|s| {
            s.painting = None;
            s.move_row = None;
            s.drawing = None;
            s.sliding = None;
            if let Some(a) = &mut s.picker {
                a.drag = None;
            }
            s.tracing = false;
            s.scrub = false;
            s.tracking = false;
            s.level = None;
            s.drag = None;
        }),
        WM_CLOSE if APP.with_borrow(|s| s.stream.is_some() || s.stopping) => {
            APP.with_borrow_mut(|s| s.unmirror(h));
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

// Keep the previous file intact if writing or flushing the new data fails.
fn save_atomic(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::{fs, io::Write};
    let temp = path.with_file_name(format!(
        ".apex-{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
#[test]
fn replace_existing_design() {
    let dir = std::env::temp_dir().join(format!("apex-save-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("design");
    save_atomic(&path, b"previous").unwrap();
    save_atomic(&path, b"new").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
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
            if bytes.len() as u64 > studio::FILE_LIMIT {
                s.status = "Design exceeds 8 MiB. Reduce the layer count before saving.".into();
                return;
            }
            match save_atomic(std::path::Path::new(&path), &bytes) {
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
            match std::fs::File::open(path).and_then(|f| {
                f.take(if keys { 16385 } else { studio::FILE_LIMIT + 1 })
                    .read_to_end(&mut bytes)
            }) {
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
                        s.route = None;
                        s.tracks = false;
                        s.group = 0;
                        s.effect_picker = false;
                        s.checkpoint();
                        s.slot = 0;
                        s.solo = false;
                        s.row_offset = 0;
                        s.saved = c.clone();
                        s.saved_pixels = p;
                        s.studio = c;
                        s.pause(h);
                        s.elapsed = 0;
                        s.slot = s.studio.count() - 1;
                        s.show_slot();
                        s.pixels = p;
                        "Design opened. Use Mirror keyboard for live lighting.".into()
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
    fn long_stack_roundtrip_and_history() {
        APP.with_borrow_mut(|s| {
            let h = null_mut();
            for i in 1..15 {
                s.mix_action(h, Mix::New);
                s.studio.layer_mut(i).paint[4] = i as u32;
            }
            s.mix_action(h, Mix::Rename);
            s.rename = Some("Top accent".into());
            s.finish_name(true);
            s.mix_action(h, Mix::Copy);
            s.studio.layer_mut(s.slot).paint[4] = 123;
            assert_eq!(s.studio.layer(14).paint[4], 14);
            s.move_to(0);
            assert!(s.row_offset > 0);
            assert_eq!(s.studio.layer(0).name, "Top accent copy");
            let saved = s.studio.clone();
            let bytes = saved.encode(&s.pixels);
            assert_eq!(studio::Studio::decode(&bytes).unwrap().0, saved);
            s.mix_action(h, Mix::Remove);
            s.undo();
            assert_eq!(s.studio, saved);
            s.action(h, Action::Redo);
            assert_eq!(s.studio.count(), 15);
            s.mix_action(h, Mix::Pick(14));
            assert_eq!(s.row_offset, 0);
        });
    }
    #[test]
    fn layer_brush_and_reaction_routing() {
        APP.with_borrow_mut(|s| {
            let h = null_mut();
            s.welcome();
            s.action(h, Action::Group(1));
            s.mix_action(h, Mix::New);
            s.action(h, Action::Mode(1));
            s.action(h, Action::Assign(4, Some(false)));
            s.action(h, Action::Assign(1, Some(true)));
            assert_eq!(s.studio.slot(1).triggers, s.selected);
            assert!(s.studio.slot(1).mask[1].iter().all(|v| *v));
            s.action(h, Action::EditColour(0, false));
            s.choose_colour(h, Pick::Recent(0xff646e));
            s.choose_colour(h, Pick::Accept);
            assert_eq!(s.studio.slot(1).base, 0);
            s.mix_action(h, Mix::Pick(0));
            assert_eq!(s.brush.mode, 1);
            s.mix_action(h, Mix::Pick(1));
            assert_eq!(s.brush.mode, 1);
            let bytes = s.studio.encode(&s.pixels);
            assert_eq!(studio::Studio::decode(&bytes).unwrap().0, s.studio);
        })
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
                Action::Mix(Mix::New),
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
            s.undo();
            s.undo();
            assert!(!s.dirty_design());
            s.action(h, Action::Redo);
            s.action(h, Action::Redo);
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
                    let a = a + if b >= 68 && APP.with_borrow(|s| s.tab != 0) {
                        140
                    } else {
                        0
                    };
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
                click(1020, 34);
                click(1326, 883);
                assert!(APP.with_borrow(|s| s.sampling.hardware && s.sampling.offset == 29));
                click(920, 34);
                assert!(!APP.with_borrow(|s| s.sampling.hardware));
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
                APP.with_borrow_mut(|s| {
                    s.action(h, Action::EditTracks(0));
                });
                click(920, 695);
                // Later viewport passes reopen the same route. Remove its keys first.
                if APP.with_borrow(|s| s.route.as_ref().is_some_and(|v| !v.is_empty())) {
                    assert!(APP.with_borrow(|s| s.route.as_deref() == Some(&[4, 22, 7][..])));
                    click(176, 305);
                    click(217, 305);
                    click(258, 305);
                    assert!(APP.with_borrow(|s| s.route.as_ref().unwrap().is_empty()));
                }
                click(176, 305);
                click(217, 305);
                click(258, 305);
                assert!(APP.with_borrow(|s| s.route.as_deref() == Some(&[4, 22, 7][..])));
                click(920, 745);
                assert!(APP.with_borrow(|s| s.route.is_none() && s.track_data().unwrap().2.path));
                click(430, 654);
                for digit in b"180" {
                    SendMessageW(h, WM_CHAR, *digit as usize, 0);
                }
                SendMessageW(h, WM_KEYDOWN, 13, 0);
                assert_eq!(APP.with_borrow(|s| s.track_data().unwrap().2.offset), 32768);
                click(966, 460);
                APP.with_borrow_mut(|s| s.action(h, Action::Mode(0)));
                click(236, 505);
                assert!(APP.with_borrow(|s| s.studio.layer(0).paint[4] == 0xff0000));
                click(103, 505);
                assert!(APP.with_borrow(|s| s.picker.is_some()));
                SendMessageW(h, WM_KEYDOWN, 27, 0);
                click(691, 505);
                assert!(APP.with_borrow(|s| s.studio.layer(0).paint[4] == 0));
                click(266, 460);
                click(160, 586);
                assert!(APP.with_borrow(|s| s.brush.mode == 1 && s.brush.ramp.unwrap().len == 7));
                click(352, 460);
                click(920, 472);
                assert!(APP.with_borrow(
                    |s| s.brush.mode == 2 && (176..=182).contains(&s.brush.ramp.unwrap().angle)
                ));
                click(770, 507);
                assert!(APP.with_borrow(|s| (87..=95).contains(&s.brush.ramp.unwrap().angle)));
                click(60, 546);
                assert!(APP.with_borrow(|s| s.picker.is_some()));
                SendMessageW(h, WM_KEYDOWN, 27, 0);
                APP.with_borrow_mut(|s| {
                    s.action(h, Action::Mode(0));
                    s.action(h, Action::React(3));
                });
                assert!(APP.with_borrow(|s| s.studio.slot(0).kind == 3));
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
            // Exercise the real render and timer paths with a memory-only USB sink.
            let (tx, rx) = mpsc::sync_channel(1);
            APP.with_borrow_mut(|s| {
                s.effect_picker = false;
                s.studio = studio::Studio::default();
                s.slot = 0;
                s.stream = Some(tx);
                s.selected.fill(true);
                s.brush.mode = 0;
                s.stop = 0;
            });
            for hover in [Some(Action::Color(0xff646e)), None] {
                APP.with_borrow_mut(|s| s.hover = hover);
                SendMessageW(h, WM_PAINT, 0, 0);
                SendMessageW(h, WM_TIMER, 2, 0);
                let frame = rx.try_recv().unwrap().colours;
                assert_eq!(frame, APP.with_borrow(|s| s.displayed));
                assert_eq!(frame[4], if hover.is_some() { 0xff646e } else { 0x60baff });
            }
            APP.with_borrow_mut(|s| s.stream = None);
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
                    s.effect_picker = page >= 8;
                    s.panel = page.saturating_sub(8);
                    if tab == 0 {
                        s.sampling.hardware = page >= 6;
                        s.brush.mode = (page - 3) % 6;
                        let a = s.studio.slot_mut(s.slot);
                        a.kind = if page > 5 { 2 } else { 0 };
                        a.colour_mode = (page % 3) as u8;
                        a.base = if page == 9 {
                            8
                        } else if page >= 10 {
                            2
                        } else {
                            0
                        };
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
                s.action(null_mut(), Action::Group(1));
                s.action(null_mut(), Action::Mode(0));
                s.effect_picker = false;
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
    s.library = scene::Library::parse(&data).unwrap().into();
    s.studio.slot_mut(0).base = 9;
    s.studio.slot_mut(0).library = s.library.id;
    s.studio.layer_mut(0).detach(&s.library);
}
#[test]
fn mixer_selection_history_and_picker() {
    APP.with_borrow_mut(|s| {
        let h = null_mut();
        s.effect_picker = true;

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

        s.effect_picker = false;
        s.brush.mode = 0;
        let old = s.studio.clone();
        s.begin_colour();
        s.choose_colour(h, Pick::Recent(0xff646e));
        let mut copy = s.studio.clone();
        s.preview_colour(&mut copy);
        assert_eq!(copy.layer(s.slot).paint[4], 0xff646e);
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
        assert_eq!(s.studio.slot_mut(0).points[1], 49);
        s.sliding = None;
        s.undo();
        assert_eq!(s.studio.slot_mut(0).points[1], 25);
        s.select_stop(440);
        s.slide_stop(505);
        s.slide_stop(535);
        s.sliding = None;
        assert_eq!(s.track_data().unwrap().2.stops[1].0, 160);
        s.undo();
        assert_eq!(s.track_data().unwrap().2.stops[1].0, 128);
        s.adjust(Op::Colour, 0xab1234);
        s.adjust(Op::Insert, 0);
        let edit = s.track_data().unwrap().2;
        assert_eq!(edit.stops.len(), 4);
        assert_eq!(edit.stops[0].1, 0xab1234);
        assert_eq!(edit.stops[1].1, studio::mix(0xab1234, 0xff545d, 0.5));
        let (loaded, _) = studio::Studio::decode(&s.studio.encode(&[0; 640])).unwrap();
        assert_eq!(loaded, s.studio);
        assert!(loaded.slot(0).compatible(&s.library));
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
            example.slot_mut(0).base = 2;
            example.slot_mut(0).kind = 3;
            example.slot_mut(0).tint = 0xffbdec;
            example.slot_mut(0).radius = 16;
            example.slot_mut(0).idle = 1;
            example.slot_mut(0).timeout = 60;
            example.slot_mut(0).speed = 50;
            example.slot_mut(0).opacity = 85;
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
                if i == 0 && std::env::var_os("APEX_RADIAL").is_some() {
                    s.action(null_mut(),Action::Mode(2));
                    s.adjust_paint(Tool::Angle,32);
                    std::fs::write("target/Aurora-Radial.apexdesign", s.studio.encode(&s.pixels)).unwrap();
                }
                s.tab = i % 4;
                if i >= 9 {
                    s.effect_picker = true;
                    s.tab = 0;
                    s.panel = (i - 9) % 4;
                    if i == 13 {
                        s.gallery = Some((false, 0, Instant::now()));
                        s.hover = Some(Action::Choose(5));
                    }
                    s.studio.slot_mut(0).kind = 3;
                    s.studio.slot_mut(0).colour_mode = if i == 10 { 2 } else { 0 };
                    s.studio.slot_mut(0).base = if i == 12 { 8 } else { 2 };
                    s.studio.slot_mut(0).idle = 1;
                    s.studio.idle = Some((60, 100));
                    s.elapsed = 280;
                    s.events.hit(0, 10);
                    s.status = "Example scene   ·   Local preview".into();
                }
                if i == 14 {
                    s.gallery = None;
                    s.panel = 0;
                    s.hover = None;
                    s.studio=studio::Studio::default();
                    s.studio.layer_mut(0).paint.fill(0x10143b);
                    s.studio.slot_mut(0).base=scene::LOCAL;
                    let mut composition=scene::Composition::default();
                    composition.name="Nightfall".into();
                    composition.parts.push(scene::Part::new(1));
                    composition.parts[1].period=7200;
                    composition.parts.push(scene::Part::new(2));
                    s.studio.layer_mut(0).local[0]=Some(composition.into());
                    s.selected.fill(true);
                    s.tracks = true;
                    s.node = 1;
                    std::fs::write("target/Nightfall.apexdesign",s.studio.encode(&[0;640])).unwrap();
                    if std::env::var_os("APEX_PATH").is_some(){s.route=Some(vec![26,8,21,23,28,24,12,14,16,17,5,25,6,7,9,10,11,13]);}
                    if std::env::var_os("APEX_MASK").is_some(){s.group=1;}
                }
                if i == 15 {
                    s.route=None;s.group=0;s.studio.layer_mut(0).local[0]=None;
                    s.tracks = false;
                    s.panel = 1;
                    s.reaction_target = true;
                    s.studio.slot_mut(0).base = 2;
                    s.studio.slot_mut(0).kind = 2;
                    s.studio.slot_mut(0).colour_mode = 1;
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
                    s.effect_picker = true;

                    s.gauge = None;
                    s.testing = false;
                    s.studio = studio::Studio::default();
                    s.studio.slot_mut(0).base = 2;
                    s.studio.slot_mut(0).kind = 3;
                    s.studio.slot_mut(0).idle = 1;
                    s.studio.idle = Some((60, 100));
                    s.studio.slot_mut(0).triggers =
                        std::array::from_fn(|id| matches!(id, 4 | 7 | 22 | 26));
                    s.studio.slot_mut(0).edge = 2;
                    s.studio.slot_mut(0).tint = 0x9a8aff;
                    s.studio.slot_mut(0).strength = 55;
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
                    s.studio.layer_mut(1).opacity = 85;
                    s.glow = false;
                    s.status = "Example layers   /   Local preview".into();
                    std::fs::write("target/Three-Zones.apexdesign", s.studio.encode(&[0; 640]))
                        .unwrap();
                }
                if i == 18 {
                    s.tab = 0;

                    s.panel = 4;
                    s.slot = 0;
                    s.studio.slot_mut(0).triggers = s.selected;
                    s.studio.slot_mut(0).edge = 2;
                    s.hover = Some(Action::Recall);
                }
                if i == 19 {
                    s.tab = 0;
                    s.effect_picker = false;

                    s.hover = None;
                    s.brush.mode = 0;
                    s.stop = 0;
                    s.studio = studio::Studio::default();
                    s.slot = 0;
                    s.begin_colour();
                    s.choose_colour(null_mut(), Pick::Recent(0xff646e));
                }
                if i >= 20 {
                    s.picker = None;
                    s.hover = None;
                    s.slot = 1;

                    s.glow = false;
                    s.reaction_target = false;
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
                    s.brush.mode = 1;
                    s.slot = 0;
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

                    s.studio.layer_mut(0).name = "Dusk".into();
                    for (group, name, colour, effect) in
                        [(2, "Arrows", 0xffad6a, 0), (1, "WASD", 0x62ffdf, 1)]
                    {
                        s.action(null_mut(), Action::Group(group));
                        s.mix_action(null_mut(), Mix::New);
                        let l = s.studio.layer_mut(s.slot);
                        l.name = name.into();
                        l.effect = effect;
                        for j in 0..256 {
                            if s.selected[j] {
                                l.paint[j] = colour;
                            }
                        }
                    }
                    s.brush.mode = 0;
                    s.brush.stops[0] = 0x62ffdf;
                    s.studio.slot_mut(s.slot).kind = 3;
                    s.studio.slot_mut(s.slot).triggers = s.selected;
                    s.studio.slot_mut(s.slot).mask[1] = [true; 256];
                    s.studio.slot_mut(s.slot).colour_mode = 2;
                    s.studio.slot_mut(s.slot).duration_ms = 75;
                    s.studio.slot_mut(s.slot).delay_ms = 12;
                    s.studio.slot_mut(s.slot).curve = Some(-35);
                    s.studio.idle = Some((60, 20));
                    s.elapsed = 700;
                    s.status = "WASD   /   4 keys selected".into();
                }
                if i == 6 {
                    s.elapsed = 0;
                    s.slot = 0;
                    s.studio = studio::Studio::default();
                }
                if i == 4 {
                    s.brush.ramp = None;
                    s.brush.mode = 3;
                    s.brush.preset = 4;
                    s.action(null_mut(), Action::Fill);
                    s.action(null_mut(), Action::Group(1));
                    s.slot = 0;
                }
                if i == 8 {
                    s.effect_picker = false;
                    s.studio = studio::Studio::default();
                    s.slot = 0;
                    s.brush.ramp = None;
                    s.brush.mode = 3;
                    s.selected.fill(true);
                    s.brush.preset = 6;
                    s.brush.direction = 0;
                    s.brush.apply(s.studio.layer_mut(0), &s.selected);
                    s.brush.modernize(s.studio.slot(0));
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
                s.sampling.hardware=i==5 || i==12 || i>=20;
                s.sampling.offset=if i==5{14}else{0};
                if i==5{s.status="Hardware estimate   ·   30 ms colour updates   ·   Adjust offset to test short reactions.".into();}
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
