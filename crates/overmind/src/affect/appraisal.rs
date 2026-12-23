//! The appraisal of an event: how it moves the channels, the mood and a relation.

use super::*;

pub(super) const NEG1: Fx = Fx(-65536);

/// A percentage as `Fx` (`q(60)` is 0.6).
pub(super) fn q(p: i32) -> Fx {
    Fx(p * 65536 / 100)
}

pub(super) fn pos(x: Fx) -> Fx {
    x.max(Fx::ZERO)
}

pub(super) fn pct(u: Unit) -> i32 {
    u.0 as i32 * 100 / 65535
}

pub(super) fn unit_add(u: Unit, d: Fx) -> Unit {
    let v = u.0 as i64 + ((d.0 as i64 * 65535) >> 16);
    Unit(v.clamp(0, 65535) as u16)
}

pub(super) fn fx_add(v: Fx, d: Fx, lo: Fx, hi: Fx) -> Fx {
    (v + d).clamp(lo, hi)
}

/// Appraises one event for one person. The delta to the person's own state comes first; the
/// change to the person's view of the other comes second, only when a relation is given and
/// the event has a social meaning.
///
/// Negative events hit harder with neuroticism and when the other is resented, and softer
/// when the other is trusted; positive events land better with warmth and worse when the
/// other is resented.
pub fn appraise(a: &Appraisal, toward: Option<&Relation>, temper: &Temperament) -> (AffectDelta, Option<RelationDelta>) {
    let stranger = Relation::stranger();
    let rel = toward.unwrap_or(&stranger);
    let inten = a.intensity.to_fx();
    let neur = temper.neuroticism.to_fx();
    let warm = temper.warmth.to_fx();
    let resent = rel.resentment.to_fx();
    let gain_neg = q(75) + neur * q(50);
    let gain_pos = q(75) + warm * q(50);
    let neg_mod = (Fx::ONE + resent * q(50) - pos(rel.trust) * q(25)).max(q(25));
    let pos_mod = (Fx::ONE - resent * q(60) + pos(rel.liking) * q(25)).max(q(10));
    let cong = a.congruence.clamp(NEG1, Fx::ONE);
    let (p, n) = (pos(cong), pos(-cong));
    let ctl = a.control.clamp(NEG1, Fx::ONE);
    let ctl01 = (ctl + Fx::ONE) * q(50);
    let low = Fx::ONE - ctl01;
    let cert = a.certainty.clamp(Fx::ZERO, Fx::ONE);
    let surp = a.surprise.clamp(Fx::ZERO, Fx::ONE);
    let nov = a.novelty.clamp(NEG1, Fx::ONE);
    let (is_other, is_me) = (matches!(a.agency, Agency::Other(_)), matches!(a.agency, Agency::Me));

    let mut d = AffectDelta::ZERO;
    let mut add = |c: Channel, v: Fx| d.channels[ix(c)] = d.channels[ix(c)] + v;

    // Generic reading of the event, by congruence.
    let ng = n * inten * gain_neg * neg_mod;
    if is_other {
        add(Anger, ng * (q(40) + q(40) * ctl01));
        add(Frustration, ng * q(40));
        add(Fear, ng * low * q(40));
        add(Suspicion, ng * q(20));
    } else if is_me {
        add(Shame, ng * q(40));
        add(Guilt, ng * q(40));
        add(Sadness, ng * q(30));
        add(Frustration, ng * q(20));
    } else {
        add(Sadness, ng * (q(50) + q(30) * low));
        add(Frustration, ng * q(30) * ctl01);
        add(Anxiety, ng * q(30) * low);
    }
    add(Anxiety, ng * (Fx::ONE - cert) * q(40));
    let ps = p * inten * gain_pos * pos_mod;
    add(Joy, ps * q(60));
    add(Relief, ps * surp * q(50));
    add(Hope, ps * (Fx::ONE - cert) * q(30));
    if is_me {
        add(Pride, ps * q(50));
    }
    if is_other {
        add(Gratitude, ps * q(50));
    }
    add(Sadness, -(ps * q(20)));
    add(Anxiety, -(ps * q(20)));
    add(Frustration, -(ps * q(20)));
    add(Surprise, surp * inten * q(80));
    add(Interest, pos(nov) * inten * q(50));
    add(Boredom, pos(-nov) * (Fx::ONE - surp) * inten * q(30));
    add(Boredom, -(pos(nov) * inten * q(30)));

    // The social meaning.
    let sn = inten * gain_neg * neg_mod;
    let sp = inten * gain_pos * pos_mod;
    match a.social {
        Social::None => {}
        Social::Gift => {
            add(Gratitude, sp * q(60));
            add(Joy, sp * q(30));
            add(Suspicion, -(sp * q(10)));
        }
        Social::Help => {
            add(Gratitude, sp * q(50));
            add(Relief, sp * q(30));
        }
        Social::KeptPromise => {
            add(Relief, sp * q(30));
            add(Gratitude, sp * q(20));
            add(Joy, sp * q(20));
        }
        Social::BrokenPromise => {
            add(Sadness, sn * q(50));
            add(Frustration, sn * q(50));
            add(Anger, sn * (q(20) + resent * q(20)));
        }
        Social::Insult => {
            add(Anger, sn * q(80));
            add(Frustration, sn * q(30));
            add(Shame, sn * q(20) * low);
        }
        Social::Threat => {
            add(Fear, sn * q(70));
            add(Anxiety, sn * q(50));
            add(Suspicion, sn * q(30));
            add(Anger, sn * q(10));
        }
        Social::Loss => {
            add(Sadness, sn * q(80));
            add(Anxiety, sn * q(20));
        }
        Social::Lie => {
            add(Anger, sn * q(40));
            add(Suspicion, sn * q(60));
            add(Sadness, sn * q(20));
        }
        Social::Praise => {
            add(Pride, sp * q(60));
            add(Joy, sp * q(30));
            add(Shame, -(sp * q(20)));
        }
        Social::Attack => {
            add(Fear, sn * q(70));
            add(Anger, sn * q(50));
            add(Anxiety, sn * q(30));
        }
        Social::Theft => {
            add(Anger, sn * q(50));
            add(Frustration, sn * q(40));
            add(Suspicion, sn * q(40));
        }
        Social::Provision => {
            add(Gratitude, sp * q(50));
            add(Relief, sp * q(40));
            add(Joy, sp * q(20));
        }
        Social::Apology => {
            add(Relief, sp * q(30));
            add(Anger, -(sp * q(30)));
        }
    }
    // Hurt: a negative social act by someone liked and trusted also saddens and surprises.
    if matches!(a.social, Social::BrokenPromise | Social::Insult | Social::Lie | Social::Threat | Social::Attack | Social::Theft) {
        let hurt = pos(rel.liking) * (q(50) + pos(rel.trust) * q(50));
        add(Sadness, sn * hurt * q(40));
        add(Surprise, sn * hurt * q(30));
    }

    // Mood moves slowly.
    d.valence = cong * inten * (if cong < Fx::ZERO { gain_neg } else { gain_pos }) * q(25);
    d.arousal = (cong.abs() + surp) * inten * q(25);
    d.control = ctl * inten * q(12);

    let rd = if toward.is_some() && a.social != Social::None {
        Some(relation_delta(a.social, inten, rel, gain_neg, gain_pos, a.at))
    } else {
        None
    };
    (d, rd)
}

