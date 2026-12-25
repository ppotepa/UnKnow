//! The network's input vector built from the context's records (packet 5S1).
//!
//! One vector, one fixed order, integer fixed point. The first 69 places are the inputs the
//! network had before, each at a fixed position (three blocks, a block is zero when the decision
//! is not of that kind); the rest is a summary of the context's records. Every summary is a
//! count, a sum, a maximum or a minimum over the records, so the order of the records changes
//! nothing (the property the fingerprint of 3S6 has). The network does not read this vector yet:
//! 5S2 and 5S3 do; compare mode still feeds it `features_with` as before.
//!
//! | at | width | content |
//! |----|-------|---------|
//! | 0 (`WEIGH_AT`) | 39 | the weighing's inputs of `minds.rs` (`FEATURES`) |
//! | 39 (`SPEAK_AT`) | 12 | the speak decision's inputs (`SPEAK_FEATURES`) |
//! | 51 (`HEADS_AT`) | 18 | the head features of `mind::heads` (`HEAD_FEATURES`) |
//! | 69 (`CTX_AT`) | 13 | records of each kind, over the kind's cap (0..1), in the order of `context::NAMES` |
//! | +13 | 8 | relations: mean of liking, trust, familiarity, respect, resentment, obligation, reliability, suspicion (-1..1) |
//! | +21 | 8 | relations: the same eight, largest (-1..1) |
//! | +29 | 2 | relations: least liking, least trust (-1..1); 0 with no relation |
//! | +31 | 2 | the facing: present (bit), familiarity (0..1) |
//! | +33 | 2 | near: share not busy (0..1), nearest distance over 5 tiles (1 with nobody near) |
//! | +35 | 3 | needs: strongest, mean, how many press at 50 or more over six (0..1) |
//! | +38 | 2 | feelings: strongest, mean (0..1) |
//! | +40 | 6 | open records of each kind (offer, request, question, promise, pledge, loan) over 8 |
//! | +46 | 4 | heard: addressed to me, clarity below 34, 34 to 66, 67 and over, each over 3 |
//! | +50 | 4 | recalled: sureness below 34, 34 to 66, 67 and over, and told or rumoured, each over 3 |
//! | +54 | 4 | now: minute of the day over 1440, season over 3, silence over ten minutes, cooldown over ten minutes |
//! | +58 | 3 | candidates: largest urgency, largest relevance, mean cost (0..1) |
//! | +61 | 6 | self: things held over 8, the five traits (0..1) |
//! | +67 | 2 | the place is open (bit), all records over 64 |

use kernel::fx::Fx;
use lingua::mcl::{OpenKind, Record, Source};
use lingua::mcl::Context;

use crate::context::{kind_of, CAPS, KINDS};

/// The version of the layout; a change of any position or meaning raises it.
pub const VERSION: u16 = 1;
pub const WEIGH_AT: usize = 0;
pub const WEIGH_N: usize = super::FEATURES;
pub const SPEAK_AT: usize = WEIGH_AT + WEIGH_N;
pub const SPEAK_N: usize = super::SPEAK_FEATURES;
pub const HEADS_AT: usize = SPEAK_AT + SPEAK_N;
pub const HEADS_N: usize = super::HEAD_FEATURES;
/// Where the summary of the context begins.
pub const CTX_AT: usize = HEADS_AT + HEADS_N;
/// The summary's width.
pub const CTX_N: usize = 69;
/// The length of the vector.
pub const LEN: usize = CTX_AT + CTX_N;

/// The inputs the network had before, by the decision they belong to; a block not given is zero.
#[derive(Clone, Copy, Default)]
pub struct Old<'a> {
    pub weighing: Option<&'a [Fx]>,
    pub speak: Option<&'a [Fx]>,
    pub heads: Option<&'a [Fx]>,
}

fn ratio(n: i64, d: i64) -> Fx {
    if d <= 0 {
        return Fx::ZERO;
    }
    Fx((n.clamp(0, d) * 65_536 / d) as i32)
}

/// A value from -100 to 100 as -1..1.
fn signed(v: i64) -> Fx {
    Fx((v.clamp(-100, 100) * 65_536 / 100) as i32)
}

fn band(v: u8) -> usize {
    match v {
        0..=33 => 0,
        34..=66 => 1,
        _ => 2,
    }
}

fn open_at(k: OpenKind) -> usize {
    match k {
        OpenKind::Offer => 0,
        OpenKind::Request => 1,
        OpenKind::Question => 2,
        OpenKind::Promise => 3,
        OpenKind::Pledge => 4,
        OpenKind::Loan => 5,
    }
}

