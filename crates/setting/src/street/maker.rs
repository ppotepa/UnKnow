//! What draws the street on the painter's thread: the world of solids round the watcher, its light, and one piece of
//! the picture after another; and the light that falls on those who walk there.

use super::build::{build, Ask, Built, Cache};
use super::glass::Shine;
use super::piece::{Key, Piece};
use super::reach::{Ground, Reach};
use super::Street;
use super::view::{each, holds, wider, Id, Ids, Measure, Points};
use crate::plan::Town;
use crate::{Lying, Part};
use world::lamps::{lamp_lit, LampKind};
use solid::view::seen_in;
use solid::{Cutting, Held, Light, Palette, PaletteUse, Show, Sight, Styles, View, Window};
use std::collections::{BTreeSet, VecDeque};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

/// The world is built for so many pieces at the most: what is held for them all is small, and a change of one of them is
/// shown soon.
const TOGETHER: i32 = 30;
/// So many pieces at the most are drawn in one step, between two looks for a newer wish.
const STEP: i32 = 6;
/// A world is built to serve so many quarters of an hour from the one it was built for: the sun moves over them.
const QUARTERS: i64 = 4;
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
    /// The map that the colours are kept for (`Street::turn`).
    pub painted: Arc<Town>,
    /// So many answers had come when it was written.
    pub got: u64,
    pub measure: Measure,
    /// The view turns round this place, in metres: one world is built for all turns, and all pieces are drawn together.
    pub round: Option<[f64; 2]>,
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
type Name = (Job, Measure, Key, u64);
impl Wish {
    fn name(&self, job: &Job) -> Name {
        (*job, self.measure, self.key, self.version)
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
    pub measure: Measure,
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

/// Which lamps of the map burn at a quarter of an hour: the lanterns, and the others. A lamp that is lit is another solid.
fn lamps_at(quarter: i64) -> [bool; 2] {
    let minute = (quarter.rem_euclid(96) * 15) as u32;
    [LampKind::Lantern, LampKind::Post].map(|kind| lamp_lit(kind, minute, true))
}

/// A world with its light, ready to be drawn window by window.
pub struct Lab {
    pub view: View,
    part: Option<Built>,
    reach: Option<Reach>,
    points: Points,
    measure: Option<Measure>,
    /// The light it was built for.
    key: Option<Key>,
    version: u64,
    /// So many quarters from that of `key` it serves.
    quarters: i64,
}
impl Default for Lab {
    fn default() -> Lab {
        Lab { view: View::new(0, 0), part: None, reach: None, points: [0; 4], measure: None, key: None, version: 0, quarters: 0 }
    }
}
impl Lab {
    /// Whether its world holds these points as they are now, in whatever light: the light is given apart (`light`).
    pub fn serves(&self, m: &Measure, points: &Points, key: &Key, version: u64) -> bool {
        let lit = |built: Key| built.season == key.season && (key.quarter - built.quarter).rem_euclid(96) < self.quarters && lamps_at(built.quarter) == lamps_at(key.quarter);
        let there = if self.measure == Some(*m) { holds(&self.points, points) } else { self.reach.as_ref().is_some_and(|r| r.round && r.ground.holds(&m.ground(wider(*points, m.edge)))) };
        self.part.is_some() && there && self.key.is_some_and(lit) && self.version == version
    }
    /// Builds the world for these points.
    pub fn build(&mut self, m: &Measure, points: Points, key: &Key, version: u64, ask: &Ask, cache: &mut Cache) {
        self.build_for(m, points, None, key, version, QUARTERS, ask, cache);
    }
    /// Builds the world for every turn of the view round a place, in metres.
    pub fn build_round(&mut self, m: &Measure, points: Points, at: [f64; 2], key: &Key, version: u64, ask: &Ask, cache: &mut Cache) {
        let (m, by) = (m.turned(0.0), Street::round_of(m));
        let ground = Ground { rect: [at[0] - by, at[1] - by, at[0] + by, at[1] + by], way: m.way() };
        self.build_for(&m, points, Some(ground), key, version, QUARTERS, ask, cache);
        self.measure = None;
    }
    /// The same for so many quarters from that of `key`, as far as the same lamps burn in them.
    #[allow(clippy::too_many_arguments)]
    fn build_for(&mut self, m: &Measure, points: Points, round: Option<Ground>, key: &Key, version: u64, quarters: i64, ask: &Ask, cache: &mut Cache) {
        // the world before goes first, so that there are never two
        self.part = None;
        let served = (0..quarters).map(|n| Key { quarter: (key.quarter + n).rem_euclid(96), ..*key }).filter(|k| lamps_at(k.quarter) == lamps_at(key.quarter));
        let lights: Vec<Light> = served.map(|k| Light::of(&k.light())).collect();
        let suns: Vec<_> = lights.iter().map(|l| l.dir).collect();
        let mut reach = Reach::of(round.unwrap_or_else(|| m.ground(wider(points, m.edge))), round.is_some(), &suns, lights.iter().any(|l| l.night > 0.02));
        self.part = Some(build(ask, cache, &mut reach));
        (self.reach, self.points, self.measure, self.key, self.version, self.quarters) = (Some(reach), points, Some(*m), Some(*key), version, quarters);
    }
    /// Makes the maps of a light, unless they are there. `palette`: the colours of the next windows.
    pub fn light(&mut self, m: &Measure, key: &Key, palette: Option<Palette>) {
        let (Some(part), Some(reach)) = (&self.part, &self.reach) else { return };
        let held = Held { at: [0.0; 3], metre: m.sun, lo: reach.lit().lo, hi: reach.lit().hi, least: LEAST, lamps: None, palette };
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
        let held = Held { at: [0.0; 3], metre: SOFT.min(2.0 * m.metre()), lo: reach.lit().lo, hi: reach.lit().hi, least: LEAST, lamps: Some(SMALL), palette: None };
        self.view.threads(threads).hold(held).set_world(part.world, &key.light(), &Show { most: usize::MAX, ..Show::default() });
        let sight = Sight { world: Arc::default(), ..self.view.sight };
        Some(Shine { sight, palette, key, version: self.version, measure: *m, points: self.points })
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
    /// The other world: that for all turns of the view while `lab` is an ordinary one, and the other way round. So the
    /// view turns again without a wait.
    other: Lab,
    round: bool,
    /// The colours of each light, on the map and with the make of the trees that they were taken from.
    palettes: VecDeque<(Key, Arc<Town>, f64, Option<Palette>)>,
    /// What was sent and not yet seen by the wish at work, with its number.
    sent: VecDeque<(u64, Name)>,
    count: u64,
    answers: Sender<Answer>,
    steps: Arc<Mutex<Steps>>,
}
impl Maker {
    pub fn new(answers: Sender<Answer>, steps: Arc<Mutex<Steps>>) -> Maker {
        Maker { cache: Cache::default(), lab: Lab::default(), other: Lab::default(), round: false, palettes: VecDeque::new(), sent: VecDeque::new(), count: 0, answers, steps }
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
        if self.round != wish.round.is_some() {
            std::mem::swap(&mut self.lab, &mut self.other);
            self.round = !self.round;
        }
        self.lab.view.threads(wish.threads);
        let id = match job {
            Job::Piece(id) | Job::Bare(id) => *id,
            Job::Light(ids) => return self.shine(wish, *ids),
        };
        // the pieces beside it that are wanted too are drawn with it: one large window takes less than its parts
        let mut pieces: Vec<Id> = open.iter().filter_map(|j| if let Job::Piece(id) = j { Some(*id) } else { None }).collect();
        if !self.lab.serves(m, &m.points([id[0], id[1], id[0], id[1]]), &wish.key, wish.version) {
            pieces.extend(open.iter().filter_map(|j| if let Job::Bare(id) = j { Some(*id) } else { None }));
            let ids = together(id, &pieces, |[x0, y0, x1, y1]| (x1 + 1 - x0) * (y1 + 1 - y0) <= TOGETHER);
            let ask = Maker::ask(wish, true);
            match wish.round {
                Some(at) => self.lab.build_round(m, m.points(ids), at, &wish.key, wish.version, &ask, &mut self.cache),
                None => self.lab.build(m, m.points(ids), &wish.key, wish.version, &ask, &mut self.cache),
            }
            let (triangles, bytes) = (self.lab.built().map_or(0, |b| b.world.nt()), self.lab.bytes() + self.other.bytes());
            self.note(|s| *s = Steps { build: ms(from), triangles, bytes, still: 0.0, ..*s });
            return true;
        }
        self.light(wish);
        if ms(from) > 1.0 {
            let bytes = self.lab.bytes() + self.other.bytes();
            self.note(|s| (s.maps, s.still, s.bytes) = (ms(from), 0.0, bytes));
        }
        let from = Instant::now();
        if let Job::Bare(_) = job {
            return self.bare(wish, id);
        }
        let ids = together(id, &pieces, |ids @ [x0, y0, x1, y1]| (wish.round.is_some() || (x1 + 1 - x0) * (y1 + 1 - y0) <= STEP) && self.lab.serves(m, &m.points(ids), &wish.key, wish.version));
        self.lab.draw(m, m.points(ids), &wish.styles);
        let mut heard = true;
        for id in each(ids) {
            let cut = self.lab.cut(m, m.points(ids), id);
            let Some(built) = self.lab.built() else { return false };
            let piece = Piece::of(id, *m, wish.key, wish.version, cut, built);
            heard &= self.send(wish.name(&Job::Piece(id)), Answer::Piece(Arc::new(piece)));
        }
        let bytes = self.lab.bytes() + self.other.bytes();
        self.note(|s| (s.piece, s.still, s.bytes) = (ms(from), s.still + ms(from), bytes));
        heard
    }
    /// The palette kept for this light on this map with trees of this make.
    fn palette_of(&self, key: &Key, town: &Arc<Town>, detail: f64) -> Option<Option<Palette>> {
        self.palettes.iter().find(|p| p.0 == *key && Arc::ptr_eq(&p.1, town) && p.2 == detail).map(|p| p.3.clone())
    }
    /// The maps of the light of a wish and its palette.
    fn light(&mut self, wish: &Wish) {
        let m = &wish.measure;
        let palette = self.palette_of(&wish.key, &wish.painted, wish.detail);
        self.lab.light(m, &wish.key, palette.clone().flatten());
        if palette.is_none() {
            let made = self.lab.palette(m, &wish.styles, wish.threads);
            if self.palettes.len() >= PALETTES {
                self.palettes.pop_front();
            }
            self.palettes.push_back((wish.key, wish.painted.clone(), wish.detail, made.clone()));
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
        self.send(wish.name(&Job::Bare(id)), Answer::Bare(Bare { id, measure: *m, key: wish.key, version: wish.version, under }))
    }
    /// Makes the light that falls on what moves among these pieces.
    fn shine(&mut self, wish: &Wish, ids: Ids) -> bool {
        let from = Instant::now();
        let mut lab = Lab::default();
        lab.build_for(&wish.measure, wish.measure.points(ids), None, &wish.key, wish.version, 1, &Maker::ask(wish, false), &mut self.cache);
        let palette = self.palette_of(&wish.key, &wish.painted, wish.detail).flatten();
        let Some(shine) = lab.shine(&wish.measure, wish.threads, palette) else { return false };
        self.note(|s| s.light = ms(from));
        self.send(wish.name(&Job::Light(ids)), Answer::Light(Box::new(shine)))
    }
}
fn ms(from: Instant) -> f64 {
    from.elapsed().as_secs_f64() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_palette_is_not_kept_for_another_map_or_make_of_the_trees() {
        let town = || Arc::new(Town::of(&genesis::generate(&world::Params { seed: 1, size: 48, ..world::Params::default() })));
        let (first, second) = (town(), town());
        let key = Key { quarter: 48, weather: solid::Weather::Clear, season: crate::Season::Summer };
        let mut maker = Maker::new(std::sync::mpsc::channel().0, Default::default());
        maker.palettes.push_back((key, first.clone(), 0.3, None));
        assert!(maker.palette_of(&key, &first, 0.3).is_some());
        assert!(maker.palette_of(&key, &second, 0.3).is_none());
        assert!(maker.palette_of(&key, &first, 1.0).is_none());
    }
}
