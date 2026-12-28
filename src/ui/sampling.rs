use super::*;

// Lighting controller 4.16.8 calculates colours on every 30th millisecond.
// Its clock phase relative to the application is unknown.
pub(super) const TICK: u64 = 30;
const LEFT: i32 = 1075;
const WIDTH: i32 = 250;

#[derive(Default, Clone, Copy)]
pub(super) struct Sampling {
    pub hardware: bool,
    pub offset: u64,
}

impl Sampling {
    pub fn sample(self, time: u64) -> Option<u64> {
        if !self.hardware {
            return Some(time);
        }
        let elapsed = time.checked_sub(self.offset)?;
        Some(time - elapsed % TICK)
    }
    // First cycle of a test press at time zero. Moving the sample offset
    // sweeps all possible alignments without requiring a physical press.
    pub fn markers(self, a: &scene::Scene) -> impl Iterator<Item = f32> {
        let first = (self.offset + TICK - a.delay_ms as u64 % TICK) % TICK;
        (first..a.duration_ms as u64)
            .step_by(TICK as usize)
            .map(|ms| ms as f32 / a.duration_ms as f32)
    }
    pub fn step(self) -> u64 {
        if self.hardware { TICK } else { 10 }
    }
    pub fn slide(&mut self, x: i32) {
        self.offset =
            (((x - LEFT).clamp(0, WIDTH) as u64) * (TICK - 1) + WIDTH as u64 / 2) / WIDTH as u64;
    }
    pub fn render(
        self,
        design: &studio::Studio,
        time: u64,
        library: &scene::Library,
        events: &scene::Events,
    ) -> Colors {
        let Some(at) = self.sample(time) else {
            return design.render(0, library, &scene::Events::default());
        };
        // A key received after the last sample must not wake idle lighting early.
        if self.hardware && events.last > at {
            let mut past = events.clone();
            past.hits.retain(|e| e.at <= at);
            past.last = past.hits.last().map_or(0, |e| e.at);
            return design.render(at, library, &past);
        }
        design.render(at, library, events)
    }
}
impl App {
    pub(super) fn sampling_controls(&mut self, p: &Paint) {
        let enabled = self.sampling.hardware;
        p.label((803, 14, 70, 40), "Preview", 15, DIM, false);
        self.button(
            p,
            (875, 17, 89, 34),
            "Smooth",
            Action::Sampling(false),
            !enabled,
        );
        self.button(
            p,
            (969, 17, 113, 34),
            "Hardware",
            Action::Sampling(true),
            enabled,
        );
        if !enabled {
            return;
        }
        p.label(
            (1064, 848, 176, 26),
            "30 ms sampling offset",
            14,
            DIM,
            false,
        );
        p.label(
            (1240, 848, 96, 26),
            &format!("+{} ms", self.sampling.offset),
            14,
            MINT,
            true,
        );
        let x = LEFT + (self.sampling.offset * WIDTH as u64 / (TICK - 1)) as i32;
        p.fill((LEFT, 883, WIDTH, 4), 0x404251, 4);
        if x > LEFT {
            p.fill((LEFT, 883, x - LEFT, 4), MINT, 4);
        }
        p.fill((x - 7, 878, 14, 14), MINT, 14);
        self.controls.push(((1064, 874, 272, 25), Action::Level(3)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_markers_respect_delay_and_exclude_end() {
        let mut a = scene::Scene {
            duration_ms: 75,
            delay_ms: 12,
            ..scene::DEFAULT
        };
        let m = Sampling {
            hardware: true,
            offset: 14,
        };
        assert_eq!(
            m.markers(&a).collect::<Vec<_>>(),
            [2. / 75., 32. / 75., 62. / 75.]
        );
        a.duration_ms = 62;
        assert_eq!(m.markers(&a).count(), 2);
        a.duration_ms = 10;
        a.delay_ms = 15;
        assert_eq!(m.markers(&a).count(), 0);
    }
    #[test]
    fn short_pulse_depends_on_clock_alignment() {
        let mut d = studio::Studio::default();
        d.layer_mut(0).paint.fill(0);
        let a = d.slot_mut(0);
        a.kind = 1;
        a.tint = 0xffffff;
        a.duration_ms = 10;
        let mut events = scene::Events::default();
        events.hit(0, 4);
        let lib = scene::Library::default();
        let mut seen = 0;
        for offset in 0..TICK {
            let mode = Sampling {
                hardware: true,
                offset,
            };
            if mode.render(&d, 29, &lib, &events)[4] != 0 {
                seen += 1;
            }
            assert_eq!(mode.render(&d, offset + 30, &lib, &events)[4], 0);
            assert_eq!(mode.sample(29), Some(offset));
        }
        assert_eq!(seen, 10);
        assert_eq!(Sampling::default().render(&d, 29, &lib, &events)[4], 0);
    }
    #[test]
    fn changing_preview_leaves_output_design_and_history_alone() {
        APP.with_borrow_mut(|s| {
            s.studio.layer_mut(0).effect = 1;
            s.elapsed = 253;
            let stored = s.studio.clone();
            let original = s.preview_frame();
            s.action(null_mut(), Action::Sampling(true));
            s.sampling.slide(LEFT + WIDTH);
            assert_eq!(s.sampling.offset, 29);
            assert_eq!(s.sampling.sample(253), Some(239));
            assert_eq!(s.preview_frame(), s.studio.at(239));
            assert_eq!(s.frame(&s.studio), original);
            assert_eq!(s.studio, stored);
            assert!(s.undo.is_empty() && s.job.is_none());
            s.action(null_mut(), Action::StepTime);
            assert_eq!(s.sampling.sample(s.time()), Some(269));
            s.action(null_mut(), Action::Sampling(false));
            assert_eq!(s.preview_frame(), s.studio.at(283));
        });
    }
}
