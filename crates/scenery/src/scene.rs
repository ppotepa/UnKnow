//! A scene as plain data, and the world made from it (`scene.js` of `spikes/world-2d5`).
//!
//! `{ground: {...}, things: [{kind, at: [x,z] or [x,y,z], turn, seed, ...settings of its kind}], people: [...],
//! camera: {...}, light: {hour, weather, haze}}`. A thing with `inside: n` stands in the house that is `things[n]`: its
//! place is counted from the middle of that house. A thing of a kind that does not exist is left out.
use crate::kinds::{kind_of, whole_of, Group, Kind};
#[cfg(feature = "mockup")]
use crate::plan::house_plan;
use crate::plan::{hole_at, Plan, Side};
use crate::usable::parts_of;
#[cfg(feature = "mockup")]
use crate::usable::usable;
use solid::math::{add, app, fixed, mix, ry, RAD, V3};
use solid::{Lamp, Mesh, Val, When};
#[cfg(feature = "mockup")]
use solid::{Take, World};
use std::cell::Cell;
#[cfg(feature = "mockup")]
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

/// The solids already made, by their descriptions, those used least recently the first to go.
#[derive(Default)]
struct Solids {
    /// Each solid with the count of the use that was its last.
    by_key: HashMap<String, (u64, Arc<Mesh>)>,
    used: u64,
}
impl Solids {
    fn get(&mut self, key: &str) -> Option<Arc<Mesh>> {
        self.used += 1;
        let (last, mesh) = self.by_key.get_mut(key)?;
        *last = self.used;
        Some(mesh.clone())
    }
}
/// How many solids are kept.
const KEPT: usize = 400;

thread_local! {
    static MISSES: Cell<u64> = const { Cell::new(0) };
}
/// How many solids this thread has had to make, because they were not kept.
pub fn misses() -> u64 {
    MISSES.get()
}

/// The solid of a whole description, made once.
fn kept(kind: &Kind, d: &Val) -> Arc<Mesh> {
    static SOLIDS: OnceLock<Mutex<Solids>> = OnceLock::new();
    let solids = SOLIDS.get_or_init(Mutex::default);
    let key = d.write();
    if let Some(mesh) = solids.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return mesh;
    }
    MISSES.set(MISSES.get() + 1);
    // made with the lock open: two threads may make the same solid, and one of them is kept
    let mesh = Arc::new(kind.kit(d).mesh);
    let mut solids = solids.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(mesh) = solids.get(&key) {
        return mesh;
    }
    if solids.by_key.len() >= KEPT {
        let old = solids.by_key.iter().min_by_key(|(_, (last, _))| *last).map(|(k, _)| k.clone());
        old.and_then(|k| solids.by_key.remove(&k));
    }
    solids.used += 1;
    let used = solids.used;
    solids.by_key.insert(key, (used, mesh.clone()));
    mesh
}

/// The triangles of a thing, wherever it stands; the same description is made once. `None` when there is no such kind.
/// A door is a part by itself, so whether it is open does not matter here.
pub fn solid_of(t: &Val) -> Option<Arc<Mesh>> {
    let kind = kind_of(t.s("kind"))?;
    let mut d = whole_of(t);
    for key in ["at", "turn", "inside", "live", "guest"] {
        d.remove(key);
    }
    if !parts_of(t).is_empty() {
        d.remove("open");
    }
    Some(kept(kind, &d))
}

/// The house a thing stands in, if it stands in one.
fn house_of<'a>(scene: &'a Val, t: &Val) -> Option<&'a Val> {
    scene.at("things").list().get(t.at("inside").num()? as usize)
}
/// Where a thing stands in the world and how it is turned, in degrees.
pub fn place_of(scene: &Val, t: &Val) -> (V3, f64) {
    let p = match t.at("at").list().len() {
        3 => t.at("at").row(),
        _ => {
            let [x, z]: [f64; 2] = t.at("at").row();
            [x, 0.0, z]
        }
    };
    let turn = t.n("turn");
    match house_of(scene, t) {
        None => (p, turn),
        Some(house) => {
            let (at, by) = place_of(scene, house);
            (add(at, app(&ry(by * RAD), p)), by + turn)
        }
    }
}

/// Whether a thing grows.
fn grows(t: &Val) -> bool {
    kind_of(t.s("kind")).is_some_and(|k| k.group == Group::Nature)
}

