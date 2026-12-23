//! Reads a theme's score for what can sound out of tune: the scale the theme plays in, notes of
//! two voices a semitone apart on the same row, notes outside the scale, and how a figure written
//! for one theme moves into the scale of another. It renders nothing.
//!
//! Used by the `harmony` example, the theme test M9, the stingers and the speech blip.
//! An echo is not read: it is a quiet copy of its own layer.

use crate::music::cell_at;
use crate::score::{Cell, Layer, Theme};
use crate::synth::Wave;

/// What one voice sounds on a row: up to three pitches (an `Arp`), in semitones above the
/// theme's root.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sound {
    pitch: [i32; 3],
    len: usize,
}

impl Sound {
    /// The pitches, none for a silent voice.
    pub fn pitches(&self) -> &[i32] {
        &self.pitch[..self.len]
    }

    /// What sounds after `cell`, when `self` sounded before it. A grace note and the start of a
    /// slide pass too fast to count; a drum body has no pitch in the harmony.
    pub fn after(self, cell: Cell) -> Sound {
        let one = |n: i8| Sound { pitch: [i32::from(n), 0, 0], len: 1 };
        match cell {
            Cell::Hold => self,
            Cell::Off | Cell::Thump(_) => Sound::default(),
            Cell::N(n) | Cell::Vib(n) | Cell::Leg(n) | Cell::Acc(n) | Cell::Ghost(n) => one(n),
            Cell::Late(n, _) | Cell::Roll(n, _) | Cell::Grace(_, n) | Cell::Slide(_, n) => one(n),
            Cell::Arp(n, a, b) => {
                let n = i32::from(n);
                Sound { pitch: [n, n + i32::from(a), n + i32::from(b)], len: 3 }
            }
        }
    }
}

/// True for a cell that starts a note.
fn starts(cell: Cell) -> bool {
    !matches!(cell, Cell::Hold | Cell::Off | Cell::Thump(_))
}

/// True for a layer that plays pitches (not a noise drum).
pub fn pitched(l: &Layer) -> bool {
    !matches!(l.ins.wave, Wave::Noise | Wave::Metal)
}

/// The name of a pitch class (0 is C).
pub fn name_of(pc: i32) -> &'static str {
    ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][pc.rem_euclid(12) as usize]
}

/// A theme's scale: its seven most-sounding pitch classes, in semitones above the theme's root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scale {
    /// Rows each pitch class sounds for.
    weight: [u32; 12],
    member: [bool; 12],
}

impl Scale {
    /// The major scale, for when no theme plays.
    pub const MAJOR: Scale = Scale {
        weight: [0; 12],
        member: [true, false, true, false, true, true, false, true, false, true, false, true],
    };

    /// Whether a pitch (semitones above the root, any octave) belongs to the scale.
    pub fn has(&self, rel: i32) -> bool {
        self.member[rel.rem_euclid(12) as usize]
    }

    /// The pitch of the scale nearest to `rel`, in the same register. Of two equally near, the
    /// one that sounds more in the theme; if they sound the same, the lower.
    pub fn nearest(&self, rel: i32) -> i32 {
        for d in 0..=6 {
            let (down, up) = (rel - d, rel + d);
            match (self.has(down), self.has(up)) {
                (true, true) => {
                    let w = |p: i32| self.weight[p.rem_euclid(12) as usize];
                    return if w(up) > w(down) { up } else { down };
                }
                (true, false) => return down,
                (false, true) => return up,
                (false, false) => {}
            }
        }
        rel
    }

    /// The pitch class of a degree of the scale, counted upward from the root: 0 is the root (or
    /// the first note above it), 1 the second, 4 the fifth. Degrees past the last wrap round.
    pub fn degree(&self, k: usize) -> i32 {
        let count = self.member.iter().filter(|&&m| m).count();
        if count == 0 {
            return 0;
        }
        (0..12).filter(|&pc| self.member[pc as usize]).nth(k % count).unwrap_or(0)
    }
}

