//! Scripted plays of stage 4 without a window: rooms, doors, standing made
//! visible, the record, and the fixes carried over from stage 3.

use know::fx::FrameForms;
use crate::game::{Game, Offer, Target};
use kernel::{PersonId, PlaceId};
use talk::{Act, Tone};
use world::{About, Params, PlaceKind, Pos, Ref, Thing, Verb};

/// The demo town at a given hour of the first day.
fn at_hour(hour: u32) -> Game {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    g.sim.advance((hour - 6) * 3600);
    g
}

fn place(g: &Game, kind: PlaceKind) -> PlaceId {
    g.sim.world().places.iter().find(|p| p.kind == kind).expect("a place of the kind").id
}

/// Puts the player on a building's door and goes in through the offer menu.
fn walk_in(g: &mut Game, at: &str) {
    g.place_player(at);
    let target = g.target().expect("a door in reach");
    assert!(matches!(target, Target::Store(_) | Target::Door(_)), "{target:?}");
    g.offer = Some(crate::game::OfferMenu { target, cursor: 0 });
    g.key(platform::Key::Confirm, true);
}

#[test]
fn the_store_keeper_is_a_target_indoors_and_sells() {
    let mut g = at_hour(12);
    let store = place(&g, PlaceKind::Store);
    walk_in(&mut g, "store");
    assert_eq!(g.room_place(), Some(store));
    let keeper = g.inside(store).into_iter().find(|&p| g.is_keeper(p)).expect("the keeper inside");
    let (x, y) = g.feet(keeper);
    (g.x, g.y) = (x, y + g.tile);
    assert_eq!(g.target(), Some(Target::Person(keeper)));
    assert_eq!(g.offers(Target::Person(keeper)), vec![Offer::Talk, Offer::Trade, Offer::GiveBread]);
    g.begin_trade(keeper);
    let (item, _) = g.soc.goods[keeper.index()].items()[0];
    let had = g.soc.goods[g.player.index()].count(item);
    assert!(g.make_offer(g.deal_for(keeper, item, false), Tone::Plain));
    assert_eq!(g.soc.goods[g.player.index()].count(item), had + 1);
    // Back out through the door.
    g.conv = None;
    let door = g.room.as_ref().unwrap().door_tile();
    (g.x, g.y) = (door.x * g.tile + g.tile / 2, door.y * g.tile + g.tile * 3 / 4);
    assert_eq!(g.target(), Some(Target::Exit));
    g.leave();
    assert!(g.room.is_none() && g.sim.world().place(store).entry.steps_to(g.player_tile()) <= 1);
}

#[test]
fn a_talk_indoors_is_heard_only_in_the_room() {
    let mut g = at_hour(19);
    let tavern = place(&g, PlaceKind::Tavern);
    walk_in(&mut g, "tavern");
    let inside = g.inside(tavern);
    assert!(inside.len() >= 2, "{inside:?}");
    // Everyone outdoors within a few steps of the door would have overheard on the street.
    let door = g.sim.world().place(tavern).entry;
    let near = g.near_player(inside[0]);
    assert!(near.iter().all(|&(p, _)| inside.contains(&p)), "{near:?}");
    assert!(!near.is_empty());
    let street: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|&p| g.sim.bodies()[p.index()].inside.is_none()).collect();
    let claim = world::social::deed(Verb::Give, inside[1], Ref::Person(inside[0]), Thing::Item(7), tavern, 0);
    g.soc.minds.learn(g.player, know::fx::Belief { claim, confidence: kernel::Unit::from_percent(90), evidence: world::Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 });
    g.begin_talk(inside[0]);
    g.make_move(Act::Gossip, Tone::Plain, Some(claim));
    let heard = &g.conv.as_ref().unwrap().overheard;
    assert!(heard.iter().all(|p| inside.contains(p)));
    assert!(street.iter().all(|&p| g.soc.minds.holds(p, &claim).is_none()), "someone on the street near {door:?} heard");
}

