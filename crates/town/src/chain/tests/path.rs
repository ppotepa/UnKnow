//! Card S04: a line the player types, through the hearing the game uses (`Engine::analyze`, then
//! `hear::normalise_line` with the listener's trust, then `hear::take_in_heard`), to the leader's Food report and
//! task. Nothing here sets the evidence or the confidence of a line: they come out of the hearing. Written without a
//! run: none of these has been run yet.

use super::*;
use crate::hear::{normalise_line, take_in_heard, Heard, Hearing};
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;

/// The player's person: one past the town's people, as the game numbers them.
fn player(world: &World) -> PersonId {
    PersonId(world.people.len() as u32)
}

/// What `listener` makes of `text` typed by `speaker` at `at`, the way the speech router hands a line to the hearing
/// (wide, listening 100, the trust the listener has of the speaker). None when the reader finds nothing in it or the
/// hearing refuses it.
fn heard(minds: &know::Minds, text: &str, listener: PersonId, speaker: PersonId, at: GameTime) -> Option<Heard> {
    let reading = tongue().analyze(text, &LanguageContext::everything()).readings.into_iter().next()?;
    let known = |_: &str| -> Option<PersonId> { None };
    let h = Hearing { listener, speaker, trust: minds.relation(listener, speaker).trust, now: at, known: &known, places: &[], likely: None };
    normalise_line(&reading, &h, true, 100).ok()?.into_iter().next()
}

/// How far a line gets, in order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Stage {
    /// The reader found no reading.
    Unread,
    /// The hearing refused the reading.
    Refused,
    /// The listener holds it.
    Held,
    /// The leader's day made a Food report of it.
    Reported,
    /// The leader has a Food task.
    Tasked,
}

/// The first day of the run: the leader hears `text` from the player at the start of it, then the day is run.
/// `to_leader` false tells it to another resident instead.
fn stage(text: &str, to_leader: bool) -> Stage {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    let (leader, other) = leader_and_a_speaker(&chain, &world);
    let listener = if to_leader { leader } else { other };
    let at = GameTime(GameTime::DAY);
    let reading = tongue().analyze(text, &LanguageContext::everything()).readings.into_iter().next();
    if reading.is_none() {
        return Stage::Unread;
    }
    let Some(line) = heard(&soc.minds, text, listener, player(&world), at) else { return Stage::Refused };
    take_in_heard(&mut soc.minds, listener, line, at);
    chain.day(&world, &mut life, &mut soc, &mut board, 1, &LivingReport::default());
    let reported = chain.log.iter().any(|e| matches!(e.1, Event::Reported(Measure::Food, _)));
    let tasked = chain.lead.leader.tasks().iter().any(|t| t.cause.measure == Measure::Food);
    match (reported, tasked) {
        (_, true) => Stage::Tasked,
        (true, false) => Stage::Reported,
        (false, false) => Stage::Held,
    }
}

#[test]
fn a_typed_shortage_reaches_the_leaders_held_claims_as_a_telling_and_starts_a_task() {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    let (leader, _) = leader_and_a_speaker(&chain, &world);
    let at = GameTime(GameTime::DAY);
    let line = heard(&soc.minds, "I have no bread.", leader, player(&world), at).expect("the hearing keeps the line");
    assert_eq!(line.held.evidence, Evidence::Told, "a line said first-hand is a telling");
    assert_eq!(line.held.teller, Some(player(&world)));
    let percent = u32::from(line.held.confidence.0) * 100 / 65_535;
    assert!((50..=95).contains(&percent), "believed enough to count, never certain: {percent}");
    let before = soc.minds.held_of(leader).len();
    take_in_heard(&mut soc.minds, leader, line, at);
    assert_eq!(soc.minds.held_of(leader).len(), before + 1, "the leader holds the line besides the claims the seed gave them");
    chain.day(&world, &mut life, &mut soc, &mut board, 1, &LivingReport::default());
    assert!(chain.log.iter().any(|e| matches!(e.1, Event::Reported(Measure::Food, v) if v <= 70)), "{:?}", chain.log);
    assert!(chain.lead.leader.tasks().iter().any(|t| t.cause.measure == Measure::Food), "{:?}", chain.lead.leader.tasks());
}

