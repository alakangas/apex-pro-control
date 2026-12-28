# RGB timing on the original Apex Pro

The 2019 full-size keyboard (1038:1610, firmware 4.16.8) has several independent clocks. [DPQP’s original review](https://dpqp.jp/archive/steelseries-apex-pro) lists 1,000 Hz for keyboard polling. That figure describes input. The following measurements concern output.

## Firmware timing

The firmware analysis for this model indicates that direct RGB and onboard effects share a nominal **30 ms** colour calculation interval, about **33.3 changes per second**. Direct reports update the current zone values. There is no queue preserving every intermediate frame. The next calculation can therefore use a newer colour before the previous one ever reaches the LEDs.

This is separate from the repeated electrical scan of already calculated LED values. At the assumed 72 MHz timer clock, the nominal complete scan is about 180 Hz and the PWM carrier about 17.58 kHz. These are configuration-derived estimates. USB timings below were measured independently. The LED output has not been measured optically.

| Host effect duration | Nominal opportunities to display it | Practical use |
|---:|---:|---|
| 10 ms | 0–1 | May disappear entirely |
| 30 ms | About 1 | A brief flash with little margin for jitter |
| 75 ms | 2–3 | A short pulse |
| 120 ms | About 4 | A short fade |
| 300 ms | About 10 | More detail in the fade curve |

Counts assume regular timing. The relative phase of the key press, USB transfers and firmware computation varies. A fast initial decay can leave very little brightness by the first displayed sample. Choose a longer duration or hold brightness longer if a reaction looks too faint. The app deliberately keeps timing in milliseconds so repeated events and animated colours can be phased between update boundaries.

### Onboard effects

The firmware batches pending key events at intervals of at least about 10 ms, with up to 13 key events in a batch. It then transports them to the lighting controller. The controller calculates colours at eligible 30 ms ticks and scans 17 rows with seven internal RGB positions each. Internal positions include more than the 105 host lighting zones. Acquisition, filtering, batching, communication, rendering and row scanning all contribute to latency. Their nominal intervals do not establish an end-to-end bound.

An onboard graphic encodes a 16-bit duration D, with nonzero values 1–65,535 in nominal milliseconds. For a repeating phase, the firmware uses K = floor(65536 / D), giving a nominal unwrapped cycle of 65536 / K milliseconds. D = 0 sets K to zero. This quantization is separate from the 30 ms rendering interval.

| Encoded duration | Phase increment K | Nominal cycle before sampling |
|---:|---:|---:|
| 330 ms | 198 | 330.99 ms |
| 1,000 ms | 65 | 1,008.25 ms |
| 3,000 ms | 21 | 3,120.76 ms |
| 30,000 ms | 2 | 32,768 ms |
| 65,535 ms | 1 | 65,536 ms |

These figures apply to the phase calculation. Finite effects and spatial travel have their own completion rules. At D = 1 the phase wraps a full turn every tick, so the sampled phase can appear stationary. A stored zero repetition count permits ongoing playback. Current GG editor limits and the shortest optically visible pulse are unverified. Custom application reactions stay in host designs. No onboard lighting save or firmware modification was performed.

### Where reports can be lost

A direct colour report replaces the latest stored value for each addressed zone. An internal transfer path has roughly 2 ms minimum send spacing. Host call completion does not certify internal delivery, an atomic display swap or an update to every physical row. The firmware analysis establishes no command for increasing the colour calculation rate. Confirming visible pulse width and latency would require a light sensor and a synchronized event trace.

## Direct RGB transport

Measured on one keyboard connected directly to a motherboard USB port on Windows. The test sends full 643-byte HID feature reports with one low bit of the A key changing, holds other LEDs at dim blue, and requests onboard lighting at exit. No onboard lighting records are written. Times are host-side synchronous HID completions. A successful call cannot establish when or whether the LEDs displayed that report.

| Requested reports/s | Reports completed | Window | Median HID call | p99 HID call | Largest gap | Missed deadlines |
|---:|---:|---:|---:|---:|---:|---:|
| 60 | 120 | 1.9845 s | 1.093 ms | 1.174 ms | 17.267 ms | 0 |
| 120 | 240 | 1.9929 s | 1.083 ms | 1.183 ms | 8.796 ms | 0 |
| 240 | 480 | 1.9973 s | 1.077 ms | 1.195 ms | 4.931 ms | 0 |
| 500 | 1,000 | 1.9995 s | 1.064 ms | 1.192 ms | 3.564 ms | 8 |
| 1,000 | 1,887 | 2.0004 s | 1.064 ms | 1.185 ms | 1.236 ms | 1,887 |
| Unpaced | 512 | 0.5435 s | 1.067 ms | 1.186 ms | 1.244 ms | n/a |

The first scheduled send starts at time zero. A deadline is missed when completion passes the next scheduled start. The unpaced burst reached about 942 reports/s. A separate run reached 948. These are short trials with a single outstanding request. Rates vary with scheduling, drivers, other USB traffic and the connection path. The fastest trial with no missed deadlines was 240 reports/s. The exact sustained ceiling remains unknown.

The same test ran a one-second fade on A through the app’s actual mirror scheduler and HID sink. It completed 121 reports including the endpoints, with median spacing 8.385 ms and maximum spacing 8.787 ms. A periodic competing-controller check previously ran synchronously and coincided with gaps of up to 24.34 ms at 120 reports/s. Moving the check off the playback thread reduced the largest gap to 8.84 ms in the first repeat.

Run `cargo test --locked physical_rgb_cadence -- --ignored --nocapture` with the app and other lighting controllers closed to reproduce the physical test. For a simulated 1 ms transport, use `cargo test --locked mirror_cadence -- --ignored --nocapture`.

## Timing controls

Apex Pro Control runs custom reactions on the host. A delay precedes the first repeat. Each repeat gets the full duration and starts at peak intensity. The curve changes intensity independently of colour interpolation and wave position. At time fraction t, linear intensity is 1 − t. The fast curve uses 1 − log(1 + kt) / log(1 + k). The slow curve uses log(1 + k(1 − t)) / log(1 + k). The slider sets k to 99 times the squared fraction of travel from centre. Legacy line and ripple envelopes retain 1 − t² until adjusted.

The editor accepts 10–3,000 ms durations and 0–3,000 ms delays in 1 ms steps. The 10 ms floor is an application choice. The timeline and USB output sample the same design at different rates. The USB worker aims for 8.33 ms spacing during reactions and skips unchanged colours. A very short effect may miss a firmware update entirely. Neither a 1 ms control step nor an accepted transfer proves a 1 ms visible change.

## Hardware preview

Choose **Hardware** at the top of Lighting. The main layout samples the current host design at 30 ms intervals. The offset slider moves the first sample between 0 and 29 ms. At time t, the layout shows the last sample at or before t. Until the first sample, the initial colours are shown without key events. A frame step advances the timeline 30 ms. The displayed time is the sampled time. Smooth mode evaluates the current timeline position directly.

To see why a short flash may disappear, choose **Reaction → Fade**, 10 ms duration, zero delay and one repeat. In Hardware mode the dots on the fade graph represent the first repeat of a hypothetical key press at time zero. Offsets 0–9 ms capture a sample. Offsets 10–29 ms miss it. Real presses can occur at any point in this cycle. The chart describes timing opportunities regardless of key assignments, other layers or brightness.

This is a timing estimate. The device does not report its clock phase. The preview does not model USB delays, missed firmware ticks, per-row scanning, PWM or physical light diffusion. The setting is local to this session. It does not change the design, gallery recipes, firmware or running animation stream. When paused, mirroring uses the displayed still. Leave mirroring off for a completely local comparison.
