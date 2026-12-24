//! Compares the painter with the mock-up: `cargo run -p solid --example compare_paint -- SCENE [PAINT] [case ...]`.
//!
//! SCENE is the folder `node spikes/world-2d5/fixtures-scene.mjs SCENE` wrote: for each of its cases the painter starts
//! from the mock-up's own buffers and maps, and what it writes is compared. PAINT is the folder
//! `node spikes/world-2d5/fixtures-paint.mjs PAINT` wrote: the small functions alone, and the yard in every look, from
//! the buffers of this crate (which compare_scene shows to be the mock-up's). The last lines tell how long the painter
//! takes (build with `--release` for that). Exit code 1 when a case differs.
use solid::fixtures::{read_json, Bin};
use solid::layer::{Layer, BODY};
use solid::math::V3;
use solid::paint::{self, Drawn, Streak, Toned};
use solid::view::{Glow, Pictures};
use solid::{yard, Area, Camera, Finish, Finishing, Frame, Kit, Light, Material, Moment, PointFinish, PointPalette, Shade, Show, Sight, Stuff, Style, Styles, Take, Val, View, Weather, World};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

/// The most a colour may differ, as a part of itself; below 1 (of 255) as it is.
const LIMIT: f64 = 1e-4;
/// The most points of a picture that may lie at a threshold.
const THRESHOLDS: usize = 5;

/// What a kind of picture gave over all cases.
#[derive(Default)]
struct Kind {
    pictures: usize,
    differ: usize,
    points: usize,
    off: usize,
    threshold: usize,
    worst: f64,
}
#[derive(Default)]
struct Bench {
    kinds: BTreeMap<String, Kind>,
    case: String,
    cases: usize,
    differ: usize,
    wrong: bool,
}
impl Bench {
    fn begin(&mut self, case: &str) {
        self.case = case.to_string();
        self.wrong = false;
    }
    fn end(&mut self) {
        self.cases += 1;
        self.differ += usize::from(self.wrong);
    }
    fn note(&mut self, kind: &str, k: Kind, first: &str) {
        let wrong = k.off > 0 || k.threshold > THRESHOLDS || k.points == 0;
        if wrong {
            self.wrong = true;
            println!("  {} | {kind}: DIFFERS, {} of {} points, {} at a threshold, {:.2e} at most; {first}", self.case, k.off, k.points, k.threshold, k.worst);
        }
        let all = self.kinds.entry(kind.to_string()).or_default();
        all.pictures += 1;
        all.differ += usize::from(wrong);
        all.points += k.points;
        all.off += k.off;
        all.threshold += k.threshold;
        all.worst = all.worst.max(k.worst);
    }
    /// Rows of numbers, `per` to a point. `limit`: how far apart two may lie, and how that is measured. `at`: a point in
    /// words. `other`: whether the mock-up's answer comes out too when the point is asked a hair beside its place.
    #[allow(clippy::too_many_arguments)]
    fn rows<T: Copy + Into<f64>>(&mut self, kind: &str, per: usize, (limit, measure): (f64, Measure), got: &[T], want: &[T], at: &dyn Fn(usize) -> String, other: &mut dyn FnMut(usize) -> bool) {
        let mut k = Kind { points: want.len() / per, ..Kind::default() };
        let mut first = String::new();
        if got.len() != want.len() {
            (k.off, first) = (k.points.max(1), format!("{} numbers for {}", got.len(), want.len()));
        }
        for i in 0..if got.len() == want.len() { k.points } else { 0 } {
            let (a, b) = (&got[i * per..(i + 1) * per], &want[i * per..(i + 1) * per]);
            let gap = a.iter().zip(b).map(|(&a, &b)| measure(a.into(), b.into())).fold(0.0, f64::max);
            if gap <= limit {
                k.worst = k.worst.max(gap);
            } else if other(i) {
                k.threshold += 1;
            } else {
                if k.off == 0 {
                    let say = |v: &[T]| v.iter().map(|&v| format!("{:.4}", v.into())).collect::<Vec<_>>().join(" ");
                    first = format!("first {}: {} for {}", at(i), say(a), say(b));
                }
                k.off += 1;
                k.worst = k.worst.max(gap);
            }
        }
        self.note(kind, k, &first);
    }
    /// Bytes of a picture: a step of 1 may come from the last bit of a colour.
    fn bytes(&mut self, kind: &str, got: &[u8], want: &[u8], at: &dyn Fn(usize) -> String) {
        self.rows(kind, 4, (1.0, |a, b| (a - b).abs()), got, want, at, &mut |_| false);
    }
}
type Measure = fn(f64, f64) -> f64;
/// How far two colours lie apart; no number at all is far from everything.
fn apart(a: f64, b: f64) -> f64 {
    let gap = (a - b).abs() / a.abs().max(b.abs()).max(1.0);
    if gap.is_nan() {
        f64::INFINITY
    } else {
        gap
    }
}

