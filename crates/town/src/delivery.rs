//! Delivery of organic speech (docs/overmind.md): how much of a
//! line each listener perceives, from volume, distance, walls and doors, noise and the
//! listener's own sensitivity. Fixed point throughout; word loss is drawn per word from
//! `kernel::rng`, so the same seed loses the same words, and a lost word is a gap ("..."),
//! never another word.

use kernel::{draw_below, stream, GameTime, PersonId, Unit};

use crate::handle::Stand;
use crate::organic::{HeardSpeech, PerceivedAddress, PerceivedSpeaker, SpeechId};
use crate::speech::Volume;

const ONE: i32 = Unit::ONE.0 as i32;
const SALT: u64 = 0x4845_4152;

/// How the way between two bodies is blocked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Barrier {
    /// Open air, or one room.
    None,
    /// Another room behind an open door: reachable with loss.
    OpenDoor,
    /// A shut door: nearly all of the sound stops.
    ClosedDoor,
    /// A wall: nothing passes.
    Wall,
}

/// The way from a speaker to a listener.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Path {
    /// Open tiles the sound travels, through any door.
    pub tiles: i32,
    pub barrier: Barrier,
}

/// What lies between two bodies. The town knows rooms and doors; a test brings its own.
pub trait Topology {
    fn path(&self, from: &Stand, to: &Stand) -> Path;
}

/// The topology of the town: one room or open air is open; any other pair of places is
/// walled off (the town keeps no door state yet, so no line crosses a threshold).
#[derive(Clone, Copy, Debug, Default)]
pub struct TownTopology;

impl Topology for TownTopology {
    fn path(&self, from: &Stand, to: &Stand) -> Path {
        if from.place == to.place {
            let tiles = (from.tile.x - to.tile.x).abs().max((from.tile.y - to.tile.y).abs());
            Path { tiles, barrier: Barrier::None }
        } else {
            Path { tiles: 1, barrier: Barrier::Wall }
        }
    }
}

/// How far a volume carries in open tiles: whisper 2, say 6, call 12.
pub const fn reach(v: Volume) -> i32 {
    match v {
        Volume::Whisper => 2,
        Volume::Say => 6,
        Volume::Call => 12,
    }
}

/// The widest reach of any volume.
pub const CALL_REACH: i32 = reach(Volume::Call);

fn barrier_loss(b: Barrier) -> i32 {
    match b {
        Barrier::None => 0,
        Barrier::OpenDoor => ONE / 4,
        Barrier::ClosedDoor => ONE / 8 * 7,
        Barrier::Wall => ONE,
    }
}

/// Background noise at the listener. A constant nothing for now; weather and crowds hook here.
pub fn noise_at(_from: &Stand, _to: &Stand) -> Unit {
    Unit::ZERO
}

/// How well a listener hears, before attention. Always `Unit::ZERO` for a listener with no
/// way to the sound (past reach, behind a wall): sensitivity never opens a blocked way.
pub fn sensitivity_of(_listener: PersonId) -> Unit {
    Unit::ZERO
}

/// `clamp(strength - distance_loss - wall_loss - noise + sensitivity, 0, ONE)`.
pub fn clarity(volume: Volume, from: &Stand, to: &Stand, topology: &dyn Topology, noise: Unit, sensitivity: Unit) -> Unit {
    let path = topology.path(from, to);
    let r = reach(volume);
    let distance_loss = path.tiles.max(0) * ONE / (r + 1);
    let base = ONE - distance_loss - barrier_loss(path.barrier) - i32::from(noise.0);
    if base <= 0 {
        return Unit::ZERO;
    }
    Unit((base + i32::from(sensitivity.0)).clamp(0, ONE) as u16)
}

/// The chance, out of 65536, that a word is lost at a given clarity: none while it is at least half,
/// rising to certain as it fades.
pub fn word_loss(c: Unit) -> u32 {
    if c.0 >= Unit::HALF.0 {
        0
    } else {
        (u32::from(Unit::HALF.0 - c.0)) * 2
    }
}

