use super::*;

fn ins(wave: Wave, duty: u8) -> Instrument {
    Instrument { wave, duty, attack: 0, decay: 0, sustain: 255, release: 200, volume: 255, sweep: 0 }
}

fn run(s: &mut Synth, n: usize) -> Vec<i16> {
    let mut v = vec![0i16; n];
    s.render(&mut v);
    v
}

fn crossings(v: &[i16]) -> usize {
    v.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count()
}

#[test]
fn duty_ratios() {
    for (duty, per_mille) in [(0u8, 125usize), (1, 250), (2, 500), (3, 750)] {
        let mut s = Synth::new();
        s.note_on(0, ins(Wave::Square, duty), 60 * 16);
        let out = run(&mut s, 20000);
        let high = out.iter().filter(|&&x| x > 0).count() * 1000 / out.len();
        assert!(high.abs_diff(per_mille) < 20, "duty {duty}: {high}");
    }
}

#[test]
fn release_ends_in_silence() {
    let mut s = Synth::new();
    s.note_on(0, ins(Wave::Square, 2), 60 * 16);
    run(&mut s, 500);
    assert!(s.busy(0));
    s.note_off(0);
    let out = run(&mut s, 400);
    assert!(out[..50].iter().any(|&x| x != 0));
    assert!(!s.busy(0) || out[399] == 0);
    let out = run(&mut s, 100);
    assert!(!s.busy(0));
    assert!(out.iter().all(|&x| x == 0));
}

#[test]
fn gain_ramp_is_smooth() {
    let mut s = Synth::new();
    s.note_on(0, ins(Wave::Triangle, 0), 24 * 16);
    let a = run(&mut s, 300);
    s.set_gain(0, 0, 1000);
    let b = run(&mut s, 1200);
    let all: Vec<i16> = a.into_iter().chain(b).collect();
    // The first samples are the low-pass settling on the note's start, not the ramp.
    let max = all[16..].windows(2).map(|w| (w[1] as i32 - w[0] as i32).abs()).max().unwrap();
    assert!(max < 50, "{max}");
    assert!(all[1500 - 1].abs() < 5 && all[1400..].iter().all(|&x| x.abs() < 5));
}

#[test]
fn set_pitch_doubles_crossings() {
    let mut s = Synth::new();
    s.note_on(0, ins(Wave::Square, 2), 69 * 16);
    let a = crossings(&run(&mut s, 44100));
    s.set_pitch(0, 81 * 16);
    let b = crossings(&run(&mut s, 44100));
    assert!(b > a * 2 - 10 && b < a * 2 + 10, "{a} {b}");
}

#[test]
fn eight_voices_in_range() {
    let mut s = Synth::new();
    for v in 0..VOICES {
        s.note_on(v, ins(Wave::Square, 2), 60 * 16);
    }
    let out = run(&mut s, 4000);
    let peak = out.iter().map(|&x| (x as i32).abs()).max().unwrap();
    assert!(peak > 16384 && peak <= 32767, "{peak}");
}

#[test]
fn eight_loud_voices_never_wrap_with_master() {
    let mut s = Synth::new();
    s.set_master(512);
    for v in 0..VOICES {
        s.note_on(v, ins(Wave::Square, 2), (48 + 3 * v as u16) * 16);
    }
    let out = run(&mut s, 8000);
    let peak = out.iter().map(|&x| (x as i32).abs()).max().unwrap();
    assert!(peak > 20000 && peak <= 32767, "{peak}");
    // A wrap would swing a sample across the whole range; a square edge is bounded.
    let jump = out.windows(2).map(|w| (w[1] as i32 - w[0] as i32).abs()).max().unwrap();
    assert!(jump < 50000, "{jump}");
}

#[test]
fn soft_limit_is_monotone_and_bounded() {
    let mut last = 0;
    for x in (0..200_000).step_by(37) {
        let y = i32::from(soft_limit(x));
        assert!(y >= last && y <= 32767);
        if x <= 20000 {
            assert_eq!(y, x as i32);
        }
        assert_eq!(i32::from(soft_limit(-x)), -y);
        last = y;
    }
}

