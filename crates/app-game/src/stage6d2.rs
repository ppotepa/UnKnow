//! Scripted plays of stage 6, packet D2, without a window: the board as the
//! town's exchange, and a request taken up with its author, done and paid.

use crate::game::Game;
use crate::Options;
use chronicle::{Event, Kind, Log};
use kernel::{EventId, PersonId};
use town::{Answer, Section};
use world::items::Item;

/// The town of seed 3 at noon of the first day, with its chronicle kept.
fn noon3() -> Game {
    let o = Options {
        seed: 3, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 0, mute: true, dev: false,
        keys: String::new(), board: crate::board::DEFAULT_SIZE, at: String::new(), record: None, log: None, no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false, living: None, road: false,
    };
    crate::session_old(&o, true)
}

/// Lets `minutes` of game time pass, a minute a frame.
fn wait(g: &mut Game, minutes: u32) {
    g.pace = 60;
    for _ in 0..minutes {
        g.step();
    }
    g.pace = 1;
}

/// Every line of the chronicle so far, read back.
fn log_of(g: &Game) -> Log {
    Log::read(&g.journal.lines_from(0).join("\n")).expect("a chronicle")
}

/// True when `id` follows from `from` by a chain of causes.
fn descends(log: &Log, id: EventId, from: EventId) -> bool {
    let mut stack = vec![id];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(e) = stack.pop() {
        if e == from {
            return true;
        }
        if e.0 < from.0 || !seen.insert(e.0) {
            continue;
        }
        stack.extend(log.causes_of(e));
    }
    false
}

/// The last event of a kind whose text passes `wanted`.
fn last(log: &Log, kind: Kind, wanted: impl Fn(&str) -> bool) -> Option<&Event> {
    log.events().iter().rev().find(|e| e.kind == kind && wanted(&e.text))
}

/// Stands the player on a person, so that they are in reach.
fn stand_by(g: &mut Game, who: PersonId) {
    let (x, y) = g.feet(who);
    (g.x, g.y) = (x, y);
}

/// The town's open request for the boar, once someone has walked to the board with it.
fn boar_request(g: &mut Game) -> u32 {
    for _ in 0..12 {
        if let Some(r) = g.life.requests().iter().find(|r| r.open()) {
            return r.id;
        }
        wait(g, 30);
    }
    panic!("no request went up");
}

/// Chooses the first row of the talk's menu whose label passes `wanted`.
fn choose(g: &mut Game, wanted: impl Fn(&str) -> bool) {
    let rows = g.menu();
    let i = rows.iter().position(|r| wanted(&r.label)).unwrap_or_else(|| panic!("no such row in {:?}", rows.iter().map(|r| r.label.clone()).collect::<Vec<_>>()));
    for _ in 0..i {
        crate::feed(g, "Down");
    }
    crate::feed(g, "Z");
}

/// The four tiles beside a tile.
fn neighbours(p: world::Pos) -> Vec<world::Pos> {
    vec![world::Pos::new(p.x + 1, p.y), world::Pos::new(p.x - 1, p.y), world::Pos::new(p.x, p.y + 1), world::Pos::new(p.x, p.y - 1)]
}

/// The player walks to the board, opens it, turns to the requests and reads the first.
fn read_request(g: &mut Game) {
    crate::feed(g, "|@board|Z,Z,Right,Right,Z,X");
}

/// The player reads the request on the board, finds its author and offers
/// to do it for `ask` coins, or for the reward posted. Gives the author.
fn offer(g: &mut Game, id: u32, ask: Option<u16>) -> PersonId {
    read_request(g);
    let author = g.life.request(id).unwrap().author;
    stand_by(g, author);
    g.begin_talk(author);
    choose(g, |l| l.starts_with("Take up:"));
    match ask {
        None => choose(g, |l| l.starts_with("Do it for")),
        Some(n) => choose(g, |l| l == format!("Ask for {n} coins")),
    }
    author
}

/// Closes the talk: take leave, then close.
fn leave(g: &mut Game) {
    for _ in 0..4 {
        if g.conv.is_none() {
            return;
        }
        crate::feed(g, "X");
    }
}

/// Arms the player with a spear and a coat, and strikes the boar until it
/// falls, standing beside it each time; heals between strikes, for the test.
fn kill_boar(g: &mut Game) {
    let me = g.player.index();
    g.soc.goods[me].add(Item::Spear, 1);
    g.soc.goods[me].add(Item::Coat, 1);
    g.soc.goods[me].wielded = Some(Item::Spear);
    g.soc.goods[me].worn = Some(Item::Coat);
    for _ in 0..30 {
        let Some(boar) = g.beasts.iter().find(|b| b.alive && b.beast == overmind::Beast::Boar).copied() else { return };
        let world = g.sim.world();
        let spot = world.wild.iter().copied().chain(neighbours(boar.at)).filter(|p| p.steps_to(boar.at) == 1 && world.map.walkable(*p)).min_by_key(|p| (p.y, p.x));
        let spot = spot.expect("a tile beside the boar");
        g.place_player(&format!("{},{}", spot.x, spot.y));
        g.soc.health[me] = 90;
        crate::feed(g, "Z,Z");
    }
    panic!("the boar never fell");
}

