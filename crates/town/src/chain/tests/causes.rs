//! Card B01C: the cause of the leader's report, chosen in one place (`cause::select`) and the decision read after the act
//! (`cause::decide`). Pure cases over hand-built populations, then the same rule through the real morning. Written without a
//! run: none of these has been run yet.

use super::*;
use crate::chain::cause::{decide, select, Cause, Decision, Population, Selected, RECOVERED};
use overmind::picture::Belief;

fn pop(people: usize, hungry: usize, idle: &[(u32, Kind)]) -> Population {
    Population { people, hungry, idle: idle.iter().map(|&(who, kind)| (PersonId(who), kind)).collect() }
}

fn food(picks: &[Selected; 5]) -> Selected {
    picks[Measure::Food as usize]
}

#[test]
fn every_cause_has_its_own_name_and_value() {
    let none = [false; 5];
    // Nobody low, nothing told, nothing to take back: no report.
    assert_eq!(food(&select(&pop(10, 0, &[]), None, &none)), Selected { cause: Cause::NoReport, value: None, told_outranked: false, share: 0 });
    // Hunger at 20 percent: 100 - 2 * 20.
    let hunger = food(&select(&pop(10, 2, &[]), None, &none));
    assert_eq!((hunger.cause, hunger.value, hunger.share), (Cause::Hunger, Some(60), 20));
    // One short of 20 percent is no measure.
    assert_eq!(food(&select(&pop(10, 1, &[]), None, &none)).cause, Cause::NoReport);
    // Idle workers lacking grain: 30 less 5 each, the third the last to count.
    for (n, value) in [(1u32, 25u8), (2, 20), (3, 15), (4, 15)] {
        let idle: Vec<(u32, Kind)> = (0..n).map(|i| (i, Kind::Grain)).collect();
        let picked = food(&select(&pop(10, 0, &idle), None, &none));
        assert_eq!((picked.cause, picked.value), (Cause::IdleForLack, Some(value)), "{n} idle");
    }
    // A telling alone is its own value; nothing else is behind it.
    let told = food(&select(&pop(10, 0, &[]), Some(39), &none));
    assert_eq!((told.cause, told.value, told.told_outranked), (Cause::Told, Some(39), false));
    // A recovery after a low report is said at 85.
    let mut was = [false; 5];
    was[Measure::Food as usize] = true;
    let back = food(&select(&pop(10, 0, &[]), None, &was));
    assert_eq!((back.cause, back.value), (Cause::Recovery, Some(RECOVERED)));
}

#[test]
fn a_measured_cause_outranks_a_telling_and_the_telling_is_counted_as_outranked() {
    let none = [false; 5];
    let by_hunger = food(&select(&pop(10, 2, &[]), Some(39), &none));
    assert_eq!((by_hunger.cause, by_hunger.value, by_hunger.told_outranked), (Cause::Hunger, Some(60), true), "hearsay is not read as worse than the measure");
    let by_idle = food(&select(&pop(10, 0, &[(1, Kind::Flour)]), Some(39), &none));
    assert_eq!((by_idle.cause, by_idle.value, by_idle.told_outranked), (Cause::IdleForLack, Some(25), true));
    // The telling outranks a recovery: the people have not said all is well while someone tells of a shortage.
    let mut was = [false; 5];
    was[Measure::Food as usize] = true;
    assert_eq!(food(&select(&pop(10, 0, &[]), Some(39), &was)).cause, Cause::Told);
    // Both measures stand: the lower value is the report, the idle on a tie.
    let both = food(&select(&pop(10, 5, &[(1, Kind::Grain)]), None, &none));
    assert_eq!((both.cause, both.value), (Cause::Hunger, Some(0)), "a hunger share of 50 is worse than one idle worker");
    let tie = food(&select(&pop(10, 2, &[(1, Kind::Grain), (2, Kind::Grain), (3, Kind::Grain)]), None, &none));
    assert_eq!(tie.value, Some(15), "{tie:?}");
}

#[test]
fn only_food_hears_hunger_and_tellings_and_every_measure_recovers() {
    let mut was = [false; 5];
    let none = select(&pop(10, 5, &[(1, Kind::Wood)]), Some(39), &was);
    assert_eq!((none[Measure::Economy as usize].cause, none[Measure::Economy as usize].value), (Cause::IdleForLack, Some(25)), "wood bears on the economy");
    for m in [Measure::Trust, Measure::Safety, Measure::Wellbeing] {
        assert_eq!(none[m as usize], Selected::default(), "{m:?} has no hunger and no telling");
    }
    assert!(!none[Measure::Economy as usize].told_outranked, "a telling bears on Food only");
    was[Measure::Economy as usize] = true;
    let back = select(&pop(10, 0, &[]), None, &was);
    assert_eq!((back[Measure::Economy as usize].cause, back[Measure::Economy as usize].value), (Cause::Recovery, Some(RECOVERED)));
}

