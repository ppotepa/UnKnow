//! Compares rooms and scenes with the mock-up's: `cargo run -p scenery --example compare_scenes -- OUT`.
//!
//! OUT is the folder `node spikes/world-2d5/fixtures-scenes.mjs OUT` wrote: houses furnished, walked through and looked
//! at; the ready scenes with their worlds; what burns and moves in them. A kind this crate does not have must have been
//! left out of the mock-up too (`--without`). Exit code 1 when a case differs.
use scenery::rooms::{furnish, room_cameras, room_scene, walk_in};
use scenery::scene::{burning, feet_of, movers_at, world_of, Moving};
use scenery::{kind_of, town};
use solid::fixtures::{read_json, Bin, NEAR};
use solid::{Val, World};
use std::collections::BTreeSet;
use std::path::Path;

/// Places, turns and zones may lie this far apart.
const CLOSE: f64 = 1e-6;

/// Where two values differ, as a path into them; the keys of a map must come in the same order.
fn gap(got: &Val, want: &Val, path: &str) -> Option<String> {
    let differ = || Some(format!("{path}: {} for {}", short(got), short(want)));
    match (got, want) {
        (Val::Num(a), Val::Num(b)) if (a - b).abs() <= CLOSE => None,
        (Val::List(a), Val::List(b)) => {
            let inside = a.iter().zip(b).enumerate().find_map(|(n, (x, y))| gap(x, y, &format!("{path}[{n}]")));
            inside.or_else(|| (a.len() != b.len()).then(|| format!("{path}: {} entries for {}", a.len(), b.len())))
        }
        (Val::Map(a), Val::Map(b)) => {
            let keys = |m: &[(String, Val)]| m.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>();
            if keys(a) != keys(b) {
                return differ();
            }
            a.iter().zip(b).find_map(|((k, x), (_, y))| gap(x, y, &format!("{path}.{k}")))
        }
        (a, b) if a == b => None,
        _ => differ(),
    }
}
fn short(v: &Val) -> String {
    let s = v.write();
    if s.chars().count() > 160 {
        s.chars().take(160).chain("...".chars()).collect()
    } else {
        s
    }
}

/// Counts the cases and tells of those that differ.
#[derive(Default)]
struct Tally {
    cases: usize,
    differ: usize,
}
impl Tally {
    fn case(&mut self, name: &str, gaps: &[String]) {
        self.cases += 1;
        if gaps.is_empty() {
            println!("  {name}: equal");
            return;
        }
        self.differ += 1;
        println!("  {name}: DIFFERS");
        for g in gaps.iter().take(6) {
            println!("      {g}");
        }
    }
}

