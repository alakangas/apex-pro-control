# Apex Pro Control

A portable Windows 11 configurator for the **SteelSeries Apex Pro 2019 full-size keyboard** (USB 1038:1610). Native Rust and Win32. Nordic ISO layout. No installer, background service, account, network access or automatic startup.

![Colour and motion with three independently editable layers](docs/motion.png)

## Lighting studio

Scroll over the keyboard or use **− / +** to tilt from 0° to 55°. Click the angle to reset to 40°. **Full colour** fills the key tops. **Black caps** restores the translucent skirt and lit legends. Both views use the same positions and selection. These session controls leave the saved design and keyboard output unchanged. [Full-colour example](docs/full-colour.png) · [Dimensions and approximations](docs/sources.md#physical-keyboard-preview)

For a cool white wash with cyan and lilac edges, select **All → Presets → Frost**. [Frost preview](docs/frost.png)

Select keys by clicking or dragging. Hold Ctrl to toggle a region. **Select same** expands a single colour to matching keys. Right-click a key to sample its displayed colour. Hover over a swatch or preset to try it, then click to paint. **Fill selection** reuses the current brush. Choose either colour in a linear or radial gradient to edit that stop.

Click **+ Layer** to add a layer above the selected row. Drag a row to reorder, press **F2** to rename, or use the tools under the stack to move, duplicate or remove it. Scroll over the list for more layers. The eye controls visibility. **Solo** isolates a layer and **Select keys** recalls its coverage. Erase exposes lower layers. Painting black with Normal blending at full opacity turns the LEDs off.

**Save design** stores layers, timing and OLED pixels in version 8. Preview 11 opens versions 1–8 and places older paint layers below scene layers. Save a separate copy to keep a design usable with earlier builds. The editor supports up to 1,024 layers within an 8 MiB file limit. Large animated stacks may run more slowly.

**Custom colour** previews changes directly on the layout. Drag the hue strip and colour square, adjust RGB, or paste a hex value such as #FF646E. Enter accepts and Esc cancels. [Colour picker](docs/colour.png)

**Motion** sits beside Colour. Choose a breathing effect, sweep or ripple, then set the cycle and direction. Layer opacity affects only that layer. Keyboard brightness scales the final frame. Play, pause, restart, drag the timeline or step forward by 0.1 seconds.

**Mirror keyboard** sends the displayed colours to the device, including temporary colour changes, gallery auditions and Solo. Close other lighting controllers first. Pausing freezes the timeline while edits still reach the keyboard. Output targets 20 frames per second and skips unchanged frames. Turn mirroring off before opening another design. Switching it off, leaving Lighting or closing the app requests a return to onboard RGB. The **•••** menu also offers a one-time still and onboard restore. Reconnect USB if interrupted.

**Ctrl+S** saves, **Ctrl+O** opens and **Ctrl+Z** undoes. **Ctrl+Y** redoes display edits. **Ctrl+A** selects all lighting keys.

## Scenes & reactions

![Reactive lighting controls](docs/reactive.png)

Open **Lighting → Scenes & reactions**. Choose a Base, then select **Reactive → Ripple** and press a key. Click the layout to try a simulated event.

In this view **+ Layer** adds a scene on the selected keys. Try the Three-Zones example from the release. Press WASD to send ripples across the base while the numpad runs independently.

Use **Blend** to cycle Normal, Add, Screen, Multiply, Lighten, Darken and Difference. Blending affects paint, Base and Idle within their masks. Reactions have their own blend control. Solo previews the selected layer on black in Normal mode. Saving always includes the full stack.

![Effect layers with independent animations](docs/layers.png)

**Triggers** chooses which keys start a reaction and whether it happens on press, release or both. **Reactive** chooses which LEDs light up. For example, select WASD in Triggers and use all keys in Reactive. [Trigger controls](docs/triggers.png)

Click the scene name in Base or Idle to browse nine animated thumbnails per page. Hover over one to preview it across the layout. Click to choose it or press Esc to cancel. Leave mirroring off to audition privately.

![Animated scene gallery](docs/gallery.png)

Imported scenes with editable tracks show **Edit tracks**. Switch between foreground, mask and background tracks, adjust timing, drag stops along the gradient and edit colours or mask values. Changes stay in your design. [Track editor](docs/tracks.png)

- **Base** combines a spatial recipe with the painted design. Use Painted layers to return to the manual layout. In Colour & motion, **Use paint** also clears the selected Base. Add a transparent layer above a scene to keep both.
- **Reactive** offers per-key Fade, row Line, radial Ripple and whole-area Flash. Set colour, duration, repetitions, travel range and strength. Flash can affect many keys at once. Open **Colour & motion** to blend a solid, two-colour fade or five-stop gradient using Normal, Add or Screen. Set wave width and choose a single row, a column, or a full sweep in either axis. [Reaction controls](docs/dynamics.png)
- **Idle** switches after a configurable wait. Preview idle forces that state until a press. The timer tracks keyboard activity observed during playback.
- **Gradient** edits a custom Base. Choose a shape, choose one of five swatches and use Colour. Drag the three inner stops along the ramp. Across, Down, Radial, Slant, Spin and Mirror use the same ramp. When reactions use Gradient, dragging or recolouring a stop preserves the current base. Pick a shape to set the base to the custom gradient. Select one key as the origin. Opacity, speed, scale and reverse are shared by Base and Idle. [Gradient controls](docs/gradient.png)

Each of Base, Reactive and Idle has its own affected keys. Select keys above, then press **Use selected keys** in the appropriate panel. The reaction mask limits which LEDs respond. A trigger outside that set can still launch a wave.

By default, reactions use Windows key events in the focused window. For games, click **Focused window only** to opt into **Apex in background**, then enable mirroring and play. Windows Raw Input supplies keyboard events during that session. The app checks for USB 1038:1610 before mapping a position. It keeps short-lived effect events in memory without translating them to text or saving them. Switch mirroring off to unregister. Leaving Lighting clears the opt-in. The activity heatmap represents presses. The lighting engine uses digital events.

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
