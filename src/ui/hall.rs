use super::*;

/// A nominal sensitivity coordinate, not a physical displacement measurement.
/// Use the largest labels at shared codes and fit the two end segments to the
/// released and fully depressed samples captured during this session.
fn estimate(delta: u16, span: u16) -> f32 {
    debug_assert!(span > 0);
    let q = 217. * delta.min(span) as f32 / span as f32;
    let (mut x, mut y) = (0., 0.);
    for label in (2..=37).chain([40]) {
        let high = actuation::Threshold::from_tenths(label).unwrap().high as f32;
        let next = label as f32 / 10.;
        if q <= high {
            return y + (next - y) * (q - x) / (high - x);
        }
        (x, y) = (high, next);
    }
    4.
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
struct Anchor {
    rest: u16,
    bottom: u16,
}
#[derive(Clone)]
struct Signal {
    saved: Option<Anchor>,
    initial: [u16; 9],
    count: usize,
    rest: u16,
    last: Option<u16>,
    pub span: Option<u16>,
    retry: bool,
    peak: u16,
    trace: [u16; 100],
    down: [bool; 100],
}
impl Default for Signal {
    fn default() -> Self {
        Self {
            saved: None,
            initial: [0; 9],
            count: 0,
            rest: 0,
            last: None,
            span: None,
            retry: false,
            peak: 0,
            trace: [0; 100],
            down: [false; 100],
        }
    }
}
impl Signal {
    fn sample(&mut self, v: u16, down: bool) {
        self.last = (337..=3959).contains(&v).then_some(v);
        if self.last.is_none() {
            if self.count < 9 {
                self.count = 0;
            }
            self.trace.rotate_left(1);
            self.trace[99] = 0;
            self.down.rotate_left(1);
            self.down[99] = false;
            return;
        }
        if self.count < 9 {
            if down {
                self.count = 0;
                return;
            }
            self.initial[self.count] = v;
            self.count += 1;
            if self.count == 9 {
                self.initial.sort_unstable();
                if self.initial[7] - self.initial[1] > 48 {
                    self.count = 0;
                    return;
                }
                self.rest = self.initial[4];
                self.span = self
                    .saved
                    .filter(|a| a.rest.abs_diff(self.rest) <= 48)
                    .map(|a| a.bottom - self.rest);
            }
            return;
        }
        let delta = v.saturating_sub(self.rest);
        self.trace.rotate_left(1);
        self.down.rotate_left(1);
        self.down[99] = down;
        self.trace[99] = delta;
        self.peak = self.peak.max(delta);
    }
    pub fn ready(&self) -> bool {
        let v = &self.trace[91..];
        let min = *v.iter().min().unwrap();
        min >= 512 && v.iter().max().unwrap() - min <= 48
    }
    pub fn capture(&mut self) {
        self.retry = !self.ready();
        if self.retry {
            return;
        }
        let mut v = [0; 9];
        v.copy_from_slice(&self.trace[91..]);
        v.sort_unstable();
        self.span = Some(v[4]);
    }
    fn valid(&self) -> bool {
        self.count == 9 && self.last.is_some()
    }
    fn mm(&self) -> Option<f32> {
        self.span
            .filter(|_| self.valid())
            .map(|w| estimate(self.trace[99], w))
    }
    fn excess(&self) -> u16 {
        self.span
            .filter(|_| self.valid())
            .map_or(0, |w| self.trace[99].saturating_sub(w))
    }
}

pub(super) struct Gauge {
    pub id: usize,
    rx: Receiver<device::Sweep>,
    keys: Vec<Signal>,
    board: Option<[u8; 32]>,
}
impl Gauge {
    pub fn new(id: usize, rx: Receiver<device::Sweep>) -> Self {
        Self {
            id,
            rx,
            keys: vec![Signal::default(); 256],
            board: None,
        }
    }
    pub fn tick(&mut self, held: &[bool; 256]) {
        while let Ok(frame) = self.rx.try_recv() {
            if self.board != Some(frame.board) {
                self.board = Some(frame.board);
                for k in layout().into_iter().filter(|k| actuation::adjustable(k.id)) {
                    self.keys[k.id] = Signal::default();
                    self.keys[k.id].saved = load(frame.board, k.id);
                }
            }
            for &id in &profiles::SCAN_ORDER {
                let id = id as usize;
                self.keys[id].sample(frame.values[id], held[id]);
            }
        }
    }
    pub fn capture(&mut self) -> String {
        let k = &mut self.keys[self.id];
        if !k.ready() {
            k.retry = true;
            return "Hold this key steadily at a comfortable full press for one second.".into();
        }
        let previous = k.span;
        k.capture();
        let a = Anchor {
            rest: k.rest,
            bottom: k.rest + k.span.unwrap(),
        };
        if self
            .board
            .is_some_and(|board| store(board, self.id, Some(a)).is_ok())
        {
            k.saved = Some(a);
            "Saved for this switch. Extra pressure only affects the aftertouch reading.".into()
        } else {
            k.span = previous;
            "Could not save calibration. Check LocalAppData permissions.".into()
        }
    }
    pub fn clear(&mut self) -> String {
        if self
            .board
            .is_some_and(|board| store(board, self.id, None).is_ok())
        {
            self.keys[self.id] = Signal::default();
            "Calibration removed for this switch. Release it to recapture rest.".into()
        } else {
            "Could not remove the saved calibration.".into()
        }
    }
    pub fn ready(&self) -> bool {
        self.keys[self.id].ready()
    }
    pub fn saved(&self) -> bool {
        self.keys[self.id].saved.is_some()
    }
    #[cfg(test)]
    pub fn example() -> Self {
        let mut g = Self::new(4, mpsc::channel().1);
        for k in layout().into_iter().filter(|k| actuation::adjustable(k.id)) {
            let a = &mut g.keys[k.id];
            if matches!(k.id, 4 | 7 | 22 | 26 | 44) {
                a.saved = Some(Anchor {
                    rest: 900,
                    bottom: 3300,
                });
            }
            for _ in 0..9 {
                a.sample(900, false);
            }
            for i in 0..100 {
                let delta = match k.id {
                    4 => ((i as f32 * 0.079).sin().max(0.) * 2600.) as u16,
                    26 => 630,
                    44 => 1820,
                    _ => 0,
                };
                a.sample(900 + delta, delta > 400);
            }
        }
        g
    }
    pub fn calibrated(&self) -> usize {
        self.keys.iter().filter(|s| s.span.is_some()).count()
    }
    pub fn key(&self, p: &Paint, id: usize, label: &str, a: Area, down: bool, hot: bool) {
        let s = &self.keys[id];
        let (x, y, w, h) = a;
        let delta = s.trace[99];
        let calibrated = s.mm();
        let fraction = calibrated.map_or((delta as f32 / 3000.).min(1.), |v| v / 4.);
        let colour = if s.excess() > 16 {
            0xff829c
        } else if down {
            0xffcf78
        } else if calibrated.is_some() {
            0x64e2d3
        } else {
            MINT
        };
        let selected = id == self.id;
        let bg = if hot { 0x393848 } else { 0x242631 };
        if selected || down {
            p.fill(a, if down { 0xffcf78 } else { MINT }, 11);
        }
        let pad = if selected || down { 2 } else { 0 };
        p.fill((x + pad, y + pad, w - 2 * pad, h - 2 * pad), bg, 10);
        let rise = ((h - 6) as f32 * fraction) as i32;
        if rise > 0 && s.valid() {
            p.fill(
                (x + 3, y + h - 3 - rise, w - 6, rise),
                studio::mix(bg, colour, 0.32),
                7,
            );
        }
        p.label(
            (x, y + 3, w, 24),
            label,
            15,
            if down { 0xffcf78 } else { INK },
            true,
        );
        let text = if !s.valid() {
            "–".into()
        } else if let Some(mm) = calibrated {
            format!("{mm:.1}")
        } else if delta <= 10 {
            "·".into()
        } else {
            format!("+{delta}")
        };
        p.label(
            (x, y + h - 29, w, 24),
            &text,
            if text.len() > 4 { 12 } else { 14 },
            if s.valid() && (delta > 10 || calibrated.is_some()) {
                colour
            } else {
                DIM
            },
            true,
        );
        if selected {
            p.fill((x + w / 2 - 7, y + h - 5, 14, 2), INK, 2);
        }
    }
    pub fn render(&self, p: &Paint, target: Option<u8>) {
        let sig = &self.keys[self.id];
        let key = layout().into_iter().find(|k| k.id == self.id).unwrap();
        let delta = sig.trace[99];
        let scale = sig.peak.max(sig.span.unwrap_or(0)).max(1024) as i32;
        let valid = sig.valid();
        let mm = sig.mm();
        let extra = sig.excess();
        let tint = if mm.is_some() { 0x64e2d3 } else { MINT };
        p.fill((742, 179, 302, 337), PANEL, 18);
        p.label(
            (761, 191, 267, 30),
            &format!(
                "{}     /     {}",
                key.label,
                if mm.is_some() {
                    "Estimated travel"
                } else {
                    "Hall signal"
                }
            ),
            18,
            INK,
            false,
        );
        let value = if !valid {
            "Waiting…".into()
        } else if let Some(m) = mm {
            format!("≈ {m:.1} mm")
        } else {
            format!("+{delta} counts")
        };
        p.label((761, 223, 267, 42), &value, 28, tint, false);
        let f = mm.map_or((delta as f32 / 3000.).min(1.), |m| m / 4.);
        p.fill((762, 275, 262, 10), 0x363745, 7);
        if valid && f > 0. {
            p.fill((762, 275, (262. * f).max(1.) as i32, 10), tint, 7);
        }
        if let Some(t) = target.filter(|_| mm.is_some()) {
            p.fill((762 + 259 * t as i32 / 40, 271, 3, 18), INK, 2);
        }
        let detail = if let Some(t) = target {
            format!("Target   {:.1} mm", t as f32 / 10.)
        } else {
            "Target   –".into()
        };
        p.label((762, 291, 265, 28), &detail, 15, DIM, false);
        let line = if mm.is_some() {
            format!("Aftertouch    +{extra} counts")
        } else if sig.saved.is_some() && sig.count == 9 {
            "Rest changed · check press".into()
        } else {
            "Aftertouch    –".into()
        };
        p.label(
            (762, 323, 268, 30),
            &line,
            17,
            if extra > 16 { 0xff829c } else { INK },
            false,
        );
        let reference = sig.saved.map_or("–".into(), |a| a.bottom.to_string());
        p.label(
            (762, 359, 268, 26),
            &format!("Rest   {}     Full   {reference}", sig.rest),
            15,
            DIM,
            false,
        );
        p.label(
            (762, 387, 268, 26),
            &format!(
                "ADC   {}     Peak   +{}",
                sig.last.map_or("–".into(), |x| x.to_string()),
                sig.peak
            ),
            15,
            DIM,
            false,
        );
        p.label(
            (762, 416, 268, 26),
            if mm.is_some() {
                "Saved on this PC"
            } else if sig.saved.is_some() {
                "Saved reference inactive"
            } else {
                "No saved reference"
            },
            14,
            tint,
            false,
        );
        let tip = if sig.count < 9 {
            "Release all keys while the monitor learns their resting signals."
        } else if !valid {
            "Signal outside the firmware range. Release the key and try again."
        } else if sig.retry && !self.ready() {
            "Hold the selected key steadily at a comfortable full press for one second before saving."
        } else if sig.span.is_none() {
            "Click a key, hold it at a normal full press for one second, then save while holding. No extra force needed."
        } else {
            "Click a switch to inspect it. Pink shows signal above your full press. The graph shows counts above rest."
        };
        p.label((36, 527, 1008, 37), tip, 16, DIM, false);
        p.fill((36, 581, 1008, 90), PANEL, 16);
        p.label((245, 593, 145, 30), "Recent signal", 16, INK, false);
        p.label((245, 625, 150, 29), "100 samples", 14, DIM, false);
        if let Some(full) = sig.span {
            p.fill((420, 656 - 59 * full as i32 / scale, 600, 1), 0x64e2d3, 0);
        }
        for (i, &v) in sig.trace.iter().enumerate() {
            let height = (59 * v as i32 / scale).max(2);
            p.fill(
                (420 + 6 * i as i32, 656 - height, 5, height),
                if sig.span.is_some_and(|w| v > w + 16) {
                    0xff829c
                } else if sig.down[i] {
                    0xffcf78
                } else if height == 2 {
                    0x464353
                } else {
                    MINT
                },
                3,
            );
        }
    }
}
#[test]
fn median_rest_and_relative_counts() {
    let mut a = Signal::default();
    for v in [500, 501, 499, 500, 700, 501, 499, 500, 501, 450, 510] {
        a.sample(v, false);
    }
    assert_eq!((a.rest, a.peak, a.trace[99]), (500, 10, 10));
}

#[test]
fn nominal_curve_and_reference_capture() {
    for step in (2..=37).chain([40]) {
        let code = actuation::Threshold::from_tenths(step).unwrap().high;
        assert!((estimate(code as u16, 217) - step as f32 / 10.).abs() < 0.0001);
    }
    assert_eq!(estimate(0, 2400), 0.);
    assert_eq!(estimate(2500, 2400), 4.);
    for delta in 1..=2400 {
        assert!(estimate(delta, 2400) >= estimate(delta - 1, 2400));
    }
    let mut g = Signal::default();
    for _ in 0..9 {
        g.sample(900, false);
    }
    g.capture();
    assert_eq!(g.span, None);
    for _ in 0..8 {
        g.sample(3300, true);
    }
    g.sample(3960, true);
    g.capture();
    assert_eq!(g.span, None);
    for _ in 0..9 {
        g.sample(3300, true);
    }
    g.capture();
    assert_eq!(g.span, Some(2400));
    g.sample(900, false);
    g.capture();
    assert_eq!(g.span, Some(2400));
}

fn location(board: [u8; 32], id: usize) -> std::io::Result<std::path::PathBuf> {
    let root = std::env::var_os("LOCALAPPDATA").ok_or(std::io::ErrorKind::NotFound)?;
    let dir = board.iter().map(|b| format!("{b:02x}")).collect::<String>();
    Ok(std::path::PathBuf::from(root)
        .join("Apex Pro Control")
        .join("Calibration")
        .join(dir)
        .join(format!("{id}.apc")))
}
fn record(board: [u8; 32], id: usize, a: Anchor) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let mut data = b"APC1".to_vec();
    data.extend(board);
    data.push(id as u8);
    data.extend(a.rest.to_le_bytes());
    data.extend(a.bottom.to_le_bytes());
    data.extend(Sha256::digest(&data));
    data
}
fn decode(board: [u8; 32], id: usize, data: &[u8]) -> Option<Anchor> {
    if data.len() != 73 {
        return None;
    }
    let a = Anchor {
        rest: u16::from_le_bytes([data[37], data[38]]),
        bottom: u16::from_le_bytes([data[39], data[40]]),
    };
    (a.rest >= 337
        && a.bottom <= 3959
        && a.bottom.saturating_sub(a.rest) >= 512
        && data == record(board, id, a))
    .then_some(a)
}
fn load(board: [u8; 32], id: usize) -> Option<Anchor> {
    use std::io::Read;
    let mut buf = Vec::new();
    std::fs::File::open(location(board, id).ok()?)
        .ok()?
        .take(74)
        .read_to_end(&mut buf)
        .ok()?;
    decode(board, id, &buf)
}
fn store(board: [u8; 32], id: usize, a: Option<Anchor>) -> std::io::Result<()> {
    use std::{fs, io::Write};
    let path = location(board, id)?;
    let Some(a) = a else {
        return fs::remove_file(path);
    };
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::File::create_new(&tmp)?;
    let result = (|| {
        f.write_all(&record(board, id, a))?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

#[test]
fn separate_switches_excess_drift_and_corruption() {
    let a = Anchor {
        rest: 900,
        bottom: 3250,
    };
    let mut data = record([4; 32], 4, a);
    assert_eq!(decode([4; 32], 4, &data), Some(a));
    assert_eq!(decode([4; 32], 44, &data), None);
    assert_eq!(decode([5; 32], 4, &data), None);
    data[38] ^= 1;
    assert_eq!(decode([4; 32], 4, &data), None);
    let mut key = Signal {
        saved: Some(a),
        ..Signal::default()
    };
    let mut space = Signal {
        saved: Some(Anchor {
            rest: 700,
            bottom: 3000,
        }),
        ..Signal::default()
    };
    let mut stale = key.clone();
    for _ in 0..9 {
        key.sample(914, false);
        space.sample(700, false);
        stale.sample(1000, false);
    }
    assert_eq!(stale.mm(), None);
    key.sample(3400, true);
    space.sample(3000, true);
    assert_eq!((key.mm(), key.excess()), (Some(4.), 150));
    assert_eq!((space.mm(), space.excess()), (Some(4.), 0));
    key.sample(3250, true);
    assert_eq!(key.excess(), 0);
    key.sample(4000, true);
    assert_eq!(key.mm(), None);
    assert_eq!(key.saved, Some(a));
}
#[test]
fn local_reference_round_trip() {
    use sha2::{Digest, Sha256};
    let board = Sha256::digest(format!(
        "unit-test-{:?}-{}",
        std::time::SystemTime::now(),
        std::process::id()
    ))
    .into();
    let a = Anchor {
        rest: 900,
        bottom: 3200,
    };
    let path = location(board, 4).unwrap();
    assert!(!path.exists());
    store(board, 4, Some(a)).unwrap();
    assert_eq!(load(board, 4), Some(a));
    assert_eq!(load(board, 44), None);
    let b = Anchor { bottom: 3300, ..a };
    store(board, 4, Some(b)).unwrap();
    assert_eq!(load(board, 4), Some(b));
    store(board, 4, None).unwrap();
    assert_eq!(load(board, 4), None);
    std::fs::remove_dir(path.parent().unwrap()).unwrap();
}

#[test]
fn chord_survives_monitor_restart() {
    use sha2::{Digest, Sha256};
    let board = Sha256::digest(format!(
        "chord-test-{:?}-{}",
        std::time::SystemTime::now(),
        std::process::id()
    ))
    .into();
    let (tx, rx) = mpsc::sync_channel(1);
    let mut g = Gauge::new(4, rx);
    let sample = |g: &mut Gauge, a, b| {
        let mut frame = device::Sweep {
            board,
            values: [900; 256],
        };
        frame.values[4] = a;
        frame.values[44] = b;
        tx.send(frame).unwrap();
        g.tick(&[false; 256]);
    };
    for _ in 0..9 {
        sample(&mut g, 900, 740);
    }
    for _ in 0..9 {
        sample(&mut g, 3300, 3000);
    }
    g.capture();
    g.id = 44;
    g.capture();
    assert_eq!(g.calibrated(), 2);
    let mut reopened = Gauge::new(4, g.rx);
    for _ in 0..9 {
        sample(&mut reopened, 900, 740);
    }
    sample(&mut reopened, 3500, 3000);
    assert_eq!(reopened.calibrated(), 2);
    assert_eq!(reopened.keys[4].excess(), 200);
    assert_eq!(reopened.keys[44].excess(), 0);
    reopened.clear();
    assert_eq!(reopened.calibrated(), 1);
    reopened.id = 44;
    assert!(reopened.saved());
    reopened.clear();
    std::fs::remove_dir(location(board, 4).unwrap().parent().unwrap()).unwrap();
}
