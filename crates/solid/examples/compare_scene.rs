//! Compares light, shadow maps, layers and the view with the mock-up:
//! `cargo run -p solid --example compare_scene -- FIXTURES [case ...]`.
//!
//! FIXTURES is the folder `node spikes/world-2d5/fixtures-scene.mjs FIXTURES` wrote. What the painter does is not
//! compared here: a stage after it starts from the mock-up's painted buffers. The last lines tell how long one picture
//! takes (build with `--release` for that). Exit code 1 when a stage differs.
use solid::fixtures::{read_json, Bin};
use solid::layer::Layer;
use solid::view::{seen_in, Pictures};
use solid::{yard, Camera, Finishing, Kit, Lens, Moment, PointFinish, PointPalette, Shade, Show, Style, Styles, Take, Val, View, Weather, World};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

/// The most a 32-bit number may differ, as a part of itself.
const LIMIT: f64 = 1e-5;
/// The most the numbers of a lens, a light or a lamp may differ.
const EXACT: f64 = 1e-9;

fn part(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(1e-9)
}

/// What a kind of stage gave over all cases.
#[derive(Default)]
struct Kind {
    stages: usize,
    differ: usize,
    points: usize,
    off: usize,
    ties: usize,
    worst: f64,
}
/// The files of the fixtures and the count of what was compared.
struct Bench {
    dir: PathBuf,
    maps: BTreeMap<String, Bin>,
    kinds: BTreeMap<String, Kind>,
    case: String,
}

/// One case: its description and its arrays.
struct Case<'a> {
    json: &'a Val,
    bin: &'a Bin,
}
impl Case<'_> {
    fn slot(&self, stage: &str, name: &str) -> &Val {
        self.json.at("stages").at(stage).at(name)
    }
    fn f32s(&self, stage: &str, name: &str) -> Vec<f32> {
        self.bin.f32s(self.slot(stage, name))
    }
    fn i32s(&self, stage: &str, name: &str) -> Vec<i32> {
        self.bin.i32s(self.slot(stage, name))
    }
    fn u8s(&self, stage: &str, name: &str) -> Vec<u8> {
        self.bin.u8s(self.slot(stage, name))
    }
}

