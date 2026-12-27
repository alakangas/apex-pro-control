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
