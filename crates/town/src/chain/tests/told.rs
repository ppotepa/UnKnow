//! Card S03: a told shortage of food and the measured hunger of the same day. The measure outranks the telling;
//! a credible telling alone still starts a task; the act threshold of the leader is never lowered to make either
//! of them count. Written without a run: none of these has been run yet.

use super::*;

/// How many of the town's other people are hungry in a day's report.
#[derive(Clone, Copy)]
enum Hungry {
    /// Nobody.
    Nobody,
    /// One person short of the 20 percent at which the share counts.
    Under,
    /// The fewest that make 20 percent: the share counts, at a value of 60 or a little under.
    Twenty,
    /// More than 40 percent: a value of 20 or less, below any told value.
    Many,
}

impl Hungry {
    /// The number of hungry people among `others` (everyone but the leader).
    fn count(self, others: usize) -> usize {
        let twenty = (others * 20).div_ceil(100);
        match self {
            Hungry::Nobody => 0,
            Hungry::Under => twenty - 1,
            Hungry::Twenty => twenty,
            Hungry::Many => (others * 2).div_ceil(5) + 1,
        }
    }

    /// The Food value of the hungry share the town reports (`Chain::reports`), when it reports one.
    fn value(self, others: usize) -> Option<u32> {
        let share = self.count(others) * 100 / others;
        (share >= 20).then(|| 100 - 2 * share.min(50) as u32)
    }
}

/// The people of the town of the runs below, the leader apart.
fn others() -> usize {
    run(2, 0, false).world.people.len() - 1
}

/// The Food values reported on day 1 to a leader who acts below `alarm`, with `hungry` people and a told shortage
/// or not, and whether the leader has a Food task afterwards. The whole of `Chain::day`, the claim included.
fn food_day(alarm: u8, hungry: Hungry, told: bool) -> (Vec<u32>, bool) {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    chain.lead.leader.character = Character { alarm_below: alarm, ..Character::default() };
    let (leader, speaker) = leader_and_a_speaker(&chain, &world);
    if told {
        soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY)));
    }
    let people: Vec<PersonId> = world.people.iter().map(|p| p.id).filter(|&w| w != leader).collect();
    let rep = LivingReport { hungry: people[..hungry.count(people.len())].to_vec(), ..LivingReport::default() };
    chain.day(&world, &mut life, &mut soc, &mut board, 1, &rep);
    (food_values(&chain), chain.lead.leader.tasks().iter().any(|t| t.cause.measure == Measure::Food))
}

fn food_values(chain: &Chain) -> Vec<u32> {
    chain.log.iter().filter_map(|e| if let Event::Reported(Measure::Food, v) = e.1 { Some(v) } else { None }).collect()
}

#[test]
fn the_value_a_told_shortage_stands_alone_at_is_below_the_threshold_and_never_above_itself() {
    assert_eq!(told_value(TOLD_SHORTAGE, 40), Some(39), "the largest value below the default threshold");
    assert_eq!(told_value(30, 40), Some(30), "a value already below it is kept");
    assert_eq!(told_value(TOLD_SHORTAGE, 70), Some(69));
    assert_eq!(told_value(TOLD_SHORTAGE, 71), Some(70));
    assert_eq!(told_value(TOLD_SHORTAGE, 72), Some(70));
    assert_eq!(told_value(TOLD_SHORTAGE, 0), None, "a leader who never acts is told nothing that counts");
}

#[test]
fn the_measured_hunger_of_the_day_keeps_its_value_when_a_shortage_was_told_too() {
    // The old code reported min(measure, 39) = 39 and started a task from the hearsay; the town showed 60 or so.
    let measure = Hungry::Twenty.value(others()).expect("the share counts");
    assert!(measure > 40, "the measure of the fewest at 20 percent is above the threshold: {measure}");
    assert_eq!(food_day(40, Hungry::Twenty, true), (vec![measure], false), "the measure, and no task: hearsay does not lower it");
    // the same without the telling: the same report
    assert_eq!(food_day(40, Hungry::Twenty, false), (vec![measure], false));
}

#[test]
fn a_telling_alone_still_starts_a_task_and_nothing_at_all_reports_nothing() {
    assert_eq!(food_day(40, Hungry::Nobody, true), (vec![39], true), "a credible telling is enough when nothing contradicts it");
    assert_eq!(food_day(40, Hungry::Nobody, false), (vec![], false));
    // one short of 20 percent is no measure, so the telling stands alone
    assert_eq!(food_day(40, Hungry::Under, true), (vec![39], true));
}

#[test]
fn a_worse_measure_is_the_report_and_the_threshold_decides_alone_where_a_task_starts() {
    let many = Hungry::Many.value(others()).expect("the share counts");
    assert!(many < 39, "{many}");
    assert_eq!(food_day(40, Hungry::Many, true), (vec![many], true));
    // a leader who acts below 61 starts a task from the measure at 20 percent whether or not anyone told of it
    let twenty = Hungry::Twenty.value(others()).unwrap();
    assert_eq!(food_day(61, Hungry::Twenty, true), (vec![twenty], true));
    assert_eq!(food_day(61, Hungry::Twenty, false), (vec![twenty], true));
}

#[test]
fn the_threshold_is_the_edge_of_a_telling_and_zero_is_deaf() {
    assert_eq!(food_day(70, Hungry::Nobody, true), (vec![69], true), "a threshold at the told value: one below it");
    assert_eq!(food_day(71, Hungry::Nobody, true), (vec![70], true), "a threshold above it: the told value itself");
    assert_eq!(food_day(0, Hungry::Nobody, true), (vec![], false), "a leader who never acts has no report from a telling");
    let twenty = Hungry::Twenty.value(others()).unwrap();
    assert_eq!(food_day(0, Hungry::Twenty, true), (vec![twenty], false), "and a measure is reported, never acted on");
}

