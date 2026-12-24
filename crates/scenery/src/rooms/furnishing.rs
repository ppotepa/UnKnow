//! Furnishing: the fire, the way up, what the trade needs, more along bare walls, what hangs there, the people.
use super::extent::{box_at, cap, extent_of, Block, EDGE};
use super::place::{Along, Fit};
use super::trades::Setup;
use super::{Room, Spot};
use crate::plan::Side;
use solid::math::{fixed, round, whole};
use solid::Val;

/// Where a table is wished, and which way it lies (90: along z).
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub at: Spot,
    pub turn: f64,
}
/// A table that is wished for.
#[derive(Clone, Copy, Debug)]
pub struct TableWish {
    pub target: Target,
    pub seats: bool,
    pub laid: &'static str,
    /// Of the table and its seats, when it is not the wealth of the house.
    pub wealth: Option<f64>,
    pub light: &'static str,
}
impl TableWish {
    /// A table for a meal, with seats and a candle.
    pub fn at(target: Target) -> TableWish {
        TableWish { target, seats: true, laid: "supper", wealth: None, light: "candle" }
    }
}

/// Furnishes the ground floor of a house from its description (without `at`, `turn`, `kind` and `inside`).
pub fn build(d: Val, index: usize) -> Room {
    let mut m = Room::new(d, index);
    let s = fire(&mut m);
    ladder(&mut m, &s);
    m.trade(&s);
    more(&mut m, &s);
    m.decorate();
    m.people();
    m
}

/// The fire first: it stands where the chimney is. Gives what the rest is placed by.
fn fire(m: &mut Room) -> Setup {
    let (r, cx, ch, w) = (m.r.clone(), m.plan.hearth.x, m.plan.chimney.wide, m.wealth());
    let left = cx < 0.0;
    let (kind, own) = match m.d.s("trade") {
        "smith" => ("forge", opts! {wide: 1.25, bellows: if left { "right" } else { "left" }}),
        "baker" => ("oven", opts! {wide: 1.25}),
        _ => {
            let hood = if m.d.is("walls", "stone") { "stone" } else { "plaster" };
            ("hearth", opts! {wide: fixed(cap(ch + 0.5, 1.2, 1.35), 2), wealth: w, hood: hood})
        }
    };
    let t = m.make(kind, own.with(&opts! {high: fixed(r.h, 3), meets: "chimney of the house", ch: ch}));
    if let Some(e) = extent_of(&t) {
        let x = cap(cx, r.x0 - e.lo[0] + EDGE, r.x1 - e.hi[0] - EDGE);
        m.fire = m.add_fire(&t, box_at(&e, x, r.z0 - e.lo[2] + EDGE, 0.0));
    }
    let (fx, f) = (m.fire.x, m.fire);
    // the chimney's lip and stack: nothing is hung or stood where they are
    m.boxes.push(Block {
        x0: cx - ch / 2.0 - 0.26,
        x1: cx + ch / 2.0 + 0.26,
        z0: r.z0,
        z1: r.z0 + 0.55 + ch / 2.0 + 0.1,
        y0: 1.52,
        y1: r.h,
        kind: "chimney",
        hung: true,
        x: cx,
        z: r.z0 + 0.4,
        ..Block::default()
    });
    m.goals.push([fx, f.z1 + 0.42]);
    m.keep.push(Block { x0: fx - 0.55, x1: fx + 0.55, z0: f.z1, z1: f.z1 + 0.6, ..Block::default() });
    let (side, far) = if left { (Side::Left, Side::Right) } else { (Side::Right, Side::Left) };
    Setup { w, left, fx, fz: f.z1, side, far, far_end: if left { Along::Hi } else { Along::Lo }, mid: m.mid() }
}

