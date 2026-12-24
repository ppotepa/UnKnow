//! Lines the leader was told, and what a day makes of them (packet 6S8, audit v2 D-05): helpers the other test
//! modules of the chain share, and the first tests of the told shortage. A line is built with the hearing's own
//! normaliser and then set to the first-hand telling of 70 percent; `path.rs` takes it from the typed text alone.

use super::*;

/// A line the leader was told, kept as the hearing keeps a line (wide, trust 0, the player's person as speaker),
/// then set to the first-hand telling of 70 percent and acquired at `at`.
pub(super) fn told_line(who: PersonId, speaker: PersonId, text: &str, at: GameTime) -> know::Held {
    use crate::hear::{normalise_with, Hearing};
    use lingua::speech_plan::LanguageContext;
    use crate::test_tongue::tongue;
    fn nobody(_: &str) -> Option<PersonId> {
        None
    }
    let known = nobody;
    let h = Hearing { listener: who, speaker, trust: 0, now: at, known: &known, places: &[], likely: None };
    let reading = tongue().analyze(text, &LanguageContext::everything()).readings.into_iter().next().expect("a reading");
    let mut held = normalise_with(&reading, &h, true, 100).expect("kept").held;
    held.evidence = Evidence::Told;
    held.confidence = Unit::from_percent(70);
    held.acquired = at;
    held
}

/// The leader of the run and another person of the town, who tells the leader.
pub(super) fn leader_and_a_speaker(chain: &Chain, world: &World) -> (PersonId, PersonId) {
    let leader = chain.lead.leader.who;
    let speaker = world.people.iter().map(|p| p.id).find(|&p| p != leader).unwrap();
    (leader, speaker)
}

#[test]
fn a_told_shortage_starts_a_food_task() {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    let (leader, speaker) = leader_and_a_speaker(&chain, &world);
    soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY)));
    chain.day(&world, &mut life, &mut soc, &mut board, 1, &LivingReport::default());
    assert!(chain.log.iter().any(|e| matches!(e.1, Event::Reported(Measure::Food, v) if v <= 70)), "{:?}", chain.log);
    assert!(chain.lead.leader.tasks().iter().any(|t| t.cause.measure == Measure::Food), "{:?}", chain.lead.leader.tasks());
}

#[test]
fn a_negated_shortage_makes_no_report() {
    let r = run(2, 0, false);
    let (leader, speaker) = leader_and_a_speaker(&r.chain, &r.world);
    let short = told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY));
    assert_eq!(told_shortage(std::slice::from_ref(&short), GameTime(GameTime::DAY)), Some(TOLD_SHORTAGE));
    // Later, the leader is told the bread is there: the shortage is negated back.
    let back = told_line(leader, speaker, "I have bread.", GameTime(2 * GameTime::DAY));
    assert_eq!(told_shortage(&[short, back], GameTime(2 * GameTime::DAY)), None);
}

#[test]
fn an_old_or_doubted_claim_makes_no_report() {
    let r = run(2, 0, false);
    let (leader, speaker) = leader_and_a_speaker(&r.chain, &r.world);
    let old = told_line(leader, speaker, "I have no bread.", GameTime(0));
    assert_eq!(told_shortage(&[old], GameTime(4 * GameTime::DAY)), None, "older than three days");
    let mut doubted = told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY));
    doubted.confidence = Unit::from_percent(40);
    assert_eq!(told_shortage(&[doubted], GameTime(GameTime::DAY)), None, "a telling held at 40 percent");
}

#[test]
fn a_non_food_shortage_makes_no_food_report() {
    let r = run(2, 0, false);
    let (leader, speaker) = leader_and_a_speaker(&r.chain, &r.world);
    let wood = told_line(leader, speaker, "I have no wood.", GameTime(GameTime::DAY));
    assert_eq!(told_shortage(&[wood], GameTime(GameTime::DAY)), None);
}

#[test]
fn the_same_claim_does_not_pile_up() {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    let (leader, speaker) = leader_and_a_speaker(&chain, &world);
    soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY)));
    for day in 1..=2u32 {
        chain.day(&world, &mut life, &mut soc, &mut board, day, &LivingReport::default());
    }
    let food = chain.log.iter().filter(|e| matches!(e.1, Event::Reported(Measure::Food, _))).count();
    assert_eq!(food, 2, "one Food report a day, for the one claim: {:?}", chain.log);
    assert_eq!(chain.lead.leader.picture().len(), 2, "one report a measure, source and day");
}