/// The scale of a theme: the seven pitch classes that sound for the most rows, over two passes
/// of all its pitched layers (so that the `alt` rows count too). Of two that sound the same, the
/// lower. A class that never sounds is not in the scale.
pub fn scale_of(t: &Theme) -> Scale {
    let total = passes(t, 3);
    let mut weight = [0u32; 12];
    for l in t.layers.iter().filter(|l| pitched(l)) {
        let mut s = Sound::default();
        for i in 0..total {
            s = s.after(cell_at(l, i).unwrap_or(Cell::Hold));
            for &p in s.pitches() {
                weight[p.rem_euclid(12) as usize] += 1;
            }
        }
    }
    let mut member = [false; 12];
    for _ in 0..7 {
        let best = (0..12).filter(|&pc| !member[pc] && weight[pc] > 0).max_by_key(|&pc| (weight[pc], std::cmp::Reverse(pc)));
        match best {
            Some(pc) => member[pc] = true,
            None => break,
        }
    }
    Scale { weight, member }
}

/// Rows in two passes of the longest pitched layer sounding at `level`.
fn passes(t: &Theme, level: u8) -> usize {
    t.layers.iter().filter(|l| l.from <= level && pitched(l)).map(|l| l.rows.len()).max().unwrap_or(0) * 2
}

/// A cell of a figure written for a theme whose root is `offset` semitones above the playing
/// theme's root, with each pitch moved to the nearest pitch of the playing theme's `scale`.
pub fn in_key(cell: Cell, offset: i32, scale: &Scale) -> Cell {
    let m = |n: i32| -> i32 { scale.nearest(n + offset) - offset };
    let s = |n: i8| -> i8 { m(i32::from(n)).clamp(-128, 127) as i8 };
    match cell {
        Cell::Hold | Cell::Off | Cell::Thump(_) => cell,
        Cell::N(n) => Cell::N(s(n)),
        Cell::Vib(n) => Cell::Vib(s(n)),
        Cell::Leg(n) => Cell::Leg(s(n)),
        Cell::Acc(n) => Cell::Acc(s(n)),
        Cell::Ghost(n) => Cell::Ghost(s(n)),
        Cell::Late(n, t) => Cell::Late(s(n), t),
        Cell::Roll(n, t) => Cell::Roll(s(n), t),
        Cell::Grace(g, n) => Cell::Grace(s(g), s(n)),
        Cell::Slide(a, b) => Cell::Slide(s(a), s(b)),
        Cell::Arp(n, a, b) => {
            let n = i32::from(n);
            let base = m(n);
            // `nearest` never crosses, so the chord's notes stay at or above its lowest.
            let up = |x: u8| (m(n + i32::from(x)) - base).clamp(0, 255) as u8;
            Cell::Arp(base.clamp(-128, 127) as i8, up(a), up(b))
        }
    }
}

/// Every pitch a cell touches (a grace note and both ends of a slide too), in semitones above
/// its root.
pub fn pitches_of(cell: Cell) -> Vec<i32> {
    match cell {
        Cell::Grace(g, n) | Cell::Slide(g, n) => vec![i32::from(g), i32::from(n)],
        _ => Sound::default().after(cell).pitches().to_vec(),
    }
}

/// Two voices a semitone apart (in any octave) on one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clash {
    /// Row from the start of the first pass.
    pub row: usize,
    /// Bar, from 1.
    pub bar: usize,
    /// Row within the bar, from 0.
    pub in_bar: usize,
    /// The two voices.
    pub voices: (u8, u8),
    /// Their pitches, in semitones above the root.
    pub pitches: (i32, i32),
    /// The clash starts here: the two voices did not clash on the row before, or one of them
    /// strikes a note on this row.
    pub starts: bool,
    /// The row is the first of a beat.
    pub on_beat: bool,
    /// Neither voice is the lead (voice 0).
    pub accompaniment: bool,
}

/// A note outside the theme's scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stray {
    /// Row it starts on, from the start of the first pass.
    pub row: usize,
    /// Bar, from 1.
    pub bar: usize,
    /// Row within the bar, from 0.
    pub in_bar: usize,
    /// The voice.
    pub voice: u8,
    /// The pitch, in semitones above the root.
    pub pitch: i32,
    /// Rows it lasts: until the voice's next note or `Off`.
    pub rows: usize,
    /// It starts on the first row of a beat.
    pub on_beat: bool,
}