#[test]
fn walking_into_a_home_uninvited_is_seen_by_whoever_is_inside() {
    let mut g = at_hour(22);
    let world = g.sim.world();
    let home = world.places.iter().filter(|p| p.kind == PlaceKind::Home).map(|p| p.id).find(|&h| !g.inside(h).is_empty()).expect("an occupied home");
    let inside = g.inside(home);
    assert!(!g.invited(home));
    // The door tile is not standable: the player stands on the tile just outside it.
    let entry = g.sim.world().place(home).entry;
    g.place_player(&format!("{},{}", entry.x, entry.y + 1));
    assert_eq!(g.target(), Some(Target::Door(home)));
    assert_eq!(g.offers(Target::Door(home)), vec![Offer::Intrude]);
    let before: Vec<i8> = inside.iter().map(|&p| g.soc.minds.relation(p, g.player).trust).collect();
    g.enter(home);
    for (k, &p) in inside.iter().enumerate() {
        let saw = g.soc.minds.beliefs(p).iter().any(|b| b.claim.doer() == Some(g.player) && b.claim.spot() == Some(home));
        assert!(saw, "{p:?} saw nothing");
        assert!(g.soc.minds.relation(p, g.player).trust < before[k]);
    }
}

#[test]
fn a_public_door_is_shut_outside_its_hours() {
    let mut g = at_hour(23);
    walk_in(&mut g, "store");
    assert!(g.room.is_none());
    assert!(g.toast.as_ref().is_some_and(|t| t.0.contains("shut")), "{:?}", g.toast);
}

/// A talk in the store with every decision recorded.
fn recorded() -> String {
    let mut g = at_hour(12);
    g.records = Some(Vec::new());
    walk_in(&mut g, "store");
    let keeper = g.inside(place(&g, PlaceKind::Store))[0];
    g.begin_talk(keeper);
    g.make_move(Act::Ask, Tone::Plain, None);
    g.make_move(Act::Praise, Tone::Warm, None);
    g.records.take().unwrap().concat()
}

#[test]
fn the_record_of_a_scripted_talk_is_the_same_twice() {
    let a = recorded();
    assert_eq!(a, recorded());
    assert!(a.matches("SIT ").count() >= 6, "{a}");
    assert!(a.lines().any(|l| l.starts_with("  SAY")), "{a}");
}

#[test]
fn asked_who_is_heeded_a_person_names_the_highest() {
    let mut g = at_hour(12);
    let who = (0..g.player.0).map(PersonId).find(|&p| g.with_player(p)).expect("someone outdoors");
    let top = g.soc.ranked().into_iter().find(|&p| p != g.player).unwrap();
    g.soc.minds.adjust(who, g.player, 30, 40, 40);
    g.begin_talk(who);
    g.make_move(Act::Ask, Tone::Warm, None);
    g.answer_town();
    let line = &g.conv.as_ref().unwrap().line;
    let first = g.names().short(top);
    assert!(line.contains(&first) || (who == top && line.contains("me")), "{line}");
}

#[test]
fn squirrels_move_about_their_clearing() {
    let mut g = at_hour(12);
    let start: Vec<Pos> = g.beasts.iter().map(|b| b.at).collect();
    g.pace = 60;
    for _ in 0..120 {
        g.step();
    }
    let moved = g.beasts.iter().zip(&start).filter(|(b, s)| b.beast == overmind::Beast::Squirrel && b.at != **s).count();
    assert!(moved > 0);
    assert!(g.beasts.iter().all(|b| b.at.steps_to(b.home) <= 2));
}

#[test]
fn falling_to_the_boar_wakes_the_player_at_the_tavern_poorer_and_known() {
    let mut g = at_hour(12);
    let me = g.player.index();
    let (coins, day) = (g.soc.goods[me].coins, g.sim.now().day());
    for _ in 0..200 {
        if g.room.is_some() {
            break;
        }
        g.soc.health[me] = 1;
        g.beasts[0].alive = true;
        let at = g.beasts[0].at;
        g.place_player(&format!("{},{}", at.x, at.y));
        g.strike(0);
    }
    let tavern = place(&g, PlaceKind::Tavern);
    assert_eq!(g.room_place(), Some(tavern));
    assert_eq!(g.sim.now().day(), day + 1);
    assert!(g.soc.goods[me].coins < coins && g.soc.health[me] > 0);
    let knows = (0..g.player.0).map(PersonId).filter(|&p| g.soc.minds.beliefs(p).iter().any(|b| b.claim.verb == Verb::Rescue && b.claim.done_to() == Some(g.player))).count();
    assert!(knows >= 5, "{knows}");
}

#[test]
fn a_bare_handed_blow_at_the_boar_fails_more_often_than_not() {
    let mut kills = 0;
    for seed in 1..=20 {
        let mut g = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        if g.beasts.is_empty() {
            continue;
        }
        g.strike(0);
        kills += !g.beasts[0].alive as u32;
        if seed == 1 {
            assert!(g.beasts[0].alive, "the demo's first blow kills");
        }
    }
    assert!(kills < 5, "{kills}");
}
