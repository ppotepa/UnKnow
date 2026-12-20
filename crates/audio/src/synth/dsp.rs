//! The sample-level helpers of the synthesizer: noise register, band-limited edges, sine.

use super::SINE;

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
