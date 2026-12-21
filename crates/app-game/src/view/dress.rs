//! The figure of a person for the world: description, facing and walk frame. Its light is the light map's
//! (`lightmap.rs`), which lights the figure at its own 3D point.

use super::*;

/// The figure of a person for the world: their description, the way they face and the frame of their walk
/// (0 stands; 1 to 4 round a step).
pub(super) fn dress(g: &Game, who: PersonId, facing: sim::Facing, stride: u32) -> crate::figures::Dress {
    let action = crate::figures::action_of(g, who, stride > 0);
    dress_for(g, who, facing, stride, action)
}

/// The figure of a person doing `action`, whatever the game says they do: the same description, with
/// the walk's step from `stride` for a walk or a run and the clock's for every other action.
pub(crate) fn dress_for(g: &Game, who: PersonId, facing: sim::Facing, stride: u32, action: art::people::Action) -> crate::figures::Dress {
    let mut person = crate::figures::of(g, who);
    person.action = action;
    person.carrying = crate::figures::carrying_of(g, who);
    crate::figures::alive(&mut person, g.anim, who, action == art::people::Action::Idle);
    let step = if action.strides() { stride.saturating_sub(1) as u8 } else { crate::figures::pose_step(g.anim, who) };
    crate::figures::Dress { who: person, seed: crate::figures::seed_of(who), facing: crate::figures::facing_of(facing), step }
}
