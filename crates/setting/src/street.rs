//! The street: the map as ground and things, and the outsides of the buildings, seen flat from above. The still picture
//! is drawn in pieces fixed to the map, on the painter's thread (`maker`); here they are laid under a view as large as the
//! screen (`glass`) that is moved by whole points as the watcher walks, and what moves is drawn over them.

mod ask;
mod build;
mod glass;
mod land;
mod maker;
mod piece;
mod reach;
mod scene;
mod stand;
#[cfg(test)]
mod seams;
#[cfg(test)]
mod tests;
mod view;

use crate::plan::Town;
use crate::things::foot;
use crate::{Lies, Lying, Moment, Part, Spot};
use glass::Glass;
use maker::{Answer, Bare, Job, Steps};
pub(crate) use maker::{Maker, Wish as StreetWish};
use piece::{Key, Piece};
use solid::{Light, Styles, Styling, Take, ViewKind, World};
use stand::What;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;
use view::{each, holds, meet, wider, Centre, Id, Ids, Measure};

/// Things of the street among the people's numbers: they are counted from here.
const OURS: i32 = 1 << 30;
/// So many pieces are drawn round those on the screen; where the watcher walks to, so many more when the next part of the
/// street is begun, and it is begun when so many of them are left.
const RING: i32 = 1;
const AHEAD: i32 = 2;
const LEFT: i32 = 1;
/// A change of the light runs over the screen in about so many seconds.
const WAVE: f64 = 1.2;
/// So many changes of what lies in the street are remembered.
const CHANGES: usize = 64;
/// Loose things and doors are no wider and no higher, in metres.
const THING: [f64; 2] = [1.3, 1.3];
const DOOR: [f64; 2] = [1.6, 2.4];
/// A door on the move is shown at so many angles from shut to open: each is built once and used again.
const SWING: f64 = 16.0;
/// So far round the watcher the leaves over them open, in metres.
const OPEN: f64 = 1.5;

/// How long the steps of the last pictures took, in milliseconds, and how large the world is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Times {
    /// Making the solids and the world of them.
    pub build: f64,
    /// The maps of what the lights see.
    pub maps: f64,
    /// The pieces drawn since the last world or light, together.
    pub still: f64,
    /// Those who move, drawn over it, at the last `draw`.
    pub live: f64,
    /// Both layers put together, at the last `draw`.
    pub compose: f64,
    /// Triangles of the still world.
    pub triangles: usize,
}

/// What the last wish was made of: the light, the changes, the answers heard and what to draw.
type Asked = (Key, u64, u64, Vec<Job>);
/// The scene of the street.
pub(crate) struct Street {
    town: Arc<Town>,
    styles: Arc<Styles>,
    measure: Option<Measure>,
    threads: usize,
    /// The make of the trees of a wood.
    detail: f64,
    things: Arc<Vec<Lying>>,
    parts: BTreeMap<Part, (f64, bool)>,
    moved: Arc<BTreeSet<Part>>,
    /// Counts the changes of what stands still; which pieces each of them touched.
    version: u64,
    changes: VecDeque<(u64, Ids)>,
    /// Pieces older than this may lack a change that is forgotten.
    oldest: u64,
    /// The last change of what throws shadows on those who walk, or of the lamps: their light is made anew for it.
    shaded: u64,
    now: Centre,
    /// Where the watcher walks to: the signs of across and down, from a place a little way back.
    heading: [i64; 2],
    from: Centre,
    key: Option<Key>,
    /// The key it was last: a change while the watcher is indoors is recorded by its place with it.
    last: Option<Key>,
    present: bool,
    /// The pieces to have, and those that have come.
    round: Ids,
    pieces: HashMap<Id, Arc<Piece>>,
    glass: Option<Box<Glass>>,
    /// What is under the leaves round the watcher.
    bares: HashMap<Id, Bare>,
    /// Who shall not be lost from sight, the watcher first.
    marked: Vec<u32>,
    /// What the things of the street that moved in the last picture are.
    ours: Vec<What>,
    answers: Receiver<Answer>,
    got: u64,
    asked: Option<Asked>,
    steps: Arc<Mutex<Steps>>,
    /// When a piece last changed its light.
    turned: Instant,
    /// The place the last picture looked at.
    drawn: Option<Centre>,
    frame: Vec<u8>,
    live: [f64; 2],
}