/// The input vector of a decision: the old blocks at their places, then the summary of `ctx`.
pub fn inputs(ctx: &Context, old: Old) -> Vec<Fx> {
    let mut x = vec![Fx::ZERO; LEN];
    for (at, n, block) in [(WEIGH_AT, WEIGH_N, old.weighing), (SPEAK_AT, SPEAK_N, old.speak), (HEADS_AT, HEADS_N, old.heads)] {
        if let Some(b) = block {
            debug_assert_eq!(b.len(), n);
            x[at..at + n.min(b.len())].copy_from_slice(&b[..n.min(b.len())]);
        }
    }
    let mut count = [0i64; KINDS];
    let (mut rel_n, mut rel_sum, mut rel_max) = (0i64, [0i64; 8], [i64::MIN; 8]);
    let (mut min_like, mut min_trust) = (i64::MAX, i64::MAX);
    let (mut facing, mut fam) = (false, 0i64);
    let (mut near_free, mut near_nearest) = (0i64, i64::MAX);
    let (mut need_max, mut need_sum, mut need_hard) = (0i64, 0i64, 0i64);
    let (mut feel_max, mut feel_sum) = (0i64, 0i64);
    let mut open = [0i64; 6];
    let (mut heard_addr, mut heard_band) = (0i64, [0i64; 3]);
    let (mut mem_band, mut mem_told) = ([0i64; 3], 0i64);
    let (mut minute, mut season, mut silence, mut cooldown) = (0i64, 0i64, 0i64, 0i64);
    let (mut urg, mut rel, mut cost_sum) = (0i64, 0i64, 0i64);
    let (mut holds, mut traits) = (0i64, [0i64; 5]);
    let mut place_open = false;
    for r in &ctx.records {
        count[kind_of(r)] += 1;
        match r {
            Record::SelfRec { holds: h, traits: t, .. } => {
                holds = h.len() as i64;
                traits = t.map(i64::from);
            }
            Record::Facing { familiarity, .. } => {
                facing = true;
                fam = i64::from(*familiarity);
            }
            Record::Near { busy, distance, .. } => {
                near_free += i64::from(!*busy);
                near_nearest = near_nearest.min(i64::from(*distance));
            }
            Record::Place { open, .. } => place_open |= *open,
            Record::Heard { clarity, addressed, .. } => {
                heard_addr += i64::from(*addressed);
                heard_band[band(*clarity)] += 1;
            }
            Record::Memory { sureness, source, .. } => {
                mem_band[band(*sureness)] += 1;
                mem_told += i64::from(matches!(source, Source::Told(_) | Source::Rumour));
            }
            Record::Relation { liking, trust, familiarity, respect, resentment, obligation, reliability, suspicion, .. } => {
                rel_n += 1;
                for (i, v) in [liking, trust, familiarity, respect, resentment, obligation, reliability, suspicion].into_iter().enumerate() {
                    let v = i64::from(*v);
                    rel_sum[i] += v;
                    rel_max[i] = rel_max[i].max(v);
                }
                min_like = min_like.min(i64::from(*liking));
                min_trust = min_trust.min(i64::from(*trust));
            }
            Record::Open { kind, .. } => open[open_at(*kind)] += 1,
            Record::Need { pressure, .. } => {
                let p = i64::from(*pressure);
                need_max = need_max.max(p);
                need_sum += p;
                need_hard += i64::from(p >= 50);
            }
            Record::Feeling { strength, .. } => {
                feel_max = feel_max.max(i64::from(*strength));
                feel_sum += i64::from(*strength);
            }
            Record::Now { minute: m, season: s, silence: si, cooldown: c, .. } => {
                minute = i64::from(*m);
                season = i64::from(*s);
                silence = i64::from(*si);
                cooldown = i64::from(*c);
            }
            Record::Candidate { urgency, relevance, cost, .. } => {
                urg = urg.max(i64::from(*urgency));
                rel = rel.max(i64::from(*relevance));
                cost_sum += i64::from(*cost);
            }
            Record::Thing { .. } => {}
        }
    }
    let mut at = CTX_AT;
    let mut put = |v: Fx| {
        x[at] = v;
        at += 1;
    };
    for k in 0..KINDS {
        put(ratio(count[k], CAPS[k] as i64));
    }
    for i in 0..8 {
        put(if rel_n > 0 { signed(rel_sum[i] / rel_n) } else { Fx::ZERO });
    }
    for i in 0..8 {
        put(if rel_n > 0 { signed(rel_max[i]) } else { Fx::ZERO });
    }
    put(if rel_n > 0 { signed(min_like) } else { Fx::ZERO });
    put(if rel_n > 0 { signed(min_trust) } else { Fx::ZERO });
    put(if facing { Fx::ONE } else { Fx::ZERO });
    put(ratio(fam, 100));
    let near_n = count[2];
    put(ratio(near_free, near_n));
    put(if near_n > 0 { ratio(near_nearest, 5) } else { Fx::ONE });
    put(ratio(need_max, 100));
    put(ratio(need_sum, 100 * count[9].max(1)));
    put(ratio(need_hard, 6));
    put(ratio(feel_max, 100));
    put(ratio(feel_sum, 100 * count[10].max(1)));
    for n in open {
        put(ratio(n, 8));
    }
    put(ratio(heard_addr, 3));
    for n in heard_band {
        put(ratio(n, 3));
    }
    for n in mem_band {
        put(ratio(n, 3));
    }
    put(ratio(mem_told, 3));
    put(ratio(minute, 1440));
    put(ratio(season, 3));
    put(ratio(silence, 10));
    put(ratio(cooldown, 10));
    put(ratio(urg, 100));
    put(ratio(rel, 100));
    put(ratio(cost_sum, 100 * count[12].max(1)));
    put(ratio(holds, 8));
    for t in traits {
        put(ratio(t, 100));
    }
    put(if place_open { Fx::ONE } else { Fx::ZERO });
    put(ratio(ctx.records.len() as i64, 64));
    debug_assert_eq!(at, LEN);
    x
}

#[cfg(test)]
mod hidden_tests;

#[cfg(test)]
mod tests;
