//! The sample-level helpers of the synthesizer: noise register, band-limited edges, sine, the tuning of the string and the bell.

use super::{BELL_INDEX, BELL_RATIO, SINE};

pub(super) fn lfsr_next(l: u16, short: bool) -> u16 {
    let bit = (l ^ (l >> if short { 6 } else { 1 })) & 1;
    (l >> 1) | (bit << 14)
}

pub(super) fn blep_after(d: u32, step: u32) -> i64 {
    if d >= step {
        return 0;
    }
    let t = ((d as u64) << 16) / step as u64;
    let t = t as i64;
    2 * t - ((t * t) >> 16) - 65536
}

pub(super) fn blep_before(e: u32, step: u32) -> i64 {
    if e == 0 || e > step {
        return 0;
    }
    let u = 65536 - (((e as u64) << 16) / step as u64) as i64;
    (u * u) >> 16
}

/// An anti-aliased pulse wave, high while `phase < limit`, with PolyBLEP at both edges.
pub(super) fn pulse(phase: u32, step: u32, limit: u32) -> i64 {
    let a = 32767i64;
    let naive = if phase < limit { a } else { -a };
    let rise = blep_after(phase, step) + blep_before(0u32.wrapping_sub(phase), step);
    let fall = blep_after(phase.wrapping_sub(limit), step)
        + blep_before(limit.wrapping_sub(phase), step);
    (naive + ((a * (rise - fall)) >> 16)).clamp(-a, a)
}

pub(super) fn sine(phase: u32) -> i64 {
    let i = (phase >> 24) as usize;
    let f = ((phase >> 8) & 0xffff) as i64;
    let a = SINE[i] as i64;
    let b = SINE[(i + 1) & 255] as i64;
    a + (((b - a) * f) >> 16)
}

/// Passes samples below 20000 unchanged and bends the rest smoothly toward 32767, never past it.
pub(super) fn soft_limit(x: i64) -> i16 {
    const KNEE: i64 = 20000;
    const ROOM: i64 = 32767 - KNEE;
    let m = x.abs();
    let o = if m <= KNEE {
        m
    } else {
        let e = m - KNEE;
        KNEE + ROOM * e / (e + ROOM)
    };
    (if x < 0 { -o } else { o }) as i16
}

/// Pi in 4.28 fixed point.
const PI_Q28: i64 = 843_314_857;

/// The sine of `x` radians, both in 4.28 fixed point, for `x` from about -1.6 to 1.6 (a Taylor
/// series to the ninth power: exact to a few parts in a million there).
pub(super) fn sin_q28(x: i64) -> i64 {
    const ONE: i64 = 1 << 28;
    let x2 = (x * x) >> 28;
    let mut t = ONE - x2 / 72;
    t = ONE - (((x2 / 42) * t) >> 28);
    t = ONE - (((x2 / 20) * t) >> 28);
    t = ONE - (((x2 / 6) * t) >> 28);
    (x * t) >> 28
}

/// The coefficient (16.16) of the first-order allpass that delays a wave of `period` samples
/// (16.16) by `delay` samples (16.16, 0.5 to 1.5): sin((1 - d) w) / sin((1 + d) w) with w = pi /
/// period. The plain (1 - d) / (1 + d) is right only for low notes; it is 8 cents off at MIDI 94.
pub(super) fn allpass_coef(delay: i64, period: i64) -> i32 {
    // w is held to 0.6, so that the sine's argument stays within its range (notes above MIDI 108).
    let w = ((PI_Q28 << 16) / period.max(1)).min(161_061_274);
    let a = sin_q28(((65536 - delay) * w) >> 16);
    let b = sin_q28(((65536 + delay) * w) >> 16);
    if b <= 0 {
        return 0;
    }
    ((a << 16) / b).clamp(-65535, 65535) as i32
}

/// The bell's modulation depth at the start of a note (16.16 radians): `BELL_INDEX`, or less
/// for a high note. A depth of I puts partials up to about I + 1.5 times the modulator above the note;
/// past half the sample rate they would fold back, out of tune with the note.
pub(super) fn bell_index(step: u32, duty: u8) -> u32 {
    let (num, den) = BELL_RATIO[usize::from(duty.min(3))];
    // Half the sample rate over the note's frequency, 16.16.
    let room = ((1u64 << 47) / u64::from(step.max(1))).min(1 << 40) as i64;
    let limit = (room - 65536) * den as i64 / num as i64 - 3 * 32768;
    limit.clamp(0, i64::from(BELL_INDEX)) as u32
}
