# Onboard reader validation

Experimental support targets one wired 1038:1610 with keyboard and LED firmware 4.16.8. The implementation is limited to reading five slots on demand. It cannot determine which slot is active.

The independent investigation compared two complete reads of all five slots. Both passes agreed. All four untouched slots matched an earlier baseline from the official application. Saving a single primary actuation change through the official editor changed both data families in the fifth slot. This rules out assuming that a persistent edit is an isolated threshold update.

## Implementation

- Require one matching board, close competing controllers, serialize access, query both firmware versions.
- For each slot, read both families twice. Family 02 has 13 KiB and version 15. Family 03 has 12 KiB and observed versions 2, 3 and 5. All version numbers here are decimal. The version is a two-byte little-endian word at offset zero.
- Read a header first, then 1 KiB blocks in 512-byte windows. Require a positive acknowledgement before selecting a window. Wait 20 ms after window selection. A separate diagnostic caught stale data at 10 ms and obtained matching full passes at 20 ms. Repetition and comparison are still required. See [the portable reader](../src/profiles.rs) and [Windows transport](../src/device.rs).
- Compare both complete passes, discard all results on any failure. Display only bounded printable ASCII names from offset two of family 02. Unsupported names remain unavailable. Raw slot contents stay in memory and are discarded after inspection.
- No write or profile-selection commands. A read is not a restorable backup. The list is a snapshot and can become stale when changing profiles or reconnecting.

## Local snapshot links

The optional Profiles/Slot-N.apexlink file beside the executable contains a format marker, a SHA-256 fingerprint of the numbered slot and both complete images, a private GG threshold export and a checksum of the preceding data. The checks detect accidental changes. They do not authenticate files. Use only your own exports. Remove the corresponding file to unlink a slot. The next **Read all slots** hides the editing shortcut if the link is missing, corrupt or stale. Changing the active slot alone can leave all stored images unchanged.

## Tests

Run `cargo test --locked` without hardware. For an explicit physical check with GG and other controllers exited, `cargo test --locked physical_slot_reads -- --ignored` reads all slots. A separate `physical_display` test reads firmware, temporarily changes the lighting and returns control to the keyboard. Set APEX_LINK_DIR to the private Profiles directory and run `cargo test --locked physical_link_reads -- --ignored` to check five existing links against fresh reads. Do not run physical checks concurrently.
