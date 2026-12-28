# Product specification · 1

## Scope

One portable x64 executable for Windows 11 and wired USB 1038:1610. Use the standard Windows HID driver and a native dark, DPI-aware interface. The first layout is Nordic ISO with the full navigation cluster, keypad and media controls. Device identity must be explicit. Other generations are unsupported until separately validated.

The primary workflow is to select a profile, select one or many physical keys, edit a setting, preview where supported, then explicitly save and verify. Clearly distinguish local edits, temporary device changes and confirmed storage. Do not show guessed values as device state. Give useful recovery instructions for disconnects, conflicts and unsupported firmware.

## Capabilities and acceptance

* Actuation and profiles come first in research. Read active slot and available slots. Display only calibrated distances on supported switches. Global and selected-key edits must preserve other switches, bindings, lighting, slot names and unknown data. Restore original state and verify after reconnect before advertising persistence.
* Provide separate controls for Rapid Trigger, sensitivity, Rapid Tap pairs, protection and secondary actuation only when verified. Retain the keyboard's own control paths.
* Lighting supports per-key selection, groups, solid colours, off and returning to firmware control. Distinguish frame intensity from hardware brightness. Check Nordic-specific positions. Add stored effects and idle settings when proven.
* OLED supports monochrome 128 × 40 preview and temporary display, then persistent artwork where supported. Preserve menu access. Animations may require an explicit running session.
* Bindings cover primary, secondary, modifier layers and the wheel where available. Back up profiles locally and validate format, device and firmware before import.

## Safety and architecture

Rust stable with a portable data model and report encoders, isolated Windows transport and native presentation. Only open the intended vendor collection. No keyboard hooks, raw typing collection, account, network, telemetry, driver installation, service or startup task. No writes on discovery, launch or reconnect. Block conflicting writers. Use bounded operations, handle stale identity and avoid automatic retries of ambiguous writes. Firmware flashing is out of scope.

Persistent operations require a fresh read, private backup, user intent, precondition check and independent verification. Refuse on mismatch. Never use an experimental command for recovery. Host-rendered effects may later use an opt-in tray session with an explicit quit action. Default exit ends the process.

## Quality gates

Target under 5 MiB release executable and 20 MiB working set at idle, zero processes after exit. Measure on Windows. Test offline, unsupported devices, Nordic key positions, keyboard navigation, high DPI and reconnect. Use synthetic fixtures in CI. Document hardware and firmware coverage per operation. Public builds must disclose limitations and never bundle vendor files.

## Desktop editor milestone

* Keep the standalone Win32 application. Support resize, maximize, DPI changes, keyboard shortcuts, undo and redo. Use the same coordinates for drawing and hit testing.
* Lighting uses three independent paint layers with visibility and opacity. Fill selected regions with solid, linear, radial or spectrum colours using physical key centres. Provide brightness, sampling, drag selection, inversion and direct colour controls. Save editable layers with the OLED image. Import version 1 designs as the base layer. Only Apply lighting sends the composite frame.
* Test keys in the focused Actuation tab using press/release events. Show simultaneous holds and distinguish staged and cached distances from physical measurements. No hooks, input history, background listeners or synthetic depth. Clear on focus loss. Add continuous travel only with a verified device stream and calibration.
* Follow-up milestones cover richer effects and reusable palettes, keyboard-only navigation and accessibility, verified analog telemetry, and separate firmware-backed features. Preserve explicit opt-in for anything requiring an ongoing session.

### Motion and playback

Separate local painting from playback. Each layer has its own effect, period and direction. Provide clock-based preview, pause, step and an explicit temporary USB session using the same renderer. No startup streaming, keyboard interception or background service. During playback, keep only one waiting frame, check for controller conflicts, stop on tab change, and attempt return to onboard lighting before closing. A normal Apply sends one frame. Save layer parameters with the design. Keep press testing foreground-only and separate from any synthetic animation.

## Scenes and live testing

Keep base paint, timed scenes, reactive effects and idle settings separate. Support a versioned private library of spatial recipes with ordered stops, masked composition and per-zone routing. Validate the numeric renderer against the independent reference before keyboard playback. Preserve old designs. Save effect settings and selections without event history. Local playback and physical output share a single clock and frame path.

Offer local fade, row wave and radial ripple triggered by real presses or deliberate clicks. Bound event lifetime and queue size. Allow keyboard-specific background reactions only during explicitly enabled playback. No text conversion, hooks, input logging or network. Show real down/up state with a recent timeline and configured thresholds. Reserve millimetres of live travel for calibrated device data.

## Animation preview and direct lighting stability