/// A way up stands against the back wall, in the corner away from the fire if it can.
fn ladder(m: &mut Room, s: &Setup) {
    if m.plan.storeys.len() < 2 {
        return;
    }
    let t = m.make("ladderIn", opts! {high: fixed(m.r.h, 3), wide: 0.7, rail: "rope"});
    let Some(e) = extent_of(&t) else {
        return;
    };
    let (z0, z1) = (m.r.z0, m.r.z1);
    let (lo, hi) = (m.r.x0 - e.lo[0] + EDGE, m.r.x1 - e.hi[0] - EDGE);
    for x in if s.left { [hi, lo] } else { [lo, hi] } {
        let mut z = z0 - e.lo[2] + EDGE;
        while z < z1 - e.hi[2] {
            if m.put(&t, [x, z], 0.0, Fit { gap: 0.05, ..Fit::default() }).is_some() {
                return;
            }
            z += 0.15;
        }
    }
}

/// A large room gets more along its walls, so that none stands bare.
fn more(m: &mut Room, s: &Setup) {
    let (w, area) = (s.w, m.area());
    let extra: Vec<(&str, Val)> = match m.d.s("trade") {
        "home" => vec![
            ("chest", opts! {wealth: w, long: 0.8}),
            ("benchIn", opts! {long: 1.5, back: "rail"}),
            ("bed", opts! {wealth: if area > 40.0 { w } else { w.min(25.0) }}),
            ("shelf", opts! {load: "stores", long: 1.0, rows: 2.0}),
            ("barrel", opts! {}),
            ("chair", opts! {wealth: w}),
            ("woodpile", opts! {long: 1.0}),
        ],
        "smith" => vec![
            ("shelf", opts! {load: "tools", long: 1.2, rows: 2.0}),
            ("benchIn", opts! {long: 1.3}),
            ("barrel", opts! {}),
            ("woodpile", opts! {long: 1.0}),
            ("chest", opts! {wealth: w, lid: "flat"}),
            ("crate", opts! {}),
        ],
        "baker" => vec![
            ("shelf", opts! {load: "bread", long: 1.0, rows: 3.0}),
            ("sack", opts! {}),
            ("woodpile", opts! {long: 1.1}),
            ("barrel", opts! {}),
            ("benchIn", opts! {long: 1.2}),
        ],
        "tailor" => vec![
            ("benchIn", opts! {long: 1.4, back: "rail"}),
            ("shelf", opts! {load: "cloth", long: 1.0, rows: 2.0}),
            ("chest", opts! {wealth: w}),
            ("basket", opts! {}),
            ("chair", opts! {wealth: w}),
        ],
        "tavern" => vec![
            ("barrel", opts! {}),
            ("benchIn", opts! {long: 1.8, back: "rail"}),
            ("shelf", opts! {load: "crockery", long: 1.2, rows: 2.0}),
            ("benchIn", opts! {long: 1.6, back: "rail"}),
            ("crate", opts! {}),
        ],
        "store" => vec![("shelf", opts! {load: "stores", long: 1.2, rows: 3.0}), ("crate", opts! {}), ("barrel", opts! {}), ("sack", opts! {})],
        _ => Vec::new(),
    };
    let mut left = (round((area - 20.0) / 4.5) + 1.0).max(0.0);
    let walls = [Side::Front, Side::Left, Side::Right, Side::Back];
    let mut k = whole(m.draw.next() * 4.0) as usize;
    for (kind, o) in extra {
        if left <= 0.0 {
            break;
        }
        let mut fit = Fit::default();
        if kind == "bed" {
            // a second bed stands away from the first
            match m.bed {
                Some(bed) if area >= 28.0 => fit.apart = Some([bed.x, bed.z, 2.9]),
                _ => continue,
            }
        }
        let t = m.make(kind, o);
        let at = if m.draw.is(0.5) { Along::Lo } else { Along::Hi };
        let order: [Side; 4] = std::array::from_fn(|n| walls[(k + n) % 4]);
        if m.wall(&t, &order, at, fit).is_some() {
            left -= 1.0;
        }
        k += 1;
    }
}

