//! A building of the plan as a house of solids: the same footprint, the same doors and windows, on generated towns.
mod common;

use scenery::plan::{hole_at, Side};
use setting::plan::{house_of, Town};
use setting::Season;
use world::built::{OpeningKind, Rect};

#[test]
fn every_building_is_a_house_with_the_doors_and_windows_of_its_plan() {
    let mut houses = 0;
    for seed in common::SEEDS {
        let world = common::town(seed);
        let town = Town::of(&world);
        for b in &world.built {
            let house = house_of(&town, b.place).unwrap_or_else(|| panic!("seed {seed}: no house for {:?}", b.place));
            houses += 1;
            let mut wanted: Vec<(bool, [f64; 3])> = Vec::new();
            for l in b.levels.iter().filter(|l| l.nr >= 0) {
                for o in l.openings.iter().filter(|o| o.out.is_some()) {
                    let [x, z] = town.span(o.cells.in_units()).mid();
                    wanted.push((o.kind == OpeningKind::Window, [x, house.floor(l.nr), z]));
                }
            }
            let mut built = Vec::new();
            for (n, storey) in house.plan.storeys.iter().enumerate() {
                for side in Side::ALL {
                    for h in house.plan.holes(side, n) {
                        let (p, _) = hole_at(&house.plan, side, h, n);
                        let [x, z] = house.world([p[0], p[2]]);
                        built.push((h.what == "window", [x, storey.y, z]));
                    }
                }
            }
            assert_eq!(wanted.len(), built.len(), "seed {seed} place {:?}", b.place);
            for (window, p) in &wanted {
                // the hole is measured on the outer face, the opening in the middle of its cells
                let there = |q: &&(bool, [f64; 3])| q.0 == *window && (q.1[0] - p[0]).abs() < 0.16 && (q.1[2] - p[2]).abs() < 0.16 && (q.1[1] - p[1]).abs() < 1e-9;
                assert!(built.iter().any(|q| there(&q)), "seed {seed} place {:?}: no hole at {p:?} in {built:?}", b.place);
            }
            let c = b.level(0).unwrap().cells;
            let foot = town.span(Rect::new(c.x0, c.y0, c.x1, c.y1).in_units());
            let own = house.local_span(&foot);
            assert!((own.x0 + house.plan.w / 2.0).abs() < 1e-9 && (own.z1 - house.plan.d / 2.0).abs() < 1e-9);
            assert_eq!(house.plan.wells.len(), b.links.len());
        }
    }
    println!("{houses} houses");
}

#[test]
fn a_house_is_built_the_same_twice_and_changes_with_the_season() {
    let world = common::town(3);
    let town = Town::of(&world);
    let house = house_of(&town, world.built[0].place).unwrap();
    let again = house_of(&Town::of(&world), world.built[0].place).unwrap();
    let (a, b, snow) = (house.mesh(Season::Summer), again.mesh(Season::Summer), house.mesh(Season::Winter));
    assert!(a.nt() > 1000 && a.v == b.v && a.i == b.i);
    assert!(snow.v != a.v);
}