Offer a local-only animated library browser. Audition scenes on the full layout without changing the saved design or sending audition frames over USB. Provide a seekable timeline, step controls and an unambiguous indication of whether playback is local or on the device. Preserve the committed design on cancel. Allow non-destructive edits to imported tracks independent of the private library. Verify static output with repeated byte comparisons and separate observed hardware checks for direct mode, continuous updates and release. Keep experimental lighting behavior separate from flash writes.

## Stored mode, Hall input and scene controls

Read the version-15 primary selector and global index separately from the cached map. Verify both repeatability and the settings checksum. Gate temporary writes on matching stored per-key settings. Exclude Left Windows from editing. Keep digital input distinct from any opt-in, hardware-validated relative Hall monitor. Never infer millimetres from ADC readings.

Provide direct stop dragging for the custom gradient, additional spatial mappings, and editable reaction colour progression, direction and width. Keep existing version 1–4 designs readable. Review native renders and compare offline scene results before publication.

## Independent effect layers

Support one to four ordered scenes above the painted layers. Each has separate base, reactive and idle masks, animation timing, imported track edits, gradient, visibility and opacity. Render in the same order locally and over USB. Support new layers limited to the selection, independent duplication, reorder, visibility, undo and removal. Preserve the shared keyboard event clock and bound its history to the longest active reaction. Make audition local and keep the committed composite untouched. Keep legacy single-scene saves compatible with version 5 when possible and validate every referenced recipe before opening layered files.

## Live board and calibration

Read all five Hall banks sequentially with one outstanding request and show only complete sweeps. Keep the existing foreground session limit and fail closed on unexpected input. Display only mapped Nordic switches. Capture stable released and comfortable full-press medians per key. Persist only explicitly saved anchors locally by keyboard identity and firmware. Reject stale baselines. Show the excess signal above that fixed reference separately in counts. Keep individual reset available. Never infer pressure, wear or stored actuation changes from signal amplitude.

Support blend modes for the spatial effect of each scene, preserving masks and independent reaction blending. Keep legacy designs readable and share one renderer for previews and playback.

## Physical lighting preview

Project the Nordic board procedurally from key pitch, cap dimensions and an adjustable viewing angle. Cache light-independent shape and shading data, then colour it from the same RGB frame used by playback. Include the stepped ISO Return, original function-row spacing, OLED and roller. Keep label visibility, hover, selection, paint sampling and drag selection aligned at every angle. A flat editing mode remains available. This is a local visual preference and must not change recipe coordinates, design files, device output or USB activity.

## Lighting workspace

Use one ordered layer stack on the right, with colour and motion visible together and a separate inspector for advanced scene details. Each layer owns its paint, animation, optional scene, blend, opacity and visibility. Allow insertion above the selected layer, duplicate, rename, delete, reorder, scroll, solo and undo. Preserve old designs by placing their paint below their effects. Use a bounded file parser and shared snapshots to avoid copying untouched layers.

Provide one explicit mirror toggle independent of timeline play, pause, restart, stepping and scrubbing. Use the same lighting result for the display and USB, including colour auditions, gallery previews, solo and static frames. Exclude key labels, selection outlines and other editor chrome. Turning mirroring off, leaving Lighting and closing the window return control to the keyboard. Keep OLED submission separate.

## Unified layer inspector

Expose fill, spatial animation, brightness modulation, reactions and their input and output keys together. Keep the preset ramps visible. Use a common colour dialog for paint, track and gradient stops and reaction colours. Make layer effects independent of the current brush. Place inactivity timing and keyboard dimming above the layer controls. Keep existing per-layer idle artwork and legacy timeouts until a shared timer is chosen. The timer follows playback and observed key events. A manual idle preview must be reversible without changing artwork.

## Reaction timing

Specify reaction duration and onset delay in milliseconds. Preserve the existing linear fade and quadratic wave envelope as defaults. Expose a continuous curve adjustment with a live plot. Change brightness independently of wave travel, colour progression and repeat count. Send immediate input frames when mirroring and reduce the timer interval for short effects. Distinguish accepted USB transfers from observable LED refresh.

## Hardware preview

Offer a session-only choice of Smooth or Hardware on the lighting layout. Hardware shows the host design at the most recent nominal 30 ms firmware colour calculation. Keep event timestamps and running USB animation continuous. Use a user-adjustable 0–29 ms alignment offset to demonstrate sample loss, retain timed events for the last sample, and allow stepping by one hardware interval. At the start of playback, show the initial lighting without reactions until the first eligible sample. Update the displayed still when paused. Explain that the view estimates colour sampling only. Do not invent a mapping of scan rows, USB latency or synchronization with the physical controller. Preserve the animation catalogue, recipe editor, design format and device protocol.

## RGB Studio

The [RGB editor specification](rgb-editor.md) defines the document model, authoring workflows, compatibility and acceptance tests.