impl Room {
    /// Before the window the day comes through best: the front one, else one of a side; the table goes there.
    pub fn by_light(&self, s: &Setup) -> Target {
        let of = |wall: Side| self.windows.iter().find(|q| q.wall == wall);
        let Some(win) = of(s.far).or_else(|| of(Side::Front)).or_else(|| of(s.side)) else {
            return Target { at: [s.mid[0], s.mid[1] + 0.2], turn: 0.0 };
        };
        let m = (win.a + win.b) / 2.0;
        match win.wall {
            Side::Front => Target { at: [m, self.r.z1 - (self.deep * 0.28).min(1.15)], turn: 0.0 },
            Side::Left => Target { at: [self.r.x0 + 1.15, m], turn: 90.0 },
            _ => Target { at: [self.r.x1 - 1.15, m], turn: 90.0 },
        }
    }

    /// A table with its seats, by the light. A long one that has no room is tried shorter.
    pub fn table(&mut self, long: f64, wish: TableWish) -> Option<Block> {
        let (target, wealth) = (wish.target, wish.wealth.unwrap_or(self.wealth()));
        let poor = wealth < 60.0;
        let mut found = None;
        for l in [long, long - 0.3, 0.9] {
            let t = self.make(
                "table",
                opts! {long: fixed(cap(l, 0.8, 2.6), 1), wide: if poor { 0.7 } else { 0.85 }, wealth: wealth, laid: wish.laid, light: wish.light, legs: if poor { "trestle" } else { "legs" }},
            );
            let turns = if target.turn != 90.0 { [0.0, 90.0] } else { [90.0, 0.0] };
            let gap = if wish.seats { 0.5 } else { 0.3 };
            found = self.spot(&t, target.at, &turns, Fit { gap, ..Fit::default() });
            if found.is_none() {
                found = self.spot(&t, target.at, &[0.0, 90.0], Fit { gap: 0.15, ..Fit::default() });
            }
            if found.is_some() {
                break;
            }
        }
        let t = found?;
        if !wish.seats {
            return found;
        }
        let along = t.turn == 0.0;
        let half = if along { t.z1 - t.z0 } else { t.x1 - t.x0 } / 2.0;
        let len = if along { t.x1 - t.x0 } else { t.z1 - t.z0 };
        // a along the table, b across it
        let at = |a: f64, b: f64| if along { [t.x + a, t.z + b] } else { [t.x + b, t.z - a] };
        let turn = |b: f64| if b < 0.0 { 0.0 } else { 180.0 } + if along { 0.0 } else { 90.0 };
        let near = Fit { gap: 0.01, ..Fit::default() };
        for s in [-1.0, 1.0] {
            let to = at(self.draw.within(-0.08, 0.08), s * (half + 0.22));
            if wealth < 70.0 || s < 0.0 {
                let bench = self.make("benchIn", opts! {long: fixed(cap(len - 0.3, 0.7, 2.4), 1), back: "none"});
                if self.put(&bench, to, turn(s), near).is_none() {
                    let stool = self.make("stool", opts! {});
                    self.put(&stool, to, turn(s), near);
                }
            } else {
                for e in [-0.28, 0.28] {
                    let to = at(e * len, s * (half + 0.3));
                    let chair = self.make("chair", opts! {wealth: wealth});
                    let turned = turn(s) + self.draw.within(-12.0, 12.0);
                    self.put(&chair, to, turned, Fit { gap: 0.005, ..Fit::default() });
                }
            }
        }
        let end = if self.draw.is(0.5) { 1.0 } else { -1.0 };
        let to = at(end * (len / 2.0 + 0.3), 0.0);
        let seat = if wealth > 55.0 { self.make("chair", opts! {wealth: wealth}) } else { self.make("stool", opts! {}) };
        let turned = if along {
            -90.0 * end
        } else if end > 0.0 {
            0.0
        } else {
            180.0
        } + self.draw.within(-9.0, 9.0);
        self.put(&seat, to, turned, near);
        found
    }
}
