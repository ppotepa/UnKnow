# Music · review in iterations

**2026-12-14.** The owner listened to round 2 of the [music](music-implementation.md). The verdict: "it lacks some background; it does not sound like typical fancy chiptune; at moments it feels a bit empty; maybe too few layers?" This document reviews the music in iterations. Each iteration measures, names the causes, makes changes and measures again. The coordinator cannot listen, so every finding is a measurement of the theme data or of the rendered WAV files. The owner's ear is the judge.

## Iteration 0 · Diagnosis of round 2

Measured on the theme data and on `D:/Temp/music-wav-v2`.

| # | Finding | Measurement | Effect |
|---|---|---|---|
| R1 | Almost no ornaments | 5 lines of arpeggio, vibrato or slide cells across 8 themes; 0 in Day, Hearth, Tension and Stranger | Chip music's character comes from fast arpeggio chords, vibrato, slides and trills. Without them it sounds plain, not "fancy". The round-2 brief banned downward slides, and the workers dropped effects almost entirely. |
| R2 | The timbres left chiptune | Main voices became pluck, bell, flute and reed; a 7 kHz low-pass and the anti-aliased pulse took the buzz away | It sounds like a music box, not a chip. |
| R3 | No timbre motion inside a note | The duty is fixed per instrument, and there are no volume macros | Chip leads "speak" through duty sweeps. Ours are static. |
| R4 | The game plays themes at low intensity | The director's levels: Day 1, Night 0, Friend, Stranger and Hearth 1 | Friend at level 1 is a bell and a harp with no bass. Night at 0 is a harp alone, with 38 % of 50 ms windows quiet. |
| R5 | No background layer | No theme has a continuous arpeggio bed or an echo; basses often play half notes (about 2 notes a bar) | The "background" the owner misses. |
| R6 | Intensity steps do not add much | Tavern RMS: 2,340 at intensity 0, 2,403 at intensity 3 | The layers are too quiet to be heard as layers. |
| R7 | Quiet overall | RMS −19 to −33 dBFS | Quiet chip music sounds thin. |
| R8 | Only 4 music voices | The two effect voices sit idle most of the time | No room for a bed, an echo and a countermelody at once. |

**Changes for iteration 1** (coordinated: one worker on the engine, two on the score, one on the director and the WAV example):

- **Contract:**
  - 8 voices: 0 to 5 are music, 6 and 7 are effects and stingers.
  - `Instrument::sweep`, a duty macro.
  - `Layer::echo`, a delayed and quieter copy of a layer on another voice.
- **Engine:** echo and sweep, a delayed vibrato, a soft limiter, a master gain to about −12 to −16 dBFS, and the low-pass raised to about 11 kHz.
- **Score:** all eight themes rewritten:
  - an arpeggio bed from intensity 0;
  - bass moving in eighths with octave jumps;
  - an echo of the lead;
  - a countermelody;
  - ornaments throughout;
  - pulses as the main voices again.
- **Director:** each usual level raised by one.
- **Guard:** the test `every_theme_is_full_and_lively` checks that each theme has:
  - at least 3 voices at the level the game plays it, and at least 4 at intensity 3;
  - at least 12 ornament cells;
  - intensity that adds a layer at no fewer than 2 of the steps 1 to 3.

## Iteration 1 · Result, measured

`D:/Temp/music-wav-v3` against `v2`, at intensity 2:

| Theme | RMS v2 → v3 (dBFS) | Loudness range of 100 ms windows, v2 → v3 (dB) | Accent contrast v2 → v3 (95th / 50th percentile of energy onsets) |
|---|---|---|---|
| Day | −18.9 → −13.2 | 2.6 → 1.3 | 10.0 → 4.8 |
| Night | −26.3 → −16.6 | 4.1 → 3.1 | 17.2 → 8.0 |
| Tavern | −22.7 → −14.0 | 3.5 → 1.8 | 12.8 → 3.6 |
| Tension | −23.6 → −15.0 | 3.4 → 2.0 | 47.4 → 12.7 |
| Fear | −21.4 → −13.9 | 2.1 → 1.0 | 2.6 → 2.8 |
| Friend | −23.8 → −14.2 | 3.4 → 3.2 | 11.6 → 10.7 |
| Stranger | −25.7 → −16.3 | 11.3 → 4.3 | 49.9 → 12.7 |
| Hearth | −19.4 → −13.5 | 1.9 → 1.4 | 14.0 → 6.6 |

