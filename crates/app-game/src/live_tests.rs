//! Tests of packet LIVE: the world runs while a talk is open, and the person addressed
//! waits for a time that follows from who they are (`town::wait`).

use crate::game::Game;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

/// The rows of `docs/ui-baseline/digests.csv`: seed, mode, script and the printed line.
fn baseline() -> Vec<(String, String, String, String)> {
    let csv = include_str!("../../../docs/ui-baseline/digests.csv");
    csv.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let cells: Vec<String> = l.split("\",\"").map(|c| c.trim_matches('"').to_string()).collect();
            (cells[0].clone(), cells[1].clone(), cells[2].clone(), cells[3].clone())
        })
        .collect()
}

fn scripted(seed: &str, mode: &str, script: &str) -> Game {
    let o = crate::parse_options(&args(&["--seed", seed, "--demo", mode, "--scenario", script]));
    crate::try_play_in(&o, crate::screen::Screen::split()).expect("scripted play")
}

/// No script of the baseline opens a talk, so each keeps the digest BASE recorded.
/// With UPDATE_GOLDEN=1 the file is rewritten from what the run gives.
#[test]
fn every_baseline_row_that_never_talks_keeps_its_digest() {
    let rows = baseline();
    assert_eq!(rows.len(), 21);
    let mut csv = String::from("\"seed\",\"mode\",\"script\",\"line\"\n");
    for (seed, mode, script, line) in rows {
        let g = scripted(&seed, &mode, &script);
        let got = g.winter_summary();
        if !golden::updating() {
            assert_eq!(got, line, "{seed} {mode} {script}");
        }
        csv.push_str(&format!("\"{seed}\",\"{mode}\",\"{script}\",\"{got}\"\n"));
    }
    golden::check_at("docs/ui-baseline/digests.csv", &csv);
}

use crate::lines::{Source, Thread};
use kernel::PersonId;
use platform::Key;
use town::wait::Mood;

/// The register's rows down to "Go back to town", then the ring's offer, then the talk.
const TALK: &str = "Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z";
/// Ask what is new, in plain words: the group, the topic, the tone.
const ASK: &str = "Z,Z,Z";

/// The demo evening of seed 1 with a talk open, its chronicle kept when `logged`.
fn talking(logged: bool) -> (Game, PersonId) {
    let o = crate::parse_options(&args(&["--seed", "1", "--demo", "evening"]));
    let mut g = crate::session(&o, logged);
    crate::feed(&mut g, TALK);
    let who = g.conv.as_ref().expect("the keys open a talk").who;
    assert!(g.life.waiting().is_some_and(|w| w.who == who && w.mood == Mood::Attending), "the one greeted waits");
    assert!(g.sim.held(who), "and stands where they are");
    (g, who)
}

/// Steps frames with no key until `done`, at most `limit` frames. Gives the frames taken.
fn wait_until(g: &mut Game, limit: u32, done: impl Fn(&Game) -> bool) -> u32 {
    for n in 0..limit {
        if done(g) {
            return n;
        }
        g.step();
    }
    panic!("not reached in {limit} frames");
}

/// The whole chronicle so far, ended.
fn chronicle(g: &mut Game) -> String {
    g.jot_end();
    g.journal.lines_from(0).iter().map(|l| if l.ends_with('\n') { l.clone() } else { format!("{l}\n") }).collect()
}

