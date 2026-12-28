use super::*;

/// One selected switch, volatile history only. ADC amplitude is not a distance.
pub(super) struct Gauge {
    pub id: usize,
    rx: Receiver<u16>,
    initial: [u16; 9],
    count: usize,
    rest: u16,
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
            peak: 0,
            trace: [0; 100],
            down: [false; 100],
        }
    }
    fn sample(&mut self, v: u16, down: bool) {
        if self.count < 9 {
            self.initial[self.count] = v;
            self.count += 1;
            if self.count == 9 {
                self.initial.sort_unstable();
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
        p.label(
            (761, 196, 262, 32),
            &format!("Hall signal    /    {}", key.label),
            19,
            INK,
            false,
        );
        p.label(
            (762, 239, 264, 48),
            &format!("{delta} counts"),
            29,
            tint,
            false,
        );
        p.fill((762, 302, 262, 13), 0x363745, 9);
        if delta > 0 {
            p.fill((762, 302, (262 * delta as i32 / scale).max(1), 13), tint, 9);
        }
        p.label(
            (762, 329, 262, 31),
            &format!("Peak    {} counts", self.peak),
            16,
            INK,
            false,
        );
        p.label(
            (762, 362, 262, 31),
            &format!("Rest     {} ADC", self.rest),
            16,
            DIM,
            false,
        );
        p.label(
            (762, 409, 262, 31),
            if held {
                "Windows key down"
            } else {
                "Windows key up"
            },
            16,
            tint,
            false,
        );
        p.label(
            (762, 457, 262, 31),
            "Relative signal   /   Auto scale",
            15,
            DIM,
            false,
        );
        p.label((36,527,1008,37),if self.count<9 {"Release the key while measuring its resting signal…"}else{"Press slowly. The graph shows change from rest in sensor counts. Amber marks Windows key-down."},16,DIM,false);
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
        for i in 0..100 {
            let value = (i as f32 * 0.095).sin().max(0.) * 780.;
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
