//! Shelves for stock against the wall of a store or a cellar, with what is kept on them.
//!
//! The posts stand as high as `high`, and nothing on the shelves is higher. The back is toward -z.
use super::parts::shades;
use super::{G, WOOD};
use crate::goods::goods;
use crate::kinds::{range, Choice, Kind};
use crate::street::parts::{kept, wood};
use crate::street::vessels::{crate_box, sack_at, small_cask, Sack};
use solid::math::{round, V3};
use solid::tex::{self, Rough};
use solid::{BeamOpt, BoxOpt, Draw, Kit, LatheOpt, Stuff, Val};

/// The triangles a loaded rack may have; when they run out, plain boxes stand in the places left.
const MOST: usize = 4100;
/// How thick a shelf and a post are.
const SHELF: f64 = 0.035;
const POST: f64 = 0.07;
/// The lowest shelf over the floor.
const LOW: f64 = 0.16;

pub(super) fn kind() -> Kind {
    Kind {
        name: "rack",
        label: "Rack for stock",
        group: G,
        range: vec![
            range("long", "Length", 1.8, 0.8, 3.2, 0.1),
            range("high", "Height", 1.9, 1.2, 2.4, 0.05),
            range("deep", "Depth", 0.5, 0.34, 0.8, 0.02),
            range("rows", "Shelves", 3.0, 2.0, 4.0, 1.0),
            range("full", "How full", 80.0, 0.0, 100.0, 1.0),
            range("age", "Age and wear", 40.0, 0.0, 100.0, 1.0),
        ],
        choose: vec![Choice::new("load", "Load", &["mixed", "casks", "sacks", "pots", "crates"]), Choice::new("wood", "Wood", &WOOD)],
        make: rack,
        parts: None,
    }
}

fn rack(k: &mut Kit, d: &Val, r: &mut Draw) {
    let age = d.n("age") / 100.0;
    let m = shades(k, d.s("wood"), age);
    let (long, high, deep) = (d.n("long"), d.n("high"), d.n("deep"));
    let rows = round(d.n("rows")).max(1.0);
    let room = (high - LOW) / rows;
    // posts, a third pair where the shelves are long
    let mut posts = vec![-long / 2.0 + POST / 2.0, long / 2.0 - POST / 2.0];
    if long > 2.0 {
        posts.push(r.within(-0.06, 0.06));
    }
    let (back, front) = (-deep / 2.0 + POST / 2.0, deep / 2.0 - POST / 2.0);
    for &x in &posts {
        for z in [back, front] {
            let up = high - r.next() * 0.03;
            k.block("post", m[0], [x, 0.0, z], [POST, up, POST], BoxOpt { shift: r.next() * 9.0, ..BoxOpt::default() });
        }
    }
    for i in 0..rows as usize {
        let y = LOW + i as f64 * room;
        for &x in &posts {
            k.block("bearer", m[0], [x, y - SHELF - 0.05, 0.0], [POST - 0.012, 0.05, deep - 0.02], BoxOpt::default());
        }
        let n = round(deep / 0.17).max(2.0);
        let board = deep / n;
        for j in 0..n as usize {
            let mat = *r.of(&m);
            let shift = r.next() * 9.0;
            let l = long + r.within(0.0, 0.03);
            k.block("shelf", mat, [0.0, y - SHELF - r.next() * 0.002, -deep / 2.0 + (j as f64 + 0.5) * board], [l, SHELF, board - 0.006], BoxOpt { shift, ..BoxOpt::default() });
        }
    }
    // a brace across the back
    let ends = [[-long / 2.0 + 0.04, 0.1, back - 0.03], [long / 2.0 - 0.04, high - 0.15, back - 0.03]];
    k.beam("brace", m[0], ends[0], ends[1], 0.07, 0.02, BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() });
    let full = d.n("full") / 100.0;
    for i in 0..rows as usize {
        let y = LOW + i as f64 * room;
        let left = rows as usize - i;
        let from = k.nt();
        load(k, r, d.s("load"), &Shelf { y, long, deep, tall: room - SHELF - 0.045, from, budget: MOST.saturating_sub(from) / left, posts: &posts }, full);
    }
}