/// The finish of this crate, for the cases whose shadows go through one.
struct Ends(Finish);
impl PointFinish for Ends {
    fn at(&self, col: &[f32], c: &mut V3, x: usize, y: usize) {
        self.0.at(col, c, x, y);
    }
    fn glow(&self) -> Option<&[f32]> {
        None
    }
}
struct Finisher;
impl Finishing for Finisher {
    fn finish(&self, style: &Style, col: &[f32], cols: usize, rows: usize, _: Option<Glow>, weight: f64) -> Option<Box<dyn PointFinish>> {
        Some(Box::new(Ends(Finish::new(style, col, cols, rows, Frame { weight, ..Frame::default() }))))
    }
    fn palette(&self, _: &Val, _: Option<&Pictures>) -> Option<Box<dyn PointPalette>> {
        None
    }
}

/// Who walks in the yard: the walker, and a flame that throws no shadow.
fn movers(m: &Val) -> Arc<World> {
    let ([x, z], mut w) = (m.at("stand").row(), World::new());
    let (mut walker, mut spark) = (Kit::new(), Kit::new());
    yard::walker(&mut walker);
    yard::spark(&mut spark);
    w.take(&walker.mesh, &Take { at: [x, 0.0, z], turn: m.n("turn"), scale: m.n("scale"), thing: 0, ..Take::default() });
    w.take(&spark.mesh, &Take { at: [x + 0.35, 0.8, z + 0.1], quiet: true, thing: 1, part: "flame".into(), ..Take::default() });
    Arc::new(w)
}
fn moment(c: &Val) -> Moment {
    Moment { hour: c.n("hour"), weather: Weather::named(c.s("weather")).unwrap_or_default(), haze: 1.0 }
}
/// A view of the yard as a case describes it.
fn view_of(c: &Val, world: &Arc<World>, still: &Val, live: &Val, [w, h]: [usize; 2]) -> View {
    let set = Styles { still: Style::read(still), live: Style::read(live), fine: still.is("draw", "fine"), stand_out: c.n("standOut"), ..Styles::default() };
    let hide = c.at("hide").list().iter().filter_map(Val::text).map(String::from).collect();
    let mut v = View::new(w, h);
    v.styled(&set, c.at("rough").truthy()).set_world(Arc::clone(world), &moment(c), &Show { hide, inside: c.at("inside").truthy(), ..Show::default() });
    v.look(&Camera::read(c.at("camera")));
    v
}

/// A point of a layer in words: its place and what it shows.
fn at_point(l: &Layer, s: &Sight, wide: usize, scale: usize, i: usize) -> String {
    let (x, y) = (i % wide, i / wide);
    let (px, py) = (x * scale + scale / 2, y * scale + scale / 2);
    let id = l.ids[py * l.w + px];
    let what = match &s.movers {
        _ if id < 0 => "nothing".to_string(),
        Some(m) if id >= solid::layer::P0 => format!("{:?} that moves", m.mats[usize::from(m.tm[(id - solid::layer::P0) as usize])]),
        _ => format!("{:?}", s.world.mats[usize::from(s.world.tm[id as usize])]),
    };
    format!("at ({x}, {y}), {what}")
}
/// Paints the boxes `areas` of a layer into numbers of their own.
fn painted(l: &Layer, s: &Sight, areas: &[Area]) -> Vec<f32> {
    let mut raw = vec![0.0; l.gw * l.gh * 4];
    for a in areas {
        paint::paint(l, s, *a, &mut raw[a[1] * l.gw * 4..(a[3] + 1) * l.gw * 4]);
    }
    raw
}
/// Compares what the painter makes of a layer with the mock-up's picture.
fn picture(b: &mut Bench, kind: &str, l: &mut Layer, s: &Sight, areas: &[Area], want: &[f32]) {
    let got = painted(l, s, areas);
    // the points that differ, asked again a hair beside their place
    let mut beside = Vec::new();
    let (cx, cy) = (l.t.cx, l.t.cy);
    if got.len() == want.len() {
        for i in (0..l.gw * l.gh).filter(|i| (0..4).any(|k| apart(got[i * 4 + k].into(), want[i * 4 + k].into()) > LIMIT)).take(50) {
            let (x, y) = (i % l.gw, i / l.gw);
            for (dx, dy) in [(1e-9, 0.0), (-1e-9, 0.0), (0.0, 1e-9), (0.0, -1e-9), (1e-8, 1e-8), (-1e-8, -1e-8)] {
                (l.t.cx, l.t.cy) = (cx + dx, cy + dy);
                let again = painted(l, s, &[[x, y, x, y]]);
                if (0..4).all(|k| apart(again[i * 4 + k].into(), want[i * 4 + k].into()) <= LIMIT) {
                    beside.push(i);
                    break;
                }
            }
            (l.t.cx, l.t.cy) = (cx, cy);
        }
    }
    b.rows(kind, 4, (LIMIT, apart), &got, want, &|i| at_point(l, s, l.gw, l.q, i), &mut |i| beside.contains(&i));
}

