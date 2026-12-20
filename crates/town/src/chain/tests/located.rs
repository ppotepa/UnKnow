//! Card B06B follow-up: the told lack of a place ("There is no bread at the inn.", read as a negative `Have` with no holder told,
//! `Ent::Unknown`, and the place as its place) and what takes it back. The rule is `shortage::takes_back`, tried on hand-built stocks
//! first (so no reading of English stands between the case and the check) and then once through the real held lines. Written
//! without a run: none of these has been run yet.

use super::*;
use crate::chain::shortage::{takes_back, Stock};
use lingua::mcl::{legend, Concept, Ent};

fn desc(name: &str, given: bool) -> Ent {
    Ent::Desc { concept: legend::concept(name).expect(name), count: None, qualities: Vec::new(), of: None, given }
}

fn bread() -> Concept {
    legend::concept("Bread").expect("bread")
}

fn stock(none: bool, holder: Option<Ent>, place: Option<Ent>) -> Stock {
    Stock { of: bread(), none, holder, place }
}

/// "There is no bread at the inn.": no holder told, the place the inn.
fn lack_at_the_inn() -> Stock {
    stock(true, Some(Ent::Unknown), Some(desc("Inn", true)))
}

#[test]
fn a_told_lack_of_a_place_is_taken_back_by_the_place_having_the_stock() {
    let lack = lack_at_the_inn();
    // "The inn has bread." (the place is the holder), "an inn" as well as "the inn", and the same line told the other way.
    assert!(takes_back(&lack, &stock(false, Some(desc("Inn", true)), None)), "the inn has bread");
    assert!(takes_back(&lack, &stock(false, Some(desc("Inn", false)), None)), "an inn is the same kind of place");
    assert!(takes_back(&lack, &stock(false, Some(Ent::Unknown), Some(desc("Inn", true)))), "there is bread at the inn");
}

#[test]
fn a_person_another_place_or_no_place_leaves_the_told_lack_standing() {
    let lack = lack_at_the_inn();
    let at_the_inn = |holder: Ent| stock(false, Some(holder), Some(desc("Inn", true)));
    let cases = [
        ("the speaker's own bread", stock(false, Some(Ent::Speaker), None)),
        ("a person's bread, no place", stock(false, Some(Ent::Person(3)), None)),
        ("a person's bread at the inn: whose is not the inn's", at_the_inn(Ent::Person(3))),
        ("the other place's stock", stock(false, Some(desc("Mill", true)), None)),
        ("bread at the other place", stock(false, Some(Ent::Unknown), Some(desc("Mill", true)))),
        ("bread, no holder and no place (a partial location)", stock(false, Some(Ent::Unknown), None)),
        ("no holder named at all", stock(false, None, None)),
    ];
    for (what, later) in cases {
        assert!(!takes_back(&lack, &later), "{what} does not take back the lack of the inn");
    }
    // A negative claim never takes anything back, and bread is not another thing.
    assert!(!takes_back(&lack, &lack_at_the_inn()));
    let wood = Stock { of: legend::concept("Wood").expect("wood"), ..stock(false, Some(desc("Inn", true)), None) };
    assert!(!takes_back(&lack, &wood), "wood is not bread");
}

#[test]
fn a_lack_with_a_holder_of_its_own_is_taken_back_as_it_was_only_by_that_holder_and_place() {
    let own = stock(true, Some(Ent::Speaker), None);
    assert!(takes_back(&own, &stock(false, Some(Ent::Speaker), None)), "the same holder, no place");
    assert!(!takes_back(&own, &stock(false, Some(Ent::Person(3)), None)), "another person's bread");
    assert!(!takes_back(&own, &stock(false, Some(Ent::Speaker), Some(desc("Inn", true)))), "the same holder at a place the lack did not name");
    // A bare "there is none" (no holder, no place) is taken back by the same bare telling and by nothing located.
    let bare = stock(true, None, None);
    assert!(takes_back(&bare, &stock(false, None, None)));
    assert!(!takes_back(&bare, &stock(false, Some(desc("Inn", true)), None)));
}

#[test]
fn through_the_held_lines_a_told_lack_of_the_inn_stands_against_a_persons_bread() {
    let r = run(2, 0, false);
    let (leader, speaker) = leader_and_a_speaker(&r.chain, &r.world);
    let day = GameTime(GameTime::DAY);
    let lack = told_line(leader, speaker, "There is no bread at the inn.", day);
    assert_eq!(told_shortage(std::slice::from_ref(&lack), day), Some(TOLD_SHORTAGE), "a told lack of the inn is a Food shortage");
    // "I have bread." is the speaker's own bread: the old rule (the same holder and place) would not have taken it back either, but the
    // reading of the lack has a holder `Unknown`, which no person's claim equals, so this pins that it stays.
    let later = GameTime(2 * GameTime::DAY);
    let mine = told_line(leader, speaker, "I have bread.", later);
    assert_eq!(told_shortage(&[lack, mine], later), Some(TOLD_SHORTAGE), "a person's bread does not take back the lack of a place");
}

#[test]
fn a_quoted_rumour_or_an_opinion_is_not_direct_testimony_of_a_shortage() {
    let r = run(2, 0, false);
    let (leader, speaker) = leader_and_a_speaker(&r.chain, &r.world);
    let day = GameTime(GameTime::DAY);
    let direct = told_line(leader, speaker, "I have no bread.", day);
    assert_eq!(told_shortage(std::slice::from_ref(&direct), day), Some(TOLD_SHORTAGE), "control: told first-hand, it starts a shortage");
    // The same line passed on (told by someone who was told) or only thought: the leader's picture is not changed by it.
    for evidence in [Evidence::Hearsay, Evidence::Opinion] {
        let mut quoted = direct.clone();
        quoted.evidence = evidence;
        quoted.hops = 1;
        quoted.via = Some(speaker);
        assert_eq!(told_shortage(&[quoted], day), None, "{evidence:?} is no direct testimony");
    }
}

