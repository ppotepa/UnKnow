//! What draws the street on the painter's thread: the world of solids round the watcher, its light, and one piece of
//! the picture after another; and the light that falls on those who walk there.

use super::build::{build, Ask, Built, Cache};
use super::glass::Shine;
use super::piece::{Key, Piece};
use super::reach::Reach;
use super::view::{each, holds, wider, Id, Ids, Measure, Points};
use crate::plan::Town;
use crate::{Lying, Part};
use solid::view::seen_in;
use solid::{Cutting, Held, Light, Palette, PaletteUse, Show, Sight, Styles, View, Window};
use std::collections::{BTreeSet, VecDeque};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

/// The world is built for so many pieces at the most: what is held for them all is small, and a change of one of them is
/// shown soon.
const TOGETHER: i32 = 30;
/// Points to a metre of the map of the sun for those who move, and along each side of the maps of their lamps.
const SOFT: f64 = 20.0;
const SMALL: usize = 128;
/// Lamps weaker than this throw no shadows: those behind windows.
const LEAST: f64 = 2.0;
/// The colours of a light are taken from a picture of the whole part so many times smaller.
const SMALLER: i64 = 4;
/// So many palettes are kept.
const PALETTES: usize = 8;

/// What the street wants drawn: the first of its jobs first.
pub struct Wish {
    pub town: Arc<Town>,
    /// So many answers had come when it was written.
    pub got: u64,
    pub measure: Measure,
    pub styles: Arc<Styles>,
    pub threads: usize,
    pub key: Key,
    pub version: u64,
    pub things: Arc<Vec<Lying>>,
    pub moved: Arc<BTreeSet<Part>>,
    /// The make of the trees of a wood.
    pub detail: f64,
    pub jobs: Vec<Job>,
}
/// One thing to draw.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Job {
    Piece(Id),
    /// What is under the leaves of a piece.
    Bare(Id),
    /// The light that falls on what moves among these pieces.
    Light(Ids),
}
/// What a job is known by.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Name {
    Piece(Id, Key, u64),
    Bare(Id, Key, u64),
    Light(Ids, Key, u64),
}
impl Wish {
    fn name(&self, job: &Job) -> Name {
        match job {
            Job::Piece(id) => Name::Piece(*id, self.key, self.version),
            Job::Bare(id) => Name::Bare(*id, self.key, self.version),
            Job::Light(ids) => Name::Light(*ids, self.key, self.version),
        }
    }
}
/// What was drawn.
pub enum Answer {
    Piece(Arc<Piece>),
    /// The picture of a piece without its leaves, opaque where they hide something.
    Bare(Bare),
    Light(Box<Shine>),
}
/// What is under the leaves of a piece.
pub struct Bare {
    pub id: Id,
    pub key: Key,
    pub version: u64,
    pub under: Arc<Vec<[u8; 4]>>,
}
/// How long the steps took, in milliseconds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Steps {
    pub build: f64,
    pub maps: f64,
    /// The last piece.
    pub piece: f64,
    /// All pieces since the last world or light.
    pub still: f64,
    /// The light for what moves.
    pub light: f64,
    pub triangles: usize,
    /// About how many bytes the world takes and its maps.
    pub bytes: usize,
}

/// The largest rectangle round a piece that is found by growing it by whole rows and columns of wanted pieces, as long
/// as `may` says yes.
fn together(id: Id, wanted: &[Id], may: impl Fn(Ids) -> bool) -> Ids {
    let mut ids = [id[0], id[1], id[0], id[1]];
    loop {
        let [x0, y0, x1, y1] = ids;
        let sides = [([x0 - 1, y0, x1, y1], [x0 - 1, y0, x0 - 1, y1]), ([x0, y0, x1 + 1, y1], [x1 + 1, y0, x1 + 1, y1]), ([x0, y0 - 1, x1, y1], [x0, y0 - 1, x1, y0 - 1]), ([x0, y0, x1, y1 + 1], [x0, y1 + 1, x1, y1 + 1])];
        match sides.into_iter().find(|(whole, new)| each(*new).all(|id| wanted.contains(&id)) && may(*whole)) {
            Some((whole, _)) => ids = whole,
            None => return ids,
        }
    }
}

