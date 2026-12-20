use super::*;

/// Rows in a bar, in a phrase of four bars and in the tune of thirty-two.
const BAR: usize = 16;
const PHRASE: usize = 64;
const TUNE: usize = 512;

const C_MAJ: [i32; 3] = [0, 4, 7];
const D_MIN: [i32; 3] = [2, 5, 9];
const F_MAJ: [i32; 3] = [5, 9, 0];
const G_MAJ: [i32; 3] = [7, 11, 2];
const A_MIN: [i32; 3] = [9, 0, 4];

/// The chord of every half bar of the tune, as the pitch classes of its root, third and fifth.
fn chords() -> Vec<[i32; 3]> {
    let a = [C_MAJ, C_MAJ, A_MIN, A_MIN, F_MAJ, F_MAJ, G_MAJ, G_MAJ, C_MAJ, C_MAJ, A_MIN, A_MIN, D_MIN, G_MAJ, C_MAJ, C_MAJ];
    let b = [F_MAJ, F_MAJ, C_MAJ, C_MAJ, F_MAJ, F_MAJ, G_MAJ, G_MAJ, A_MIN, A_MIN, F_MAJ, F_MAJ, D_MIN, D_MIN, G_MAJ, G_MAJ];
    [a, a, b, a].concat()
}

fn layer(voice: u8) -> &'static Layer {
    THEME.layers.iter().find(|l| l.voice == voice).expect("a layer on this voice")
}

fn pitched() -> Vec<&'static Layer> {
    THEME.layers.iter().filter(|l| l.ins.wave != Wave::Noise).collect()
}

/// The pitch a cell starts, in semitones above the root. Day writes its notes with these cells only.
fn start(c: Cell) -> Option<i32> {
    match c {
        N(n) | V(n) | L(n) | G(n) | Lt(n, _) | R(n, _) | Gr(_, n) => Some(i32::from(n)),
        H | O | T(_) => None,
        other => panic!("Day does not use {other:?}"),
    }
}

/// The notes of a line: the row each starts on, its pitch and the rows it sounds.
fn notes(rows: &[Cell]) -> Vec<(usize, i32, usize)> {
    let mut out: Vec<(usize, i32, usize)> = Vec::new();
    let mut open = false;
    for (i, &c) in rows.iter().enumerate() {
        match c {
            H => {
                if let (true, Some(n)) = (open, out.last_mut()) {
                    n.2 += 1;
                }
            }
            // A drum body is not a note of the line.
            O | T(_) => open = false,
            _ => {
                out.push((i, start(c).expect("a note"), 1));
                open = true;
            }
        }
    }
    out
}

/// The two passes of a layer, one after the other: its rows, then its alt (or its rows again).
fn passes(l: &Layer) -> Vec<Cell> {
    let again = if l.alt.is_empty() { l.rows } else { l.alt };
    l.rows.iter().chain(again).copied().collect()
}

/// What a line sounds on every row of the two passes, as `examples/harmony.rs` reads a score.
fn sounding(l: &Layer) -> Vec<Option<i32>> {
    let cells = passes(l);
    let mut cur = None;
    let mut out = Vec::new();
    // Twice round, so that a note held over the seam is known on the first rows.
    for round in 0..2 {
        for &c in &cells {
            match c {
                H => {}
                O | T(_) => cur = None,
                _ => cur = start(c),
            }
            if round == 1 {
                out.push(cur);
            }
        }
    }
    out
}

#[test]
fn the_melody_stays_within_a_tenth_and_moves_by_step() {
    let lead = layer(0);
    let cells = passes(lead);
    let all: Vec<i32> = cells
        .iter()
        .flat_map(|&c| match c {
            Gr(g, n) => vec![i32::from(g), i32::from(n)],
            _ => start(c).into_iter().collect(),
        })
        .collect();
    let (low, high) = (all.iter().min().copied().unwrap_or(0), all.iter().max().copied().unwrap_or(0));
    let root = i32::from(THEME.root);
    assert!(root + low >= 60 && root + high <= 79, "the melody runs from MIDI {} to {}", root + low, root + high);
    assert!(high - low <= 16, "the melody spans {} semitones; a tenth is 16", high - low);

    // Every move from note to note, round the two passes and back to the start.
    let line: Vec<i32> = notes(&cells).iter().map(|n| n.1).collect();
    let moves: Vec<i32> = (0..line.len()).map(|i| line[(i + 1) % line.len()] - line[i]).collect();
    let small = moves.iter().filter(|d| (1..=4).contains(&d.abs())).count();
    assert!(small * 10 >= moves.len() * 7, "{small} of {} moves are a second or a third; 70 % wanted", moves.len());
    for (i, &d) in moves.iter().enumerate() {
        if d.abs() >= 5 {
            let back = moves[(i + 1) % moves.len()];
            assert!(d.abs() <= 9, "note {i}: a leap of {d} semitones; a sixth is 9");
            assert!((1..=2).contains(&back.abs()) && (back > 0) != (d > 0), "note {i}: the leap of {d} is followed by {back}, not by a step back");
        }
    }
}

