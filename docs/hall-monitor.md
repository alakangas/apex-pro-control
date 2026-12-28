# How travel is estimated

The Apex Pro 2019 Sensitivity screen shows a configured value. Its moving bar changes scale with the setting. The live USB sample is a filtered Hall reading in sensor counts. The app estimates a position on the sensitivity scale using two references for the selected switch.

1. With the key released, capture the median of nine readings. Restart acquisition if the central seven span more than 48 counts.
2. Hold the key against the bottom stop and click **Set full press**. The last nine readings must all coincide with a Windows key-down state, span at most 48 counts and be at least 512 counts above rest. These are app stability checks. A steady partial press could still be accepted, so always press all the way down.
3. Divide the change from rest by the difference between the two medians. Clamp to 0–1 and multiply by 217, the largest activation code. Interpolate between adjacent high codes in the [full-size sensitivity table](../src/actuation.rs). The release codes control hysteresis and are excluded.

The app assigns zero to rest and chooses the largest label at each shared activation code. Code 6 covers 0.1 and 0.2 mm. Code 217 covers 3.8 to 4.0 mm. This convention maps the full press to 4.0 mm. The firmware uses its own adaptive reference and a different internal scale. The displayed tenth of a millimetre expresses an estimate. Physical accuracy has not been measured. Do not use this estimate to infer the exact point where Windows will register a key.

The graph retains 100 samples at about 20 Hz. Filtered readings outside 337–3959 suppress the estimate. The app keeps references in memory for one session and never writes calibration to the keyboard. The A switch was tested for signal response. The curve and reference checks were tested with synthetic inputs.
