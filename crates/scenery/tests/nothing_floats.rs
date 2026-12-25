//! Every registered kind with twelve seeds and settings drawn as `spikes/world-2d5/check.mjs` draws them.
use scenery::check::faults_of;
use scenery::{kinds, plain_of, Group, Kind};
use solid::math::fixed;
use solid::{Draw, Kit, Val};

/// How many seeds each kind is built with.
const SEEDS: u32 = 12;

/// The faults the mock-up's own check reports too: (kind, what, the mock-up's line).
const KNOWN: [(&str, &str, &str); 8] = [
    ("beehive", "floating", "beehive: parts touching nothing that stands: bee"),
    ("fire", "floating", "fire: parts touching nothing that stands: bail, kettle"),
    ("candles", "floating", "candles: parts touching nothing that stands: rose, ring, chain, cup, candle, flame"),
    ("ladderIn", "floating", "ladderIn: parts touching nothing that stands: stringer, tread, stanchion, rope"),
    ("wallLamp", "floating", "wallLamp: parts touching nothing that stands: plate, arm, stay, cap, foot, bar, wax, flame"),
    ("pegs", "floating", "pegs: parts touching nothing that stands: rail, peg, grip, saw, haft, axe, eye, coil and 9 more"),
    ("wallCloth", "floating", "wallCloth: parts touching nothing that stands: rod, knob, bracket, hanging, tassel"),
    ("highShelf", "floating", "highShelf: parts touching nothing that stands: board, cleat, stay, crock, mug, inside, ale, hoop and 5 more"),
];

/// A list of numbers as a value.
fn list(all: Vec<Val>) -> Val {
    Val::List(all)
}

/// A map of the given keys and values.
fn map(all: Vec<(&str, Val)>) -> Val {
    let mut m = Val::map();
    for (k, v) in all {
        m.set(k, v);
    }
    m
}

/// The paths, yards and calm places the check gives the ground.
fn ground_more(d: &mut Val, r: &mut Draw) {
    let bend = r.within(0.0, 3.0);
    let wide = r.within(1.0, 3.0);
    let kind = *r.of(&["earth", "cobble"]);
    let pts = list(vec![[-30.0, 2.0].into(), [0.0, bend].into(), [30.0, 1.0].into()]);
    d.set("paths", list(vec![map(vec![("pts", pts), ("wide", wide.into()), ("kind", kind.into())])]));
    let at = [r.within(-6.0, 6.0), r.within(-6.0, 0.0)];
    let rad = r.within(1.0, 4.0);
    let kind = *r.of(&["earth", "cobble", "flags"]);
    d.set("yards", list(vec![map(vec![("at", at.into()), ("r", rad.into()), ("kind", kind.into())])]));
    let at = [r.within(-5.0, 5.0), r.within(-5.0, 5.0)];
    let rad = r.within(0.3, 1.5);
    d.set("calm", list(vec![map(vec![("at", at.into()), ("r", rad.into())])]));
}

/// Settings drawn at random from a kind's own lists, the same on every run.
fn settings(kind: &Kind, seed: u32) -> Val {
    let mut d = plain_of(kind.name);
    d.set("seed", f64::from(seed));
    let hash = kind.name.chars().fold(7i32, |s, c| s.wrapping_mul(31).wrapping_add(c as i32));
    let mut r = Draw::new(f64::from(seed) * 101.0 + f64::from(hash % 9973));
    for g in &kind.range {
        let m = ((g.most - g.least) / g.step).round();
        let at = m.min((r.next() * (m + 1.0)).trunc());
        d.set(g.key, fixed(g.least + g.step * at, 4));
    }
    for c in &kind.choose {
        d.set(c.key, *r.of(&c.values));
    }
    if kind.name == "ground" {
        ground_more(&mut d, &mut r);
    }
    d
}

#[test]
fn nothing_floats() {
    let mut faults = Vec::new();
    for kind in kinds() {
        let mut seen: Vec<String> = Vec::new();
        for seed in 1..=SEEDS {
            let mut d = settings(kind, seed);
            // what grows is checked at its lighter make too
            let makes: &[f64] = if kind.group == "nature" { &[1.0, 0.3] } else { &[1.0] };
            for &make in makes {
                d.set("detail", make);
                let mut k = Kit::new();
                (kind.make)(&mut k, &d, &mut Draw::new(f64::from(seed)));
                for fault in faults_of(&k.mesh, kind, &d) {
                    let what = fault.split(':').next().unwrap_or("").to_string();
                    if seen.contains(&what) || KNOWN.iter().any(|(n, w, _)| *n == kind.name && *w == what) {
                        continue;
                    }
                    seen.push(what);
                    faults.push(format!("{}: {fault} (first at {})", kind.name, d.write()));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// Two blocks, the second one in the air.
fn in_the_air(k: &mut Kit, _d: &Val, _r: &mut Draw) {
    let m = k.mat("#808080", solid::Stuff::Stone, None);
    k.block("foot", m, [0.0; 3], [1.0, 0.2, 1.0], solid::BoxOpt::default());
    k.block("cloud", m, [0.0, 1.0, 0.0], [0.2, 0.2, 0.2], solid::BoxOpt::default());
}

#[test]
fn the_check_finds_what_floats() {
    let kind = Kind { name: "air", label: "Air", group: Group::Things, range: Vec::new(), choose: Vec::new(), make: in_the_air, parts: None };
    let d = Val::map();
    let mut k = Kit::new();
    in_the_air(&mut k, &d, &mut Draw::new(1.0));
    let found = faults_of(&k.mesh, &kind, &d);
    assert!(found.contains(&"floating: parts touching nothing that stands: cloud".to_string()), "{found:?}");
    assert!(found.iter().any(|f| f.starts_with("same:")), "{found:?}");
}
