# Music: the house sound, the rules, the targets

The score is code: `crates/audio` (integer synth, sequencer, eight themes in `themes/`), steered by `app-game/src/music.rs`. Claude cannot hear; the numbers and the owner's ear are the judges. Skills: `music-score` writes, `music-listen` measures. Gameplay side: [gameplay.md](gameplay.md#sound).

## Engine

22050 Hz, 8 voices (0 to 5 music, 6 and 7 effects: stingers, steps, blips), 6 ticks per row, one tick = 2.5/BPM s. Cells (`score.rs`): `Hold`, `Off`, `N`, `Arp`, `Vib`, `Slide`, `Leg`, `Acc`, `Ghost`, `Late`, `Roll`, `Grace`, `Thump`. A `Layer` has a voice, a lowest intensity (0 to 3), an instrument, rows (a whole number of bars), an `Echo`, `accents` and `alt` rows for every second pass. A `Theme` has bpm, meter, root, layers, stinger, `swing` (0 to 3 ticks), `dynamics` per bar and `human`. Waves: pulse (duty 0 to 3, `sweep`), triangle, noise, metal, 32-step tables, pluck, FM bell (duty 1 to 3 are harmonic). Integers only; no samples, no reverb (decision 24).

## House sound

Five habits, every theme uses all in its own proportion: a musette pair (pulse lead doubled by an echo, detune 0 to +-2 sixteenths); a triangle bass that bounces octaves and runs into chord changes; folk percussion on voice 3 (noise hats and snares at MIDI 96 or above, `Thump` for stomps, bodhran and kick, `Ghost` between hits, `Roll` for claps and shakes), continuous strokes shaped by accent and omission; one echo setting per theme; a closing gesture (bell, breath, or a kime: all layers strike the same off-beat rows, then a rest). Day is the exception by design: soft table waves, a harmonic-bell piano, no snare.

## Themes

| Theme | Key and form | bpm | Plays |
|---|---|---|---|
| Day | C major, 4/4, 32 bars AA'BA', hook 0 2 4 7 9 7, lead C4 to E5 | 92 | outdoors by day |
| Night | A Dorian, 3/4, whistle over a drone | 72 | 21:00 to 05:00 |
| Tavern | D, 6/8 jig, 24 bars, A B chorus | 138 | inside the tavern |
| Tension | E Phrygian, figure 0 1 3 7 8 7 | 100 | town mood 40000 or more |
| Fear | battle reel, 8 bars, tritone | 160 | a fright; 6 s with its stinger |
| Friend | F Lydian | 104 | not asked for |
| Stranger | A Aeolian | 88 | not asked for |
| Hearth | D major, 3/4, motif 0 4 7 9 7 4 2 0; stinger is the dinner bell | 84 | the bell only |

Day, measured at game level 1: range 16 semitones, 1.0 note a second, 25 percent of rows silent, no semitone between any two voices, no note cutting a sounding note; RMS -19.5 dBFS, peak 20927, range 8.6 dB, accent 3.0, nothing above 2 kHz (0.1 percent). Its second pass differs, so 167 s pass before an exact repeat.

## Director

`app-game/src/music.rs` reads the situation each frame and orders themes. Wish order: Fear, Tension, Tavern, Night, Day. A calmer wish must hold 3 s (`SETTLE_FRAMES`) before it replaces the current theme; Fear comes and goes at once. Change lands on a beat (to Fear, Friend, Stranger), a bar (from Fear, or when either theme is not calm), or a phrase of four bars (between Day, Night, Tavern, Hearth) (`quantum_for`). Intensity rises at once and falls after 3 s: Day 1, 2 at mood 20000, 3 at 30000; Night 1, 2 at 20000; Tension 1, 2 at 50000, 3 at 60000; Fear 3 stepping down every 3 s; Tavern 2. A talk changes no theme: the music ducks to half (`TALK_DUCK`). The speech blip sounds for the player's own lines only. Rests: after 75 s of music, at the next end of the loop it fades for 40 to 80 s (from the seed and the count of rests), then restarts from bar 1; Tension and Fear end a rest and take none. Open: where Friend, Stranger and Hearth should play.

## Rules that keep it clean

