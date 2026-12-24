//! Compares this crate with the mock-up: `cargo run -p solid --example compare_yard -- FIXTURES`.
//!
//! FIXTURES is the folder `node spikes/world-2d5/fixtures.mjs FIXTURES` wrote. Three steps: the shared arithmetic, the
//! meshes and the world of the yard, and what a lens sees of it (keys and ids). Exit code 1 when something differs.
use solid::fixtures::{mesh_gaps, read_json, Bin};
use solid::math::{self, Draw};
use solid::{yard, Camera, Fill, Kit, Lens, Scratch, Val};
use std::collections::BTreeMap;
use std::path::Path;

fn maths(dir: &Path) -> Result<usize, String> {
    let text = std::fs::read_to_string(dir.join("math.txt")).map_err(|e| format!("math.txt: {e}"))?;
    // name -> (lines, worst difference, lines beyond the limit)
    let mut seen: BTreeMap<String, (usize, f64, usize)> = BTreeMap::new();
    let mut draw = Draw::new(0.0);
    for line in text.lines() {
        let mut parts = line.split(' ');
        let name = parts.next().unwrap_or("");
        let n: Vec<f64> = parts.filter_map(|p| p.parse().ok()).collect();
        let (got, want, limit) = match (name, n.as_slice()) {
            ("hash", [x, v]) => (math::hash(*x), *v, 1e-9),
            ("noise", [x, y, v]) => (math::noise(*x, *y), *v, 1e-9),
            ("draw", [seed, i, v]) => {
                if *i == 0.0 {
                    draw = Draw::new(*seed);
                }
                (draw.next(), *v, 1e-9)
            }
            ("sin", [x, v]) => (x.sin(), *v, 0.0),
            ("cos", [x, v]) => (x.cos(), *v, 0.0),
            ("tan", [x, v]) => (x.tan(), *v, 0.0),
            ("exp", [x, v]) => (x.exp(), *v, 0.0),
            ("pow", [a, b, v]) => (a.powf(*b), *v, 0.0),
            ("atan2", [a, b, v]) => (a.atan2(*b), *v, 0.0),
            ("hypot", [a, b, v]) => (a.hypot(*b), *v, 0.0),
            ("log2", [x, v]) => (x.log2(), *v, 0.0),
            ("round", [x, v]) => (math::round(*x), *v, 0.0),
            ("fixed", [x, v]) => (math::fixed(*x, 2), *v, 0.0),
            _ => continue,
        };
        let d = (got - want).abs() / want.abs().max(1.0);
        let e = seen.entry(name.to_string()).or_default();
        e.0 += 1;
        e.1 = e.1.max(d);
        e.2 += usize::from(d > limit);
    }
    let mut wrong = 0;
    for (name, (lines, worst, beyond)) in &seen {
        // the functions of the machine may differ in their last bit; what is built on them may not differ visibly
        let strict = matches!(name.as_str(), "hash" | "noise" | "draw" | "round" | "fixed");
        println!("  {name:6} {lines:5} lines, worst difference {worst:.2e}, {beyond} not {}", if strict { "within the limit" } else { "bit for bit" });
        if strict {
            wrong += beyond;
        }
    }
    Ok(wrong)
}

fn report(what: &str, gaps: &[String]) -> usize {
    if gaps.is_empty() {
        println!("  {what}: equal");
    } else {
        println!("  {what}: DIFFERS");
        for g in gaps.iter().take(6) {
            println!("      {g}");
        }
    }
    usize::from(!gaps.is_empty())
}

fn rows(v: &Val) -> Vec<f64> {
    v.list().iter().flat_map(|r| if r.list().is_empty() { vec![r.num_or(0.0)] } else { rows(r) }).collect()
}
fn far(got: &[f64], want: &Val, limit: f64) -> Option<String> {
    let want = rows(want);
    let worst = got.iter().zip(&want).map(|(a, b)| (a - b).abs() / b.abs().max(1.0)).fold(0.0, f64::max);
    (got.len() != want.len() || worst > limit).then(|| format!("{got:?} for {want:?}"))
}