impl Bench {
    /// Notes one stage: `[points, points that are off, ties]`, and what to say about it.
    fn note(&mut self, kind: &str, [points, off, ties]: [usize; 3], worst: f64, wrong: bool, say: &str) {
        let k = self.kinds.entry(kind.to_string()).or_default();
        k.stages += 1;
        k.points += points;
        k.off += off;
        k.ties += ties;
        k.worst = k.worst.max(worst);
        if wrong {
            k.differ += 1;
            println!("  {} {kind}: DIFFERS, {off} of {points} points, {worst:.2e} at most {say}", self.case);
        }
    }
    fn floats(&mut self, kind: &str, got: &[f32], want: &[f32]) {
        let (mut off, mut worst) = (0, 0.0_f64);
        for (a, b) in got.iter().zip(want).filter(|(a, b)| a != b) {
            off += 1;
            worst = worst.max(part(f64::from(*a), f64::from(*b)));
        }
        let sized = got.len() == want.len() && !want.is_empty();
        self.note(kind, [want.len(), off, 0], worst, !sized || worst > LIMIT, if sized { "" } else { "(other size)" });
    }
    fn same<T: PartialEq>(&mut self, kind: &str, got: &[T], want: &[T]) {
        let off = got.iter().zip(want).filter(|(a, b)| a != b).count();
        let sized = got.len() == want.len() && !want.is_empty();
        self.note(kind, [want.len(), off, 0], 0.0, !sized || off > 0, if sized { "" } else { "(other size)" });
    }
    /// Ids, with the keys that chose them: where another triangle is nearest, its key must be the same but for the last
    /// bits, which is told apart.
    fn ids(&mut self, kind: &str, got: (&[i32], &[f32]), want: (&[i32], &[f32])) {
        let (mut off, mut ties) = (0, 0);
        for i in (0..want.0.len()).filter(|&i| got.0.get(i) != want.0.get(i)) {
            if got.0.len() == want.0.len() && part(f64::from(got.1[i]), f64::from(want.1[i])) < 1e-6 {
                ties += 1;
            } else {
                off += 1;
            }
        }
        self.note(kind, [want.0.len(), off, ties], 0.0, got.0.len() != want.0.len() || want.0.is_empty() || off > 0, "");
    }
    /// Bytes of a picture: a step of 1 may come from the last bit of a colour.
    fn bytes(&mut self, kind: &str, got: &[u8], want: &[u8]) {
        let off = got.iter().zip(want).filter(|(a, b)| a != b).count();
        let worst = got.iter().zip(want).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
        let sized = got.len() == want.len() && !want.is_empty();
        self.note(kind, [want.len(), off, 0], f64::from(worst), !sized || worst > 1, if sized { "" } else { "(other size)" });
    }
    fn numbers(&mut self, kind: &str, got: &[f64], want: &[f64]) {
        let worst = got.iter().zip(want).map(|(a, b)| (a - b).abs() / b.abs().max(1.0)).fold(0.0, f64::max);
        let off = got.iter().zip(want).filter(|(a, b)| a != b).count();
        let say = if got.len() == want.len() { String::new() } else { format!("({got:?} for {want:?})") };
        self.note(kind, [want.len(), off, 0], worst, got.len() != want.len() || worst > EXACT, &say);
    }
    fn lens(&mut self, kind: &str, got: &Lens, want: &Val) {
        self.numbers(kind, &lens_row(got), &lens_want(want));
    }
    /// A map of a light: its lens, and its keys where they were written.
    fn shade(&mut self, kind: &str, got: &Shade, want: &Val) {
        self.lens(&format!("{kind}, lens"), &got.t, want.at("lens"));
        let slot = want.at("key");
        if slot.is_null() {
            return;
        }
        let file = slot.s("in").to_string();
        if !self.maps.contains_key(&file) {
            match Bin::read(&self.dir.join(&file)) {
                Ok(bin) => self.maps.insert(file.clone(), bin),
                Err(e) => return println!("  {e}"),
            };
        }
        let keys = self.maps[&file].f32s(slot);
        self.floats(&format!("{kind}, keys"), &got.key, &keys);
    }
}

fn lens_row(t: &Lens) -> Vec<f64> {
    let mut out: Vec<f64> = t.r.iter().flatten().copied().collect();
    out.extend(t.at);
    out.extend([t.s, t.cx, t.cy, t.dist, f64::from(u8::from(t.flat)), t.near]);
    out.extend(t.eye);
    out.extend(t.to_eye);
    out.extend([t.jump, t.grid]);
    out
}
fn numbers(v: &Val) -> Vec<f64> {
    match v {
        Val::Num(n) => vec![*n],
        Val::Bool(b) => vec![f64::from(u8::from(*b))],
        Val::List(l) => l.iter().flat_map(numbers).collect(),
        _ => Vec::new(),
    }
}
fn lens_want(v: &Val) -> Vec<f64> {
    ["R", "at", "S", "cx", "cy", "dist", "flat", "near", "eye", "toEye", "jump", "grid"].iter().flat_map(|k| numbers(v.at(k))).collect()
}
fn areas(v: &Val) -> Vec<f64> {
    numbers(v)
}
fn flat(a: &[solid::Area]) -> Vec<f64> {
    a.iter().flatten().map(|&x| x as f64).collect()
}

/// The one thing the mock-up's finish does with plain numbers: a picture made fine is drawn a little harder. It stands
/// here so that this case can be compared without the finish of the crate.
struct Harder {
    cols: usize,
    rows: usize,
}
impl PointFinish for Harder {
    fn at(&self, col: &[f32], c: &mut [f64; 3], x: usize, y: usize) {
        let w = self.cols * 4;
        if x > 0 && y > 0 && x < self.cols - 1 && y < self.rows - 1 {
            let i = y * w + x * 4;
            let around = [i - w, i + w, i - 4, i + 4];
            if around.iter().all(|&o| col[o + 3] != 0.0) {
                let v = |o: usize| f64::from(col[o]);
                let off = |k: usize| 4.0 * v(i + k) - v(i - 4 + k) - v(i + 4 + k) - v(i - w + k) - v(i + w + k);
                let d = 0.35 * off(0) + 0.5 * off(1) + 0.15 * off(2);
                let more = (d * 0.5 * 0.25).clamp(-16.0, 16.0);
                *c = c.map(|v| v + more);
            }
        }
        *c = c.map(|v| v.clamp(0.0, 255.0));
    }
    fn glow(&self) -> Option<&[f32]> {
        None
    }
}
struct OnlyHarder;
impl Finishing for OnlyHarder {
    fn finish(&self, _: &Style, _: &[f32], cols: usize, rows: usize, glow: Option<solid::view::Glow>, weight: f64) -> Option<Box<dyn PointFinish>> {
        // the still layer alone is made fine; its weight is 1
        (glow.is_none() && weight == 1.0).then(|| Box::new(Harder { cols, rows }) as Box<dyn PointFinish>)
    }
    fn palette(&self, _: &Val, _: Option<&Pictures>) -> Option<Box<dyn PointPalette>> {
        None
    }
}