- `sounds_clean` (`themes/mod.rs`): noise and metal at MIDI 96 or above (lower sounds like farting); pulses at 55 or above with attack at least 40 samples; a narrow pulse never slides down; bass and tables at 36 or above; plucks and bells at 48 or above; a thump at 24 or above. Voices 0 to 5 only; at most 6 layers, echo voices count.
- Tests M1 to M8: every theme sounds at least 3 voices at its level and 4 at intensity 3, has 12 ornament cells, adds a layer at two of the steps 1 to 3, has two accented layers, bar dynamics spread 50, an `alt`, `human` above 0, a 3 dB loudness range, and no one-bar loops (M8: distinct bars in drums and bass, phrase-long accents, 10 percent of lead notes off the grid except Tension and Fear).
- A note must not cut a sounding one on soft waves (the cut is a click): slur with `Leg` or release a row early.
- Never quote or imitate an existing tune. Each theme has a leitmotif cell; motifs vary one axis at a time (rhythm, instrument, swing, mode, octave, truncation for stingers).

## Conventions

`Arp` one tick a step (triads 0,4,7 or 0,3,7; open fifths 0,7,12). `Vib` after two plain rows, on long notes only. `Slide` for entries, at most a row, never on bass. `Leg` on the second note of a slur. `Acc` on the downbeat and the pull, `Ghost` on off-beats and pickups. Echo: 3 rows, level about 20 to 55 percent, never reverb. Ornaments: cut (a grace a step above), tap (below), roll (five notes), different on each pass. Ranges (MIDI): bass 28 to 48, bed 55 to 72, lead 67 to 91 (Day 60 to 76), counter-line at least a third below the lead. Two same-timbre voices within a third muddy each other.

## Starting values

Derived by craft, not measured; tune by ear. Units: samples, MIDI, volume 0 to 255.

| Hit | Recipe |
|---|---|
| Kick | triangle slide 52 to 36, decay 2400, vol 255; click short noise MIDI 100 |
| Snare | long noise MIDI 108, decay 2650, vol 230, plus triangle body 55 to 50 |
| Ghost snare | long noise 108, decay 1100, vol 80 |
| Hat closed, open | short noise MIDI 120, decay 550 or 5500, vol 125; accent cycle 100, 70, 85, 70 percent |
| Bodhran open, damped | triangle slide 46 to 43, decay 3500, vol 200 plus noise click; damped 50 to 48, decay 1300 |
| Stomp | triangle slide 34 to 28, decay 1760, vol 255 |
| Clap, tambourine | short noise bursts 6 to 13 ms apart (`Roll`), tail 1760 to 2600 |
| Crash | long noise MIDI 118, decay 26000, section boundaries only |
| Bell | FM, decay 26000, vol 140; phrase-end ring |

Grooves (row = 16th unless noted): hornpipe 4/4, swing 9/3, tipper `X g x g X g x g`, stomp rows 0 and 4; jig 6/8 at 110 to 138, tipper `X . g . g . x . g . g .`, stomp 0 and 6; reel at 120 to 140, tipper `X g x g X g x X`, kick 0 and 4; capstan shanty 6/8 at 80 to 100, swing 7/5, stomp on 0, clap on 6. X accent, x normal, g ghost.

Ladder: level 0 no drums or one soft stomp every two bars; 1 tipper stream and stomp; 2 add tambourine or hat, rim backbeat, echo; 3 add snare or clap, kick, toms in the last beats of every fourth bar, a crash at the section change. With six music voices, percussion costs two.

## Targets

- RMS at game level -16 to -21 dBFS, all themes within about 5 dB; peak at most 27000 (-1.7 dBFS); clip 0.
- Loudness range (100 ms windows, p90 over p10) 5 to 12 dB; under 4 is flat.
- Accent contrast (10 ms windows, p95 over p50) 3 to 10; under 2.5 has no accents, over 15 is spiky.
- Levels against the lead at 0 dB: counter -4, musette partner -3, bed -8, echo -5 and -10, bass -2, drone -10, kick -1, snare -3, closed hat -10, ghosts -12. Noise sits about 3.7 dB below a pulse at equal volume. 30 Hz high-pass, 11 kHz low-pass, kick and bass centred, a one-bar breath before a re-entry.

## Not checked

Listening: no one has heard the rests, the duck, the buttons or the Day tune in the running game. Resemblance to a known tune is the owner's ear.
