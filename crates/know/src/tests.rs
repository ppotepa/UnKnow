use super::*;
use crate::claim::build::deed;
use crate::claim::Claim;
use kernel::PlaceId;
use world::{Pos, Who, Stuff};

const fn p(n: u32) -> PersonId {
    PersonId(n)
}
const NOW: GameTime = GameTime(5 * GameTime::DAY);

fn theft(who: u32) -> Claim {
    deed("Steal", p(who), Who::Person(p(9)), Stuff::Coins(5), PlaceId(1), 5)
}
fn slur(who: u32) -> Claim {
    deed("Insult", p(who), Who::Person(p(9)), Stuff::None, PlaceId(1), 5)
}
fn looker(who: u32, steps: u32, busy: bool) -> Onlooker {
    Onlooker { who: p(who), steps, senses: 0, busy }
}
fn saw(claim: Claim) -> Held {
    Held::own(claim, Evidence::Witnessed, Unit::from_percent(95), NOW)
}
fn pc(m: &Minds, who: u32, c: &Claim) -> i32 {
    m.held(p(who), c).unwrap().confidence.0 as i32
}
/// The deed a witness saw, as the world holds it.
fn deed_of(c: &Claim) -> Deed {
    Deed::new(c.message().clone(), Pos { x: 0, y: 0 })
}
fn tell(m: &mut Minds, teller: PersonId, listener: PersonId, c: &Claim, now: GameTime) -> Heard {
    m.tell_held(teller, listener, c, now).heard
}

#[test]
fn beating_in_an_alley() {
    let mut m = Minds::new(6);
    let c = deed("Attack", p(0), Who::Person(p(1)), Stuff::None, PlaceId(1), 5);
    let seen = m.witness_held(&deed_of(&c), &[looker(3, 1, false), looker(2, 2, false), looker(4, 10, true)], false, 7, NOW).seen;
    assert_eq!(seen, vec![p(2), p(3)]);
    assert_eq!(m.held(p(0), &c).unwrap().evidence, Evidence::Own);
    assert_eq!(m.held(p(1), &c).unwrap().confidence, Unit::ONE);
    assert_eq!(m.held(p(2), &c).unwrap().evidence, Evidence::Witnessed);
    assert!(m.held(p(4), &c).is_none() && m.held_of(p(5)).is_empty());
}

#[test]
fn no_onlookers_only_the_involved() {
    let mut m = Minds::new(4);
    let c = deed("Steal", p(0), Who::Person(p(1)), Stuff::Coins(5), PlaceId(1), 5);
    assert!(m.witness_held(&deed_of(&c), &[], false, 1, NOW).seen.is_empty());
    let n = (0..4).filter(|&i| !m.held_of(p(i)).is_empty()).count();
    assert_eq!(n, 2);
}

#[test]
fn chain_of_telling() {
    let mut m = Minds::new(3);
    let c = theft(0);
    m.learn_held(p(0), saw(c.clone()));
    assert_eq!(tell(&mut m, p(0), p(1), &c, NOW), Heard::New);
    assert_eq!(tell(&mut m, p(1), p(2), &c, NOW), Heard::New);
    let (b, cc) = (m.held(p(1), &c).unwrap(), m.held(p(2), &c).unwrap());
    assert_eq!((b.evidence, b.hops, b.via), (Evidence::Told, 1, None));
    assert_eq!((cc.evidence, cc.hops, cc.via, cc.teller), (Evidence::Hearsay, 2, Some(p(0)), Some(p(1))));
    assert!(cc.confidence < b.confidence);
}

#[test]
fn a_lie_told_to_two_friends_is_found_out_through_them() {
    let mut m = Minds::new(5);
    let (x, y) = (theft(2), theft(3));
    assert_eq!(tell(&mut m, p(0), p(1), &x, NOW), Heard::New);
    assert_eq!(tell(&mut m, p(0), p(4), &y, NOW), Heard::New);
    let r = tell(&mut m, p(1), p(4), &x, NOW);
    assert_eq!(r, Heard::Refuted { liar: p(0) });
    assert!(m.relation(p(4), p(0)).trust < 0 && m.relation(p(1), p(0)).trust < 0);
    let lie = deed("Lie", p(0), Who::Person(p(4)), Stuff::None, PlaceId(1), 5);
    assert!(m.held(p(4), &lie).is_some());
    assert!(m.held(p(4), &x).is_none());
}

#[test]
fn a_lie_refuted_by_a_witness() {
    let mut m = Minds::new(4);
    let (truth, lie) = (theft(2), theft(3));
    m.learn_held(p(1), saw(truth.clone()));
    tell(&mut m, p(0), p(2), &lie, NOW);
    let r = tell(&mut m, p(1), p(2), &truth, NOW);
    assert_eq!(r, Heard::Refuted { liar: p(0) });
    assert!(m.held(p(2), &lie).is_none());
    assert_eq!(m.held(p(2), &truth).unwrap().evidence, Evidence::Told);
}

#[test]
fn a_witness_refutes_a_false_version() {
    let mut m = Minds::new(3);
    m.learn_held(p(1), saw(theft(2)));
    assert_eq!(tell(&mut m, p(0), p(1), &theft(0), NOW), Heard::Refuted { liar: p(0) });
    assert!(m.relation(p(1), p(0)).trust < 0);
    assert!(m.held(p(1), &theft(0)).is_none());
}

