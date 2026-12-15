//! Scripted plays of stage 3 without a window: the board, the hunt, and who
//! comes to know of it.

use know::fx::FrameForms;
use crate::game::Game;
use kernel::PersonId;
use overmind::Beast;
use talk::{Act, Tone};
use world::items::Item;
use world::social::incident;
use world::{About, Evidence, Frame, Params, PlaceKind, Pos, Ref, Skill, Verb};

/// The demo town at noon of the first day.
fn noon() -> Game {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    g.sim.advance(6 * 3600);
    g
}

/// Puts the player on a tile.
fn stand(g: &mut Game, at: Pos) {
    g.x = at.x * g.tile + g.tile / 2;
    g.y = at.y * g.tile + g.tile * 3 / 4;
    g.sim.set_player(at);
}

/// Lets `minutes` of game time pass, a minute a frame.
fn wait(g: &mut Game, minutes: u32) {
    g.pace = 60;
    for _ in 0..minutes {
        g.step();
    }
    g.pace = 1;
}

/// The player takes a spear and strikes at the boar, following it when it
/// runs, until it falls. Health is kept up with tonics as needed.
fn kill_boar(g: &mut Game) {
    let me = g.player.index();
    g.soc.goods[me].add(Item::Spear, 1);
    g.soc.goods[me].wielded = Some(Item::Spear);
    for _ in 0..60 {
        let boar = g.beasts[0];
        assert_eq!(boar.beast, Beast::Boar);
        if !boar.alive {
            return;
        }
        stand(g, boar.at);
        g.strike(0);
        if g.soc.health[me] < 30 {
            g.soc.health[me] = 80;
        }
    }
    panic!("the boar never fell");
}

/// The first `n` people outdoors in the town, out of the wild.
fn outdoors(g: &Game, n: usize) -> Vec<PersonId> {
    (0..g.player.0).map(PersonId).filter(|&p| g.sim.bodies()[p.index()].inside.is_none() && !g.sim.world().in_wild(g.tile_of(p))).take(n).collect()
}

/// The people other than the player who hold a claim, with their evidence.
fn holding(g: &Game, c: &Frame) -> Vec<(PersonId, Evidence)> {
    (0..g.player.0).map(PersonId).filter_map(|p| g.soc.minds.holds(p, c).map(|b| (p, b.evidence))).collect()
}

fn hunt(g: &Game) -> Frame {
    g.carrying.as_ref().and_then(|(d, _)| d.view()).expect("a kill carried")
}

#[test]
fn at_the_start_the_board_names_the_boar_and_strain_is_raised() {
    let g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    let first = &g.board.notes[0];
    assert!(first.claim.as_ref().is_some_and(|c| c.view() == &world::social::incident(incident::BOAR, c.view().spot().unwrap(), c.view().day().unwrap())), "{:?}", g.board.notes);
    assert!(first.text.contains("boar"), "{}", first.text);
    // 4S1: the board holds twelve; at the start fewer news notices exist, and every one is shown.
    let news = g.board.notes.iter().filter(|n| n.section == town::Section::News).count();
    assert_eq!(g.board.shown(town::Section::News).len(), news.min(crate::board::DEFAULT_SIZE));
    // The same town with its trouble ended at once has less strain three days on.
    let mut calm = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    calm.sim.end_trouble();
    let mut troubled = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    for g in [&mut calm, &mut troubled] {
        g.sim.advance(3 * 24 * 3600);
    }
    assert!(troubled.sim.strain().level() > calm.sim.strain().level());
}

#[test]
fn the_boar_carried_in_past_two_onlookers_is_known_and_on_the_board() {
    let mut g = noon();
    let strain = g.sim.strain().level();
    kill_boar(&mut g);
    assert!(g.sim.trouble().is_none());
    let claim = hunt(&g);
    assert!(holding(&g, &claim).is_empty(), "nobody sees deep in the wood");
    // Home past two people.
    for p in outdoors(&g, 2) {
        let at = g.tile_of(p);
        stand(&mut g, at);
        g.step();
    }
    let seen = holding(&g, &claim);
    // Those near saw it themselves; one of them may already have told a neighbour.
    assert!(seen.iter().filter(|s| s.1 == Evidence::Witnessed).count() >= 2, "{seen:?}");
    wait(&mut g, 24 * 60);
    let known = holding(&g, &claim);
    assert!(known.len() >= 5, "{known:?}");
    assert!(g.sim.strain().level() < strain);
    assert!(g.board.notes.iter().any(|n| n.claim.as_ref().map(|c| c.view()) == Some(&claim)), "{:?}", g.board.notes);
}

#[test]
fn without_onlookers_only_those_told_hold_the_deed() {
    let mut g = noon();
    kill_boar(&mut g);
    let claim = hunt(&g);
    // Staying in the wood a day: nobody comes to know.
    let mut quiet = noon();
    kill_boar(&mut quiet);
    wait(&mut quiet, 24 * 60);
    assert!(holding(&quiet, &claim).is_empty());
    // Telling one person: whoever holds it was told, by the player or on.
    let who = outdoors(&g, 1)[0];
    let at = g.tile_of(who);
    g.carrying = None;
    stand(&mut g, at);
    g.begin_talk(who);
    g.make_move(Act::Tell, Tone::Plain, Some(claim));
    g.conv = None;
    wait(&mut g, 24 * 60);
    let known = holding(&g, &claim);
    assert!(!known.is_empty() && known.iter().all(|k| k.1 < Evidence::Witnessed), "{known:?}");
}

