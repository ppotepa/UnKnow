//! Compares whole frames of the ready scenes with the mock-up's:
//! `cargo run --release -p scenery --example compare_frames -- OUT [case ...]`.
//!
//! OUT is the folder `node spikes/world-2d5/fixtures-frames.mjs OUT` wrote. Each scene is built from its description,
//! drawn and laid beside the mock-up's picture: a point is equal when every channel is within 1 of 255. A frame that
//! differs only at solids of `TIES` is told by name and not counted. A case whose scene has a kind this crate does not
//! have waits. Where the fixtures hold the stages (`--stages`), the first stage that parts is named. Exit code 1 when a
//! frame differs.
#[path = "shot/stage.rs"]
mod stage;

use scenery::{kind_of, whole_of};
use solid::fixtures::{read_json, Bin, NEAR};
use solid::looks::{start, Look};
use solid::styles::Rendering;
use solid::{Camera, Renderer, Val, View, ViewKind, World};
use std::collections::BTreeMap;
use std::path::Path;

/// The solids that `TIES` of `compare.rs` names, as they are described: a choice there hangs on the last bit of a sine.
const TIES: [&str; 2] = [
    r#"{"kind":"gate","seed":1,"wide":3,"high":3,"open":0.35,"age":40,"season":"summer","posts":"timber","roof":"thatch"}"#,
    r#"{"kind":"hearth","seed":11,"wide":1.4,"high":2.6,"wealth":45,"lit":"yes","hood":"plaster","meets":"own hood"}"#,
];
/// The most a 32-bit number may differ, as a part of itself.
const LIMIT: f64 = 1e-5;

struct Drawn {
    view: View,
    frame: Vec<u8>,
    scene: Val,
    world: std::sync::Arc<World>,
}

fn draw(dir: &Path, case: &Val) -> Result<Drawn, String> {
    let mut scene = read_json(&dir.join(format!("scene-{}.json", case.s("scene"))))?;
    let (kind, camera) = if case.s("view") == "room" {
        let house = stage::first_house(&scene).ok_or("no house")?;
        stage::furnished(&mut scene, house);
        (ViewKind::Room, stage::room_camera(&scene, house, 0)?)
    } else {
        (ViewKind::Above, Camera::read(case.at("camera")))
    };
    let mut styling = start();
    if case.s("look") == "plain" {
        let plain = Look::named("plain").ok_or("no plain look")?;
        for id in Renderer::ALL {
            *styling.of_mut(id) = Rendering::fresh(plain);
        }
    }
    let (world, movers) = stage::worlds(&scene, 0.0, World::new());
    let mut view = stage::styled(case.n("w") as usize, case.n("h") as usize, &mut styling, kind);
    stage::set(&mut view, &world, &stage::moment(case.at("light")), &camera);
    view.draw(Some(movers.clone()));
    view.draw_live(Some(movers), 0.0);
    let frame = view.compose();
    Ok(Drawn { view, frame, scene, world })
}

/// The points that are off by more than 1 in some channel, and the largest difference anywhere.
fn beyond(got: &[u8], want: &[u8]) -> (Vec<usize>, u8) {
    let (mut off, mut worst) = (Vec::new(), 0);
    for (n, (a, b)) in got.chunks(4).zip(want.chunks(4)).enumerate() {
        let most = a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
        worst = worst.max(most);
        if most > 1 {
            off.push(n);
        }
    }
    (off, worst)
}

/// The kinds of the solids of `TIES` that all the points lie on, or `None` when some point lies elsewhere.
fn at_ties(d: &Drawn, points: &[usize], w: usize) -> Option<Vec<String>> {
    let things = d.scene.at("things").list();
    let mut found = Vec::new();
    for &p in points {
        let spot = d.view.at((p % w) as f64 + 0.5, (p / w) as f64 + 0.5)?;
        let t = things.get(usize::try_from(spot.thing).ok()?)?;
        let mut said = whole_of(t);
        for key in ["at", "turn", "inside"] {
            said.remove(key);
        }
        if !TIES.contains(&said.write().as_str()) {
            return None;
        }
        if !found.contains(&t.s("kind").to_string()) {
            found.push(t.s("kind").to_string());
        }
    }
    Some(found)
}

fn floats(got: &[f32], want: &[f32]) -> Option<String> {
    let off = got.iter().zip(want).filter(|(a, b)| (f64::from(**a) - f64::from(**b)).abs() > LIMIT * f64::from(a.abs().max(b.abs()))).count();
    (got.len() != want.len() || off > 0).then(|| format!("{off} of {} numbers ({} here)", want.len(), got.len()))
}

/// Corners of a mesh, as the comparisons of one thing take them: a slope has a little more room.
fn corners_of(got: &[f32], want: &[f32]) -> Option<String> {
    let apart = |(n, (a, b)): &(usize, (&f32, &f32))| f64::from((**a - **b).abs()) / f64::from(b.abs().max(1.0)) > if (3..=5).contains(&(n % 8)) { NEAR * 5.0 } else { NEAR };
    let off = got.iter().zip(want).enumerate().filter(apart).count();
    (got.len() != want.len() || off > 0).then(|| format!("{off} of {} numbers ({} here)", want.len(), got.len()))
}

fn bytes(got: &[u8], want: &[u8]) -> Option<String> {
    let off = got.iter().zip(want).filter(|(a, b)| a.abs_diff(**b) > 1).count();
    (got.len() != want.len() || off > 0).then(|| format!("{off} of {} bytes ({} here)", want.len(), got.len()))
}

