//! How a theme is written down: layers of rows of cells. Data only, no sound. Packet FMT.

use crate::synth::Instrument;

/// The eight themes of the score (docs/music-knowledge.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ThemeId {
    /// T1 · outdoors by day.
    Day,
    /// T2 · outdoors at night.
    Night,
    /// T3 · in the tavern.
    Tavern,
    /// T4 · the town is uneasy.
    Tension,
    /// T5 · a fright near the player; combat later.
    Fear,
    /// T6 · talking with someone the player recognises.
    Friend,
    /// T7 · talking with a stranger.
    Stranger,
    /// T8 · the home motif: the title, and the dinner bell as a stinger.
    Hearth,
}

impl ThemeId {
    /// All themes in the order of the table.
    pub const ALL: [ThemeId; 8] = [
        ThemeId::Day,
        ThemeId::Night,
        ThemeId::Tavern,
        ThemeId::Tension,
        ThemeId::Fear,
        ThemeId::Friend,
        ThemeId::Stranger,
        ThemeId::Hearth,
    ];

    /// 0 to 7, the index in `ALL`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// A short lower-case name for overlays and file names.
    pub fn name(self) -> &'static str {
        ["day", "night", "tavern", "tension", "fear", "friend", "stranger", "hearth"][self as usize]
    }
}

/// One row of one layer.
///
/// Notes are semitones above the theme's root (which may be negative). A note sounds until
/// the next `N`, `Arp`, `Vib`, `Slide` or `Off` in the same layer; `Hold` changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// Nothing new: the previous note goes on, or silence stays silence.
    Hold,
    /// Release the sounding note.
    Off,
    /// A plain note.
    N(i8),
    /// A note cycled through root, +a, +b semitones, one step a tick (a chiptune chord).
    Arp(i8, u8, u8),
    /// A note with vibrato (at most 3 sixteenths of a semitone, 19 cents, at about 6 Hz).
    Vib(i8),
    /// A note that slides from the first pitch to the second over the row.
    Slide(i8, i8),
    /// Legato: move the sounding note to this pitch without a new attack (a slur on a
    /// fiddle or whistle). On a silent voice it starts a note. Packet ENG2.
    Leg(i8),
    /// An accented note: louder than the row's accent says (about +35 %). Packet ENG2.
    Acc(i8),
    /// A ghost note: much softer (about 40 %). Packet ENG2.
    Ghost(i8),
    /// The note starts `t` ticks (1 to 5) into its row, added to any swing delay. Packet ENG3.
    Late(i8, u8),
    /// The note, struck again every `t` ticks (1 to 5) until the next row; each strike about
    /// 80 % of the one before. Packet ENG3.
    Roll(i8, u8),
    /// One tick at the first pitch (a grace note), then the second without a new attack.
    /// Packet ENG3.
    Grace(i8, i8),
    /// A drum body on any voice: triangle at `n` falling 12 semitones over 3 ticks, decay about
    /// 2400 samples, no sustain, the layer instrument's volume. Packet ENG3.
    Thump(i8),
}

/// The most a unison double (an `Echo` of 0 rows) is detuned, in sixteenths of a semitone: 6
/// cents, a slow chorus. At 2 it beat 4 to 11 times a second in the lead's register and sounded
/// out of tune (2026-12-16). The engine holds every unison double to this.
pub const UNISON_DETUNE: i8 = 1;

/// The most a unison double sounds, 0 to 255 of its layer's volume. The engine holds every
/// unison double to this.
pub const UNISON_VOLUME: u8 = 110;

/// A delayed, quieter copy of a layer on another voice: the chip "echo".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Echo {
    /// Music voice (0 to 5) that plays the copy; it must not be used by another layer.
    pub voice: u8,
    /// Delay in rows (0 to 8). 0 with a `detune` doubles the layer in unison: the two
    /// reeds of an accordion (musette).
    pub rows: u8,
    /// Volume of the copy, 0 to 255 of the layer's instrument volume; at most `UNISON_VOLUME`
    /// for a unison double.
    pub volume: u8,
    /// Pitch offset of the copy in sixteenths of a semitone; at most `UNISON_DETUNE` either
    /// way for a unison double.
    pub detune: i8,
}

/// One voice's part: an instrument and rows that loop.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    /// Music voice 0 to 5. By convention 0, 1, 4 and 5 melodic, 2 bass, 3 percussion.
    pub voice: u8,
    /// The lowest intensity (0 to 3) at which this layer sounds.
    pub from: u8,
    /// How the voice sounds.
    pub ins: Instrument,
    /// The rows; they loop. The length should be a whole number of bars.
    pub rows: &'static [Cell],
    /// A delayed copy on another voice, sounding from the same intensity; `None` for none.
    pub echo: Option<Echo>,
    /// Velocity of each row, 0 to 255, looping (a bar's accent pattern: strong 1, lighter
    /// off-beats). Empty: every row at 255. Packet ENG2.
    pub accents: &'static [u8],
    /// Rows played instead of `rows` on every second pass of the loop (a variation, a drum
    /// fill, the answer of a call and response). Empty: none. Packet ENG2.
    pub alt: &'static [Cell],
}

/// One theme: tempo, meter, key and its layers.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    /// Which theme this is.
    pub id: ThemeId,
    /// Beats per minute.
    pub bpm: u16,
    /// Rows in one beat: 4 for straight time, 3 for a 6/8 or a jig.
    pub rows_per_beat: u8,
    /// Beats in one bar.
    pub beats_per_bar: u8,
    /// MIDI note of the root before the seed's shift (`Music` adds 0 to 4 semitones).
    pub root: u8,
    /// The layers, at most six, one per music voice (echo voices count as used).
    pub layers: &'static [Layer],
    /// A short figure (1 or 2 bars) that can play over anything, on an effect voice.
    pub stinger: Layer,
    /// Ticks (0 to 3 of a row's 6) by which every second row is late: swing, the lilt of a
    /// hornpipe or a shanty. Packet ENG2.
    pub swing: u8,
    /// Level of each bar, 0 to 255, looping: the phrase's crescendo and diminuendo.
    /// Empty: flat. Packet ENG2.
    pub dynamics: &'static [u8],
    /// How human the playing is, 0 to 255: deterministic small changes of velocity and of
    /// timing (at most a tick), drawn from the seed, the bar and the row. Packet ENG2.
    pub human: u8,
}