#[test]
fn the_line_goes_as_far_as_the_task_when_the_leader_hears_it_and_no_further_for_anyone_else() {
    assert_eq!(stage("I have no bread.", true), Stage::Tasked);
    // The same line told to a resident who is not the leader: held there, and the leader's day reads only their own.
    assert_eq!(stage("I have no bread.", false), Stage::Held);
}

#[test]
fn a_line_that_names_no_lack_of_food_makes_no_report() {
    // The controls: bread that is there, a lack of something that is not food, and a line that is no claim at all.
    for text in ["I have bread.", "I have no wood."] {
        let s = stage(text, true);
        assert!(s <= Stage::Held, "{text:?} got as far as {s:?}");
    }
    let greeting = stage("Good morning.", true);
    assert!(greeting <= Stage::Refused, "a greeting is no claim: {greeting:?}");
}

#[test]
fn a_line_nobody_heard_leaves_the_leader_with_nothing_to_report() {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    chain.day(&world, &mut life, &mut soc, &mut board, 1, &LivingReport::default());
    assert!(!chain.log.iter().any(|e| matches!(e.1, Event::Reported(Measure::Food, _))), "{:?}", chain.log);
    assert!(chain.lead.leader.tasks().iter().all(|t| t.cause.measure != Measure::Food));
}

/// A claim as the hearing keeps it, acquired at `at`, with its confidence set to `percent` when given.
fn held_at(text: &str, at: GameTime, percent: Option<u8>) -> know::Held {
    let (leader, speaker) = (PersonId(0), PersonId(9));
    let mut held = heard(&know::Minds::new(1), text, leader, speaker, at).expect("kept").held;
    if let Some(p) = percent {
        held.confidence = Unit::from_percent(p);
    }
    held
}

#[test]
fn a_later_claim_that_the_bread_is_there_takes_the_shortage_back_only_for_the_same_one() {
    let day = GameTime(GameTime::DAY);
    let later = GameTime(GameTime::DAY + 60);
    let none = held_at("I have no bread.", day, None);
    // The same person says the bread is there: a correction.
    assert_eq!(told_shortage(&[none.clone(), held_at("I have bread.", later, None)], later), None);
    // Someone else has bread ("You" is the listener): it says nothing of the speaker's lack.
    assert_eq!(told_shortage(&[none.clone(), held_at("You have bread.", later, None)], later), Some(TOLD_SHORTAGE));
    // A claim of bread from before the shortage does not take it back.
    assert_eq!(told_shortage(&[held_at("I have bread.", GameTime(GameTime::DAY - 60), None), none.clone()], later), Some(TOLD_SHORTAGE));
    // A doubted correction (40 percent) does not take it back, a believed one (60) does.
    assert_eq!(told_shortage(&[none.clone(), held_at("I have bread.", later, Some(40))], later), Some(TOLD_SHORTAGE));
    assert_eq!(told_shortage(&[none, held_at("I have bread.", later, Some(60))], later), None);
}

#[test]
fn the_edges_of_belief_and_age_of_a_told_shortage() {
    let day = GameTime(GameTime::DAY);
    // 49 percent is doubted, 50 is believed (the percent of a `Unit` is its whole part).
    assert_eq!(told_shortage(&[held_at("I have no bread.", day, Some(49))], day), None);
    assert_eq!(told_shortage(&[held_at("I have no bread.", day, Some(50))], day), Some(TOLD_SHORTAGE));
    // Exactly three days after it was acquired it still counts; a second later it does not.
    let none = held_at("I have no bread.", day, None);
    assert_eq!(told_shortage(std::slice::from_ref(&none), GameTime(day.0 + 3 * GameTime::DAY)), Some(TOLD_SHORTAGE));
    assert_eq!(told_shortage(std::slice::from_ref(&none), GameTime(day.0 + 3 * GameTime::DAY + 1)), None);
}

/// What the leader's morning at `now` makes of a "I have no bread." the leader heard at `heard_at`: whether a Food report
/// was logged, through the morning entry (`Chain::morning`) or through the headless one (`set_morning` then `day`), the
/// way `app-game` and `app-headless` run it. Nothing sets the age by hand.
fn reported_at(heard_at: GameTime, now: GameTime, headless: bool) -> bool {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    let (leader, _) = leader_and_a_speaker(&chain, &world);
    let line = heard(&soc.minds, "I have no bread.", leader, player(&world), heard_at).expect("the hearing keeps the line");
    take_in_heard(&mut soc.minds, leader, line, heard_at);
    let rep = LivingReport::default();
    if headless {
        chain.set_morning(now);
        chain.day(&world, &mut life, &mut soc, &mut board, now.day() as u32, &rep);
    } else {
        chain.morning(now, &world, &mut life, &mut soc, &mut board, &rep);
    }
    chain.log.iter().any(|e| matches!(e.1, Event::Reported(Measure::Food, _)))
}