#[test]
fn the_first_morning_has_one_request_for_the_boar_with_its_backers_and_the_board_shows_it() {
    let mut g = noon3();
    let id = boar_request(&mut g);
    wait(&mut g, 120);
    let r = g.life.request(id).unwrap().clone();
    assert_eq!(g.life.requests().len(), 1, "one request, not one for each who wished it");
    assert!(r.backers.len() >= 3, "{:?}", r.backers);
    assert_eq!(r.reward(), r.backers.iter().map(|b| b.1).sum::<u16>());
    // The board shows it under requests, with every backer and the summed reward.
    g.open_tab(2);
    let shown = g.board.shown(Section::Requests);
    assert_eq!(shown.len(), 1);
    let note = &g.board.notes[shown[0]];
    assert_eq!((note.author, note.reward, note.backers.len()), (Some(r.author), r.reward(), r.backers.len() - 1));
    assert!(note.text.contains(&format!("Reward: {} coins", r.reward())), "{}", note.text);
    // Each backing follows from the backer's own wish and from the entry it backs.
    let log = log_of(&g);
    let entry = last(&log, Kind::Board, |t| t.contains(" requests about:wants(")).expect("the entry");
    let backs: Vec<&Event> = log.events().iter().filter(|e| e.kind == Kind::Op && e.text.starts_with("BACK ")).collect();
    assert_eq!(backs.len(), r.backers.len() - 1);
    for b in backs {
        let causes = log.causes_of(b.id);
        assert!(causes.contains(&entry.id), "{}", b.text);
        assert!(causes.iter().any(|c| log.get(*c).is_some_and(|e| e.kind == Kind::Intent && e.text.contains(" request wants("))), "{}", b.text);
    }
}

#[test]
fn a_request_taken_up_done_and_known_is_paid_by_its_backers_and_comes_down() {
    let mut g = noon3();
    let id = boar_request(&mut g);
    wait(&mut g, 60);
    let author = offer(&mut g, id, None);
    let terms = *g.life.request(id).unwrap().terms_of(g.player).unwrap();
    assert_eq!(terms.answer, Answer::Agree, "{}", g.conv.as_ref().unwrap().line);
    assert!(g.request_entries(400).iter().any(|e| e.lines.iter().any(|l| l.0.contains("You agreed with"))));
    leave(&mut g);
    let coins = g.soc.goods[g.player.index()].coins;
    kill_boar(&mut g);
    // Back in town, the player tells the author of the kill.
    stand_by(&mut g, author);
    g.begin_talk(author);
    choose(&mut g, |l| l == "Tell");
    choose(&mut g, |l| l == "tell");
    choose(&mut g, |l| l.to_lowercase().contains("boar") && l.contains("kill"));
    choose(&mut g, |l| l == "plain");
    leave(&mut g);
    wait(&mut g, 10);
    let r = g.life.request(id).unwrap().clone();
    assert!(r.done.is_some(), "{:?}", r);
    assert_eq!(r.terms_of(g.player).unwrap().answer, Answer::Paid);
    assert!(g.soc.goods[g.player.index()].coins >= coins + terms.reward as u32 - 1);
    assert!(g.board.notes.iter().all(|n| n.source != town::Source::Request(id)), "the entry came down");
    // The chain in the chronicle: the payments follow from the request done,
    // which follows from the agreement and from the kill; the entry came down because of it.
    let log = log_of(&g);
    let agree = last(&log, Kind::Op, |t| t.starts_with("AGREE ") && t.contains(" you ")).expect("the agreement");
    let takeup = last(&log, Kind::Op, |t| t.starts_with("TAKEUP you ")).expect("the offer");
    let key = log.causes_of(takeup.id).into_iter().find(|c| log.get(*c).is_some_and(|e| e.kind == Kind::Key)).expect("a key");
    let kill = last(&log, Kind::Deed, |t| t.starts_with("you strike boar killed")).expect("the kill");
    let done = last(&log, Kind::Op, |t| t.starts_with("DONE ") && t.contains("by:you")).expect("done");
    assert!(descends(&log, done.id, agree.id) && descends(&log, agree.id, key) && descends(&log, done.id, kill.id), "{}", done.text);
    let pays: Vec<&Event> = log.events().iter().filter(|e| e.kind == Kind::Op && e.text.starts_with("PAY ") && e.text.contains(" you ") && log.causes_of(e.id).contains(&done.id)).collect();
    assert_eq!(pays.len(), r.backers.len(), "each backer pays");
    let down = last(&log, Kind::Board, |t| t.starts_with("down ") && t.ends_with("why:done")).expect("the entry came down");
    assert!(log.causes_of(down.id).contains(&done.id));
    assert!(log.check().is_empty(), "{:?}", log.check());
}

