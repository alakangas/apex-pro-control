# Implementation roadmap

Each phase has an exit criterion. Research may continue independently of work on documented controls.

1. **Establish evidence.** A separate Sol 6.1 research chat preserves local settings, investigates actuation and onboard slots, and delivers a sanitized contract. Classify each operation as documented, observed, reproduced or verified after power loss. If blocked, record the missing experiment and keep writes disabled.
2. **Portable core and Windows boundary.** Build a minimal native shell, exact HID matching and reversible controls. Test byte lengths, padding, device rejection and key geometry with synthetic data. Smoke-test on the real device without startup writes.
3. **Actuation and profile vertical slice.** Implement verified read paths first. Compare a spare slot with the official editor. Prove a one-key change and rollback before global edits. Test mismatched versions, interrupted writes, stale slots and unplug. Require independent confirmation of physical behaviour and storage.
4. **Daily use.** Complete Nordic selection, RGB and OLED editors, local presets and explicit return to firmware. Validate after idle, menu use, sleep and reconnect. Add stored lighting only after the same rollback gates.
5. **Advanced controls.** Introduce Rapid Trigger and sensitivity, Rapid Tap, protection, dual actuation, remaps and wheel in independent increments. Require per-feature evidence and regression tests. Add an optional session for animated effects only if requested.
6. **Release and maintenance.** Windows CI, locked dependencies, clean machine smoke test, accessibility pass, memory and startup measurements, checksums and documented removal. Publish versioned compatibility tables and keep earlier firmware fixtures. Require explicit opt-in for new hardware. Linux transport is a future extension.

## Decision points

If a control has only an onboard shortcut, explain it in the UI. Do not simulate physical switch behaviour in software. If storage cannot be verified, ship clearly labelled session controls. Leave GG installed during validation. Before any eventual removal check audio defaults and that onboard profiles meet the owner's needs.

The [RGB Studio delivery plan](rgb-editor.md#delivery-sequence-and-gates) expands lighting into independently testable milestones.
