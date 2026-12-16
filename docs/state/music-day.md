# music-day: the Day theme, rewritten as a calm tune

State on 2026-12-16. The Day theme (`crates/audio/src/themes/day.rs`) is a new tune: calm, slow,
singable, written to loop for an hour under reading. Nothing else in `crates/audio` changed.
Nobody has listened to it yet: Claude cannot hear. The numbers below are measured; the owner's ear
decides.

## The tune on paper (written before the rows)

C major (root 60), 4/4, 92 beats a minute, 16 rows a bar. 32 bars, 83.5 seconds a pass (it was 24
bars, 51 seconds); the second pass plays the `alt` rows (the same tune with other ornaments), so
167 seconds pass before anything repeats exactly.

Form AA'BA', 8 bars each, every section two phrases of 4 bars.

| Section | Bars | Chords, one bar each (two where a bar is split) |
|---|---|---|
| A | 1 to 8 | C, Am, F, G; C, Am, Dm G, C |
| A' | 9 to 16 | C, Am, F, G; C, Am, Dm G, C |
| B | 17 to 24 | F, C, F, G; Am, F, Dm, G |
| A' | 25 to 32 | as bars 9 to 16 |

The hook is the DAY cell C D E G A G (0 2 4 7 9 7) in the rhythm long, short, even, even, then a
held note: a dotted quarter, a late eighth, two quarters, a half note. Bar 3 answers it in the same
rhythm going down (A G F, then a third up). The hook is in bar 1 of all six A phrases.

The melody, C4 to E5 (MIDI 60 to 76). A dash holds the note, a dot is a rest, a small letter is the
late eighth.

| Phrase | Bar 1 | Bar 2 | Bar 3 | Bar 4 | Ends |
|---|---|---|---|---|---|
| A, first (bars 1 to 4) | C— d E G | A—— G · | A— g F A | G—— · · | open, on G over G |
| A, second (5 to 8) | C— d E G | A—— G · | A— g F D | E—— · · | half closed, on E over C |
| A', first (9 to 12) | C— d E G | A—— G · | A— g F A | G—— · · | open |
| A', second (13 to 16) | C— d E G | A—— C5 · | A— g F D | C—— · · | closed, on C over C |
| B, first (17 to 20) | A—— G A | C5—— · · | C5—— A C5 | D5—— · · | open, on D over G |
| B, second (21 to 24) | E5—— D5 C5 | A—— C5 · | D5—— C5 A | G—— · · | open, on G over G, back to the hook |

Bars 25 to 32 repeat bars 9 to 16. B starts at 0:42, the top note E5 is at 0:52, the hook is back
at 1:03, the second pass starts at 1:23.

Checked by reading before the rows were written, and now held by tests in `day.rs`:

- Range C4 to E5: 16 semitones, a tenth. 83 notes in 83.5 seconds: 1.0 note a second.
- Of the 83 moves from note to note (round the loop), 76 are a second or a third (92 %), 2 repeat
  the note, 5 are leaps: four times a fifth down from the phrase end G to the hook's C, once a
  sixth up from C into B. Every leap is followed by a second the other way.
- Every phrase ends on a note of two beats and then rests two beats. The lead is silent on 130 of
  512 rows (25 %).
- The melody has no B and never moves by a semitone, so the lead and its echo are never a semitone
  apart. F sounds only over F, Dm and G; E never over F or Dm.