/// Packet 3S10: the reward is a payment in the ledger, backer to taker, and nothing else is written.
#[test]
fn a_request_reward_is_paid_through_the_ledger() {
    let mut g = noon3();
    g.enable_living();
    g.life.one_purse(&mut g.soc);
    let id = boar_request(&mut g);
    wait(&mut g, 60);
    let author = offer(&mut g, id, None);
    leave(&mut g);
    kill_boar(&mut g);
    stand_by(&mut g, author);
    g.begin_talk(author);
    choose(&mut g, |l| l == "Tell");
    choose(&mut g, |l| l == "tell");
    choose(&mut g, |l| l.to_lowercase().contains("boar") && l.contains("kill"));
    choose(&mut g, |l| l == "plain");
    leave(&mut g);
    wait(&mut g, 10);
    assert!(g.life.request(id).unwrap().done.is_some());
    assert!(crate::purse_tests::pays(&g, town::purse::WHY_REWARD) > 0, "the reward is a payment");
    assert_eq!(crate::purse_tests::unmatched(&g), 0);
}

#[test]
fn an_author_who_distrusts_the_player_declines() {
    let mut g = noon3();
    let id = boar_request(&mut g);
    let author = g.life.request(id).unwrap().author;
    g.soc.minds.adjust(author, g.player, 10, -20, -50);
    offer(&mut g, id, None);
    assert_eq!(g.life.request(id).unwrap().terms_of(g.player).unwrap().answer, Answer::Decline);
    let log = log_of(&g);
    let no = last(&log, Kind::Op, |t| t.starts_with("DECLINE ") && t.ends_with(" you r1")).expect("the refusal");
    let offered = last(&log, Kind::Op, |t| t.starts_with("TAKEUP you ")).expect("the offer");
    assert_eq!(log.causes_of(no.id), [offered.id]);
    assert!(g.request_entries(400).iter().any(|e| e.lines.iter().any(|l| l.0.contains("would not have you"))));
    assert!(g.menu().iter().all(|r| !r.label.starts_with("Take up:")), "no second try");
}

#[test]
fn a_trusted_and_armed_player_bargains_the_reward_up() {
    let mut g = noon3();
    let id = boar_request(&mut g);
    let r = g.life.request(id).unwrap().clone();
    g.soc.minds.adjust(r.author, g.player, 30, 40, 40);
    g.soc.goods[r.author.index()].coins += 40;
    let me = g.player.index();
    g.soc.goods[me].add(Item::Spear, 1);
    g.soc.goods[me].wielded = Some(Item::Spear);
    let n = r.reward();
    let ask = n + (n / 4).max(2);
    offer(&mut g, id, Some(ask));
    let t = *g.life.request(id).unwrap().terms_of(g.player).unwrap();
    let reward = match t.answer {
        Answer::Agree => t.reward,
        Answer::Counter => {
            choose(&mut g, |l| l.starts_with("Accept "));
            g.life.request(id).unwrap().terms_of(g.player).unwrap().reward
        }
        other => panic!("{other:?}"),
    };
    assert!(reward > n, "{reward} > {n}");
    assert_eq!(g.life.request(id).unwrap().terms_of(g.player).unwrap().answer, Answer::Agree);
    let log = log_of(&g);
    assert!(last(&log, Kind::Op, |t| (t.starts_with("AGREE ") || t.starts_with("ACCEPT ")) && t.ends_with(&format!("reward:{reward}"))).is_some());
}

#[test]
fn a_false_claim_of_the_kill_is_found_out_and_costs_trust() {
    let mut g = noon3();
    let id = boar_request(&mut g);
    let author = offer(&mut g, id, None);
    leave(&mut g);
    let trust = g.soc.minds.relation(author, g.player).trust;
    g.begin_talk(author);
    choose(&mut g, |l| l == "Tell");
    choose(&mut g, |l| l == "tell");
    choose(&mut g, |l| l == "I killed the boar");
    choose(&mut g, |l| l == "plain");
    leave(&mut g);
    wait(&mut g, 10);
    let r = g.life.request(id).unwrap();
    assert!(r.open() && r.done.is_none(), "nothing is paid for a kill that did not happen");
    assert!(g.soc.minds.relation(author, g.player).trust < trust);
    let log = log_of(&g);
    let told = last(&log, Kind::Move, |t| t.contains("kill(agent:you patient:boar")).expect("the claim");
    let lie = last(&log, Kind::Op, |t| t.starts_with("REMEMBER ") && t.contains("lie(agent:you")).expect("the lie remembered");
    assert!(descends(&log, lie.id, told.id));
    assert!(log.events().iter().all(|e| !(e.kind == Kind::Op && e.text.starts_with("PAY ") && e.text.contains(" you "))));
}

#[test]
fn the_same_play_gives_the_same_chronicle_twice() {
    let play = || {
        let mut g = noon3();
        let id = boar_request(&mut g);
        let author = offer(&mut g, id, None);
        leave(&mut g);
        kill_boar(&mut g);
        stand_by(&mut g, author);
        wait(&mut g, 30);
        (g.journal.lines_from(0).join("\n"), g.hash())
    };
    let (a, b) = (play(), play());
    assert_eq!(a, b);
    assert!(a.0.contains(" TAKEUP you "));
}
