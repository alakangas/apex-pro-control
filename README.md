# Apex Pro Control

A portable Windows 11 configurator for the **SteelSeries Apex Pro 2019 full-size keyboard** (USB 1038:1610). Native Rust and Win32. Nordic ISO layout. No installer, background service, account, network access or automatic startup.

![Lighting studio with Aurora selected](docs/lighting.png)

## Lighting studio

Select keys by clicking or dragging. Hold Ctrl to toggle a region. **Select same** expands a single colour to matching keys. Right-click a key to sample its displayed colour. Hover over a swatch or preset to try it locally, then click to paint. **Fill selection** reuses the current brush. Choose either colour in a linear or radial gradient to edit that stop.

Paint Base, Accent and Top independently. The eye hides a layer. Erase reveals lower layers and black turns the selected LEDs off at full opacity. Layer opacity changes the blend. Overall brightness scales the final RGB frame. Save design stores the painted layers, timing and OLED pixels together. Version 1 designs open as a base layer. Older applications cannot read version 2 designs.

**Motion effects** animates a layer with a 1–16 second cycle. Try breathing, horizontal or vertical sweeps and radial ripples. Preview, pause or step by 0.1 seconds locally. **Apply one frame** sends a still. **Play on keyboard** starts a temporary session targeting 20 frames per second. During playback committed colour edits go live. Stop playback before opening files or making other device changes. Stopping, leaving Lighting or closing the app requests a return to onboard RGB. Reconnect USB if interrupted. [Motion controls](docs/motion.png)

**Ctrl+S** saves, **Ctrl+O** opens and **Ctrl+Z** undoes. **Ctrl+Y** redoes display edits. **Ctrl+A** selects all lighting keys.

## Live key test

In Actuation choose **Test keys**. Held positions light up in amber. Release the key to clear it. Esc, switching tabs or leaving the window ends the test. This uses focused Windows key events from any keyboard, without a hook or recorded history. OS shortcuts, remaps, AltGr and the SteelSeries key can affect which events Windows delivers. Distances are cached or staged values. Continuous analog switch travel is still unverified. [Example with two simulated presses](docs/key-test.png)

## Linked profiles

With GG and Prism closed, choose **Profiles → Read all slots**. Use **Link GG snapshot** once per slot with a [matching export](docs/actuation.md). On subsequent reads, **Edit actuation** appears for matching slots. The app displays cached distances and checks the stored profile again before sending a temporary preview. Select the corresponding config on the keyboard first. Keep the private Profiles folder beside the executable when upgrading.

## Current source

- In **Actuation**, select one or several keys, set a target in 0.1 mm steps and click **Set selected keys**. Ctrl-click adds keys. Use the arrow keys to fine-tune the target. Save and reopen a sparse local `.apexkeys` draft. Unassigned keys stay untouched. [Experimental temporary preview](docs/actuation.md) requires a complete GG snapshot and explicit confirmation.
- Detect the keyboard and check for common conflicting controllers.
- Design per-key RGB lighting. Select a key, Ctrl-click for multiple keys, or choose All, WASD, Arrows or Pad. Pick a colour or turn those keys off. Ctrl+Z undoes up to 32 preview edits across both displays.
- Draw a monochrome OLED image or import a BMP. For best results use a 128 × 40 bitmap. Drag from an unlit pixel to draw or a lit one to erase.
- Save and reopen both displays in one local `.apexdesign` file. Loading changes only the preview.
- Read all five onboard slots on firmware 4.16.8 with GG closed. The [read-only inspector](docs/profile-reads.md) verifies two complete reads, then shows profile names and format versions. Read keyboard and LED controller firmware on demand with GG closed.

**Hardware limits** — The initial Aurora layout is a local design. Applying replaces the complete lighting frame. Exit GG, Prism and other controllers before sending a frame. The app does not read existing colours or write lighting to onboard storage. Use **Restore onboard RGB** to release RGB control, or reconnect USB. The OLED and RGB buttons report USB submission only. Physical output needs confirmation on each layout.

Temporary primary actuation is experimental and cannot read back live switch distances. Left Windows edits are blocked. No persistent profile or binding writes are included. Keep a working copy of GG for features you still need. Newer models and TKL variants are excluded.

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