#[test]
fn a_telling_and_a_measure_over_two_days_make_one_report_a_day_at_the_measures_value() {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    chain.lead.leader.character = Character { alarm_below: 40, ..Character::default() };
    let (leader, speaker) = leader_and_a_speaker(&chain, &world);
    soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY)));
    let people: Vec<PersonId> = world.people.iter().map(|p| p.id).filter(|&w| w != leader).collect();
    let rep = LivingReport { hungry: people[..Hungry::Twenty.count(people.len())].to_vec(), ..LivingReport::default() };
    for day in 1..=2u32 {
        chain.day(&world, &mut life, &mut soc, &mut board, day, &rep);
    }
    let measure = Hungry::Twenty.value(people.len()).unwrap();
    assert_eq!(food_values(&chain), vec![measure, measure], "{:?}", chain.log);
    assert_eq!(chain.lead.leader.picture().len(), 2, "one report a measure, source and day");
}

/// The chain after day 1 with `hungry` people hungry and the leader holding a telling or not, at a leader who acts below
/// `alarm`: to read the cause the chain chose and what the act made of it.
fn chain_day(alarm: u8, hungry: Hungry, told: bool) -> Chain {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    chain.lead.leader.character = Character { alarm_below: alarm, ..Character::default() };
    let (leader, speaker) = leader_and_a_speaker(&chain, &world);
    if told {
        soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY)));
    }
    let people: Vec<PersonId> = world.people.iter().map(|p| p.id).filter(|&w| w != leader).collect();
    let rep = LivingReport { hungry: people[..hungry.count(people.len())].to_vec(), ..LivingReport::default() };
    chain.day(&world, &mut life, &mut soc, &mut board, 1, &rep);
    chain
}

/// B01C: an independent measured shortage is the cause of the Food report with or without a telling; the telling is only counted
/// as outranked. The same morning and the same task come out of both, so no decision can be put to the telling.
#[test]
fn an_independent_measured_shortage_is_the_cause_and_the_telling_is_counted_as_outranked() {
    use crate::chain::cause::Cause;
    let (with, without) = (chain_day(61, Hungry::Twenty, true), chain_day(61, Hungry::Twenty, false));
    let (a, b) = (with.cause_on(1, Measure::Food), without.cause_on(1, Measure::Food));
    assert_eq!((a.cause, b.cause), (Cause::Hunger, Cause::Hunger));
    assert_eq!(a.value, b.value, "the telling does not move the measure's value");
    assert_eq!((a.told_outranked, b.told_outranked), (true, false));
    assert_eq!(with.lead.leader.tasks(), without.lead.leader.tasks(), "the same task with and without the telling");
    assert!(!with.lead.leader.tasks().is_empty(), "a leader acting below 61 acts on a value of 60");
}

/// B01C: one short of 20 percent is no measure (its share is read and kept), so the telling stands alone as the cause.
#[test]
fn one_hungry_person_short_of_a_fifth_leaves_the_telling_as_the_cause() {
    use crate::chain::cause::Cause;
    let c = chain_day(40, Hungry::Under, true);
    let s = c.cause_on(1, Measure::Food);
    assert_eq!((s.cause, s.told_outranked), (Cause::Told, false));
    assert!(s.share > 0 && s.share < 20, "the share read was {}", s.share);
}

/// B01C: a measured shortage that passes is a recovery the next day (85), and the day after that nothing is reported.
#[test]
fn a_later_credible_recovery_follows_a_measured_shortage_and_then_nothing() {
    use crate::chain::cause::{Cause, RECOVERED};
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    chain.lead.leader.character = Character { alarm_below: 40, ..Character::default() };
    let leader = chain.lead.leader.who;
    let people: Vec<PersonId> = world.people.iter().map(|p| p.id).filter(|&w| w != leader).collect();
    let hungry = LivingReport { hungry: people[..Hungry::Many.count(people.len())].to_vec(), ..LivingReport::default() };
    chain.day(&world, &mut life, &mut soc, &mut board, 1, &hungry);
    chain.day(&world, &mut life, &mut soc, &mut board, 2, &LivingReport::default());
    chain.day(&world, &mut life, &mut soc, &mut board, 3, &LivingReport::default());
    assert_eq!(chain.cause_on(1, Measure::Food).cause, Cause::Hunger);
    let back = chain.cause_on(2, Measure::Food);
    assert_eq!((back.cause, back.value), (Cause::Recovery, Some(RECOVERED)));
    assert_eq!(chain.cause_on(3, Measure::Food).cause, Cause::NoReport, "the recovery is said once");
}

/// B01C: the cause the chain records is the one the report's value says: one Event::Reported a day and measure has one
/// `causes` entry with the same value, so the two logs cannot disagree.
#[test]
fn the_causes_and_the_reports_of_a_run_agree_one_for_one() {
    let r = run(2, 30, true);
    let reported: Vec<(u32, Measure, u32)> = r.chain.log.iter().filter_map(|e| if let Event::Reported(m, v) = e.1 { Some((e.0, m, v)) } else { None }).collect();
    let causes: Vec<(u32, Measure, u32)> = r.chain.causes.iter().map(|c| (c.0, c.1, u32::from(c.2.value.expect("only reports are recorded")))).collect();
    assert!(!reported.is_empty(), "the run makes reports");
    assert_eq!(reported, causes);
}
