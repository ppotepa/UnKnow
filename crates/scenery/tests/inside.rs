//! What the kinds of the inside must be, for twelve seeds, every choice and both ends of every range: nothing floats,
//! nothing passes the floor or the ceiling, doorways and wells are free, treads are even.
use scenery::check::{differs, loose};
use scenery::houses::house_with;
use scenery::plan::{house_plan, Plan, Well};
use scenery::usable::parts_of;
use scenery::{build, kinds, plain_of, Kind};
use solid::math::{add, app, cross, dot, ry, sub, RAD, V3};
use solid::{Draw, Kit, Mesh, Val};

const SEEDS: u32 = 12;

/// The kinds of this group.
fn group() -> impl Iterator<Item = &'static Kind> {
    kinds().iter().filter(|k| k.group == "inside")
}
fn mesh(d: &Val) -> Mesh {
    build(d).expect("a kind").mesh
}
fn number(x: f64) -> Val {
    Val::from(x)
}
/// A box `{x0, x1, z0, z1}`.
fn well(x0: f64, x1: f64, z0: f64, z1: f64) -> Val {
    let mut w = Val::map();
    w.set("x0", x0).set("x1", x1).set("z0", z0).set("z1", z1);
    w
}
fn door(at: f64, wide: f64, hinge: &str) -> Val {
    let mut w = Val::map();
    w.set("at", at).set("wide", wide).set("high", 1.96).set("hinge", hinge);
    w
}
/// Every description of a kind that is checked: seeds, each choice with three seeds, both ends of each range with two,
/// and, where a kind takes a list, some with it.
fn cases(kind: &Kind) -> Vec<Val> {
    let plain = |seed: u32| {
        let mut d = plain_of(kind.name);
        d.set("seed", f64::from(seed));
        d
    };
    let mut all: Vec<Val> = (1..=SEEDS).map(plain).collect();
    for c in &kind.choose {
        for v in &c.values {
            for seed in 1..=SEEDS {
                let mut d = plain(seed);
                d.set(c.key, *v);
                all.push(d);
            }
        }
    }
    for g in &kind.range {
        for v in [g.least, g.most] {
            for seed in [2, 7] {
                let mut d = plain(seed);
                d.set(g.key, v);
                all.push(d);
            }
        }
    }
    // the largest and the smallest of all at once, with every choice
    for biggest in [false, true] {
        let mut d = plain(3);
        for g in &kind.range {
            d.set(g.key, if biggest { g.most } else { g.least });
        }
        all.push(d.clone());
        for c in &kind.choose {
            for v in &c.values {
                let mut q = d.clone();
                q.set(c.key, *v);
                all.push(q);
            }
        }
    }
    let more: Vec<Val> = all
        .iter()
        .filter_map(|d| {
            let mut d = d.clone();
            match kind.name {
                "partition" => d.set("doors", Val::List(vec![door(0.4, 0.9, "left")])),
                "cellar" => d.set("well", well(-0.4, 0.4, -d.n("deep") / 2.0, -d.n("deep") / 2.0 + 0.9)),
                _ => return None,
            };
            Some(d)
        })
        .collect();
    all.extend(more);
    all
}

/// Whether a triangle meets a box: the thirteen axes that could part them.
fn meets(t: [V3; 3], lo: V3, hi: V3) -> bool {
    let mid: V3 = std::array::from_fn(|a| (lo[a] + hi[a]) / 2.0);
    let half: V3 = std::array::from_fn(|a| (hi[a] - lo[a]) / 2.0);
    let v = t.map(|p| sub(p, mid));
    let e = [sub(v[1], v[0]), sub(v[2], v[1]), sub(v[0], v[2])];
    let own = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut axes = own.to_vec();
    axes.push(cross(e[0], e[1]));
    axes.extend(own.iter().flat_map(|&a| e.iter().map(move |&b| cross(a, b))));
    axes.iter().all(|&a| {
        let on = v.map(|p| dot(p, a));
        let reach = half[0] * a[0].abs() + half[1] * a[1].abs() + half[2] * a[2].abs();
        on.iter().fold(f64::INFINITY, |m, &x| m.min(x)) <= reach && on.iter().fold(f64::NEG_INFINITY, |m, &x| m.max(x)) >= -reach
    })
}
fn corners(m: &Mesh, t: usize) -> [V3; 3] {
    [0, 1, 2].map(|c| m.place(m.i[t * 3 + c] as usize))
}
/// The names of the parts with a triangle in a box, each once.
fn within(m: &Mesh, lo: V3, hi: V3) -> Vec<String> {
    let mut names: Vec<String> = (0..m.nt()).filter(|&t| meets(corners(m, t), lo, hi)).map(|t| m.parts[usize::from(m.tp[t])].clone()).collect();
    names.sort();
    names.dedup();
    names
}
/// The lowest and the highest place of the parts whose name `keep` takes.
fn heights(m: &Mesh, keep: impl Fn(&str) -> bool) -> (f64, f64) {
    let all = (0..m.nt()).filter(|&t| keep(m.parts[usize::from(m.tp[t])].split('|').next().unwrap_or(""))).flat_map(|t| corners(m, t));
    all.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[1]), b.max(p[1])))
}

