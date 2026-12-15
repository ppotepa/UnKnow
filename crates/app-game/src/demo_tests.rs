//! Player rehearsals drive the same menu, keys and timeline as the window.
use know::fx::FrameForms;
use crate::{game::Game, parse_options, scenario, session};
use kernel::GameTime;
use platform::Key;
use town::demo::Phase;
use world::items::Item;

fn arrive(flags: &str, logged: bool) -> Game {
    let args: Vec<_> = flags.split_whitespace().map(str::to_string).collect();
    session(&parse_options(&args), logged)
}

fn play(flags: &str, script: &str, logged: bool) -> Game {
    let mut g = arrive(flags, logged);
    scenario::run(&mut g, script).unwrap();
    g
}

const EVENING: &str = "--demo evening";
const WEEK: &str = "--demo week";
const SPONSOR: &str = "choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish";
const FINISH: &str = "choose:Wait,choose:Dawn,choose:Finish";

#[test]
fn one_town_two_hosts_two_different_bench_endings() {
    let mut places = Vec::new();
    for (begin, expected) in [
        ("choose:Bread,", "Bread"), ("choose:Rent,", "Rent"), ("choose:Promise,choose:Deliver,", "Promise"),
        ("choose:Ask,choose:Share,choose:Sponsor,", "Sponsor"), ("choose:Promise,", "Missed"), ("", "Bench"),
        ("choose:Ask,choose:Share,", "Bench"),
    ] {
        let g = play(EVENING, &format!("{begin}{FINISH}"), true);
        let w = g.winter.as_ref().unwrap();
        assert_eq!(w.beds.place().is_some(), !matches!(expected, "Bench" | "Missed"));
        assert_eq!(w.outcome(), expected);
        if matches!(expected, "Sponsor" | "Bread") { places.push(w.beds.place().unwrap()); }
        assert!(g.winter_finished());
        assert_eq!(g.sim.now(), w.clock.dawn());
        let log = g.journal.lines_from(0).join("\n");
        for marker in ["BOWL_BELL", "BOWL_DAWN", "BOWL_RESULT"] { assert_eq!(log.matches(marker).count(), 1); }
    }
    assert_eq!(places.len(), 2);
    assert_ne!(places[0], places[1]);
}

#[test]
fn the_same_script_repeats_and_logging_cannot_change_the_outcome() {
    let a = play(EVENING, SPONSOR, true);
    let b = play(EVENING, SPONSOR, true);
    let c = play(EVENING, SPONSOR, false);
    assert_eq!(a.journal.lines_from(0), b.journal.lines_from(0));
    assert_eq!(a.hash(), b.hash());
    assert_eq!(a.hash(), c.hash());
    assert_eq!(c.journal.len(), 0);
}

#[test]
fn nothing_can_be_forwarded_before_it_is_known_or_from_a_distant_door() {
    let mut g = arrive(EVENING, false);
    for invalid in ["choose:Share", "choose:Sponsor", "choose:Deliver", "choose:Finish", "F3", "@board", "Z,,X"] {
        let hash = g.hash();
        assert!(scenario::run(&mut g, invalid).is_err());
        assert_eq!(hash, g.hash());
    }
    g.place_player("tavern");
    assert!(!g.at_register());
    assert!(scenario::run(&mut g, "choose:Bread").is_err());
    assert!(scenario::run(&mut g, "choose:Ask").is_err());
    assert!(g.winter_place().is_none());
    let args: Vec<_> = "--demo evening --scenario choose:Bread --at board".split_whitespace().map(str::to_string).collect();
    assert!(crate::try_play(&parse_options(&args)).is_err());
}

#[test]
fn the_same_table_can_hear_a_different_account_of_the_guest() {
    let a = play(EVENING, "choose:Bread,choose:Wait", false);
    let b = play(EVENING, "choose:Ask,choose:Share,choose:Bread,choose:Wait", false);
    assert_eq!(a.winter_place(), b.winter_place());
    assert!(!a.winter.unwrap().dinner.contains("wrote to me"));
    assert!(b.winter.unwrap().dinner.contains("wrote to me"));
}

