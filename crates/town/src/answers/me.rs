//! What is true of the one who answers, now: the facts every state question and every decision of a request
//! reads (packets 2 and 4 of docs/measures/gaps.md). Nothing is invented here: each field is a number the
//! world already holds (the traits, the hunger of the living town, the mood, the health, the routine, the
//! purse, the relation to the asker). A fact the world does not hold (where one was born, how many years in
//! the town, kin beyond the household) has no field, and the answers say so plainly.
use kernel::{GameTime, Hash64, PersonId};
use world::character::Character;
use world::Activity;

use crate::speech::Ground;
use super::wellbeing::{self, Level};

/// Sadness, anger and fear (percent) from which one is sad, angry or afraid. `own::feel` and the facts of
/// `selfmodel` read the same bar.
pub const FEELING_AT: u8 = 40;
/// Anxiety (percent) from which one is uneasy; below it, with no anger or fear, one is calm.
pub const UNEASY_AT: u8 = 50;
/// Taking chances (`Character::risk`) below which one is fearful: the middle of the scale is 50 and changes nothing.
pub const FEARFUL_RISK_BELOW: u8 = 35;

/// Familiarity from which even a reserved resident talks of its feelings and of other people.
const OPENS_AT: i32 = 25;

/// What the reserved keep to themselves; every plain matter (age, home, trade, years in the town, marriage, children, birthplace,
/// likings, pastime) is told to everyone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Matter {
    /// Mood, fears, troubles.
    Feeling,
    /// Friends, dislikes, debts, trust.
    People,
}

/// The facts of one resident at one moment, read once.
pub struct Me {
    pub hour: u32,
    /// Absent readings remain unknown, including in the facts offered to a query.
    pub food: Level,
    pub rest: Level,
    pub anxiety: u8,
    pub anger: u8,
    pub sadness: u8,
    pub fear: u8,
    /// 0 to 100; 100 when the town holds none.
    pub health: u8,
    /// The routine puts them at work now.
    pub working: bool,
    /// They stand inside their place of work.
    pub at_work: bool,
    /// Minutes until the next slot of the routine, and what it is.
    pub next_in: u32,
    pub next: Activity,
    /// Familiarity toward the asker.
    pub familiarity: i32,
    pub character: Character,
    pub age: u8,
}

impl Me {
    pub fn of(me: PersonId, asker: PersonId, now: GameTime, g: &Ground) -> Option<Me> {
        let world = g.sim.world();
        let p = world.people.get(me.index())?;
        let minute = (now.hour() * 60 + now.minute()) as u16;
        let slot = p.slot_at(minute);
        let (next_in, next) = p
            .routine
            .iter()
            .find(|s| s.minute > minute)
            .map(|s| (u32::from(s.minute - minute), s.activity))
            .unwrap_or_else(|| {
                let first = p.routine[0];
                (u32::from(first.minute) + 1440 - u32::from(minute), first.activity)
            });
        let mood = crate::reply::Mood::of(me, g);
        let rel = g.soc.minds.relation(me, asker);
        Some(Me {
            hour: now.hour() as u32,
            food: wellbeing::hunger(me, g),
            rest: wellbeing::rest(me, g, now),
            anxiety: mood.anxiety,
            anger: mood.anger,
            sadness: mood.sadness,
            fear: mood.fear,
            health: g.soc.health.get(me.index()).copied().unwrap_or(100).min(100),
            working: slot.activity == Activity::Work,
            at_work: crate::reply::workplace(world, &g.stands, me).is_some(),
            next_in,
            next,
            familiarity: i32::from(rel.familiarity),
            character: p.character,
            age: p.age,
        })
    }

    pub fn hungry(&self) -> bool {
        self.food == Level::Hungry
    }

    pub fn wants_meal(&self) -> bool {
        matches!(self.food, Level::Wants | Level::Hungry)
    }

    pub fn tired(&self) -> bool {
        self.rest == Level::Pressing
    }

    /// Whether to end the day is still a matter of the hour.
    pub fn late(&self) -> bool {
        !(5..22).contains(&self.hour)
    }

    pub fn sad(&self) -> bool {
        self.sadness >= FEELING_AT
    }

    pub fn angry(&self) -> bool {
        self.anger >= FEELING_AT
    }

    pub fn afraid(&self) -> bool {
        self.fear >= FEELING_AT
    }

    /// Uneasy in mind: fear or anxiety over the bar.
    pub fn uneasy(&self) -> bool {
        self.afraid() || self.anxiety >= UNEASY_AT
    }

    /// No worry, anger or fear over the bars.
    pub fn calm(&self) -> bool {
        self.anxiety < UNEASY_AT && self.anger < FEELING_AT && self.fear < FEELING_AT
    }

    /// Glad: calm, fed and not past the hour.
    pub fn glad(&self) -> bool {
        self.calm() && !self.hungry() && !self.late()
    }

    /// One who takes few chances is afraid of what is dangerous even when nothing frightens them now.
    pub fn fearful(&self) -> bool {
        self.character.risk < FEARFUL_RISK_BELOW
    }

    /// A reserved person: wary, or one who goes alone. Private questions get less from them.
    pub fn reserved(&self) -> bool {
        self.character.suspicion >= 65
    }

    /// Whether it keeps this matter from the asker.
    pub fn keeps(&self, m: Matter) -> bool {
        match m {
            Matter::Feeling | Matter::People => self.reserved() && self.familiarity < OPENS_AT,
        }
    }

    /// A talker: gossips or is curious; the longer wording suits them.
    pub fn talkative(&self) -> bool {
        self.character.gossip >= 60 || self.character.curiosity >= 65
    }
}

/// A seeded draw from `n` choices, by who answers, who asks, the world seed, the minute and a salt (one
/// per question family): the same person, asked the same thing at the same minute, says the same; asked
/// again later or by another, may say it another way. Never random.
pub fn draw(g: &Ground, me: PersonId, asker: PersonId, now: GameTime, salt: u32, n: usize) -> usize {
    if n <= 1 {
        return 0;
    }
    let mut h = Hash64::new();
    h.u64(g.sim.world().params.seed).u32(me.0).u32(asker.0).u64(now.0 / 60).u32(salt);
    (h.finish() % n as u64) as usize
}
