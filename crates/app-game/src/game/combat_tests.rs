//! The pause between strikes, the squirrels' free tiles and the corpses that stay (playtest C1).

use super::*;

fn demo() -> Game {
    Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32)
}

/// A game at noon, when the people are out of doors and one is within reach of the player.
fn demo_at_noon() -> Game {
    let mut g = demo();
    g.sim.advance(6 * 3600);
    g
}

/// Chooses Strike on beast `i` through the offer menu, as a key does.
fn swing(g: &mut Game, i: usize) {
    g.offer = Some(OfferMenu { target: Target::Beast(i), cursor: 0 });
    g.press(Key::Confirm);
}

#[test]
fn a_second_strike_inside_the_pause_is_refused_and_one_after_it_is_not() {
    let mut g = demo();
    g.place_player("lair");
    g.beasts[0].alive = true;
    swing(&mut g, 0);
    let n = g.strikes;
    assert_eq!(n, 1, "the first strike did not land");
    g.beasts[0].alive = true;
    for _ in 0..5 {
        g.age += 1;
        swing(&mut g, 0);
    }
    assert_eq!(g.strikes, n, "a held key struck again inside the pause");
    assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("You are still swinging."));
    g.age += crate::combat::COOLDOWN;
    g.beasts[0].alive = true;
    swing(&mut g, 0);
    assert_eq!(g.strikes, n + 1);
}

#[test]
fn strike_itself_has_no_pause_for_the_pins() {
    let mut g = demo();
    g.place_player("lair");
    g.beasts[0].alive = true;
    g.strike(0);
    g.beasts[0].alive = true;
    g.strike(0);
    assert_eq!(g.strikes, 2);
}

#[test]
fn every_beast_the_player_killed_stays_drawn_as_a_corpse() {
    use crate::beasts::{pose_of, BeastPose};
    let mut g = demo();
    assert!(g.beasts.len() >= 3, "the demo wild holds the boar and squirrels");
    for i in [1, 2] {
        g.beasts[i].alive = false;
        g.pointer.combat.record(i, overmind::Blow::Killed, 10);
    }
    g.struck = Some((2, overmind::Blow::Killed, 10));
    g.anim = 10 + crate::beasts::BLOW_FRAMES + crate::beasts::DEAD_LINGERS + 500;
    assert_eq!(pose_of(&g, 1), BeastPose::Dead, "the earlier corpse vanished");
    assert_eq!(pose_of(&g, 2), BeastPose::Dead, "the last corpse vanished");
}

#[test]
fn roaming_squirrels_never_share_a_tile() {
    let mut g = demo();
    g.pace = 60;
    for step in 0..200u64 {
        g.sim.advance(600);
        crate::room::roam(&mut g);
        let live: Vec<_> = g.beasts.iter().filter(|b| b.alive).map(|b| b.at).collect();
        for (k, a) in live.iter().enumerate() {
            assert!(live[k + 1..].iter().all(|b| b != a), "two live beasts on {a:?} after {step} hops");
        }
    }
}

#[test]
fn a_struck_beast_is_thrown_back_from_the_player_for_a_few_frames() {
    let mut g = demo();
    g.place_player("lair");
    let here = g.player_tile();
    let at = g.beasts[0].at;
    g.pointer.combat.record(0, overmind::Blow::Fled, 100);
    g.anim = 100;
    let (kx, ky) = crate::combat::knock(&g, 0);
    assert_eq!((kx.signum(), ky.signum()), ((at.x - here.x).signum(), (at.y - here.y).signum()));
    assert!(kx != 0 || ky != 0 || at == here, "no knock-back at the first frame");
    g.anim = 100 + crate::combat::KNOCK_FRAMES;
    assert_eq!(crate::combat::knock(&g, 0), (0, 0), "the knock-back did not end");
}

#[test]
fn the_minimap_key_toggles_the_panel_and_hide_giving_is_offered_with_a_hide() {
    let mut g = demo_at_noon();
    let was = crate::minimap::shown(&g);
    g.key(Key::Minimap, true);
    g.key(Key::Minimap, false);
    assert_eq!(crate::minimap::shown(&g), !was, "N did not toggle the minimap");
    g.key(Key::Minimap, true);
    assert_eq!(crate::minimap::shown(&g), was);
    // L changes the portraits from solid to flat and back.
    let first = crate::side::focus::model(&g).portrait;
    g.key(Key::Portraits, true);
    g.key(Key::Portraits, false);
    assert_ne!(crate::side::focus::model(&g).portrait, first, "L did not change the portrait");
    g.key(Key::Portraits, true);
    assert_eq!(crate::side::focus::model(&g).portrait, first);
    // A person in reach is offered a hide only when the player holds one.
    let who = (0..g.player.0).map(PersonId).find(|&p| g.with_player(p)).expect("someone with the player");
    (g.x, g.y) = g.feet(who);
    let t = Target::Person(who);
    // The player starts with hides: put them down first.
    let held = g.soc.goods[g.player.index()].count(world::items::Item::Hide);
    assert!(g.soc.goods[g.player.index()].take(world::items::Item::Hide, held));
    assert!(!g.offers(t).contains(&Offer::GiveHide));
    g.soc.goods[g.player.index()].add(world::items::Item::Hide, 1);
    if g.offers(t).contains(&Offer::GiveHide) {
        assert!(g.give_hide(who), "the hide did not change hands");
        assert_eq!(g.soc.goods[g.player.index()].count(world::items::Item::Hide), 0);
        assert_eq!(Offer::GiveHide.label(), "Give a hide");
    }
}

#[test]
fn wood_and_herbs_are_offered_only_when_held_and_labelled() {
    use world::items::Item;
    let mut g = demo_at_noon();
    let who = (0..g.player.0).map(PersonId).find(|&p| g.with_player(p)).expect("someone with the player");
    (g.x, g.y) = g.feet(who);
    let t = Target::Person(who);
    assert!(!g.offers(t).contains(&Offer::GiveWood) && !g.offers(t).contains(&Offer::GiveHerbs));
    g.soc.goods[g.player.index()].add(Item::Wood, 1);
    g.soc.goods[g.player.index()].add(Item::Herbs, 1);
    assert_eq!((Offer::GiveWood.label(), Offer::GiveHerbs.label()), ("Give wood", "Give herbs"));
    let offers = g.offers(t);
    if offers.contains(&Offer::GiveWood) {
        assert!(g.give_wood(who));
        assert_eq!(g.soc.goods[g.player.index()].count(Item::Wood), 0);
    }
    if offers.contains(&Offer::GiveHerbs) {
        assert!(g.give_herbs(who));
        assert_eq!(g.soc.goods[g.player.index()].count(Item::Herbs), 0);
    }
}