/// What stands for a word that was not caught.
pub const LOST: &str = "...";

/// Whether words of a line as one listener caught it were lost on the way.
pub fn words_lost(perceived: &str) -> bool {
    perceived.split_whitespace().any(|w| w == LOST)
}

/// The words a listener catches of `text`: each word survives or becomes "..." by a draw keyed by
/// `(seed, id, listener, word index)`. The second value tells whether any word was lost.
pub fn perceive(text: &str, c: Unit, seed: u64, id: SpeechId, listener: PersonId) -> (String, bool) {
    let p = word_loss(c);
    if p == 0 {
        return (text.to_string(), false);
    }
    let mut lost = false;
    let words: Vec<&str> = text
        .split_whitespace()
        .enumerate()
        .map(|(i, w)| {
            if draw_below(seed, stream::TALK, id.0, SALT ^ (u64::from(listener.0) << 20) ^ i as u64, 0, 65_536) < p {
                lost = true;
                LOST
            } else {
                w
            }
        })
        .collect();
    if !lost {
        return (text.to_string(), false);
    }
    (words.join(" "), true)
}

/// What one listener perceives of one line, given its clarity there (more than zero).
#[allow(clippy::too_many_arguments)]
pub fn hear(
    id: SpeechId,
    speaker: PersonId,
    to: Option<PersonId>,
    text: &str,
    volume: Volume,
    at: GameTime,
    seed: u64,
    listener: PersonId,
    path: Path,
    c: Unit,
) -> (HeardSpeech, bool) {
    let (surface, lost) = perceive(text, c, seed, id, listener);
    // Seen or known only in the open or in the room, and near enough to see.
    let perceived_speaker = if path.barrier == Barrier::None && path.tiles <= CALL_REACH {
        if path.tiles <= reach(Volume::Say) {
            PerceivedSpeaker::Known(speaker)
        } else {
            PerceivedSpeaker::Seen("someone".to_string())
        }
    } else {
        PerceivedSpeaker::Unseen
    };
    // The address survives only when enough of the line does.
    let clear_enough = c.0 >= Unit::HALF.0 / 2;
    let perceived_address = match to {
        _ if !clear_enough => PerceivedAddress::Unknown,
        Some(t) if t == listener => PerceivedAddress::ToMe,
        Some(t) => PerceivedAddress::ToOther(PerceivedSpeaker::Known(t)),
        None => PerceivedAddress::Open,
    };
    let heard = HeardSpeech {
        speech: id,
        listener,
        at,
        perceived_speaker,
        perceived_address,
        perceived_surface: surface,
        clarity: c,
        tone: volume,
    };
    (heard, lost)
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Pos;

    /// Two rooms side by side, `door` between them; everything else is one open yard.
    struct Fixture {
        door: Barrier,
    }

    impl Topology for Fixture {
        fn path(&self, from: &Stand, to: &Stand) -> Path {
            let tiles = (from.tile.x - to.tile.x).abs().max((from.tile.y - to.tile.y).abs());
            let barrier = if from.place == to.place { Barrier::None } else { self.door };
            Path { tiles, barrier }
        }
    }

    fn at(who: u32, place: Option<u32>, x: i32) -> Stand {
        Stand { who: PersonId(who), place: place.map(kernel::PlaceId), tile: Pos::new(x, 0) }
    }

    fn c(v: Volume, d: i32) -> u16 {
        clarity(v, &at(0, None, 0), &at(1, None, d), &Fixture { door: Barrier::Wall }, Unit::ZERO, Unit::ZERO).0
    }

    #[test]
    fn clarity_is_monotonic_and_reaches_as_promised() {
        for v in [Volume::Whisper, Volume::Say, Volume::Call] {
            let mut last = u16::MAX;
            for d in 0..20 {
                let now = c(v, d);
                assert!(now <= last, "{v:?} at {d}");
                assert_eq!(now > 0, d <= reach(v), "{v:?} at {d}");
                last = now;
            }
        }
        assert_eq!(reach(Volume::Whisper), 2);
        assert_eq!(reach(Volume::Say), 6);
        assert_eq!(reach(Volume::Call), 12);
        assert_eq!(c(Volume::Say, 0), Unit::ONE.0);
    }

    #[test]
    fn t11_closed_door_blocks_open_door_attenuates() {
        let speaker = at(0, Some(1), 0);
        let behind = at(1, Some(2), 2);
        let said = |door| clarity(Volume::Say, &speaker, &behind, &Fixture { door }, Unit::ZERO, Unit::ZERO).0;
        let open = said(Barrier::OpenDoor);
        let shut = said(Barrier::ClosedDoor);
        let wall = said(Barrier::Wall);
        let same = clarity(Volume::Say, &speaker, &at(1, Some(1), 2), &Fixture { door: Barrier::Wall }, Unit::ZERO, Unit::ZERO).0;
        assert!(open > 0, "an open door lets it through");
        assert!(open < same, "with loss");
        assert_eq!(shut, 0, "a shut door stops a spoken line");
        assert_eq!(wall, 0);
        // sensitivity never opens a blocked way
        let keen = clarity(Volume::Say, &speaker, &behind, &Fixture { door: Barrier::Wall }, Unit::ZERO, Unit::ONE);
        assert_eq!(keen, Unit::ZERO);
        // a call is muffled, not stopped, by a shut door at a step
        let near = at(1, Some(2), 1);
        let call = clarity(Volume::Call, &speaker, &near, &Fixture { door: Barrier::ClosedDoor }, Unit::ZERO, Unit::ZERO).0;
        assert!(call > 0 && call < c(Volume::Call, 1));
    }

    #[test]
    fn noise_lowers_and_sensitivity_raises() {
        let a = at(0, None, 0);
        let b = at(1, None, 4);
        let t = Fixture { door: Barrier::Wall };
        let plain = clarity(Volume::Say, &a, &b, &t, Unit::ZERO, Unit::ZERO).0;
        assert!(clarity(Volume::Say, &a, &b, &t, Unit(10_000), Unit::ZERO).0 < plain);
        assert!(clarity(Volume::Say, &a, &b, &t, Unit::ZERO, Unit(5_000)).0 > plain);
    }

    #[test]
    fn t12_partial_hearing_leaves_a_gap_not_a_word() {
        let text = "Could you bring me two loaves of bread before the evening please";
        let faint = Unit(4_000);
        let mut gaps = 0;
        for id in 1..40u64 {
            let (heard, lost) = perceive(text, faint, 7, SpeechId(id), PersonId(3));
            let said: Vec<&str> = text.split_whitespace().collect();
            let got: Vec<&str> = heard.split_whitespace().collect();
            assert_eq!(said.len(), got.len(), "the line keeps its length");
            for (s, g) in said.iter().zip(&got) {
                assert!(g == s || *g == "...", "a word was replaced: {s} -> {g}");
            }
            assert_eq!(lost, got.contains(&"..."));
            gaps += got.iter().filter(|w| **w == "...").count();
        }
        assert!(gaps > 0, "a faint line loses words");
        // a clear line loses nothing
        assert_eq!(perceive(text, Unit::ONE, 7, SpeechId(1), PersonId(3)), (text.to_string(), false));
    }

    #[test]
    fn the_same_seed_loses_the_same_words() {
        let text = "the quick brown fox jumps over the lazy dog again and again";
        let c = Unit(6_000);
        let a = perceive(text, c, 11, SpeechId(5), PersonId(2));
        let b = perceive(text, c, 11, SpeechId(5), PersonId(2));
        assert_eq!(a, b);
        let other = (1..30u32).map(|l| perceive(text, c, 11, SpeechId(5), PersonId(l)).0).collect::<std::collections::BTreeSet<_>>();
        assert!(other.len() > 1, "listeners lose different words");
    }
}