/// The still picture has nothing of a kind that only a room has, and what depends on the edges of the screen cannot be
/// drawn piece by piece.
fn styles_of(styling: &mut Styling) -> Styles {
    let mut s = Styles::of(styling, ViewKind::Above);
    (s.still.bloom, s.still.vignette, s.live.vignette) = (0.0, 0.0, 0.0);
    // what moves is drawn on the same net as the pieces under it
    (s.live.lines, s.live.samples) = (s.still.lines, s.still.samples);
    s.palettes[1] = s.palettes[0].clone();
    s
}

impl Street {
    /// The scene, and who draws for it on the painter's thread.
    pub fn new(town: Arc<Town>, mut styling: Styling) -> (Street, Maker) {
        let (send, answers) = channel();
        let steps = Arc::<Mutex<Steps>>::default();
        let maker = Maker::new(send, steps.clone());
        let street = Street {
            town,
            styles: Arc::new(styles_of(&mut styling)),
            measure: None,
            threads: 1,
            detail: stand::WOOD_DETAIL,
            things: Arc::default(),
            parts: BTreeMap::new(),
            moved: Arc::default(),
            version: 0,
            changes: VecDeque::new(),
            oldest: 0,
            shaded: 0,
            now: [0; 2],
            heading: [0; 2],
            from: [0; 2],
            key: None,
            last: None,
            present: false,
            round: [0; 4],
            pieces: HashMap::new(),
            glass: None,
            bares: HashMap::new(),
            marked: Vec::new(),
            ours: Vec::new(),
            answers,
            got: 0,
            asked: None,
            steps,
            turned: Instant::now(),
            drawn: None,
            frame: Vec::new(),
            live: [0.0; 2],
        };
        (street, maker)
    }
    /// How long the steps of the last pictures took.
    pub fn times(&self) -> Times {
        let s = *self.steps.lock().unwrap_or_else(PoisonError::into_inner);
        Times { build: s.build, maps: s.maps, still: s.still, live: self.live[0], compose: self.live[1], triangles: s.triangles }
    }
    /// Sets the make of the trees of a wood, 1 for the full one; everything is drawn anew.
    pub fn detail(&mut self, detail: f64) {
        if detail != self.detail {
            (self.detail, self.version) = (detail, self.version + 1);
            (self.oldest, self.shaded) = (self.version, self.version);
            self.changes.clear();
        }
    }
    /// About how many bytes the pieces, the view over them and the world on the painter's thread take.
    pub fn bytes(&self) -> usize {
        let world = self.steps.lock().unwrap_or_else(PoisonError::into_inner).bytes;
        let old = self.glass.iter().flat_map(|g| &g.laid).filter(|(id, p)| self.pieces.get(*id).is_none_or(|q| !Arc::ptr_eq(p, q)));
        let pieces = self.pieces.values().chain(old.map(|p| p.1)).map(|p| p.bytes()).sum::<usize>();
        let bares = self.bares.values().map(|b| b.under.len() * 4).sum::<usize>();
        pieces + bares + self.glass.as_ref().map_or(0, |g| g.bytes()) + world
    }
    /// How many pieces of the last picture were not drawn yet; one more while there is no light for who walks there.
    pub fn gaps(&self) -> usize {
        let (Some(m), Some(at), Some(glass)) = (&self.measure, self.drawn, &self.glass) else { return 1 };
        each(m.pieces(m.seen(at))).filter(|id| !glass.laid.contains_key(id)).count() + usize::from(glass.shine.is_none())
    }
    /// The map has changed at these tiles; the houses are the same.
    pub fn turn(&mut self, town: Arc<Town>, tiles: &[world::Pos]) {
        let season = self.last.map_or(Default::default(), |k| k.season);
        for (at, size, shades) in stand::changes(&self.town, &town, tiles, season, self.detail) {
            self.change(at, size, shades);
        }
        self.town = town;
        self.changed();
    }

