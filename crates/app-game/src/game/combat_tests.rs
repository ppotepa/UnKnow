//! The pause between strikes, the squirrels' free tiles and the corpses that stay (playtest C1).

use super::*;

fn demo() -> Game {
    Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32)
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