#[test]
fn the_clock_stops_waiting_recovery_and_accelerated_steps_at_the_bell() {
    for skip in [0, 1, 2] {
        let mut g = arrive(EVENING, true);
        g.held = [false; 4];
        g.key(Key::Cancel, true);
        g.key(Key::Cancel, false);
        let deadline = g.winter.as_ref().unwrap().clock.bell;
        let left = deadline.since(g.sim.now()) as u32;
        let coins = g.soc.goods[g.player.index()].coins;
        let health = g.soc.health[g.player.index()];
        match skip {
            0 => assert!(!g.catch_up_town(left + 10_000)),
            1 => g.fall(),
            _ => { assert!(g.catch_up_town(left - 17)); g.pace = 60; g.step(); }
        }
        assert_eq!(g.sim.now(), deadline);
        assert_eq!(g.soc.goods[g.player.index()].coins, coins);
        assert_eq!(g.soc.health[g.player.index()], health);
        assert_eq!(g.winter.as_ref().unwrap().clock.phase(), Phase::Dinner);
        assert!(!g.catch_up_town(500));
        assert_eq!(g.sim.now(), deadline);
        assert!(scenario::run(&mut g, "choose:Bread").is_err());
        assert_eq!(g.journal.lines_from(0).join("\n").matches("BOWL_BELL").count(), 1);
    }
}

#[test]
fn reading_and_walking_are_free_of_commitments() {
    let mut g = arrive(EVENING, false);
    // The pack opens in the side and the world goes on as when walking away from the
    // register: opening it costs no more time than that.
    let walked = play(EVENING, "Down,Up,X", false);
    scenario::run(&mut g, "Down,Up,choose:Book").unwrap();
    assert_eq!(g.focus.holder(), crate::focus::Holder::Book);
    assert_eq!(crate::book::SECTIONS[g.book.section], "Things");
    assert_eq!(g.sim.now(), walked.sim.now());
    assert!(g.winter_place().is_none());
    scenario::run(&mut g, "X,Tab,choose:Bread").unwrap();
    assert!(g.winter_place().is_some());
    assert_eq!(g.soc.goods[g.player.index()].count(Item::Bread), 0);
    assert!(!g.winter_rows().iter().any(|r| r.0 == "Rent"));
}

#[test]
fn a_click_selects_the_same_contract_and_closes_the_same_way() {
    let mut mouse = arrive(EVENING, false);
    let keys = play(EVENING, "choose:Bread", false);
    let index = mouse.winter_rows().iter().position(|v| v.0 == "Bread").unwrap();
    // The register is a window over the world: a click in the middle of the row.
    let l = crate::windows::layout(&mouse, &pane::Font::proportional()).expect("the register's window");
    let y = l.list.y - l.scroll + l.heights[..index].iter().sum::<i32>() + l.heights[index] / 2;
    mouse.click(l.list.x + l.list.w / 2, y);
    assert_eq!(mouse.winter_place(), keys.winter_place());
    assert_eq!(mouse.sim.now(), keys.sim.now());
    assert_eq!(mouse.soc.goods, keys.soc.goods);
    mouse.right_click();
    assert!(mouse.winter_cursor().is_none());
}

#[test]
fn one_trial_is_paid_once_and_its_replacement_notice_disappears() {
    let mut g = arrive(WEEK, true);
    let job = g.shift_offer().unwrap();
    let at = g.sim.now();
    let before = g.soc.goods[g.player.index()].coins;
    let purse = g.soc.goods[job.payer.index()].coins;
    scenario::run(&mut g, "choose:Shift").unwrap();
    assert_eq!(g.sim.now(), at.plus(GameTime::HOUR));
    assert_eq!(g.soc.goods[g.player.index()].coins, before + job.wage);
    assert_eq!(g.soc.goods[job.payer.index()].coins, purse - job.wage);
    assert!(g.sim.farm_covered(job.worker, job.work, job.due.day()));
    assert!(!g.board.notes.iter().any(|n| n.source == town::Source::Hands(job.work, job.worker)));
    assert!(scenario::run(&mut g, "choose:Shift").is_err());
    scenario::run(&mut g, "choose:Noon").unwrap();
    assert!(!g.sim.farm_covered(job.worker, job.work, job.due.day()));
    assert_eq!(g.journal.lines_from(0).join("\n").matches("SHIFT_PAID").count(), 1);
    let corrected = play(WEEK, "choose:Ask,choose:Share", false);
    assert!(corrected.shift_offer().is_none());
}