/// The fear, hostility and dependency an event adds, in percent (before the damping and the
/// gain of `relation_delta`). Only these events move the new parts; the rest move none.
pub(super) fn reliance(s: Social) -> (i32, i32, i32) {
    match s {
        Social::None | Social::Help | Social::KeptPromise | Social::Loss | Social::Lie | Social::Praise | Social::Apology => (0, 0, 0),
        // (fear, hostility, dependency)
        Social::Threat => (60, 0, 0),
        Social::Attack => (70, 50, 0),
        Social::Insult => (0, 40, 0),
        Social::Theft => (0, 50, 0),
        Social::BrokenPromise => (0, 30, 0),
        Social::Gift => (0, 0, 30),
        Social::Provision => (0, 0, 40),
    }
}

pub(super) fn relation_delta(s: Social, inten: Fx, rel: &Relation, gain_neg: Fx, gain_pos: Fx, at: u32) -> RelationDelta {
    // (trust, liking, respect, resentment, obligation, reliability), in percent.
    let (t, l, r, re, o, rl): (i32, i32, i32, i32, i32, i32) = match s {
        Social::None | Social::Loss => (0, 0, 0, 0, 0, 0),
        Social::Gift => (10, 25, 5, 0, 20, 0),
        Social::Help => (15, 20, 15, 0, 25, 5),
        Social::KeptPromise => (25, 5, 10, -10, 0, 30),
        Social::BrokenPromise => (-30, -10, -10, 20, 0, -40),
        Social::Insult => (-10, -30, -15, 30, 0, 0),
        Social::Threat => (-30, -20, 0, 20, 0, 0),
        Social::Lie => (-40, -10, -20, 10, 0, -30),
        Social::Praise => (5, 15, 5, 0, 0, 0),
        Social::Attack => (-40, -30, 0, 30, 0, 0),
        Social::Theft => (-30, -20, -10, 20, 0, -20),
        Social::Provision => (5, 10, 0, 0, 10, 10),
        Social::Apology => (5, 10, 5, -30, 0, 0),
    };
    let (fe, ho, de) = reliance(s);
    let negative = t < 0 || l < 0;
    // Old bonds are sticky, strangers move easily.
    let damp = Fx::ONE - rel.familiarity.to_fx() * q(50);
    let g = if negative { gain_neg * (Fx::ONE + rel.resentment.to_fx() * q(50)) } else { gain_pos };
    let k = inten * damp * g;
    RelationDelta {
        familiarity: inten * q(5) * (Fx::ONE - rel.familiarity.to_fx()),
        trust: k * q(t),
        liking: k * q(l),
        respect: k * q(r),
        resentment: k * q(re),
        obligation: k * q(o),
        reliability: k * q(rl),
        fear: k * q(fe),
        hostility: k * q(ho),
        dependency: k * q(de),
        shared: 1,
        last_met: Some(at),
    }
}

