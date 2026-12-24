//! What draws the street on the painter's thread: the world of solids round the watcher, its light, and one piece of
//! the picture after another; and the canvas they are laid on.

use super::build::{build, Ask, Built, Cache};
use super::piece::{Canvas, Ground, Key, Piece};
use super::reach::Reach;
use super::view::{each, holds, wider, Id, Ids, Measure, Points};
use crate::plan::Town;
use crate::worker::Spares;
use crate::{Lying, Part};
use solid::view::seen_in;
use solid::{Cutting, Held, Light, Palette, PaletteUse, Show, Styles, View, Window};
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::ops::Range;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

/// One world serves so many quarters of an hour, unless the lamps change: the sun does not go far meanwhile.
const QUARTERS: i64 = 4;
/// The quarters of a day at which lamps are lit or put out (`world::lamps`).
const LAMPS: [i64; 3] = [6 * 4, 17 * 4, 19 * 4];
/// Lamps weaker than this throw no shadows: those behind windows.
const LEAST: f64 = 2.0;
/// The colours of a light are taken from a picture of the whole part so many times smaller.
const SMALLER: i64 = 4;
/// So many palettes are kept.
const PALETTES: usize = 8;

/// What the street wants drawn: the first of its jobs first.
pub struct Wish {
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
    /// The pieces that will be wanted next: one world is built for all of them.
    pub round: Ids,
    pub jobs: Vec<Job>,
}
/// One thing to draw.
pub enum Job {
    Piece(Id),
    /// A canvas for these points with these pieces on it, and those drawn since.
    Canvas(Points, HashMap<Id, Arc<Piece>>),
}
/// What a job is known by.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Name {
    Piece(Id, Key, u64),
    Canvas(Points, Key, u64),
}
impl Wish {
    fn name(&self, job: &Job) -> Name {
        match job {
            Job::Piece(id) => Name::Piece(*id, self.key, self.version),
            Job::Canvas(points, _) => Name::Canvas(*points, self.key, self.version),
        }
    }
}
/// What was drawn.
pub enum Answer {
    Piece(Arc<Piece>),
    Canvas(Box<Canvas>),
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
    pub canvas: f64,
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
    season: crate::Season,
    version: u64,
    quarters: Range<i64>,
}
impl Default for Lab {
    fn default() -> Lab {
        Lab { view: View::new(0, 0), part: None, reach: None, points: [0; 4], season: Default::default(), version: 0, quarters: 0..0 }
    }
}
/// The quarters round one that a world can serve.
fn quarters(at: i64) -> Range<i64> {
    let border = LAMPS.into_iter().filter(|b| *b > at).min().unwrap_or(24 * 4);
    at..(at + QUARTERS).min(border.max(at + 1))
}
impl Lab {
    /// Whether its world shows these points as they are now.
    pub fn serves(&self, points: &Points, key: &Key, version: u64) -> bool {
        self.part.is_some() && holds(&self.points, points) && self.season == key.season && self.version == version && self.quarters.contains(&key.quarter)
    }
    /// Builds the world for these points.
    pub fn build(&mut self, m: &Measure, points: Points, key: &Key, version: u64, ask: &Ask, cache: &mut Cache) {
        self.quarters = quarters(key.quarter);
        let lights: Vec<Light> = self.quarters.clone().map(|quarter| Light::of(&Key { quarter, ..*key }.light())).collect();
        let suns: Vec<_> = lights.iter().map(|l| l.dir).collect();
        let mut reach = Reach::of(m.ground(wider(points, m.edge)), &suns, lights.iter().any(|l| l.night > 0.02));
        self.part = Some(build(ask, cache, &mut reach));
        (self.reach, self.points, self.season, self.version) = (Some(reach), points, key.season, version);
    }
    /// Makes the maps of a light, unless they are there. `palette`: the colours of the next windows.
    pub fn light(&mut self, m: &Measure, key: &Key, palette: Option<Palette>) {
        let (Some(part), Some(reach)) = (&self.part, &self.reach) else { return };
        let held = Held { at: [0.0; 3], metre: (2.0 * m.metre()).clamp(36.0, 64.0), lo: reach.lit.lo, hi: reach.lit.hi, least: LEAST, palette };
        self.view.hold(held).set_world(part.world.clone(), &key.light(), &Show { most: usize::MAX, ..Show::default() });
    }
    /// Draws the still picture of these points.
    pub fn draw(&mut self, m: &Measure, points: Points, styles: &Styles) {
        self.view.draw_window(&m.window(wider(points, m.edge)), m.full(), &styles.still);
    }
    /// Cuts a piece out of the picture of these points.
    pub fn cut(&self, m: &Measure, points: Points, id: Id) -> Cutting {
        let of = m.points([id[0], id[1], id[0], id[1]]);
        let at = |v: i64, first: i64| (v - first + m.edge) as usize;
        self.view.cut_out([at(of[0], points[0]), at(of[1], points[1]), at(of[2], points[0]), at(of[3], points[1])])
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
        let world = self.part.as_ref().map_or(0, |b| b.world.v.len() * 4 + b.world.nt() * 16 + b.world.mats.len() * 100);
        world + self.view.bytes().iter().sum::<usize>()
    }
}

