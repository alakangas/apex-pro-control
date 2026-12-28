# RGB timing on the original Apex Pro

The 2019 full-size keyboard (1038:1610, firmware 4.16.8) has several independent clocks. [DPQP’s original review](https://dpqp.jp/archive/steelseries-apex-pro) lists 1,000 Hz for keyboard polling. That figure describes input. The following measurements concern output.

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
