# Work packet: `audio`, a small synthesizer

A crate that makes the game's sounds from code. It is also the subject of a cost comparison: the same packet is given to two workers on different models, each in its own folder, and their token use and results are compared in the log.

## Rules

- Edit only the folder you were given. No external crates. `#![forbid(unsafe_code)]`. Integer arithmetic only, no floating point (tests included). No clock, no files, no threads. The same calls always give the same samples.
- Do not commit, push, stash or reset. Build and test inside your folder with your own target folder. Clippy must be clean.
- Every public item gets a one-line doc comment. English.
- Report in at most 100 words: files, deviations, test totals. No questions.

## Interface

```rust
/// Samples per second of everything this crate produces.
pub const RATE: u32 = 22050;

pub enum Wave { Square, Triangle, Noise }

/// One sound: a wave at a pitch for a time.
pub struct Note {
    pub wave: Wave,
    /// MIDI note number, 0 to 127. 69 is the A above middle C, 440 Hz.
    pub pitch: u8,
    /// Length in samples.
    pub frames: u32,
    /// 0 to 255.
    pub volume: u8,
    /// Fade evenly to silence over the length.
    pub decay: bool,
}

/// Four voices mixed into one mono stream.
pub struct Synth { /* private */ }

impl Synth {
    pub fn new() -> Self;
    /// Starts a note on a voice (0 to 3), replacing what plays there. Other voice numbers are ignored.
    pub fn play(&mut self, voice: usize, note: Note);
    /// True while the voice is sounding.
    pub fn busy(&self, voice: usize) -> bool;
    /// Writes the next samples into `out`: the voices mixed and clipped to the range of i16.
    pub fn render(&mut self, out: &mut [i16]);
}

/// A soft step. A hurried one is shorter and higher.
pub fn footstep(hurried: bool) -> Note;
/// A short blip for a spoken line. The pitch varies with `seed` over about an octave.
pub fn blip(seed: u32) -> Note;
/// The note at `step` of a slow background line. `tension` runs from 0 (calm) to 65535 (tense).
/// A calm line picks from a major pentatonic scale in a middle octave. As tension rises, notes
/// are more often drawn from a darker set that includes a minor second and a tritone above the
/// same root, and sit lower. `seed` varies the line from town to town.
pub fn ambient(step: u32, tension: u16, seed: u64) -> Note;
```

- Pitch comes from a table of twelve integer phase steps for the top octave, halved for each octave below. A voice keeps a 32-bit phase.
- Noise is a 15-bit shift register clocked at the note's pitch.
- One voice at full volume peaks at about a quarter of the i16 range, so that four voices together stay within it before clipping.

## Tests

- With nothing playing, `render` writes zeros.
- A square note at pitch 69 crosses zero upward between 431 and 449 times in one second of samples. Pitch 81 gives about twice as many.
- A decaying note is louder in its first tenth than in its last tenth, and the voice is not `busy` after its length.
- Rendering 1,000 samples in one call equals rendering them in calls of 7, 64 and 929.
- Four voices at full volume never wrap around: every sample stays within the range and the peak is above half of it.
- The same calls give the same samples twice.
- Over 200 steps, `ambient` at tension 0 uses only pitches of the major pentatonic on its root; at tension 65535 at least a fifth of the notes fall outside it, and the mean pitch is lower.
- `footstep(true)` is shorter and higher than `footstep(false)`. `blip` gives at least 6 different pitches over 32 seeds.
