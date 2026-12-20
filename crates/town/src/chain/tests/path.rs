//! Card S04: a line the player types, through the hearing the game uses (`Engine::analyze`, then
//! `hear::normalise_line` with the listener's trust, then `hear::take_in_heard`), to the leader's Food report and
//! task. Nothing here sets the evidence or the confidence of a line: they come out of the hearing. Written without a
//! run: none of these has been run yet.

use super::*;
use crate::hear::{normalise_line, take_in_heard, Heard, Hearing};
use lingua::english::{Engine, LanguageContext, LanguageEngine};

/// The player's person: one past the town's people, as the game numbers them.
fn player(world: &World) -> PersonId {
    PersonId(world.people.len() as u32)
}

/// What `listener` makes of `text` typed by `speaker` at `at`, the way the speech router hands a line to the hearing
/// (wide, listening 100, the trust the listener has of the speaker). None when the reader finds nothing in it or the
/// hearing refuses it.
fn heard(minds: &know::Minds, text: &str, listener: PersonId, speaker: PersonId, at: GameTime) -> Option<Heard> {
    let reading = Engine.analyze(text, &LanguageContext::everything()).readings.into_iter().next()?;
    let known = |_: &str| -> Option<PersonId> { None };
    let h = Hearing { listener, speaker, trust: minds.relation(listener, speaker).trust, now: at, known: &known, likely: None };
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
    let reading = Engine.analyze(text, &LanguageContext::everything()).readings.into_iter().next();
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

/// The days of the leader's Food reports when "I have no bread." is heard at `heard_at` and the town runs through
/// `timeline::advance` to one minute past 06:00 of day 4, in one jump or a minute at a time.
fn food_report_days(heard_at: GameTime, by_minutes: bool) -> Vec<u32> {
    let mut r = run(2, 0, false);
    let (leader, _) = leader_and_a_speaker(&r.chain, &r.world);
    let line = heard(&r.soc.minds, "I have no bread.", leader, player(&r.world), heard_at).expect("the hearing keeps the line");
    take_in_heard(&mut r.soc.minds, leader, line, heard_at);
    let mut sim = Sim::new(r.world.clone());
    sim.advance(u32::try_from(heard_at.0 - sim.now().0).expect("the line is heard after the start"));
    let end = GameTime(4 * GameTime::DAY + 6 * GameTime::HOUR + GameTime::MINUTE);
    let mut d = Mornings { sim, run: &mut r };
    let mut left = u32::try_from(end.0 - d.sim.now().0).expect("a few days");
    while left > 0 {
        let step = if by_minutes { left.min(GameTime::MINUTE as u32) } else { left };
        assert!(crate::advance(&mut d, step), "nobody breaks in");
        left -= step;
    }
    assert_eq!(d.sim.now(), end);
    r.chain.log.iter().filter(|e| matches!(e.1, Event::Reported(Measure::Food, _))).map(|e| e.0).collect()
}

/// S43 through the timeline: the morning `timeline::advance` calls at 06:00 measures the age of a told shortage from
/// 06:00, in either way of stepping time. Heard on day 1 at 02:00, it is 76 hours old on day 4 at 06:00 and not
/// reported then; heard on day 1 at 06:00 it is exactly 72 hours old and still is. Both ways give the same log.
#[test]
fn the_morning_of_the_timeline_ages_a_told_shortage_from_six_in_one_jump_and_by_minutes() {
    let hours = |h: u64| h * GameTime::HOUR;
    for (heard_at, on_day_four) in [(GameTime(GameTime::DAY + hours(2)), false), (GameTime(GameTime::DAY + hours(6)), true)] {
        let jump = food_report_days(heard_at, false);
        let minutes = food_report_days(heard_at, true);
        println!("heard at {heard_at:?}: Food reports on days {jump:?} (one jump), {minutes:?} (by minutes)");
        assert_eq!(jump, minutes, "the same mornings whatever the step");
        assert!(jump.iter().any(|&d| d < 4), "reported on a morning under three days: {jump:?}");
        assert_eq!(jump.contains(&4), on_day_four, "day 4 at 06:00, heard at {heard_at:?}: {jump:?}");
    }
}
