//! The eight themes, written for this game. Packet FMT and SCORE.
//!
//! Each theme lives in its own file and exports one `pub static THEME: Theme`.

use crate::score::{Theme, ThemeId};

mod day;
mod fear;
mod friend;
mod hearth;
mod night;
mod stranger;
mod tavern;
mod tension;

/// An 8-bar accent table: a bar's pattern, scaled for each bar in percent, then single rows set by hand.
const fn phrase(base: [u8; 12], scale: [u8; 8], over: &[(usize, u8)]) -> [u8; 96] {
    let mut t = [0u8; 96];
    let mut i = 0;
    while i < 96 {
        t[i] = (base[i % 12] as u32 * scale[i / 12] as u32 / 100) as u8;
        i += 1;
    }
    let mut k = 0;
    while k < over.len() {
        t[over[k].0] = over[k].1;
        k += 1;
    }
    t
}

/// The theme with this id.
pub fn theme(id: ThemeId) -> &'static Theme {
    match id {
        ThemeId::Day => &day::THEME,
        ThemeId::Night => &night::THEME,
        ThemeId::Tavern => &tavern::THEME,
        ThemeId::Tension => &tension::THEME,
        ThemeId::Fear => &fear::THEME,
        ThemeId::Friend => &friend::THEME,
        ThemeId::Stranger => &stranger::THEME,
        ThemeId::Hearth => &hearth::THEME,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::Cell;
    use crate::synth::Wave;

    fn pitches(rows: &[Cell]) -> Vec<i8> {
        rows.iter()
            .flat_map(|c| match *c {
                Cell::N(n) | Cell::Vib(n) | Cell::Leg(n) | Cell::Acc(n) | Cell::Ghost(n) => vec![n],
                Cell::Late(n, _) | Cell::Roll(n, _) => vec![n],
                Cell::Grace(g, n) => vec![g, n],
                Cell::Thump(n) => vec![n, n - 12],
                Cell::Arp(n, a, b) => vec![n, n + a as i8, n + b as i8],
                Cell::Slide(a, b) => vec![a, b],
                Cell::Hold | Cell::Off => vec![],
            })
            .collect()
    }

    /// The rules of docs/music-knowledge.md (F1, F2, F3, F5, F6): what made the first
    /// build sound like farting.
    fn sounds_clean(t: &crate::score::Theme) {
        let id = t.id;
        for l in t.layers.iter().chain([&t.stinger]) {
            // A thump is a triangle on any voice: it follows the triangle rule, not the layer's.
            let (thumps, others): (Vec<Cell>, Vec<Cell>) = l.rows.iter().partition(|c| matches!(c, Cell::Thump(_)));
            if let Some(low) = pitches(&thumps).into_iter().min() {
                assert!(t.root as i32 + low as i32 >= 24, "{id:?}: thump at MIDI {}; triangle wants 24 or above", t.root as i32 + low as i32);
            }
            let lowest = pitches(&others).into_iter().min().map(|p| t.root as i32 + p as i32);
            let Some(lowest) = lowest else { continue };
            match l.ins.wave {
                Wave::Noise | Wave::Metal => assert!(lowest >= 96, "{id:?} F1: noise at MIDI {lowest}; drums want 96..127"),
                Wave::Square => {
                    assert!(lowest >= 55, "{id:?} F3: pulse at MIDI {lowest}; keep pulses at 55 or above");
                    assert!(l.ins.attack >= 40, "{id:?} F6: pulse attack {} samples; at least 40", l.ins.attack);
                    if l.ins.duty <= 1 {
                        for c in l.rows {
                            if let Cell::Slide(a, b) = *c {
                                assert!(b >= a, "{id:?} F2: a narrow pulse slides down");
                            }
                        }
                    }
                }
                Wave::Triangle | Wave::Table(_) => assert!(lowest >= 36, "{id:?} F5: bass at MIDI {lowest}; keep it at 36 or above"),
                Wave::Pluck | Wave::Bell => assert!(lowest >= 48, "{id:?}: plucks and bells at MIDI {lowest}; 48 or above"),
            }
        }
    }

    /// The intensity the director plays each theme at most of the time (app-game music.rs).
    pub(crate) fn game_level(id: ThemeId) -> u8 {
        match id {
            ThemeId::Day | ThemeId::Night | ThemeId::Tension => 1,
            ThemeId::Fear => 3,
            _ => 2,
        }
    }

    /// Review of 2026-12-14 (removed on 2026-12-15, in the git history): no theme is empty at the level the game plays
    /// it, each is ornamented like chip music, and every step of intensity adds something.
    #[test]
    fn every_theme_is_full_and_lively() {
        for id in ThemeId::ALL {
            let t = theme(id);
            let level = game_level(id);
            let sounding = |lv: u8| {
                t.layers.iter().filter(|l| l.from <= lv).map(|l| 1 + l.echo.is_some() as usize).sum::<usize>()
            };
            assert!(sounding(level) >= 3, "{id:?}: only {} voices at game level {level}", sounding(level));
            assert!(sounding(3) >= 4, "{id:?}: only {} voices at intensity 3", sounding(3));
            let ornaments: usize = t
                .layers
                .iter()
                .map(|l| l.rows.iter().filter(|c| matches!(c, Cell::Arp(..) | Cell::Vib(_) | Cell::Slide(..))).count())
                .sum();
            assert!(ornaments >= 12, "{id:?}: {ornaments} ornament cells (arp, vibrato, slide); want 12 or more");
            let grows = (1..=3).filter(|&lv| t.layers.iter().any(|l| l.from == lv)).count();
            assert!(grows >= 2, "{id:?}: intensity adds a layer at only {grows} of the steps 1 to 3");
        }
    }

    /// Review iteration 2 (removed on 2026-12-15, in the git history): accents, phrase dynamics, variation and a
    /// human touch are written into every theme.
    #[test]
    fn every_theme_breathes() {
        for id in ThemeId::ALL {
            let t = theme(id);
            let spread = |v: &[u8]| v.iter().max().copied().unwrap_or(0) - v.iter().min().copied().unwrap_or(0);
            let accented = t.layers.iter().filter(|l| spread(l.accents) >= 80).count();
            assert!(accented >= 2, "{id:?}: {accented} layers with an accent pattern (spread >= 80); want 2");
            assert!(spread(t.dynamics) >= 50, "{id:?}: bar dynamics spread {}; want 50", spread(t.dynamics));
            assert!(t.layers.iter().any(|l| !l.alt.is_empty()), "{id:?}: no layer has a variation (alt)");
            assert!(t.human > 0, "{id:?}: human is 0");
        }
    }

    /// The rendered music is not a flat wall: over 8 bars at the game's level, the loudest
    /// tenth of 100 ms windows has at least twice the energy of the quietest tenth (3 dB).
    #[test]
    fn every_theme_has_a_loudness_range() {
        use crate::music::{Cue, Music, Quantum};
        for id in ThemeId::ALL {
            let t = theme(id);
            let mut m = Music::new(1);
            m.cue_at(Cue { theme: id, intensity: game_level(id) }, Quantum::Now);
            let bar = crate::RATE as usize * 60 * t.beats_per_bar as usize / t.bpm as usize;
            let mut out = vec![0i16; bar * 8];
            m.render(&mut out);
            let w = crate::RATE as usize / 10;
            let mut e: Vec<i64> = out.chunks(w).filter(|c| c.len() == w).map(|c| c.iter().map(|&x| (x as i64) * (x as i64)).sum()).collect();
            e.sort();
            let (lo, hi) = (e[e.len() / 10], e[e.len() * 9 / 10]);
            assert!(hi >= 2 * lo.max(1), "{id:?}: loudness range too flat ({hi} vs {lo})");
        }
    }

    /// M8: no one-bar loops. Drums and bass vary across the phrase, leads push off the grid,
    /// and accents span more than a bar (music review, iteration 3).
    #[test]
    fn every_theme_varies_across_the_phrase() {
        let mut bad = Vec::new();
        for id in ThemeId::ALL {
            let t = theme(id);
            let bar = usize::from(t.rows_per_beat) * usize::from(t.beats_per_bar);
            for l in t.layers.iter().filter(|l| l.voice == 2 || l.voice == 3) {
                let mut bars: Vec<&[Cell]> = l.rows.chunks(bar).collect();
                bars.extend(l.alt.chunks(bar));
                let mut distinct = bars.clone();
                distinct.sort_by_key(|b| format!("{b:?}"));
                distinct.dedup();
                let need = (l.rows.len() / bar * 3).div_ceil(8).max(2);
                if !(distinct.len() >= need) { bad.push(format!("{}: voice {} has {} distinct bars, needs {need}", id.name(), l.voice, distinct.len())); }
            }
            let phrase = t.layers.iter().filter(|l| l.accents.len() > bar).count();
            if !(phrase >= 2) { bad.push(format!("{}: {phrase} layers have phrase-long accents, needs 2", id.name())); }
            if t.rows_per_beat == 4 && !matches!(id, ThemeId::Tension | ThemeId::Fear) {
                for l in t.layers.iter().filter(|l| l.voice == 0) {
                    let on: Vec<usize> = l.rows.iter().enumerate().filter(|(_, c)| !matches!(c, Cell::Hold | Cell::Off)).map(|(i, _)| i).collect();
                    let odd = on.iter().filter(|&&i| i % 2 == 1).count() + l.rows.iter().filter(|c| matches!(c, Cell::Late(..))).count();
                    if !(odd * 10 >= on.len()) { bad.push(format!("{}: lead starts {odd} of {} notes off the grid, needs 10 %", id.name(), on.len())); }
                }
            }
        }
        assert!(bad.is_empty(), "M8 failures:\n{}", bad.join("\n"));
    }

    #[test]
    fn every_theme_is_well_formed() {
        for id in ThemeId::ALL {
            let t = theme(id);
            assert_eq!(t.id, id);
            assert!((60..=180).contains(&t.bpm), "{id:?} bpm");
            let bar = t.rows_per_beat as usize * t.beats_per_bar as usize;
            assert!(!t.layers.is_empty() && t.layers.len() <= 6, "{id:?} layers");
            assert!(t.layers.iter().any(|l| l.from == 0), "{id:?} has nothing at intensity 0");
            let mut voices: Vec<u8> = t.layers.iter().flat_map(|l| [Some(l.voice), l.echo.map(|e| e.voice)]).flatten().collect();
            voices.sort();
            voices.dedup();
            assert_eq!(voices.len(), t.layers.len() + t.layers.iter().filter(|l| l.echo.is_some()).count(), "{id:?} two layers share a voice");
            for l in t.layers.iter().chain([&t.stinger]) {
                assert!(l.voice <= 5 && l.from <= 3, "{id:?}");
                if let Some(e) = l.echo {
                    assert!(e.voice <= 5 && e.rows <= 8, "{id:?} echo");
                }
                assert!(!l.rows.is_empty() && l.rows.len() % bar == 0, "{id:?} rows not whole bars");
                if l.voice == 3 && !std::ptr::eq(l, &t.stinger) {
                    assert_eq!(l.ins.wave, Wave::Noise, "{id:?} voice 3 is noise");
                }
                let top = if matches!(l.ins.wave, Wave::Noise | Wave::Metal) { 127 } else { 108 };
                for p in pitches(l.rows) {
                    let midi = t.root as i32 + p as i32;
                    assert!((24..=top).contains(&midi), "{id:?} pitch {midi}");
                }
            }
            assert!(t.stinger.rows.len() <= 2 * bar, "{id:?} stinger longer than 2 bars");
            sounds_clean(t);
        }
    }
}
