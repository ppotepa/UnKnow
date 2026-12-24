//! Compares what can be used, and goods put into a running kit, with the mock-up's:
//! `cargo run -p scenery --example compare_use -- OUT`.
//!
//! OUT is the folder `node spikes/world-2d5/fixtures-use.mjs OUT` wrote. A case is one answer of `usable` and
//! `use_of`, or one kit built by calling `goods` and its helpers. A kind that is not translated yet may differ in
//! the label and values of `open` only; it is listed as waiting. The last line says how many cases differ.
use scenery::goods::*;
use scenery::kinds::kind_of;
use scenery::usable::{usable, use_of, Use};
use solid::fixtures::{mesh_gaps, read_json, Bin};
use solid::{Draw, Kit, LatheOpt, More, Stuff, Val};
use std::path::Path;

/// An answer of `use_of` as plain data, as the mock-up writes it.
fn told(u: Option<Use>) -> Val {
    let Some(u) = u else {
        return Val::Null;
    };
    let mut v = Val::map();
    v.set("does", u.does).set("label", u.label).set("time", u.time);
    if u.does == "open" || u.does == "light" || u.does == "take" {
        match u.key {
            Some(key) => v.set("key", key),
            None => v.set("key", Val::Null),
        };
        v.set("from", u.from).set("to", u.to);
    }
    v
}

fn opts(json: &str) -> Val {
    Val::parse(json).unwrap_or(Val::Null)
}