/// Where things stand nothing grows: circles `{at, r}` that cover the feet of all of them.
pub fn feet_of(scene: &Val) -> Vec<Val> {
    let mut out = Vec::new();
    for t in scene.at("things").list() {
        if !t.at("inside").is_null() || grows(t) {
            continue;
        }
        let Some(k) = solid_of(t) else {
            continue;
        };
        let (at, turn) = place_of(scene, t);
        let (mut x0, mut x1, mut z0, mut z1) = (1e9_f64, -1e9_f64, 1e9_f64, -1e9_f64);
        for q in k.v.as_chunks::<8>().0.iter().filter(|q| f64::from(q[1]) < 0.5) {
            let (x, z) = (f64::from(q[0]), f64::from(q[2]));
            x0 = x0.min(x);
            x1 = x1.max(x);
            z0 = z0.min(z);
            z1 = z1.max(z);
        }
        if x1 < x0 || x1 - x0 < 0.6 {
            continue;
        }
        let r = ((x1 - x0).min(z1 - z0) / 2.0).max(0.35);
        let many = |long: f64| (long / r / 1.6).ceil().max(1.0) as usize;
        let (nx, nz) = (many(x1 - x0), many(z1 - z0));
        let along = |lo: f64, hi: f64, i: usize, n: usize| if n > 1 { mix(lo + r * 0.8, hi - r * 0.8, i as f64 / (n - 1) as f64) } else { (lo + hi) / 2.0 };
        let m = ry(turn * RAD);
        for a in 0..nx {
            for b in 0..nz {
                let p = app(&m, [along(x0, x1, a, nx), 0.0, along(z0, z1, b, nz)]);
                let mut foot = Val::map();
                foot.set("at", [fixed(p[0] + at[0], 2), fixed(p[2] + at[2], 2)]).set("r", fixed(r, 2));
                out.push(foot);
            }
        }
    }
    out
}

#[cfg(feature = "mockup")]
/// The parts of a thing that live by themselves, as its door or its fire: each with its place in the world.
pub fn parts_at(scene: &Val, i: usize) -> Vec<(Val, Take)> {
    scene.at("things").list().get(i).map_or_else(Vec::new, |t| parts_with(scene, t, i))
}
#[cfg(feature = "mockup")]
/// The parts of the thing `i` when it is as `t` says.
fn parts_with(scene: &Val, t: &Val, i: usize) -> Vec<(Val, Take)> {
    let (at, turn) = place_of(scene, t);
    let m = ry(turn * RAD);
    parts_of(t)
        .into_iter()
        .map(|mut p| {
            let part = p.remove("name").text().unwrap_or("").to_string();
            let set = Take { at: add(at, app(&m, p.at("at").row())), turn: turn + p.n("turn"), thing: i as i32, part, ..Take::default() };
            (p, set)
        })
        .collect()
}

#[cfg(feature = "mockup")]
/// The world of a scene: the ground, what stands still, and last all that can be used, so that a renderer can tell
/// them apart. `without`: what is left out now, `3` for a thing, `3.door` for a part of one, `3.` for a thing whose
/// light stays.
pub fn world_of(scene: &Val, into: &mut World, without: Option<&BTreeSet<String>>) {
    into.clear();
    if let (true, Some(kind)) = (scene.at("ground").truthy(), kind_of("ground")) {
        let ground = scene.at("ground");
        let mut calm = ground.at("calm").list().to_vec();
        calm.extend(feet_of(scene));
        let mut d = crate::kinds::plain_of("ground").with(ground);
        d.set("calm", Val::List(calm));
        into.take(&kept(kind, &d), &Take { ground: true, ..Take::default() });
    }
    let left_out = |name: &str| without.is_some_and(|w| w.contains(name));
    let things = scene.at("things").list();
    let mut later: Vec<(Val, Take)> = Vec::new();
    for (i, t) in things.iter().enumerate() {
        if left_out(&i.to_string()) {
            continue;
        }
        let Some(k) = solid_of(t) else {
            continue;
        };
        let (at, turn) = place_of(scene, t);
        let set = Take { at, turn, thing: i as i32, airy: grows(t), ..Take::default() };
        if usable(t) {
            later.push((t.clone(), set));
        } else {
            let n = into.lamps.len();
            into.take(&k, &set);
            if t.is("kind", "house") && things.iter().any(|q| q.at("inside").num() == Some(i as f64)) {
                windows(t, at, turn, n, into);
            }
        }
        later.extend(parts_with(scene, t, i));
    }
    for (t, set) in later {
        let Some(k) = solid_of(&t) else {
            continue;
        };
        let set = Take { useful: true, ..set };
        // what is left out still gives its light
        if left_out(&format!("{}.{}", set.thing, set.part)) {
            into.take_lamps(&k, &set);
        } else {
            into.take(&k, &set);
        }
    }
}
#[cfg(feature = "mockup")]
/// A house with things in it: they bring their own fire, so its own (the lamps from `n` on) goes, and day comes in
/// through each window.
fn windows(house: &Val, at: V3, turn: f64, n: usize, into: &mut World) {
    let mut k = 0;
    into.lamps.retain(|l| {
        k += 1;
        k <= n || l.when != When::Always
    });
    let m = ry(turn * RAD);
    into.lamps.extend(window_lamps(&house_plan(&whole_of(house)), 0).into_iter().map(|l| Lamp { p: add(at, app(&m, l.p)), ..l }));
}
/// The day that comes in through each window of a storey: lamps before the windows, in the house's own metres.
pub fn window_lamps(plan: &Plan, storey: usize) -> Vec<Lamp> {
    let mut out = Vec::new();
    for side in Side::ALL {
        for h in plan.holes(side, storey).iter().filter(|h| h.what == "window") {
            let (q, turn) = hole_at(plan, side, h, storey);
            let (s, c) = (turn * RAD).sin_cos();
            let p = [q[0] - s * (plan.wall + 0.3), (h.y0 + h.y1) / 2.0 + 0.15, q[2] - c * (plan.wall + 0.3)];
            out.push(Lamp { p, color: [0.72, 0.78, 0.9], reach: 4.6, strength: 0.62, when: When::Day });
        }
    }
    out
}