/// What a world differs in from the one the mock-up made.
fn world_gaps(f: &World, w: &Val, bin: &Bin) -> Vec<String> {
    let mut gaps = Vec::new();
    if f.nv() != w.n("nv") as usize || f.nt() != w.n("nt") as usize {
        gaps.push(format!("corners {} for {}, triangles {} for {}", f.nv(), w.n("nv"), f.nt(), w.n("nt")));
    } else {
        let v = bin.f32s(w.at("v"));
        // numbers 3 to 5 of eight are a slope, for which there is a little more room, as in the comparison of one thing
        let worst = |slope: bool| {
            let all = f.v.iter().zip(&v).enumerate().filter(|(n, _)| (3..=5).contains(&(n % 8)) == slope);
            all.map(|(_, (a, b))| f64::from((a - b).abs()) / f64::from(b.abs().max(1.0))).fold(0.0, f64::max)
        };
        let (place, slope) = (worst(false), worst(true));
        if v.len() != f.v.len() || place > NEAR || slope > NEAR * 5.0 {
            gaps.push(format!("a corner differs by {place:.2e}, a slope by {slope:.2e}"));
        }
        if f.i.iter().zip(bin.i32s(w.at("i"))).any(|(a, b)| *a as i32 != b) || f.tm != bin.u16s(w.at("tm")) || f.tp != bin.u16s(w.at("tp")) {
            gaps.push("corners, materials or parts of triangles differ".to_string());
        }
    }
    let lumps = f.lumps.iter().map(|l| {
        let mut v = Val::map();
        v.set("t0", l.t0 as f64).set("t1", l.t1 as f64).set("v0", l.v0 as f64).set("v1", l.v1 as f64).set("lo", l.lo).set("hi", l.hi).set("ground", l.ground);
        v.set("thing", f64::from(l.thing)).set("airy", l.airy).set("use", l.useful).set("part", l.part.as_str()).set("quiet", l.quiet);
        v
    });
    let lamps = f.lamps.iter().map(|l| {
        let mut v = Val::map();
        v.set("p", l.p).set("color", l.color).set("reach", l.reach).set("strength", l.strength).set("when", l.when.name());
        v
    });
    // the mock-up does not write the settings of every lamp in one order
    let wanted = w.at("lamps").list().iter().map(|l| {
        let mut v = Val::map();
        for key in ["p", "color", "reach", "strength", "when"] {
            v.set(key, l.at(key).clone());
        }
        v
    });
    let from = if f.use_from == usize::MAX { -1.0 } else { f.use_from as f64 };
    let bases = f.mats.iter().map(|m| Val::from(m.base as f64)).collect();
    let tags = f.part_tag.iter().map(|t| Val::from(t.as_str())).collect();
    gaps.extend(gap(&Val::List(tags), w.at("partTag"), "tags of parts"));
    gaps.extend(gap(&Val::List(bases), w.at("bases"), "where materials begin"));
    gaps.extend(gap(&Val::from(from), w.at("useFrom"), "where things to use begin"));
    gaps.extend(gap(&Val::List(lumps.collect()), w.at("lumps"), "lumps"));
    gaps.extend(gap(&Val::List(lamps.collect()), &Val::List(wanted.collect()), "lamps"));
    if !f.lumps.is_empty() {
        gaps.extend(gap(&Val::from(f.lo), w.at("lo"), "low corner").into_iter().chain(gap(&Val::from(f.hi), w.at("hi"), "high corner")));
    }
    gaps
}

fn rooms(dir: &Path, tally: &mut Tally) -> Result<(), String> {
    for (n, c) in read_json(&dir.join("rooms.json"))?.list().iter().enumerate() {
        let house = c.at("house");
        let walk = Val::List(walk_in(house).into_iter().map(Val::from).collect());
        let cameras = Val::List(room_cameras(house).iter().map(|c| c.to_val()).collect());
        let mut gaps = Vec::new();
        gaps.extend(gap(&Val::List(furnish(house, c.n("index") as usize)), c.at("things"), "things"));
        gaps.extend(gap(&walk, c.at("walk"), "walk"));
        gaps.extend(gap(&cameras, c.at("cameras"), "cameras"));
        gaps.extend(gap(&room_scene(house), c.at("scene"), "scene"));
        let name = format!("house {n}: {} {}x{} m, {} storeys, wealth {}, {} things, {} cameras", house.s("trade"), house.n("wide"), house.n("deep"), house.n("storeys"), house.n("wealth"), c.at("things").list().len(), c.at("cameras").list().len());
        tally.case(&name, &gaps);
    }
    Ok(())
}

/// A ready scene without the things of kinds that do not exist yet.
fn known(scene: &Val) -> Val {
    let mut s = scene.clone();
    s.set("things", Val::List(scene.at("things").list().iter().filter(|t| kind_of(t.s("kind")).is_some()).cloned().collect()));
    s
}

