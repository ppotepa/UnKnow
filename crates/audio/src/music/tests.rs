use super::*;

fn cue(theme: ThemeId, intensity: u8) -> Cue {
    Cue { theme, intensity }
}

fn jump(v: &[i16]) -> i32 {
    v.windows(2).map(|w| (i32::from(w[1]) - i32::from(w[0])).abs()).max().unwrap_or(0)
}

fn flat() -> Feel {
    Feel { swing: 0, dynamics: &[], human: 0, seed: 1, rows_per_beat: 4, rows_per_bar: 16 }
}

static ROWS: [Cell; 4] = [Cell::N(0), Cell::Hold, Cell::N(7), Cell::Off];

fn echo_layer(sweep: u8) -> Layer {
    Layer {
        voice: 0,
        from: 0,
        ins: Instrument {
            wave: Wave::Square,
            duty: 2,
            attack: 0,
            decay: 0,
            sustain: 255,
            release: 100,
            volume: 200,
            sweep,
        },
        rows: &ROWS,
        echo: Some(crate::score::Echo { voice: 4, rows: 3, volume: 128, detune: 0 }),
        accents: &[],
        alt: &[],
    }
}

fn plain(rows: &'static [Cell], attack: u32) -> Layer {
    let mut l = echo_layer(0);
    l.echo = None;
    l.ins.volume = 120;
    l.ins.attack = attack;
    l.rows = rows;
    l
}

/// Plays rows 0.. of a layer, 1200 samples each, and returns the samples.
fn play_rows(l: &Layer, feel: &Feel, rows: usize) -> Vec<i16> {
    let mut synth = Synth::new();
    synth.set_master(MASTER);
    let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
    let mut out = vec![0i16; 1200 * rows];
    for idx in 0..rows {
        start_layer_row(&mut synth, &mut act, &mut later, l, 60, idx, feel);
        synth.render(&mut out[idx * 1200..(idx + 1) * 1200]);
    }
    out
}

fn peak(v: &[i16]) -> i32 {
    v.iter().map(|&x| i32::from(x).abs()).max().unwrap_or(0)
}

#[test]
fn accents_change_the_peaks() {
    static R: [Cell; 2] = [Cell::N(0), Cell::N(0)];
    let mut l = plain(&R, 0);
    l.accents = &[255, 64];
    let out = play_rows(&l, &flat(), 2);
    let (a, b) = (peak(&out[..1200]), peak(&out[1200..]));
    assert!(a > b * 3 && b > 0, "{a} {b}");
}

#[test]
fn dynamics_glide_within_a_bar() {
    static R: [Cell; 1] = [Cell::N(0)];
    let l = plain(&R, 0);
    let feel = Feel { dynamics: &[255, 64], ..flat() };
    let vols: Vec<u8> = (0..16).map(|i| plan(&l, &feel, i, i).unwrap().ins.volume).collect();
    assert!(vols.windows(2).all(|w| w[1] <= w[0]) && vols[0] > vols[15] + 40, "{vols:?}");
    assert_eq!(plan(&l, &feel, 16, 16).unwrap().ins.volume, 30);
}

#[test]
fn swing_delays_the_off_row_by_exactly_swing_ticks() {
    static R: [Cell; 2] = [Cell::N(0), Cell::N(2)];
    let l = plain(&R, 0);
    let feel = Feel { swing: 2, ..flat() };
    let mut synth = Synth::new();
    let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
    start_layer_row(&mut synth, &mut act, &mut later, &l, 60, 0, &feel);
    assert_eq!(act[0].map(|a| a.cell), Some(Cell::N(0)));
    start_layer_row(&mut synth, &mut act, &mut later, &l, 60, 1, &feel);
    assert_eq!(act[0].map(|a| a.cell), Some(Cell::N(0)));
    step_later(&mut synth, &mut act, &mut later);
    assert_eq!(act[0].map(|a| a.cell), Some(Cell::N(0)));
    step_later(&mut synth, &mut act, &mut later);
    assert_eq!(act[0].map(|a| a.cell), Some(Cell::N(2)));
    assert!(later[0].is_none());
    // Even rows stay on the grid.
    start_layer_row(&mut synth, &mut act, &mut later, &l, 60, 2, &feel);
    assert!(later[0].is_none());
}