/// Who walks in the yard at a moment: the walker, and a flame that throws no shadow.
fn movers(m: &Val) -> World {
    let ([x, z], mut w) = (m.at("stand").row(), World::new());
    let (mut walker, mut spark) = (Kit::new(), Kit::new());
    yard::walker(&mut walker);
    yard::spark(&mut spark);
    w.take(&walker.mesh, &Take { at: [x, 0.0, z], turn: m.n("turn"), scale: m.n("scale"), thing: 0, ..Take::default() });
    w.take(&spark.mesh, &Take { at: [x + 0.35, 0.8, z + 0.1], quiet: true, thing: 1, part: "flame".into(), ..Take::default() });
    w
}

/// A view as the case describes it, before its first picture.
fn view_of(c: &Val, world: &Arc<World>) -> View {
    let (styles, moment) = (c.at("styles"), Moment { hour: c.n("hour"), weather: Weather::named(c.s("weather")).unwrap_or_default(), haze: 1.0 });
    let set = Styles { still: Style::read(styles.at("still")), live: Style::read(styles.at("live")), fine: styles.at("still").is("draw", "fine"), stand_out: c.n("standOut"), ..Styles::default() };
    let hide = c.at("hide").list().iter().filter_map(Val::text).map(String::from).collect();
    let mut v = View::new(c.n("W") as usize, c.n("H") as usize);
    v.styled(&set, c.at("rough").truthy()).set_world(Arc::clone(world), &moment, &Show { hide, inside: c.at("inside").truthy(), ..Show::default() });
    v.look(&Camera::read(c.at("camera")));
    if set.fine {
        v.finishing = Some(Box::new(OnlyHarder));
    }
    v
}

fn the_light(b: &mut Bench, c: &Val, v: &View) {
    let (l, w) = (&v.sight.light, c.at("light"));
    let got = [&l.dir[..], &l.sun, &l.sky, &l.back, &[l.night, l.day, l.fog], &l.mist, &[f64::from(u8::from(l.up))]].concat();
    let want: Vec<f64> = ["dir", "sun", "sky", "back", "night", "day", "fog", "mist", "up"].iter().flat_map(|k| numbers(w.at(k))).collect();
    b.numbers("light", &got, &want);
    let lamps = c.at("lamps").list();
    let got: Vec<f64> = v.sight.lamps.iter().flat_map(|l| [&l.lamp.p[..], &l.lamp.color, &[l.lamp.reach, l.k, l.maps.len() as f64]].concat()).collect();
    let want: Vec<f64> = lamps.iter().flat_map(|l| [numbers(l.at("p")), numbers(l.at("color")), vec![l.n("reach"), l.n("k"), l.at("maps").list().len() as f64]].concat()).collect();
    b.numbers("lit lamps", &got, &want);
    b.shade("map of the sun", &v.sight.sun_map, c.at("sunMap"));
    b.shade("map of the sky", &v.sight.sky_map, c.at("skyMap"));
    for (l, w) in v.sight.lamps.iter().zip(lamps) {
        for (s, w) in l.maps.iter().zip(w.at("maps").list()) {
            b.shade("map of a lamp", s, w);
        }
    }
    for (l, w) in [(&v.still, c.at("sizes").at("still")), (&v.live, c.at("sizes").at("live"))] {
        let got = [l.cols, l.rows, l.point, l.q, l.k, l.gw, l.gh, l.w, l.h].map(|x| x as f64);
        b.numbers("size of a layer", &got, &["W", "H", "point", "q", "K", "GW", "GH", "w", "h"].map(|k| w.n(k)));
        b.lens("lens of a layer", &l.t, w.at("lens"));
    }
    b.numbers("span", &[v.span], &[c.n("span")]);
}