/// The files of maps, each read once.
struct Maps {
    dir: PathBuf,
    read: BTreeMap<String, Bin>,
}
impl Maps {
    /// Puts the mock-up's lens and, where they were written, its keys into a map.
    fn load(&mut self, map: &mut Shade, want: &Val) -> Result<(), String> {
        let (t, w) = (&mut map.t, want.at("lens"));
        let r = w.at("R").list();
        t.r = std::array::from_fn(|i| r[i].row());
        (t.at, t.eye, t.to_eye) = (w.at("at").row(), w.at("eye").row(), w.at("toEye").row());
        (t.s, t.cx, t.cy, t.dist, t.near) = (w.n("S"), w.n("cx"), w.n("cy"), w.n("dist"), w.n("near"));
        let slot = want.at("key");
        if slot.is_null() {
            return Ok(());
        }
        let file = slot.s("in");
        if !self.read.contains_key(file) {
            self.read.insert(file.to_string(), Bin::read(&self.dir.join(file))?);
        }
        map.key = self.read[file].f32s(slot);
        Ok(())
    }
}

fn whole(l: &Layer) -> Area {
    [0, 0, l.gw - 1, l.gh - 1]
}

/// One case of the scene: the painter from the mock-up's buffers on.
fn scene_case(b: &mut Bench, c: &Val, bin: &Bin, maps: &mut Maps, world: &Arc<World>) -> Result<(), String> {
    let slot = |stage: &str, name: &str| c.at("stages").at(stage).at(name).clone();
    let (f32s, i32s, u8s) = (|s: &str, n: &str| bin.f32s(&slot(s, n)), |s: &str, n: &str| bin.i32s(&slot(s, n)), |s: &str, n: &str| bin.u8s(&slot(s, n)));
    let mut v = view_of(c, world, c.at("styles").at("still"), c.at("styles").at("live"), [c.n("W") as usize, c.n("H") as usize]);
    v.finishing = Some(Box::new(Finisher));
    v.draw(None);
    let s = &mut v.sight;
    maps.load(&mut s.sun_map, c.at("sunMap"))?;
    maps.load(&mut s.sky_map, c.at("skyMap"))?;
    if s.near_used {
        maps.load(&mut s.near_map, c.at("near"))?;
    }
    for (l, w) in s.lamps.iter_mut().zip(c.at("lamps").list()) {
        for (map, w) in l.maps.iter_mut().zip(w.at("maps").list()) {
            maps.load(map, w)?;
        }
    }
    let (a, l) = (&mut v.still, &mut v.live);
    (a.key, a.ids) = (f32s("still.fill", "key"), i32s("still.fill", "ids"));
    (a.z, a.part, a.zn) = (f32s("still.outline", "z"), i32s("still.outline", "part"), f32s("still.corners", "zn"));
    (l.key0, l.ids0) = (f32s("live.fill", "key0"), i32s("live.fill", "ids0"));
    (l.key, l.ids) = (l.key0.clone(), l.ids0.clone());
    (l.z, l.part) = (f32s("live.outline", "z"), i32s("live.outline", "part"));
    let area = whole(a);
    let raws = [f32s("still.paint", "raw"), f32s("live.paint", "raw")];
    picture(b, "still picture", a, s, &[area], &raws[0]);
    let boxes = l.boxes.clone();
    picture(b, "things to use", l, s, &boxes, &raws[1]);
    [a.raw, l.raw] = raws;
    a.shrink(0, a.rows - 1);
    v.develop(None);

    for (n, m) in c.at("moments").list().iter().enumerate() {
        let stage = |s: &str| format!("moment{n}.{s}");
        v.draw_live(Some(movers(m)), m.n("clock"));
        maps.load(&mut v.sight.own, m.at("own"))?;
        for (l, w) in v.sight.lamps.iter_mut().zip(m.at("lamps").list()) {
            for (map, w) in l.live.iter_mut().zip(w.at("live").list()) {
                maps.load(map, w)?;
            }
        }
        let (s, a, l) = (&v.sight, &mut v.still, &mut v.live);
        (l.key, l.ids) = (f32s(&stage("live.fill"), "key"), i32s(&stage("live.fill"), "ids"));
        (l.z, l.part) = (f32s(&stage("marks"), "z"), i32s(&stage("marks"), "part"));
        (l.mask, a.mask) = (u8s(&stage("marks"), "liveMask"), u8s(&stage("marks"), "stillMask"));
        (a.out, l.out) = (u8s("still.develop", "base"), u8s("live.develop", "base"));
        for layer in [&mut *a, &mut *l] {
            for i in 0..layer.touched.len() {
                paint::shade(layer, s, layer.touched[i]);
            }
        }
        b.bytes("shadows of who moves, still", &a.out, &u8s(&stage("end"), "stillOut"), &|i| at_point(a, s, a.cols, a.q * a.k, i));
        if !l.bodies.is_empty() {
            b.bytes("shadows of who moves, live", &l.out, &u8s(&stage("live.shade"), "out"), &|i| at_point(l, s, l.cols, l.q, i));
        }
        for i in 0..l.bodies.len() {
            paint::body_paint(l, s, l.bodies[i]);
        }
        b.bytes("who moves", &l.out, &u8s(&stage("end"), "liveOut"), &|i| at_point(l, s, l.cols, l.q, i));
    }
    Ok(())
}

