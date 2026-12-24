//! What stands in the room of each trade, in the order in which it finds its place.
use super::extent::cap;
use super::furnishing::{TableWish, Target};
use super::place::{turn_of, Along, Fit};
use super::{Room, Spot};
use crate::plan::Side;
use solid::math::{fixed, whole};

/// What the furniture is placed by.
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    /// The wealth of the house.
    pub w: f64,
    /// Whether the fire stands in the left half.
    pub left: bool,
    /// The middle of the fire along x, and its front.
    pub fx: f64,
    pub fz: f64,
    /// The side wall near the fire, and the other one.
    pub side: Side,
    pub far: Side,
    /// The end of the back or the front wall that is away from the fire.
    pub far_end: Along,
    pub mid: Spot,
}
impl Setup {
    /// So far from the fire, away from its side wall.
    fn off(&self, by: f64) -> f64 {
        self.fx + if self.left { by } else { -by }
    }
    /// `a` with the fire in the left half, else `-a`.
    fn sided(&self, a: f64) -> f64 {
        if self.left {
            a
        } else {
            -a
        }
    }
}
use Along::{At, Lo, Mid};
use Side::{Back, Front};

impl Room {
    /// Puts in what the trade of the house needs.
    pub fn trade(&mut self, s: &Setup) {
        match self.d.s("trade") {
            "smith" => self.smith(s),
            "baker" => self.baker(s),
            "tailor" => self.tailor(s),
            "tavern" => self.tavern(s),
            "store" => self.store(s),
            _ => self.home(s),
        }
    }

    fn smith(&mut self, s: &Setup) {
        let (w, side, far) = (s.w, s.side, s.far);
        let anvil = self.make("anvil", opts! {big: 1.05});
        let turn = self.draw.within(-12.0, 12.0);
        self.anvil = self.spot(&anvil, [s.off(0.55), s.fz + 0.95], &[turn], Fit { gap: 0.3, keep: false, ..Fit::default() });
        if let Some(a) = self.anvil {
            self.goals.push([a.x, a.z1 + 0.38]);
        }
        self.corners(&["barrel", "sack", "crate"]);
        self.wall_of("shelf", opts! {load: "tools", long: 1.4, rows: 3.0}, &[side, far], Mid);
        self.wall_of("table", opts! {long: 1.5, wide: 0.65, laid: "work", legs: "legs", wealth: w}, &[far, Front], Mid);
        self.wall_of("shelf", opts! {load: "tools", long: 1.0, rows: 2.0}, &[Back, far, Front], s.far_end);
        self.wall_of("chest", opts! {wealth: w, lid: "flat"}, &[Front, far], s.far_end);
        self.spot_of("stool", opts! {}, [s.fx, s.mid[1] + 0.8], &[0.0]);
    }

    fn baker(&mut self, s: &Setup) {
        let (w, side, far) = (s.w, s.side, s.far);
        let low = Fit { wall: false, ..Fit::default() };
        let counter = self.make("counter", opts! {wares: "food", long: 1.6, light: "candle"});
        if self.wall(&counter, &[Front], s.far_end, low).is_none() {
            let counter = self.make("counter", opts! {wares: "food", long: 1.2, light: "candle"});
            self.wall(&counter, &[Front, far], s.far_end, low);
        }
        let target = Target { at: [s.off(1.1), s.mid[1]], turn: 0.0 };
        self.table(1.6, TableWish { seats: false, laid: "bread", ..TableWish::at(target) });
        self.wall_of("shelf", opts! {load: "bread", long: 1.5, rows: 3.0}, &[Back, far], s.far_end);
        self.wall_of("shelf", opts! {load: "stores", long: 1.2, rows: 3.0}, &[far, side], Mid);
        self.corners(&["sack", "sack", "barrel", "basket"]);
        self.wall_of("chest", opts! {wealth: w}, &[side, Front], Mid);
        self.spot_of("stool", opts! {}, [s.fx + 1.0, s.fz + 0.6], &[0.0]);
    }