The music is now 6 to 10 dB louder and full at the game's levels. All 43 audio tests pass. But the loudness range and the accent contrast roughly halved: the continuous bed, the echo and the limiter made a flat wall of sound.

## Iteration 2 · Diagnosis: accents, dynamics, organic feel, folk and pirate

The owner listened to iteration 1: "the music lacks accents and changes of dynamics; I'd like it mixed with a folk, piratical feel; I don't know how to make the music feel more organic."

| # | Finding | Cause in the engine or the score | Remedy |
|---|---|---|---|
| O1 | No accents | A cell has no velocity: every note plays at the instrument's volume | Per-row accent patterns (`Layer::accents`), accented and ghost notes (`Cell::Acc`, `Cell::Ghost`) |
| O2 | No phrase dynamics | Nothing changes level across bars; intensity changes only with the game | Per-bar dynamics arcs (`Theme::dynamics`), interpolated within the bar |
| O3 | A rigid grid | Every note starts exactly on its tick | Swing (`Theme::swing`), the lilt of hornpipes and shanties; a deterministic human touch (`Theme::human`): small velocity changes, now and then a tick late, never early |
| O4 | Identical loops | 8 bars repeat note for note | A variation on every second pass (`Layer::alt`): fills, the crew's answer, a "hey!" stab |
| O5 | Every note re-attacks | No slurs | Legato (`Cell::Leg`) for fiddle and whistle runs |
| O6 | No folk timbres | Pulses only, with one reed per voice | Accordion musette: the same line on two voices, a sixteenth of a semitone or two apart (`Echo` with rows 0 and `detune`). Fiddle: the string table with slurs and a delayed vibrato. Whistle: the flute table with grace slides. Drone fifths like a bagpipe. Oom-pah bass. Stomps and claps on accents. |
| O7 | No folk forms | Themes were walks and loops | Hornpipe (Day), capstan shanty in 3/4 or 6/8 (Hearth, Night), drinking jig (Tavern), battle reel (Fear); call and response |

**Guards added:**
- `every_theme_breathes` checks that each theme has accent patterns on at least two layers, a dynamics arc, a variation and a human touch.
- `every_theme_has_a_loudness_range` renders 8 bars at the game's level. The loudest tenth of 100 ms windows must have at least twice the energy of the quietest tenth (3 dB).

**Coordinated:** one worker on the engine (ENG2), two on the score.

## Iteration 2 · Result, measured

`D:/Temp/music-wav-v4`. The music engine now has accents, bar dynamics with a glide between bars, swing, a human touch, legato, accented and ghost notes, a variation on every second pass, and the detuned unison of an accordion. All eight themes are rewritten in a folk and pirate manner:
- Day: a hornpipe with an accordion and oom-pah.
- Hearth: a 3/4 capstan shanty with a fiddle.
- Tension: a bagpipe drone under the ostinato.
- Fear: a battle reel.
- Tavern: a 6/8 drinking jig with a "hey!" stab.
- Night: a 3/4 sway with a whistle.
- Friend: a squeezebox playing the hearth motif.
- Stranger: a fiddle at the docks, with ghost notes.

| Theme | v3 → v4 at intensity 2: loudness range (dB) | v3 → v4 accent contrast | At the game's level: RMS (dBFS), loudness range (dB) |
|---|---|---|---|
| Day | 1.3 → 8.3 | 4.8 → 12.3 | −18.4, 8.2 |
| Night | 3.1 → 12.4 | 8.0 → 12.0 | −20.0, 10.8 |
| Tavern | 1.8 → 11.7 | 3.6 → 20.5 | −16.7, 12.0 |
| Tension | 2.0 → 7.2 | 12.7 → 5.0 | −17.7, 8.2 |
| Fear | 1.0 → 8.7 | 2.8 → 39.9 | −16.3, 7.5 |
| Friend | 3.2 → 5.8 | 10.7 → 8.5 | −17.3, 5.6 |
| Stranger | 4.3 → 9.0 | 12.7 → 16.2 | −21.0, 8.5 |
| Hearth | 1.4 → 10.3 | 6.6 → 7.9 | −18.1, 10.4 |