fn the_picture(b: &mut Bench, case: &Case, v: &mut View) {
    let c = case.json;
    v.draw(None);
    match (v.sight.near(), c.at("near")) {
        (Some(s), w) if !w.is_null() => b.shade("finer map of the sun", s, w),
        (s, w) => b.numbers("finer map of the sun, none", &[f64::from(u8::from(s.is_some()))], &[f64::from(u8::from(!w.is_null()))]),
    }
    let (a, l) = (&v.still, &v.live);
    let keys = case.f32s("still.fill", "key");
    b.floats("still, keys", &a.key, &keys);
    b.ids("still, ids", (&a.ids, &a.key), (&case.i32s("still.fill", "ids"), &keys));
    b.floats("still, distances", &a.z, &case.f32s("still.outline", "z"));
    b.same("still, parts", &a.part, &case.i32s("still.outline", "part"));
    b.floats("still, distances for corners", &a.zn, &case.f32s("still.corners", "zn"));
    let keys = case.f32s("live.fill", "key0");
    b.floats("live, keys", &l.key0, &keys);
    b.ids("live, ids", (&l.ids0, &l.key0), (&case.i32s("live.fill", "ids0"), &keys));
    b.floats("live, distances", &l.z, &case.f32s("live.outline", "z"));
    b.same("live, parts", &l.part, &case.i32s("live.outline", "part"));
    b.numbers("boxes of things to use", &flat(&l.boxes), &areas(c.at("stages").at("live.fill").at("boxes")));
    // from the mock-up's colours on
    v.still.raw = case.f32s("still.paint", "raw");
    v.live.raw = case.f32s("live.paint", "raw");
    if v.still.k > 1 {
        v.still.shrink(0, v.still.rows - 1);
        b.floats("still, made small", &v.still.col, &case.f32s("still.shrink", "col"));
    }
    v.develop(None);
    b.bytes("still, developed", &v.still.base, &case.u8s("still.develop", "base"));
    b.bytes("live, developed", &v.live.base, &case.u8s("live.develop", "base"));
    let who = movers(&c.at("moments").list()[0]);
    let seen = seen_in(&mut [&mut v.still, &mut v.live], Some(&who));
    for (got, name) in seen.pictures.iter().zip(["still", "live", "movers"]) {
        b.bytes("colours for a palette", got, &case.u8s("seen", name));
    }
    b.numbers("skins for a palette", &seen.skins.concat(), &numbers(c.at("stages").at("seen").at("skins")));
}

/// Points outside the boxes touched that are not as they were before anyone moved.
fn left_over(l: &Layer) -> usize {
    let inside = |x: usize, y: usize| l.touched.iter().any(|a| x >= a[0] && x <= a[2] && y >= a[1] && y <= a[3]);
    (0..l.cols * l.rows).filter(|i| !inside(i % l.cols, i / l.cols) && l.out[i * 4..i * 4 + 4] != l.base[i * 4..i * 4 + 4]).count()
}

/// What the maps answer about places on what is seen.
fn the_answers(b: &mut Bench, m: &Val, v: &View) {
    let s = &v.sight;
    for a in m.at("answers").list() {
        let ([x, y, z], spin) = (a.at("p").row(), a.n("spin"));
        let yes = |b: bool| f64::from(u8::from(b));
        let mut got = vec![s.sun_map.open(x, y, z, 0.05, 1.0), s.sun_map.open(x, y, z, 0.02, 2.0), s.sun_map.soft(x, y, z, 0.03, 0.11, spin), s.sun_map.soft(x, y, z, 0.03, 0.01, spin)];
        got.extend([s.sky_map.wide(x, y, z, 0.12), yes(s.own.meets(x, y, z, 0.03)), s.own.open(x, y, z, 0.03, 1.0)]);
        if let Some(near) = s.near() {
            got.extend([yes(near.holds(x, y, z)), near.open(x, y, z, 0.01, 1.0), near.soft(x, y, z, 0.01, 0.11, spin), yes(near.meets(x, y, z, 0.01))]);
        }
        for (l, side) in s.lamps.iter().filter(|l| !l.maps.is_empty()).zip(a.at("sides").list()) {
            let map = &l.maps[side.num_or(0.0) as usize];
            got.extend([map.open(x, y, z, 0.07, 1.0), map.open(x, y, z, 0.07, 1.5), map.soft(x, y, z, 0.07, 0.06, spin), yes(map.meets(x, y, z, 0.07))]);
            for map in &l.live {
                got.extend([map.open(x, y, z, 0.05, 1.0), yes(map.meets(x, y, z, 0.05))]);
            }
        }
        b.numbers("answers of the maps", &got, &numbers(a.at("of")));
    }
}