#[test]
fn unrelated_versions_are_doubted() {
    let mut m = Minds::new(4);
    tell(&mut m, p(0), p(3), &theft(1), NOW);
    let before = pc(&m, 3, &theft(1));
    assert_eq!(tell(&mut m, p(2), p(3), &theft(2), NOW), Heard::Doubted);
    assert!(pc(&m, 3, &theft(1)) < before && m.held(p(3), &theft(2)).is_some());
    assert_eq!((m.relation(p(3), p(0)).trust, m.relation(p(3), p(2)).trust), (0, 0));
}

#[test]
fn a_second_teller_raises_confidence() {
    let mut m = Minds::new(3);
    let c = theft(0);
    tell(&mut m, p(0), p(2), &c, NOW);
    let before = pc(&m, 2, &c);
    assert_eq!(tell(&mut m, p(1), p(2), &c, NOW), Heard::Known);
    assert!(pc(&m, 2, &c) > before);
    tell(&mut m, p(0), p(2), &c, NOW);
    assert!(pc(&m, 2, &c) <= pct(95));
}

#[test]
fn distrust_leaves_less_confidence() {
    let mut m = Minds::new(3);
    m.adjust(p(1), p(0), 0, 0, 80);
    m.adjust(p(2), p(0), 0, 0, -80);
    tell(&mut m, p(0), p(1), &theft(0), NOW);
    tell(&mut m, p(0), p(2), &theft(0), NOW);
    assert!(pc(&m, 1, &theft(0)) > pc(&m, 2, &theft(0)));
}

#[test]
fn fade_drops_old_weak_hearsay() {
    let mut m = Minds::new(3);
    // A theft by someone else: hearsay of one's own deeds wears slowly.
    let mut weak = saw(slur(3));
    weak.evidence = Evidence::Hearsay;
    weak.confidence = Unit::from_percent(20);
    m.learn_held(p(0), weak.clone());
    m.learn_held(p(1), saw(slur(1)));
    let mut strong = weak;
    strong.claim = slur(2);
    strong.confidence = Unit::from_percent(60);
    m.learn_held(p(0), strong);
    let later = NOW.plus(4 * GameTime::DAY);
    m.fade(later);
    let once = m.hash();
    m.fade(later);
    assert_eq!(m.hash(), once);
    assert_eq!(m.held_of(p(0)).len(), 1);
    assert_eq!(m.held_of(p(1)).len(), 1);
    m.fade(NOW.plus(13 * GameTime::DAY));
    assert!(m.held_of(p(0)).is_empty() && m.held_of(p(1)).len() == 1);
}

#[test]
fn hash_follows_the_sequence() {
    let run = |extra: bool| {
        let mut m = Minds::new(3);
        tell(&mut m, p(0), p(1), &theft(0), NOW);
        if extra {
            m.adjust(p(1), p(2), 1, 0, 0);
        }
        m.hash()
    };
    assert_eq!(run(false), run(false));
    assert_ne!(run(false), run(true));
}

#[test]
fn the_same_lie_found_out_again_the_same_day_costs_the_liar_nothing_more() {
    let mut m = Minds::new(3);
    m.learn_held(p(1), saw(theft(2)));
    assert_eq!(tell(&mut m, p(0), p(1), &theft(0), NOW), Heard::Refuted { liar: p(0) });
    let once = m.relation(p(1), p(0));
    assert!(once.trust < 0 && once.liking < 0, "{once:?}");
    let held = m.held_of(p(1)).len();
    for _ in 0..3 {
        assert_eq!(tell(&mut m, p(0), p(1), &theft(0), NOW), Heard::Refuted { liar: p(0) });
    }
    assert_eq!(m.relation(p(1), p(0)), once, "one finding, one cost");
    assert_eq!(m.held_of(p(1)).len(), held, "the lie is remembered once");
    // The next day is another occurrence of lying, and it counts.
    let later = NOW.plus(GameTime::DAY);
    assert_eq!(tell(&mut m, p(0), p(1), &theft(0), later), Heard::Refuted { liar: p(0) });
    assert!(m.relation(p(1), p(0)).trust < once.trust);
    // Another listener who saw it is a separate observer and pays its own account.
    m.learn_held(p(2), saw(theft(2)));
    tell(&mut m, p(0), p(2), &theft(0), NOW);
    assert_eq!(m.relation(p(2), p(0)).trust, once.trust);
}

#[test]
fn what_rests_on_a_teller_found_false_loses_confidence_once() {
    let mut m = Minds::new(4);
    let claim = theft(2);
    tell(&mut m, p(0), p(1), &claim, NOW);
    let before = pc(&m, 1, &claim);
    assert_eq!(m.discredit(p(1), p(0), 500, NOW), 1);
    let after = pc(&m, 1, &claim);
    assert_eq!(after, before / 2);
    let hash = m.hash();
    assert_eq!(m.discredit(p(1), p(0), 500, NOW), 0, "the same finding is not counted twice");
    assert_eq!(pc(&m, 1, &claim), after);
    assert_eq!(m.hash(), hash);
    // Another listener who held nothing on that teller's word loses nothing.
    tell(&mut m, p(3), p(2), &claim, NOW);
    assert_eq!(m.discredit(p(1), p(3), 500, NOW), 0);
    assert_eq!(pc(&m, 2, &claim), before);
}