/// The yard in one look, from the buffers of this crate.
fn look_case(b: &mut Bench, c: &Val, bin: &Bin, world: &Arc<World>) {
    let mut v = view_of(c, world, c.at("style"), c.at("style"), [160, 100]);
    v.draw(None);
    let (s, a, l) = (&v.sight, &mut v.still, &mut v.live);
    let area = whole(a);
    let raws = [bin.f32s(c.at("still")), bin.f32s(c.at("live"))];
    picture(b, "looks, still picture", a, s, &[area], &raws[0]);
    let boxes = l.boxes.clone();
    picture(b, "looks, things to use", l, s, &boxes, &raws[1]);
    [a.raw, l.raw] = raws;
    a.shrink(0, a.rows - 1);
    v.develop(None);
    v.wind = c.n("wind");
    let place = |l: &Layer, s: &Sight, i: usize| at_point(l, s, l.cols, l.q * l.k, i);
    v.draw_live(None, c.n("clock"));
    b.bytes("looks, wind in the leaves", &v.still.out, &bin.u8s(c.at("sway")), &|i| place(&v.still, &v.sight, i));
    v.draw_live(Some(movers(c)), c.n("clock"));
    b.bytes("looks, shadows of who moves", &v.still.out, &bin.u8s(c.at("stillOut")), &|i| place(&v.still, &v.sight, i));
    b.bytes("looks, who moves", &v.live.out, &bin.u8s(c.at("liveOut")), &|i| place(&v.live, &v.sight, i));
}