/// Draws the street.
pub struct Maker {
    town: Arc<Town>,
    cache: Cache,
    lab: Lab,
    palettes: VecDeque<(Key, Option<Palette>)>,
    /// What was sent and not yet seen by the wish at work, with its number.
    sent: VecDeque<(u64, Name)>,
    count: u64,
    /// Pieces the next canvas may need that the wish does not know of yet.
    fresh: VecDeque<(u64, Arc<Piece>)>,
    answers: Sender<Answer>,
    spares: Spares,
    steps: Arc<Mutex<Steps>>,
}
impl Maker {
    pub fn new(town: Arc<Town>, answers: Sender<Answer>, spares: Spares, steps: Arc<Mutex<Steps>>) -> Maker {
        Maker { town, cache: Cache::default(), lab: Lab::default(), palettes: VecDeque::new(), sent: VecDeque::new(), count: 0, fresh: VecDeque::new(), answers, spares, steps }
    }
    fn note(&self, f: impl FnOnce(&mut Steps)) {
        f(&mut self.steps.lock().unwrap_or_else(PoisonError::into_inner));
    }
    /// Does the next thing of a wish; false when all of it is done.
    pub fn step(&mut self, wish: &Wish) -> bool {
        self.sent.retain(|s| s.0 > wish.got);
        self.fresh.retain(|s| s.0 > wish.got);
        self.spares.trim();
        let open = |job: &&Job| {
            let name = wish.name(job);
            !self.sent.iter().any(|s| s.1 == name)
        };
        let Some(job) = wish.jobs.iter().find(open) else { return false };
        let (m, name) = (&wish.measure, wish.name(job));
        let points = match job {
            Job::Piece(id) => m.points([id[0], id[1], id[0], id[1]]),
            Job::Canvas(points, _) => *points,
        };
        let from = Instant::now();
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
        self.lab.view.threads(wish.threads);
        if !self.lab.serves(&points, &wish.key, wish.version) {
            let ask = Ask { town: &self.town, things: &wish.things, moved: &wish.moved, season: wish.key.season, detail: wish.detail, hour: wish.key.hour(), threads: wish.threads };
            let round = m.points(wish.round);
            let round = std::array::from_fn(|n| if n < 2 { round[n].min(points[n]) } else { round[n].max(points[n]) });
            self.lab.build(m, round, &wish.key, wish.version, &ask, &mut self.cache);
            let (triangles, build) = (self.lab.built().map_or(0, |b| b.world.nt()), ms(from));
            self.note(|s| (s.build, s.triangles, s.still) = (build, triangles, 0.0));
            return true;
        }
        let palette = self.palettes.iter().find(|p| p.0 == wish.key).map(|p| p.1.clone());
        self.lab.light(m, &wish.key, palette.clone().flatten());
        let maps = ms(from);
        let palette = palette.unwrap_or_else(|| {
            let made = self.lab.palette(m, &wish.styles, wish.threads);
            if self.palettes.len() >= PALETTES {
                self.palettes.pop_front();
            }
            self.palettes.push_back((wish.key, made.clone()));
            self.lab.light(m, &wish.key, made.clone());
            made
        });
        if maps > 1.0 {
            let bytes = self.lab.bytes();
            self.note(|s| (s.maps, s.still, s.bytes) = (maps, 0.0, bytes));
        }
        let from = Instant::now();
        let Some(built) = self.lab.built() else { return false };
        let (world, lively) = (built.world.clone(), built.lively.clone());
        let answer = match job {
            Job::Piece(id) => {
                // those beside it that are wanted too are drawn with it: one large window takes less than its parts
                let open: Vec<Id> = wish.jobs.iter().filter(open).filter_map(|j| if let Job::Piece(id) = j { Some(*id) } else { None }).collect();
                let ids = together(*id, &open, |ids| self.lab.serves(&m.points(ids), &wish.key, wish.version));
                self.lab.draw(m, m.points(ids), &wish.styles);
                let mut heard = true;
                for id in each(ids) {
                    let cut = self.lab.cut(m, m.points(ids), id);
                    let points = m.points([id[0], id[1], id[0], id[1]]);
                    let piece = Arc::new(Piece::of(id, wish.key, wish.version, cut, m.ground(points), &world, &lively));
                    self.count += 1;
                    self.fresh.push_back((self.count, piece.clone()));
                    self.sent.push_back((self.count, Name::Piece(id, wish.key, wish.version)));
                    heard &= self.answers.send(Answer::Piece(piece)).is_ok();
                }
                self.note(|s| (s.piece, s.still) = (ms(from), s.still + ms(from)));
                return heard;
            }
            Job::Canvas(_, pieces) => {
                let view = self.spares.take().unwrap_or_else(|| View::new(0, 0));
                let ground = Ground { measure: m, styles: &wish.styles, palette, sight: self.lab.view.sight.clone(), threads: wish.threads };
                let mut canvas = Canvas::new(view, points, wish.key, wish.version, lively, ground);
                for id in canvas.room(m) {
                    // what the wish says is shown comes first: the light changes piece by piece
                    let last = || self.fresh.iter().rev().map(|p| &p.1).find(|p| p.id == id);
                    if let Some(piece) = pieces.get(&id).or_else(last) {
                        canvas.lay(m, piece);
                    }
                }
                self.note(|s| s.canvas = ms(from));
                Answer::Canvas(Box::new(canvas))
            }
        };
        self.count += 1;
        self.sent.push_back((self.count, name));
        // nobody listens any more when the setting is being dropped
        self.answers.send(answer).is_ok()
    }
}