#[test]
fn a_person_kept_past_their_patience_leaves_and_the_player_sees_why() {
    let (mut g, who) = talking(true);
    let length = g.life.waiting().unwrap().length;
    assert!(crate::side::composer::note(&g).starts_with("They are listening."));
    let began = g.sim.now();
    // The world goes on at the talk's pace: six frames to a game second.
    let frames = wait_until(&mut g, 10 * length, |g| g.life.waiting().is_some_and(|w| w.mood == Mood::Restless));
    assert!(crate::side::composer::note(&g).starts_with("They glance away."));
    assert_eq!(g.sim.now().since(began), (length * 60 / 100) as u64);
    assert!(frames / 6 >= length * 60 / 100 - 1, "{frames} frames for a restless mark at {}", length * 60 / 100);
    wait_until(&mut g, 10 * length, |g| g.conv.is_none());
    assert_eq!(g.sim.now().since(began), length as u64, "they leave when the wait runs out");
    assert!(g.life.waiting().is_none() && !g.sim.held(who), "they are let go");
    // The player sees it: a line in their thread, and the composer is gone.
    let last = g.lines.in_thread(Thread::Person(who)).last().expect("a line in their thread");
    assert_eq!(last.source, Source::Saw);
    assert!(last.text.ends_with("has waited long enough and walks away."), "{}", last.text);
    assert!(!crate::side::composer::talking(&g));
    // The chronicle has the leaving, caused by the player's last line to them.
    let text = chronicle(&mut g);
    let name = g.journal.name(who);
    let left = text.lines().find(|l| l.contains("OP TALK_LEFT")).expect("a TALK_LEFT line");
    assert!(left.contains(&format!("TALK_LEFT {name} you why:patience waited:{length}")), "{left}");
    let mv = text.lines().rfind(|l| l.contains(&format!("MOVE you {name} "))).expect("the greeting");
    let id = mv.split_whitespace().next().unwrap().trim_start_matches('#');
    assert!(left.contains(&format!("because:#{id}")), "{left} / {mv}");
    assert!(chronicle::Log::read(&text).unwrap().check_complete().is_empty());
    if let Ok(path) = std::env::var("LIVE_CHRONICLE") {
        std::fs::write(path, &text).unwrap();
    }
}

#[test]
fn a_quick_player_gets_an_answer_and_the_next_wait_is_shorter() {
    let (mut g, who) = talking(false);
    let length = g.life.waiting().unwrap().length;
    crate::feed(&mut g, ASK);
    let c = g.conv.as_ref().expect("the talk goes on");
    assert_eq!(c.who, who);
    assert!(c.reply.is_some_and(|a| a != talk::Act::Refuse), "{:?}", c.reply);
    let w = g.life.waiting().unwrap();
    assert_eq!((w.lines, w.mood), (1, Mood::Attending));
    assert_eq!(w.length, (length * town::wait::SHRINK / 100).max(town::wait::FLOOR));
}

#[test]
fn a_line_said_to_one_kept_waiting_is_brushed_off() {
    let (mut g, who) = talking(false);
    wait_until(&mut g, 10_000, |g| g.life.kept_waiting(who));
    crate::feed(&mut g, ASK);
    let c = g.conv.as_ref().expect("a brush-off does not end the talk");
    assert_eq!(c.reply, Some(talk::Act::Refuse));
    assert_eq!(g.life.waiting().unwrap().mood, Mood::Attending, "a line starts the wait again");
}

#[test]
fn a_held_person_is_let_go_at_the_end_of_the_talk_and_takes_up_their_round() {
    let (mut g, who) = talking(false);
    let at = g.sim.bodies()[who.index()];
    let before = g.sim.now();
    crate::feed(&mut g, "Wait:300");
    assert_eq!(g.sim.now().since(before), 50, "five desk seconds of the talk's pace");
    let still = g.sim.bodies()[who.index()];
    assert_eq!((still.x, still.y, still.moving), (at.x, at.y, false), "held where they stood");
    crate::feed(&mut g, "X");
    assert_eq!(g.conv.as_ref().map(|c| c.stage), Some(crate::converse::Stage::Over));
    assert!(g.life.waiting().is_none() && !g.sim.held(who), "the talk is over: they are let go");
    crate::feed(&mut g, "X");
    assert!(g.conv.is_none());
    // An hour later they are where a town that never saw the talk has them.
    g.catch_up_town(3600);
    let o = crate::parse_options(&args(&["--seed", "1", "--demo", "evening"]));
    let mut control = crate::session(&o, false);
    let gap = g.sim.now().since(control.sim.now()) as u32;
    control.catch_up_town(gap);
    assert_eq!(g.sim.now(), control.sim.now());
    assert_eq!(g.sim.bound_for(who), control.sim.bound_for(who));
}

