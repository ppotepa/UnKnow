---
name: music-listen
description: Render the game's music to WAV files and measure them (level, loudness range, accent contrast, clipping, variety of the scores). Use before and after any change to the music engine or a theme, and whenever asked how the music sounds. Claude cannot hear; the numbers and the owner's ear are the judges.
---

# music-listen: render and measure the music

Use it before a change to `crates/audio` (the "before" numbers), after it (the "after"), and whenever someone asks how the music sounds. Do not describe the sound from the code alone. Claude cannot listen, so always say that the owner's ear has the last word, and name the files to listen to.

## Commands

From the repository root (Bash), with the build on D: (C: is nearly full):

```
export CARGO_TARGET_DIR=D:/Temp/music-listen-target
cargo run -q -p audio --example listen --release -- --out D:/Temp/music-wav-NEW
python -I .claude/skills/music-listen/measure.py D:/Temp/music-wav-NEW            # game-*.wav
python -I .claude/skills/music-listen/measure.py D:/Temp/music-wav-NEW "theme-*"  # every intensity
cargo test -p audio
```

What `listen` writes:
- `game-<theme>.wav`: two full passes of the loop at the level the game uses. This is the main file to judge.
- `theme-<theme>-i0..3.wav`: 8 bars at each intensity.
- `walk.wav`: a scripted walk through theme switches.
- `stingers.wav` and `timbres.wav`.

Keep earlier sets for comparison. Folders `D:/Temp/music-wav-v4` and `v5` hold iterations 2 and 3.

## Targets (docs/music-knowledge.md, docs/music-review.md)

- RMS at game level from −16 to −21 dBFS, with all themes within about 5 dB of each other.
- Peak at or below about 27000 (−1.7 dBFS); clip% 0.
- Loudness range (100 ms windows, p90 over p10) from 5 to 12 dB. Under 4 dB sounds flat, as in iteration 1.
- Accent contrast (10 ms windows, p95 over p50) from 3 to 10. Under 2.5 has no accents; over 15 is spiky.
- The scores themselves are checked by the theme tests M1 to M8 in `crates/audio/src/themes/mod.rs`. M8 rejects one-bar loops.

## Report

- A table of the numbers, before and after.
- The paths of the WAV files the owner should listen to, and what to listen for.
- What is "not checked: listening".

## Traps

- Never render into the repository. Delete your own target folder at the end if you made a new one.
- Run Python only with `-I` and the script path, never an interactive interpreter.
- Other sessions may break the build of other crates; `-p audio` builds alone.
