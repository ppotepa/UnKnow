//! The contest of a move: how it reads, what it weighs against the listener, and how the contest
//! ends (3S3a: moved out of `lib.rs` without a change of body).
use kernel::Unit;
use world::{Relation, Sheet, Skill, Temperament, Tension};
use crate::{Act, Group, Lever, Move, Tone};

/// What a move is made of: levers, how concrete it is, whether it is true, who hears.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Reading {
    pub levers: [Option<Lever>; 2],
    pub specificity: u8,
    pub honest: bool,
    pub heard_by: u8,
}

/// Step 1. `known_false`: the engine knows the topic is untrue. `audience`: other people in earshot.
pub fn read(mv: &Move, known_false: bool, audience: u8) -> Reading {
    let by_tone = match mv.tone {
        Tone::Plain => None,
        Tone::Warm => Some(Lever::Liking),
        Tone::Firm => Some(Lever::Pressure),
        Tone::Sly => Some(Lever::Pretext),
    };
    let levers = match mv.act.lever() {
        Some(l) if by_tone == Some(l) => [Some(l), None],
        Some(l) => [Some(l), by_tone],
        None => [by_tone, None],
    };
    Reading {
        levers,
        specificity: mv.topic.as_ref().map_or(0, |c| c.specificity()),
        honest: !known_false,
        heard_by: audience,
    }
}

/// The listener's side of the contest.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Standing {
    /// How the listener stands toward the speaker.
    pub relation: Relation,
    pub tension: Tension,
    pub temperament: Temperament,
    /// The level of the locality's mood.
    pub mood: Unit,
    /// Times the speaker already pushed this topic in this talk.
    pub pushed: u8,
    /// The topic contradicts something the listener believes.
    pub contradicts: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Weight {
    pub power: u16,
    pub resistance: u16,
}

/// A fraction scaled to `0..=max`.
fn scaled(u: Unit, max: u32) -> u32 {
    u.0 as u32 * max / 65535
}

/// Steps 2 and 3: what the move weighs, and what it weighs against.
pub fn weigh(mv: &Move, reading: &Reading, speaker: &Sheet, speaker_tension: Tension, listener: &Sheet, standing: &Standing) -> Weight {
    let eff = |s: Skill| speaker.effective(s, speaker_tension) as u32;
    let read_skill = eff(Skill::Read);
    let pulled = reading.levers.iter().flatten().count() as u32;

    // Power: skill per lever (Guile for a lie), specificity, and fit scaled by Read.
    // A second lever, the tone's, adds a third of what the first does.
    let mut power = 0;
    for (i, lever) in reading.levers.iter().flatten().enumerate() {
        let skill = if reading.honest { eff(lever.skill()) } else { eff(Skill::Guile) };
        power += (skill + lever.fit(&standing.temperament) * (20 + read_skill) / 200) / (1 + 2 * i as u32);
    }
    if !reading.honest && pulled == 0 {
        power += eff(Skill::Guile);
    }
    let per_point = if reading.honest { 6 + eff(Skill::Speak) / 8 } else { 4 };
    power += reading.specificity as u32 * per_point;

    // Resistance: distance, distrust, suspicion, tension, mood, pushing, contradiction.
    let mut resistance = 10 + scaled(standing.relation.distance(), 50);
    resistance += (-(standing.relation.trust as i32)).max(0) as u32 * 40 / 100;
    resistance += scaled(standing.tension.suspicion, 40) + scaled(standing.tension.level(), 30);
    resistance += scaled(standing.mood, 30) + standing.pushed as u32 * 15;
    if standing.contradicts {
        resistance += 25;
    }
    let grit = listener.effective(Skill::Grit, standing.tension) as u32;
    for lever in reading.levers.iter().flatten() {
        if matches!(lever, Lever::Urgency | Lever::Pressure) {
            resistance += grit * 6 / 10;
        }
    }
    if mv.act.group() == Group::Pressure || mv.act == Act::Insult {
        resistance += reading.heard_by as u32 * 8;
    }
    Weight { power: power.min(65535) as u16, resistance: resistance.min(65535) as u16 }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Yields,
    Partly,
    Holds,
    Hardens,
}

/// The margin is `power - resistance`, shifted by chance (at most a fifth of
/// the total) and a little by fortune. Clearly positive yields, slightly
/// positive partly, slightly negative holds, clearly negative hardens.
pub fn contest(weight: Weight, chance: u16, fortune: u8) -> Outcome {
    let total = weight.power as i64 + weight.resistance as i64;
    let shift = (chance as i64 - 32768) * total / 5 / 32768;
    let tilt = (fortune.clamp(1, 10) as i64 - 5) * total / 100;
    let margin = weight.power as i64 - weight.resistance as i64 + shift + tilt;
    let clear = total / 10;
    if margin > clear {
        Outcome::Yields
    } else if margin >= 0 {
        Outcome::Partly
    } else if margin >= -clear {
        Outcome::Holds
    } else {
        Outcome::Hardens
    }
}
