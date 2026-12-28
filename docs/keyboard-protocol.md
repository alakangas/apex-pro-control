# Apex Pro 2019 hardware reference

These observations are scoped to wired **1038:1610**, keyboard and LED firmware **4.16.8**, Windows 11 and GG 126. They are not a manufacturer's specification. Report lengths below include the Windows report ID at offset zero. Unless stated otherwise, byte values use hexadecimal, lengths and offsets use decimal, and unused bytes are zero.

## Coverage on the original full-size model

| Capability | Evidence | Missing verification |
|---|---|---|
| USB identity and firmware | Windows descriptor and two version replies | Other firmware revisions |
| Direct RGB and release | Device accepted both commands | Visual key placement, hardware brightness and stored effects |
| OLED bitmap | Documented format and tested encoder | Physical output and stored animations |
| Profile reads | Reproduced both families on five slots | Independent active-slot query and reliable readiness indicator |
| Primary actuation | Two conversion tables, three offline report matches, temporary hardware transfer and reapply | Active map without a snapshot, physical travel and persistence |
| Stored actuation | Candidate arrays and mode-dependent behaviour | Complete switch index mapping and field semantics |
| Profile saves | Staged bytes compared to subsequent reads | Safe regeneration, recovery and handling interrupted writes |
| Rapid Trigger, Rapid Tap, protection, dual actuation | Full-size settings and UI evidence | Independent commands, readback and persistence |
| Bindings, macros, wheel and idle lighting | Settings and application paths identified | Device-specific encoding and storage |

The compiled Engine save path, inspected separately with Ghidra, passes configuration data to a registered model-specific handler. The generic serializer alone does not define the keyboard's full storage format. The [40-point lookup](primary-actuation.csv) and [legacy conversions](legacy-actuation.csv) come from the full-size UI and migration rules. The read and preview formats were checked independently against this board.

## Transport

Only USB interface 1, vendor collection FFC0:0001. Windows input and output lengths are 65 bytes each, with 643-byte feature reports. Report ID 00. The Windows HID backend may strip the zero ID on input. Do not send control traffic on FFC1 or keyboard input collections. Use one controller at a time.

| Operation | Report | Data after ID | Response / evidence |
|---|---|---|---|
| Keyboard and LED versions | Output | 90 00 or 90 01 | ASCII version in input payload, physically tested |
| Direct lighting | Feature | 3A, count 69 hex, then 105 ordered tuples of usage and RGB, then 220 zeros | Temporary frame, transfer tested |
| Release lighting | Output | 3B | Return control to firmware, transfer tested |
| OLED | Feature | 61, 640 bytes, 00 | 128 by 40 pixels, row-major, most significant bit first, documented |
| Brightness query | Output | A3 | No reliable response established for this unit |
| Read onboard data | Output | 85 00, slot, family, offset and size | Input payload starts 85 01, reproduced |
| Select read window | Feature SET | 83 00, relative offset and size | Follow with feature GET, reproduced |

Lighting addresses cover several regional layouts. The implementation uses usages 04–64, E0–E7, F0, 87–8B and FB. The [Nordic key table](nordic-iso.csv) lists physical editor keys. Its coordinates describe the app layout and are not sensor or firmware offsets. To regenerate, run `cargo run --quiet --example key_table`. See [external implementation references](sources.md).

## Slot images

The output request uses bytes 3 and 4 for slot (1–5) and family. Bytes 5–8 are an absolute little-endian uint32 offset, 9–10 a little-endian uint16 length. The feature selector uses bytes 3–4 for the relative little-endian uint16 offset and 5–6 for length. In the zero-initialized feature GET, consume the requested byte count from offset 1. Start with a two-byte version read. Retrieve each 1,024-byte block in two 512-byte windows.

| Family | Image length | Accepted version bytes | Interpreted fields |
|---|---:|---|---|
| 02 | 13,312 | 0F 00 | NUL-terminated ASCII name at image offset 2, capped at 24 bytes by the viewer |
| 03 | 12,288 | 02 00, 03 00, 05 00 | Version only |

