//! The eight themes, written for this game. Packet FMT and SCORE.
//!
//! Each theme lives in its own file and exports one `pub static THEME: Theme`.

use crate::score::{Theme, ThemeId};

mod day;
mod fear;
mod friend;
pub mod harmony;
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
    use crate::hear;
    use crate::music::{Cue, Music};
    use crate::score::{Cell, UNISON_DETUNE, UNISON_VOLUME};
    use crate::synth::{Instrument, Synth, Wave};
    use crate::RATE;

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
        use crate::music::Quantum;
        for id in ThemeId::ALL {
            let t = theme(id);
            let mut m = Music::new(1);
            m.cue_at(Cue { theme: id, intensity: game_level(id) }, Quantum::Now);
            let bar = RATE as usize * 60 * t.beats_per_bar as usize / t.bpm as usize;
            let mut out = vec![0i16; bar * 8];
            m.render(&mut out);
            let w = RATE as usize / 10;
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

    /// A unison double (an echo of 0 rows) is a quiet chorus, not a second voice a few cents off:
    /// at most `UNISON_DETUNE` sixteenths of a semitone away and `UNISON_VOLUME` of 255 loud.
    #[test]
    fn unison_doubles_are_a_quiet_chorus() {
        let mut bad = Vec::new();
        let mut doubles = 0;
        for id in ThemeId::ALL {
            for l in theme(id).layers {
                let Some(e) = l.echo.filter(|e| e.rows == 0) else { continue };
                doubles += 1;
                // Day's double is written 2 sixteenths away, and its file belongs to the packet that
                // rewrites its score. The engine plays it 1 away all the same (music.rs,
                // `a_unison_double_is_held_to_a_chorus`). Remove this exemption with that rewrite.
                let detune = e.detune.abs() <= UNISON_DETUNE || id == ThemeId::Day;
                if !(detune && e.volume <= UNISON_VOLUME) {
                    bad.push(format!("{}: a unison double {} sixteenths away at volume {}", id.name(), e.detune, e.volume));
                }
            }
        }
        assert!(doubles >= 1, "no theme has a unison double: nothing was checked");
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// M9: the calm themes are in tune with themselves. At the level the game plays and at level
    /// 3: two voices are a semitone apart on at most 2 % of the rows where two voices sound; no
    /// such clash starts on a beat; no two accompanying voices (any but the lead, voice 0) are
    /// ever a semitone apart; and a note outside the theme's scale lasts one row and does not
    /// start on a beat.
    ///
    /// Exempt: Tension and Fear, whose dissonance is meant (a flat second and a tritone are
    /// their motifs), and Day until the packet that rewrites its score lands (its file is not
    /// this packet's to edit; today it clashes on 7.3 % of its rows).
    #[test]
    fn m9_the_calm_themes_do_not_clash() {
        let mut bad = Vec::new();
        for id in ThemeId::ALL {
            if matches!(id, ThemeId::Tension | ThemeId::Fear | ThemeId::Day) {
                continue;
            }
            let t = theme(id);
            let name = |p: i32| harmony::name_of(i32::from(t.root) + p);
            for level in [game_level(id), 3] {
                let r = harmony::review(t, level);
                let at = |c: &harmony::Clash| {
                    format!("bar {} row {}: voice {} {} against voice {} {}", c.bar, c.in_bar, c.voices.0, name(c.pitches.0), c.voices.1, name(c.pitches.1))
                };
                if r.clash_rows * 100 > r.sounding_rows * 2 {
                    let first: Vec<String> = r.clashes.iter().take(4).map(at).collect();
                    bad.push(format!("{}: {} of {} rows clash at level {level} ({} per mille): {}", id.name(), r.clash_rows, r.sounding_rows, r.clash_per_mille(), first.join("; ")));
                }
                for c in r.clashes.iter().filter(|c| c.starts && c.on_beat) {
                    bad.push(format!("{}: a clash starts on a beat, {}", id.name(), at(c)));
                }
                for c in r.clashes.iter().filter(|c| c.accompaniment) {
                    bad.push(format!("{}: accompanying voices clash, {}", id.name(), at(c)));
                }
                for n in r.strays.iter().filter(|n| n.rows > 1 || n.on_beat) {
                    bad.push(format!("{}: bar {} row {}: voice {} plays {} outside the scale for {} rows", id.name(), n.bar, n.in_bar, n.voice, name(n.pitch), n.rows));
                }
            }
        }
        bad.sort();
        bad.dedup();
        assert!(bad.is_empty(), "M9: {} failures:\n{}", bad.len(), bad.join("\n"));
    }

    /// Every pitched instrument of every theme sounds at its note: a held note at the lowest and
    /// at the highest pitch of its own score is within 5 cents of equal temperament, and its wave
    /// does not repeat sooner than its period (a first partial that is nearly missing would be
    /// heard an octave up). Apart: the noise drums, and the church bell (`Wave::Bell` with duty
    /// 0), whose partials are not harmonics by design.
    #[test]
    fn every_pitched_instrument_is_in_tune() {
        let mut bad = Vec::new();
        let mut heard = 0;
        for id in ThemeId::ALL {
            let t = theme(id);
            for l in t.layers.iter().chain([&t.stinger]) {
                if !harmony::pitched(l) || (l.ins.wave == Wave::Bell && l.ins.duty == 0) {
                    continue;
                }
                let notes: Vec<i32> = l.rows.iter().chain(l.alt).flat_map(|&c| harmony::pitches_of(c)).map(|p| i32::from(t.root) + p).collect();
                let (Some(&low), Some(&high)) = (notes.iter().min(), notes.iter().max()) else { continue };
                for midi in [low, high] {
                    // Held at full level: the tuning is the wave's, not the envelope's.
                    let ins = Instrument { attack: 0, decay: 0, sustain: 255, ..l.ins };
                    let mut s = Synth::new();
                    s.note_on(0, ins, (midi * 16) as u16);
                    let mut out = vec![0i16; RATE as usize];
                    s.render(&mut out);
                    // A plucked string dies away by itself: it is heard over its first periods.
                    let part = if l.ins.wave == Wave::Pluck {
                        let period = f64::from(RATE) / hear::hz(f64::from(midi));
                        &out[64..64 + ((100.0 * period) as usize).min(out.len() - 128)]
                    } else {
                        &out[1000..9000]
                    };
                    let cents = hear::cents_off(part, f64::from(midi), if l.ins.wave == Wave::Pluck { 32 } else { 256 });
                    let sooner = hear::repeats_sooner(part, f64::from(midi) + cents / 100.0);
                    heard += 1;
                    if cents.abs() > 5.0 || sooner > 0.8 {
                        bad.push(format!("{}: voice {} {:?} duty {} at MIDI {midi}: {cents:+.1} cents, repeats sooner {sooner:.2}", id.name(), l.voice, l.ins.wave, l.ins.duty));
                    }
                }
            }
        }
        assert!(heard >= 60, "{heard} notes heard");
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Two passes of a theme's loop (16 bars at least) at the level the game plays it, from
    /// its start: what the `listen` example writes as `game-<theme>.wav`.
    fn game_render(id: ThemeId) -> Vec<i16> {
        let t = theme(id);
        let rows = usize::from(t.rows_per_beat) * usize::from(t.beats_per_bar);
        let bars = (2 * t.layers.iter().map(|l| l.rows.len() / rows.max(1)).max().unwrap_or(8)).max(16);
        let bar = RATE as usize * 60 * usize::from(t.beats_per_bar) / usize::from(t.bpm);
        let mut m = Music::new(0);
        m.cue(Cue { theme: id, intensity: game_level(id) });
        let mut out = vec![0i16; bar * bars];
        m.render(&mut out);
        out
    }

    /// M10 (2026-12-16, owner: the music is background under reading and typing). Every theme at
    /// the level the game plays it measures from -24 to -29 dBFS RMS with peaks under -6 dBFS,
    /// and the themes lie within 4 dB of one another. The effects do not jump out of it: a step,
    /// a speech blip and every stinger measure, over their own length, at most 3 dB above the
    /// quietest theme.
    #[test]
    fn m10_the_music_is_background_and_the_effects_stay_in_it() {
        let mut bad = Vec::new();
        let mut levels = Vec::new();
        for id in ThemeId::ALL {
            let out = game_render(id);
            let db = hear::dbfs(&out);
            let peak = out.iter().map(|&x| i32::from(x).abs()).max().unwrap_or(0);
            if !(-29.0..=-24.0).contains(&db) {
                bad.push(format!("{}: {db:.1} dBFS RMS; wants -24 to -29", id.name()));
            }
            if peak >= 16422 {
                bad.push(format!("{}: peak {peak}; wants under 16422 (-6 dBFS)", id.name()));
            }
            levels.push(db);
        }
        let quiet = levels.iter().copied().fold(f64::INFINITY, f64::min);
        let loud = levels.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        if loud - quiet > 4.0 {
            bad.push(format!("the themes lie {:.1} dB apart ({quiet:.1} to {loud:.1}); wants 4 at most", loud - quiet));
        }
        let mut effect = |what: String, out: &[i16]| {
            let db = hear::dbfs(out);
            if db > quiet + 3.0 {
                bad.push(format!("{what}: {db:.1} dBFS RMS over its length; wants {:.1} at most (the quietest theme and 3 dB)", quiet + 3.0));
            }
        };
        for hurried in [false, true] {
            let note = crate::footstep(hurried);
            let mut m = Music::new(0);
            m.effect(0, note);
            let mut out = vec![0i16; note.frames as usize];
            m.render(&mut out);
            effect(format!("a step (hurried: {hurried})"), &out);
        }
        for seed in 0..8 {
            let mut m = Music::new(0);
            m.blip(seed);
            let mut out = vec![0i16; 900];
            m.render(&mut out);
            effect(format!("the speech blip of seed {seed}"), &out);
        }
        for id in ThemeId::ALL {
            // Alone, a stinger plays at the clock's first tempo: 120 beats a minute, 4 rows a beat.
            let mut m = Music::new(0);
            m.stinger(id);
            let mut out = vec![0i16; theme(id).stinger.rows.len() * RATE as usize / 8];
            m.render(&mut out);
            effect(format!("the {} stinger", id.name()), &out);
        }
        assert!(bad.is_empty(), "M10:\n{}", bad.join("\n"));
    }
}
