//! What is true of the one who answers, now: the facts every state question and every decision of a request
//! reads (packets 2 and 4 of docs/measures/gaps.md). Nothing is invented here: each field is a number the
//! world already holds (the traits, the hunger of the living town, the mood, the health, the routine, the
//! purse, the relation to the asker). A fact the world does not hold (where one was born, how many years in
//! the town, kin beyond the household) has no field, and the answers say so plainly (docs/state/answers.md).
use kernel::{GameTime, Hash64, PersonId};
use world::character::Character;
use world::Activity;

use crate::speech::Ground;

/// The facts of one resident at one moment, read once.
pub struct Me {
    pub id: PersonId,
    pub hour: u32,
    /// 0 (fed) to 100 (starving); 0 when the town has no living state.
    pub hunger: u8,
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
    pub coins: u32,
    /// Familiarity and liking toward the asker.
    pub familiarity: i32,
    pub liking: i32,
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
            id: me,
            hour: now.hour() as u32,
            hunger: g.living.map_or(0, |l| l.hunger(me)).min(100),
            anxiety: mood.anxiety,
            anger: mood.anger,
            sadness: mood.sadness,
            fear: mood.fear,
            health: g.soc.health.get(me.index()).copied().unwrap_or(100).min(100),
            working: slot.activity == Activity::Work,
            at_work: crate::reply::workplace(world, &g.stands, me).is_some(),
            next_in,
            next,
            coins: g.living.map_or(0, |l| l.ledger.coins(crate::ledger::Account::Person(me))),
            familiarity: i32::from(rel.familiarity),
            liking: i32::from(rel.liking),
            character: p.character,
            age: p.age,
        })
    }

    pub fn hungry(&self) -> bool {
        self.hunger >= 55
    }

    /// Worn out by the hour: the world models no tiredness, so it is the hour of the night.
    pub fn tired(&self) -> bool {
        !(6..21).contains(&self.hour)
    }

    /// Past the hour when one is about (the same bar `how_i_am` uses for "I want to sleep").
    pub fn late(&self) -> bool {
        !(5..22).contains(&self.hour)
    }

    /// A reserved person: wary, or one who goes alone. Private questions get less from them.
    pub fn reserved(&self) -> bool {
        self.character.suspicion >= 65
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