/// One shelf to be loaded.
struct Shelf<'a> {
    y: f64,
    long: f64,
    deep: f64,
    /// How high what stands there may be.
    tall: f64,
    /// The triangles of the rack before this shelf, and how many more it may have.
    from: usize,
    budget: usize,
    posts: &'a [f64],
}

/// Fills one shelf from the left to the right between the posts.
fn load(k: &mut Kit, r: &mut Draw, what: &str, s: &Shelf, full: f64) {
    let mut x = -s.long / 2.0 + POST + 0.01;
    let end = s.long / 2.0 - POST - 0.01;
    while x < end - 0.12 {
        let kind = if what == "mixed" { *r.of(&["casks", "sacks", "pots", "crates", "pots", "food"]) } else { what };
        let empty = !r.is(full);
        // what stands behind a middle post is moved past it
        if let Some(&p) = s.posts.iter().find(|&&p| x < p + POST / 2.0 && x > p - POST / 2.0 - 0.1) {
            x = p + POST / 2.0 + 0.01;
        }
        let stop = s.posts.iter().map(|p| p - POST / 2.0 - 0.01).filter(|&p| p > x + 0.05).fold(end, f64::min);
        if empty {
            x += r.within(0.2, 0.4);
            continue;
        }
        x += match kind {
            "casks" => cask(k, r, s, x, stop),
            "sacks" => sack(k, r, s, x, stop),
            "crates" => boxed(k, r, s, x, stop),
            "food" => food(k, r, s, x, stop),
            _ => pot(k, r, s, x, stop),
        } + r.within(0.015, 0.05);
    }
}
/// Whether something of so many triangles is too dear at `x`: a shelf spends its triangles along its whole length, so
/// that the plain boxes stand among the rest and not all at one end.
fn dear(k: &Kit, s: &Shelf, x: f64, costs: usize) -> bool {
    let along = ((x / s.long + 0.5) * 1.1 + 0.42).min(1.0);
    k.nt() + costs > s.from + (s.budget as f64 * along) as usize
}

