use know::fx::GistForms;
use super::*;

/// Plays a fixed script: walk around, speed time up, frighten the square, talk.
fn play(seed: u64) -> Game {
    let mut g = Game::new(&Params { seed, ..Params::default() }, 32);
    let script = [
        (Key::WalkRight, 90),
        (Key::WalkDown, 60),
        (Key::Dev4, 400),
        (Key::Dev3, 200),
        (Key::WalkLeft, 120),
        (Key::Confirm, 30),
        (Key::Cancel, 30),
        (Key::WalkUp, 90),
    ];
    for (key, frames) in script {
        g.key(key, true);
        for _ in 0..frames {
            g.step();
        }
        g.key(key, false);
    }
    g
}

fn hold_for(g: &mut Game, key: Key, frames: u32) {
    g.key(key, true);
    for _ in 0..frames {
        g.step();
    }
    g.key(key, false);
}

#[test]
fn w_a_s_d_walk_and_the_arrows_do_not() {
    for (letter, arrow) in [(Key::WalkRight, Key::Right), (Key::WalkLeft, Key::Left), (Key::WalkUp, Key::Up), (Key::WalkDown, Key::Down)] {
        let (mut a, mut b) = (Game::new(&Params::default(), 32), Game::new(&Params::default(), 32));
        let start = (a.x, a.y);
        hold_for(&mut a, letter, 20);
        hold_for(&mut b, arrow, 20);
        assert_eq!((b.x, b.y), start, "{arrow:?} walked");
        if letter == Key::WalkRight {
            assert_ne!((a.x, a.y), start, "the player did not move");
        }
    }
}

#[test]
fn t_talks_to_a_person_in_reach_and_does_nothing_otherwise() {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    g.sim.advance(6 * 3600);
    let who = (0..g.sim.bodies().len() as u32).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside.is_none() && g.with_player(*p)).expect("somebody outdoors");
    (g.x, g.y) = g.feet(who);
    assert_eq!(g.nearest(), Some(who));
    g.key(Key::Talk, true);
    g.key(Key::Talk, false);
    assert!(g.conv.is_some(), "no talk opened");

    let mut alone = Game::new(&Params::default(), 32);
    assert!(alone.nearest().is_none());
    let mut waited = Game::new(&Params::default(), 32);
    alone.key(Key::Talk, true);
    alone.key(Key::Talk, false);
    for _ in 0..10 {
        alone.step();
        waited.step();
    }
    assert!(alone.conv.is_none());
    assert_eq!(alone.hash(), waited.hash());
}

#[test]
fn p_opens_the_people_page_and_h_toggles_hints_without_touching_the_hash() {
    let mut g = Game::new(&Params::default(), 32);
    let before = g.hash();
    g.key(Key::Hints, true);
    g.key(Key::Hints, false);
    assert!(!g.hints_on);
    assert_eq!(g.hash(), before);
    g.key(Key::Hints, true);
    assert!(g.hints_on);
    g.key(Key::Page(2), true);
    g.key(Key::Page(2), false);
    assert_eq!(g.focus.holder(), crate::focus::Holder::Book);
    assert_eq!(crate::book::SECTIONS[g.book.section], "People");
    g.key(Key::Page(3), true);
    assert_eq!(crate::book::SECTIONS[g.book.section], "Requests");
    g.key(Key::Cancel, true);
    assert_eq!(g.focus.holder(), crate::focus::Holder::World);
}

#[test]
fn the_same_seed_and_inputs_give_the_same_session() {
    assert_eq!(play(3).hash(), play(3).hash());
    assert_ne!(play(3).hash(), play(4).hash());
}

#[test]
fn the_player_starts_on_walkable_ground_and_stays_on_it() {
    for seed in 1..8 {
        let start = Game::new(&Params { seed, ..Params::default() }, 32);
        assert!(!start.blocked(start.x, start.y), "seed {seed} at the start");
        let end = play(seed);
        assert!(!end.blocked(end.x, end.y), "seed {seed} at the end");
    }
}

#[test]
fn people_are_heard_within_a_game_day() {
    let mut g = Game::new(&Params::default(), 32);
    g.pace = 60;
    let mut heard = 0;
    for _ in 0..1440 {
        let before = g.bubbles.len();
        g.step();
        heard += g.bubbles.len().saturating_sub(before);
    }
    assert!(heard > 0, "nobody said anything near the square in a whole day");
}

use talk::{Act, Move, Tone};

/// The demo town at noon.
fn noon() -> Game {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    g.sim.advance(6 * 3600);
    g
}

fn outdoors(g: &Game) -> Vec<PersonId> {
    (0..g.sim.bodies().len() as u32).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside.is_none()).collect()
}

