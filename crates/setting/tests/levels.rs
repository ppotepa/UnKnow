//! Every level of every building of generated towns: what stands on it lies where the plan has it, and who walks where
//! the plan lets them touches nothing.
mod common;

use common::{meets, town, triangle, Block, SEEDS};
use setting::plan::{house_of, Town};
use setting::{Pick, Setting};
use std::collections::BTreeMap;
use world::built::{Cell, FixtureKind, OpeningKind, Rect};

/// A body is 24 cm round and 1.80 m high; what lies flat on the floor is stepped on.
const BODY: f64 = 0.24;
const TALL: f64 = 1.8;
const STEP: f64 = 0.06;

/// Triangles by the cells of the plan they touch.
struct Net {
    all: Vec<(i32, String, [solid::V3; 3])>,
    cells: BTreeMap<(i32, i32), Vec<usize>>,
}
impl Net {
    fn near(&self, b: &Block, cell: f64) -> Option<(i32, String, [solid::V3; 3])> {
        let on = |v: f64| (v / cell).floor() as i32;
        for x in on(b.lo[0])..=on(b.hi[0]) {
            for z in on(b.lo[2])..=on(b.hi[2]) {
                for &n in self.cells.get(&(x, z)).into_iter().flatten() {
                    if meets(&self.all[n].2, b) {
                        return Some(self.all[n].clone());
                    }
                }
            }
        }
        None
    }
}

#[test]
fn what_stands_on_a_level_lies_where_the_plan_has_it_and_nobody_walks_into_it() {
    let (mut fixtures, mut bodies, mut doorways, mut faults) = (0, 0, 0, Vec::new());
    for seed in SEEDS {
        let world = town(seed);
        let town = Town::of(&world);
        let mut setting = Setting::new(&world, solid::looks::start());
        let cell = f64::from(world::built::CELL) * town.m();
        for b in &world.built {
            let house = house_of(&town, b.place).unwrap();
            for level in &b.levels {
                let name = format!("seed {seed} place {} ({:?}) level {}", b.place.0, town.place(b.place).unwrap().kind, level.nr);
                let w = setting.level_world(b.place, level.nr).unwrap_or_else(|| panic!("{name} has no world"));
                let floor = house.floor(level.nr);
                let mut shown = vec![false; level.fixtures.len()];
                let mut net = Net { all: Vec::new(), cells: BTreeMap::new() };
                for l in &w.lumps {
                    let pick = setting.named(b.place, level.nr, l.thing);
                    let mut ladder = false;
                    if let Some(Pick::Fixture { level: nr, fixture, .. }) = &pick {
                        let f = &b.level(*nr).unwrap().fixtures[*fixture];
                        ladder = f.kind == FixtureKind::Hatch;
                        if *nr == level.nr {
                            shown[*fixture] = true;
                        }
                        fixtures += 1;
                        let s = town.span(f.floor).within(-0.05);
                        // the ladder of a hatch stands in the cellar, its foot before the hatch
                        let all = (l.v0..l.v1).map(|n| [0, 1, 2].map(|a| f64::from(w.v[n * 8 + a]))).filter(|p| !ladder || p[1] > floor);
                        let out = all.filter(|p| !s.holds(p[0], p[2])).map(|p| (s.x0 - p[0]).max(p[0] - s.x1).max(s.z0 - p[2]).max(p[2] - s.z1)).fold(0.0, f64::max);
                        if out > 0.0 {
                            faults.push(format!("{name}: {:?} {fixture} stands {out:.3} m over the edge of its floor", f.kind));
                        }
                    }
                    if ladder && level.nr < 0 {
                        continue;
                    }
                    for t in l.t0..l.t1 {
                        let p = triangle(&w.v, &w.i, t);
                        let (lo, hi) = ([0, 1, 2].map(|a| p[0][a].min(p[1][a]).min(p[2][a])), [0, 1, 2].map(|a| p[0][a].max(p[1][a]).max(p[2][a])));
                        if hi[1] < floor + STEP || lo[1] > floor + TALL {
                            continue;
                        }
                        let on = |v: f64| (v / cell).floor() as i32;
                        net.all.push((l.thing, w.part_tag[usize::from(w.tp[t])].clone(), p));
                        for x in on(lo[0])..=on(hi[0]) {
                            for z in on(lo[2])..=on(hi[2]) {
                                net.cells.entry((x, z)).or_default().push(net.all.len() - 1);
                            }
                        }
                    }
                }
                for (i, _) in shown.iter().enumerate().filter(|(_, s)| !**s) {
                    faults.push(format!("{name}: {:?} {i} is not shown", level.fixtures[i].kind));
                }
                let block = |x: f64, z: f64, a: f64, b: f64| Block { lo: [x - a, floor + STEP, z - b], hi: [x + a, floor + TALL, z + b] };
                let mut said = |setting: &mut Setting, what: String, hit: (i32, String, [solid::V3; 3])| {
                    let who = setting.named(b.place, level.nr, hit.0);
                    let who = match &who {
                        Some(Pick::Fixture { level: nr, fixture, .. }) => format!("{:?} of level {nr}", b.level(*nr).unwrap().fixtures[*fixture].kind),
                        q => format!("{q:?} thing {}", hit.0),
                    };
                    faults.push(format!("{name}: {what} meets {who} ({}) at {:.2?}", hit.1, hit.2));
                };
                for o in level.openings.iter().filter(|o| o.kind != OpeningKind::Window) {
                    doorways += 1;
                    let s = town.span(o.cells.in_units());
                    let [x, z] = s.mid();
                    let (a, c) = if s.wide() > s.deep() { (0.24, s.deep() / 2.0) } else { (s.wide() / 2.0, 0.24) };
                    if let Some(hit) = net.near(&block(x, z, a, c), cell) {
                        said(&mut setting, format!("the way through {:?}", o.cells), hit);
                    }
                }
                let lattice = level.lattice(town.tile_cm);
                for y in lattice.cells.y0..lattice.cells.y1 {
                    for x in lattice.cells.x0..lattice.cells.x1 {
                        if !lattice.free(Cell::new(x, y)) {
                            continue;
                        }
                        bodies += 1;
                        let [mx, mz] = town.span(Rect::new(x, y, x + 1, y + 1).in_units()).mid();
                        // a round body as three boxes
                        let hit = [(BODY, 0.09), (0.09, BODY), (0.17, 0.17)].into_iter().find_map(|(a, b)| net.near(&block(mx, mz, a, b), cell));
                        if let Some(hit) = hit {
                            said(&mut setting, format!("a body in ({x}, {y})"), hit);
                        }
                    }
                }
            }
        }
    }
    println!("{fixtures} fixtures, {bodies} bodies, {doorways} doorways, {} faults", faults.len());
    if !faults.is_empty() {
        faults.iter().step_by(faults.len().div_ceil(60)).for_each(|f| println!("{f}"));
        panic!("{} faults", faults.len());
    }
}