#[test]
fn ghost_is_quieter_and_accent_louder_than_plain() {
    static P: [Cell; 1] = [Cell::N(0)];
    static G: [Cell; 1] = [Cell::Ghost(0)];
    static A: [Cell; 1] = [Cell::Acc(0)];
    let level = |r: &'static [Cell]| peak(&play_rows(&plain(r, 0), &flat(), 1));
    let (n, g, a) = (level(&P), level(&G), level(&A));
    assert!(g * 2 < n && n < a, "{g} {n} {a}");
}

#[test]
fn legato_keeps_the_envelope() {
    static L: [Cell; 3] = [Cell::N(0), Cell::Hold, Cell::Leg(7)];
    static N: [Cell; 3] = [Cell::N(0), Cell::Hold, Cell::N(7)];
    let after = |r: &'static [Cell]| {
        let out = play_rows(&plain(r, 600), &flat(), 3);
        (peak(&out[1200..2400]), peak(&out[2400..2500]))
    };
    let (before, leg) = after(&L);
    let (_, restart) = after(&N);
    assert!(leg * 10 >= before * 9, "{before} {leg}");
    assert!(restart * 2 < leg, "{leg} {restart}");
    // On a silent voice a legato note starts like N.
    let mut synth = Synth::new();
    let mut slot = None;
    apply_cell(&mut synth, 0, plain(&L, 0).ins, 60, Cell::Leg(3), 0, &mut slot);
    assert!(synth.busy(0) && slot.is_some());
}

/// Runs one layer's first row, then ticks: returns the active note per tick (age 0..).
fn run_ticks(l: &Layer, feel: &Feel, row: usize, ticks: usize) -> (Vec<Option<Active>>, Vec<i16>) {
    let mut synth = Synth::new();
    synth.set_master(MASTER);
    let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
    let mut seen = vec![];
    let mut out = vec![];
    start_layer_row(&mut synth, &mut act, &mut later, l, 60, row, feel);
    for t in 0..ticks {
        if t > 0 {
            for a in act.iter_mut().flatten() {
                a.age += 1;
            }
            step_later(&mut synth, &mut act, &mut later);
        }
        if let Some(a) = act[0].as_mut() {
            roll_tick(&mut synth, 0, a);
            effect_tick(&mut synth, 0, a);
        }
        seen.push(act[0]);
        let mut b = vec![0i16; 200];
        synth.render(&mut b);
        out.extend(b);
    }
    (seen, out)
}

fn first_sound(out: &[i16]) -> usize {
    out.iter().position(|&x| x != 0).unwrap_or(usize::MAX) / 200
}

#[test]
fn late_starts_after_the_row_and_after_swing() {
    static L: [Cell; 2] = [Cell::Late(0, 3), Cell::Late(0, 3)];
    static N: [Cell; 2] = [Cell::N(0), Cell::N(0)];
    let tick_of = |r: &'static [Cell], row| first_sound(&run_ticks(&plain(r, 0), &flat(), row, 8).1);
    assert_eq!(tick_of(&N, 0), 0);
    assert_eq!(tick_of(&L, 0), 3);
    let swung = Feel { swing: 2, ..flat() };
    assert_eq!(first_sound(&run_ticks(&plain(&L, 0), &swung, 1, 8).1), 5);
    assert_eq!(first_sound(&run_ticks(&plain(&N, 0), &swung, 1, 8).1), 2);
}

#[test]
fn roll_strikes_three_times_each_softer() {
    static R: [Cell; 1] = [Cell::Roll(0, 2)];
    let mut l = plain(&R, 0);
    l.ins.volume = 200;
    let (seen, out) = run_ticks(&l, &flat(), 0, 6);
    let vols: Vec<u8> = seen.iter().flatten().map(|a| a.ins.volume).collect();
    assert_eq!(vols, [200, 200 * 205 / 256, 200 * 205 / 256 * 205 / 256].iter().flat_map(|&v| [v as u8, v as u8]).collect::<Vec<_>>());
    let peaks: Vec<i32> = (0..3).map(|k| peak(&out[k * 400 + 20..k * 400 + 200])).collect();
    assert!(peaks[0] > peaks[1] && peaks[1] > peaks[2] && peaks[2] > 0, "{peaks:?}");
}