#[test]
fn every_phrase_ends_on_a_long_note_and_a_rest() {
    let lead = layer(0);
    for (pass, rows) in [lead.rows, lead.alt].into_iter().enumerate() {
        assert_eq!(rows.len(), TUNE);
        let all = notes(rows);
        for phrase in 0..TUNE / PHRASE {
            let end = (phrase + 1) * PHRASE;
            let last = all.iter().rfind(|n| n.0 < end).expect("a note in the phrase");
            assert!(last.2 >= 6, "pass {pass} phrase {phrase}: the last note is {} rows; a beat and a half is 6", last.2);
            assert!(last.0 + last.2 + 4 <= end, "pass {pass} phrase {phrase}: the rest after the last note is under a beat");
        }
        // At most 2.2 note starts a second, and the lead is silent on a fifth of the rows.
        let rows_a_minute = usize::from(THEME.bpm) * usize::from(THEME.rows_per_beat);
        assert!(all.len() * rows_a_minute * 10 <= 22 * 60 * rows.len(), "pass {pass}: {} notes in {} rows", all.len(), rows.len());
        let sung: usize = all.iter().map(|n| n.2).sum();
        assert!((rows.len() - sung) * 5 >= rows.len(), "pass {pass}: the lead rests on {} of {} rows; a fifth wanted", rows.len() - sung, rows.len());
    }
}

#[test]
fn the_hook_sounds_in_every_a_and_is_answered_in_its_third_bar() {
    let lead = layer(0);
    for (pass, rows) in [lead.rows, lead.alt].into_iter().enumerate() {
        for phrase in [0, 1, 2, 3, 6, 7] {
            let at = phrase * PHRASE;
            let bar = |b: usize| -> Vec<(usize, i32, usize)> {
                notes(&rows[at..at + PHRASE]).into_iter().filter(|n| n.0 / BAR == b).map(|n| (n.0 % BAR, n.1, n.2)).collect()
            };
            // The DAY cell 0 2 4 7 9: a long C, a short D, E, G, and the A held for about two beats.
            let hook: Vec<(usize, i32)> = bar(0).iter().map(|n| (n.0, n.1)).collect();
            assert_eq!(hook, vec![(0, 0), (6, 2), (8, 4), (12, 7)], "pass {pass} phrase {phrase}: bar 1 is not the hook");
            assert!(bar(0)[0].2 >= 5 && bar(0)[1].2 == 2, "pass {pass} phrase {phrase}: the hook's rhythm is long, then short");
            assert!(matches!(bar(1).first(), Some(&(0, 9, len)) if len >= 6), "pass {pass} phrase {phrase}: the hook does not land on a held A");
            // The answer: the hook's rhythm, going down by step from A.
            let answer = bar(2);
            let down: Vec<(usize, i32)> = answer.iter().take(3).map(|n| (n.0, n.1)).collect();
            assert_eq!(down, vec![(0, 9), (6, 7), (8, 5)], "pass {pass} phrase {phrase}: bar 3 does not answer the hook");
            assert!(answer.iter().any(|n| n.0 == 12), "pass {pass} phrase {phrase}: the answer has no fourth beat");
        }
    }
}

#[test]
fn vibrato_is_only_on_notes_of_two_beats_or_more_and_nothing_buzzes_or_slides() {
    for l in THEME.layers.iter().chain([&THEME.stinger]) {
        for rows in [l.rows, l.alt] {
            // `start` rejects an arpeggio, a slide and an accent.
            for n in notes(rows) {
                if matches!(rows[n.0], V(_)) {
                    assert!(n.2 >= 8, "voice {}: a vibrato on a note of {} rows at row {}", l.voice, n.2, n.0);
                }
            }
        }
    }
}

