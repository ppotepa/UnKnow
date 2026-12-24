//! Compares the kinds of this crate with the mock-up's: `cargo run -p scenery --example compare -- FIXTURES [kind ...]`.
//!
//! FIXTURES is the folder `node spikes/world-2d5/fixtures.mjs FIXTURES` wrote: for every kind its ranges and choices
//! and the solids of 12 seeds, of every choice and of the ends of every range. A kind is equal when all of these come
//! out with the same corners, triangles, materials, textures, parts and lamps. With names, only those kinds are
//! compared and each must be there; without, every kind this crate has. Exit code 1 when one differs.
use scenery::kinds::{build, kind_of, Kind};
use solid::fixtures::{mesh_gaps, read_json, val_gap, Bin};
use solid::Val;
use std::path::Path;

/// Solids known to differ from the mock-up's at a tie: a choice that hangs on the last bit of a sine, which this
/// machine and the mock-up's engine round differently, so that neither is the right one. Each is one description, the
/// start of the difference the comparison prints, and why. A tie is printed with every run and is not counted as a
/// difference; anything else at the same solid still is.
const TIES: [(&str, &str, &str); 2] = [
    (
        r#"{"kind":"gate","seed":1,"wide":3,"high":3,"open":0.35,"age":40,"season":"summer","posts":"timber","roof":"thatch"}"#,
        "slope of a corner",
        "one step of thatch: which side is outward is the sign of a sum that is zero but for rounding",
    ),
    (
        r#"{"kind":"hearth","seed":11,"wide":1.4,"high":2.6,"wealth":45,"lit":"yes","hood":"plaster","meets":"own hood"}"#,
        "texture of material 8",
        "the seed of the stone's texture differs in its last bits, and one of the 24 places asked lies at the edge of a stone",
    ),
];

/// What differs in how a kind is described: label, group, ranges, choices.
fn told(kind: &Kind, want: &Val) -> Vec<String> {
    let mut gaps = Vec::new();
    if kind.label != want.s("label") || kind.group != want.s("group") {
        gaps.push(format!("label and group are '{}' '{}', wanted '{}' '{}'", kind.label, kind.group, want.s("label"), want.s("group")));
    }
    let ranges: Vec<String> = kind.range.iter().map(|r| Val::List(vec![r.label.into(), r.plain.into(), r.least.into(), r.most.into(), r.step.into()]).write()).collect();
    let wanted: Vec<String> = want.at("range").entries().iter().map(|(_, v)| Val::List(v.list().iter().take(5).cloned().collect()).write()).collect();
    let keys: Vec<&str> = want.at("range").entries().iter().map(|(k, _)| k.as_str()).collect();
    if ranges != wanted || keys != kind.range.iter().map(|r| r.key).collect::<Vec<_>>() {
        gaps.push(format!("ranges {ranges:?}, wanted {keys:?} {wanted:?}"));
    }
    let choices: Vec<String> = kind.choose.iter().map(|c| format!("{}:{}:{}:{}", c.key, c.label, c.plain, c.values.join("|"))).collect();
    let wanted: Vec<String> = (want.at("choose").entries().iter())
        .map(|(k, v)| format!("{k}:{}:{}:{}", v.list()[0].text().unwrap_or(""), v.list()[1].text().unwrap_or(""), v.list()[2].list().iter().filter_map(Val::text).collect::<Vec<_>>().join("|")))
        .collect();
    if choices != wanted {
        gaps.push(format!("choices {choices:?}, wanted {wanted:?}"));
    }
    if kind.parts.is_some() != want.at("parts").truthy() {
        gaps.push(format!("parts that live by themselves: {} for {}", kind.parts.is_some(), want.at("parts").truthy()));
    }
    gaps
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(dir) = args.next() else {
        eprintln!("usage: compare FIXTURES [kind ...]");
        std::process::exit(2);
    };
    let dir = Path::new(&dir).join("kinds");
    let named: Vec<String> = args.collect();
    let all = match read_json(&dir.join("index.json")) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let (mut equal, mut differ, mut at_ties, mut missing) = (0, 0, 0, Vec::new());
    for name in all.list().iter().filter_map(Val::text) {
        if !named.is_empty() && !named.iter().any(|n| n == name) {
            continue;
        }
        let Some(kind) = kind_of(name) else {
            missing.push(name);
            continue;
        };
        let (json, bin) = match (read_json(&dir.join(format!("{name}.json"))), Bin::read(&dir.join(format!("{name}.bin")))) {
            (Ok(j), Ok(b)) => (j, b),
            (Err(e), _) | (_, Err(e)) => {
                println!("{name}: cannot be read: {e}");
                differ += 1;
                continue;
            }
        };
        let mut gaps = told(kind, &json);
        // the parts of a description that says nothing but its kind and seed
        if let Some(parts) = kind.parts {
            for (n, want) in json.at("bareParts").list().iter().enumerate() {
                let mut bare = Val::map();
                bare.set("kind", name).set("seed", (n + 1) as f64);
                gaps.extend(val_gap(&Val::List(parts(&bare)), want).map(|g| format!("parts of a bare description, seed {}: {g}", n + 1)));
            }
        }
        let cases = json.at("cases").list();
        let (mut bad, mut ties) = (0, Vec::new());
        for case in cases {
            let d = case.at("d");
            let mut found = match build(d) {
                Some(k) => mesh_gaps(&k.mesh, case, &bin),
                None => vec!["no such kind".to_string()],
            };
            if let Some(parts) = kind.parts {
                found.extend(val_gap(&Val::List(parts(d)), case.at("partsOf")).map(|g| format!("parts {g}")));
            }
            let written = d.write();
            if let Some((_, _, why)) = TIES.iter().find(|(desc, starts, _)| *desc == written && found.len() == 1 && found[0].starts_with(starts)) {
                ties.push(format!("{written}: {why}"));
                found.clear();
            }
            if !found.is_empty() {
                bad += 1;
                if bad <= 3 {
                    gaps.push(format!("{}: {}", d.write(), found.iter().take(3).cloned().collect::<Vec<_>>().join("; ")));
                }
            }
        }
        at_ties += ties.len();
        if gaps.is_empty() {
            equal += 1;
            println!("{name}: {} of {} equal{}", cases.len() - ties.len(), cases.len(), if ties.is_empty() { String::new() } else { format!(", {} at a known tie", ties.len()) });
            for t in &ties {
                println!("    tie: {t}");
            }
        } else {
            differ += 1;
            println!("{name}: DIFFERS, {} of {} solids equal", cases.len() - bad, cases.len());
            for g in &gaps {
                println!("    {g}");
            }
        }
    }
    let lacking: Vec<&&str> = missing.iter().filter(|m| named.iter().any(|n| n == **m)).collect();
    println!("compare: {equal} kinds equal ({at_ties} solids at a known tie), {differ} differ, {} of the mock-up's kinds not here yet{}", missing.len(), if missing.is_empty() { String::new() } else { format!(": {}", missing.join(" ")) });
    std::process::exit(i32::from(differ > 0 || !lacking.is_empty()));
}
