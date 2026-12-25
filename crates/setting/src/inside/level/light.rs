//! What lights a room that has neither fire nor window: a lantern on its wall, and by day what comes through its doorways.

use super::{Level, What};
use crate::plan::{turn_of, Span, Town};
use solid::math::V3;
use solid::mesh::When;
use solid::{Lamp, Val};
use world::built::{OpeningKind, Side};

/// How high a wall lantern hangs: over the heads, and in a cellar right under the ceiling.
const LANTERN: [f64; 2] = [2.0, 1.95];

/// The daylight that a room without a window has from the rooms beside it that have one, a soft light in each doorway
/// between them; `floor`: the height of the floor.
pub(super) fn borrowed(town: &Town, level: &world::built::Level, floor: f64) -> Vec<Lamp> {
    let windowed = |r: &world::built::Room| level.openings.iter().any(|o| o.kind == OpeningKind::Window && o.beside(r));
    let mut out = Vec::new();
    for dark in level.rooms.iter().filter(|r| !windowed(r)) {
        let room = town.span(dark.cells.in_units());
        for o in level.openings.iter().filter(|o| o.kind != OpeningKind::Window && o.beside(dark)) {
            if !level.rooms.iter().any(|r| r.cells != dark.cells && o.beside(r) && windowed(r)) {
                continue;
            }
            // a step into the dark room
            let [x, z] = town.span(o.cells.in_units()).mid();
            let inner = room.within(0.5_f64.min(room.wide() / 2.0).min(room.deep() / 2.0));
            let p = [x.clamp(inner.x0, inner.x1), floor + 1.7, z.clamp(inner.z0, inner.z1)];
            out.push(Lamp { p, color: [0.72, 0.78, 0.9], reach: 4.6, strength: 0.5, when: When::Day });
        }
    }
    out
}

impl Level {
    /// A lantern on a free stretch of a wall of a room, the longest there is.
    pub(super) fn lantern(&mut self, town: &Town, level: &world::built::Level, room: usize) {
        let r = town.span(level.rooms[room].cells.in_units());
        let taken: Vec<Span> = level.openings.iter().map(|o| town.span(o.cells.in_units())).collect();
        let blocks = self.blocks(town, level);
        let others: Vec<[f64; 2]> = blocks.iter().filter(|b| b.on_wall).map(|b| [b.x, b.z]).collect();
        let mut best: Option<(f64, V3, f64)> = None;
        for side in Side::ALL {
            let lying = matches!(side, Side::North | Side::South);
            let long = if lying { r.wide() } else { r.deep() };
            for n in 1..8 {
                let t = long * f64::from(n) / 8.0;
                let [x, z] = match side {
                    Side::North => [r.x0 + t, r.z0],
                    Side::South => [r.x0 + t, r.z1],
                    Side::West => [r.x0, r.z0 + t],
                    Side::East => [r.x1, r.z0 + t],
                };
                let clear = taken.iter().map(|s| (s.x0 - x).max(x - s.x1).max(0.0).hypot((s.z0 - z).max(z - s.z1).max(0.0))).fold(1.0, f64::min);
                // stairs and whatever is tall stand in its light
                let shut = blocks.iter().any(|b| b.y1 > 1.7 && x > b.x0 - 0.2 && x < b.x1 + 0.2 && z > b.z0 - 0.2 && z < b.z1 + 0.2);
                let apart = others.iter().map(|q| (q[0] - x).hypot(q[1] - z)).fold(5.0, f64::min);
                let worth = clear + apart * 0.3 - (t / long - 0.5).abs() * 0.3 - if shut { 2.0 } else { 0.0 };
                if best.is_none_or(|b| worth > b.0) {
                    best = Some((worth, [x, self.house.floor(level.nr), z], turn_of(side.back())));
                }
            }
        }
        if let Some((_, at, turn)) = best {
            let mut d = Val::map();
            d.set("kind", "wallLamp").set("seed", room as f64 + 1.0).set("on", "on a wall").set("high", LANTERN[usize::from(level.nr < 0)]);
            self.put(d, at, turn, None, What::Shell);
        }
    }
}