#[test]
fn no_two_voices_are_a_semitone_apart_and_every_note_is_in_c_major() {
    let lead = layer(0);
    let mut lines: Vec<(String, Vec<Option<i32>>)> = pitched().into_iter().map(|l| (format!("voice {}", l.voice), sounding(l))).collect();
    // The echo is the lead again, some rows later.
    let echo = lead.echo.expect("the lead has an echo");
    let dry = sounding(lead);
    let wet: Vec<Option<i32>> = (0..dry.len()).map(|i| dry[(i + dry.len() - usize::from(echo.rows)) % dry.len()]).collect();
    lines.push(("the echo".to_string(), wet));
    let mut bad = Vec::new();
    for i in 0..2 * TUNE {
        for a in 0..lines.len() {
            for b in a + 1..lines.len() {
                if let (Some(x), Some(y)) = (lines[a].1[i], lines[b].1[i]) {
                    if matches!((x - y).rem_euclid(12), 1 | 11) {
                        bad.push(format!("pass {} bar {} row {}: {} against {}", i / TUNE, i % TUNE / BAR + 1, i % BAR, lines[a].0, lines[b].0));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} rows with a semitone between two voices:\n{}", bad.len(), bad.join("\n"));

    for l in pitched().into_iter().chain([&THEME.stinger]) {
        for &c in l.rows.iter().chain(l.alt) {
            let grace = if let Gr(g, _) = c { Some(i32::from(g)) } else { None };
            for p in start(c).into_iter().chain(grace) {
                assert!([0, 2, 4, 5, 7, 9, 11].contains(&p.rem_euclid(12)), "voice {}: {c:?} is outside C major", l.voice);
            }
        }
    }
}

#[test]
fn the_bass_and_the_keys_follow_the_chords() {
    let chords = chords();
    let root = i32::from(THEME.root);
    let bass = layer(2);
    for rows in [bass.rows, bass.alt] {
        for (at, p, len) in notes(rows) {
            let chord = chords[at / 8 % chords.len()];
            assert!(p.rem_euclid(12) == chord[0] || p.rem_euclid(12) == chord[2], "bass bar {} row {}: neither the root nor the fifth", at / BAR + 1, at % BAR);
            assert!((36..=55).contains(&(root + p)), "bass bar {}: MIDI {}", at / BAR + 1, root + p);
            // A half note or a quarter, released a row before the next note.
            assert!(at % 4 == 0 && (len == 3 || len == 7), "bass bar {} row {}: {len} rows; a quarter sounds 3, a half note 7", at / BAR + 1, at % BAR);
        }
    }
    let keys = layer(1);
    for rows in [keys.rows, keys.alt] {
        for (at, p, _) in notes(rows) {
            assert!(chords[at / 8 % chords.len()].contains(&p.rem_euclid(12)), "keys bar {} row {}: not a chord tone", at / BAR + 1, at % BAR);
        }
    }
}

#[test]
fn the_keys_and_the_reed_stay_under_the_lead() {
    let top = sounding(layer(0));
    for voice in [1, 5] {
        for (i, (under, lead)) in sounding(layer(voice)).iter().zip(&top).enumerate() {
            if let (Some(u), Some(t)) = (under, lead) {
                assert!(u <= t, "pass {} bar {} row {}: voice {voice} is above the lead", i / TUNE, i % TUNE / BAR + 1, i % BAR);
            }
        }
    }
}

/// A note that starts while another sounds on its voice cuts it off, and the cut clicks. So every attack comes
/// after an `Off` whose release fits in the row, and every slur (`Leg`) has a sounding note to move.
#[test]
fn no_note_cuts_off_a_sounding_one() {
    let row = crate::RATE * 60 / (u32::from(THEME.bpm) * u32::from(THEME.rows_per_beat));
    for l in pitched() {
        assert!(l.ins.release < row, "voice {}: a release of {} samples does not fit in a row of {row}", l.voice, l.ins.release);
        let cells = passes(l);
        // The last cell of the two passes comes before the first: the loop goes round.
        let mut open = !matches!(cells.iter().rfind(|c| !matches!(c, H)), Some(O) | None);
        for (i, &c) in cells.iter().enumerate() {
            let at = format!("voice {} pass {} bar {} row {}", l.voice, i / l.rows.len(), i % l.rows.len() / BAR + 1, i % BAR);
            match c {
                H => {}
                O => open = false,
                L(_) => assert!(open, "{at}: a slur with no note to move"),
                _ => {
                    assert!(!open, "{at}: {c:?} cuts off a sounding note");
                    open = true;
                }
            }
        }
    }
}

#[test]
fn the_levels_the_tempo_and_the_lead_are_as_asked() {
    // Level 0: bed and bass. 1: the lead and its echo. 2: percussion. 3: the countermelody.
    let from: Vec<(u8, u8)> = THEME.layers.iter().map(|l| (l.voice, l.from)).collect();
    assert_eq!(from, vec![(1, 0), (2, 0), (0, 1), (3, 2), (5, 3)]);
    assert!((88..=96).contains(&THEME.bpm) && THEME.swing == 1);
    // A loop of 16 or 32 bars and at least 40 seconds.
    let lead = layer(0);
    assert!(lead.rows.len() == 32 * BAR || lead.rows.len() == 16 * BAR);
    assert!(lead.rows.len() * 60 >= 40 * usize::from(THEME.bpm) * usize::from(THEME.rows_per_beat));
    // A soft lead: a table wave or a triangle (or a half square) with a slow attack and no sweep.
    let soft = matches!(lead.ins.wave, Wave::Table(_) | Wave::Triangle) || (lead.ins.wave == Wave::Square && lead.ins.duty == 2);
    assert!(soft && lead.ins.attack >= 300 && lead.ins.sweep == 0);
    let echo = lead.echo.expect("the lead has an echo");
    assert!(if echo.rows == 0 { echo.detune.abs() <= 1 && echo.volume <= 90 } else { (3..=6).contains(&echo.rows) && echo.volume <= 90 });
    // Any bell is a harmonic one.
    for l in THEME.layers.iter().chain([&THEME.stinger]) {
        assert!(l.ins.wave != Wave::Bell || (1..=3).contains(&l.ins.duty), "voice {}: the church bell is not in tune", l.voice);
    }
}
