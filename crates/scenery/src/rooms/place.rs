//! Finding a place for a thing: at a wall, free in the room, on the floor, under the ceiling.
use super::extent::{box_at, cap, extent_of, meet, name_of, Block, EDGE};
use super::{Room, Spot};
use crate::shapes::seed_or_one;
use crate::kinds::kind_of;
use crate::plan::Side;
use solid::math::{fixed, whole};
use solid::Val;

/// What is asked of a place.
#[derive(Clone, Copy, Debug)]
pub struct Fit {
    /// The least distance to other things.
    pub gap: f64,
    /// Whether the places before the door and the fire stay free.
    pub keep: bool,
    /// Whether nothing tall may stand before a window.
    pub wall: bool,
    /// A place to keep away from, and how far.
    pub apart: Option<[f64; 3]>,
    /// Hangs on the wall: nobody has to walk round it.
    pub hang: bool,
}
impl Default for Fit {
    fn default() -> Fit {
        Fit { gap: 0.04, keep: true, wall: true, apart: None, hang: false }
    }
}
/// Where along a wall a thing is wished.
#[derive(Clone, Copy, Debug)]
pub enum Along {
    Lo,
    Hi,
    Mid,
    At(f64),
}
/// How a thing is recorded once it stands.
#[derive(Clone, Copy, Debug, Default)]
struct How {
    on_wall: bool,
    hung: bool,
    fire: bool,
    /// Lies on the floor: it takes no room.
    flat: bool,
}

/// The turn of a thing with its back to a wall.
pub fn turn_of(wall: Side) -> f64 {
    match wall {
        Side::Back => 0.0,
        Side::Front => 180.0,
        Side::Left => 90.0,
        Side::Right => -90.0,
    }
}
/// Whether a wall runs along x.
pub fn across(wall: Side) -> bool {
    matches!(wall, Side::Back | Side::Front)
}

impl Room {
    /// The wealth of the house.
    pub fn wealth(&self) -> f64 {
        self.d.n("wealth")
    }
    /// A description of a thing with a seed of its own.
    pub fn make(&mut self, kind: &str, opts: Val) -> Val {
        self.made += 1.0;
        let seed = self.d.n("seed");
        let seed = (seed_or_one(seed) * 37.0 + self.made * 13.0) % 997.0 + 1.0;
        opts! {kind: kind, seed: seed}.with(&opts)
    }

    /// Whether a thing may stand in this box: inside the walls, on nothing, before no shutter, and the way stays open.
    fn fits(&self, b: &Block, o: &Fit) -> bool {
        let r = &self.r;
        if b.x0 < r.x0 + 0.008 || b.x1 > r.x1 - 0.008 || b.z0 < r.z0 + 0.008 || b.z1 > r.z1 - 0.008 || b.y1 > r.h + 0.001 {
            return false;
        }
        if o.keep && self.keep.iter().any(|k| meet(b, k, 0.0)) {
            return false;
        }
        if self.boxes.iter().any(|q| b.y0 < q.y1 + 0.03 && b.y1 > q.y0 - 0.03 && meet(b, q, o.gap)) {
            return false;
        }
        if let Some([x, z, far]) = o.apart {
            if ((b.x0 + b.x1) / 2.0 - x).hypot((b.z0 + b.z1) / 2.0 - z) < far {
                return false;
            }
        }
        if o.wall {
            for w in &self.windows {
                let near = match w.wall {
                    Side::Back => b.z0 < r.z0 + 0.35,
                    Side::Front => b.z1 > r.z1 - 0.35,
                    Side::Left => b.x0 < r.x0 + 0.35,
                    Side::Right => b.x1 > r.x1 - 0.35,
                };
                let along = if across(w.wall) { [b.x0, b.x1] } else { [b.z0, b.z1] };
                if near && b.y1 > w.sill + 0.03 && along[0] < w.b + 0.12 && along[1] > w.a - 0.12 {
                    return false;
                }
            }
        }
        o.hang || self.open(b)
    }
    fn add(&mut self, t: &Val, b: Block, how: How) -> Block {
        let b = Block { kind: name_of(t), on_wall: how.on_wall, hung: how.hung, fire: how.fire, ..b };
        let mut thing = t.clone();
        thing.set("at", [fixed(b.x, 3), fixed(self.r.y, 3), fixed(b.z, 3)]).set("turn", b.turn).set("inside", self.index as f64);
        self.things.push(thing);
        if !how.flat {
            self.boxes.push(b);
        }
        b
    }
    /// The fire stands where the chimney is, whatever else there is.
    pub fn add_fire(&mut self, t: &Val, b: Block) -> Block {
        self.add(t, b, How { fire: true, ..How::default() })
    }

