# Subhoofer

A WCLAP port of [Subhoofer](https://github.com/ardura/Subhoofer) 2.2.3 by Ardura (GPL-3.0-or-later). It is not an official build.

Build: `scripts/build-port.sh ../subhoofer` in `circuit-forge`. The versions of the crates are those of the original's `Cargo.lock`.

## What works

The kit's check in CI: the editor in Chromium, WebKit and Firefox, sound, parameters, state. The sound has not been compared with the original yet.

## What was changed

- `src/lib.rs`: for WebAssembly `wclap/src/module.rs` takes the place of the editor, which runs in the page. The module tells it the two levels.
- Stereo only. The original also offers mono, but its processing needs two channels and ends the plugin with one.
- Input that is no number counts as 0. Input and output are limited to 40 dBFS. In the original one such sample stays in the filters for good.
- A reset ends what sounds. In the original it did nothing.
- `src/CustomWidgets/ui_knob.rs`: the mouse handling and the drawing of the arcs are written anew. The original says that they are built on the knob of
  [nyasynth](https://github.com/a2aaron/nyasynth), which has no licence. A drag moves a knob as far as before, also with Shift and Ctrl or Cmd. Double-click is now
  a gesture of its own for the host. An unused text slider is gone.
- The original has no licence file. `LICENSE` is the text of the licence that its `Cargo.toml` names.
- New are this folder, `.github/workflows/wclap.yml` and a paragraph in the README. The original's workflow, which would run on every push, is gone.

NIH-plug, egui-baseview and baseview are patched by the kit when it builds, not here.

## As in the original

- "A Bass 2" makes both channels from the left one.
- Dry/Wet jumps to a new value instead of moving there.