#[test]
fn a_week_needs_no_shift_and_the_stranger_can_go_without_a_bed() {
    for mode in [WEEK, "--demo week --no-trial"] {
        let mut g = play(mode, FINISH, false);
        let w = g.winter.as_ref().unwrap();
        assert_eq!(w.clock.bell, GameTime(66 * GameTime::DAY + 20 * GameTime::HOUR));
        assert_eq!(g.sim.now(), w.clock.dawn());
        assert_eq!(w.outcome(), "Bench");
        let done = g.hash();
        g.step();
        assert_eq!(done, g.hash());
    }
}

#[test]
fn a_change_of_household_refunds_the_right_payer_or_keeps_the_old_bed() {
    let mut g = play(EVENING, "choose:Bread", false);
    let player = g.player.index();
    let first = g.winter_place().unwrap();
    let coins = g.soc.goods[player].coins;
    g.soc.goods[player].coins = 0;
    scenario::run(&mut g, "choose:Change,choose:Rent").unwrap();
    assert_eq!(g.winter_place(), Some(first));
    assert_eq!(g.soc.goods[player].count(Item::Bread), 0);
    g.soc.goods[player].coins = coins;
    scenario::run(&mut g, "choose:Ask,choose:Share,choose:Change,choose:Sponsor").unwrap();
    assert_ne!(g.winter_place().unwrap(), first);
    assert_eq!(g.soc.goods[player].count(Item::Bread), 1);
    let worker = g.winter.as_ref().unwrap().case.as_ref().unwrap().worker;
    let paid = g.soc.goods[worker.index()].count(Item::Bread);
    scenario::run(&mut g, "choose:Change,choose:Bread").unwrap();
    assert_eq!(g.winter_place(), Some(first));
    assert_eq!(g.soc.goods[worker.index()].count(Item::Bread), paid + 1);
}

#[test]
fn an_approach_can_be_declined_without_learning_the_warning() {
    use know::fx::Belief;
    use world::{Evidence, Frame, Ref, Verb, Where, When};
    for yes in [false, true] {
        let mut g = arrive(EVENING, true);
        let who = g.nearest().unwrap();
        let now = g.sim.now();
        let claim = Frame::new(Verb::Fright).patient(Ref::Person(who))
            .at(Where::At(g.place_here())).on(When::Day(now.day() as u32));
        g.soc.minds.learn(who, Belief { claim, evidence: Evidence::Witnessed, confidence: kernel::Unit::ONE,
            acquired: now, teller: None, via: None, hops: 0, worn: 0 });
        g.key(Key::Cancel, true);
        g.neighbour_approach();
        let pending = g.winter.as_ref().unwrap().approaches.pending().expect("a nearby speaker with a reason");
        assert!(g.soc.minds.held(g.player, &pending.subject).is_none());
        scenario::run(&mut g, if yes { "choose:Hear" } else { "choose:Refuse" }).unwrap();
        assert_eq!(g.soc.minds.held(g.player, &pending.subject).is_some(), yes);
        assert!(g.winter.as_ref().unwrap().approaches.pending().is_none());
        assert_eq!(g.conv.is_some(), yes);
    }
}

#[test]
fn one_resident_still_allows_the_bench_ending() {
    let g = play("--demo evening --people 1", FINISH, true);
    assert_eq!(g.winter.as_ref().unwrap().outcome(), "Bench");
    assert!(g.winter_finished());
}
