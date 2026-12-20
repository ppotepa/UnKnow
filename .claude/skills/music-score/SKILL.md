---
name: music-score
description: Write or change a theme of the game's chiptune score (crates/audio/src/themes) or a cell of the score format, following the house sound and the rules that keep it clean, varied and original. Use for any change to the music's notes, instruments, drums or form.
---

# music-score: write the game's music

## Read first

- `docs/music-knowledge.md`: the house sound, the drum kit, the grooves and the effect conventions.
- What went wrong before: farting noise, emptiness, no accents, monotony. The review with its measurements was removed on 2026-12-15 and is in the git history (`docs/music-knowledge.md#rules-that-keep-it-clean`).
- `crates/audio/src/score.rs`: every `Cell`.
- `crates/audio/src/themes/mod.rs`: the tests M1 to M8.

## The house sound (keep it)

- The musette: a pulse lead doubled by an echo with rows 0 and a detune of ±2.
- A triangle bass with octave jumps and runs into chord changes.
- Folk percussion on voice 3:
  - noise hats and snares at MIDI 96 or above;
  - `Thump` for stomps, bodhrán and kick bodies;
  - `Ghost` strokes between the hits;
  - `Roll` for claps, rolls and tambourine shakes.
- One echo setting per theme, and no reverb.
- Phrase ends with a bell, a breath or a kime.

## Every theme must have

1. Phrases of 4 and 8 bars in drums, bass and bed. Bar 4 is varied, bar 8 is a fill, and the alt pass has a bigger fill. No one-bar ostinato (test M8).
2. Accent tables as long as the phrase, carrying kimes and a crescendo, not one bar repeated.
3. A kime at the phrase end where the theme moves: all layers strike the same off-beat rows with `Acc`, then a 1–2 row rest. Calm themes swell or thin out instead.
4. Anticipation: the bass and bed change chords a row early, or use `Late`, in half of the changes or more.
5. A singing lead:
   - pickups on odd rows;
   - `Late` pushes;
   - `Grace` cuts on long notes, different in rows and in alt;
   - delayed `Vib` on long notes only.
6. Call and response: a counter-line or stab answers the lead in its rests.
7. Its mood, key, mode, meter and leitmotif cell, as the theme's own file states them. Leitmotifs: DAY 0 2 4 7 9 7, TENSION 0 1 3 7 8 7, HEARTH 0 4 7 9 7 4 2 0.

## Never

- Noise or Metal below MIDI 96 sounds like farting. The same goes for a Square below 55 or a downward Slide on a narrow pulse. `sounds_clean` checks all of these.
- More than 6 layers, or voices outside 0..5. Echo voices count as voices.
- Quoting or imitating any existing song or game tune. Describe a technique, never copy notes (AGENTS.md, originality).
- Recorded samples. Everything is made by code (decision 24).
- Floats in `crates/audio/src`.

## Then

- Run `cargo test -p audio` and Clippy, with CARGO_TARGET_DIR on D:.
- Use the music-listen skill for the numbers and the files to hear.
- Write the result into `LOG.md`.
- Several themes at once: one worker per two themes, with the packet skill. Each worker owns only its own theme files.
