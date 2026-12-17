//! Reads the scores and reports what can sound out of tune: notes of two voices a semitone
//! apart at the same time, notes outside the theme's own scale, the notes a stinger sounds over
//! each theme, and how far a rendered plucked string is from its pitch. It prints tables.
//!
//! `cargo run -p audio --example harmony --release [-- --list]`
//!
//! The reading of the scores is the library's (`audio::themes::harmony`), the same that the
//! theme test M9 uses.

use audio::score::Cell;
use audio::themes::harmony::{in_key, name_of, pitched, pitches_of, review, scale_of};
use audio::{themes::theme, Instrument, Synth, ThemeId, Wave, RATE};

/// The level the game plays a theme at most of the time (app-game music.rs).
fn game_level(id: ThemeId) -> u8 {
    match id {
        ThemeId::Day | ThemeId::Night | ThemeId::Tension => 1,
        ThemeId::Fear => 3,
        _ => 2,
    }
}

/// How alike `x` is to itself `lag` samples later over `n` samples: 1 for a wave that repeats.
fn alike(x: &[f64], lag: usize, n: usize) -> f64 {
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (a, b) = (x[i], x[i + lag]);
        ab += a * b;
        aa += a * a;
        bb += b * b;
    }
    if aa > 0.0 && bb > 0.0 {
        ab / (aa * bb).sqrt()
    } else {
        0.0
    }
}

/// How many cents sharp a plucked string of the synth sounds at a MIDI note: a note is rendered
/// and its period found by autocorrelation, near one period first and then at 2, 4, 8, 16 and 32.
fn pluck_cents(midi: i32) -> f64 {
    let ins = Instrument { wave: Wave::Pluck, duty: 0, attack: 0, decay: 0, sustain: 255, release: 200, volume: 255, sweep: 0 };
    let mut s = Synth::new();
    s.note_on(0, ins, (midi * 16) as u16);
    let mut out = vec![0i16; RATE as usize];
    s.render(&mut out);
    let want = f64::from(RATE) / (440.0 * 2f64.powf(f64::from(midi - 69) / 12.0));
    let x: Vec<f64> = out[64..64 + ((100.0 * want) as usize).min(out.len() - 128)].iter().map(|&v| f64::from(v)).collect();
    let n = x.len() - (32.5 * want) as usize - 3;
    let best = |lo: usize, hi: usize| (lo.max(1)..=hi).max_by(|&a, &b| alike(&x, a, n).total_cmp(&alike(&x, b, n))).unwrap();
    let mut lag = best((want * 0.94).floor() as usize, (want * 1.06).ceil() as usize);
    let half = ((want * 0.4) as usize).max(1);
    for _ in 0..5 {
        lag = best(2 * lag - half, 2 * lag + half);
    }
    let (a, b, c) = (alike(&x, lag - 1, n), alike(&x, lag, n), alike(&x, lag + 1, n));
    let bend = a - 2.0 * b + c;
    let fine = if bend < 0.0 { 0.5 * (a - c) / bend } else { 0.0 };
    1200.0 * (want * 32.0 / (lag as f64 + fine)).log2()
}

fn main() {
    let list = std::env::args().any(|a| a == "--list");
    let pct = |n: usize, of: usize| if of == 0 { 0.0 } else { 100.0 * n as f64 / of as f64 };
    println!("theme     level  rows  semitone clash  starts on a beat  accompaniment  tritone  notes outside the scale (too long or on a beat)");
    for id in ThemeId::ALL {
        let t = theme(id);
        let root = i32::from(t.root);
        for level in [game_level(id), 3] {
            let r = review(t, level);
            let wrong = r.strays.iter().filter(|n| n.rows > 1 || n.on_beat).count();
            println!(
                "{:9} {:>5} {:>5} {:>8} {:>5.1}% {:>17} {:>14} {:>7.1}% {:>6} of {:<4} ({wrong})",
                id.name(),
                level,
                r.rows,
                r.clash_rows,
                pct(r.clash_rows, r.sounding_rows),
                r.beat_starts,
                r.accompaniment_rows,
                pct(r.tritone_rows, r.sounding_rows),
                r.strays.len(),
                r.notes
            );
            for c in r.clashes.iter().take(if list { usize::MAX } else { 3 }) {
                println!(
                    "            bar {} row {}: voice {} {} against voice {} {}{}{}",
                    c.bar,
                    c.in_bar,
                    c.voices.0,
                    name_of(root + c.pitches.0),
                    c.voices.1,
                    name_of(root + c.pitches.1),
                    if c.starts && c.on_beat { " (starts on a beat)" } else { "" },
                    if c.accompaniment { " (accompaniment)" } else { "" }
                );
            }
            if list {
                for n in &r.strays {
                    println!("            bar {} row {}: voice {} {} is outside the scale for {} rows{}", n.bar, n.in_bar, n.voice, name_of(root + n.pitch), n.rows, if n.on_beat { " (on a beat)" } else { "" });
                }
            }
        }
    }
    println!();
    println!("the scale of each theme (its seven most-sounding pitch classes):");
    for id in ThemeId::ALL {
        let t = theme(id);
        let scale = scale_of(t);
        let names: Vec<&str> = (0..12).filter(|&pc| scale.has(pc)).map(|pc| name_of(i32::from(t.root) + pc)).collect();
        println!("  {:9} {}", id.name(), names.join(" "));
    }
    println!();
    println!("the notes of each stinger: as written, then as it sounds over each theme (moved into that theme's scale):");
    for from in ThemeId::ALL {
        let s = &theme(from).stinger;
        if !pitched(s) {
            println!("  {:9} noise: it has no key", from.name());
            continue;
        }
        let notes = |cells: &mut dyn Iterator<Item = Cell>| -> String {
            let v: Vec<&str> = cells.flat_map(pitches_of).map(|p| name_of(i32::from(theme(from).root) + p)).collect();
            v.join(" ")
        };
        println!("  {:9} {}", from.name(), notes(&mut s.rows.iter().copied()));
        for over in ThemeId::ALL {
            let scale = scale_of(theme(over));
            let offset = i32::from(theme(from).root) - i32::from(theme(over).root);
            let moved = notes(&mut s.rows.iter().map(|&c| in_key(c, offset, &scale)));
            if moved != notes(&mut s.rows.iter().copied()) {
                println!("              over {:9} {}", over.name(), moved);
            }
        }
    }
    println!();
    println!("plucked string, cents sharp of the note, measured on a rendered note (0 is in tune; 100 is the next semitone):");
    for (id, l) in ThemeId::ALL.iter().flat_map(|&id| theme(id).layers.iter().map(move |l| (id, l))) {
        if l.ins.wave != Wave::Pluck {
            continue;
        }
        let root = i32::from(theme(id).root);
        let mut notes: Vec<i32> = l.rows.iter().chain(l.alt).flat_map(|&c| pitches_of(c)).map(|p| root + p).collect();
        notes.sort_unstable();
        notes.dedup();
        let line: Vec<String> = notes.iter().map(|&m| format!("{}{} {:+.1}", name_of(m), m / 12 - 1, pluck_cents(m))).collect();
        println!("  {} voice {}: {}", id.name(), l.voice, line.join(", "));
    }
    let all: Vec<f64> = (48..=96).map(pluck_cents).collect();
    let worst = all.iter().fold(0.0f64, |w, c| w.max(c.abs()));
    println!("  every note from MIDI 48 to 96: at most {worst:.1} cents off");
}
