# Subhoofer

**This port isn't released.** At the default settings, input above about -5 dBFS comes out far above full scale: music with peaks at -1 dBFS reaches +105 to
+122 dBFS (four excerpts, measured with the original 2.2.3). This follows from the original's formula, which the port keeps: the default algorithm, "A Bass 3", raises
the input to high powers, up to about the 30th, with large factors. Changing that would change the sound, and that is the author's decision. A limiter alone would
turn the jump into hard clipping.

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

- **Loud input suddenly becomes extremely loud**, see the top. With the default settings and at 48 kHz, a sine of 110 Hz at -6 dBFS comes out with -2.7 dBFS, one at -5 dBFS with
  +17 dBFS, one at -3 dBFS with +69 dBFS. This port limits the output to 40 dBFS, which is still much too loud. From 132.3 kHz on it starts at far lower levels: at
  192 kHz a sine at -18 dBFS already comes out with +1 dBFS. So there is no input level that is safe at every sample rate.
- "A Bass 2" makes both channels from the left one.
- Dry/Wet jumps to a new value instead of moving there.
- A click on the text beside a slider opens a field with the old text. Delete it before typing: only a number, or one with the same unit, is taken.

Not tested: the page in a native host, touch.
