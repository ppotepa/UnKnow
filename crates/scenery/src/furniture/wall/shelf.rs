//! The high shelf.
use super::{alone, wall_thing};
use crate::furniture::parts::{bare, beam, bx, goods_on, oak, planks, sides, wd};
use crate::kinds::{range, Kind};
use solid::math::whole;
use solid::tex::Wood;
use solid::{Draw, Kit, Stuff, Val};

/// A board on cleats with bottles, mugs and crocks.
fn high_shelf(k: &mut Kit, d: &Val, r: &mut Draw) {
    alone(k, d, r);
    let m = oak(k, r);
    let dk = wd(k, "#54392a", Wood::default());
    let (long, y) = (d.n("long"), d.n("high"));
    planks(k, "board", m, [0.0, y, 0.115], [long, 0.035, 0.21], 2, r, 0.008);
    for s in [-1.0, 1.0] {
        let x = s * (long / 2.0 - 0.09);
        bx(k, "cleat", dk, [x, y - 0.2, 0.02], [0.04, 0.2, 0.035]);
        beam(k, "stay", dk, [x, y - 0.17, 0.03], [x, y - 0.008, 0.18], 0.032, 0.032);
    }
    let mut x = -long / 2.0 + 0.1;
    while x < long / 2.0 - 0.07 {
        let p = [x, y + 0.02, r.within(0.09, 0.13)];
        let t = whole(r.next() * 5.0);
        if t == 0 {
            let turn = r.next() * 360.0;
            goods_on(k, "bottle", p, turn, r);
        } else if t == 1 && x > -long / 2.0 + 0.15 {
            let turn = r.within(-40.0, 40.0);
            goods_on(k, "mug", p, turn, r);
        } else {
            let rad = r.within(0.045, 0.075);
            let h = r.within(0.09, 0.2);
            let colour = *r.of(&["#9a6a46", "#7c6a52", "#5f6a5a", "#b39a74", "#53677a"]);
            let c = bare(k, colour, Stuff::Stone);
            let shape = [[0.0, 0.0], [rad * 0.75, 0.0], [rad, h * 0.42], [rad * 0.9, h * 0.8], [rad * 0.6, h * 0.9], [rad * 0.72, h], [0.0, h * 1.02]];
            k.lathe("crock", c, p, &shape, sides(8));
        }
        x += r.within(0.17, 0.25);
    }
}

/// Adds the high shelf.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(wall_thing(
        "highShelf",
        "High shelf",
        vec![range("long", "Length", 0.9, 0.5, 1.5, 0.05), range("high", "Height", 1.72, 1.4, 2.0, 0.02)],
        Vec::new(),
        high_shelf,
    ));
}