fn scenes(dir: &Path, tally: &mut Tally) -> Result<(), String> {
    for (name, told) in town::scenes() {
        let (want, bin) = (read_json(&dir.join(format!("{name}.json")))?, Bin::read(&dir.join(format!("{name}.bin")))?);
        tally.case(&format!("{name}: its description"), &gap(&told, want.at("told"), "scene").into_iter().collect::<Vec<_>>());
        let s = known(&told);
        tally.case(&format!("{name}: feet"), &gap(&Val::List(feet_of(&s)), want.at("feet"), "feet").into_iter().collect::<Vec<_>>());
        let mut w = World::new();
        world_of(&s, &mut w, None);
        tally.case(&format!("{name}: world of {} triangles, {} things left out", w.nt(), want.n("left")), &world_gaps(&w, want.at("world"), &bin));
    }
    Ok(())
}

fn moving(dir: &Path, tally: &mut Tally) -> Result<(), String> {
    // what moves as the mock-up writes it, without regard to the order of its keys
    let told = |m: &Moving| {
        let mut v = Val::map();
        v.set("thing", m.thing as f64).set("part", m.part.as_ref().map_or(Val::Null, |p| p.as_str().into())).set("t", m.t.clone()).set("quiet", m.quiet);
        v
    };
    let read = |v: &Val| Moving { thing: v.n("thing") as usize, part: v.at("part").text().map(str::to_string), t: v.at("t").clone(), quiet: v.at("quiet").truthy() };
    for name in ["room", "tavern", "market"] {
        let (want, bin) = (read_json(&dir.join(format!("{name}-moving.json")))?, Bin::read(&dir.join(format!("{name}-moving.bin")))?);
        let s = known(&town::scene(name).unwrap_or(Val::Null));
        for c in want.at("cases").list() {
            let clock = c.n("clock");
            let mut gaps = Vec::new();
            let wanted: Vec<Moving> = c.at("moving").list().iter().map(read).collect();
            let gone: BTreeSet<String> = c.at("without").list().iter().filter_map(Val::text).map(str::to_string).collect();
            let used = !c.at("world").is_null();
            if used {
                let mut w = World::new();
                world_of(&s, &mut w, Some(&gone));
                gaps.extend(world_gaps(&w, c.at("world"), &bin));
            } else {
                let (list, without) = burning(&s, clock);
                gaps.extend(gap(&Val::List(list.iter().map(told).collect()), &Val::List(wanted.iter().map(told).collect()), "what burns"));
                if without != gone {
                    gaps.push(format!("left out {without:?} for {gone:?}"));
                }
            }
            gaps.extend(world_gaps(&movers_at(&s, World::new(), &wanted, clock), c.at("movers"), &bin));
            tally.case(&format!("{name}: {} at {clock} s, {} things", if used { "used" } else { "burning" }, wanted.len()), &gaps);
        }
    }
    Ok(())
}

fn main() {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: compare_scenes OUT   (the folder fixtures-scenes.mjs wrote)");
        std::process::exit(2);
    };
    let dir = Path::new(&dir).join("scenes");
    let index = match read_json(&dir.join("index.json")) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let names = |key: &str| index.at(key).list().iter().filter_map(Val::text).map(str::to_string).collect::<Vec<_>>();
    let (without, kinds) = (names("without"), names("kinds"));
    println!("left out of the mock-up: {}", if without.is_empty() { "nothing".to_string() } else { without.join(" ") });
    let mut tally = Tally::default();
    // both sides must know the same kinds, or the rooms are furnished differently
    let mut gaps: Vec<String> = kinds.iter().filter(|k| kind_of(k).is_none()).map(|k| format!("the kind {k} is missing here: write the fixtures with --without={k}")).collect();
    gaps.extend(without.iter().filter(|k| kind_of(k).is_some()).map(|k| format!("the kind {k} is here: write the fixtures with it")));
    tally.case("the kinds there are", &gaps);
    for (name, step) in [("rooms", rooms as fn(&Path, &mut Tally) -> Result<(), String>), ("scenes", scenes), ("moving", moving)] {
        println!("{name}");
        if let Err(e) = step(&dir, &mut tally) {
            tally.case("cannot be compared", &[e]);
        }
    }
    println!("compare scenes: {} cases, {} differ", tally.cases, tally.differ);
    std::process::exit(i32::from(tally.differ > 0));
}