- **Loudness range:** in every theme it is 3 to 9 times what it was.
- **Accents:** they rose in six themes. Tension builds by dynamics rather than by hits. Friend is the gentlest.
- **Level:** the rewrite made Night and Stranger 8 dB quieter. The coordinator raised their instrument volumes by 2.2×, and Tension's by 1.3×. Across themes the level now spans 4.7 dB.
- **Tests:** `cargo test -p audio` 53 passed; Clippy clean; no floating point.

**Not checked:**
- **The director's raised levels:** checked afterwards. Once the other session fixed its build, `cargo test -p app-game music::` passed 11 of 11.
- **Listening.** Nobody has listened yet.

**Open for iteration 3, after the owner listens:**
- Whether the pirate flavour is strong enough, or too strong for Night and Friend.
- Whether the swing (2 ticks of 6) is right for the hornpipe.
- Whether Friend needs more accent.

See also [the music knowledge](music-knowledge.md): chiptune craft, percussion recipes and a signature sound.

## Iteration 3 · Diagnosis: why the music sounds monotonous

The owner: compared with Japanese anime and game songs, our music has far fewer accents, fills and inserts, and feels monotonous. The comparison is about arrangement technique only; no melody is to be borrowed.

Measured on the score files (bars of each layer; "rhythm" ignores pitch; "odd row" is the share of note starts off the eighth-note grid, a rough measure of syncopation):

| Theme | Drums: distinct bars of 8 | Bass and bed: distinct rhythms | Lead: odd-row starts |
|---|---|---|---|
| Day | 1 (alt 3) | 1 | 3% |
| Fear | 1 (alt 3) | 1 | 49% (straight sixteenths) |
| Friend | 1 | 1 | 6% |
| Hearth | 1 (alt 2) | 1 | 0% |
| Night | 1 | 1 | 0–6% |
| Stranger | 1 | 1 | 28% |
| Tavern | 1 (alt 3) | 1 | 37% (6/8, mostly meter) |
| Tension | 3 (of 6) | 2–3 | 0% |

What this means:

1. **One-bar ostinati.** In every theme the drums, the bass and the chord bed repeat a single rhythm for the whole loop; only the pitch follows the chords. Three of the five or six voices are a one-bar loop, so the ear hears a one-bar loop.
2. **Accents are a fixed metric grid.** Each layer has one 16-step accent table applied to every bar, so the strong beats are strong the same way every bar. Accent then reads as meter, not as event.
3. **No syncopation.** Leads in Day, Friend, Hearth, Night and Tension start almost every note on the eighth grid; nothing anticipates the bar line.
4. **No ensemble hits.** No place where all voices strike the same off-beat together and then stop (a "kime"), no stop-time, no break.
5. **No form.** Each theme is one 8-bar section (about 17 s at 112 BPM) followed by its alt; no intro, no build, no chorus that lifts, no turnaround that announces the return.
6. **Slow, even harmonic rhythm.** One chord per bar, never changing early, never two in a bar, no secondary dominant leading into a chord.
7. **Fills only on every second pass, only in the drums, only in one bar.**

