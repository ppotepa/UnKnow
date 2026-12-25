//! The side the street is seen from: Alt held with the mouse turns the view round the player, Del sets it back to the
//! north (docs/gameplay.md, decision 501). It is no part of the game's state. Rooms keep their set cameras.

use crate::game::Game;
use platform::{Key, Mouse};

/// The view turns by so many degrees when the mouse goes from one side of the world to the other.
const ACROSS: f64 = 270.0;
/// The parts of a step are told in so many parts of a whole one.
pub(crate) const WHOLE: i32 = 256;
/// What each axis of a walk keeps when two are held: one over the square root of two.
const BOTH_AXES: i32 = 181;
/// A walk goes against what is beside it only when so much of it goes there: more than an eighth of a turn's half.
pub(crate) const AGAINST: i32 = 98;

#[derive(Default)]
pub(crate) struct Turned {
    /// Degrees from the north; at 90 the camera looks west.
    pub turn: f64,
    /// Alt is down.
    pub going: bool,
    /// Where the mouse was when it turned the view last.
    from: Option<i32>,
}

impl Turned {
    /// Alt goes down or up.
    pub fn hold(&mut self, down: bool) {
        (self.going, self.from) = (down, None);
    }
    /// A step of the picture, right and down, as a step of the map, east and south, in parts of `WHOLE`. Two keys held go
    /// no faster than one.
    pub fn on_map(&self, (right, down): (i32, i32)) -> (i32, i32) {
        let long = if right != 0 && down != 0 { BOTH_AXES } else { WHOLE };
        let (right, down) = (right * long, down * long);
        if self.turn == 0.0 {
            return (right, down);
        }
        let (sin, cos) = self.turn.to_radians().sin_cos();
        let of = |a: f64, b: f64| (f64::from(right) * a + f64::from(down) * b).round() as i32;
        (of(cos, sin), of(-sin, cos))
    }
    /// The other way round: a way on the map, east and south, as it lies in the picture, right and down.
    pub fn in_picture(&self, (east, south): (i32, i32)) -> (f64, f64) {
        let (sin, cos) = self.turn.to_radians().sin_cos();
        let (east, south) = (f64::from(east), f64::from(south));
        (east * cos - south * sin, east * sin + south * cos)
    }
}

/// Takes the keys of the view; true when the key was one of them. Alt is one whatever is open.
pub(crate) fn alt(g: &mut Game, key: Key, down: bool) -> bool {
    if key != Key::Turn {
        return false;
    }
    g.turned.hold(down && !g.indoors());
    true
}
/// Del sets the view back; asked only while nothing is open over the world, for the windows have a Del of their own.
pub(crate) fn del(g: &mut Game, key: Key, down: bool) -> bool {
    if key == Key::Delete && down {
        g.turned.turn = 0.0;
    }
    key == Key::Delete
}
/// The mouse turns the view while Alt is down; true when it did, and then it does nothing else.
pub(crate) fn mouse(g: &mut Game, m: &Mouse) -> bool {
    if !g.turned.going || g.indoors() {
        g.turned.going = false;
        return false;
    }
    if m.over {
        if let Some(from) = g.turned.from.replace(m.x) {
            let turn = g.turned.turn + f64::from(m.x - from) * ACROSS / f64::from(g.screen.world.w.max(1));
            g.turned.turn = turn.rem_euclid(360.0);
        }
    }
    true
}

#[cfg(test)]
mod tests;