    fn tailor(&mut self, s: &Setup) {
        let (w, side, far) = (s.w, s.side, s.far);
        let woven = whole(self.draw.within(25.0, 75.0)) as f64;
        let colour = *self.draw.of(&["red", "blue", "ochre", "green"]);
        self.wall_of("loom", opts! {wide: 1.2, woven: woven, colour: colour}, &[far, side, Back], Mid);
        let light = self.by_light(s);
        self.table(1.6, TableWish { seats: false, laid: "cloth", ..TableWish::at(light) });
        self.wall_of("shelf", opts! {load: "cloth", long: 1.4, rows: 3.0}, &[Back, side], s.far_end);
        self.spot_of("spinning", opts! {}, [s.off(1.0), s.fz + 0.5], &[s.sided(-25.0)]);
        self.spot_of("stool", opts! {}, [s.off(0.9), s.fz + 1.1], &[0.0]);
        self.wall_of("chest", opts! {wealth: w}, &[Front, side], Mid);
        self.wall_of("cupboard", opts! {wealth: w, long: 0.9}, &[side, far, Back], Mid);
        self.spot_of("chair", opts! {wealth: w}, [light.at[0], light.at[1] - 0.7], &[0.0, 30.0]);
        self.rug([s.fx, s.fz + 0.7], 1.5, 1.0, 0.0);
        if w > 55.0 {
            self.candles(s.mid);
        }
    }

    fn tavern(&mut self, s: &Setup) {
        let (w, side, far, mid) = (s.w, s.side, s.far, s.mid);
        // the counter keeps a passage behind it, its casks and jugs at its back
        let (inward, wx) = if far == Side::Left { (1.0, self.r.x0) } else { (-1.0, self.r.x1) };
        let (z0, z1) = (self.r.z0, self.r.z1);
        let len = fixed(cap(self.deep * 0.45, 1.2, 2.4), 1);
        let c = self.make("counter", opts! {wares: "tavern", long: len, light: "candle"});
        self.counter_side = Some(far);
        self.counter = self
            .put(&c, [wx + inward * 1.26, z0 + len / 2.0 + 0.6], turn_of(far), Fit { gap: 0.0, wall: false, ..Fit::default() })
            .or_else(|| self.wall(&c, &[far, Back], Mid, Fit { wall: false, ..Fit::default() }));
        self.wall_of("shelf", opts! {load: "crockery", long: fixed(cap(len - 0.4, 0.9, 1.8), 1), rows: 3.0}, &[far], At(z0 + len / 2.0 + 0.55));
        self.corners(&["barrel", "barrel"]);
        self.wall_of("barrel", opts! {}, &[far, Back], Lo);
        self.wall_of("barrel", opts! {}, &[far, Back], Lo);
        let across = wx + inward * (self.wide - 1.2);
        for (i, at) in [[mid[0] - inward * -0.5, mid[1] + 0.3], [across, z1 - 1.3], [across, z0 + 1.2]].into_iter().enumerate() {
            if i > 0 && self.area() <= 22.0 + i as f64 * 8.0 {
                continue;
            }
            let target = Target { at, turn: if i > 0 { 90.0 } else { 0.0 } };
            let table = self.table(1.3, TableWish { wealth: Some(w.min(55.0)), light: if i == 2 { "none" } else { "candle" }, ..TableWish::at(target) });
            if let (Some(t), true) = (table, i < 2) {
                self.candles([t.x, t.z]);
            }
        }
        self.spot_of("stool", opts! {}, [s.off(1.1), s.fz + 0.4], &[0.0]);
        self.wall_of("chest", opts! {wealth: w}, &[Front, side], Mid);
    }

    fn store(&mut self, s: &Setup) {
        let (w, side, far, mid) = (s.w, s.side, s.far, s.mid);
        let counter = self.make("counter", opts! {wares: "goods", light: "candle", long: fixed(cap(self.wide * 0.3, 1.2, 2.2), 1)});
        let to = [mid[0] + if self.plan.door.x > 0.0 { -0.9 } else { 0.9 }, mid[1] + 0.35];
        self.counter = self.spot(&counter, to, &[0.0, 90.0], Fit { gap: 0.55, ..Fit::default() });
        let by_door = At(self.r.z0 + 0.8);
        for (walls, load, at) in [([Back, side], "stores", s.far_end), ([far, Back], "crockery", Mid), ([side, Back], "cloth", Mid), ([far, Front], "stores", by_door)] {
            self.wall_of("shelf", opts! {load: load, long: 1.5, rows: 4.0}, &walls, at);
        }
        self.corners(&["crate", "sack", "barrel", "sack", "basket", "crate"]);
        self.wall_of("chest", opts! {wealth: w}, &[Front, side, far], s.far_end);
        self.spot_of("stool", opts! {}, [s.fx + 1.0, s.fz + 0.6], &[0.0]);
        if w > 50.0 {
            self.candles(mid);
        }
    }