/// S43: the age of a told shortage is measured from the morning's real time (06:00), not from midnight of its day, which
/// made a report from day 1 at 02:00 look 70 hours old on day 4 at 06:00 when it is 76. Fails on the old code at 76 hours.
#[test]
fn the_age_of_a_told_shortage_is_measured_from_six_in_the_morning_in_both_entries() {
    let hours = |h: u64| h * GameTime::HOUR;
    let heard_at = GameTime(GameTime::DAY + hours(2));
    for headless in [false, true] {
        // Exactly 72 hours: still counts. A second more: does not. 76 hours (day 4 at 06:00): does not.
        assert!(reported_at(heard_at, GameTime(heard_at.0 + hours(72)), headless), "72 h, headless {headless}");
        assert!(!reported_at(heard_at, GameTime(heard_at.0 + hours(72) + 1), headless), "72 h and a second, headless {headless}");
        let day4_six = GameTime(4 * GameTime::DAY + hours(6));
        assert_eq!(day4_six.0 - heard_at.0, hours(76));
        assert!(!reported_at(heard_at, day4_six, headless), "76 h, headless {headless}");
        // Under three days it is reported, at the morning after.
        assert!(reported_at(heard_at, GameTime(2 * GameTime::DAY + hours(6)), headless), "28 h, headless {headless}");
    }
}

/// A claim dated after the morning has no age (`GameTime::since` gives zero): it is believed as today's, as it was before.
#[test]
fn a_claim_dated_after_the_morning_keeps_counting_as_it_did() {
    let (heard_at, now) = (GameTime(3 * GameTime::DAY), GameTime(2 * GameTime::DAY + 6 * GameTime::HOUR));
    assert!(reported_at(heard_at, now, false));
    assert!(reported_at(heard_at, now, true));
}

/// The time `hours` into day `day` after the simulation's own first day (`sim::START_DAY`, 06:00 on it is where a `Sim` starts):
/// the timeline tests below step a real `Sim`, so their clock is the town's, not one that starts at zero.
fn at(day: u64, hours: u64) -> GameTime {
    GameTime((sim::START_DAY + day) * GameTime::DAY + hours * GameTime::HOUR)
}

/// The calendar day number of the day `day` after the simulation's first.
fn day_number(day: u64) -> u32 {
    (sim::START_DAY + day) as u32
}

/// A town-only timeline whose morning is the leader's morning at the real time (`Chain::morning`), as the game runs it.
struct Mornings<'a> {
    sim: Sim,
    run: &'a mut Run,
}

impl crate::Timeline for Mornings<'_> {
    fn simulation(&mut self) -> &mut Sim {
        &mut self.sim
    }
    fn resolve(&mut self) {}
    fn minute(&mut self) {}
    fn morning(&mut self) {
        let now = self.sim.now();
        let r = &mut *self.run;
        r.chain.morning(now, &r.world, &mut r.life, &mut r.soc, &mut r.board, &LivingReport::default());
    }
}

/// The days of the leader's Food reports made from the telling when "I have no bread." is heard at `heard_at` and the town runs through
/// `timeline::advance` to one minute past 06:00 of day 4, in one jump or a minute at a time.
fn food_report_days(heard_at: GameTime, by_minutes: bool) -> Vec<u32> {
    let mut r = run(2, 0, false);
    let (leader, _) = leader_and_a_speaker(&r.chain, &r.world);
    let line = heard(&r.soc.minds, "I have no bread.", leader, player(&r.world), heard_at).expect("the hearing keeps the line");
    take_in_heard(&mut r.soc.minds, leader, line, heard_at);
    let mut sim = Sim::new(r.world.clone());
    sim.advance(u32::try_from(heard_at.0 - sim.now().0).expect("the line is heard after the start"));
    let end = GameTime(at(4, 6).0 + GameTime::MINUTE);
    let mut d = Mornings { sim, run: &mut r };
    let mut left = u32::try_from(end.0 - d.sim.now().0).expect("a few days");
    while left > 0 {
        let step = if by_minutes { left.min(GameTime::MINUTE as u32) } else { left };
        assert!(crate::advance(&mut d, step), "nobody breaks in");
        left -= step;
    }
    assert_eq!(d.sim.now(), end);
    // The reports the telling made: a later morning that takes the shortage back says Recovery (85), which is not the told one.
    r.chain.causes.iter().filter(|c| c.1 == Measure::Food && c.2.cause == crate::chain::cause::Cause::Told).map(|c| c.0).collect()
}