A stale window has been seen even with a 20 ms pause. The [reader](profile-reads.md) compares repeated reads and refuses inconsistent results. No verified active-slot response or flash recovery command is available.

## Primary actuation

[All 40 primary thresholds as CSV](primary-actuation.csv) · [Rust conversion](../src/actuation.rs)

The full-size GG 126 configuration maps each displayed 0.1 mm step to a distinct pair. Inverse lookup requires both bytes. For example, 3.8, 3.9 and 4.0 mm all have high byte 217. Reject unknown pairs, even if GG labels them with its 1.8 mm fallback. The secondary disabled marker (255, 255) is not a primary value. The following three rows have additional observations on this board.

The editor displays 62 Nordic switch positions. Command 31 skips Left Windows and switches to per-key mode. GG's settings data includes 68 logical positions across layouts. A GG preview on this model used feature command 31 and a reported count of 71 entries, with usage, high and low values and three zero entries. This observation does not establish that the same fields can be copied into an onboard image.

| Editor distance | High, decimal | Low, decimal | Evidence |
|---|---:|---:|---|
| 1.8 mm | 50 | 46 | Official preview |
| 2.1 mm | 64 | 59 | Official preview |
| 2.4 mm | 82 | 76 | Editor and cached values |

The [ten legacy migration pairs](legacy-actuation.csv) are a separate exact mapping from GG 126 for this model. Legacy (high 49, low 46) maps to (50, 46), labelled 1.8 mm. Legacy (63, 58) maps to (64, 59), labelled 2.1 mm. The columns use decimal high then low throughout. Only apply the migration to fields positively identified as legacy thresholds. Preserve unknown pairs unchanged.

GG 126 separates primary, meta and secondary bindings. Its editor limits active secondary bindings to eight and requires each secondary depth to exceed the corresponding primary depth. The snapshot reader conservatively applies that limit to enabled secondary thresholds. A threshold alone does not identify a binding. GG’s Restore Configuration action rebuilds factory defaults in the host database. It cannot establish a lossless onboard restore procedure.

Do not interpolate this table. It reflects displayed settings rather than a measurement of physical switch travel. Verification must compare every logical threshold after a read, including Left GUI (E3), independently of the visible selection. A previous single-key edit through GG also changed that logical entry after reopening. Both profile families changed when the official editor saved. Never reuse read commands as writes or assume hidden fields can be regenerated from UI values.

## Temporary primary actuation

Offline reconstruction reproduced three GG preview frames byte for byte. The [temporary preview test](actuation.md) exercised the sender and reapply path with one device. The temporary command and the persistent profile writer are distinct operations. No physical acknowledgement for a preview is known.

| Windows offsets | Bytes |
|---|---|
| 0–2 | Report ID 00, feature command 31, count 47 hex (71 decimal) |
| 3–206 | 68 consecutive triples of logical usage, high byte and low byte |
| 207–215 | Three zero triples |
| 216–642 | Zero padding |

Logical usage order is 04–28, 2A–39, 64, 87–8B, E0–E7, F0, inclusive in hex. Six positions are outside the Nordic editor. Preserve all of them. A preview transmits a full map even when only one key is edited. The app builds the frame from an immutable, explicitly selected GG snapshot and checks the firmware and USB path before sending. A file cannot contain arbitrary device commands.

## Persistent profile writes

The observed GG save path delegates model-specific work to a device callback and updates the application's slot association. The separate investigation reproduced the stored 13 KiB extent of family 02 from official saves on a spare slot. It observed **40 blocks of 1,024 bytes** staged for family 02, with zeros beyond the observed read extent, and **12 blocks of 1,024 bytes** for family 03. This does not establish a partition boundary, erase rule or final commit command. The device-specific encoder, preservation of unknown fields, integrity checks and rollback remain unresolved.

In one official rollback attempt the exceptional Left GUI pair was already present in the outbound profile. A successful transfer cannot establish that the generated content is correct. Keep individual profile reads separate from write authorization. No persistent writer is included.

### Official save sequence observed on a spare slot