#[test]
fn the_people_who_may_report_leave_out_the_leader_the_removed_and_the_non_residents() {
    let Run { mut chain, mut life, world, .. } = run(2, 0, false);
    let leader = chain.lead.leader.who;
    let others: Vec<PersonId> = world.people.iter().map(|p| p.id).filter(|&p| p != leader).collect();
    let gone = others[0];
    chain.remove(gone);
    let living = life.living_mut().unwrap();
    living.remove_person(others[1]);
    let rep = LivingReport { hungry: vec![leader, gone, others[1], others[2]], idle_for_lack: vec![(leader, Kind::Grain), (gone, Kind::Grain), (others[1], Kind::Grain), (others[2], Kind::Grain)], ..LivingReport::default() };
    let p = Population::of(&world, Some(&*living), &rep, &chain.removed, leader);
    assert_eq!(p.people, others.len() - 2, "not the leader, not the removed, not the one who left");
    assert_eq!(p.hungry, 1, "only the one who may report and is hungry");
    assert_eq!(p.idle, vec![(others[2], Kind::Grain)]);
}

fn belief(value: u8) -> Option<Belief> {
    Some(Belief { value, confidence: 65, evidence: Evidence::Told, age: 0 })
}

#[test]
fn a_report_comes_to_nothing_in_three_ways_and_a_task_in_one() {
    assert_eq!(decide(None, 40, None, None), Decision::NothingBelieved);
    assert_eq!(decide(belief(60), 40, None, None), Decision::Calm { value: 60, alarm: 40 }, "a report at the threshold or above is not acted on");
    assert_eq!(decide(belief(40), 40, None, None), Decision::Calm { value: 40, alarm: 40 }, "the threshold itself is calm");
    assert_eq!(decide(belief(39), 40, Some(7), None), Decision::Blocked { value: 39, task: 7 }, "a live task blocks a second one");
    assert_eq!(decide(belief(39), 40, Some(8), Some(8)), Decision::Published { value: 39, task: 8 });
}

#[test]
fn a_telling_alone_is_the_cause_and_the_leaders_act_makes_the_task_the_same_morning() {
    let mut r = run(2, 0, false);
    let (leader, speaker) = leader_and_a_speaker(&r.chain, &r.world);
    r.soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY)));
    r.chain.day(&r.world, &mut r.life, &mut r.soc, &mut r.board, 1, &LivingReport::default());
    let alarm = r.chain.lead.leader.character.alarm_below;
    let sel = r.chain.cause_on(1, Measure::Food);
    assert_eq!((sel.cause, sel.told_outranked), (Cause::Told, false));
    assert!(sel.value.is_some_and(|v| v < alarm), "the value starts a task: {sel:?} against {alarm}");
    let task = r.chain.lead.leader.tasks().iter().find(|t| t.cause.measure == Measure::Food).expect("a Food task").id;
    let (decision, belief) = r.chain.decision_on(1).expect("the chain ran that day");
    assert!(matches!(decision, Decision::Published { task: t, .. } if t == task), "{decision:?}");
    assert!(belief.is_some_and(|b| b.evidence == Evidence::Told && b.age == 0), "the leader acts on today's report: {belief:?}");
    assert_eq!(r.chain.cause_on(1, Measure::Economy), Selected::default(), "no report of another measure that day");
    assert_eq!(r.chain.cause_on(2, Measure::Food), Selected::default(), "no report on a day that did not run");
}

#[test]
fn with_nothing_told_the_same_morning_has_no_cause_and_no_task() {
    let mut r = run(2, 0, false);
    r.chain.day(&r.world, &mut r.life, &mut r.soc, &mut r.board, 1, &LivingReport::default());
    assert_eq!(r.chain.cause_on(1, Measure::Food).cause, Cause::NoReport);
    let (decision, _) = r.chain.decision_on(1).expect("the chain ran that day");
    assert!(!matches!(decision, Decision::Published { .. }), "{decision:?}");
    assert!(r.chain.lead.leader.tasks().iter().all(|t| t.cause.measure != Measure::Food));
}

/// The two ways a measured cause leaves a decision unaffected by the telling: the report is the measure's, and a task that
/// stands already blocks a second.
#[test]
fn a_telling_with_a_measure_beside_it_changes_nothing_of_the_decision_and_says_why() {
    let day = |told: bool| {
        let mut r = run(2, 0, false);
        r.chain.lead.leader.character = Character { alarm_below: 70, ..Character::default() };
        let (leader, speaker) = leader_and_a_speaker(&r.chain, &r.world);
        if told {
            r.soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY)));
        }
        let people: Vec<PersonId> = r.world.people.iter().map(|p| p.id).filter(|&w| w != leader).collect();
        let hungry = people[..(people.len() * 40).div_ceil(100) + 1].to_vec();
        let rep = LivingReport { hungry, ..LivingReport::default() };
        r.chain.day(&r.world, &mut r.life, &mut r.soc, &mut r.board, 1, &rep);
        (r.chain.cause_on(1, Measure::Food), r.chain.decision_on(1).map(|d| d.0), r.chain.lead.leader.tasks().iter().filter(|t| t.cause.measure == Measure::Food).count())
    };
    let (told, told_decision, told_tasks) = day(true);
    let (quiet, quiet_decision, quiet_tasks) = day(false);
    assert_eq!(told.cause, Cause::Hunger);
    assert!(told.told_outranked, "the telling was held and outranked: {told:?}");
    assert!(!quiet.told_outranked);
    assert_eq!((told.cause, told.value, told_decision, told_tasks), (quiet.cause, quiet.value, quiet_decision, quiet_tasks), "the same decision with and without the telling");
    assert!(matches!(told_decision, Some(Decision::Published { .. })), "the measure alone started the task: {told_decision:?}");
}