#[test]
fn a_triangle_meets_a_box_or_not() {
    let t = [[-5.0, 0.5, -5.0], [5.0, 0.5, -5.0], [0.0, 0.5, 9.0]];
    assert!(meets(t, [0.0; 3], [1.0; 3]));
    assert!(!meets(t, [0.0, 0.6, 0.0], [1.0; 3]));
    // its box meets, the triangle does not
    assert!(!meets([[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0]], [3.0, 3.0, -1.0], [4.0, 4.0, 1.0]));
}

#[test]
fn nothing_floats_and_the_same_words_give_the_same_solid() {
    let mut faults = Vec::new();
    for kind in group() {
        let (mut least, mut most) = (usize::MAX, 0);
        for d in cases(kind) {
            let m = mesh(&d);
            (least, most) = (least.min(m.nt()), most.max(m.nt()));
            let air = loose(&m);
            if !air.is_empty() {
                faults.push(format!("{}: in the air: {}", d.write(), air.join(", ")));
            }
            if differs(&m, &mesh(&d)) {
                faults.push(format!("{}: another solid the second time", d.write()));
            }
            if m.v.iter().any(|x| !x.is_finite()) {
                faults.push(format!("{}: a number that is none", d.write()));
            }
        }
        let plain = mesh(&plain_of(kind.name)).nt();
        println!("{}: {plain} triangles as it is, {least} to {most}", kind.name);
        if plain < 250 || most > 4500 {
            faults.push(format!("{}: {plain} triangles as it is, at most {most}", kind.name));
        }
        let mut other = plain_of(kind.name);
        other.set("seed", 2.0);
        assert!(differs(&mesh(&plain_of(kind.name)), &mesh(&other)), "{}: the seed changes nothing", kind.name);
    }
    assert!(faults.is_empty(), "{} faults, first:\n{}", faults.len(), faults[..faults.len().min(12)].join("\n"));
}

#[test]
fn nothing_passes_its_floor_or_its_ceiling() {
    let mut faults = Vec::new();
    for kind in group() {
        for d in cases(kind) {
            let m = mesh(&d);
            let ladder = |n: &str| matches!(n, "stringer" | "plank" | "plank end");
            let low = if kind.name == "hatch" { heights(&m, |n| !ladder(n)).0 } else { heights(&m, |_| true).0 };
            if low < -0.001 {
                faults.push(format!("{}: {low:.4} under its floor", d.write()));
            }
            let top = if kind.name == "stairs" { heights(&m, |n| matches!(n, "tread" | "riser" | "string" | "landing" | "side board" | "back board")).1 - d.n("rise") } else { heights(&m, |_| true).1 - d.at("high").num_or(9.0) };
            if top > 0.0005 {
                faults.push(format!("{}: {top:.4} over its ceiling", d.write()));
            }
            if kind.name == "hatch" && (heights(&m, |_| true).0 + d.n("drop")).abs() > 0.06 {
                faults.push(format!("{}: the ladder ends at {:.3}", d.write(), heights(&m, |_| true).0));
            }
        }
    }
    assert!(faults.is_empty(), "{} faults, first:\n{}", faults.len(), faults[..faults.len().min(12)].join("\n"));
}

/// The solid of a part as it stands in the thing it belongs to.
fn placed(part: &Val) -> Mesh {
    let mut m = mesh(part);
    let (at, turn) = (part.at("at").row::<3>(), ry(part.n("turn") * RAD));
    for n in 0..m.nv() {
        let p = add(app(&turn, m.place(n)), at);
        for (a, x) in p.into_iter().enumerate() {
            m.v[n * 8 + a] = x as f32;
        }
    }
    m
}