Techniques common in Japanese anime and game songs (arrangement conventions, documented by the genre's own vocabulary) that address each point:

- **Kime (キメ):** composed tutti hits: all voices play the same rhythm, often syncopated, for one or two beats, usually at the end of a 4- or 8-bar phrase, sometimes followed by a rest of a beat.
- **Kui (食い), anticipation:** the chord change, the bass and the melody's first note arrive an eighth or sixteenth before the bar line, so the music leans forward.
- **Section form A-melo, B-melo, sabi (chorus):** A is low and sparse, B builds (rising bass, snare on every beat, rising register), the chorus opens with a crash and the widest register; an instrumental hook as intro and interlude.
- **Fills every 4 bars** (small) and **every 8 bars** (big), across drums, bass runs and lead pickups, not only drums.
- **Harmonic drive:** two chords per bar in places, secondary dominants, the "royal road" type of progression (IV-V-iii-vi) in the chorus, a last-chorus modulation up a step.
- **Busy, syncopated bass:** octave jumps and eighth-note drive in the chorus, sparse root notes in the A section.
- **Countermelody hits:** brass-like stabs that answer the melody in its rests (call and response inside the band).
- **Rhythmic density changes by section,** not by intensity layer alone.

Proposed for iteration 3, all within the current engine except where marked:

- Write drums, bass and bed as 4- and 8-bar phrases, not one bar: bar 4 varied, bar 8 a fill; bar 8 of the alt pass a bigger fill.
- Allow accent tables to span a phrase (64 or 128 rows) instead of one bar, so a syncopated kime can be accented in every voice at once. Engine change: accent tables longer than a bar (the index simply wraps by length).
- One kime per theme at each 8-bar end in Day, Tavern, Fear and Friend; stop-time (one beat of silence before the downbeat) in Fear and Tavern.
- Anticipated chord changes (the bed and the bass moving a sixteenth early) in at least half of the bar changes in Day, Friend and Tavern.
- Longer forms for the themes heard longest (Day, Tavern): A (8 bars) + B (8 bars, a build) + a chorus (8 bars), about 50 s, with the alt pass as the second chorus. Engine: rows longer than 128 are already allowed; the tests check nothing that limits length.
- Lead pickups on odd rows into every phrase; target at least 15% odd-row starts in Day, Friend, Hearth and Night.
- A new measure in the theme tests: drums and bass must have at least 3 distinct bars per 8, and the lead at least 10% odd-row starts (Fear and Tension excepted where noted).

## Iteration 3 · Result, measured

Engine (ENG3):
- four new cells: `Late`, `Roll`, `Grace`, `Thump`;
- phrase-long accent tables, which already worked because the accent table loops by its own length;
- a new theme test, M8 `every_theme_varies_across_the_phrase`.

Every theme was rewritten (SCORE3, four workers):
- Day and Tavern now run 24 bars: A sparse, B a build, then a chorus that opens on a crash, with the alt pass as a second chorus.
- Every theme that moves has a kime at its phrase ends. Fear's kime is followed by a beat of silence; Night and Tension swell or thin out instead.
- Bass and bed anticipate most chord changes.
- Leads have pickups, `Late` pushes and `Grace` cuts.
- `Thump` gives stomps and bodhrán bodies, and `Roll` gives claps and rolls.

| Theme | Loop (bars) | Drum bars distinct (was) | Bass rhythms distinct (was 1) | RMS dBFS | Loudness range dB | Accent p95/p50 |
|---|---|---|---|---|---|---|
| Day | 24 | 14 of 24 (1 of 8) | 16 | −19.3 | 9.5 | 5.0 |
| Tavern | 24 | 13 of 24 (1 of 8) | 8 | −16.6 | 11.7 | 5.9 |
| Fear | 8 | 8 (1) | 8 | −16.8 | 7.8 | 4.0 |
| Friend | 8 | 7 (1) | 6 | −18.4 | 10.8 | 5.1 |
| Hearth | 8 | 8 (1) | 7 | −19.7 | 9.0 | 4.1 |
| Night | 8 | 8 (1) | 5 | −20.1 | 8.5 | 3.1 |
| Stranger | 8 | 8 (1) | 6 | −20.7 | 9.0 | 4.7 |
| Tension | 6 | 6 (3 of 6) | 6 | −18.5 | 8.4 | 4.2 |

The `game-<name>.wav` files now cover two full passes of the loop: Day 103 s, the rest 24–44 s. All levels are within 4.1 dB of each other.

Checks:
- `cargo test -p audio`: 58 passed.
- Clippy: clean.
- `cargo test -p app-game music::`: 11 passed.
- Not checked: listening. The WAV set is in `D:\Temp\music-wav-v5`.

Open for the owner's ear:
- whether the kimes land, or sound like mistakes;
- whether Day's 24-bar form feels like a song;
- whether `Thump` stomps read as feet and drums, or as bumps.