/// A cask on its side, its head to the front, held by two chocks.
fn cask(k: &mut Kit, r: &mut Draw, s: &Shelf, x: f64, stop: f64) -> f64 {
    let big = ((s.tall - 0.03) / 2.0).min((stop - x) / 2.0 - 0.012).min(r.within(0.14, 0.19));
    if big < 0.08 || dear(k, s, x, 600) {
        return plain(k, r, s, x, stop);
    }
    let long = (big * 2.6).min(s.deep + 0.04);
    let mid = x + big + 0.01;
    let turn = r.next() * 360.0;
    k.at([mid, s.y + big + 0.012, -long / 2.0], [90.0, 0.0, 0.0], |k| {
        k.at([0.0; 3], turn, |k| small_cask(k, r, big, long));
    });
    let chock = wood(k, "dark", 0.2);
    for side in [-1.0, 1.0] {
        k.block("chock", chock, [mid + side * big * 0.62, s.y, 0.0], [0.05, big * 0.3, long * 0.7], BoxOpt { taper: [0.4, 1.0], ..BoxOpt::default() });
    }
    2.0 * big + 0.02
}
/// A tied sack.
fn sack(k: &mut Kit, r: &mut Draw, s: &Shelf, x: f64, stop: f64) -> f64 {
    let high = (s.tall * 0.93).min(r.within(0.4, 0.62));
    let big = (high * r.within(0.34, 0.42)).min(s.deep * 0.42).min((stop - x) / 2.0 / 1.2);
    if big < 0.08 || dear(k, s, x, 720) {
        return plain(k, r, s, x, stop);
    }
    let col = *r.of(&["#a8946c", "#b09a74", "#94805c"]);
    let turn = r.within(-25.0, 25.0);
    let fill = r.within(0.7, 1.0);
    k.at([x + big * 1.2, s.y - 0.002, 0.0], turn, |k| sack_at(k, r, high, big, Sack { fill, open: false, what: "#c4a468", col }));
    big * 2.4
}
/// A crate, open or shut.
fn boxed(k: &mut Kit, r: &mut Draw, s: &Shelf, x: f64, stop: f64) -> f64 {
    let long = r.within(0.34, 0.52).min(stop - x);
    let high = (s.tall - 0.025).min(r.within(0.22, 0.34));
    if long < 0.24 || high < 0.12 || dear(k, s, x, 260) {
        return plain(k, r, s, x, stop);
    }
    let deep = (s.deep - 0.06).min(0.42);
    let turn = r.within(-3.0, 3.0);
    let shut = r.is(0.5);
    k.at([x + long / 2.0, s.y - 0.002, r.within(-0.01, 0.01)], turn, |k| crate_box(k, r, long - 0.02, deep, high, shut));
    long
}
/// A jug, a cheese, a cabbage or a bottle.
fn food(k: &mut Kit, r: &mut Draw, s: &Shelf, x: f64, stop: f64) -> f64 {
    let name = *r.of(&["jug", "cheese", "cabbage", "bottle"]);
    if stop - x < 0.38 || s.tall < 0.24 || dear(k, s, x, 560) {
        return plain(k, r, s, x, stop);
    }
    let mut o = Val::map();
    if matches!(name, "jug" | "bottle") {
        o.set("tall", (s.tall - 0.05).min(0.28));
    }
    let turn = r.next() * 360.0;
    let z = r.within(-0.06, 0.06);
    goods(k, name, [x + 0.19, s.y - 0.001, z], turn, Some(r), &o);
    0.38
}
/// An earthen pot with a cloth or a lid over it.
fn pot(k: &mut Kit, r: &mut Draw, s: &Shelf, x: f64, stop: f64) -> f64 {
    let big = r.within(0.075, 0.135).min((stop - x) / 2.0);
    let high = (s.tall - 0.02).min(big * r.within(1.9, 2.8));
    if big < 0.05 || dear(k, s, x, 150) {
        return plain(k, r, s, x, stop);
    }
    let col = *r.of(&["#9a6a46", "#7c6a52", "#5f6a5a", "#b39a74", "#8a5a40"]);
    let clay = kept(k, col, Stuff::Stone, tex::rough(Rough { size: 0.05, much: 0.12, seed: 2.0 }), "pot");
    let p: V3 = [x + big, s.y - 0.001, r.within(-0.5, 0.5) * (s.deep - 2.0 * big - 0.08).max(0.0)];
    let body = [[0.0, 0.0], [big * 0.68, 0.0], [big * 0.96, high * 0.34], [big * 0.98, high * 0.56], [big * 0.7, high * 0.84], [big * 0.76, high * 0.92]];
    let nine = LatheOpt { sides: 9, ..LatheOpt::default() };
    k.lathe("pot", clay, p, &body, nine);
    let lid = if r.is(0.5) { kept(k, "#c2b18c", Stuff::Cloth, None, "tied") } else { wood(k, "oak", 0.3) };
    k.lathe("pot lid", lid, p, &[[big * 0.8, high * 0.88], [big * 0.82, high * 0.94], [0.0, high]], nine);
    big * 2.0
}
/// A plain shut box: what stands where dearer things would be too many triangles.
fn plain(k: &mut Kit, r: &mut Draw, s: &Shelf, x: f64, stop: f64) -> f64 {
    let long = r.within(0.3, 0.55).min(stop - x);
    if long < 0.12 || k.nt() > MOST + 250 {
        return long.max(0.12);
    }
    let (high, deep) = ((s.tall - 0.03).min(r.within(0.16, 0.3)), (s.deep - 0.08).min(0.4));
    let tone = *r.of(&["pine", "oak", "weathered"]);
    let (mat, dark) = (wood(k, tone, 0.2), wood(k, "dark", 0.2));
    let shift = r.next() * 9.0;
    let mid = x + long / 2.0;
    k.block("box", mat, [mid, s.y - 0.001, 0.0], [long - 0.02, high, deep], BoxOpt { shift, ..BoxOpt::default() });
    k.block("box lid", mat, [mid, s.y + high - 0.002, 0.0], [long - 0.004, 0.02, deep + 0.014], BoxOpt { shift: shift + 2.0, ..BoxOpt::default() });
    for side in [-1.0, 1.0] {
        k.block("batten", dark, [mid + side * long * 0.32, s.y + 0.004, deep / 2.0], [0.04, high - 0.012, 0.014], BoxOpt::default());
    }
    long
}