#[test]
fn a_body_passes_every_doorway() {
    // a body is 48 cm wide and steps over a threshold
    const BODY: f64 = 0.24;
    for walls in ["timber", "plaster", "stone", "log", "brick"] {
        for seed in 1..=SEEDS {
            for (long, thick, age) in [(5.0, 0.2, 35.0), (5.0, 0.3, 100.0), (6.0, 0.14, 0.0)] {
                let mut d = plain_of("partition");
                d.set("walls", walls).set("seed", f64::from(seed)).set("long", long).set("thick", thick).set("age", age);
                d.set("doors", Val::List(vec![door(-1.3, 0.8, "left"), door(1.1, 1.0, "right")]));
                d.set("open", Val::List(vec![number(1.0), number(0.0)]));
                let m = mesh(&d);
                let leaves = parts_of(&d);
                assert_eq!(leaves.len(), 2);
                assert_eq!((leaves[0].n("open"), leaves[1].n("open")), (1.0, 0.0));
                for (n, x) in [(0, -1.3), (1, 1.1)] {
                    let (lo, hi) = ([x - BODY, 0.03, -1.0], [x + BODY, 1.9, 1.0]);
                    assert_eq!(within(&m, lo, hi), Vec::<String>::new(), "{}", d.write());
                    let leaf = placed(&leaves[n]);
                    // the open leaf leaves the doorway, the shut one fills it
                    assert_eq!(within(&leaf, lo, hi).is_empty(), n == 0, "leaf {n} of {}", d.write());
                    let (x0, x1) = (0..leaf.nv()).map(|i| leaf.place(i)[0]).fold((9.0, -9.0), |(a, b), v| (f64::min(a, v), f64::max(b, v)));
                    assert!(n == 0 || x0 > x - 0.51 && x1 < x + 0.51, "leaf {n} from {x0} to {x1}");
                }
            }
        }
    }
}

#[test]
fn a_door_asked_for_too_wide_or_too_far_stays_in_the_wall() {
    let mut d = plain_of("partition");
    d.set("long", 2.0).set("doors", Val::List(vec![door(5.0, 3.0, "left")]));
    let m = mesh(&d);
    let (x0, x1) = (0..m.nv()).map(|i| m.place(i)[0]).fold((9.0, -9.0), |(a, b), v| (f64::min(a, v), f64::max(b, v)));
    assert!(x0 > -1.01 && x1 < 1.01, "{x0} to {x1}");
}

#[test]
fn treads_are_even_and_the_last_is_the_floor_above() {
    for way in ["straight", "quarter left", "quarter right"] {
        for rise in [2.0, 2.3, 2.62, 2.9, 3.15, 3.6] {
            for long in [1.5, 3.2, 4.5] {
                for seed in 1..=SEEDS {
                    let mut d = plain_of("stairs");
                    d.set("way", way).set("rise", rise).set("long", long).set("seed", f64::from(seed));
                    let m = mesh(&d);
                    let mut tops: Vec<f64> = Vec::new();
                    for t in (0..m.nt()).filter(|&t| matches!(m.parts[usize::from(m.tp[t])].as_str(), "tread|" | "landing|")) {
                        let [a, b, c] = corners(&m, t);
                        // a level triangle looking up is the top of a tread
                        if cross(sub(b, a), sub(c, a))[1] > 1e-6 && (a[1] - b[1]).abs() + (a[1] - c[1]).abs() < 1e-6 && !tops.iter().any(|y| (y - a[1]).abs() < 1e-4) {
                            tops.push(a[1]);
                        }
                    }
                    tops.sort_by(f64::total_cmp);
                    let mut before = 0.0;
                    for y in &tops {
                        assert!((0.1599..=0.2001).contains(&(y - before)), "a step of {} in {}", y - before, d.write());
                        before = *y;
                    }
                    assert!((before - rise).abs() < 1e-4, "the last tread at {before} in {}", d.write());
                }
            }
        }
    }
}

#[test]
fn stairs_keep_to_their_floor_and_leave_room_to_walk() {
    for seed in 1..=SEEDS {
        for long in [1.5, 2.4, 3.2, 5.0] {
            let mut d = plain_of("stairs");
            d.set("rail", "both").set("under", "closed").set("long", long).set("seed", f64::from(seed));
            let m = mesh(&d);
            for n in 0..m.nv() {
                let p = m.place(n);
                assert!(p[0].abs() < d.n("wide") / 2.0 + 0.02 && p[2].abs() < long / 2.0 + 0.02, "{p:?} is out of the floor of {}", d.write());
            }
            // over the middle of every step a body has room
            let steps = (d.n("rise") / 0.18).round();
            for i in 0..steps as usize {
                let (y, z) = ((i as f64 + 1.0) * d.n("rise") / steps, long / 2.0 - (i as f64 + 0.5) * long / steps);
                let next = d.n("rise") / steps;
                assert_eq!(within(&m, [-0.24, y + 0.01 + next, z - 0.02], [0.24, y + 1.9, z + 0.02]), Vec::<String>::new(), "over step {i} of {}", d.write());
            }
        }
    }
}

