//! The figure of a person for the world: description, facing, walk frame and the light they stand in.

use super::*;

/// The figure of a person for the world: their description, the way they face and the frame of
/// their walk (0 stands; 1 to 4 round a step).
pub(super) fn dress(g: &Game, local: &lights::Lights, who: PersonId, facing: sim::Facing, stride: u32) -> crate::figures::Dress {
    let action = crate::figures::action_of(g, who, stride > 0);
    let mut d = dress_for(g, who, facing, stride, action);
    // A figure in the light of a lamp or a window takes a warm level from 0 to 7 (`palette::Shades::warm`)
    // from the light at its waist, about ten sixteenths of a tile above its feet.
    if g.room.is_none() {
        // The player is not among the simulation's bodies; their feet are the game's own.
        let (x, y) = if who == g.player { (g.x, g.y) } else { g.feet(who) };
        let waist = y - g.tile * 10 / 16;
        d.light = lights::warm_level(local.at(&g.sim.world().map, g.tile, x, waist), x, waist);
    }
    d
}

/// The figure of a person doing `action`, whatever the game says they do: the same description, with
/// the walk's step from `stride` for a walk or a run and the clock's for every other action.
pub(crate) fn dress_for(g: &Game, who: PersonId, facing: sim::Facing, stride: u32, action: art::people::Action) -> crate::figures::Dress {
    let mut person = crate::figures::of(g, who);
    person.action = action;
    person.carrying = crate::figures::carrying_of(g, who);
    crate::figures::alive(&mut person, g.anim, who, action == art::people::Action::Idle);
    let step = if action.strides() { stride.saturating_sub(1) as u8 } else { crate::figures::pose_step(g.anim, who) };
    crate::figures::Dress { who: person, seed: crate::figures::seed_of(who), facing: crate::figures::facing_of(facing), step, light: 0 }
}