/// Opens a talk with the first person outdoors and makes three moves.
fn three_moves() -> Game {
    let mut g = noon();
    let who = outdoors(&g)[0];
    g.begin_talk(who);
    g.make_move(Act::Ask, Tone::Plain, None);
    g.make_move(Act::Praise, Tone::Warm, None);
    let told = g.soc.minds.beliefs(g.player).first().map(|b| b.claim);
    g.make_move(Act::Tell, Tone::Plain, told);
    g
}

#[test]
fn a_scripted_talk_ends_in_the_same_state_twice() {
    let start = noon().hash();
    let (a, b) = (three_moves(), three_moves());
    assert_eq!(a.hash(), b.hash());
    assert_ne!(a.hash(), start);
    assert!(!a.log.is_empty() && a.conv.as_ref().unwrap().talk.exchanges() >= 2);
}

#[test]
fn a_talk_never_passes_six_exchanges() {
    let mut g = noon();
    let who = outdoors(&g)[1];
    g.begin_talk(who);
    for _ in 0..10 {
        g.make_move(Act::Praise, Tone::Warm, None);
    }
    let conv = g.conv.as_ref().unwrap();
    assert!(conv.talk.exchanges() <= 6);
    assert_eq!(conv.stage, crate::converse::Stage::Over);
}

#[test]
fn an_overhearer_changes_their_mind() {
    let mut g = noon();
    let people = outdoors(&g);
    let (who, near) = (people[0], people[1]);
    let claim = world::social::deed("Give", near, world::Who::Person(who), world::Stuff::Item(7), g.place_here(), 0);
    g.soc.minds.learn(g.player, Belief { claim, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 });
    g.begin_talk(who);
    let before = (g.soc.minds.beliefs(near).len(), g.soc.minds.relation(near, g.player));
    let mv = Move { actor: g.player, target: who, act: Act::Gossip, tone: Tone::Plain, topic: Some(know::claim::Claim::from_gist(&claim)) };
    assert!(g.exchange_with(mv, &[(near, 0)], None));
    let after = (g.soc.minds.beliefs(near).len(), g.soc.minds.relation(near, g.player));
    assert_ne!(before, after);
    assert!(g.soc.minds.holds(near, &claim).is_some());
    assert!(g.marks.iter().any(|m| m.0 == near));
}

#[test]
fn two_people_asked_about_a_third_differ_somewhere() {
    let g = noon();
    let n = g.sim.bodies().len() as u32;
    // For some third person, two others stand differently toward them.
    let differs = (0..n).any(|c| {
        let views: Vec<_> = (0..n).filter(|&a| a != c).map(|a| g.soc.minds.relation(PersonId(a), PersonId(c))).collect();
        views.iter().any(|v| v.liking > 20) && views.iter().any(|v| v.liking < -10)
    });
    assert!(differs);
}

#[test]
fn keys_open_a_talk_with_the_person_in_reach() {
    let mut g = noon();
    let who = outdoors(&g)[0];
    let (x, y) = g.feet(who);
    // Stand where they stand.
    g.x = x;
    g.y = y;
    assert_eq!(g.target(), Some(Target::Person(who)));
    g.key(Key::Confirm, true);
    assert!(g.offer.is_some());
    g.key(Key::Confirm, true);
    assert!(g.conv.is_some());
    // Back at the top of the menu takes leave, and the talk is over.
    g.key(Key::Cancel, true);
    assert_eq!(g.conv.as_ref().unwrap().stage, crate::converse::Stage::Over);
}

#[test]
fn offers_list_only_what_check_allows() {
    let mut g = noon();
    g.soc.goods[g.player.index()].add(Item::Meat, 1);
    let who = outdoors(&g)[0];
    let them = g.tile_of(who);
    let size = g.sim.world().map.size();
    let free: Vec<Pos> = (0..size).flat_map(|y| (0..size).map(move |x| Pos::new(x, y))).filter(|&t| g.standable(t)).collect();
    // The check's reach is the square of one tile around the person (as `town::handle` has it).
    let at = |d: i32| *free.iter().find(|t| (t.x - them.x).abs().max((t.y - them.y).abs()) == d).expect("a free tile");
    // Two tiles off, the person is in the pointer's reach but not the check's: no cut is offered.
    let far = at(2);
    g.place_player(&format!("{},{}", far.x, far.y));
    assert!(!g.offers(Target::Person(who)).contains(&Offer::Give));
    // One tile off, the check allows the gift and the menu lists it.
    let near = at(1);
    g.place_player(&format!("{},{}", near.x, near.y));
    assert!(g.offers(Target::Person(who)).contains(&Offer::Give));
}