    /// Puts a thing with its back to the first of these walls that has room for it, as near the wished place as it goes.
    pub fn wall(&mut self, t: &Val, walls: &[Side], aim: Along, o: Fit) -> Option<Block> {
        let e = extent_of(t)?;
        for &w in walls {
            let (turn, r) = (turn_of(w), &self.r);
            let b = box_at(&e, 0.0, 0.0, turn);
            let (lo, hi) = if across(w) { (r.x0 - b.x0 + EDGE, r.x1 - b.x1 - EDGE) } else { (r.z0 - b.z0 + EDGE, r.z1 - b.z1 - EDGE) };
            if hi < lo {
                continue;
            }
            let aim = match aim {
                Along::Lo => lo,
                Along::Hi => hi,
                Along::Mid => (lo + hi) / 2.0,
                Along::At(s) => s,
            };
            let mut list = vec![lo, hi];
            let mut s = lo + 0.1;
            while s < hi {
                list.push(s);
                s += 0.1;
            }
            list.sort_by(|a, b| (a - aim).abs().total_cmp(&(b - aim).abs()));
            let set = match w {
                Side::Back => r.z0 - b.z0 + EDGE,
                Side::Front => r.z1 - b.z1 - EDGE,
                Side::Left => r.x0 - b.x0 + EDGE,
                Side::Right => r.x1 - b.x1 - EDGE,
            };
            for s in list {
                let (x, z) = if across(w) { (s, set) } else { (set, s) };
                let b = box_at(&e, x, z, turn);
                if self.fits(&b, &o) {
                    return Some(self.add(t, b, How { on_wall: o.hang, ..How::default() }));
                }
            }
        }
        None
    }
    /// Makes a thing and puts it at one of these walls.
    pub fn wall_of(&mut self, kind: &str, opts: Val, walls: &[Side], aim: Along) -> Option<Block> {
        let t = self.make(kind, opts);
        self.wall(&t, walls, aim, Fit::default())
    }
    /// Puts a thing free in the room, as near the wished place as it goes, turned in the first of these ways that fits.
    pub fn spot(&mut self, t: &Val, to: Spot, turns: &[f64], o: Fit) -> Option<Block> {
        let e = extent_of(t)?;
        let r = &self.r;
        let mut list = Vec::new();
        let mut x = r.x0 + 0.1;
        while x < r.x1 {
            let mut z = r.z0 + 0.1;
            while z < r.z1 {
                list.push(((x - to[0]) * (x - to[0]) + (z - to[1]) * (z - to[1]), x, z));
                z += 0.12;
            }
            x += 0.12;
        }
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, x, z) in list {
            for &turn in turns {
                let b = box_at(&e, x, z, turn);
                if self.fits(&b, &o) {
                    return Some(self.add(t, b, How::default()));
                }
            }
        }
        None
    }
    /// Makes a thing and puts it free in the room.
    pub fn spot_of(&mut self, kind: &str, opts: Val, to: Spot, turns: &[f64]) -> Option<Block> {
        let t = self.make(kind, opts);
        self.spot(&t, to, turns, Fit::default())
    }
    /// Puts a thing at exactly this place, or not at all.
    pub fn put(&mut self, t: &Val, at: Spot, turn: f64, o: Fit) -> Option<Block> {
        let b = box_at(&extent_of(t)?, at[0], at[1], turn);
        self.fits(&b, &o).then(|| self.add(t, b, How::default()))
    }

    /// Loose small things in the corners.
    pub fn corners(&mut self, kinds: &[&str]) {
        let r = &self.r;
        let list = [[r.x0, r.z0], [r.x1, r.z0], [r.x1, r.z1], [r.x0, r.z1]];
        let from = whole(self.draw.next() * 4.0) as usize;
        for (n, kind) in kinds.iter().enumerate() {
            if kind_of(kind).is_none() {
                continue;
            }
            let t = self.make(kind, Val::map());
            let turn = self.draw.within(-25.0, 25.0);
            self.spot(&t, list[(from + n) % 4], &[turn], Fit { gap: 0.03, ..Fit::default() });
        }
    }
    /// A rug lies under things: only the fire's stones and the walls hold it off.
    pub fn rug(&mut self, at: Spot, long: f64, wide: f64, turn: f64) {
        let weave = if self.wealth() < 45.0 { "hide" } else { *self.draw.of(&["striped", "bordered"]) };
        let t = self.make("rug", opts! {long: fixed(long, 1), wide: fixed(wide, 1), weave: weave});
        let Some(e) = extent_of(&t) else {
            return;
        };
        let (r, b) = (&self.r, box_at(&e, 0.0, 0.0, turn));
        let x = cap(at[0], r.x0 - b.x0 + 0.05, r.x1 - b.x1 - 0.05);
        let z = cap(at[1], r.z0 - b.z0 + 0.05, r.z1 - b.z1 - 0.05);
        let b = box_at(&e, x, z, turn);
        if !self.boxes.iter().any(|q| (q.fire || q.kind == "ladderIn") && meet(&b, q, 0.0)) {
            self.add(&t, b, How { flat: true, ..How::default() });
        }
    }
    /// A ring of candles under the ceiling, where it is high enough and nothing tall stands.
    pub fn candles(&mut self, at: Spot) {
        if self.r.h < 2.4 {
            return;
        }
        let count = if self.wealth() > 75.0 { 8.0 } else { 5.0 };
        let t = self.make("candles", opts! {high: fixed(self.r.h, 3), count: count});
        let Some(e) = extent_of(&t) else {
            return;
        };
        let b = box_at(&e, at[0], at[1], 0.0);
        if !self.boxes.iter().any(|q| b.y0 < q.y1 && meet(&b, q, 0.0)) {
            self.add(&t, b, How { hung: true, ..How::default() });
        }
    }
}
