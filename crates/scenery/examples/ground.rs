//! Compares the ground with ways, yards and calm places with the mock-up's: its solid and its texture at many places.
//! `cargo run -p scenery --example ground -- FIXTURES`, FIXTURES being what `node spikes/world-2d5/fixtures-ground.mjs
//! FIXTURES` wrote. Exit code 1 when something differs.
use scenery::kinds::build;
use solid::fixtures::{mesh_gaps, read_json, Bin};
use solid::{Hit, Val};
use std::path::Path;

fn main() {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: ground FIXTURES");
        std::process::exit(2);
    };
    let dir = Path::new(&dir);
    let (json, bin) = match (read_json(&dir.join("ground.json")), Bin::read(&dir.join("ground.bin"))) {
        (Ok(j), Ok(b)) => (j, b),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let mut differ = 0;
    let cases = json.at("cases").list();
    for (n, case) in cases.iter().enumerate() {
        let d = case.at("d");
        let Some(k) = build(d) else {
            println!("case {n}: no such kind");
            differ += 1;
            continue;
        };
        let mut gaps = mesh_gaps(&k.mesh, case, &bin);
        let (places, out) = (case.at("places").list(), case.at("out").list());
        let (mut wrong, mut worst, mut first) = (0, 0.0_f64, String::new());
        if let Some(tex) = &k.mesh.mats[0].tex {
            for (place, want) in places.iter().zip(out) {
                let [x, z, px] = Val::row::<3>(place);
                let [l, m] = Val::row::<2>(want);
                let mut q = Hit { m: 0, px, x, z, ..Hit::default() };
                tex(x, z, &mut q);
                worst = worst.max((q.l - l).abs());
                if (q.l - l).abs() > 1e-6 || q.m as f64 != m {
                    wrong += 1;
                    if first.is_empty() {
                        first = format!("at {x} {z} px {px}: light {} material {}, wanted {l} {m}", q.l, q.m);
                    }
                }
            }
        } else {
            gaps.push("the sheet has no texture".to_string());
        }
        if wrong > 0 {
            gaps.push(format!("{wrong} of {} places differ, first {first}", places.len()));
        }
        let name = format!("case {n} ({} seed {})", d.s("season"), d.n("seed"));
        if gaps.is_empty() {
            println!("{name}: {} triangles and {} places equal (worst light gap {worst:e})", k.mesh.nt(), places.len());
        } else {
            differ += 1;
            println!("{name}: DIFFERS: {}", gaps.iter().take(4).cloned().collect::<Vec<_>>().join("; "));
        }
    }
    println!("ground: {} of {} cases equal", cases.len() - differ, cases.len());
    std::process::exit(i32::from(differ > 0 || cases.is_empty()));
}