/// S43 through the timeline: the morning `timeline::advance` calls at 06:00 measures the age of a told shortage from
/// 06:00, in either way of stepping time. Heard on day 1 at 02:00, it is 76 hours old on day 4 at 06:00 and not
/// reported then; heard on day 1 at 06:00 it is exactly 72 hours old and still is. Both ways give the same log.
#[test]
fn the_morning_of_the_timeline_ages_a_told_shortage_from_six_in_one_jump_and_by_minutes() {
    for (heard_at, on_day_four) in [(at(1, 2), false), (at(1, 6), true)] {
        let jump = food_report_days(heard_at, false);
        let minutes = food_report_days(heard_at, true);
        println!("heard at {heard_at:?}: Food reports on days {jump:?} (one jump), {minutes:?} (by minutes)");
        assert_eq!(jump, minutes, "the same mornings whatever the step");
        assert!(jump.iter().any(|&d| d < day_number(4)), "reported on a morning under three days: {jump:?}");
        assert_eq!(jump.contains(&day_number(4)), on_day_four, "day 4 at 06:00, heard at {heard_at:?}: {jump:?}");
    }
}

/// The chain after the leader heard each of `lines` (typed text, when it was said) and the morning at `now` ran: the chain's own
/// choice of the day is then read (`Chain::cause_on`, `decision_on`). Nothing sets an evidence or an age.
fn chain_after(lines: &[(&str, GameTime)], now: GameTime, alarm: Option<u8>) -> (Chain, Vec<u32>) {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    if let Some(alarm_below) = alarm {
        chain.lead.leader.character = Character { alarm_below, ..Character::default() };
    }
    let (leader, _) = leader_and_a_speaker(&chain, &world);
    for &(text, at) in lines {
        // A line the hearing refuses never reaches the leader: the morning is then the control's own.
        if let Some(line) = heard(&soc.minds, text, leader, player(&world), at) {
            take_in_heard(&mut soc.minds, leader, line, at);
        }
    }
    chain.morning(now, &world, &mut life, &mut soc, &mut board, &LivingReport::default());
    let food_tasks = chain.lead.leader.tasks().iter().filter(|t| t.cause.measure == Measure::Food).map(|t| t.id).collect();
    (chain, food_tasks)
}

fn cause_of(chain: &Chain, day: u32) -> crate::chain::cause::Cause {
    chain.cause_on(day, Measure::Food).cause
}

/// B01C, Food only and Told only: a typed shortage of bread is the day's cause and makes a task; a shortage of wood, bread that is
/// there and a greeting are no cause of a Food report. The control without any line has no cause and no Food task.
#[test]
fn only_a_typed_shortage_of_food_is_the_cause_of_the_morning() {
    use crate::chain::cause::Cause;
    let at = GameTime(GameTime::DAY + 2 * GameTime::HOUR);
    let now = GameTime(2 * GameTime::DAY + 6 * GameTime::HOUR);
    let (told, tasks) = chain_after(&[("I have no bread.", at)], now, None);
    assert_eq!(cause_of(&told, 2), Cause::Told);
    assert_eq!(tasks.len(), 1, "one Food task from one telling");
    // The control that must reach the leader: bread that is there is kept by the hearing (`told.rs` holds it), so its quiet
    // morning is a held claim that makes no cause, not a line that never arrived.
    {
        let r = run(2, 0, false);
        let (leader, _) = leader_and_a_speaker(&r.chain, &r.world);
        assert!(heard(&r.soc.minds, "I have bread.", leader, player(&r.world), at).is_some(), "the control line reaches the leader");
    }
    for text in ["I have bread.", "I have no wood.", "Good morning."] {
        let (chain, tasks) = chain_after(&[(text, at)], now, None);
        assert_eq!(cause_of(&chain, 2), Cause::NoReport, "{text:?} is no cause of a Food report");
        assert!(tasks.is_empty(), "{text:?} made a Food task");
    }
    let (quiet, tasks) = chain_after(&[], now, None);
    assert_eq!(cause_of(&quiet, 2), Cause::NoReport);
    assert!(tasks.is_empty());
}