    fn key_of(moment: &Moment) -> Key {
        Key { quarter: (moment.hour.rem_euclid(24.0) * 4.0).floor() as i64, weather: moment.weather, season: moment.season }
    }
    /// The watcher is, or will be, here at this moment.
    fn stand(&mut self, eye: Spot, moment: &Moment) {
        self.key = Some(Street::key_of(moment));
        self.last = self.key;
        let Some(m) = &self.measure else { return };
        let [x, _, z] = self.town.metres(eye);
        self.now = m.centre(x, z);
        let off = [0, 1].map(|n| self.now[n] - self.from[n]);
        let far = off[0].abs().max(off[1].abs());
        if far >= 24 {
            self.heading = off.map(|v| if far < 600 && v.abs() * 2 >= far { v.signum() } else { 0 });
            self.from = self.now;
        }
        self.surround();
    }
    /// Chooses the pieces to have, when those chosen before end too near.
    fn surround(&mut self) {
        let Some(m) = &self.measure else { return };
        let (view, [x, y]) = (m.pieces(m.seen(self.now)), self.heading.map(|v| v as i32));
        let ahead = |by: i32| {
            let [x0, y0, x1, y1] = wider(view, RING);
            [x0 + by * x.min(0), y0 + by * y.min(0), x1 + by * x.max(0), y1 + by * y.max(0)]
        };
        if !holds(&self.round, &ahead(LEFT)) {
            self.round = ahead(AHEAD);
        }
    }
    /// Whether a piece shows the street as it is now, in the present light.
    fn fresh(&self, p: &Piece) -> bool {
        Some(p.key) == self.key && self.knows(p.id, p.version)
    }
    /// Whether nothing has changed in a piece since this version, but the light.
    fn knows(&self, id: Id, version: u64) -> bool {
        version >= self.oldest && !self.changes.iter().any(|(later, ids)| *later > version && meet(ids, &[id[0], id[1], id[0], id[1]]))
    }
    /// What is under the leaves of a piece as it is shown: drawn in the same light, with nothing changed in between.
    /// What has changed since both were drawn does not matter, for the piece still shows it.
    fn bare(&self, p: &Piece) -> Option<&Bare> {
        let between = |b: &Bare| (b.version.min(p.version), b.version.max(p.version));
        let same = |(old, new): (u64, u64)| old == new || old >= self.oldest && !self.changes.iter().any(|(at, ids)| *at > old && *at <= new && meet(ids, &[p.id[0], p.id[1], p.id[0], p.id[1]]));
        self.bares.get(&p.id).filter(|b| b.key == p.key && same(between(b)))
    }
    /// Something has changed at a place of the ground, so wide and so high: the pieces that show it or its shadow, in
    /// the light before or after, have to be drawn anew. Far away nothing is drawn yet. `shades`: it changes what throws
    /// shadows on those who walk there, or a lamp.
    fn change(&mut self, [x, z]: [f64; 2], [wide, tall]: [f64; 2], shades: bool) {
        let (Some(m), Some(key)) = (&self.measure, &self.last) else {
            self.version += 1;
            (self.oldest, self.shaded) = (self.version, self.version);
            return;
        };
        let light = Light::of(&key.light());
        let [dx, dz] = [light.dir[0], light.dir[2]].map(|d| -d / light.dir[1].max(0.1) * tall);
        let (x0, x1, z0, z1) = (x - wide + dx.min(0.0), x + wide + dx.max(0.0), z - wide - tall + dz.min(0.0), z + wide + dz.max(0.0));
        let on = |v: f64, by: f64| ((v * by) as i64).div_euclid(m.point);
        let ids = m.pieces([on(x0, m.across), on(z0, m.down), on(x1, m.across), on(z1, m.down)]);
        if !meet(&ids, &wider(m.pieces(m.seen(self.now)), 5)) {
            return;
        }
        if self.changes.back().is_none_or(|c| c.0 != self.version + 1) && self.changes.len() >= CHANGES {
            self.oldest = self.changes.pop_front().map_or(self.oldest, |c| c.0);
        }
        self.changes.push_back((self.version + 1, ids));
        if shades {
            self.shaded = self.version + 1;
        }
    }
    /// The changes said since the last time count as one.
    fn changed(&mut self) {
        if self.changes.back().is_some_and(|c| c.0 > self.version) {
            self.version += 1;
        }
    }
    /// Where a loose thing of the street lies on the ground.
    fn lies(&self, all: &[Lying], t: &Lying) -> Option<[f64; 2]> {
        match foot(all, t)?.0 {
            Lies::Tile(p) => Some(land::middle(&self.town, p)),
            Lies::Floor(s) => Some(self.town.metres(s)).map(|p| [p[0], p[2]]),
            _ => None,
        }
    }