/// Ids, where another triangle may be nearest if its key is the same but for the last bits.
fn ids(got: &[i32], key: &[f32], want: &[i32], want_key: &[f32]) -> Option<String> {
    let off = (0..want.len()).filter(|&i| got.get(i) != Some(&want[i]) && key.get(i).is_none_or(|k| (f64::from(*k) - f64::from(want_key[i])).abs() > 1e-6 * f64::from(want_key[i].abs()))).count();
    (got.len() != want.len() || off > 0).then(|| format!("{off} of {} points ({} here)", want.len(), got.len()))
}

/// A stage by name, with its test.
type Named<'a> = (&'static str, Box<dyn Fn() -> Option<String> + 'a>);

/// The first stage, in the order of the work, at which the picture made here parts from the mock-up's.
fn first_stage(d: &Drawn, s: &Val, bin: &Bin) -> Option<(&'static str, String)> {
    let (w, v) = (&d.world, &d.view);
    let f32s = |k: &str| bin.f32s(s.at(k));
    let corners: Vec<i32> = w.i.iter().map(|&i| i as i32).collect();
    let near = v.sight.near().map_or(Vec::new(), |m| m.key.to_vec());
    let mesh = corners_of(&w.v, &f32s("v")).or_else(|| (corners != bin.i32s(s.at("i")) || w.tm != bin.u16s(s.at("tm")) || w.tp != bin.u16s(s.at("tp"))).then(|| "triangles".to_string()));
    let stages: [Named; 8] = [
        ("world", Box::new(|| mesh.clone())),
        ("map of the sun", Box::new(|| floats(&v.sight.sun_map.key, &f32s("sun")))),
        ("map of the sky", Box::new(|| floats(&v.sight.sky_map.key, &f32s("sky")))),
        ("finer map of the sun", Box::new(|| floats(&near, &f32s("near")))),
        ("still fill", Box::new(|| floats(&v.still.key, &f32s("stillKey")).or_else(|| ids(&v.still.ids, &v.still.key, &bin.i32s(s.at("stillIds")), &f32s("stillKey"))))),
        ("live fill", Box::new(|| floats(&v.live.key0, &f32s("liveKey")).or_else(|| ids(&v.live.ids0, &v.live.key0, &bin.i32s(s.at("liveIds")), &f32s("liveKey"))))),
        ("paint", Box::new(|| floats(&v.still.raw, &f32s("stillRaw")).or_else(|| floats(&v.live.raw, &f32s("liveRaw"))))),
        ("finish", Box::new(|| bytes(&v.still.base, &bin.u8s(s.at("stillBase"))).or_else(|| bytes(&v.live.base, &bin.u8s(s.at("liveBase")))))),
    ];
    stages.iter().find_map(|(name, test)| test().map(|said| (*name, said)))
}

fn run(dir: &Path, names: &[String]) -> Result<bool, String> {
    let dir = dir.join("frames");
    let index = read_json(&dir.join("index.json"))?;
    let (mut equal, mut tied, mut differ, mut most) = (0, 0, 0, 0_u8);
    let mut waiting: BTreeMap<String, usize> = BTreeMap::new();
    for case in index.list().iter().filter(|c| names.is_empty() || names.iter().any(|n| n == c.s("name"))) {
        let name = case.s("name");
        let scene = read_json(&dir.join(format!("scene-{}.json", case.s("scene"))))?;
        let lacking: Vec<&str> = scene.at("things").list().iter().map(|t| t.s("kind")).filter(|k| kind_of(k).is_none()).collect();
        if !lacking.is_empty() {
            *waiting.entry(case.s("scene").to_string()).or_default() += 1;
            continue;
        }
        let want = std::fs::read(dir.join(format!("{name}.rgba"))).map_err(|e| format!("{name}: {e}"))?;
        let d = draw(&dir, case)?;
        let (off, worst) = beyond(&d.frame, &want);
        most = most.max(worst);
        if want.len() != d.frame.len() {
            differ += 1;
            println!("{name}: DIFFERS in size");
        } else if off.is_empty() {
            equal += 1;
            println!("{name}: equal, {worst} at most");
        } else if let Some(kinds) = at_ties(&d, &off, case.n("w") as usize) {
            tied += 1;
            println!("{name}: {} points beyond, {worst} at most, all at the known tie of {}", off.len(), kinds.join(" "));
        } else {
            differ += 1;
            println!("{name}: DIFFERS, {} points beyond, {worst} at most (triangles {} for {})", off.len(), d.world.nt(), case.n("nt"));
            if !case.at("stages").is_null() {
                let bin = Bin::read(&dir.join(format!("{name}.bin")))?;
                match first_stage(&d, case.at("stages"), &bin) {
                    Some((stage, said)) => println!("    first stage that differs: {stage}, {said}"),
                    None => println!("    every stage before the frame is equal"),
                }
            }
        }
    }
    if !waiting.is_empty() {
        let said: Vec<String> = waiting.iter().map(|(s, n)| format!("{s} ({n})")).collect();
        println!("waiting for kinds: {}", said.join(", "));
    }
    let waits: usize = waiting.values().sum();
    println!("compare frames: {} frames, {equal} equal, {tied} at a known tie, {differ} differ, {waits} waiting; {most} at most", equal + tied + differ);
    Ok(differ == 0 && equal + tied > 0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((dir, names)) = args.split_first() else {
        eprintln!("usage: compare_frames OUT [case ...]   (the folder fixtures-frames.mjs wrote)");
        std::process::exit(2);
    };
    match run(Path::new(dir), names) {
        Ok(good) => std::process::exit(i32::from(!good)),
        Err(e) => {
            eprintln!("cannot be compared: {e}");
            std::process::exit(1);
        }
    }
}