#[test]
fn claiming_a_kill_while_the_boar_lives_is_found_out() {
    let mut g = noon();
    let hand = (0..g.player.0).map(PersonId).find(|&p| g.sim.world().place(g.sim.world().person(p).work).kind == PlaceKind::Farm).expect("a farm hand");
    assert!(g.soc.minds.beliefs(hand).iter().any(|b| b.claim.verb == Verb::Ruin && b.claim.agent == Ref::Beast(world::beast::BOAR)));
    g.begin_talk(hand);
    let before = g.soc.minds.relation(hand, g.player).trust;
    let boast = g.hunt_claim();
    g.make_move(Act::Tell, Tone::Plain, Some(boast));
    let after = g.soc.minds.relation(hand, g.player).trust;
    assert!(after < before, "{before} {after} {:?}", g.log);
    let lie = g.soc.minds.beliefs(hand).iter().any(|b| b.claim.verb == Verb::Lie && b.claim.doer() == Some(g.player));
    assert!(lie && g.log.iter().any(|l| l.starts_with("SAY deny")), "{:?}", g.log);
    // A true kill told to the same kind of person is believed.
    let mut t = noon();
    kill_boar(&mut t);
    let claim = hunt(&t);
    t.begin_talk(hand);
    let before = t.soc.minds.relation(hand, t.player).trust;
    t.make_move(Act::Tell, Tone::Plain, Some(claim));
    assert!(t.soc.minds.relation(hand, t.player).trust >= before, "{:?}", t.log);
}

/// Who likes the player more than at the start of the play.
fn warmer(g: &Game, start: &Game) -> Vec<PersonId> {
    (0..g.player.0).map(PersonId).filter(|&p| g.soc.minds.relation(p, g.player).liking > start.soc.minds.relation(p, g.player).liking).collect()
}

#[test]
fn meat_to_the_store_and_meat_to_a_household_warm_different_people() {
    let start = noon();
    let world = start.sim.world();
    let store = world.places.iter().find(|p| p.kind == PlaceKind::Store).expect("a store").id;
    let mut a = noon();
    a.soc.goods[a.player.index()].add(Item::Meat, 4);
    let at = a.sim.world().place(store).entry;
    stand(&mut a, at);
    let stores = a.sim.stores();
    assert!(a.store_meat(store));
    assert!(a.sim.stores() > stores);
    let mut b = noon();
    b.soc.goods[b.player.index()].add(Item::Meat, 4);
    let who = (0..b.player.0).map(PersonId).find(|&p| b.household(p).len() >= 2).expect("a household");
    // A gift needs the giver within one tile of the receiver (the check's reach).
    let them = b.tile_of(who);
    let beside = [(0, 1), (1, 0), (0, -1), (-1, 0), (1, 1), (-1, -1), (1, -1), (-1, 1)].map(|(dx, dy)| Pos::new(them.x + dx, them.y + dy)).into_iter().find(|&t| b.standable(t)).expect("a free tile by them");
    stand(&mut b, beside);
    assert!(b.give_meat(who));
    let (wa, wb) = (warmer(&a, &start), warmer(&b, &start));
    assert!(!wa.is_empty() && !wb.is_empty() && wa != wb, "{wa:?} {wb:?}");
    assert!(b.household(who).iter().all(|m| wb.contains(m)));
}

/// How many haggles a keeper takes, over the keepers of ten towns, for a
/// player with the given Charm.
fn haggles(charm: u8) -> u32 {
    let mut taken = 0;
    for seed in 1..=10 {
        let base = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 32);
        for k in (0..base.player.0).map(PersonId).filter(|&p| base.is_keeper(p)) {
            let mut g = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 32);
            g.sim.advance(6 * 3600);
            g.soc.people[g.player.index()].sheet.skills[Skill::Charm as usize] = charm;
            let Some((item, _)) = g.soc.goods[k.index()].items().into_iter().find(|&(i, _)| g.price_of(k, i, false).is_some()) else { continue };
            g.begin_trade(k);
            let mut deal = g.deal_for(k, item, false);
            deal.coins = (deal.coins * 80 / 100).max(1);
            let had = g.soc.goods[g.player.index()].count(item);
            g.make_offer(deal, Tone::Warm);
            taken += (g.soc.goods[g.player.index()].count(item) > had) as u32;
        }
    }
    taken
}

#[test]
fn haggling_works_with_a_stranger_sometimes_and_more_often_with_skill() {
    let (plain, skilled) = (haggles(40), haggles(85));
    println!("haggles taken: charm 40 {plain}, charm 85 {skilled}");
    assert!(plain > 0 && skilled > plain, "{plain} {skilled}");
}

#[test]
fn health_falls_to_a_boar_and_a_tonic_restores_it() {
    let mut g = noon();
    let me = g.player.index();
    let boar = g.beasts[0].at;
    let mut hurt = false;
    for _ in 0..40 {
        let at = g.beasts[0].at;
        stand(&mut g, at);
        let before = g.soc.health[me];
        g.strike(0);
        if g.soc.health[me] < before {
            hurt = true;
            break;
        }
        // A lucky first blow: let it stand again and go on.
        g.beasts[0].alive = true;
    }
    assert!(hurt, "the boar never struck back near {boar:?}: {:?} {:?}", g.log, g.toast);
    let low = g.soc.health[me];
    g.soc.goods[me].add(Item::Tonic, 1);
    assert!(g.use_item(Item::Tonic));
    assert!(g.soc.health[me] > low);
}
