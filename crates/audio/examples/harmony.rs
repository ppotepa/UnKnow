//! Reads the scores and reports what can sound out of tune: notes of two voices a semitone
//! apart at the same time, notes outside the theme's own scale, and how far a plucked string
//! is from its pitch. It renders nothing; it prints a table.
//!
//! `cargo run -p audio --example harmony --release [-- --list]`

use audio::score::{Cell, Layer, Theme};
use audio::{themes::theme, ThemeId, Wave, RATE};

/// The pitches (semitones above the root) a cell makes sound, and whether it starts a note.
fn sounding(c: Cell, before: &[i32]) -> Option<Vec<i32>> {
    match c {
        Cell::Hold => Some(before.to_vec()),
        Cell::Off => Some(Vec::new()),
        Cell::N(n) | Cell::Vib(n) | Cell::Leg(n) | Cell::Acc(n) | Cell::Ghost(n) => Some(vec![i32::from(n)]),
        Cell::Late(n, _) | Cell::Roll(n, _) => Some(vec![i32::from(n)]),
        Cell::Grace(_, n) | Cell::Slide(_, n) => Some(vec![i32::from(n)]),
        Cell::Arp(n, a, b) => Some(vec![i32::from(n), i32::from(n) + i32::from(a), i32::from(n) + i32::from(b)]),
        // A drum body: no pitch that takes part in the harmony.
        Cell::Thump(_) => None,
    }
}

fn pitched(l: &Layer) -> bool {
    !matches!(l.ins.wave, Wave::Noise | Wave::Metal)
}

fn cell_at(l: &Layer, i: usize) -> Cell {
    let len = l.rows.len().max(1);
    let k = i % len;
    if !l.alt.is_empty() && (i / len) % 2 == 1 {
        if let Some(&c) = l.alt.get(k) {
            return c;
        }
    }
    l.rows.get(k).copied().unwrap_or(Cell::Hold)
}

fn name_of(pc: i32) -> &'static str {
    ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][pc.rem_euclid(12) as usize]
}

struct Report {
    rows: usize,
    sounding_rows: usize,
    semitone_rows: usize,
    semitone_strong: usize,
    tritone_rows: usize,
    outside: usize,
    notes: usize,
    first: Vec<String>,
}

fn review(t: &Theme, level: u8, list: bool) -> Report {
    let layers: Vec<&Layer> = t.layers.iter().filter(|l| l.from <= level && pitched(l)).collect();
    let longest = layers.iter().map(|l| l.rows.len()).max().unwrap_or(0);
    // Two passes, so that the `alt` rows of every second pass are heard too.
    let total = longest * 2;
    let rpb = usize::from(t.rows_per_beat.max(1));
    let rpbar = rpb * usize::from(t.beats_per_bar.max(1));
    // The scale of the theme: the seven pitch classes that sound for the most rows.
    let mut weight = [0usize; 12];
    let mut state: Vec<Vec<i32>> = vec![Vec::new(); layers.len()];
    for i in 0..total {
        for (k, l) in layers.iter().enumerate() {
            if let Some(p) = sounding(cell_at(l, i), &state[k]) {
                state[k] = p;
            } else {
                state[k].clear();
            }
            for &p in &state[k] {
                weight[p.rem_euclid(12) as usize] += 1;
            }
        }
    }
    let mut order: Vec<usize> = (0..12).collect();
    order.sort_by_key(|&pc| std::cmp::Reverse(weight[pc]));
    let scale: Vec<usize> = order[..7].to_vec();
    let mut r = Report { rows: total, sounding_rows: 0, semitone_rows: 0, semitone_strong: 0, tritone_rows: 0, outside: 0, notes: 0, first: Vec::new() };
    let mut state: Vec<Vec<i32>> = vec![Vec::new(); layers.len()];
    for i in 0..total {
        let mut started = vec![false; layers.len()];
        for (k, l) in layers.iter().enumerate() {
            let c = cell_at(l, i);
            started[k] = !matches!(c, Cell::Hold | Cell::Off | Cell::Thump(_));
            if let Some(p) = sounding(c, &state[k]) {
                state[k] = p;
            } else {
                state[k].clear();
            }
            if started[k] {
                r.notes += 1;
                if state[k].first().is_some_and(|p| !scale.contains(&(p.rem_euclid(12) as usize))) {
                    r.outside += 1;
                }
            }
        }
        if state.iter().filter(|s| !s.is_empty()).count() >= 2 {
            r.sounding_rows += 1;
        }
        let (mut semi, mut tri) = (None, false);
        for a in 0..layers.len() {
            for b in a + 1..layers.len() {
                for &x in &state[a] {
                    for &y in &state[b] {
                        match (x - y).rem_euclid(12) {
                            1 | 11 => semi = Some((a, b, x, y)),
                            6 => tri = true,
                            _ => {}
                        }
                    }
                }
            }
        }
        if let Some((a, b, x, y)) = semi {
            r.semitone_rows += 1;
            if i % rpb == 0 {
                r.semitone_strong += 1;
            }
            if list || r.first.len() < 3 {
                let root = i32::from(t.root);
                r.first.push(format!(
                    "bar {} row {}: voice {} {} against voice {} {}",
                    i / rpbar + 1,
                    i % rpbar,
                    layers[a].voice,
                    name_of(root + x),
                    layers[b].voice,
                    name_of(root + y)
                ));
            }
        }
        if tri {
            r.tritone_rows += 1;
        }
    }
    r
}