#[test]
fn a_hatch_is_open_and_its_lid_covers_it() {
    for seed in 1..=SEEDS {
        for open in [0.0, 1.0] {
            let mut d = plain_of("hatch");
            d.set("seed", f64::from(seed)).set("open", open);
            let m = mesh(&d);
            let (x, z) = (d.n("wide") / 2.0, d.n("long") / 2.0);
            // over the floor nothing but the frame, and that beside the opening
            assert_eq!(within(&m, [-x + 0.005, 0.0, -z + 0.005], [x - 0.005, 2.0, z - 0.045]), Vec::<String>::new());
            let lid = placed(&parts_of(&d)[0]);
            assert!(within(&lid, [-0.24, 0.06, -z + 0.25], [0.24, 1.9, z]).is_empty(), "the lid at {open}");
            assert_eq!(within(&lid, [-0.1, 0.0, 0.1], [0.1, 0.05, 0.2]).is_empty(), open > 0.0, "the lid at {open}");
            assert!(heights(&lid, |_| true).0 > -0.001, "the lid at {open} goes to {}", heights(&lid, |_| true).0);
        }
    }
}

#[test]
fn the_well_of_a_cellar_is_free() {
    for over in ["beams", "vault"] {
        for (wide, deep) in [(4.6, 3.6), (3.0, 6.0), (8.0, 8.0)] {
            for (x0, x1, z0, z1) in [(-0.5, 0.4, -0.45, 0.45), (-wide / 2.0, -wide / 2.0 + 0.9, -1.2, 1.2), (0.2, 1.1, deep / 2.0 - 0.9, deep / 2.0)] {
                for seed in 1..=SEEDS {
                    let mut d = plain_of("cellar");
                    d.set("over", over).set("wide", wide).set("deep", deep).set("seed", f64::from(seed)).set("damp", 90.0).set("niches", "none").set("well", well(x0, x1, z0, z1));
                    let m = mesh(&d);
                    // stones of the walls and the pilasters stand out a little; the edge of the box is left to them
                    let e = 0.075;
                    let found = within(&m, [x0 + e, 0.1, z0 + e], [x1 - e, 4.0, z1 - e]);
                    assert_eq!(found, Vec::<String>::new(), "{}", d.write());
                    let edge = 0.002;
                    let over = within(&m, [x0 + edge, d.n("high") - 0.1, z0 + edge], [x1 - edge, 4.0, z1 - edge]);
                    assert!(over.iter().all(|n| n.starts_with("proud stone")), "{over:?} in {}", d.write());
                    // beside the well there is a ceiling
                    let shut = within(&m, [x1 + 0.2, d.n("high") * 0.4, -0.05], [x1 + 0.3, 4.0, 0.05]);
                    assert!(shut.iter().any(|n| n.starts_with("floor over") || n.starts_with("vault")), "no ceiling beside the well of {}", d.write());
                }
            }
        }
    }
}

/// A house of two storeys with the wells given.
fn house(seed: u32, wealth: f64, wells: &[Well]) -> (Mesh, Plan) {
    let mut d = plain_of("house");
    d.set("seed", f64::from(seed)).set("storeys", 2.0).set("wealth", wealth);
    let mut p = house_plan(&d);
    p.wells = wells.to_vec();
    let mut k = Kit::new();
    house_with(&mut k, &d, &p, &mut Draw::new(f64::from(seed)));
    (k.mesh, p)
}

#[test]
fn the_wells_of_a_house_are_free() {
    // over the ground between beams and against them, in the corner, and one down to the cellar
    let boxes = [(1, -0.5, 0.4, -1.0, 1.4), (1, -3.6, -2.7, -0.2, 2.2), (0, 1.2, 2.0, -0.6, 0.3), (1, 1.2, 2.2, 0.3, 1.2)];
    for seed in 1..=SEEDS {
        for wealth in [5.0, 30.0, 80.0] {
            for (storey, x0, x1, z0, z1) in boxes {
                let w = Well { storey, x0, x1, z0, z1 };
                let (m, p) = house(seed, wealth, &[w]);
                let floor = p.storeys[storey].y;
                let from = if storey == 0 { 0.0 } else { p.storeys[storey - 1].y + 0.05 };
                let to = floor + 1.8;
                let e = 0.002;
                assert_eq!(within(&m, [x0 + e, from, z0 + e], [x1 - e, to, z1 - e]), Vec::<String>::new(), "seed {seed} wealth {wealth} {w:?}");
                // beside the well the floor is there
                let beside = within(&m, [x1 + 0.15, floor - 0.01, z0], [x1 + 0.2, floor + 0.01, z0 + 0.1]);
                assert!(!beside.is_empty(), "no floor beside {w:?}");
            }
            assert!(loose(&house(seed, wealth, &boxes.map(|(storey, x0, x1, z0, z1)| Well { storey, x0, x1, z0, z1 })).0).is_empty(), "a house with wells floats");
        }
    }
}

#[test]
fn a_house_without_wells_is_the_house_of_its_description() {
    for seed in 1..=SEEDS {
        let mut d = plain_of("house");
        d.set("seed", f64::from(seed)).set("storeys", 2.0).set("wealth", 45.0);
        assert!(!differs(&mesh(&d), &house(seed, 45.0, &[]).0));
    }
}
