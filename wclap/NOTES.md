# Subhoofer

A WCLAP port of [Subhoofer](https://github.com/ardura/Subhoofer) 2.2.3 by Ardura (GPL-3.0-or-later). It is not an official build.

Build: `scripts/build-port.sh ../subhoofer` in `circuit-forge`. The versions of the crates are those of the original's `Cargo.lock`.

## What works

Tried by script in the kit's test page, in Chromium, WebKit and Firefox: all knobs and sliders, Shift, release outside the window, double-click, typing a value,
both meters, loading a state while the editor is open and while a knob is held, damaged states, reopening the editor, all of that also while the audio is stopped.
Every part of the original's picture in its README is there; that picture shows an older version with other colours and names. With the original's own code for the
knobs, the editor looks the same to the pixel at 8 settings, and 33 drags and clicks give the same values.

The sound was compared with the original, built natively for arm64: 125 renders with every parameter, random settings and moving parameters, 44.1 to 192 kHz, blocks
of 64 to 1024 samples. 13 are identical to the bit, the others differ by less than -122 dB. The original's samples above 40 dBFS were limited, too, for this.
The process call doesn't allocate. NaN, infinite and huge samples don't silence it.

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

- **Loud input suddenly becomes extremely loud.** With the default settings a sine of -6 dBFS comes out with -3 dBFS, one of -3 dBFS with 40 dBFS, where this port
  limits it. The original goes even further. Keep peaks below -6 dBFS or turn "Input Gain" down.
- "A Bass 2" makes both channels from the left one.
- Dry/Wet jumps to a new value instead of moving there.
- A click on the text beside a slider opens a field with the old text. Delete it before typing: only a number, or one with the same unit, is taken.

Not tested: the page in a native host, touch.