These are observations for interpreting existing evidence. There is no verified transaction or recovery specification. Offsets in this table include report ID 00. The stage names describe relative order and do not imply erase, commit or rollback semantics.

| Report | Observed fields | Evidence limit |
|---|---|---|
| Output 88 | Slot at 3 and family at 4, reserved byte 2 zero | Before each family |
| Feature 03 | Relative offset at 3 and size at 5, both uint16 LE, data at 7 | Two 512-byte windows per block |
| Output 05 | Slot at 3, family at 4, uint32 LE offset at 5, uint16 LE size at 9 | After staging a 1,024-byte block |
| Output EB | Slot at 2 | Between family 02 and family 03, purpose unknown |
| Output 89 | Slot at 2 | Selection observed after storage operations, no proof of successful save |

Afterward GG also exchanged lighting and version messages. Acknowledgements, interrupted saves, finalization and integrity generation are unresolved. Do not replay a trace as a backup restore operation.

### Family 02 observations

Offsets below exclude USB framing. Evidence comes from repeated reads on one board. These are associations rather than instructions for editing an image.

| Image offsets | Observation |
|---|---|
| 0000–0001 | Version 15, uint16 LE |
| 0002 onward | Profile name. GG has 24 entries in its name buffer. Only short ASCII names have been tested. |
| 0946–098B and 098C–09D1 | Two candidate 70-byte spans with 68 interior positions each |
| 0964 and 09AA | Position 30 in each span correlated with A. High/low changed from 50/46 to 64/59 and back during the official trial. |
| 0980 and 09C6 | Position 58 correlated with Left GUI. Stored 63/58 persisted even when GG's effective value returned to 50/46. |
| 09D3 | One byte changed from 01 to 00 during recovery. Zero selects global for a valid index. One selects per-key. Left GUI uses its stored pair even in global mode. |
| 09D4 | Decimal values 8, 10 and 13 coincided with uniform 1.4, 1.8 and 2.4 mm maps when 09D3 was zero. Do not extrapolate. |
| 310C–310F | Little-endian settings CRC over 0000..310B. See the version-15 reader in src/profiles.rs. |
| 3110–33FF | Trailing fill changed from 00 to FF during recovery |

Across four independent copies after recovery, both families agreed in every slot. The recovered spare slot differed from the initial image by 150 bytes in family 02 and 1,325 in family 03. All GG configuration fields matched their original values. The effective Left GUI value changed without any change to the candidate array between the mismatched and recovered states. This is why the app does not infer a live baseline by reading those arrays or assuming the same order as command 31.

## Temporary motion test

A wired 1038:1610 on firmware 4.16.8 accepted 40 direct lighting frames spaced approximately 50 ms apart at 22% software brightness, followed by the return-to-firmware report. All five stored profile fingerprints matched before and after the two-second session, with both images read twice per slot at each checkpoint. This tests transfer and release, without a visual match or a long-duration streaming guarantee. The optional physical_motion test requires competing controllers to be closed. The software renderer uses the same layer settings for preview and USB. Controller conflicts are checked at startup and periodically during streaming.

## Read-only Hall transport on 4.16.8

Send a 65-byte short report with ID zero, command D7 hex, bank 1 through 5, and zero remaining bytes. Windows-native hidapi returned a 64-byte body with 14 raw and 14 filtered little-endian 16-bit samples followed by eight zeros. Use the scan order in [profiles.rs](../src/profiles.rs). The last two physical positions have no logical key. A is bank 3, column 1 counting from zero. Its filtered sample starts at byte 30. The same scan index addresses the high and low arrays at offsets 0947 and 098D hex in version 15.

The monitor requests one bank for one selected key with at least 50 ms between requests. Replies have no bank echo or sensor timestamp. Reject queued data, unexpected framing and timeouts. Close the handle on stop. Do not mix the sensor worker with lighting playback. The filtered signal is nonlinear and uncalibrated. A controlled test returned 900 valid samples while the owner pressed and released A. All five stored images subsequently matched their links and passed the settings CRC.
