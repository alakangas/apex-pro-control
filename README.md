# Apex Pro Control

A portable Windows 11 configurator for the **SteelSeries Apex Pro 2019 full-size keyboard** (USB 1038:1610). Native Rust and Win32. Nordic ISO layout. No installer, background service, account, network access or automatic startup.

![Colour and motion with three independently editable layers](docs/motion.png)

## Lighting studio

Scroll over the keyboard or use **− / +** to tilt from 0° to 55°. Click the angle to reset to 40°. **Full colour** fills the key tops. **Black caps** restores the translucent skirt and lit legends. Both views use the same positions and selection. These session controls leave the saved design and keyboard output unchanged. [Full-colour example](docs/full-colour.png) · [Dimensions and approximations](docs/sources.md#physical-keyboard-preview)

Select keys by clicking or dragging. Hold Ctrl to toggle a region. **Select same** expands a single colour to matching keys. Right-click a key to sample its displayed colour. **Solid**, **Linear** and **Radial** immediately paint the selection. Click the active style again to reuse the current brush on another selection. A single Ctrl+Z reverses a whole drag. **Mirror keyboard** controls whether the preview also goes to the hardware.

* **Solid** uses a single colour. Click **Edit #…** or the large colour sample for the picker. Choose a pure hue, white or black from the dots, drag across the spectrum or sample a named palette strip. Use Saturation and Brightness to refine the colour. The top brightness slider affects the entire keyboard.
* **Linear** moves from the first stop to the last along the arrow. Drag the dial or angle slider. Scroll by one degree or hold Shift to scroll by ten. Zero points right and 90° points down.
* **Radial** starts at the centre and changes with distance. **Offset** moves the centre in the direction of the arrow. A centred circle looks the same at every angle. [Radial controls](docs/radial.png)

The eight named strips work in all three styles. With a gradient, click a strip to load all seven colours while retaining the shape and angle. For a cool white wash with cyan and lilac edges, select **All**, choose **Linear** and click **Frost**. [Frost preview](docs/frost.png)

Click **+ Layer** to add a layer above the selected row. Drag a row to reorder, press **F2** to rename, or use the tools under the stack to move, duplicate or remove it. Scroll over the list for more layers. The eye controls visibility. **Solo** isolates a layer and **Select keys** recalls its coverage. Erase exposes lower layers. Painting black with Normal blending at full opacity turns the LEDs off.

**Save design** remembers each layer’s last applied brush, colours, timing and OLED pixels. Preview 15 reads versions 1–11. The new brushes use version 11 (APC1610vB). Files without these brushes retain the version 8–10 encodings. Save a separate copy for older builds. The editor supports up to 1,024 layers within an 8 MiB file limit. Large animated stacks may run more slowly.

**Edit #…** previews changes directly on the layout. Drag the hue strip and colour square, adjust RGB, or paste a hex value such as #FF646E. Drag across any of the eight preset strips to sample a colour. The same dialog edits gradient stops, reactions and animation tracks. Enter accepts and Esc cancels. [Colour picker](docs/colour.png)

**Motion** sits beside Colour. Choose a breathing effect, sweep or ripple, then set the cycle and direction. Layer opacity affects only that layer. Keyboard brightness scales the final frame. Play, pause, restart, drag the timeline or step forward by 10 ms.

**Preview → Hardware** shows the layout at the last estimated 30 ms firmware update. Pause and use **+30 ms** to step one update. Drag or scroll the offset below Mirror keyboard to try different alignments. Dots on the reaction graph show the first cycle of an example press at time zero. **Smooth** returns to continuous animation time and 10 ms stepping. [How to test a missed flash](docs/rgb-timing.md#hardware-preview)

**Mirror keyboard** sends the displayed colours to the device, including temporary colour changes, gallery auditions and Solo. Close other lighting controllers first. Pausing freezes the timeline while edits still reach the keyboard. USB playback samples active reactions at a target of 120 updates per second and skips unchanged frames. The firmware may display fewer updates. [Timing measurements](docs/rgb-timing.md) Turn mirroring off before opening another design. Switching it off, leaving Lighting or closing the app requests a return to onboard RGB. The **•••** menu also offers a one-time still and onboard restore. Reconnect USB if interrupted.

**Ctrl+S** saves, **Ctrl+O** opens and **Ctrl+Z** undoes. **Ctrl+Y** redoes display edits. **Ctrl+A** selects all lighting keys.

## Layer lighting

Select a layer on the right. **Colour** paints its selected keys. **Motion** changes layer brightness over time. **Reaction** responds to key events. A painted gradient has 2–64 stops independent of reaction colours. Click a stop to edit it or drag an inner stop to move it. The controls beside the ramp insert a stop in the widest gap, remove the selected stop or reverse the ramp.

**Browse presets → Custom gradient** opens the earlier five-stop animated fill. It shares its ramp with gradient reactions. Choose Across, Down, Radial, Slant, Spin or Mirror. Select one key and click **Origin from selection** to centre the effect there. Speed, scale, opacity and direction control the animation and idle artwork independently of the layer’s brightness pulse. [Gradient controls](docs/gradient.png)

**Browse presets** opens the [gallery](docs/gallery.png). Hover to audition, choose one to replace this layer’s fill or press Esc to cancel. Imported colour presets open as editable copies. The activity preset uses digital presses. Choose **New composition** on a painted layer to start from scratch. [Editor specification and roadmap](docs/rgb-editor.md)

![Nightfall with separate colour, mask and background parts](docs/tracks.png)

**Edit parts** opens a composition. Choose a part from the numbered menu. **+ Part** adds, duplicates, reorders or removes parts. Copy a part and paste just its layout, timing or gradient into another one. **Layer settings** returns to the layer’s reactions, pulse and global speed controls.

* Drag a stop and choose **Edit colour**. **Gradient tools** includes duplicate, reverse, distribute and solid. Hover over the eight small palettes beside the transport to audition a replacement. Blend controls interpolation between stops.
* Set **Period** to the time for one cycle. **Wavelength → Cycle together** changes every key in sync. **Phase** shifts the starting colour. Scroll to fine-tune or use the menu to enter exact values.
* Choose **Draw path**, click or drag through keys in order and choose **Use path**. The first key is purple. Undo restores the previous map. **Key map** also offers radial, mirrored and serpentine layouts and exact per-key distances. [Path example](docs/path.png)
* Add a mask for animated opacity and brightness. Add a background to reveal another moving gradient through that mask. See [composition details and compatibility](docs/scenes.md).

Use **Blend** to cycle Normal, Add, Screen, Multiply, Lighten, Darken and Difference. Solo previews the selected layer on black in Normal mode. Saving always includes the full stack.

## Reactions

![Reaction controls](docs/reactive.png)

For a ripple that starts on WASD and travels over the whole board, select **WASD** above the keyboard. Choose **Reaction → Ripple**, **Start on → Press**, **From keys → Use selected keys** and **Light up → Use all keys**. Click **Test** to simulate the event or press a trigger key while playing. You can also start a reaction on release or both edges. [Key assignments](docs/triggers.png)

Fade affects the pressed key, Line sweeps along an axis, Ripple spreads outwards and Flash lights the assigned area. Choose solid, two colours or a gradient, then set the blend, duration, repetitions and strength. Line and Ripple also have range and width. A gradient reaction shares five stops with the animated gradient. Static paint and composition parts have their own colours. [Reaction settings](docs/dynamics.png)

**Duration** runs from 10 to 3,000 ms per repeat. **Delay** runs from 0 to 3,000 ms before the first repeat. Use a dropdown for common times, scroll over either field for 1 ms steps or hold Shift while scrolling for 10 ms. Drag **Fade curve** left for a fast initial drop, centre for linear decay or right for a longer hold. The graph shows remaining intensity. The wheel adjusts it by one point. Wave speed and gradient progression still follow elapsed time. Try 120 ms for a short visible fade. Very short effects can fall between firmware updates.

## Keyboard idle

During playback, **Keyboard idle** measures time since the last observed key activity. Pick **Dim to 20%**, **Dim to 50%** or **Lights off** and choose the delay. **Shared timer** keeps normal brightness and lets individual layers switch to their own idle animations. **Layer idle fill** chooses the animation and its affected keys. **Test** forces idle, and **Wake** or a key press restores normal lighting. Choose **Use layer timers** to use separate delays as in older designs. Pausing the timeline pauses the timer.

By default, reactions and idle timing use Windows key events in the focused window. For games, click **Focused window only** to opt into **Apex in background**, then enable mirroring and play. Windows Raw Input supplies keyboard events during that session. The app checks for USB 1038:1610 before mapping a position. It keeps short-lived effect events in memory without translating them to text or saving them. Switch mirroring off to unregister. Leaving Lighting clears the opt-in. The activity heatmap represents presses. The lighting engine uses digital events.

The public build includes original scenes. [Private scene libraries and compatibility](docs/scenes.md) explains the optional offline importer and reference tests.

## Live key test

In Actuation choose **Test keys**. Held positions light up in amber. A two-second timeline shows the three most recent or held switches and their hold times in milliseconds. Esc, switching tabs or leaving the window ends the test. This uses focused Windows key events from any keyboard, without a global hook or saved history. OS shortcuts, remaps, AltGr and the SteelSeries key can affect which events Windows delivers. Distances are cached or staged values.  [Example with two simulated presses](docs/key-test.png)

### Live Hall monitor

Close GG and other controllers. Open **Actuation → Monitor all keys**. Leave the keys released while the app checks rest. The layout shows 62 Hall switches together. Click any switch to inspect its signal and recent history.

To calibrate a key, hold it at a comfortable full press for about a second and click **Save full press** while holding it. Repeat for each key you want in millimetres. No extra pressure is necessary. **Reset** clears only the selected switch’s local reference.

- Teal numbers show estimated travel on a nominal 4.0 mm scale. Uncalibrated switches show the change in sensor counts. A dot means little or no change.
- Amber outlines show Windows key-down. The white mark on the detail bar is the draft or snapshot target when available.
- **Aftertouch** shows counts beyond your saved full press. Pink highlights excess above 16 counts. This signal is not a force measurement or MIDI output.

Esc, a tab change, focus loss or 60 seconds ends the test and discards live history. The app keeps saved references on this PC. [Sampling, calibration and limitations](docs/hall-monitor.md)

![Live Hall monitor with simulated data](docs/hall.png)

## Linked profiles

With GG and Prism closed, choose **Profiles → Read all slots**. Use **Link GG snapshot** once per slot with a [matching export](docs/actuation.md). On subsequent reads, **Edit actuation** appears for matching slots. The app displays stored mode and global label separately from cached distances. Only matching per-key slots support experimental temporary preview. Global-mode slots and standalone snapshots support local edits only. Select the corresponding config on the keyboard first. Keep the private Profiles folder beside the executable when upgrading.

## Current source

- In **Actuation**, select one or several keys, set a target in 0.1 mm steps and click **Set selected keys**. Ctrl-click adds keys. Use the arrow keys to fine-tune the target. Save and reopen a sparse local `.apexkeys` draft. Unassigned keys stay untouched. [Experimental temporary preview](docs/actuation.md) requires a matching linked per-key slot and explicit confirmation.
- Detect the keyboard and check for common conflicting controllers.
- Design per-key RGB lighting. Select a key, Ctrl-click for multiple keys, or choose All, WASD, Arrows or Pad. Pick a colour or turn those keys off. Ctrl+Z undoes up to 32 preview edits across both displays.
- Draw a monochrome OLED image or import a BMP. For best results use a 128 × 40 bitmap. Drag from an unlit pixel to draw or a lit one to erase.
- Save and reopen both displays in one local `.apexdesign` file. Loading changes only the preview.
- Read all five onboard slots on firmware 4.16.8 with GG closed. The [read-only inspector](docs/profile-reads.md) verifies two complete reads and the settings checksum, then shows profile names and sensitivity modes. Read keyboard and LED controller firmware on demand with GG closed.

**Hardware limits** — The initial Aurora layout is a local design. Applying replaces the complete lighting frame. Exit GG, Prism and other controllers before sending a frame. The app does not read existing colours or write lighting to onboard storage. Use **Restore onboard RGB** to release RGB control, or reconnect USB. The OLED and RGB buttons report USB submission only. Physical output needs confirmation on each layout.

If lighting pulses or Hall readings oscillate, try a direct motherboard USB port. This resolved both symptoms on one board after reproducing the pulse in GG Prism. The exact cause remains unconfirmed. Temporary primary actuation is experimental and cannot read back live switch distances. Left Windows edits are blocked. No persistent profile or binding writes are included. Keep a working copy of GG for features you still need. Newer models and TKL variants are excluded.

## Run or build

Use the unsigned x64 executable from [Releases](https://github.com/alakangas/apex-pro-control/releases) or a [Windows build](https://github.com/alakangas/apex-pro-control/actions/workflows/windows.yml) or build with stable Rust MSVC and the Visual Studio C++ build tools.

```powershell
cargo test --locked --all-targets
cargo build --release --locked
.\target\release\apex-pro-control.exe
```

The optional `--detect` argument exits with 0 for one matching board and 1 otherwise. Without hardware the editor still works offline. Closing the window ends the application. Delete the executable and any saved designs to remove it.

[Product specification](docs/spec.md) · [Roadmap](docs/plan.md) · [Protocol reference](docs/keyboard-protocol.md) · [Nordic key table](docs/nordic-iso.csv) · [Sources](docs/sources.md)

Independent MIT-licensed project. No affiliation with SteelSeries.