/// A small function asked with one row: the style, the row's numbers by their place, and the row itself.
type Answer<'a> = dyn Fn(&Style, &dyn Fn(usize) -> f64, &[Val]) -> f64 + 'a;
/// The small functions alone, each a case of its own.
fn small(b: &mut Bench, dir: &Path) -> Result<(), String> {
    let (json, bin) = (read_json(&dir.join("small.json"))?, Bin::read(&dir.join("small.bin"))?);
    let styles: Vec<Style> = json.at("styles").list().iter().map(Style::read).collect();
    let kind = |v: &Val| v.text().and_then(Stuff::named).unwrap_or(Stuff::Cloth);
    // the answers of a function over its rows: the last number of each is the mock-up's
    let mut each = |name: &str, f: &Answer<'_>| {
        let rows = json.at(name).list();
        let got: Vec<f64> = rows.iter().map(|r| f(&styles[r.list()[0].num_or(0.0) as usize], &|i| r.list()[i].num_or(f64::NAN), r.list())).collect();
        let want: Vec<f64> = rows.iter().map(|r| r.list().last().and_then(Val::num).unwrap_or(f64::NAN)).collect();
        b.begin(name);
        b.rows("small functions", 1, (1e-9, apart), &got, &want, &|i| rows[i].write(), &mut |_| false);
        b.end();
    };
    each("banded", &|s, n, _| paint::banded(s, n(1), n(2) as usize, n(3) as usize));
    each("marked", &|s, n, _| paint::marked(s, n(1), n(2), n(3), n(4)));
    each("strokes", &|s, n, r| paint::strokes(s, [n(1), n(2)], r[3].truthy(), kind(&r[4]), n(5), n(6)));
    let fig = json.at("figure");
    let (part, z, uv) = (bin.u8s(fig.at("part")), bin.f32s(fig.at("z")), bin.f32s(fig.at("uv")));
    let on = Drawn { w: fig.n("w") as usize, part: &part, z: &z, uv: uv.as_chunks::<2>().0 };
    each("hatched", &|s, n, r| paint::hatched(s, &on, n(1) as usize, n(2), n(3), kind(&r[4])));

    let rows = json.at("ramp").list();
    let (mut got, mut want): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    for r in rows.iter().map(Val::list) {
        let (shade, l) = (r[0].num_or(0.0), r[3].num_or(0.0));
        let m = Material { c: r[1].row(), kind: kind(&r[2]), tex: None, weight: 1.0, glow: 0.0, always: false, through: false, base: 0 };
        got.extend([paint::ramp(&m, l, shade), Toned::of(&m, shade).at(l)].concat());
        want.extend([r[4].row::<3>(), r[5].row::<3>()].concat());
    }
    b.begin("ramp, tones kept");
    b.rows("small functions", 6, (2e-7, apart), &got, &want, &|i| rows[i].write(), &mut |_| false);
    b.end();

    let rows = json.at("sky").list();
    let got = rows.iter().map(Val::list).flat_map(|r| {
        let when = Moment { hour: r[1].num_or(0.0), weather: r[2].text().and_then(Weather::named).unwrap_or_default(), haze: 1.0 };
        paint::sky_into(r[0].row(), &Light::of(&when), r[3].num_or(0.0) as usize, r[4].num_or(0.0) as usize)
    });
    let got: Vec<f64> = got.collect();
    let want: Vec<f64> = rows.iter().flat_map(|r| r.list()[5].row::<3>()).collect();
    b.begin("sky");
    b.rows("small functions", 3, (1e-8, apart), &got, &want, &|i| rows[i].write(), &mut |_| false);
    b.end();
    let stars = json.at("stars");
    let (w, night) = (stars.n("w") as usize, Light::of(&moment(stars)));
    let got: Vec<f64> = (0..w * stars.n("h") as usize).flat_map(|i| paint::sky_into(stars.at("dir").row(), &night, i % w, i / w)).collect();
    let want: Vec<f64> = stars.at("of").list().iter().flat_map(|c| c.row::<3>()).collect();
    b.begin("stars");
    b.rows("small functions", 3, (1e-8, apart), &got, &want, &|i| format!("({}, {})", i % w, i / w), &mut |_| false);
    b.end();

    for (n, f) in json.at("falling").list().iter().enumerate() {
        let mut got = Vec::new();
        let fall = paint::falling(f.n("W"), f.n("H"), &moment(f), f.at("winter").truthy(), f.n("clock"), f.n("wind"));
        let mut want: Vec<f64> = f.at("said").list().iter().filter_map(Val::num).collect();
        if let Some(fall) = &fall {
            for s in &fall.streaks {
                match s {
                    Streak::Flake { at, size } => got.extend([at[0], at[1], *size]),
                    Streak::Drop { from, to } => got.extend([from[0], from[1], to[0], to[1]]),
                }
            }
            got.extend(fall.colour);
            got.push(fall.much);
            want.extend(f.at("colour").row::<3>());
            want.push(f.n("much"));
        }
        // no rain: one number that says so on both sides
        got.push(f64::from(u8::from(fall.is_some())));
        want.push(f64::from(u8::from(!f.at("colour").is_null())));
        b.begin(&format!("falling {n}"));
        b.rows("rain and snow", 1, (1e-6, apart), &got, &want, &|i| format!("number {i}"), &mut |_| false);
        b.end();
    }
    Ok(())
}