/// Builds the case of this name into a kit, as the fixture script does.
fn case(name: &str, k: &mut Kit, r: &mut Draw) -> bool {
    match name {
        "loaf" => goods(k, "loaf", [1.0, 0.5, -0.3], 37.0, Some(r), &opts(r#"{"shape":"long","size":0.8,"bake":60,"cuts":2}"#)),
        "bottle" => goods(k, "bottle", [0.2, 0.03, -0.1], 200.0, Some(r), &opts(r#"{"tall":0.35,"sort":"any","wide":0.095}"#)),
        "cloth" => goods(k, "cloth", [0.0, 0.6, 0.0], 0.0, None, &opts(r#"{"long":0.7,"loose":0,"colour":"any"}"#)),
        "mug" => goods(k, "mug", [-0.4, 0.8, 0.1], [10.0, 40.0, -5.0], Some(r), &opts(r#"{"sort":"any","glaze":"any"}"#)),
        "jug" => {
            k.at([2.0, 0.0, 1.0], 25.0, |k| goods(k, "jug", [0.1, 0.7, 0.0], 140.0, Some(r), &opts(r#"{"glaze":"any","lip":90}"#)));
        }
        "books" => goods(k, "book", [0.0, 0.9, 0.0], -20.0, Some(r), &opts(r#"{"count":3}"#)),
        "candle" => goods(k, "candle", [0.0, 1.0, 0.0], 90.0, Some(r), &opts(r#"{"lit":"no"}"#)),
        "table" => {
            for x in [-0.3, 0.3] {
                goods(k, "plate", [x, 0.8, 0.1], 0.0, Some(r), &opts(r#"{"crumbs":2,"wide":0.23}"#));
                let turn = r.next() * 360.0;
                goods(k, "mug", [x, 0.8, -0.2], turn, Some(r), &opts(r#"{"sort":"any","glaze":"any"}"#));
            }
            goods(k, "fish", [0.0, 0.8, 0.0], 15.0, Some(r), &opts(r#"{"count":2}"#));
            goods(k, "cheese", [0.0, 0.9, 0.3], 0.0, Some(r), &Val::map());
        }
        "bun" => {
            bun(k, r, [0.0, 0.0, 0.0], 0.8, 30.0, None);
            bun(k, r, [0.3, 0.0, 0.0], 0.7, -60.0, Some(true));
            bun(k, r, [0.6, 0.0, 0.0], 1.0, 0.0, Some(false));
        }
        "heap" => heap(11.0, 0.2, 0.047, 0.1, r, |r, p| {
            let col = *r.of(APPLE[0].1);
            apple(k, p, 0.047, col, r, true);
        }),
        "veg" => {
            cabbage(k, r, 0.085, "#5f7a45", 3.0, 4.0);
            k.at([0.4, 0.0, 0.0], 70.0, |k| {
                let col = *r.of(&FISH);
                fish(k, r, 0.3, col, 0.6, false);
            });
            fish(k, r, 0.25, "#66737a", 1.0, true);
        }
        "pots" => {
            let dip = m(k, "#3a2b22", Stuff::Leather, None, "", More::default());
            let body = pot(k, POTTERY[2].1, Some((0.1, 0.16, dip)), 4.0);
            k.lathe("pot", body, [0.0; 3], &[[0.0, 0.0], [0.1, 0.0], [0.12, 0.2]], LatheOpt::default());
            handle(k, body, 0.11, 0.04, 0.16, 0.07, 0.009);
        }
        "planks" => {
            let w = m(k, "#80593a", Stuff::Wood, grain(58.0), "w", More::default());
            let e = m(k, "#96714a", Stuff::Wood, grain(5.0), "w", More::default());
            plank(k, w, e, [0.0, 0.4, 0.0], [1.1, 0.055, 0.2], 0.0, 0.0);
            let turn = r.within(-0.4, 0.4);
            let shift = r.next() * 5.0;
            plank(k, w, e, [0.0, 0.5, 0.3], [0.8, 0.03, 0.66], turn, shift);
            plank(k, w, w, [0.0, 0.6, -0.3], [0.5, 0.15, 0.025], 25.0, 1.5);
        }
        "snow" => {
            snow_on(k, r, [0.0, 1.0, 0.0], 1.4, 0.5, None);
            snow_on(k, r, [0.0, 0.5, 0.0], 0.3, 0.06, Some(0.04));
            for (i, s) in SEASON.iter().enumerate() {
                let x = i as f64;
                on_top(k, r, s, [x, 0.8, 0.0], 0.9, 0.4, None);
                on_top(k, r, s, [x, 0.4, 0.0], 0.3, 0.24, Some(0.05));
                on_round(k, r, s, [x, 0.0, 1.0], 0.3);
                on_round(k, r, s, [x, 0.0, 2.0], 0.04);
            }
            litter(k, r, "autumn", 5.0, |r| {
                let x = r.next();
                let z = r.next();
                [x, 0.0, z]
            });
        }
        _ => return false,
    }
    true
}

fn main() {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: compare_use OUT");
        std::process::exit(2);
    };
    let dir = Path::new(&dir).join("use");
    let (json, bin) = match (read_json(&dir.join("use.json")), Bin::read(&dir.join("mesh.bin"))) {
        (Ok(j), Ok(b)) => (j, b),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let (mut total, mut differ) = (0, 0);
    let mut waiting: Vec<&str> = Vec::new();
    for c in json.at("uses").list() {
        total += 1;
        let t = c.at("t");
        let (is, does) = (usable(t), told(use_of(t)));
        let want = c.at("use");
        if Val::Bool(is) == *c.at("usable") && does == *want {
            continue;
        }
        let name = t.s("kind");
        let has_open = json.at("open").list().iter().any(|n| n.text() == Some(name));
        let same_but_open = Val::Bool(is) == *c.at("usable") && does.s("does") == "open" && want.s("does") == "open" && does.at("time") == want.at("time");
        if has_open && kind_of(name).is_none() && same_but_open {
            if !waiting.contains(&name) {
                waiting.push(name);
            }
            continue;
        }
        differ += 1;
        if differ <= 10 {
            println!("{}: usable {is}, {}; wanted {}, {}", t.write(), does.write(), c.at("usable").write(), want.write());
        }
    }
    let uses = total;
    for c in json.at("cases").list() {
        total += 1;
        let name = c.s("name");
        let mut k = Kit::new();
        let mut r = Draw::new(c.n("seed"));
        r.next();
        r.next();
        let mut gaps = if case(name, &mut k, &mut r) { mesh_gaps(&k.mesh, c, &bin) } else { vec!["no such case".to_string()] };
        let after = r.next();
        if (after - c.n("after")).abs() > 1e-9 {
            gaps.push(format!("another number of draws: then {after}, wanted {}", c.n("after")));
        }
        if !gaps.is_empty() {
            differ += 1;
            println!("{name}: {}", gaps.iter().take(3).cloned().collect::<Vec<_>>().join("; "));
        }
    }
    println!("answers: {uses}, kits: {}", total - uses);
    println!("waiting (range open not here yet): {}", if waiting.is_empty() { "none".to_string() } else { waiting.join(" ") });
    println!("compare use: {total} cases, {differ} differ");
    std::process::exit(i32::from(differ > 0));
}