#[test]
fn grace_is_one_tick_then_the_note() {
    static G: [Cell; 1] = [Cell::Grace(2, 0)];
    let l = plain(&G, 0);
    let (seen, out) = run_ticks(&l, &flat(), 0, 3);
    let p: Vec<Pitch16> = seen.iter().flatten().map(pitch_of).collect();
    assert_eq!(p[0], p[1] + 32);
    assert_eq!(p[1], p[2]);
    // One attack: with a slow attack the level only rises through the row.
    let slow = plain(&G, 600);
    let (_, o) = run_ticks(&slow, &flat(), 0, 3);
    assert!(peak(&o[400..600]) > peak(&o[..200]), "single envelope");
    assert!(out.iter().any(|&x| x != 0));
}

#[test]
fn thump_is_a_triangle_even_on_noise_and_falls_an_octave() {
    static T: [Cell; 1] = [Cell::Thump(36)];
    let mut l = plain(&T, 0);
    l.ins.wave = Wave::Noise;
    l.echo = Some(crate::score::Echo { voice: 4, rows: 0, volume: 128, detune: 3 });
    let (seen, out) = run_ticks(&l, &flat(), 0, 5);
    assert!(out.iter().any(|&x| x != 0));
    let p: Vec<Pitch16> = seen.iter().flatten().map(pitch_of).collect();
    assert_eq!(p[0], p[3] + 12 * 16);
    assert_eq!(p[3], p[4]);
    let mut synth = Synth::new();
    let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
    start_layer_row(&mut synth, &mut act, &mut later, &l, 60, 0, &flat());
    assert_eq!(act[0].map(|a| a.ins.wave), Some(Wave::Triangle));
    assert!(synth.busy(4));
}

#[test]
fn alt_plays_on_every_second_pass() {
    static R: [Cell; 2] = [Cell::N(0), Cell::N(1)];
    static ALT: [Cell; 1] = [Cell::N(9)];
    let mut l = plain(&R, 0);
    l.alt = &ALT;
    let cells: Vec<Cell> = (0..8).map(|i| cell_at(&l, i).unwrap()).collect();
    use Cell::N;
    assert_eq!(cells, [N(0), N(1), N(9), N(1), N(0), N(1), N(9), N(1)]);
}

#[test]
fn detuned_unison_beats() {
    static R: [Cell; 1] = [Cell::N(0)];
    let mk = |detune| {
        let mut l = plain(&R, 0);
        l.echo = Some(crate::score::Echo { voice: 4, rows: 0, volume: 255, detune });
        l
    };
    let straight = play_rows(&mk(0), &flat(), 2);
    let beating = play_rows(&mk(1), &flat(), 2);
    assert_ne!(straight, beating);
    assert!(peak(&beating) > 0);
    let mut synth = Synth::new();
    let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
    start_layer_row(&mut synth, &mut act, &mut later, &mk(-1), 60, 0, &flat());
    assert_eq!(act[4].map(|a| a.detune), Some(-1));
    assert!(synth.busy(0) && synth.busy(4));
}

/// A unison double is a quiet chorus whatever the score says: a copy written 3 sixteenths
/// away at full volume plays 1 away at `UNISON_VOLUME`. A delayed echo keeps what it has.
#[test]
fn a_unison_double_is_held_to_a_chorus() {
    static R: [Cell; 4] = [Cell::N(0), Cell::Hold, Cell::Hold, Cell::Hold];
    let mk = |rows, detune| {
        let mut l = plain(&R, 0);
        l.echo = Some(crate::score::Echo { voice: 4, rows, volume: 255, detune });
        l
    };
    let copy = |l: &Layer, idx: usize| {
        let mut synth = Synth::new();
        let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
        for i in 0..=idx {
            start_layer_row(&mut synth, &mut act, &mut later, l, 60, i, &flat());
        }
        act[4].map(|a| (a.detune, a.ins.volume))
    };
    assert_eq!(copy(&mk(0, 3), 0), Some((UNISON_DETUNE, (120 * u32::from(UNISON_VOLUME) / 255) as u8)));
    assert_eq!(copy(&mk(0, -3), 0), Some((-UNISON_DETUNE, (120 * u32::from(UNISON_VOLUME) / 255) as u8)));
    assert_eq!(copy(&mk(2, 3), 2), Some((3, 120)));
}