The accompaniment: the bass plays roots and fifths in half notes and quarters (F2 to G3). The bed
is a soft electric piano (the harmonic bell, duty 3) that plays one chord tone a beat, a slow broken
chord, always at or under the lead, and answers the lead in its rests with a short rise. The
percussion (level 2) is a soft low thump on one and a slow-attack shaker on two and four; there is
no snare. The countermelody (level 3) is a clarinet-like table wave in long slurred notes under the
lead that moves when the lead rests. The off-beat eighths of the lead, the piano and the shaker are
all two ticks late: that is the light swing (the theme's `swing` is 1, for the sixteenths).

## Three decisions made by the numbers

**The lead's wave.** Rendered at game level with each allowed wave (an earlier mix, same notes):

| Lead wave | Centroid Hz | Above 2 kHz % | Above 4 kHz % |
|---|---|---|---|
| triangle | 310 | 0.1 | 0.0 |
| table FLUTE | 331 | 0.1 | 0.0 |
| table ORGAN (chosen) | 364 | 0.1 | 0.0 |
| table STRING | 405 | 0.9 | 0.1 |
| square 50 %, attack 500 | 551 | 3.8 | 1.0 (and 3 dB louder) |

ORGAN is a fundamental, its octave at -6.5 dB and its twelfth at -13.6 dB, and nothing above: it
carries better than a triangle and has no partial above 2 kHz in this register.

**The echo.** A unison double (rows 0, detune 1, volume 90) beats 1 to 2.4 times a second on a held
note (6.25 cents at 262 to 659 Hz) and raised the peak from about 18700 to 20961. A delayed echo
changed no measured number against no echo (loudness range 5.9 to 6.3 dB, onsets 1.7 to 1.8 a second,
brightness the same). Counted in the score, an echo 3 or 4 rows late is never a semitone from any
voice; 5 or 6 rows late it is on 11 rows. Chosen: 3 rows (a dotted eighth), volume 48 of 255,
detune 0. Nothing in Day is detuned.

**Notes that cut notes.** The engine starts a note by replacing the one that sounds on that voice,
and the cut is a step in the wave: a click. Squares hide it; these soft waves do not. In the first
version the bed and bass alone had 40 such steps in 21 seconds, up to 4370 units (the two together
have an RMS near 2200). Now no note cuts another: the lead slurs (`Leg`) or lifts for a row before a
new attack, and bass, piano and reed release a row before their next note. The same render now has
8 small events, the largest 578, at note starts of the piano and the bass (their attacks are 40 and
160 samples), none at a cut. A test holds the rule in the score. The detector cannot judge the lead
or the reed (the steep edges of their table waves read as steps), so for those two the test is the
only check.

## Before and after

"Before" is main, rendered to `D:/Build/music-wav-now`; "after" is `D:/Build/music-wav-day`.

The score:

| | Before | After | Wanted |
|---|---|---|---|
| Tempo | 112 | 92 | 88 to 96 |
| Loop | 24 bars, 51 s | 32 bars, 83.5 s | 40 s or more |
| Lead range, MIDI | 70 to 96 (26 semitones) | 60 to 76 (16) | 60 to 79, 16 at most |
| Lead notes a second | 3.7 | 1.0 | 2.2 at most |
| Lead silent rows | 1.6 % | 25 % | 20 % or more |
| Seconds and thirds | 91 % | 92 % | 70 % or more |
| Leaps over a sixth | 2 | 0 | 0 |
| Semitone clash rows (harmony example) | 7.3 % at level 2, 9.8 % at level 3 | 0 at levels 1, 2 and 3 | 1 % at most |
| Clash rows on a beat | 9 and 15 | 0 | 0 |
| Notes outside the scale | 3.5 % | 0 of 605 (level 1), 0 of 745 (level 3) | 0 |

The sound, by `measure.py` and `spectrum.py`:

| File | RMS dBFS | Peak | Clip % | Range dB | Accent | Centroid Hz | Above 2 kHz % | Above 4 kHz % | Onsets a second |
|---|---|---|---|---|---|---|---|---|---|
| before: game-day.wav (level 2) | -19.3 | 26461 | 0 | 9.5 | 5.0 | 871 | 11.9 | 3.5 | 3.6 |
| before: theme-day-i1.wav | -22.5 | 19540 | 0 | 7.6 | 4.0 | 632 | 6.9 | 1.6 | 3.4 |
| after: game-day.wav (level 1) | -19.5 | 20927 | 0 | 8.6 | 3.0 | 403 | 0.1 | 0.0 | 1.9 |
| after: theme-day-i0.wav | -23.4 | 12214 | 0 | 10.6 | 5.1 | 245 | 0.0 | 0.0 | 1.8 |
| after: theme-day-i1.wav | -19.9 | 20105 | 0 | 8.4 | 2.8 | 366 | 0.1 | 0.0 | 2.0 |
| after: theme-day-i2.wav | -19.7 | 21870 | 0 | 8.0 | 3.1 | 381 | 0.5 | 0.2 | 2.3 |
| after: theme-day-i3.wav | -19.1 | 22718 | 0 | 6.6 | 3.0 | 376 | 0.4 | 0.1 | 2.3 |
| wanted, at game level | -18 to -21 | 27000 at most | 0 | 5 to 12 | | | 5 at most | 1.5 at most | 2.5 at most |

What each level adds (one render minus the one below it, first 8 bars): bed and bass -23.4 dBFS,
the lead and its echo -22.7, the percussion -34.0, the reed -28.4. Read back from the audio, the
lead's plain notes are within 5 cents of their pitch (the step of the measure).

## How it is tested

`cargo test -p audio`: 71 tests, all pass; Clippy is clean. M1 to M8 in `themes/mod.rs` are
untouched and pass. Nine new tests in `day.rs` hold the tune to the brief: the melody's range,
moves and leaps; phrase ends, rests and note rate; the hook in every A and its answer; vibrato only
on notes of two beats; no semitone between any two voices on any row of both passes, the echo
included, and every note in C major; bass and piano on their chords; the piano and the reed under
the lead; no note cutting a sounding one; the levels, tempo, lead wave, echo and bell duty.
`gate.ps1` was not run (it writes to `D:\Temp`); it would run the same two commands for this crate.

## Listen to

- `D:/Build/music-wav-day/game-day.wav`: both passes at the game's level 1, 2 minutes 47.
- `D:/Build/music-wav-day/theme-day-i0.wav` to `theme-day-i3.wav`: bars 1 to 8 at each level.
- Against `D:/Build/music-wav-now/theme-day-i1.wav` and `game-day.wav` (the old tune).

What to listen for:

1. Can you hum the hook after one pass, and does it still please on the fourth?
2. Is 1 note a second calm or sleepy? It can go to 96 beats a minute (`bpm`) with no other change.
3. The vibrato on the nine phrase-end notes is the engine's: 37 cents each way, 4.6 times a second
   at this tempo. If it wobbles, change `V(` to `N(` on those notes in the `LEAD_` phrases; the
   reed alone carries the 12 ornaments test M1 asks for.
4. The lifts: the lead stops for a sixteenth before the late eighth and before each phrase-end
   note. Does the line still sing, or does it sound chopped?
5. Level 0 (piano and bass alone): pleasant on its own? Level 2: is the shaker soft enough, the
   thump audible? Level 3: does the reed crowd the piano (they share G3 to G4)?
6. On small speakers the bass (87 to 196 Hz) is weak and half the energy of the bed is below
   150 Hz: does the tune keep its harmony there?

## Not checked, and left

- Not checked: listening. Every statement about how it sounds is from numbers.
- Not checked: that the tune resembles no known tune. It was built from the DAY cell and the chord
  plan, not from a remembered melody, but a rising pentatonic figure is common; the owner's ear
  judges.
- Accent contrast is 3.0 at game level (2.8 over the first 8 bars); the listen skill wants 3 to 10.
  A calm tune sits at the low edge by design.
- music-score rule 4 (bass and bed change chords a row early) is not followed: the brief asks for
  bass in half notes and quarters, and an early bass note is how the old Day got its clashes.
- `LOG.md` was not written (the skill asks; it is not this packet's file).
- The stinger keeps its notes and length; only its bell is now the harmonic one (duty 2). Its five
  quick notes still cut each other.
- The bass has no `alt`; the second pass varies the lead, the piano and the percussion.
- `game_level(Day)` is copied in three places (themes/mod.rs, listen.rs, harmony.rs); app-game's
  own tests still name level 2 for Day. Not touched.