fn a_moment(b: &mut Bench, case: &Case, v: &mut View, n: usize) {
    let m = &case.json.at("moments").list()[n];
    let stage = |s: &str| format!("moment{n}.{s}");
    v.draw_live(Some(Arc::new(movers(m))), m.n("clock"));
    b.shade("map of who moves, sun", &v.sight.own, m.at("own"));
    for (l, w) in v.sight.lamps.iter().zip(m.at("lamps").list()) {
        let want = w.at("live").list();
        b.numbers("who a lamp sees", &l.who.iter().map(|&n| n as f64).collect::<Vec<_>>(), &want.iter().map(|w| w.n("who")).collect::<Vec<_>>());
        if !want.is_empty() {
            b.numbers("bit of a lamp", &[f64::from(l.bit)], &[w.n("bit")]);
        }
        for (s, w) in l.live.iter().zip(want) {
            b.shade("map of who moves, lamp", s, w);
        }
    }
    the_answers(b, m, v);
    let l = &v.live;
    let keys = case.f32s(&stage("live.fill"), "key");
    b.floats("moment, keys", &l.key, &keys);
    b.ids("moment, ids", (&l.ids, &l.key), (&case.i32s(&stage("live.fill"), "ids"), &keys));
    b.floats("moment, distances", &l.z, &case.f32s(&stage("marks"), "z"));
    b.same("moment, parts", &l.part, &case.i32s(&stage("marks"), "part"));
    b.same("moment, mask of the live layer", &l.mask, &case.u8s(&stage("marks"), "liveMask"));
    b.same("moment, mask of the still layer", &v.still.mask, &case.u8s(&stage("marks"), "stillMask"));
    b.numbers("moment, boxes of bodies", &flat(&l.bodies), &areas(m.at("bodies")));
    b.numbers("moment, boxes touched, live", &flat(&l.touched), &areas(m.at("touchedLive")));
    b.numbers("moment, boxes touched, still", &flat(&v.still.touched), &areas(m.at("touchedStill")));
    b.numbers("moment, points left over", &[(left_over(&v.still) + left_over(&v.live)) as f64], &[0.0]);
    let (mut at, mut see) = (0, Vec::new());
    let asked = m.at("asked").list();
    for a in asked {
        let (got, w) = (v.at(a.n("x"), a.n("y")), a.at("at"));
        let same = match got {
            None => w.is_null(),
            Some(s) => !w.is_null() && f64::from(s.thing) == w.n("thing") && s.part == w.s("part") && s.useful == w.at("use").truthy() && s.moving == w.at("moving").truthy(),
        };
        at += usize::from(!same);
        let place = v.see(a.at("p").row());
        see.push((place.map_or(vec![-1.0], |p| p.to_vec()), if a.at("see").is_null() { vec![-1.0] } else { numbers(a.at("see")) }));
    }
    b.note("what is at a place", [asked.len(), at, 0], 0.0, at > 0 || asked.len() != 24, "");
    let (got, want): (Vec<_>, Vec<_>) = see.into_iter().unzip();
    b.numbers("where a place is seen", &got.concat(), &want.concat());
    // the finished frame from the mock-up's layers
    v.still.out = case.u8s(&stage("end"), "stillOut");
    v.live.out = case.u8s(&stage("end"), "liveOut");
    b.bytes("frame", &v.compose(), &case.u8s(&stage("end"), "frame"));
}

