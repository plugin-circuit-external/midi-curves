# MIDI Curves

A WCLAP port of [MIDI Curves](https://github.com/ScherbakovAl/vst_midi_curves) 0.2.0 by Scherbakov Alexey (MIT). It is not an official build.

Build: `scripts/build-port.sh ../midi-curves` in `circuit-forge`.

A MIDI effect: the velocity of notes on and off through curves that can differ for each key, with 7 bits or, with controller 88, 14.

## What works

Tried by script in the kit's test page, in Chromium, WebKit and Firefox: adding, dragging, bending and deleting knots with the modifier keys and the right button,
undo and redo, key notes and overrides, both tabs, saving, loading, overwriting and deleting presets, pasting, the mark of the last note, states with the editor
open, after reopening and while the audio is suspended, damaged states.

The MIDI that comes out was compared with the original's CLAP, built natively: 20 states, some of them damaged, with random events, at 44.1 to 192 kHz with blocks of 1
to 1000 samples. All 198,583 events are the same. The process call doesn't allocate.

## What was changed

- No audio ports. The original has a stereo input and output because of Reaper and passes the sound on.
- Presets are in a folder that the host keeps for the plugin, and not shared with the standalone app. Names can have at most 235 bytes: longer ones didn't reach
  the disk.
- The editor is in the page, with egui on WebGL 2. The plugin tells it the last notes, and takes the curves from the state that the editor changes: while one is
  dragged, about four times a second.
- A page starts anew each time it opens. The selected note, "Follow playing" and what can be undone last only until then; the original keeps them as long as the
  plugin is loaded.

`src/lib.rs`, `src/library.rs` and `src/curve/bank.rs` differ only for WebAssembly, apart from the length of names. The rest is in `wclap/src`.

As in the original there are no parameters. Copying and pasting works in the field for the name only. Characters that need an input method or a dead key can't be typed.