    /// A home: the bed in the corner farthest from the door, the table by the light.
    fn home(&mut self, s: &Setup) {
        let (w, side, far, mid, area) = (s.w, s.side, s.far, s.mid, self.area());
        let wide = if w > 40.0 && area > 22.0 { "double" } else { "single" };
        let bed = self
            .wall_of("bed", opts! {wealth: w, wide: wide}, &[Back], s.far_end)
            .or_else(|| self.wall_of("bed", opts! {wealth: w, wide: wide}, &[far, Back], Lo))
            .or_else(|| self.wall_of("bed", opts! {wealth: w}, &[far, side, Front, Back], Lo));
        self.bed = bed;
        let light = self.by_light(s);
        self.table(cap(self.wide * 0.24, 1.1, 1.8), TableWish::at(light));
        if w > 40.0 {
            let (long, tall) = if w > 70.0 { (1.3, 1.95) } else { (1.0, 1.7) };
            self.wall_of("cupboard", opts! {wealth: w, long: long, tall: tall}, &[Back, side, far], Mid);
        }
        let by_fire = At(self.r.z0 + 1.6);
        if self.wall_of("shelf", opts! {load: "crockery", long: 1.1, rows: if w > 40.0 { 3.0 } else { 2.0 }}, &[side, Back], by_fire).is_none() {
            self.wall_of("shelf", opts! {load: "crockery", long: 0.8, rows: 2.0}, &[Back, far, Front], Mid);
        }
        let at_its_foot = bed.and_then(|b| {
            let chest = self.make("chest", opts! {wealth: w, long: 0.9});
            self.put(&chest, [b.x, b.z1 + 0.32], 0.0, Fit::default())
        });
        if at_its_foot.is_none() {
            self.wall_of("chest", opts! {wealth: w}, &[Front, far, side], s.far_end);
        }
        if (self.draw.is(0.6) || w > 65.0) && area > 22.0 {
            let rock = whole(self.draw.within(-4.0, 4.0)) as f64;
            let to = bed.map_or([mid[0], self.r.z0 + 0.8], |b| [b.x + s.sided(-1.1), b.z0 + 0.7]);
            self.spot_of("cradle", opts! {rock: rock}, to, &[s.sided(-12.0), 90.0, 0.0]);
        }
        if self.draw.is(0.7) && area > 19.0 {
            self.spot_of("spinning", opts! {}, [s.off(1.15), s.fz + 0.45], &[s.sided(-30.0), 0.0]);
        }
        let turn = self.draw.within(-40.0, 40.0);
        self.spot_of("stool", opts! {}, [s.off(0.85), s.fz + 0.45], &[turn]);
        if w < 60.0 && self.draw.is(0.6) {
            self.wall_of("benchIn", opts! {long: 1.2, back: "rail"}, &[side, Front], Mid);
        }
        self.corners(if w < 40.0 { &["barrel", "sack", "bucket", "basket"] } else { &["basket", "bucket"] });
        let (long, deep) = if w > 60.0 { (1.7, 1.1) } else { (1.3, 0.9) };
        self.rug([s.fx, s.fz + 0.72], long, deep, 0.0);
        if let (Some(b), true) = (bed, w > 65.0) {
            self.rug([b.x + s.sided(-1.0) * 0.95, (b.z0 + b.z1) / 2.0], 1.6, 0.8, 90.0);
        }
        if w > 55.0 {
            let table = self.boxes.iter().find(|q| q.kind == "table");
            self.candles(table.map_or(mid, |t| [t.x, t.z]));
        }
    }
}