/// The level the game plays a theme at most of the time (app-game music.rs).
fn game_level(id: ThemeId) -> u8 {
    match id {
        ThemeId::Day | ThemeId::Night | ThemeId::Tension => 1,
        ThemeId::Fear => 3,
        _ => 2,
    }
}

/// How many cents sharp a plucked string of the synth sounds at a MIDI note: its delay line is a
/// whole number of samples (synth.rs `Voice::new`), and the averaging adds half a sample.
fn pluck_cents(midi: i32) -> f64 {
    let f = 440.0 * 2f64.powf(f64::from(midi - 69) / 12.0);
    let period = f64::from(RATE) / f;
    let len = ((2.0 * period - 1.0) / 2.0).floor().max(2.0);
    let sounding = f64::from(RATE) / (len + 0.5);
    1200.0 * (sounding / f).log2()
}

fn main() {
    let list = std::env::args().any(|a| a == "--list");
    println!("theme     level  rows  semitone clash  on a beat  tritone  notes outside the scale");
    for id in ThemeId::ALL {
        let t = theme(id);
        for level in [game_level(id), 3] {
            let r = review(t, level, list);
            let pct = |n: usize, of: usize| if of == 0 { 0.0 } else { 100.0 * n as f64 / of as f64 };
            println!(
                "{:9} {:>5} {:>5} {:>8} {:>5.1}% {:>9} {:>7.1}% {:>6} of {:<4} {:>4.1}%",
                id.name(),
                level,
                r.rows,
                r.semitone_rows,
                pct(r.semitone_rows, r.sounding_rows),
                r.semitone_strong,
                pct(r.tritone_rows, r.sounding_rows),
                r.outside,
                r.notes,
                pct(r.outside, r.notes)
            );
            for line in &r.first {
                println!("            {line}");
            }
        }
    }
    println!();
    println!("stingers against the theme they may sound over (root of the stinger's theme minus the theme's, semitones):");
    for s in [ThemeId::Fear, ThemeId::Hearth] {
        let line: Vec<String> = ThemeId::ALL.iter().map(|&o| format!("{} {:+}", o.name(), i32::from(theme(s).root) - i32::from(theme(o).root))).collect();
        println!("  {} stinger: {}", s.name(), line.join(", "));
    }
    println!();
    println!("plucked string, cents sharp of the note (0 is in tune; 100 is the next semitone):");
    for (id, l) in ThemeId::ALL.iter().flat_map(|&id| theme(id).layers.iter().map(move |l| (id, l))) {
        if l.ins.wave != Wave::Pluck {
            continue;
        }
        let root = i32::from(theme(id).root);
        let mut notes: Vec<i32> = l.rows.iter().chain(l.alt).filter_map(|&c| sounding(c, &[]).and_then(|p| p.first().copied())).map(|p| root + p).collect();
        notes.sort_unstable();
        notes.dedup();
        let line: Vec<String> = notes.iter().map(|&m| format!("{}{} {:+.0}", name_of(m), m / 12 - 1, pluck_cents(m))).collect();
        println!("  {} voice {}: {}", id.name(), l.voice, line.join(", "));
    }
}