/// A world with its light, ready to be drawn window by window.
pub struct Lab {
    pub view: View,
    part: Option<Built>,
    reach: Option<Reach>,
    points: Points,
    key: Option<Key>,
    version: u64,
}
impl Default for Lab {
    fn default() -> Lab {
        Lab { view: View::new(0, 0), part: None, reach: None, points: [0; 4], key: None, version: 0 }
    }
}
impl Lab {
    /// Whether its world shows these points as they are now.
    pub fn serves(&self, points: &Points, key: &Key, version: u64) -> bool {
        self.part.is_some() && holds(&self.points, points) && self.key == Some(*key) && self.version == version
    }
    /// Builds the world for these points.
    pub fn build(&mut self, m: &Measure, points: Points, key: &Key, version: u64, ask: &Ask, cache: &mut Cache) {
        // the world before goes first, so that there are never two
        self.part = None;
        let light = Light::of(&key.light());
        let mut reach = Reach::of(m.ground(wider(points, m.edge)), &[light.dir], light.night > 0.02);
        self.part = Some(build(ask, cache, &mut reach));
        (self.reach, self.points, self.key, self.version) = (Some(reach), points, Some(*key), version);
    }
    /// Makes the maps of a light, unless they are there. `palette`: the colours of the next windows.
    pub fn light(&mut self, m: &Measure, key: &Key, palette: Option<Palette>) {
        let (Some(part), Some(reach)) = (&self.part, &self.reach) else { return };
        let held = Held { at: [0.0; 3], metre: (2.0 * m.metre()).clamp(36.0, 64.0), lo: reach.lit.lo, hi: reach.lit.hi, least: LEAST, lamps: None, palette };
        self.view.hold(held).set_world(part.world.clone(), &key.light(), &Show { most: usize::MAX, ..Show::default() });
    }
    /// Draws the still picture of these points.
    pub fn draw(&mut self, m: &Measure, points: Points, styles: &Styles) {
        self.view.draw_window(&m.window(wider(points, m.edge)), m.full(), &styles.still);
    }
    /// Cuts a piece out of the picture of these points, with the number of the lump that each point shows.
    pub fn cut(&self, m: &Measure, points: Points, id: Id) -> (Cutting, Vec<i32>) {
        self.view.cut_out(area(m, points, id))
    }
    /// The light that falls on what moves: soft maps of what throws shadows, the ground left out.
    fn shine(mut self, m: &Measure, threads: usize, palette: Option<Palette>) -> Option<Shine> {
        let (Some(part), Some(reach), Some(key)) = (self.part.take(), &self.reach, self.key) else { return None };
        let held = Held { at: [0.0; 3], metre: SOFT.min(2.0 * m.metre()), lo: reach.lit.lo, hi: reach.lit.hi, least: LEAST, lamps: Some(SMALL), palette: None };
        self.view.threads(threads).hold(held).set_world(part.world, &key.light(), &Show { most: usize::MAX, ..Show::default() });
        let sight = Sight { world: Arc::default(), ..self.view.sight };
        Some(Shine { sight, palette, key, version: self.version, points: self.points })
    }
    /// The colours of this light, out of a small picture of the whole part.
    pub fn palette(&mut self, m: &Measure, styles: &Styles, threads: usize) -> Option<Palette> {
        let choice = &styles.palettes[0];
        if choice.from != PaletteUse::Scene {
            return Palette::made(threads, choice, &Default::default());
        }
        let [x0, y0, x1, y1] = self.points.map(|v| v.div_euclid(SMALLER));
        let mut lens = m.lens();
        lens.s /= SMALLER as f64;
        let small = Window { first: [x0, y0], cols: (x1 - x0) as usize, rows: (y1 - y0) as usize, point: 1, fine: 1, lens };
        self.view.draw_window(&small, [small.cols, small.rows], &styles.still);
        Palette::made(threads, choice, &seen_in(&mut [&mut self.view.still], None))
    }
    /// What it was built of.
    pub fn built(&self) -> Option<&Built> {
        self.part.as_ref()
    }
    fn bytes(&self) -> usize {
        let maps: usize = self.view.maps().iter().map(|m| m.1).sum();
        self.part.as_ref().map_or(0, |b| b.world.bytes()) + self.view.bytes() + maps
    }
}
/// Where a piece lies in the picture of these points.
fn area(m: &Measure, points: Points, id: Id) -> solid::Area {
    let of = m.points([id[0], id[1], id[0], id[1]]);
    let at = |v: i64, first: i64| (v - first + m.edge) as usize;
    [at(of[0], points[0]), at(of[1], points[1]), at(of[2], points[0]), at(of[3], points[1])]
}

