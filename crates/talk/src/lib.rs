//! Moves, levers and the contest (FOUNDATION 3.3): what a move pulls on, how
//! much it weighs against the listener, how the contest ends, and the rules
//! that keep a talk alive. Pure functions of their inputs; chance is passed in.
#![forbid(unsafe_code)]
mod act;
mod contest;
mod mclact;
mod moves;
mod talking;

pub use act::{Act, Group, Lever, Tone};
pub use contest::{contest, read, weigh, Outcome, Reading, Standing, Weight};
pub use moves::{Circle, Move, CIRCLE_MEMBER_LIMIT, CIRCLE_TURN_LIMIT};
pub use talking::Talk;

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::PlaceId;
    use kernel::{PersonId, Unit};
    use know::claim::Claim;
    use world::{Relation, Sheet, Skill, Temperament, Tension};

    fn temper(v: u16) -> Temperament {
        Temperament { openness: Unit(v), discipline: Unit(v), sociability: Unit(v), warmth: Unit(v), neuroticism: Unit(v) }
    }

    fn sheet() -> Sheet { Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Guile]) }

    fn standing() -> Standing {
        Standing { relation: Relation::STRANGER, tension: Tension::ZERO, temperament: temper(32768), mood: Unit::ZERO, pushed: 0, contradicts: false }
    }

    fn mv(act: Act, tone: Tone, topic: Option<Claim>) -> Move {
        Move { actor: PersonId(1), target: PersonId(2), act, tone, topic }
    }

    fn claim() -> Claim { Claim::try_from_message(&world::social::incident_message(1, PlaceId(0), 3)).unwrap() }

    fn power_of(m: &Move, honest: bool, s: &Sheet, st: &Standing) -> u16 {
        weigh(m, &read(m, !honest, 0), s, Tension::ZERO, &sheet(), st).power
    }

    fn resistance_of(st: &Standing) -> u16 {
        let m = mv(Act::Tell, Tone::Plain, Some(claim()));
        weigh(&m, &read(&m, false, 0), &sheet(), Tension::ZERO, &sheet(), st).resistance
    }

    #[test]
    fn the_menu_is_whole() {
        for (i, a) in Act::ALL.iter().enumerate() {
            assert!(!a.name().is_empty());
            assert!(Act::ALL[i + 1..].iter().all(|b| b != a && b.name() != a.name()));
        }
        for g in [Group::Contact, Group::Information, Group::ThirdParties, Group::Exchange, Group::Regard, Group::Pressure, Group::Belonging] {
            assert!(Act::ALL.iter().filter(|a| a.group() == g).count() >= 2);
        }
    }

    #[test]
    fn skill_topic_and_fit_raise_power() {
        let m = mv(Act::Tell, Tone::Plain, Some(claim()));
        let (weak, mut strong) = (sheet(), sheet());
        strong.skills[Skill::Speak as usize] += 20;
        assert!(power_of(&m, true, &strong, &standing()) > power_of(&m, true, &weak, &standing()));
        let bare = mv(Act::Tell, Tone::Plain, None);
        assert!(power_of(&m, true, &weak, &standing()) > power_of(&bare, true, &weak, &standing()));
        let fitting = Standing { temperament: temper(65535), ..standing() };
        let unfitting = Standing { temperament: temper(0), ..standing() };
        assert!(power_of(&m, true, &weak, &fitting) > power_of(&m, true, &weak, &unfitting));
    }

    #[test]
    fn a_rattled_speaker_is_weaker() {
        let m = mv(Act::Tell, Tone::Plain, Some(claim()));
        let r = read(&m, false, 0);
        let u = Unit(50000);
        let rattled = Tension { anxiety: u, irritability: u, suspicion: u };
        let calm = weigh(&m, &r, &sheet(), Tension::ZERO, &sheet(), &standing());
        assert!(weigh(&m, &r, &sheet(), rattled, &sheet(), &standing()).power < calm.power);
    }

    #[test]
    fn each_of_these_raises_resistance() {
        let friend = Relation { familiarity: 80, liking: 60, trust: 0 };
        let base = Standing { relation: friend, ..standing() };
        let r0 = resistance_of(&base);
        let high = Unit(50000);
        let more = [
            Standing { relation: Relation::STRANGER, ..base },
            Standing { relation: Relation { trust: -50, ..friend }, ..base },
            Standing { tension: Tension { suspicion: high, ..Tension::ZERO }, ..base },
            Standing { mood: high, ..base },
            Standing { pushed: 1, ..base },
            Standing { contradicts: true, ..base },
        ];
        for st in more {
            assert!(resistance_of(&st) > r0, "{st:?}");
        }
    }

    #[test]
    fn a_lie_follows_guile() {
        let m = mv(Act::Tell, Tone::Plain, Some(claim()));
        let base = sheet();
        let (mut guileful, mut eloquent) = (base, base);
        guileful.skills[Skill::Guile as usize] += 20;
        eloquent.skills[Skill::Speak as usize] += 20;
        let p = power_of(&m, false, &base, &standing());
        assert!(power_of(&m, false, &guileful, &standing()) > p);
        assert_eq!(power_of(&m, false, &eloquent, &standing()), p);
    }

    #[test]
    fn the_contest_has_three_regimes() {
        for chance in [0, 32768, 65535] {
            assert_eq!(contest(Weight { power: 900, resistance: 100 }, chance, 5), Outcome::Yields);
            assert_eq!(contest(Weight { power: 100, resistance: 900 }, chance, 5), Outcome::Hardens);
        }
        let even = Weight { power: 500, resistance: 500 };
        assert_ne!(contest(even, 0, 5), contest(even, 65535, 5));
    }

    #[test]
    fn a_talk_ends_and_remembers() {
        let ask = mv(Act::Ask, Tone::Plain, Some(claim()));
        let tell = mv(Act::Tell, Tone::Plain, None);
        let mut t = Talk::new();
        assert!(t.admits(&ask));
        t.note(&ask, Outcome::Holds, true);
        assert!(!t.admits(&ask) && t.pushed(Some(&claim())) == 1 && !t.wall());
        t.note(&tell, Outcome::Hardens, true);
        assert!(t.wall());
        t.note(&tell, Outcome::Yields, true);
        assert!(!t.wall() && !t.over());
        for _ in 0..2 {
            t.note(&tell, Outcome::Yields, true);
        }
        assert!(!t.over());
        t.note(&tell, Outcome::Yields, true);
        assert!(t.over() && !t.admits(&tell) && t.exchanges() == 6);

        let mut t = Talk::new();
        t.note(&tell, Outcome::Partly, false);
        assert!(!t.over());
        t.note(&tell, Outcome::Partly, false);
        assert!(t.over());

        let mut t = Talk::new();
        t.note(&mv(Act::TakeLeave, Tone::Plain, None), Outcome::Yields, true);
        assert!(t.over());
    }

    #[test]
    fn a_circle_orders_members_and_bounds_membership() {
        assert!(Circle::new(PersonId(4), PersonId(4)).is_none());
        let mut c = Circle::new(PersonId(4), PersonId(1)).unwrap();
        assert_eq!(c.members(), &[PersonId(1), PersonId(4)]);
        assert!(!c.join(PersonId(1)));
        for id in [2, 3, 5, 6] {
            assert!(c.join(PersonId(id)));
        }
        assert_eq!(c.members(), &[PersonId(1), PersonId(2), PersonId(3), PersonId(4), PersonId(5), PersonId(6)]);
        assert!(!c.join(PersonId(7)));
        assert!(c.leave(PersonId(3)));
        assert!(!c.leave(PersonId(3)));
        assert_eq!(c.members(), &[PersonId(1), PersonId(2), PersonId(4), PersonId(5), PersonId(6)]);
    }

    #[test]
    fn circle_repetition_is_scoped_to_actor_target_act_and_topic() {
        let mut c = Circle::new(PersonId(1), PersonId(2)).unwrap();
        assert!(c.join(PersonId(3)));
        let topic = Some(claim());
        let first = Move { actor: PersonId(1), target: PersonId(2), act: Act::Ask, tone: Tone::Plain, topic };
        assert!(c.note(first.clone()));
        assert!(!c.admits(&first));
        assert!(c.admits(&Move { target: PersonId(3), ..first.clone() }));
        assert!(c.admits(&Move { actor: PersonId(3), ..first.clone() }));
        assert!(c.admits(&Move { act: Act::Request, ..first.clone() }));
        assert!(c.admits(&Move { topic: None, ..first.clone() }));
        assert!(c.admits(&Move { act: Act::Tell, ..first.clone() }));
        assert!(!c.admits(&Move { target: PersonId(8), ..first.clone() }));
        assert!(!c.admits(&Move { actor: PersonId(2), target: PersonId(2), ..first.clone() }));
        assert!(c.leave(PersonId(2)));
        assert!(!c.admits(&first));
    }

    #[test]
    fn a_circle_stops_at_twelve_turns_and_hashes_its_state() {
        fn digest(c: &Circle) -> u64 {
            let mut h = kernel::Hash64::new();
            c.hash_into(&mut h);
            h.finish()
        }

        let mut c = Circle::new(PersonId(9), PersonId(1)).unwrap();
        let reverse = Circle::new(PersonId(1), PersonId(9)).unwrap();
        assert_eq!(digest(&c), digest(&reverse));
        for _ in 0..CIRCLE_TURN_LIMIT {
            assert!(c.note(Move { actor: PersonId(1), target: PersonId(9), act: Act::Tell, tone: Tone::Plain, topic: None }));
        }
        assert_eq!(c.turns().len(), CIRCLE_TURN_LIMIT);
        assert!(!c.admits(&Move { actor: PersonId(1), target: PersonId(9), act: Act::Tell, tone: Tone::Plain, topic: None }));
        assert_ne!(digest(&c), digest(&reverse));
    }
}