#[test]
fn human_is_deterministic_per_seed() {
    static R: [Cell; 1] = [Cell::N(0)];
    let l = plain(&R, 0);
    let run = |seed| {
        let feel = Feel { human: 200, seed, ..flat() };
        (0..64).map(|i| plan(&l, &feel, i, i).map(|p| (p.ins.volume, p.delay)).unwrap()).collect::<Vec<_>>()
    };
    assert_eq!(run(7), run(7));
    assert_ne!(run(7), run(8));
    let a = run(7);
    assert!(a.iter().any(|x| x.1 == 1) && a.iter().any(|x| x.1 == 0));
    assert!(a.iter().all(|x| u32::from(x.0) <= 120 + 120 * 13 / 100 && u32::from(x.0) >= 120 * 87 / 100 - 1), "{a:?}");
    let calm = Feel { human: 0, ..flat() };
    assert!((0..16).all(|i| plan(&l, &calm, i, i).map(|p| (p.ins.volume, p.delay)) == Some((120, 0))));
}

#[test]
fn echo_starts_exactly_n_rows_later() {
    let l = echo_layer(0);
    let mut synth = Synth::new();
    let mut act = [None; MUSIC];
    let mut later = [None; MUSIC];
    for idx in 0..6 {
        start_layer_row(&mut synth, &mut act, &mut later, &l, 60, idx, &flat());
        assert!(synth.busy(0));
        assert_eq!(synth.busy(4), idx >= 3, "row {idx}");
        if idx == 3 {
            assert_eq!(act[4].map(|a| a.cell), Some(Cell::N(0)));
        }
    }
    assert!(act[4].is_some());
}

#[test]
fn echo_is_deterministic_and_chunk_free() {
    let l = echo_layer(0);
    let play = |chunks: &[usize]| {
        let mut synth = Synth::new();
        synth.set_master(MASTER);
        let mut act = [None; MUSIC];
        let mut later = [None; MUSIC];
        let mut out = Vec::new();
        for idx in 0..8 {
            start_layer_row(&mut synth, &mut act, &mut later, &l, 60, idx, &flat());
            let mut buf = vec![0i16; 1200];
            let mut at = 0;
            let mut i = 0;
            while at < buf.len() {
                let n = chunks[i % chunks.len()].min(buf.len() - at);
                synth.render(&mut buf[at..at + n]);
                at += n;
                i += 1;
            }
            out.extend(buf);
        }
        out
    };
    let a = play(&[1200]);
    assert_eq!(a, play(&[7, 64, 929]));
    assert_eq!(a, play(&[1200]));
    assert!(a.iter().any(|&x| x != 0));
}

#[test]
fn sweep_changes_the_duty_over_time() {
    let mut l = echo_layer(1);
    l.echo = None;
    let mut synth = Synth::new();
    let mut act = [None; MUSIC];
    let mut later = [None; MUSIC];
    start_layer_row(&mut synth, &mut act, &mut later, &l, 60, 0, &flat());
    let ratio = |v: &[i16]| v.iter().filter(|&&x| x > 0).count() * 1000 / v.len();
    let mut r = Vec::new();
    for _ in 0..3 {
        effect_tick(&mut synth, 0, act[0].as_ref().unwrap());
        let mut b = vec![0i16; 3000];
        synth.render(&mut b);
        r.push(ratio(&b[200..]));
        act[0].as_mut().unwrap().age += 1;
    }
    assert!(r[0].abs_diff(500) < 40 && r[1].abs_diff(250) < 40 && r[2].abs_diff(125) < 40, "{r:?}");
}

#[test]
fn vibrato_is_delayed_then_ramps() {
    assert!((0..=TICKS_PER_ROW).all(|a| vib_at(a) == 0));
    // Never deeper than 3 sixteenths of a semitone (19 cents), and that depth is reached.
    assert_eq!((0..40).map(vib_at).max().unwrap(), 3);
    assert_eq!((0..40).map(vib_at).min().unwrap(), -3);
    // Two ticks into the ramp it is at most a third of the full depth.
    assert!(vib_at(TICKS_PER_ROW + 2).abs() <= 1);
    // It ramps: the first swing is smaller than a later one.
    let swing = |from: u32| (from..from + 8).map(|a| vib_at(a).abs()).max().unwrap();
    assert!(swing(TICKS_PER_ROW) < swing(3 * TICKS_PER_ROW));
}