/// Draws the street.
pub struct Maker {
    cache: Cache,
    lab: Lab,
    palettes: VecDeque<(Key, Option<Palette>)>,
    /// What was sent and not yet seen by the wish at work, with its number.
    sent: VecDeque<(u64, Name)>,
    count: u64,
    answers: Sender<Answer>,
    steps: Arc<Mutex<Steps>>,
}
impl Maker {
    pub fn new(answers: Sender<Answer>, steps: Arc<Mutex<Steps>>) -> Maker {
        Maker { cache: Cache::default(), lab: Lab::default(), palettes: VecDeque::new(), sent: VecDeque::new(), count: 0, answers, steps }
    }
    fn note(&self, f: impl FnOnce(&mut Steps)) {
        f(&mut self.steps.lock().unwrap_or_else(PoisonError::into_inner));
    }
    /// Sends what was drawn. Nobody listens any more when the setting is being dropped.
    fn send(&mut self, name: Name, answer: Answer) -> bool {
        self.count += 1;
        self.sent.push_back((self.count, name));
        self.answers.send(answer).is_ok()
    }
    /// The world that a wish asks for, with its ground or without.
    fn ask(wish: &Wish, ground: bool) -> Ask<'_> {
        Ask { town: &wish.town, things: &wish.things, moved: &wish.moved, season: wish.key.season, detail: wish.detail, hour: wish.key.hour(), ground, threads: wish.threads }
    }
    /// Does the next thing of a wish; false when all of it is done.
    pub fn step(&mut self, wish: &Wish) -> bool {
        self.sent.retain(|s| s.0 > wish.got);
        let open: Vec<&Job> = wish.jobs.iter().filter(|job| !self.sent.iter().any(|s| s.1 == wish.name(job))).collect();
        let Some(job) = open.first() else { return false };
        let (m, from) = (&wish.measure, Instant::now());
        self.lab.view.threads(wish.threads);
        let id = match job {
            Job::Piece(id) | Job::Bare(id) => *id,
            Job::Light(ids) => return self.shine(wish, *ids),
        };
        // the pieces beside it that are wanted too are drawn with it: one large window takes less than its parts
        let mut pieces: Vec<Id> = open.iter().filter_map(|j| if let Job::Piece(id) = j { Some(*id) } else { None }).collect();
        if !self.lab.serves(&m.points([id[0], id[1], id[0], id[1]]), &wish.key, wish.version) {
            pieces.extend(open.iter().filter_map(|j| if let Job::Bare(id) = j { Some(*id) } else { None }));
            let ids = together(id, &pieces, |[x0, y0, x1, y1]| (x1 + 1 - x0) * (y1 + 1 - y0) <= TOGETHER);
            self.lab.build(m, m.points(ids), &wish.key, wish.version, &Maker::ask(wish, true), &mut self.cache);
            let (triangles, bytes) = (self.lab.built().map_or(0, |b| b.world.nt()), self.lab.bytes());
            self.note(|s| *s = Steps { build: ms(from), triangles, bytes, still: 0.0, ..*s });
            return true;
        }
        self.light(wish);
        if ms(from) > 1.0 {
            let bytes = self.lab.bytes();
            self.note(|s| (s.maps, s.still, s.bytes) = (ms(from), 0.0, bytes));
        }
        let from = Instant::now();
        if let Job::Bare(_) = job {
            return self.bare(wish, id);
        }
        let ids = together(id, &pieces, |ids| self.lab.serves(&m.points(ids), &wish.key, wish.version));
        self.lab.draw(m, m.points(ids), &wish.styles);
        let mut heard = true;
        for id in each(ids) {
            let cut = self.lab.cut(m, m.points(ids), id);
            let Some(built) = self.lab.built() else { return false };
            let piece = Piece::of(id, wish.key, wish.version, cut, m.ground(m.points([id[0], id[1], id[0], id[1]])), built);
            heard &= self.send(Name::Piece(id, wish.key, wish.version), Answer::Piece(Arc::new(piece)));
        }
        let bytes = self.lab.bytes();
        self.note(|s| (s.piece, s.still, s.bytes) = (ms(from), s.still + ms(from), bytes));
        heard
    }
    /// The maps of the light of a wish and its palette.
    fn light(&mut self, wish: &Wish) {
        let m = &wish.measure;
        let palette = self.palettes.iter().find(|p| p.0 == wish.key).map(|p| p.1.clone());
        self.lab.light(m, &wish.key, palette.clone().flatten());
        if palette.is_none() {
            let made = self.lab.palette(m, &wish.styles, wish.threads);
            if self.palettes.len() >= PALETTES {
                self.palettes.pop_front();
            }
            self.palettes.push_back((wish.key, made.clone()));
            self.lab.light(m, &wish.key, made);
        }
    }
    /// Draws a piece once more without its leaves.
    fn bare(&mut self, wish: &Wish, id: Id) -> bool {
        let (m, points) = (&wish.measure, wish.measure.points([id[0], id[1], id[0], id[1]]));
        self.lab.draw(m, points, &wish.styles);
        let whole = self.lab.cut(m, points, id).0;
        self.lab.view.bare = true;
        self.lab.draw(m, points, &wish.styles);
        self.lab.view.bare = false;
        let under = Arc::new(self.lab.view.cut_bare(area(m, points, id), &whole));
        self.send(Name::Bare(id, wish.key, wish.version), Answer::Bare(Bare { id, key: wish.key, version: wish.version, under }))
    }
    /// Makes the light that falls on what moves among these pieces.
    fn shine(&mut self, wish: &Wish, ids: Ids) -> bool {
        let from = Instant::now();
        let mut lab = Lab::default();
        lab.build(&wish.measure, wish.measure.points(ids), &wish.key, wish.version, &Maker::ask(wish, false), &mut self.cache);
        let palette = self.palettes.iter().find(|p| p.0 == wish.key).and_then(|p| p.1.clone());
        let Some(shine) = lab.shine(&wish.measure, wish.threads, palette) else { return false };
        self.note(|s| s.light = ms(from));
        self.send(Name::Light(ids, wish.key, wish.version), Answer::Light(Box::new(shine)))
    }
}
fn ms(from: Instant) -> f64 {
    from.elapsed().as_secs_f64() * 1000.0
}
