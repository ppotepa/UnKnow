# Music · implementation graph

**A plan, 2026-12-14. Nothing in it is built.** It turns [Foundation §13.6](FOUNDATION.md#136-sound) into packets that a coordinator hands to smaller agents, in an order given by a graph. It does not need to be perfect: the first gate is a pair of WAV files the owner listens to, and the plan may change after it. Decisions are in [Foundation §19](FOUNDATION.md#19-decisions) (decision 39 lifts decision 25 for music).

**What is wanted.** Music that follows play the way layered game scores do: eight leading motifs, each with its own tempo and mode. The music moves between them smoothly, or quickly when play demands it (a fright, a familiar face). The sound is chiptune: pulse, triangle and noise voices, made by our own code. Only the technique is borrowed from existing games. No melody, pattern or arrangement is copied (AGENTS rule 9).

**First result — HEAR.** The `audio` crate renders two themes (Town day and Fear) and the transitions between them to WAV files, without the game. The owner listens before anything else is written.

**Full result — PLAY.** All eight themes play in the game. A director reads the game's state and picks the theme and its intensity. The music changes on the beat or the bar, never with a click, and never flaps back and forth.

## Progress

| Packet | State (2026-12-14) | Checked by the coordinator |
|---|---|---|
| API | done: `synth`, `seq`, `score`, `themes`, `music` modules with their public types | the crate builds; the game unchanged |
| SYN | done: 6 voices, peak 5,400 a voice, pulse duty, ADSR, pitch in 1/16 semitone, gain ramps | 6 new tests; old tests unchanged |
| SEQ | done: 16.16 fixed-point clock, tempo glides, meter, boundaries | 8 tests; 100 bars at 120 BPM exactly 4,410,000 samples |
| FMT, SCORE | done: all eight themes at once, written by two workers; the HEARTH cell is quoted by Friend, the DAY cell bent into Tension and Fear | `every_theme_is_well_formed` |
| DIR | done: `app-game/src/music.rs`, a pure director, plus `situation()` reading the game | 9 tests |
| MIX, WAV | done: `audio::Music`, `examples/listen.rs` | 29 audio tests; 34 WAV files, loudness rises with intensity in every theme |
| HEAR | skipped by the owner's word ("it need not be perfect"); the WAV files wait for listening | |
| WIRE | done: `Sound` in `main.rs`; steps on voice 4, speech blips on voice 5, `ambient` no longer used | app-game 203 passed, 2 failed in `demo_tests` (book and clicks, from screen work elsewhere); not played with sound yet |
| DEV | not done | |
| ROUND 2 (after [research](music-research.md)) | done: PolyBLEP pulse, five wave tables, Karplus–Strong pluck, FM bell, short-mode noise, DC block and low-pass on the mix; all eight themes rewritten against the catchy checklist; `sounds_clean` guards F1–F6; `timbres.wav` | 35 audio tests; Clippy clean; 35 WAV files. Energy above 6 kHz fell in every theme (aliasing and hiss); the share below 300 Hz rose where the bass moved from inaudible 41–49 Hz into 65 Hz and above. Not yet listened to by the owner |

Known simplifications: a fright is read from the player's anxiety (at least half), not from the shock itself; the title is the first 4 s of a run; `--music 0` is not added (use `--mute 1`); Night's echo is the same note repeated, not a quieter copy; a click test with a limit of 4,000 could not hold, because square edges already step 11,377, so it compares with the steady state instead.

Listen: `cargo run -p audio --release --example listen -- --out DIR` writes the eight themes at four intensities, `walk.wav` (Day → Fear → Day → Friend → Day → Night) and `stingers.wav`.

## 1. Rules the whole graph keeps

| | Rule | How it is checked |
|---|---|---|
| M1 | `audio` stays integer only, `#![forbid(unsafe_code)]`, with no outside crates, clock, files or threads. The example that writes WAV files is the only code that touches files, and it is not part of the game binary. | Clippy; a search for `f32`/`f64` in `crates/audio/src`. |
| M2 | The same calls give the same samples. Rendering in one call equals rendering in chunks of any size. | Tests of SYN, SEQ and MIX. |
| M3 | Music never changes the simulation. The director only reads the game's state. | The domain and session digests of a scripted play are the same with `--mute 1` and without. |
| M4 | No click: every change of a voice's gain ramps over at least 64 samples, and a cut note releases. | A test that measures the largest jump between neighbouring samples around each transition. |
| M5 | Nothing clips by wrapping. All voices at full volume stay within i16. | A test with every voice at peak. |
| M6 | A change asked for "now" sounds within 150 ms; on the beat within one beat; on the bar within one bar. | Tests of MIX over the sample positions of each change. |
| M7 | Music data is small: all eight themes together under 8 KB in the binary. | `scripts/size.sh` before and after. |

## 2. The eight themes

The owner accepted this list on 2026-12-14. Keys, tempos and modes are a first proposal for the composer packet, to be changed after listening.

| Id | Theme | Plays when | Character | Mode, tempo | Layers 0 → 3 |
|---|---|---|---|---|---|
| T1 | **Town day** | outdoors, 06:00 to 20:00, nothing else asks | open, walking pace | major (Mixolydian colour), 112 | bass · + soft drums · + lead · + counter-melody |
| T2 | **Night** | outdoors, 21:00 to 05:00 | sparse, quiet | Dorian, 76 | triangle pad · + slow arpeggio · + echo lead · (no drums) |
| T3 | **Tavern** | the player is in the tavern | jig, warm, crowded | major, 6/8, 132 | bass · + off-beat chords · + lead · + noise percussion |
| T4 | **Tension** | the town's mood is high, or a shock is in the news | uneasy pulse | Phrygian, 100 | low pedal · + ticking noise · + minor-second figure · + full drums |
| T5 | **Fear** | a fright near the player (F3 today); combat later, when the game has it | fast, driven | minor with a tritone, 156 | drums · + driving bass · + stabs · + lead |
| T6 | **Familiar face** | a conversation with someone the player recognises (`Known::recognised`) | warm, quotes the Hearth motif | Lydian, tempo of the theme it interrupts | pad · + bass · + motif |
| T7 | **Stranger** | a conversation with someone not recognised | questioning, sparse | Aeolian, 92 | pad · + bass · + motif with open endings |
| T8 | **Hearth** | the title or start of a run; the evening dinner bell as a stinger | the home motif, the leitmotif others quote | major, 96 | full arrangement; a 2-bar stinger version |

**Intensity** is a number 0 to 3 for each theme: how many layers sound. It is the vertical axis. Changing the theme is the horizontal axis. Tension and Fear use intensity the most; Night stays at 0 to 2.

**Leitmotifs.** Each theme has one or two motif cells (2 to 8 notes). T6 quotes T8; T4 is T1's motif bent into Phrygian; T5 is T4's figure doubled in speed. This is what makes the eight sound like one score.

**Seed and locality** choose the root of the key (as `ambient` does today) and small variations of the cells, so towns sound related but not the same.

## 3. How the music moves

| From → to | When the change lands | How |
|---|---|---|
| anything → Fear | the next beat | an impact stinger at once on the effect voice; tempo jumps; layers 0 to 2 enter together |
| Fear → calmer | after 6 s with no fright, at the end of a bar | tempo glides over 2 bars; layers leave one per bar |
| walking theme → Familiar face / Stranger | the next beat | the current theme ducks to layer 0 for one bar, then switches; T6 keeps the tempo of the theme it interrupted |
| conversation ends | the end of a bar | the theme from before the conversation returns at the intensity the state asks for |
| Day ↔ Night, entering or leaving the tavern | the end of a 4-bar phrase, at most 4 s | crossfade over one bar; tempo glides |
| intensity up | the next beat | the new layer enters with a short ramp |
| intensity down | the end of a bar, and only after it has been lower for 3 s | the layer fades over a bar |
| dinner bell | at once | T8's stinger on the effect voice; the theme ducks for its length |

**Against flapping.** The director's wishes go through a hold: rising is fast, falling is slow, and a theme must play for at least 2 bars before a calmer one replaces it. Fear and a conversation start are the only "now" changes.

## 4. Build order

An arrow means the upstream packet's interface and tests must be in the tree before the downstream packet is integrated. Branches with no arrow between them can be built at the same time. The diamond is the owner's listening gate.

```mermaid
flowchart TD
    API["API · Types of score, sequencer and mixer"]
    SYN["SYN · Synth v2: duty, envelopes, vibrato, arpeggio, slide, gain ramps"]
    SEQ["SEQ · Sequencer: fixed-point tempo, rows, bars and beats"]
    FMT["FMT · Score format and the first two themes (T1, T5)"]
    MIX["MIX · Music engine: layers, quantised switches, stingers, glides"]
    WAV["WAV · Example that writes themes and transitions to WAV"]
    HEAR{"HEAR · The owner listens"}
    SCORE["SCORE · The other six themes and the motif links"]
    DIR["DIR · Director: game state to theme and intensity"]
    WIRE["WIRE · Into the game loop; effects on their own voices"]
    DEV["DEV · Overlay line and keys to force a theme"]
    QA["QA · Tests M1 to M7, size, a person playing"]
    API --> SYN
    API --> SEQ
    API --> FMT
    SYN --> MIX
    SEQ --> MIX
    FMT --> MIX
    MIX --> WAV
    WAV --> HEAR
    HEAR -->|keep| SCORE
    HEAR -->|change| SYN
    HEAR -->|change| FMT
    API --> DIR
    MIX --> WIRE
    DIR --> WIRE
    SCORE --> WIRE
    WIRE --> DEV
    WIRE --> QA
    DEV -.-> QA
```

| Integration point | What can run in parallel | What must be demonstrated |
|---|---|---|
| Contracts | API by the coordinator | The types compile; every packet below knows its interface. |
| Foundations | SYN, SEQ, FMT and DIR: four lanes with no shared file | Each passes its own tests. The game is unchanged. |
| Prototype | MIX, then WAV | Two themes and six transitions as WAV files under `target/music/`. |
| Gate | HEAR | The owner says keep, or what to change. |
| The score | SCORE alone (it is mostly data) | All eight themes render to WAV and are listened to. |
| The game | WIRE, then DEV and QA | Music follows play; digests unchanged by sound (M3). |

## 5. Packets

### API · contracts (coordinator)

**Where** — `crates/audio/src/lib.rs` (module declarations and public types only).

New modules in `audio`: `synth` (today's `Synth`, extended), `seq`, `score`, `music`. Today's `footstep`, `blip` and `ambient` stay until WIRE replaces `ambient`.

```rust
/// What the game asks of the music.
pub struct Cue { pub theme: ThemeId, pub intensity: u8 /* 0..=3 */, pub stinger: Option<StingerId> }
/// When a change lands.
pub enum Quantum { Now, Beat, Bar, Phrase }
/// The music: a sequencer over a score, mixing layers into the synth's music voices.
pub struct Music { /* private */ }
impl Music {
    pub fn new(seed: u64) -> Self;
    /// Asks for a theme and intensity. The engine chooses the quantum from the table in §3
    /// unless `at` is given.
    pub fn cue(&mut self, cue: Cue, at: Option<Quantum>);
    /// Writes the next samples of music alone.
    pub fn render(&mut self, out: &mut [i16]);
    /// Theme, intensity, bar and beat now: for the overlay and tests.
    pub fn now(&self) -> Playing;
}
```

**Voices.** Four music voices as Foundation §13.6 has them (pulse, pulse, triangle, noise) plus two effect voices for steps, blips and stingers. Six voices at the old peak would clip, so the peak per voice drops to about 5,400, or the mix gets a fixed soft limiter; SYN decides and documents which.

### SYN · Synth v2

**Where** — `crates/audio/src/synth.rs`. **Model** — a strong one: numerics.

- Pulse duty 12.5, 25, 50 and 75 per cent.
- An envelope per note: attack, decay, sustain level, release, in ticks of the sequencer.
- Vibrato (depth, speed), arpeggio (up to 3 offsets cycled per tick), slide to a pitch over ticks.
- A gain per voice with a linear ramp (M4).
- Fine pitch: the phase step table at 1/16 of a semitone, so vibrato and slides are smooth.

**Tests** — today's tests still pass; duty changes the ratio of high samples; release ends in silence; a gain ramp has no jump above the limit of M4; chunking (M2); peak (M5).

### SEQ · Sequencer

**Where** — `crates/audio/src/seq.rs`.

- Tempo as BPM × 256. Samples per tick in 16.16 fixed point with an accumulator, so tempo never drifts. 6 ticks per row, 4 rows per beat by default; 6/8 themes use 3 rows per beat.
- A pattern: rows of (note, instrument, effect). Effects: arpeggio, slide, vibrato, volume, cut.
- Positions: tick, row, beat, bar, phrase. A query "samples until the next beat / bar / phrase".
- A tempo glide from one BPM to another over N beats.

**Tests** — at 120 BPM one bar is exactly 44,100 samples over 100 bars; a glide arrives at its tempo on its beat; the boundary query is right across a tempo change.

### FMT · Score format and the first two themes

**Where** — `crates/audio/src/score.rs` and `crates/audio/src/themes/`. **Model** — a strong one: this is composing.

- A theme: root offset, mode, BPM, meter, a chord loop, motif cells, and four layers. A layer: one voice's pattern per section, and the instrument (wave, duty, envelope).
- Sections: A and B of 4 or 8 bars, and a 1- or 2-bar stinger.
- Compact constant arrays; one byte per row cell where possible (M7).
- T1 Town day and T5 Fear in full, written for this game. No melody from any existing work.

**Tests** — every pattern's length fits its meter; every pitch lies in the theme's mode except notes marked as passing; data size reported.

### DIR · Director

**Where** — `crates/app-game/src/music.rs` (new). It depends only on the `Cue` types from API, so it can be built before MIX.

- Reads: the conversation and its partner (`game.conv`, `Known::recognised`), the room the player is in (tavern), the hour, the mood level the ambient line uses today, frights and shocks near the player, the dinner bell of the demo, the title or start of a run.
- Gives a wished `Cue` each frame. Order of precedence: Fear > conversation > Tension > place (tavern) > time (night, day).
- The hold of §3 against flapping.

**Tests** — scripted states give the expected cue; a fright raises Fear within one frame; Fear falls back only after its hold; a conversation with a recognised person gives T6 and with a stranger T7; alternating states every frame do not alternate the cue.

### MIX · Music engine

**Where** — `crates/audio/src/music.rs`.

- Plays the current theme's layers at their gains; changes of intensity follow §3.
- A pending switch waits for its quantum. At the switch: tempo glide, new theme from its section A, a crossfade over the given length.
- A stinger plays at once on an effect voice; the theme ducks for its length.
- T6 takes the tempo of the theme it interrupts; returning restores the old theme at its bar.

**Tests** — M4, M6; a switch asked for on a bar lands on the first sample of the next bar; three cues inside one beat produce one switch, to the last one asked for.

### WAV · Listening example

**Where** — `crates/audio/examples/listen.rs`.

`cargo run -p audio --example listen -- --out target/music` writes, at 22,050 Hz mono, 16-bit:

- each theme at intensity 0, 1, 2 and 3 for 16 bars;
- a scripted walk: Day → Fear (now) → Day (after the hold) → Familiar face → Day → Night;
- each stinger.

### HEAR · The owner listens

The owner listens to the WAV files. The answer is "keep" or a list of changes. Changes go back to SYN or FMT; nothing after HEAR starts before "keep".

### SCORE · The other six themes

**Where** — `crates/audio/src/themes/`. T2, T3, T4, T6, T7 and T8, with the motif links of §2. Same tests as FMT. All eight render through WAV, and the owner listens to them.

### WIRE · Into the game

**Where** — `crates/app-game/src/main.rs` (the audio part of the loop and `cues`).

- `Music` renders the music voices; steps and blips go to the effect voices; `ambient` is removed.
- `--mute 1` still opens no device. A new `--music 0` keeps effects without music.
- The director runs once per frame; the render loop stays as it is (about 0.1 s queued).

**Tests** — M3: digests of the demo plays equal with and without sound; `--frames` runs end.

### DEV · Developer aids

**Where** — the F2 overlay and the key handling of `app-game`.

The overlay shows theme, intensity, bar and beat, and the pending switch. With `--dev`, the keys 1 to 8 force a theme and 0 returns control to the director.

### QA · Checks

- M1 to M7 all pass; `cargo test --workspace`; Clippy.
- Size before and after with `scripts/size.sh`, written in the log.
- A person plays the evening demo for ten minutes: the music never clicks, never flaps, and a fright is heard at once.

## 6. What is left out

- Stereo, sampled sounds, reverb. The mix stays mono, as `AudioSink` is.
- Music written by a model at run time. The score is data in the source.
- Combat. T5 is triggered by frights until the game has combat (Foundation, out of scope list).

## 7. Round 4 · Against monotony (review iteration 3)

The diagnosis is in [the music review, iteration 3](music-review.md); the craft behind it is in [the music knowledge](music-knowledge.md).

### ENG3 · Four new cells

All in `crates/audio/src/score.rs` (data) and `music.rs` (behaviour).

- `Late(n, t)`: the note `n` starts `t` ticks (1 to 5) into its row, added to any swing delay. For pushes, flams and pickups inside a row.
- `Roll(n, t)`: the note `n`, struck again every `t` ticks (1 to 5) until the next row starts. Each strike is a new attack, slightly softer than the one before (about 80 %). For rolls, claps and a tambourine shake.
- `Grace(g, n)`: one tick at `g`, then `n` without a new attack. The Irish "cut" or "tap".
- `Thump(n)`: a drum body on any voice, whatever the layer's instrument. A triangle starts at `n`, falls 12 semitones over 3 ticks, and decays in about 2400 samples (110 ms) with no sustain. Its volume is the layer instrument's volume. It gives the bodhrán, the stomp and the kick on the percussion voice, between the noise hits.

The accent table of a layer loops by its own length, so a table as long as a phrase already gives phrase-level accents. That needs no change.

### SCORE3 · All eight themes, against monotony

The rules come from review iteration 3:
- drums, bass and bed written as 4- and 8-bar phrases;
- one kime (a tutti hit) per 8 bars where the theme moves;
- anticipated chord changes;
- pickups in the lead;
- phrase-long accent tables;
- longer forms for Day and Tavern.

The theme tests gain a variety check (M8): drum and bass layers have at least 3 distinct bars in 8, and leads start at least 10 % of their notes off the eighth-note grid. Tension and Fear are exempt from the lead rule.