#[test]
fn chunking_is_invisible() {
    let make = || {
        let mut m = Music::new(3);
        m.cue(cue(ThemeId::Day, 3));
        m.cue_at(cue(ThemeId::Fear, 3), Quantum::Bar);
        m
    };
    let total = 3 * RATE as usize;
    let mut a = vec![0i16; total];
    make().render(&mut a);
    let mut b = vec![0i16; total];
    let mut m = make();
    let (mut at, mut i) = (0, 0);
    while at < total {
        let len = [7, 64, 929][i % 3].min(total - at);
        m.render(&mut b[at..at + len]);
        at += len;
        i += 1;
    }
    assert_eq!(a, b);
    assert!(a.iter().any(|&x| x != 0));
}

/// Largest step of a steady theme (square edges already jump this much).
fn steady(id: ThemeId) -> i32 {
    let mut m = Music::new(0);
    m.cue(cue(id, 3));
    let mut out = vec![0i16; 4 * RATE as usize];
    m.render(&mut out);
    jump(&out)
}

#[test]
fn no_click_around_switch_and_stinger() {
    // A square wave steps by its full height; a switch or stinger may add at most 4000.
    let limit = steady(ThemeId::Day).max(steady(ThemeId::Fear)) + 4000;
    let mut m = Music::new(0);
    m.cue(cue(ThemeId::Day, 3));
    let mut warm = vec![0i16; 2 * RATE as usize];
    m.render(&mut warm);
    m.cue(cue(ThemeId::Fear, 3));
    let mut out = vec![0i16; 2 * RATE as usize];
    m.render(&mut out);
    assert_eq!(m.now().theme, Some(ThemeId::Fear));
    assert!(jump(&out) < limit, "switch {}", jump(&out));
    m.stinger(ThemeId::Hearth);
    let mut out = vec![0i16; 2 * RATE as usize];
    m.render(&mut out);
    assert!(jump(&out) < limit, "stinger {}", jump(&out));
}

#[test]
fn bar_switch_lands_on_the_next_bar() {
    let mut m = Music::new(0);
    m.cue(cue(ThemeId::Day, 1));
    let mut buf = [0i16; 1];
    for _ in 0..30_000 {
        m.render(&mut buf);
    }
    m.cue_at(cue(ThemeId::Night, 1), Quantum::Bar);
    let before = m.now();
    assert_eq!(before.pending, Some(ThemeId::Night));
    let mut last = before;
    let mut switched = false;
    for _ in 0..100_000 {
        m.render(&mut buf);
        let now = m.now();
        if now.theme != last.theme {
            assert_eq!(now.theme, Some(ThemeId::Night));
            assert_eq!(now.beat, 0);
            assert_eq!(now.bar, before.bar + 1);
            assert_eq!(last.bar, before.bar);
            switched = true;
            break;
        }
        last = now;
    }
    assert!(switched);
}

#[test]
fn three_cues_in_a_beat_make_one_switch() {
    let mut m = Music::new(0);
    m.cue(cue(ThemeId::Day, 1));
    let mut buf = [0i16; 16];
    for _ in 0..1000 {
        m.render(&mut buf);
    }
    m.cue(cue(ThemeId::Fear, 3));
    m.cue(cue(ThemeId::Tension, 2));
    m.cue(cue(ThemeId::Tavern, 2));
    let mut seen = vec![];
    let mut last = m.now().theme;
    for _ in 0..(12 * RATE as usize / 16) {
        m.render(&mut buf);
        let t = m.now().theme;
        if t != last {
            seen.push(t);
            last = t;
        }
    }
    assert_eq!(seen, vec![Some(ThemeId::Tavern)]);
    assert_eq!(m.now().intensity, 2);
}

#[test]
fn music_off_is_near_silence() {
    let mut m = Music::new(0);
    m.cue(cue(ThemeId::Day, 3));
    let mut out = vec![0i16; RATE as usize];
    m.render(&mut out);
    m.set_music(false);
    let mut out = vec![0i16; 3000];
    m.render(&mut out);
    let peak = out[1000..].iter().map(|&x| i32::from(x).abs()).max().unwrap();
    assert!(peak <= 8, "{peak}");
    m.set_music(true);
    let mut out = vec![0i16; RATE as usize];
    m.render(&mut out);
    assert!(out.iter().any(|&x| x.unsigned_abs() > 100));
}