#[cfg(feature = "mockup")]
/// A thing that is just being used, or a part of one, as it is now. While it moves, or is being carried off, `world_of`
/// leaves it out and it is drawn with the people.
#[derive(Clone, Debug, PartialEq)]
pub struct Moving {
    /// Its number in the scene.
    pub thing: usize,
    /// The part that moves; `None` for the whole thing.
    pub part: Option<String>,
    /// The thing (not the part) as it is now.
    pub t: Val,
    /// Throws no shadow of its own, as a flame.
    pub quiet: bool,
}
#[cfg(feature = "mockup")]
/// What moves at a moment: the people and the things that are being used. `folk`: the people at this moment, already
/// taken into a world by the caller, so the clock itself changes nothing here.
pub fn movers_at(scene: &Val, folk: World, moving: &[Moving], _clock: f64) -> World {
    let mut w = folk;
    for m in moving {
        let mut take = |t: &Val, set: Take| {
            if let Some(k) = solid_of(t) {
                w.take(&k, &Take { useful: true, quiet: m.quiet, ..set });
            }
        };
        match &m.part {
            Some(part) => parts_with(scene, &m.t, m.thing).into_iter().filter(|(_, set)| set.part == *part).for_each(|(t, set)| take(&t, set)),
            None => {
                let (at, turn) = place_of(scene, &m.t);
                take(&m.t, Take { at, turn, thing: m.thing as i32, ..Take::default() });
            }
        }
    }
    w
}

/// How many shapes a flame has in a second.
pub const FLICKER: f64 = 8.0;
#[cfg(feature = "mockup")]
/// Flames never stand still: all burning things as they are at a moment, for `movers_at`, and the names `world_of`
/// leaves out for them.
pub fn burning(scene: &Val, clock: f64) -> (Vec<Moving>, BTreeSet<String>) {
    let (mut list, mut without) = (Vec::new(), BTreeSet::new());
    for (i, t) in scene.at("things").list().iter().enumerate() {
        if t.is("lit", "no") {
            continue;
        }
        let mut now = t.clone();
        now.set("flicker", ((clock * FLICKER).floor() + i as f64 * 3.0) % 8.0);
        let parts = parts_of(t);
        for p in parts.iter().filter(|p| p.is("kind", "fire") && !p.is("lit", "no")) {
            list.push(Moving { thing: i, part: Some(p.s("name").to_string()), t: now.clone(), quiet: true });
            without.insert(format!("{i}.{}", p.s("name")));
        }
        let flickers = kind_of(t.s("kind")).is_some_and(|k| k.range.iter().any(|r| r.key == "flicker"));
        if flickers && !t.is("kind", "fire") && parts.is_empty() && usable(t) {
            list.push(Moving { thing: i, part: None, t: now, quiet: true });
            without.insert(format!("{i}."));
        }
    }
    (list, without)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn house_with_a_chair() -> Val {
        let text = r#"{"things":[{"kind":"house","at":[10,-4],"turn":90,"seed":3},{"kind":"chair","at":[1,0.3,2],"turn":10,"inside":0},{"kind":"candles","at":[0,0.3,0],"high":2.6,"inside":0},{"kind":"no such kind","at":[0,0]}]}"#;
        Val::parse(text).unwrap()
    }

    #[test]
    fn what_stands_in_a_house_turns_with_it() {
        let s = house_with_a_chair();
        let (at, turn) = place_of(&s, &s.at("things").list()[1]);
        assert!((at[0] - 12.0).abs() < 1e-9 && (at[1] - 0.3).abs() < 1e-9 && (at[2] + 5.0).abs() < 1e-9);
        assert_eq!(turn, 100.0);
    }

    #[test]
    #[cfg(feature = "mockup")]
    fn what_burns_is_left_out_of_the_world_but_its_light_stays() {
        let s = house_with_a_chair();
        let (moving, without) = burning(&s, 0.4);
        assert_eq!(without.iter().map(String::as_str).collect::<Vec<_>>(), ["2."]);
        let (mut all, mut rest) = (World::new(), World::new());
        world_of(&s, &mut all, None);
        world_of(&s, &mut rest, Some(&without));
        assert!(rest.nt() < all.nt());
        assert_eq!(rest.lamps.len(), all.lamps.len());
        assert!(all.lamps.iter().any(|l| l.when == When::Day));
        let live = movers_at(&s, World::new(), &moving, 0.4);
        assert_eq!(live.nt(), all.nt() - rest.nt());
        assert!(live.lumps.iter().all(|l| l.quiet && l.useful));
    }
}
