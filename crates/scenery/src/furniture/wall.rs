//! What hangs on a wall: the wall is at z = 0, the thing reaches toward +z. Shown alone it gets a panel of boards on
//! two posts.
mod cloth_hung;
mod lantern;
mod pegs;
mod shelf;

use super::parts::{bx, shifted, wd_seed};
use super::piece;
use crate::kinds::{Choice, Kind, Range};
use solid::{Draw, Kit, Val};

/// The posts and boards behind a thing shown alone.
fn alone(k: &mut Kit, d: &Val, r: &mut Draw) {
    if !d.is("on", "alone") {
        return;
    }
    let m = wd_seed(k, "#6a503a", 7.0);
    let w = d.at("long").num_or(0.6) + 0.2;
    for s in [-1.0, 1.0] {
        bx(k, "post", m, [s * w / 2.0, 0.0, -0.05], [0.07, 2.12, 0.07]);
    }
    for i in 0..9 {
        let shift = r.next() * 9.0;
        k.block("board", m, [0.0, 0.6 + f64::from(i) * 0.165, -0.045], [w, 0.158, 0.028], shifted(shift));
    }
}

/// A kind that hangs on a wall, with the choice to see it alone.
fn wall_thing(name: &'static str, label: &'static str, range: Vec<Range>, choose: Vec<Choice>, make: fn(&mut Kit, &Val, &mut Draw)) -> Kind {
    let mut all = vec![Choice::new("on", "Stands", &["alone", "on a wall"])];
    all.extend(choose);
    piece(name, label, range, all, make)
}

/// Adds the lantern, the pegs, the wall cloth and the high shelf.
pub(super) fn register(all: &mut Vec<Kind>) {
    lantern::register(all);
    pegs::register(all);
    cloth_hung::register(all);
    shelf::register(all);
}
