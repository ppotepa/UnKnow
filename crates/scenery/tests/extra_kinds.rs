//! The kinds the mock-up lacks: every value of every choice passes the check, the same description gives the same
//! mesh, the triangles are within 300 and 4,500, and everything of the game is shown by a kind there is.
use scenery::check::{differs, faults_of};
use scenery::extra::shown_as;
use scenery::{build, kind_of, kinds, plain_of, Kind};
use solid::Val;

/// Kinds of the street that the table names and that are still being translated.
const AWAITED: [&str; 7] = ["barrel", "basket", "sack", "well", "stall", "lantern", "fence"];

/// Every description to try of a kind: each value of each choice and both ends of each range, with a few seeds.
fn tries(kind: &Kind) -> Vec<Val> {
    let mut all = Vec::new();
    for seed in 1..=12 {
        let mut d = plain_of(kind.name);
        d.set("seed", f64::from(seed));
        all.push(d.clone());
        if seed > 3 {
            continue;
        }
        for c in &kind.choose {
            for v in &c.values {
                let mut d = d.clone();
                d.set(c.key, *v);
                all.push(d);
            }
        }
        for end in [0, 1] {
            let mut e = d.clone();
            for g in &kind.range {
                e.set(g.key, if end == 0 { g.least } else { g.most });
            }
            for c in &kind.choose {
                for v in &c.values {
                    let mut e = e.clone();
                    e.set(c.key, *v);
                    all.push(e);
                }
            }
        }
    }
    all
}

#[test]
fn every_new_kind_is_sound() {
    let mut faults = Vec::new();
    for kind in kinds().iter().filter(|k| k.group == "extra") {
        let (mut least, mut most) = (usize::MAX, 0);
        for d in tries(kind) {
            let k = build(&d).expect("a registered kind");
            least = least.min(k.nt());
            most = most.max(k.nt());
            assert!(!differs(&k.mesh, &build(&d).expect("again").mesh), "{}", d.write());
            for fault in faults_of(&k.mesh, kind, &d) {
                faults.push(format!("{}: {fault} (at {})", kind.name, d.write()));
            }
        }
        let plain = build(&plain_of(kind.name)).expect("plain").nt();
        println!("{:<12} {least:>5} to {most:>5} triangles, plain {plain}", kind.name);
        if least < 300 || most > 4500 {
            faults.push(format!("{}: {least} to {most} triangles", kind.name));
        }
    }
    faults.truncate(40);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn every_thing_of_the_game_is_shown() {
    let things = "Table Shelf Counter Barrel Chest Basket Bowl Cup Loaf Stew Grain Flour Seed Wood Plank Axe Saw Hammer Spade Notebook Key Lamp";
    let tiles = "Tuft Water Tree Rock Field Fence Wall Roof Door Well Stall Bridge Gate GateOpen Lamp";
    let furn = "Counter Shelf Table Bench Bed Hearth Barrel Altar Anvil";
    for (of, all) in [("Kind", things), ("Tile", tiles), ("Furn", furn), ("LampKind", "Lantern Brazier Post")] {
        for name in all.split(' ') {
            let what = format!("{of}::{name}");
            let (kind, settings) = shown_as(&what).unwrap_or_else(|| panic!("nothing shows {what}"));
            let Some(found) = kind_of(kind) else {
                assert!(AWAITED.contains(&kind), "{what}: no kind {kind}");
                continue;
            };
            for (key, value) in settings.entries() {
                let known = found.range.iter().any(|g| g.key == key && value.num().is_some_and(|n| n >= g.least && n <= g.most))
                    || found.choose.iter().any(|c| c.key == key && value.text().is_some_and(|t| c.values.contains(&t)));
                assert!(known, "{what}: {kind} has no setting {key}");
            }
        }
    }
}
