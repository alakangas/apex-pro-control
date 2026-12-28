# Editing primary actuation

**Experimental on the wired 2019 Apex Pro, USB 1038:1610, firmware 4.16.8 only.** A preview changes the map for the current session. No flash save, active-slot detection, automatic startup or software key interception is implemented.

## Offline editing

On the Actuation tab, select one key, Ctrl-click several, or choose WASD. Adjust the target using the slider, arrow keys or step buttons. **Set selected keys** stages your choice. Dashes mean no local change. Ctrl+Z undoes an edit. **Save keys** stores only the staged distances in an `.apexkeys` file. No device action occurs when loading a file.

## Creating a snapshot

The keyboard expects a complete set of 68 logical thresholds. A small optional Python 3 helper exports just those settings from GG's local cache. This is a one-time migration step for each configuration. No Python or GG is needed to run the executable with a saved snapshot.

1. With GG 126 installed, verify that GG and the keyboard's display agree on the active configuration. Finish and close any edits. If they disagree, stop. A cache entry can be stale.
2. Run the following in the repository with a fresh private destination. The script opens the database read-only and refuses to overwrite an existing file.

```powershell
python tools/export_thresholds.py "$HOME\Documents\typing.apexbase"
```

3. To export a different cached slot, add `--slot 5` (or any number from 1 to 5) and choose a new destination. This does not select a slot on the keyboard.
4. Keep the resulting file private. The timestamp is the export time. The file records the cached slot, device, firmware and 68 primary and secondary threshold pairs. It is not a keyboard backup. Re-export if you change the profile. Never use a snapshot from another keyboard.

## Link a snapshot to a slot

Exit competing controllers. Choose **Profiles → Read all slots** and then **Link GG snapshot** on the matching row. Check the source, slot and export time carefully. Only link a snapshot you know matches the stored configuration. The app can check whether the stored bytes change after linking, but cannot independently establish that the initial GG values were correct.

Choose **Edit actuation** to use that snapshot. Any staged edits carry over, so review them before previewing. Select the same config via **Configs → Load Config** on the OLED. A linked preview and reapply each require a fresh double read of both stored images. A mismatch blocks the transfer. Recheck the board and export again if the configuration changed. The direct **Load snapshot** option allows local comparison only.

Version 2 exports include secondary thresholds. The editor accepts up to eight enabled entries and blocks a primary change that reaches or exceeds a secondary threshold. Version 1 files lack these fields. Only use them if you have verified that secondary actuation is disabled. Preview sends primary thresholds only.

## Temporary test

Exit GG, Engine, Prism and other controllers. Open a linked slot that is already using per-key mode. Inspect the grey cached values and highlighted local edits. The keyboard's active configuration must still match the source. The build cannot detect a change made via the OLED. Do not switch profiles, disconnect USB or start another controller during a test.

**Temporary preview** opens a confirmation showing the complete intended map. Check the slot and values before accepting. Firmware 4.16.8 skips Left Windows and selects per-key mode when applying the primary map. Left Windows remains visible and locked. All 61 editable Nordic keys exclude it. Six regional entries are retained. The app checks the source map against the stored per-key pairs excluding Left Windows. Global, unknown and mismatched slots cannot send previews. Confirm the current active keyboard mode and slot independently. Reapplying thresholds cannot restore a previous global mode or other unsaved changes.

**Reapply GG snapshot** resends the original complete map after explicit confirmation. Do this before switching profiles or closing the app. It cannot prove the original live state. Exit does not send anything. If a transfer fails, verify the keyboard using its own controls and GG. Avoid persistent writes while troubleshooting.

## Evidence and limits

The [protocol reference](keyboard-protocol.md) explains the conversion and the difference between session commands and profile storage. Automated tests cover every selectable position and ensure edits preserve unrelated bytes. The manual hardware test is ignored by default. USB acceptance alone does not measure switch travel.

On firmware 4.16.8 the OLED menu path observed for loading a profile was **Configs → Load Config**. The sensitivity display was under **Actuation → Sensitivity**. Its bar responded to key travel. The displayed value alone did not establish the per-key configuration.

## Physical test record

One wired 1038:1610 reported firmware 4.16.8 on both controllers. With Config 1 selected, the owner confirmed the OLED sensitivity was 2.4 mm and the exported cache contained that value throughout. The test sent a map changing only A to 2.3 mm for two seconds and then sent the complete original 2.4 mm snapshot. Both HID transfers succeeded. Two subsequent independent reads agreed and every stored slot image matched its pre-test copy. The official editor's refreshed configurations matched the originals. Physical switch depth was not measured.

The prior official-editor experiment is separate. Its spare profile returned to its original logical settings after loading that profile on the physical keyboard and reopening GG. That result survived two restarts before the temporary preview test and another afterward. The original and recovered opaque storage images for that slot differ. There is no verified lossless persistent writer.
