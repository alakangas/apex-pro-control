# Scene library and limits

The Windows app can load an optional Scenes.apexrgb beside the executable at startup. The file is local numeric data. The release includes the importer and original effects. No vendor library, images, database, code or personal profiles are distributed here.

## Make a private library

Use Python 3 and your own compatible inputs. The importer takes a version 1 apex-rgb-functional-recipes catalogue and the matching 1610 geometry. It does not open GG, access USB or extract files from an installation.

```powershell
python tools/compile_scenes.py sanitized-rgb-recipes-v1.json sanitized-1610-zone-geometry.json Scenes.apexrgb
```

The catalogue contains ordered presets and steps. The zone file supplies HID codes, bitmap locations and adjusted plane coordinates. The compiler resolves each zone in order and preserves continuous foreground, optional aperture and background tracks, signed wavelength, gradient stops, duration and opacity. The compiled distances reflect that layout. The importer supports one resolved foundation per zone and rejects finite foundation repetition. See [the compiler](../tools/compile_scenes.py) for the exact accepted fields.

Use the Base or Idle dropdown after restarting. Private entries follow the original effects. A saved design references the library by content fingerprint and index. Keep the matching library when moving a design. The editor refuses to load dependent designs if the library differs. Background input preferences and key events are never stored. Design files do not include onboard configuration data.

## Validation

One private library containing 27 recipes was compared with an independently authored offline reference at 0, 137, 721, 2354 and 9876 ms across 105 zones. All 42,525 RGB channel values agreed before the live activity overlay. The test compares continuous numeric rendering with default speed and scale. The media control has no matching reference zone. A heatmap requiring travel data uses a separate digital activity visualization. The comparison does not establish visual identity with GG.

A physical smoke test sent 48 frames at 18% software brightness with synthetic ripple, line and fade events, then requested return to onboard RGB. The stored profile fingerprints matched before and after the test. That verifies transport and stored data on one keyboard. It does not verify physical key travel, the appearance of each LED, background input in a game or exact reaction latency.

Use `cargo test --locked --all-targets` for offline tests. The ignored scene_reference test additionally expects target/Scenes.apexrgb and target/oracle.bin containing RGB bytes in recipe, timestamp and zone order. The physical_reactions test requires a physical board, the private library and exclusive controller access.

## Scope

The native editor supports the local playback controls documented in the README. It does not yet include a full editor for individual imported graphic tracks, automatic profile switching, audio or screen capture, image sync or persistent keyboard programming. The analog actuation transport for this model is unverified. Only the focused test window shows switch hold durations. For the physical sensitivity bar on tested firmware, open Actuation → Sensitivity on the keyboard itself.

## Editing a library scene

Version 4 designs store up to 16 track overrides with up to 24 stops each. A track groups zones sharing the same role, period, wavelength and stops. The distance at each zone stays intact. If Base and Idle use the same recipe they share its edits. Other designs and the source library stay unchanged. Reset track frees its override. The first stop stays at zero. Drag other stops within the interval between their neighbours. A single drag counts as one undo.

The library fingerprint must match when opening a design that uses an imported scene or retains any imported track edits. Keep the matching Scenes.apexrgb beside the executable. The browser uses synthetic key activity for previews. The 12-second ruler wraps during playback without restarting the underlying effect.