/// How a social act looks to the one it is done to, with a standard reading per kind.
pub fn social_appraisal(social: Social, by: Option<PersonId>, intensity: Unit) -> Appraisal {
    social_appraisal_at(social, by, intensity, 0)
}

/// `social_appraisal`, dated at game minute `at` (0 leaves the event undated).
pub fn social_appraisal_at(social: Social, by: Option<PersonId>, intensity: Unit, at: u32) -> Appraisal {
    // (congruence, surprise, control) in percent.
    let (cong, surp, ctl): (i32, i32, i32) = match social {
        Social::None => (0, 0, 0),
        Social::Gift => (60, 30, 30),
        Social::Help => (60, 20, 30),
        Social::KeptPromise => (50, 10, 40),
        Social::BrokenPromise => (-60, 40, -20),
        Social::Insult => (-60, 40, 0),
        Social::Threat => (-70, 40, -50),
        Social::Loss => (-70, 50, -40),
        Social::Lie => (-50, 30, -10),
        Social::Praise => (50, 30, 30),
        Social::Attack => (-80, 60, -60),
        Social::Theft => (-60, 50, -40),
        Social::Provision => (50, 10, 30),
        Social::Apology => (40, 10, 20),
    };
    Appraisal {
        congruence: q(cong),
        surprise: q(surp),
        control: q(ctl),
        novelty: Fx::ZERO,
        certainty: q(80),
        agency: by.map_or(Agency::Nobody, Agency::Other),
        social,
        intensity,
        at,
    }
}