    /// The pieces that show the ground round the watcher where leaves could hide it.
    fn open(&self, m: &Measure) -> Ids {
        let ([x, y], r) = ([self.now[0], self.now[1]], [OPEN * m.across, OPEN * m.across].map(|v| v as i64));
        // the middle of the body stands a metre over the ground
        let y = y - m.down as i64;
        m.pieces([x - r[0], y - r[1], x + r[0], y + r[1]].map(|v| v.div_euclid(m.point)))
    }
    /// What should be drawn now, the first thing first.
    fn jobs(&self, m: &Measure, key: &Key) -> Vec<Job> {
        let seen = m.seen(self.now);
        let (view, round) = (m.pieces(seen), self.round);
        let mid = [(seen[0] + seen[2]) / 2 + self.heading[0] * m.side, (seen[1] + seen[3]) / 2 + self.heading[1] * m.side];
        let far = |id: &Id| {
            let off = [0, 1].map(|n| i64::from(id[n]) * m.side + m.side / 2 - mid[n]);
            off[0] * off[0] + off[1] * off[1]
        };
        let mut order: Vec<Id> = each(round).collect();
        order.sort_by_key(far);
        let near = |id: &Id| meet(&view, &[id[0], id[1], id[0], id[1]]);
        let of = |on: bool, is: &dyn Fn(Option<&Arc<Piece>>) -> bool| -> Vec<Job> { order.iter().filter(|id| near(id) == on && is(self.pieces.get(*id))).map(|id| Job::Piece(*id)).collect() };
        let new = |p: Option<&Arc<Piece>>| p.is_none();
        // something stands otherwise there
        let changed = |p: Option<&Arc<Piece>>| p.is_some_and(|p| !self.knows(p.id, p.version));
        let dim = |p: Option<&Arc<Piece>>| p.is_some_and(|p| self.knows(p.id, p.version) && Some(p.key) != self.key);
        let shine = self.glass.as_ref().and_then(|g| g.shine.as_ref());
        let covers = |ids: Ids| shine.is_some_and(|s| holds(&s.points, &m.points(ids)));
        let light = |on: bool| on.then_some(Job::Light(round));

        // what will come into view soon is wanted more than the light of what is there
        let mut jobs = of(true, &new);
        jobs.extend(of(true, &changed));
        jobs.extend(light(!covers(view)));
        if self.marked.first().is_some() {
            let covered = |id: &Id| self.pieces.get(id).is_some_and(|p| p.leafy && self.fresh(p) && self.bare(p).is_none());
            jobs.extend(each(self.open(m)).filter(covered).map(Job::Bare));
        }
        jobs.extend(of(false, &new));
        jobs.extend(light(covers(view) && !covers(round)));
        let stale = of(true, &dim);
        // the light of what moves follows when the pieces have changed
        jobs.extend(light(covers(round) && stale.is_empty() && shine.is_some_and(|s| s.key != *key || s.version < self.shaded)));
        jobs.extend(stale);
        jobs.extend(of(false, &changed));
        jobs.extend(of(false, &dim));
        jobs
    }

