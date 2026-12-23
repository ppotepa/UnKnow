use super::super::{Action, Healing, Hurt, HurtPart, Person};
use super::View;

/// The step of the walk or the run; every other action stands on both feet.
pub fn gait(person: &Person, step: u8) -> u8 {
    if person.action.strides() {
        step % 4
    } else {
        0
    }
}

/// How far the upper body drops, in pixels: a stride's sway, or the weight of a blow.
pub fn bob(person: &Person, step: u8) -> i32 {
    let f = (step % 4) as usize;
    match person.action {
        Action::Walk | Action::Run => (step % 2) as i32,
        Action::Hammer | Action::Chop => [0, 0, 1, 0][f],
        Action::Dig => [0, 1, 1, 0][f],
        Action::Attack => [0, 0, 1, 1][f],
        Action::Hit => [1, 1, 0, 0][f],
        Action::Stunned | Action::Defend => [0, 1, 0, 1][f],
        _ => 0,
    }
}

/// Whether this hurt makes its leg a lame one.
pub fn lames(h: &Hurt) -> bool {
    h.part == HurtPart::Leg && h.depth >= 2 && !matches!(h.healing, Healing::Fading | Healing::Scar)
}

/// Whether the person limps.
pub fn limping(person: &Person) -> bool {
    person.marks.hurts.iter().any(lames)
}

/// The further drop of a limp, in pixels: the body sinks on the lame leg while the sound one strides.
pub fn limp(person: &Person, step: u8, view: View) -> i32 {
    match person.marks.hurts.iter().find(|h| lames(h)) {
        Some(h) if person.action.strides() => {
            let lame_strides = if h.right == (view != View::Back) { 1 } else { 3 };
            if step % 4 == 4 - lame_strides {
                1
            } else {
                0
            }
        }
        _ => 0,
    }
}

/// How far the head drops, in units: a listener nods, a speaker's head moves with the words.
pub fn nod(person: &Person, step: u8) -> i32 {
    let f = (step % 4) as usize;
    let low = 3 * (person.mood == super::super::Mood::Ashamed) as i32;
    low + match person.action {
        Action::Listen => [0, 2, 0, 2][f],
        Action::Talk => [0, 0, 1, 0][f],
        Action::Hit => [-2, -2, -1, 0][f],
        Action::Stunned => [3, 4, 3, 4][f],
        _ => 0,
    }
}

/// The mouth is open in this frame: a speaker's, on every second frame.
pub fn mouth_open(person: &Person, step: u8) -> bool {
    (person.action == Action::Talk && step % 2 == 1) || (person.action == Action::Hit && step < 2)
}

/// Where each hand goes from where an arm hangs, (dx, dy) in units: the far or left hand first,
/// then the near or right hand, which holds the item. From the side a positive dx is forward.
pub fn reach(person: &Person, step: u8, side: bool) -> [(i32, i32); 2] {
    let f = (step % 4) as usize;
    let inward = |d: i32| if side { d } else { d.abs() };
    if person.carrying {
        // Both hands up at the chest, in front of the pile.
        return if side { [(8, -14), (8, -14)] } else { [(7, -14), (-7, -14)] };
    }
    match person.action {
        Action::Talk => {
            let up = [0, -12, -5, -12][f];
            let fwd = [0, 3, 1, 3][f];
            [(0, 0), (if side { fwd } else { 0 }, up)]
        }
        Action::Hammer => {
            let up = [-26, -13, 6, -13][f];
            let fwd = [-1, 0, 6, 0][f];
            [(0, up / 2), (if side { fwd } else { 0 }, up)]
        }
        Action::Chop => {
            let up = [-28, -14, 6, -4][f];
            let fwd = [-2, 1, 7, 3][f];
            [(0, up / 2), (if side { fwd } else { 0 }, up)]
        }
        Action::Dig => {
            let low = [-6, 0, 8, 0][f];
            [(4, low), (if side { 5 } else { -4 }, low)]
        }
        Action::Tend => {
            let slide = [0, 3, 0, -3][f];
            [(inward(6) + slide, -12), (if side { 6 - slide } else { -6 - slide }, -12)]
        }
        Action::Run => [(0, -6), (0, -6)],
        Action::Attack => {
            // Drawn back, thrust out, held out, brought home; the free hand guards.
            let up = [-20, -10, -6, -2][f];
            let fwd = [-3, 2, 10, 4][f];
            [(inward(5), -10), (if side { fwd } else { 0 }, up)]
        }
        Action::Defend => {
            let lift = [0, -3, 0, -3][f];
            if side { [(8, -12 + lift), (9, -15 + lift)] } else { [(7, -14 + lift), (-7, -14 + lift)] }
        }
        Action::Hit => {
            let up = [-10, -8, -4, 0][f];
            if side { [(7, up), (8, up)] } else { [(-5, up), (5, up)] }
        }
        Action::Stunned => {
            let sway = [-2, 0, 2, 0][f];
            if side { [(sway, 2), (-sway, 2)] } else { [(sway - 1, 2), (sway + 1, 2)] }
        }
        _ => [(0, 0), (0, 0)],
    }
}