#[test]
fn set_duty_changes_the_width() {
    let mut s = Synth::new();
    s.note_on(0, ins(Wave::Square, 2), 60 * 16);
    run(&mut s, 2000);
    let ratio = |v: &[i16]| v.iter().filter(|&&x| x > 0).count() * 1000 / v.len();
    let a = ratio(&run(&mut s, 8000));
    s.set_duty(0, 0);
    run(&mut s, 200);
    let b = ratio(&run(&mut s, 8000));
    assert!(a.abs_diff(500) < 30 && b.abs_diff(125) < 30, "{a} {b}");
}

fn song() -> Synth {
    let mut s = Synth::new();
    let mut i = ins(Wave::Square, 1);
    i.attack = 100;
    i.decay = 300;
    i.sustain = 120;
    s.note_on(0, i, 57 * 16 + 5);
    s.note_on(2, ins(Wave::Triangle, 0), 64 * 16);
    s.note_on(3, ins(Wave::Noise, 0), 60 * 16);
    s.play(4, Note { wave: Wave::Square, pitch: 72, frames: 900, volume: 200, decay: true });
    s.set_gain(2, 100, 500);
    s
}

#[test]
fn chunking_and_determinism() {
    let a = run(&mut song(), 1000);
    let mut s = song();
    let mut b = Vec::new();
    for n in [7, 64, 929] {
        b.extend(run(&mut s, n));
    }
    assert_eq!(a, b);
    assert_eq!(a, run(&mut song(), 1000));
}

const NEW: [Wave; 6] = [
    Wave::Table(table::ORGAN),
    Wave::Table(table::REED),
    Wave::Pluck,
    Wave::Bell,
    Wave::Metal,
    Wave::Table(99),
];

fn second_diff(v: &[i64]) -> i64 {
    v.windows(3).map(|w| (w[2] - 2 * w[1] + w[0]).abs()).sum()
}

#[test]
fn pulse_aliases_less_than_naive() {
    let step = phase_step(100);
    let (mut phase, mut a, mut b) = (0u32, Vec::new(), Vec::new());
    for _ in 0..2000 {
        a.push(pulse(phase, step, 1 << 30));
        b.push(if phase < 1 << 30 { 32767 } else { -32767 });
        phase = phase.wrapping_add(step);
    }
    let (aa, naive) = (second_diff(&a), second_diff(&b));
    assert!(aa * 10 < naive * 8, "{aa} {naive}");
}

#[test]
fn new_waves_sound_and_end() {
    for w in NEW {
        let mut s = Synth::new();
        let mut i = ins(w, 0);
        i.release = 300;
        s.note_on(0, i, 60 * 16);
        let out = run(&mut s, 3000);
        let peak = out.iter().map(|&x| (x as i32).abs()).max().unwrap();
        assert!(peak > 1000, "{w:?} {peak}");
        s.note_off(0);
        run(&mut s, 400);
        assert!(!s.busy(0), "{w:?}");
        assert!(run(&mut s, 100).iter().all(|&x| x == 0), "{w:?}");
    }
}

#[test]
fn pluck_decays_by_itself() {
    let mut s = Synth::new();
    s.note_on(0, ins(Wave::Pluck, 0), 60 * 16);
    let out = run(&mut s, 22050);
    let e = |r: &[i16]| r.iter().map(|&x| (x as i64).abs()).sum::<i64>();
    assert!(e(&out[19845..]) * 4 < e(&out[..2205]), "{} {}", e(&out[..2205]), e(&out[19845..]));
}

/// One second of a held note of a wave at a MIDI pitch.
fn held(wave: Wave, duty: u8, midi: u8) -> Vec<i16> {
    let mut s = Synth::new();
    s.note_on(0, ins(wave, duty), u16::from(midi) * 16);
    run(&mut s, crate::RATE as usize)
}

/// Cents a plucked string is above its note, heard over its first 48 periods or so (a high
/// string rings for a twentieth of a second).
fn pluck_cents(midi: u8) -> f64 {
    let out = held(Wave::Pluck, 0, midi);
    let period = f64::from(crate::RATE) / crate::hear::hz(f64::from(midi));
    let len = ((100.0 * period) as usize + 64).min(out.len() - 64);
    crate::hear::cents_off(&out[64..64 + len], f64::from(midi), 32)
}