    /// Lays the pieces that have come: new ones and changed ones at once, those that differ by their light one after
    /// another. `hurry`: all of them.
    fn settle(&mut self, hurry: bool) {
        let (Some(m), Some(mut glass)) = (self.measure, self.glass.take()) else { return };
        glass.keep(&m, &wider(self.round, 1));
        let seen = m.seen(self.now);
        let view = m.pieces(seen);
        let mid = [(seen[0] + seen[2]) / 2, (seen[1] + seen[3]) / 2];
        let many = each(view).count();
        let mut wave: Vec<(i64, Arc<Piece>)> = Vec::new();
        for (id, new) in &self.pieces {
            let jump = match glass.laid.get(id) {
                Some(old) if Arc::ptr_eq(old, new) => continue,
                Some(old) => self.knows(old.id, old.version) && old.key.quarter.abs_diff(new.key.quarter) <= 4 && old.key.season == new.key.season,
                None => false,
            };
            if !jump || hurry || !meet(&view, &[id[0], id[1], id[0], id[1]]) {
                glass.lay(&m, new);
            } else {
                let off = [0, 1].map(|n| i64::from(id[n]) * m.side + m.side / 2 - mid[n]);
                wave.push((off[0] * off[0] + off[1] * off[1], new.clone()));
            }
        }
        if let Some((_, piece)) = wave.into_iter().min_by_key(|w| (w.0, w.1.id)) {
            if self.turned.elapsed().as_secs_f64() >= WAVE / many as f64 {
                glass.lay(&m, &piece);
                self.turned = Instant::now();
            }
        }
        self.glass = Some(glass);
    }

    /// The people with what moves in the street: flames, and doors that have been moved.
    fn movers(&mut self, m: &Measure, glass: &Glass, folk: Option<Arc<World>>, clock: f64) -> Arc<World> {
        let mut world = folk.map_or_else(World::new, Arc::unwrap_or_clone);
        self.ours.clear();
        let mut number = |what: What| {
            // what stands on two pieces is told by both
            let new = !self.ours.contains(&what);
            new.then(|| {
                self.ours.push(what);
                OURS + self.ours.len() as i32 - 1
            })
        };
        let view = m.pieces(m.seen(self.now));
        for f in glass.among(view).flat_map(|p| &p.flames) {
            let Some(thing) = number(f.item.what) else { continue };
            // each burns in its own time
            let step = ((clock * scenery::scene::FLICKER).floor() + (f.item.at[0] * 3.0 + f.item.at[2] * 7.0).floor()).rem_euclid(scenery::scene::FLICKER);
            if let Some(k) = f.steps.get(step as usize) {
                world.take(k, &Take { at: f.item.at, turn: f.item.turn, scale: f.item.scale, thing, useful: true, quiet: true, ..Take::default() });
            }
        }
        for leaf in glass.among(view).flat_map(|p| &p.leaves) {
            let Some(thing) = number(leaf.what) else { continue };
            let open = self.parts.get(&leaf.part).map_or(0.0, |p| (p.0 * SWING).round() / SWING);
            for (k, set) in leaf.solids(open, thing) {
                world.take(&k, &Take { useful: true, ..set });
            }
        }
        Arc::new(world)
    }
    /// The view, the measure and the first point of the screen of the last picture.
    fn last(&self) -> Option<(&Glass, &Measure, [i64; 2])> {
        let m = self.measure.as_ref()?;
        Some((self.glass.as_ref()?, m, m.corner(self.drawn?)))
    }
    /// The thing of the street that a number among those who move means.
    fn our(&self, thing: i32) -> Option<What> {
        self.ours.get(usize::try_from(thing - OURS).ok()?).copied()
    }
}