/// What `review` found in a theme at one intensity.
#[derive(Clone, Debug, Default)]
pub struct Review {
    /// Rows read: two passes of the longest layer.
    pub rows: usize,
    /// Rows on which at least two voices sound.
    pub sounding_rows: usize,
    /// Rows with at least one clash.
    pub clash_rows: usize,
    /// Clashes that start on a beat.
    pub beat_starts: usize,
    /// Rows on which two voices other than the lead clash.
    pub accompaniment_rows: usize,
    /// Rows with a tritone between two voices.
    pub tritone_rows: usize,
    /// Notes that start.
    pub notes: usize,
    /// Every clash, one for each pair of voices and row.
    pub clashes: Vec<Clash>,
    /// Every note outside the scale.
    pub strays: Vec<Stray>,
}

impl Review {
    /// The share of the rows with two voices on which some pair clashes, in parts of 1000.
    pub fn clash_per_mille(&self) -> usize {
        (self.clash_rows * 1000).checked_div(self.sounding_rows).unwrap_or(0)
    }
}

/// Reads the pitched layers that sound at `level`, over two passes of the longest. The scale is
/// the theme's own (`scale_of`), whatever the level.
pub fn review(t: &Theme, level: u8) -> Review {
    let layers: Vec<&Layer> = t.layers.iter().filter(|l| l.from <= level && pitched(l)).collect();
    let scale = scale_of(t);
    let total = passes(t, level);
    let rpb = usize::from(t.rows_per_beat.max(1));
    let rpbar = rpb * usize::from(t.beats_per_bar.max(1));
    let cell = |k: usize, i: usize| cell_at(layers[k], i).unwrap_or(Cell::Hold);
    let mut r = Review { rows: total, ..Review::default() };
    let mut state = vec![Sound::default(); layers.len()];
    let mut clashed = vec![false; layers.len() * layers.len()];
    let mut struck = vec![false; layers.len()];
    for i in 0..total {
        for k in 0..layers.len() {
            let c = cell(k, i);
            state[k] = state[k].after(c);
            struck[k] = starts(c);
            if !struck[k] {
                continue;
            }
            r.notes += 1;
            if let Some(&pitch) = state[k].pitches().iter().find(|&&p| !scale.has(p)) {
                let rows = 1 + (i + 1..total).take_while(|&j| cell(k, j) == Cell::Hold).count();
                r.strays.push(Stray { row: i, bar: i / rpbar + 1, in_bar: i % rpbar, voice: layers[k].voice, pitch, rows, on_beat: i % rpb == 0 });
            }
        }
        if state.iter().filter(|s| !s.pitches().is_empty()).count() >= 2 {
            r.sounding_rows += 1;
        }
        let (mut any, mut accompaniment, mut tritone) = (false, false, false);
        for a in 0..layers.len() {
            for b in a + 1..layers.len() {
                let mut found = None;
                for &x in state[a].pitches() {
                    for &y in state[b].pitches() {
                        match (x - y).rem_euclid(12) {
                            1 | 11 => found = found.or(Some((x, y))),
                            6 => tritone = true,
                            _ => {}
                        }
                    }
                }
                let before = std::mem::replace(&mut clashed[a * layers.len() + b], found.is_some());
                let Some(pitches) = found else { continue };
                let clash = Clash {
                    row: i,
                    bar: i / rpbar + 1,
                    in_bar: i % rpbar,
                    voices: (layers[a].voice, layers[b].voice),
                    pitches,
                    starts: !before || struck[a] || struck[b],
                    on_beat: i % rpb == 0,
                    accompaniment: layers[a].voice != 0 && layers[b].voice != 0,
                };
                any = true;
                accompaniment |= clash.accompaniment;
                if clash.starts && clash.on_beat {
                    r.beat_starts += 1;
                }
                r.clashes.push(clash);
            }
        }
        r.clash_rows += usize::from(any);
        r.accompaniment_rows += usize::from(accompaniment);
        r.tritone_rows += usize::from(tritone);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::ThemeId;
    use crate::themes::theme;

    #[test]
    fn a_scale_has_at_most_seven_notes_and_holds_its_root() {
        for id in ThemeId::ALL {
            let s = scale_of(theme(id));
            let count = (0..12).filter(|&pc| s.has(pc)).count();
            assert!((5..=7).contains(&count), "{id:?}: {count} notes in the scale");
            assert!(s.has(0), "{id:?}: the root is not in its own scale");
            assert_eq!(s.degree(0), 0, "{id:?}");
        }
    }

    #[test]
    fn hearth_is_in_d_major_and_night_in_a_dorian() {
        let classes = |id| {
            let s = scale_of(theme(id));
            (0..12).filter(|&pc| s.has(pc)).collect::<Vec<i32>>()
        };
        assert_eq!(classes(ThemeId::Hearth), [0, 2, 4, 5, 7, 9, 11]);
        assert_eq!(classes(ThemeId::Night), [0, 2, 3, 5, 7, 9, 10]);
    }

    #[test]
    fn nearest_keeps_a_note_of_the_scale_and_moves_the_others_one_step() {
        let s = Scale::MAJOR;
        for rel in -24..36 {
            let n = s.nearest(rel);
            assert!(s.has(n), "{rel} -> {n}");
            assert!((n - rel).abs() <= 1, "{rel} -> {n}");
            if s.has(rel) {
                assert_eq!(n, rel);
            }
        }
        // It never crosses: a figure keeps its contour.
        assert!((-24..36).all(|rel| s.nearest(rel) <= s.nearest(rel + 1)));
        assert_eq!([0, 1, 2, 4, 5].map(|k| s.degree(k)), [0, 2, 4, 7, 9]);
    }

    #[test]
    fn in_key_moves_every_kind_of_cell() {
        let s = Scale::MAJOR;
        // Written a tone above the playing root: its 0 4 7 sound as 2 6 9, and 6 is outside.
        assert_eq!(in_key(Cell::N(4), 2, &s), Cell::N(3));
        assert_eq!(in_key(Cell::N(0), 2, &s), Cell::N(0));
        assert_eq!(in_key(Cell::Slide(4, 7), 2, &s), Cell::Slide(3, 7));
        assert_eq!(in_key(Cell::Arp(0, 4, 7), 2, &s), Cell::Arp(0, 3, 7));
        assert_eq!(in_key(Cell::Hold, 2, &s), Cell::Hold);
        for c in [Cell::N(4), Cell::Arp(-3, 4, 7), Cell::Grace(6, 4), Cell::Slide(18, -12)] {
            for offset in -11..12 {
                for p in pitches_of(in_key(c, offset, &s)) {
                    assert!(s.has(p + offset), "{c:?} at {offset}: {p}");
                }
            }
        }
    }

    #[test]
    fn review_finds_a_semitone_and_a_stray() {
        use crate::synth::Instrument;
        static LEAD: [Cell; 8] = [Cell::N(12), Cell::Hold, Cell::N(11), Cell::Hold, Cell::N(6), Cell::Off, Cell::Hold, Cell::Hold];
        static BED: [Cell; 8] = [Cell::Arp(0, 4, 7), Cell::Hold, Cell::Hold, Cell::Hold, Cell::Hold, Cell::Hold, Cell::Hold, Cell::Hold];
        static FILL: [Cell; 8] = [Cell::N(2), Cell::N(5), Cell::N(9), Cell::N(11), Cell::N(2), Cell::N(5), Cell::N(9), Cell::N(11)];
        let ins = Instrument { wave: Wave::Triangle, duty: 0, attack: 0, decay: 0, sustain: 255, release: 100, volume: 100, sweep: 0 };
        let layer = |voice, from, rows: &'static [Cell]| Layer { voice, from, ins, rows, echo: None, accents: &[], alt: &[] };
        let layers: &'static [Layer] = Box::leak(vec![layer(0, 0, &LEAD), layer(1, 0, &BED), layer(2, 3, &FILL)].into_boxed_slice());
        let t = Theme { layers, ..*theme(ThemeId::Hearth) };
        let r = review(&t, 0);
        // The lead's 11 against the bed's 12 (rows 2 and 3 of both passes), then its 6 against the 7.
        assert_eq!(r.rows, 16);
        assert_eq!(r.clash_rows, 6);
        let first = r.clashes[0];
        assert_eq!((first.row, first.voices, first.pitches, first.starts, first.on_beat), (2, (0, 1), (11, 0), true, false));
        assert!(!r.clashes[1].starts);
        assert_eq!(r.beat_starts, 2, "the 6 starts on row 4, a beat, in both passes");
        assert_eq!(r.accompaniment_rows, 0);
        // 6 is outside the scale 0 2 4 5 7 9 11 that the three layers make.
        assert_eq!(r.strays.len(), 2);
        assert_eq!((r.strays[0].row, r.strays[0].pitch, r.strays[0].rows, r.strays[0].on_beat), (4, 6, 1, true));
    }
}
