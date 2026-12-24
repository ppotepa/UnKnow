//! How far a line carries: the distances, the hearing of a listener, the blur of a far line.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

pub(super) const SAY_TILES: i32 = 6;

pub(super) const CALL_TILES: i32 = 14;

/// Silence for this long ends a conversation.
pub(super) const STALE: u64 = 10 * GameTime::MINUTE;

pub(super) const HISTORY: usize = 64;

/// Lines kept for reading (`Chat::recent`).
pub(super) const SEEN: usize = 8;

/// Emissions and perceived deliveries kept in organic mode, for the probe and the metrics.
pub(super) const LOG: usize = 256;

/// A concept understood this many times is learnt (twice as many, said).
pub(super) const LEARN: u8 = 3;

pub(super) const SALT: u64 = 0x4348_4154;

/// How far, for hearing, a line travels to a listener; `None` when it does not
/// reach. Indoors a line is heard by everybody together with the speaker (`Sight::sees`: the room, and what an open
/// doorway joins to it) and by nobody else.
pub fn hearing(sight: &Sight, from: &Stand, to: &Stand, v: Volume, addressed: bool) -> Option<i32> {
    if !sight.sees(from, to) {
        return None;
    }
    let d = gap(from, to);
    match v {
        Volume::Whisper => (addressed && d <= 1).then_some(d),
        Volume::Say | Volume::Call if from.place.is_some() => Some(0),
        Volume::Say => (d <= SAY_TILES).then_some(d),
        Volume::Call => (d <= CALL_TILES).then_some(d),
    }
}

/// Whether a line of `from` at `volume` reaches `to` at all, by the rule `route` delivers with: in organic mode the
/// clarity of `delivery::clarity` over the town's topology (open air and people in sight of each other indoors carry
/// `delivery::reach` tiles, everything else is a wall), otherwise `hearing`. Pure and non-mutating, so a reply that is
/// only planned can be checked against the way it will be delivered. Crowd noise and the ear of the listener, which
/// `route` adds, are drawn per delivery and not known here; the base noise and sensitivity are the ones `route` starts
/// from.
pub(super) fn reaches(sight: &Sight, from: &Stand, to: &Stand, volume: Volume, mode: SpeechMode) -> bool {
    match mode {
        SpeechMode::Organic => delivery::clarity(volume, from, to, &delivery::TownTopology(*sight), delivery::noise_at(from, to), delivery::sensitivity_of(to.who)).0 > 0,
        SpeechMode::Old => hearing(sight, from, to, volume, true).is_some(),
    }
}

pub(super) fn blur(text: &str, eff: i32, v: Volume, seed: u64, id: u64, who: PersonId) -> (String, bool) {
    let edge = match v {
        Volume::Whisper => return (text.to_string(), false),
        Volume::Say => SAY_TILES - 2,
        Volume::Call => CALL_TILES - 2,
    };
    if eff <= edge {
        return (text.to_string(), false);
    }
    let p = ((eff - edge) * 40) as u32;
    let mut lost = false;
    let words: Vec<&str> = text
        .split_whitespace()
        .enumerate()
        .map(|(i, w)| {
            if draw_below(seed, stream::TALK, id, SALT ^ (u64::from(who.0) << 16) ^ i as u64, 0, 100) < p {
                lost = true;
                "..."
            } else {
                w
            }
        })
        .collect();
    (words.join(" "), lost)
}

pub(super) fn names_in(text: &str, name: &str) -> bool {
    let first = name.split_whitespace().next().unwrap_or("").to_lowercase();
    !first.is_empty() && text.split(|c: char| !c.is_alphanumeric()).any(|w| w.to_lowercase() == first)
}