fn rms(v: &[i16]) -> u64 {
    let sum: u64 = v.iter().map(|&x| (i64::from(x) * i64::from(x)) as u64).sum();
    ((sum / v.len().max(1) as u64) as f64).sqrt() as u64
}

/// One second of Day at level 2 after two seconds of settling, with `change` applied in between.
fn day_after(change: impl Fn(&mut Music)) -> Vec<i16> {
    let mut m = Music::new(0);
    m.cue(cue(ThemeId::Day, 2));
    let mut out = vec![0i16; 2 * RATE as usize];
    m.render(&mut out);
    change(&mut m);
    let mut out = vec![0i16; 4 * RATE as usize];
    m.render(&mut out);
    out[3 * RATE as usize..].to_vec()
}

#[test]
fn the_volume_and_the_duck_lower_the_music_and_a_rest_silences_it() {
    let full = rms(&day_after(|_| {}));
    let half = rms(&day_after(|m| m.set_volume(super::DEFAULT_VOLUME / 2)));
    let ducked = rms(&day_after(|m| m.duck(50)));
    let resting = day_after(|m| m.rest(true));
    assert!(full > 160, "{full}");
    assert!(half * 10 < full * 7 && half * 10 > full * 3, "{half} of {full}");
    assert!(ducked * 10 < full * 7 && ducked * 10 > full * 3, "{ducked} of {full}");
    assert!(resting.iter().all(|&x| x.unsigned_abs() <= 8), "a rest is silent");
}

#[test]
fn a_rest_ends_and_the_music_is_back_and_effects_sound_through_it() {
    let mut m = Music::new(0);
    m.cue(cue(ThemeId::Day, 2));
    m.rest(true);
    let mut out = vec![0i16; 3 * RATE as usize];
    m.render(&mut out);
    assert!(m.resting());
    m.effect(0, crate::footstep(false));
    let mut out = vec![0i16; 2000];
    m.render(&mut out);
    assert!(out.iter().any(|&x| x.unsigned_abs() > 100), "a step sounds while the music rests");
    m.rest(false);
    let mut out = vec![0i16; 2 * RATE as usize];
    m.render(&mut out);
    assert!(rms(&out[RATE as usize..]) > 160, "the music is back");
}

#[test]
fn after_a_rest_the_theme_starts_from_its_first_bar() {
    let mut m = Music::new(0);
    m.cue(cue(ThemeId::Fear, 3));
    m.rest(true);
    // Fear's loop is 12 seconds: the clock runs through one pass while the music rests.
    let mut out = vec![0i16; RATE as usize];
    for _ in 0..13 {
        m.render(&mut out);
    }
    assert_eq!(m.passes(), 1);
    m.rest(false);
    m.render(&mut out);
    assert_eq!(m.passes(), 0, "the count of passes starts again");
    // A theme asked for during a rest is the one that comes back.
    m.rest(true);
    m.cue(cue(ThemeId::Day, 1));
    m.rest(false);
    m.render(&mut out);
    assert_eq!(m.now().theme, Some(ThemeId::Day));
}

#[test]
fn passes_count_the_loops_of_the_playing_theme() {
    let mut m = Music::new(0);
    assert_eq!(m.passes(), 0);
    m.cue(cue(ThemeId::Fear, 3));
    let mut out = vec![0i16; RATE as usize];
    m.render(&mut out);
    assert_eq!(m.passes(), 0);
    // Fear's loop is 12 seconds: after 13 it has come round once.
    for _ in 0..12 {
        m.render(&mut out);
    }
    assert_eq!(m.passes(), 1);
}

#[test]
fn every_theme_sounds_at_full_intensity() {
    for id in ThemeId::ALL {
        let mut m = Music::new(2);
        m.cue(cue(id, 3));
        let mut out = vec![0i16; 4 * RATE as usize];
        m.render(&mut out);
        let peak = out.iter().map(|&x| i32::from(x).abs()).max().unwrap();
        assert!(peak > 0, "{id:?} is silent");
    }
}