/// The plucked string sounds at its note from MIDI 48 to 96, to 3 cents. With a delay line of
/// a whole number of samples it was 3 to 23 cents sharp, a different amount on each note.
#[test]
fn the_plucked_string_is_in_tune() {
    let mut bad = Vec::new();
    for midi in 48..=96 {
        let cents = pluck_cents(midi);
        if cents.abs() > 3.0 {
            bad.push(format!("MIDI {midi}: {cents:+.1} cents"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join(", "));
}

#[test]
fn the_sine_and_the_allpass_coefficient_are_right() {
    for (x, want) in [(0.0f64, 0.0f64), (0.3, 0.3f64.sin()), (-0.9, (-0.9f64).sin()), (1.5, 1.5f64.sin())] {
        let got = sin_q28((x * 268_435_456.0) as i64) as f64 / 268_435_456.0;
        assert!((got - want).abs() < 2e-5, "sin {x}: {got} for {want}");
    }
    // A delay of one sample is the allpass that does nothing: its coefficient is 0.
    assert_eq!(allpass_coef(65536, 100 << 16), 0);
    // For a long period the coefficient is (1 - d) / (1 + d).
    let c = allpass_coef(32768, 400 << 16);
    assert!((c - 65536 / 3).abs() < 8, "{c}");
    let c = allpass_coef(3 * 32768, 400 << 16);
    assert!((c + 65536 / 5).abs() < 8, "{c}");
    // For a short one it differs: the plain formula would give -13107 here.
    assert!(allpass_coef(3 * 32768, 11 << 16) < -13107 - 500);
}

/// A high bell keeps its partials under half the sample rate: its wave repeats every period
/// (nothing folds back between the harmonics), and it sounds at its note.
#[test]
fn a_high_harmonic_bell_does_not_fold_back() {
    // Low notes keep the full depth, the church bell too.
    for duty in 0..=3 {
        assert_eq!(bell_index(phase_step(60), duty), BELL_INDEX, "duty {duty}");
    }
    assert!(bell_index(phase_step(100), 1) < BELL_INDEX / 4);
    assert_eq!(bell_index(phase_step(127), 1), 0);
    for duty in 1..=3 {
        for midi in [88u8, 96, 100, 105, 108] {
            let out = held(Wave::Bell, duty, midi);
            let cents = crate::hear::cents_off(&out[200..6200], f64::from(midi), 256);
            assert!(cents.abs() <= 5.0, "bell duty {duty} at MIDI {midi}: {cents:+.1} cents");
            // Energy outside the harmonics shows as a wave that does not repeat.
            let period = f64::from(crate::RATE) / crate::hear::hz(f64::from(midi) + cents / 100.0);
            let lag = (period * (256.0 / period).round()).round() as usize;
            let (a, b) = (&out[200..3200], &out[200 + lag..3200 + lag]);
            let dot: f64 = a.iter().zip(b).map(|(&x, &y)| f64::from(x) * f64::from(y)).sum();
            let (ea, eb): (f64, f64) = (a.iter().map(|&x| f64::from(x).powi(2)).sum(), b.iter().map(|&x| f64::from(x).powi(2)).sum());
            let alike = dot / (ea * eb).sqrt();
            assert!(alike > 0.95, "bell duty {duty} at MIDI {midi} repeats only {alike:.3}");
        }
    }
}

#[test]
fn bell_pitch_is_near() {
    let mut s = Synth::new();
    s.note_on(0, ins(Wave::Bell, 0), 60 * 16);
    let out = run(&mut s, 22050);
    let n = crossings(&out[11025..]);
    assert!(n > 105 && n < 155, "{n}");
}

/// The largest step between two neighbouring samples.
fn largest_step(v: &[i16]) -> i32 {
    v.windows(2).map(|w| (i32::from(w[1]) - i32::from(w[0])).abs()).max().unwrap_or(0)
}

#[test]
fn a_note_that_replaces_a_sounding_one_does_not_click() {
    let soft = Instrument { wave: Wave::Triangle, duty: 0, attack: 200, decay: 0, sustain: 255, release: 200, volume: 255, sweep: 0 };
    let mut s = Synth::new();
    s.note_on(0, soft, 48 * 16);
    let mut heard = run(&mut s, 3000);
    let inside = largest_step(&heard[1000..]);
    let peak = heard[1000..].iter().map(|&x| i32::from(x).abs()).max().unwrap();
    // Cut the note while its wave is near the top.
    while i32::from(*heard.last().unwrap()).abs() * 10 < peak * 9 {
        heard.extend(run(&mut s, 1));
    }
    let at = heard.len();
    s.note_on(0, soft, 55 * 16);
    heard.extend(run(&mut s, 600));
    let across = largest_step(&heard[at - 1..]);
    assert!(across <= inside * 3, "a step of {across} at the cut; {inside} inside the note");
}

#[test]
fn a_pulse_that_replaces_a_pulse_starts_as_it_did() {
    // No fade under the hard waves: the second note's first samples are its own.
    let hard = ins(Wave::Square, 2);
    let mut alone = Synth::new();
    alone.note_on(0, hard, 60 * 16);
    let want = run(&mut alone, 300);
    let mut s = Synth::new();
    s.note_on(0, hard, 67 * 16);
    run(&mut s, 3001);
    s.note_on(0, hard, 60 * 16);
    let got = run(&mut s, 300);
    // The DC blocker and the low-pass remember the first note, so compare loosely.
    let far = want.iter().zip(&got).filter(|(a, b)| (i32::from(**a) - i32::from(**b)).abs() > 2000).count();
    assert!(far <= 6, "{far} samples differ");
}

#[test]
fn a_shot_that_ends_above_zero_fades_instead_of_stopping_dead() {
    let mut s = Synth::new();
    s.play(0, Note { wave: Wave::Triangle, pitch: 48, frames: 2000, volume: 255, decay: false });
    let heard = run(&mut s, 2600);
    let inside = largest_step(&heard[..1990]);
    assert!(largest_step(&heard[1990..]) <= inside * 3, "{} at the end; {inside} inside", largest_step(&heard[1990..]));
    assert!(heard[2300..].iter().all(|&x| x == 0), "and then it is silent");
}

/// How alike a bell note is to itself one period later, in parts of 1000 (1000 is periodic).
fn bell_periodic(duty: u8) -> i64 {
    let mut s = Synth::new();
    // MIDI 45 is 110 Hz: 2205 samples hold 11 periods, an odd count, so a partial at two and
    // a half times the note (the church bell's) comes back upside down.
    s.note_on(0, ins(Wave::Bell, duty), 45 * 16);
    let out = run(&mut s, 6000);
    let (a, b) = (&out[500..2705], &out[2705..4910]);
    let dot: i64 = a.iter().zip(b).map(|(&x, &y)| i64::from(x) * i64::from(y)).sum();
    let (ea, eb): (i64, i64) = (a.iter().map(|&x| i64::from(x) * i64::from(x)).sum(), b.iter().map(|&x| i64::from(x) * i64::from(x)).sum());
    dot * 1000 / (((ea as f64) * (eb as f64)).sqrt() as i64).max(1)
}

#[test]
fn the_harmonic_bells_repeat_every_period_and_the_church_bell_does_not() {
    let church = bell_periodic(0);
    assert!(church < 300, "the church bell repeats: {church} of 1000");
    for duty in 1..=3 {
        let p = bell_periodic(duty);
        // Not 1000: the modulation dies away, so the timbre itself changes between the two windows.
        assert!(p >= 650, "bell duty {duty}: {p} of 1000 (church {church})");
    }
}

#[test]
fn metal_differs_from_noise() {
    let mut a = Synth::new();
    let mut b = Synth::new();
    a.note_on(0, ins(Wave::Noise, 0), 100 * 16);
    b.note_on(0, ins(Wave::Metal, 0), 100 * 16);
    assert_ne!(run(&mut a, 500), run(&mut b, 500));
}

#[test]
fn new_waves_chunk_and_repeat() {
    let make = || {
        let mut s = Synth::new();
        for (v, w) in NEW.iter().enumerate() {
            s.note_on(v, ins(*w, 0), (48 + 5 * v as u16) * 16);
        }
        s
    };
    let a = run(&mut make(), 1500);
    let mut s = make();
    let mut b = Vec::new();
    for n in [1, 63, 500, 936] {
        b.extend(run(&mut s, n));
    }
    assert_eq!(a, b);
    assert_eq!(a, run(&mut make(), 1500));
}
