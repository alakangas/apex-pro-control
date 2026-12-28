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

/// One selected switch, volatile history only. ADC amplitude is not a distance.
pub(super) struct Gauge {
    pub id: usize,
    rx: Receiver<u16>,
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
impl Gauge {
    pub fn new(id: usize, rx: Receiver<u16>) -> Self {
        Self {
            id,
            rx,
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
        min >= 512 && v.iter().max().unwrap() - min <= 48 && self.down[91..].iter().all(|d| *d)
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
    pub fn tick(&mut self, down: bool) {
        while let Ok(v) = self.rx.try_recv() {
            self.sample(v, down);
        }
    }
    pub fn render(&self, p: &Paint, held: bool) {
        let key = layout().into_iter().find(|k| k.id == self.id).unwrap();
        let delta = self.trace[99];
        let scale = self.peak.max(1024) as i32;
        let tint = if held { 0xffcf78 } else { MINT };
        p.fill((742, 179, 302, 337), PANEL, 18);
        let valid = self.count == 9 && self.last.is_some();
        let mm = self.span.filter(|_| valid).map(|w| estimate(delta, w));
        p.label(
            (761, 194, 262, 32),
            &format!("Hall signal    /    {}", key.label),
            19,
            INK,
            false,
        );
        let value = if !valid {
            "Waiting…".to_string()
        } else if let Some(mm) = mm {
            format!("≈ {mm:.1} mm")
        } else {
            format!("{delta} counts")
        };
        p.label((762, 231, 262, 48), &value, 31, tint, false);
        let fraction = mm.map_or(delta as f32 / scale as f32, |x| x / 4.);
        p.fill((762, 285, 262, 12), 0x363745, 9);
        if valid && fraction > 0. {
            p.fill(
                (762, 285, (262. * fraction).round().max(1.) as i32, 12),
                tint,
                9,
            );
        }
        p.label(
            (762, 305, 262, 30),
            if self.span.is_some() {
                "Estimated travel   /   4 mm"
            } else {
                "Signal above rest"
            },
            16,
            DIM,
            false,
        );
        p.label(
            (762, 342, 262, 30),
            &if valid {
                format!("+{delta} counts    ·    Peak {}", self.peak)
            } else {
                "No valid sample".into()
            },
            16,
            INK,
            false,
        );
        p.label(
            (762, 373, 262, 30),
            &if let Some(v) = self.last {
                format!("ADC {v}    ·    Rest {}", self.rest)
            } else {
                "ADC unavailable".into()
            },
            16,
            DIM,
            false,
        );
        p.label(
            (762, 406, 262, 30),
            if held {
                "Windows key down"
            } else {
                "Windows key up"
            },
            16,
            tint,
            false,
        );
        let tip = if self.count < 9 {
            "Release the key for one second to measure rest."
        } else if !valid {
            "Signal outside the firmware range. Release the key and try again."
        } else if self.retry && !self.ready() {
            "Hold the key fully down and steady for a second, then click the button again."
        } else if self.span.is_none() {
            "Hold the key fully down for one second, then click Set full press while holding it."
        } else if delta > self.span.unwrap_or_default() + 48 {
            "Signal exceeds the reference. Hold the key fully down and click Recheck full press."
        } else {
            "Estimated from actuation thresholds. The graph shows sensor counts. Amber marks Windows key-down."
        };
        p.label((36, 527, 1008, 37), tip, 16, DIM, false);
        p.fill((36, 581, 1008, 90), PANEL, 16);
        p.label((245, 593, 145, 30), "Recent signal", 16, INK, false);
        p.label((245, 625, 150, 29), "100 samples", 14, DIM, false);
        for (i, &v) in self.trace.iter().enumerate() {
            let height = (59 * v as i32 / scale).max(2);
            p.fill(
                (420 + 6 * i as i32, 656 - height, 5, height),
                if self.down[i] {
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
    #[cfg(test)]
    pub fn example() -> Self {
        let mut a = Self::new(4, mpsc::channel().1);
        for _ in 0..9 {
            a.sample(2000, false);
        }
        for _ in 0..9 {
            a.sample(3800, true);
        }
        a.capture();
        for i in 0..100 {
            let value = (i as f32 * 0.087).sin().max(0.) * 1800.;
            a.sample(2000 + value as u16, value > 315.);
        }
        a
    }
}
#[test]
fn median_rest_and_relative_counts() {
    let mut a = Gauge::new(4, mpsc::channel().1);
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
    let mut g = Gauge::new(4, mpsc::channel().1);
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