fn the_yard(dir: &Path) -> Result<usize, String> {
    let (json, bin) = (read_json(&dir.join("yard/mesh.json"))?, Bin::read(&dir.join("yard/mesh.bin"))?);
    let mut wrong = 0;
    for (name, f) in [("yard", yard::yard as fn(&mut Kit)), ("walker", yard::walker), ("spark", yard::spark)] {
        let mut k = Kit::new();
        f(&mut k);
        wrong += report(&format!("mesh {name} ({} triangles)", k.nt()), &mesh_gaps(&k.mesh, json.at(name), &bin));
    }

    let (f, w) = (yard::world(), json.at("world"));
    let mut gaps = Vec::new();
    if f.nv() != w.n("nv") as usize || f.nt() != w.n("nt") as usize {
        gaps.push(format!("corners {} for {}, triangles {} for {}", f.nv(), w.n("nv"), f.nt(), w.n("nt")));
    } else {
        let v = bin.f32s(w.at("v"));
        let worst = f.v.iter().zip(&v).map(|(a, b)| f64::from((a - b).abs()) / f64::from(b.abs().max(1.0))).fold(0.0, f64::max);
        if worst > solid::fixtures::NEAR {
            gaps.push(format!("a corner differs by {worst:.2e}"));
        }
        if f.i.iter().zip(bin.i32s(w.at("i"))).any(|(a, b)| *a as i32 != b) || f.tm != bin.u16s(w.at("tm")) || f.tp != bin.u16s(w.at("tp")) {
            gaps.push("corners, materials or parts of triangles differ".to_string());
        }
    }
    let tags: Vec<&str> = w.at("partTag").list().iter().filter_map(Val::text).collect();
    if tags != f.part_tag.iter().map(String::as_str).collect::<Vec<_>>() {
        gaps.push(format!("tags of parts: {} for {}", f.part_tag.len(), tags.len()));
    }
    let bases: Vec<f64> = f.mats.iter().map(|m| m.base as f64).collect();
    gaps.extend(far(&bases, w.at("bases"), 0.0).map(|g| format!("where materials begin: {g}")));
    gaps.extend(far(&[f.lo, f.hi].concat(), &Val::List(vec![w.at("lo").clone(), w.at("hi").clone()]), 1e-9).map(|g| format!("box of the world: {g}")));
    let from = if f.use_from == usize::MAX { -1.0 } else { f.use_from as f64 };
    if from != w.n("useFrom") {
        gaps.push(format!("things to use begin at {from} for {}", w.n("useFrom")));
    }
    let lumps = w.at("lumps").list();
    if lumps.len() != f.lumps.len() {
        gaps.push(format!("{} lumps for {}", f.lumps.len(), lumps.len()));
    }
    for (n, (l, want)) in f.lumps.iter().zip(lumps).enumerate() {
        let counts = [l.t0, l.t1, l.v0, l.v1].map(|x| x as f64);
        let same = counts == [want.n("t0"), want.n("t1"), want.n("v0"), want.n("v1")]
            && l.ground == want.at("ground").truthy()
            && f64::from(l.thing) == want.n("thing")
            && l.airy == want.at("airy").truthy()
            && l.useful == want.at("use").truthy()
            && l.part == want.s("part")
            && l.quiet == want.at("quiet").truthy();
        let boxed = far(&[l.lo, l.hi].concat(), &Val::List(vec![want.at("lo").clone(), want.at("hi").clone()]), 1e-9);
        if !same || boxed.is_some() {
            gaps.push(format!("lump {n}: {l:?} for {}", want.write()));
        }
    }
    let lamps = w.at("lamps").list();
    if lamps.len() != f.lamps.len() {
        gaps.push(format!("{} lamps for {}", f.lamps.len(), lamps.len()));
    }
    for (n, (l, want)) in f.lamps.iter().zip(lamps).enumerate() {
        if far(&l.p, want.at("p"), 1e-9).is_some() || l.when.name() != want.s("when") || l.reach != want.n("reach") {
            gaps.push(format!("lamp {n}: {l:?} for {}", want.write()));
        }
    }
    wrong += report(&format!("world ({} triangles, {} lumps, {} lamps)", f.nt(), f.lumps.len(), f.lamps.len()), &gaps);

    let mut scratch = Scratch::default();
    for case in json.at("fills").list() {
        let (w, h, k) = (case.n("w") as usize, case.n("h") as usize, case.n("k"));
        let mut t = Lens::of(&Camera::read(case.at("camera")), w as f64 / k, h as f64 / k, k);
        t.jump = case.n("jump");
        t.grid = case.n("grid");
        let mut gaps = Vec::new();
        let l = case.at("lens");
        let turn: Vec<f64> = t.r.iter().flatten().copied().collect();
        gaps.extend(far(&turn, l.at("R"), 1e-12).map(|g| format!("turn of the lens: {g}")));
        gaps.extend(far(&[t.s, t.cx, t.cy, t.dist], &Val::from([l.n("S"), l.n("cx"), l.n("cy"), l.n("dist")]), 1e-12).map(|g| format!("measures of the lens: {g}")));
        gaps.extend(far(&[t.eye, t.to_eye].concat(), &Val::List(vec![l.at("eye").clone(), l.at("toEye").clone()]), 1e-12).map(|g| format!("eye of the lens: {g}")));
        let (mut key, mut ids) = (vec![-1e9_f32; w * h], vec![-1_i32; w * h]);
        let hide = |p: usize, _m: usize| f.part_tag[p] == "roof";
        let skip: Option<&dyn Fn(usize, usize) -> bool> = if case.at("hideRoof").truthy() { Some(&hide) } else { None };
        let fill = Fill { world: &f, lumps: &f.lumps, lens: &t, w, h, mark: 0, skip, near: None, only: None };
        let began = std::time::Instant::now();
        let touched = fill.run(&mut scratch, &mut key, Some(&mut ids));
        let took = began.elapsed();
        let (want_key, want_ids) = (bin.f32s(case.at("key")), bin.i32s(case.at("ids")));
        let other_ids = ids.iter().zip(&want_ids).filter(|(a, b)| a != b).count();
        let other_keys = key.iter().zip(&want_key).filter(|(a, b)| a != b).count();
        let worst = key.iter().zip(&want_key).map(|(a, b)| f64::from((a - b).abs()) / f64::from(b.abs().max(1.0))).fold(0.0, f64::max);
        // a key may differ in its last bits; a point that shows another triangle is a real difference
        if other_ids > 0 || worst > 1e-5 {
            gaps.push(format!("{other_ids} points show another triangle, {other_keys} keys differ, by {worst:.2e} at most"));
        }
        gaps.extend(far(&[touched.x0, touched.x1, touched.y0, touched.y1].map(|x| x as f64), case.at("touched"), 0.0).map(|g| format!("touched box: {g}")));
        for p in case.at("probe").list().iter().filter(|p| !p.is_null()) {
            let p: [f64; 7] = p.row();
            let at = t.place(p[0], p[1], p[2]);
            gaps.extend(far(&[at[0], at[1], at[2], t.depth(p[2])], &Val::from([p[3], p[4], p[5], p[6]]), 1e-9).map(|g| format!("place of a point: {g}")));
        }
        wrong += report(&format!("fill {:10} {w}x{h}, {other_keys} keys in their last bits, {:.1} ms", case.s("name"), took.as_secs_f64() * 1000.0), &gaps);
    }
    Ok(wrong)
}

fn main() {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: compare FIXTURES   (the folder fixtures.mjs wrote)");
        std::process::exit(2);
    };
    let dir = Path::new(&dir);
    let mut wrong = 0;
    for (name, step) in [("arithmetic", maths as fn(&Path) -> Result<usize, String>), ("yard", the_yard)] {
        println!("{name}");
        match step(dir) {
            Ok(n) => wrong += n,
            Err(e) => {
                println!("  cannot be compared: {e}");
                wrong += 1;
            }
        }
    }
    println!("compare: {}", if wrong == 0 { "equal".to_string() } else { format!("{wrong} DIFFER") });
    std::process::exit(i32::from(wrong > 0));
}