/// B01C, the edges through the real morning: a telling at 49 percent is not believed and one at 50 is; exactly three days old
/// still counts and a second more does not.
#[test]
fn the_edges_of_belief_and_age_are_the_edges_of_the_cause() {
    use crate::chain::cause::Cause;
    let cause_with = |percent: u8, age: u64| {
        let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
        let (leader, speaker) = leader_and_a_speaker(&chain, &world);
        let said = GameTime(GameTime::DAY);
        let mut held = told_line(leader, speaker, "I have no bread.", said);
        held.confidence = Unit::from_percent(percent);
        soc.minds.learn_held(leader, held);
        let now = GameTime(said.0 + age);
        chain.morning(now, &world, &mut life, &mut soc, &mut board, &LivingReport::default());
        cause_of(&chain, now.day() as u32)
    };
    assert_eq!(cause_with(49, 0), Cause::NoReport, "49 percent is doubted");
    assert_eq!(cause_with(50, 0), Cause::Told, "50 percent is believed");
    assert_eq!(cause_with(50, 3 * GameTime::DAY), Cause::Told, "three days old to the second");
    assert_eq!(cause_with(50, 3 * GameTime::DAY + 1), Cause::NoReport, "a second more");
}

/// B01C, the holder and the place of a counterclaim: the bread of someone else does not take the shortage back (it stays the
/// cause), a claim from before the shortage does not either, and the same one's bread said later does, ending in a recovery.
#[test]
fn only_a_later_claim_of_the_same_holders_bread_ends_the_cause() {
    use crate::chain::cause::Cause;
    let morning = |claims: &[(&str, GameTime)]| {
        let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
        let (leader, speaker) = leader_and_a_speaker(&chain, &world);
        for &(text, at) in claims {
            soc.minds.learn_held(leader, told_line(leader, speaker, text, at));
        }
        let now = GameTime(GameTime::DAY + 6 * GameTime::HOUR);
        chain.morning(now, &world, &mut life, &mut soc, &mut board, &LivingReport::default());
        cause_of(&chain, 1)
    };
    let early = GameTime(GameTime::DAY + GameTime::HOUR);
    let late = GameTime(GameTime::DAY + 2 * GameTime::HOUR);
    assert_eq!(morning(&[("I have no bread.", early)]), Cause::Told);
    assert_eq!(morning(&[("I have no bread.", early), ("You have bread.", late)]), Cause::Told, "someone else's bread");
    assert_eq!(morning(&[("I have bread.", early), ("I have no bread.", late)]), Cause::Told, "bread said before the shortage");
    assert_eq!(morning(&[("I have no bread.", early), ("I have bread.", late)]), Cause::NoReport, "the same one's bread said later (nothing was low yet on this first day)");
}

/// B01C, alarm 0: a leader who never acts is told nothing that counts: no report, so no cause and no task.
#[test]
fn a_leader_with_alarm_zero_has_no_cause_from_a_telling() {
    use crate::chain::cause::{Cause, Decision};
    let at = GameTime(GameTime::DAY + 2 * GameTime::HOUR);
    let (chain, tasks) = chain_after(&[("I have no bread.", at)], GameTime(2 * GameTime::DAY + 6 * GameTime::HOUR), Some(0));
    assert_eq!(cause_of(&chain, 2), Cause::NoReport);
    assert!(tasks.is_empty());
    assert!(!matches!(chain.decision_on(2), Some((Decision::Published { .. }, _))));
}

/// B01C, repeated and stale tellings: the same shortage told twice is one report and one task a day; the telling of a day four
/// mornings ago is no cause now.
#[test]
fn a_repeated_telling_is_one_report_and_a_stale_one_is_none() {
    use crate::chain::cause::Cause;
    let first = GameTime(GameTime::DAY + GameTime::HOUR);
    let again = GameTime(GameTime::DAY + 2 * GameTime::HOUR);
    let now = GameTime(2 * GameTime::DAY + 6 * GameTime::HOUR);
    let (chain, tasks) = chain_after(&[("I have no bread.", first), ("I have no bread.", again)], now, None);
    assert_eq!(cause_of(&chain, 2), Cause::Told);
    assert_eq!(chain.log.iter().filter(|e| matches!(e.1, Event::Reported(Measure::Food, _))).count(), 1, "one report a day for the same shortage");
    assert_eq!(tasks.len(), 1, "one task");
    let stale = GameTime(5 * GameTime::DAY + 6 * GameTime::HOUR);
    let (old, tasks) = chain_after(&[("I have no bread.", first)], stale, None);
    assert_eq!(cause_of(&old, 5), Cause::NoReport, "told four mornings ago");
    assert!(tasks.is_empty());
}