/// How long one picture of the yard takes, 320 by 200 with 2 samples; the least of some runs.
fn times(world: &Arc<World>) {
    let who = Val::parse(r#"{"stand":[-0.4,1.1],"turn":35,"scale":1}"#).map(|m| Arc::new(movers(&m)));
    let Ok(who) = who else { return };
    let eye = Camera { eye: Some([1.2, 1.5, 2.6]), at: [-1.5, 1.2, -2.0], fov: 62.0, ..Camera::default() };
    let above = Camera { at: [0.5, 0.6, 0.0], yaw: 25.0, span: 9.0, ..Camera::default() };
    for (name, camera) in [("from above", above), ("in a room", eye)] {
        let mut v = View::new(320, 200);
        let (mut light, mut parts, mut live, mut compose) = (f64::MAX, [f64::MAX; 5], f64::MAX, f64::MAX);
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
        for _ in 0..8 {
            v.styled(&Styles::default(), false);
            let t = Instant::now();
            v.set_world(Arc::clone(world), &Moment { hour: 21.0, ..Moment::default() }, &Show { inside: camera.eye.is_some(), ..Show::default() });
            light = light.min(ms(t));
            v.look(&camera);
            let (whole, mut t) = (Instant::now(), Instant::now());
            let mut work = v.start(usize::MAX, None);
            let mut n = 0;
            while v.advance(&mut work).is_some() {
                // still depth, live depth, still colours, then boxes and finish together
                let took = ms(t);
                parts[n.min(3)] = parts[n.min(3)].min(took);
                (t, n) = (Instant::now(), n + 1);
            }
            parts[4] = parts[4].min(ms(whole));
            let t = Instant::now();
            v.draw_live(Some(Arc::clone(&who)), 0.0);
            live = live.min(ms(t));
            let t = Instant::now();
            std::hint::black_box(v.compose());
            compose = compose.min(ms(t));
        }
        println!("time {name}: lights and maps {light:.1} ms; picture {:.1} ms (still depth with the finer map of the sun {:.1}, live depth {:.1}, still colours by the painter as it is {:.1}); who moves {live:.1} ms; compose {compose:.1} ms", parts[4], parts[0], parts[1], parts[2]);
    }
}

fn run(dir: &Path, names: &[String]) -> Result<(usize, usize), String> {
    let scene = dir.join("scene");
    let index = read_json(&scene.join("index.json"))?;
    let mut b = Bench { dir: scene.clone(), maps: BTreeMap::new(), kinds: BTreeMap::new(), case: String::new() };
    let world = Arc::new(yard::world());
    for name in index.list().iter().filter_map(Val::text).filter(|n| names.is_empty() || names.iter().any(|m| m == n)) {
        let (json, bin) = (read_json(&scene.join(format!("{name}.json")))?, Bin::read(&scene.join(format!("{name}.bin")))?);
        let case = Case { json: &json, bin: &bin };
        b.case = name.to_string();
        let mut v = view_of(&json, &world);
        the_light(&mut b, &json, &v);
        the_picture(&mut b, &case, &mut v);
        for n in 0..json.at("moments").list().len() {
            a_moment(&mut b, &case, &mut v, n);
        }
    }
    for (name, k) in &b.kinds {
        let ties = if k.ties > 0 { format!(", {} points where two triangles lie at one depth", k.ties) } else { String::new() };
        let state = if k.differ == 0 { "equal".to_string() } else { format!("{} DIFFER", k.differ) };
        println!("{name:34} {:4} stages {state}; {} of {} numbers not bit for bit, {:.1e} at most{ties}", k.stages, k.off, k.points, k.worst);
    }
    times(&world);
    Ok((b.kinds.values().map(|k| k.stages).sum(), b.kinds.values().map(|k| k.differ).sum()))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((dir, names)) = args.split_first() else {
        eprintln!("usage: compare_scene FIXTURES [case ...]   (the folder fixtures-scene.mjs wrote)");
        std::process::exit(2);
    };
    match run(Path::new(dir), names) {
        Ok((stages, differ)) => {
            println!("compare scene: {stages} stages, {differ} differ");
            std::process::exit(i32::from(differ > 0 || stages == 0));
        }
        Err(e) => {
            eprintln!("cannot be compared: {e}");
            std::process::exit(1);
        }
    }
}