#[test]
fn the_same_keys_at_the_same_frames_give_the_same_talk_with_or_without_a_chronicle() {
    let run = |logged: bool| {
        let (mut g, _) = talking(logged);
        crate::feed(&mut g, &format!("{ASK},Wait:900,{ASK},Wait:5000"));
        (g.hash(), g.sim.now(), g.conv.is_some())
    };
    let a = run(false);
    assert_eq!(a, run(false), "twice");
    assert_eq!(a, run(true), "the chronicle changes nothing");
}

#[test]
fn a_group_talk_holds_nobody_and_its_choosing_time_passes_at_the_talks_pace() {
    use crate::game::Offer;
    let mut g = Game::start(&world::Params { seed: 122, size: 44, people: 16, ..world::Params::default() }, 32, crate::journal::Journal::off());
    g.life.enable_group_conversations();
    g.catch_up_town(6 * 3600 + 70 * 60);
    g.place_player("board");
    let target = g.target().expect("the group and its board are in reach");
    let tap = |g: &mut Game, k: Key| {
        g.key(k, true);
        g.key(k, false);
    };
    tap(&mut g, Key::Confirm);
    let listen = g.offers(target).iter().position(|o| *o == Offer::Listen).expect("Listen is offered");
    for _ in 0..listen {
        tap(&mut g, Key::Down);
    }
    tap(&mut g, Key::Confirm);
    assert!(g.conv.as_ref().is_some_and(|c| c.group_id.is_some()));
    let before = g.sim.now();
    for _ in 0..60 {
        g.step();
    }
    assert_eq!(g.sim.now().since(before), 10, "a desk second of choosing is ten game seconds");
    assert!(g.life.waiting().is_none());
    assert!((0..g.sim.bodies().len() as u32).all(|p| !g.sim.held(PersonId(p))));
}

/// A demo evening that talks: back to town, greet the one in reach, ask what is new,
/// stand silent ten desk seconds, take leave, close, then finish from the register.
const TALK_SCRIPT: &str = "choose:Walk,Z,Z,Z,Z,Z,Wait:600,X,X,Tab,choose:Wait,choose:Dawn,choose:Finish";

/// The rows of `digests-live.csv`: the 21 of the baseline, unchanged, then the talks.
#[test]
fn the_live_table_keeps_the_baseline_and_its_talks_give_their_digest_twice() {
    let parse = |csv: &str| -> Vec<Vec<String>> {
        csv.lines().skip(1).filter(|l| !l.trim().is_empty()).map(|l| l.split("\",\"").map(|c| c.trim_matches('"').to_string()).collect()).collect()
    };
    let live = parse(include_str!("../../../docs/ui-baseline/digests-live.csv"));
    let old = parse(include_str!("../../../docs/ui-baseline/digests.csv"));
    let update = golden::updating(); // qa_tests rewrites digests-live.csv from its own run
    if !update {
        assert_eq!(live[..old.len()], old[..], "the baseline's rows keep their lines");
    }
    let mut seen = Vec::new();
    for seed in ["1", "2", "127"] {
        let o = crate::parse_options(&args(&["--seed", seed, "--demo", "evening"]));
        let mut g = crate::session(&o, false);
        crate::scenario::run(&mut g, "choose:Walk,Z,Z").expect("back in town, the ring offers a talk");
        assert!(g.life.waiting().is_some(), "seed {seed}: the script opens a talk");
        let line = scripted(seed, "evening", TALK_SCRIPT).winter_summary();
        assert_eq!(line, scripted(seed, "evening", TALK_SCRIPT).winter_summary(), "twice");
        seen.push(format!("\"{seed}\",\"evening\",\"{TALK_SCRIPT}\",\"{line}\""));
    }
    let talks: Vec<String> = live[old.len()..].iter().map(|r| format!("\"{}\"", r.join("\",\""))).collect();
    if !update {
        assert_eq!(talks, seen, "the talk rows of digests-live.csv:\n{}", seen.join("\n"));
    }
}