/// How long the painter takes for the yard, 320 by 200 with 2 samples; the least of some runs.
fn times(world: &Arc<World>) {
    let who = Val::parse(r#"{"stand":[-0.4,1.1],"turn":35,"scale":1}"#).map(|m| movers(&m));
    let Ok(who) = who else { return };
    let eye = Camera { eye: Some([1.2, 1.5, 2.6]), at: [-1.5, 1.2, -2.0], fov: 62.0, ..Camera::default() };
    let above = Camera { at: [0.5, 0.6, 0.0], yaw: 25.0, span: 9.0, ..Camera::default() };
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
    for (name, camera, hour, blur) in [("from above by day", &above, 14.0, 0.3), ("from above by night", &above, 21.0, 0.3), ("from above by day, soft shadows", &above, 14.0, 1.2), ("in a room by night", &eye, 21.0, 0.3)] {
        let mut v = View::new(320, 200);
        let style = Style { blur, ..Style::plain() };
        v.styled(&Styles { still: style.clone(), live: style, ..Styles::default() }, false);
        v.set_world(Arc::clone(world), &Moment { hour, ..Moment::default() }, &Show { inside: camera.eye.is_some(), ..Show::default() });
        v.look(camera).draw(None);
        let (mut still, mut live) = (f64::MAX, f64::MAX);
        for _ in 0..10 {
            let t = Instant::now();
            std::hint::black_box(painted(&v.still, &v.sight, &[whole(&v.still)]));
            still = still.min(ms(t));
        }
        for _ in 0..10 {
            let t = Instant::now();
            v.draw_live(Some(Arc::clone(&who)), 0.0);
            live = live.min(ms(t));
        }
        let bodies = v.live.mask.iter().filter(|&&m| m & BODY != 0).count();
        println!("time {name}: the still layer {still:.1} ms ({:.2} us a point); who moves {live:.1} ms with maps and shadows ({bodies} points of bodies)", still * 1000.0 / 64000.0);
    }
}

fn run(scene: &Path, own: Option<&Path>, names: &[String]) -> Result<Bench, String> {
    let (mut b, world) = (Bench::default(), Arc::new(yard::world()));
    let wanted = |n: &str| names.is_empty() || names.iter().any(|m| m == n);
    let dir = scene.join("scene");
    let mut maps = Maps { dir: dir.clone(), read: BTreeMap::new() };
    for name in read_json(&dir.join("index.json"))?.list().iter().filter_map(Val::text).filter(|n| wanted(n)) {
        b.begin(name);
        let (json, bin) = (read_json(&dir.join(format!("{name}.json")))?, Bin::read(&dir.join(format!("{name}.bin")))?);
        scene_case(&mut b, &json, &bin, &mut maps, &world)?;
        b.end();
    }
    if let Some(own) = own {
        let dir = own.join("paint");
        let bin = Bin::read(&dir.join("looks.bin"))?;
        for c in read_json(&dir.join("looks.json"))?.list().iter().filter(|c| wanted(c.s("name"))) {
            b.begin(c.s("name"));
            look_case(&mut b, c, &bin, &world);
            b.end();
        }
        if names.is_empty() {
            small(&mut b, &dir)?;
        }
    }
    for (name, k) in &b.kinds {
        let state = if k.differ == 0 { "equal".to_string() } else { format!("{} DIFFER", k.differ) };
        println!("{name:30} {:4} pictures {state}; {} of {} points differ, {} at a threshold, the rest {:.1e} apart at most", k.pictures, k.off, k.points, k.threshold, k.worst);
    }
    times(&world);
    Ok(b)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(scene) = args.first() else {
        eprintln!("usage: compare_paint SCENE [PAINT] [case ...]   (the folders fixtures-scene.mjs and fixtures-paint.mjs wrote)");
        std::process::exit(2);
    };
    match run(Path::new(scene), args.get(1).map(Path::new), args.get(2..).unwrap_or(&[])) {
        Ok(b) => {
            println!("compare paint: {} cases, {} differ", b.cases, b.differ);
            std::process::exit(i32::from(b.differ > 0 || b.cases == 0));
        }
        Err(e) => {
            eprintln!("cannot be compared: {e}");
            std::process::exit(1);
        }
    }
}
