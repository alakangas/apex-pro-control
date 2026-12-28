# How travel is estimated

The Apex Pro 2019 Sensitivity screen shows a configured value. Its moving bar changes scale with the setting. The live USB sample is a filtered Hall reading in sensor counts. The app estimates a position on the sensitivity scale using two references for each switch.

1. With the key released, capture the median of nine readings. Restart acquisition if the central seven span more than 48 counts.
2. Hold the key at a comfortable full press and click **Save full press**. The last nine sensor readings must span at most 48 counts and be at least 512 counts above rest. This works independently of Windows key events, including for the keyboard’s function modifier. These are app stability checks. A steady partial press could still be accepted, so always press all the way down.
3. Divide the change from rest by the difference between the two medians. Clamp to 0–1 and multiply by 217, the largest activation code. Interpolate between adjacent high codes in the [full-size sensitivity table](../src/actuation.rs). The release codes control hysteresis and are excluded.

The app assigns zero to rest and chooses the largest label at each shared activation code. Code 6 covers 0.1 and 0.2 mm. Code 217 covers 3.8 to 4.0 mm. This convention maps the full press to 4.0 mm. The firmware uses its own adaptive reference and a different internal scale. The displayed tenth of a millimetre expresses an estimate. Physical accuracy has not been measured. Do not use this estimate to infer the exact point where Windows will register a key.

## Calibration and aftertouch

The app saves only the two reference values and identification and integrity fields per switch under `%LOCALAPPDATA%\Apex Pro Control\Calibration`. Identity includes the device path, serial if supplied, model and firmware. A USB port change may require fresh calibration. If the device lacks a unique serial, check references after replacing the board on the same port.

On startup the monitor compares the new rest median with the saved rest for that switch. A difference over 48 counts disables the estimate. A smaller difference uses the fresh rest and the original absolute full-press reading. Recheck with the keyboard released before replacing a stale calibration. Update full press explicitly replaces the selected reference. No calibration is written to the device.

The travel estimate saturates at the saved full press. Aftertouch shows the positive difference between the current filtered reading and the saved bottom. A 16-count visual threshold reduces flicker near the reference. The graph shows 100 samples above rest and a line at the saved full press. Readings outside 337–3959 suppress the estimate. Differences between keys or with additional pressure alone cannot establish wear, displacement beyond the stop or applied force.

## Sampling

Each complete sweep reads five groups in sequence. The groups have no echoed bank ID. The app issues one request at a time, checks for unexpected queued input and stops on framing or transport errors. The values in a sweep are close in time but not simultaneous. The monitor targets at most 20 sweeps per second. One 4.16.8 board returned 100 sweeps in about 8.1 seconds with all 62 Nordic switches in range. Fast taps can be missed. Windows key events are displayed separately and are not time-synchronised to the Hall samples.

Only the foreground monitor reads these values. Closing it clears live samples. The app stores no key history. Physical accuracy of the curve and the interpretation of excess signal remain unverified.