/// B01C, a corrected telling and a later recovery, over two mornings: the first day's telling makes the task; the next day the
/// leader is told the bread is there, nothing is measured, and the people say all is well (85), which is a recovery and not a
/// telling, makes no new task, and lets an open task lapse.
#[test]
fn a_corrected_telling_ends_in_a_recovery_and_not_in_a_second_task() {
    use crate::chain::cause::{Cause, Decision};
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    let (leader, speaker) = leader_and_a_speaker(&chain, &world);
    let rep = LivingReport::default();
    soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY + GameTime::HOUR)));
    chain.morning(GameTime(GameTime::DAY + 6 * GameTime::HOUR), &world, &mut life, &mut soc, &mut board, &rep);
    assert_eq!(cause_of(&chain, 1), Cause::Told);
    let task = chain.lead.leader.tasks().iter().find(|t| t.cause.measure == Measure::Food).expect("the first morning's task").id;
    soc.minds.learn_held(leader, told_line(leader, speaker, "I have bread.", GameTime(2 * GameTime::DAY + GameTime::HOUR)));
    chain.morning(GameTime(2 * GameTime::DAY + 6 * GameTime::HOUR), &world, &mut life, &mut soc, &mut board, &rep);
    let day2 = chain.cause_on(2, Measure::Food);
    assert_eq!((day2.cause, day2.value), (Cause::Recovery, Some(85)), "{day2:?}");
    assert_eq!(chain.lead.leader.tasks().iter().filter(|t| t.cause.measure == Measure::Food).count(), 1, "no second task");
    assert!(matches!(chain.decision_on(2), Some((Decision::Calm { value: 85, .. }, _))), "{:?}", chain.decision_on(2));
    let state = chain.lead.leader.task(task).map(|t| t.state);
    assert!(matches!(state, Some(TaskState::Lapsed(_)) | Some(TaskState::Taken(_))), "an open task lapses when the cause is gone; one already taken goes on: {state:?}");
}

/// B01C, what the single morning of each entry makes of the minutes around 06:00: the morning runs once, at 06:00, whether the
/// town is stepped by a minute or by a jump across 05:59 to 06:01, and both entries (`Chain::morning` and `set_morning` then
/// `day`) give the same choice. (Both game entries reach `Chain::day` only from the timeline's morning, once a day.)
#[test]
fn the_cause_of_the_morning_is_the_same_in_one_jump_and_by_minutes_across_six() {
    for by_minutes in [false, true] {
        let heard_at = at(1, 2);
        let mut r = run(2, 0, false);
        let (leader, _) = leader_and_a_speaker(&r.chain, &r.world);
        let line = heard(&r.soc.minds, "I have no bread.", leader, player(&r.world), heard_at).expect("kept");
        take_in_heard(&mut r.soc.minds, leader, line, heard_at);
        let mut sim = Sim::new(r.world.clone());
        sim.advance(u32::try_from(at(1, 5).0 + 59 * GameTime::MINUTE - sim.now().0).unwrap());
        assert_eq!((sim.now().hour(), sim.now().minute()), (5, 59));
        let mut d = Mornings { sim, run: &mut r };
        let mut left = 2 * GameTime::MINUTE as u32;
        while left > 0 {
            let step = if by_minutes { left.min(GameTime::MINUTE as u32) } else { left };
            assert!(crate::advance(&mut d, step));
            left -= step;
        }
        assert_eq!((d.sim.now().hour(), d.sim.now().minute()), (6, 1));
        let days: Vec<u32> = r.chain.causes.iter().map(|c| c.0).collect();
        assert_eq!(days, vec![day_number(1)], "one morning, on the first day, by minutes {by_minutes}: {:?}", r.chain.causes);
        assert_eq!(r.chain.cause_on(day_number(1), Measure::Food).cause, crate::chain::cause::Cause::Told, "by minutes {by_minutes}");
    }
}
