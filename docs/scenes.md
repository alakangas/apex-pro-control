# Scene library and limits

The Windows app can load an optional Scenes.apexrgb beside the executable at startup. The file is local numeric data. The release includes the importer and original effects. No vendor library, images, database, code or personal profiles are distributed here.

## Make a private library

Use Python 3 and your own compatible inputs. The importer takes a version 1 apex-rgb-functional-recipes catalogue and the matching 1610 geometry. It does not open GG, access USB or extract files from an installation.

```powershell
python tools/compile_scenes.py sanitized-rgb-recipes-v1.json sanitized-1610-zone-geometry.json Scenes.apexrgb
```

The catalogue contains ordered presets and steps. The zone file supplies HID codes, bitmap locations and adjusted plane coordinates. The compiler resolves each zone in order and preserves continuous foreground, optional aperture and background tracks, signed wavelength, gradient stops, duration and opacity. The compiled distances reflect that layout. The importer supports one resolved foundation per zone and rejects finite foundation repetition. See [the compiler](../tools/compile_scenes.py) for the exact accepted fields.

Use Browse presets or Layer idle fill after restarting. Private entries follow the original effects. Newly chosen colour presets are copied into the design. Earlier designs can reference the library by content fingerprint and index. Keep the matching library for older designs and for browsing. Background input preferences and key events are never stored. Design files do not include onboard configuration data.

## Validation

One private library containing 27 recipes was compared with an independently authored offline reference at 0, 137, 721, 2354 and 9876 ms across 105 zones. All 42,525 RGB channel values agreed before the live activity overlay. The test compares continuous numeric rendering with default speed and scale. The media control has no matching reference zone. A heatmap requiring travel data uses a separate digital activity visualization. The comparison does not establish visual identity with GG.

A physical smoke test sent 48 frames at 18% software brightness with synthetic ripple, line and fade events, then requested return to onboard RGB. The stored profile fingerprints matched before and after the test. That verifies transport and stored data on one keyboard. It does not verify physical key travel, the appearance of each LED, background input in a game or exact reaction latency.

Use `cargo test --locked --all-targets` for offline tests. The ignored scene_reference test additionally expects target/Scenes.apexrgb and target/oracle.bin containing RGB bytes in recipe, timestamp and zone order. The physical_reactions test requires a physical board, the private library and exclusive controller access.

## Scope

Each layer can hold a scene with its own tracks, trigger keys, event types and output masks. Each layer blends into the result below it. The app shares one playback clock and keyboard event stream across the stack. The [Hall monitor](hall-monitor.md) runs separately. Screen and audio capture, image sync, automatic profile switching and persistent lighting writes remain outside this build.

## Editing a library scene

Preview 14 expands each imported colour preset into independent parts. A part groups keys sharing a role, period, wavelength and stops. A flat preset becomes a solid colour. Individual normal and idle copies can diverge. The presets themselves remain unchanged. The activity preset maps to built-in digital Activity. Native quick fills, five-stop reactions and animated gradients retain their original controls.

A composition holds up to 318 parts, each with 1–64 stops. The first position is zero. Positions can coincide for hard edges. The last colour extends to the end of the ramp. RGB preserves the original integer interpolation. Smooth eases each segment. Hold skips blending. Linear light uses the sRGB transfer function. The two hue options interpolate HSV in opposite directions. Masks support RGB, Smooth and Hold, with the upper strip showing opacity and the lower strip showing brightness. Later parts win on overlapping keys within a role. A mask mixes foreground over background before applying brightness. Without a background it controls the foreground contribution over the initial colour.

Period ranges from 0 to 65535 ms. Zero fixes the temporal phase. Wavelength ranges from −32768 to 32767 units. Zero removes spatial variation. A path assigns one unit per step. Imported maps retain exact distances in 32nds of a unit. Hover a key to inspect its value. Use the Key map menu to assign a distance to the selection, fit a shape or trace an ordered route. Choosing a map replaces that part’s coordinates. Ctrl+Z restores them. Only the layer’s assigned keys will show the result.

Version 10 (APC1610vA) adds per-layer normal and idle compositions to the version 9 encoding. A design containing only owned compositions and built-ins can reopen without the source catalogue. Legacy references or retained legacy overrides still require their matching library. Open each referenced layer with Edit parts to convert its active normal and idle sources. Existing overrides on those sources are folded in. Inactive overrides remain intact. Always save a separate copy for use with older builds.

The ignored rebuild_from_controls test uses the local library as input to a sequence of editor commands. It reconstructs the 27 entries in blank designs, saves and reopens them without that library, then compares 105 keys at seven timestamps. The separate scene_reference_portable test checks direct conversion at additional times around stop and period boundaries. Neither test measures physical light output. The browser uses synthetic input. The 12-second ruler wraps without restarting the underlying effect.
