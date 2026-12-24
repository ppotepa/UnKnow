//! The street: the map as ground and things, and the outsides of the buildings, seen flat from above. The still picture
//! is drawn in pieces fixed to the map, on the painter's thread (`maker`); here they are laid on a canvas (`piece`) that
//! is shifted by whole points as the watcher walks, and what moves is drawn over them.

mod build;
mod land;
mod maker;
mod piece;
mod reach;
mod stand;
#[cfg(test)]
mod seams;
#[cfg(test)]
mod tests;
mod view;

use crate::plan::Town;
use crate::things::foot;
use crate::worker::Spares;
use crate::{Lies, Lying, Moment, Part, Pick, Scene, Spot, Work};
use maker::{Answer, Job, Steps, Wish};
pub(crate) use maker::{Maker, Wish as StreetWish};
use piece::{Canvas, Key, Piece};
use solid::layer::P0;
use solid::{Light, Styles, Styling, Take, ViewKind, World, V3};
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

/// What the last wish was made of: the light, the changes, the answers heard, the pieces to have and those to draw.
type Asked = (Key, u64, u64, Ids, Vec<Option<Id>>);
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
    now: Centre,
    /// Where the watcher walks to: the signs of across and down, from a place a little way back.
    heading: [i64; 2],
    from: Centre,
    key: Option<Key>,
    present: bool,
    /// The pieces to have: one world and one canvas serve them all.
    round: Ids,
    pieces: HashMap<Id, Arc<Piece>>,
    canvas: Option<Box<Canvas>>,
    coming: Option<Box<Canvas>>,
    answers: Receiver<Answer>,
    got: u64,
    asked: Option<Asked>,
    spares: Spares,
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
        let (spares, steps) = (Spares::default(), Arc::<Mutex<Steps>>::default());
        let maker = Maker::new(town.clone(), send, spares.clone(), steps.clone());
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
            now: [0; 2],
            heading: [0; 2],
            from: [0; 2],
            key: None,
            present: false,
            round: [0; 4],
            pieces: HashMap::new(),
            canvas: None,
            coming: None,
            answers,
            got: 0,
            asked: None,
            spares,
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
            self.oldest = self.version;
            self.changes.clear();
        }
    }
    /// About how many bytes the pieces, the canvases and the world take.
    pub fn bytes(&self) -> usize {
        let world = self.steps.lock().unwrap_or_else(PoisonError::into_inner).bytes;
        let canvases = self.canvas.iter().chain(&self.coming).map(|c| c.bytes()).sum::<usize>();
        self.pieces.values().map(|p| p.bytes()).sum::<usize>() + canvases + world
    }
    /// How many pieces of the last picture were not drawn yet.
    pub fn gaps(&self) -> usize {
        let (Some(m), Some(at)) = (&self.measure, self.drawn) else { return 1 };
        let seen = m.seen(at);
        let laid = |id: &Id| self.canvas.as_ref().is_some_and(|c| c.covers(&seen) && c.laid.contains_key(id));
        each(m.pieces(seen)).filter(|id| !laid(id)).count()
    }

    fn key_of(moment: &Moment) -> Key {
        Key { quarter: (moment.hour.rem_euclid(24.0) * 4.0).floor() as i64, weather: moment.weather, season: moment.season }
    }
    /// The watcher is, or will be, here at this moment.
    fn stand(&mut self, eye: Spot, moment: &Moment) {
        self.key = Some(Street::key_of(moment));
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
        Some(p.key) == self.key && p.version >= self.oldest && !self.changes.iter().any(|(version, ids)| *version > p.version && meet(ids, &[p.id[0], p.id[1], p.id[0], p.id[1]]))
    }
    /// Something has changed at a place of the ground, so wide and so high: the pieces that show it or its shadow, in
    /// the light before or after, have to be drawn anew. Far away nothing is drawn yet.
    fn change(&mut self, [x, z]: [f64; 2], [wide, tall]: [f64; 2]) {
        let (Some(m), Some(key)) = (&self.measure, &self.key) else {
            self.version += 1;
            self.oldest = self.version;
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

    /// What should be drawn now, the first thing first.
    fn jobs(&self, m: &Measure, key: &Key) -> Vec<Job> {
        let seen = m.seen(self.now);
        let (view, round) = (m.pieces(seen), self.round);
        let mid = [(seen[0] + seen[2]) / 2 + self.heading[0] * m.side, (seen[1] + seen[3]) / 2 + self.heading[1] * m.side];
        let far = |id: &Id| {
            let off = [0, 1].map(|n| i64::from(id[n]) * m.side + m.side / 2 - mid[n]);
            off[0] * off[0] + off[1] * off[1]
        };
        let state = |id: &Id| self.pieces.get(id).map(|p| self.fresh(p));
        let mut order: Vec<Id> = each(round).collect();
        order.sort_by_key(far);
        let of = |on: bool, wanted: Option<bool>| order.iter().filter(move |id| meet(&view, &[id[0], id[1], id[0], id[1]]) == on && state(id) == wanted).map(|id| Job::Piece(*id));
        // what will come into view soon is wanted more than the light of what is there
        let mut jobs: Vec<Job> = of(true, None).collect();
        let shown = self.coming.as_ref().or(self.canvas.as_ref());
        let short = shown.is_none_or(|c| !c.covers(&m.points(round)));
        let stale: Vec<Job> = of(true, Some(false)).collect();
        // the light of what moves follows when the pieces have changed
        let dull = shown.is_some_and(|c| c.key != *key || c.version < self.version);
        let canvas = || {
            let mut pieces = self.pieces.clone();
            pieces.extend(self.canvas.iter().flat_map(|c| c.laid.clone()));
            Job::Canvas(m.points(round), pieces)
        };
        jobs.extend(short.then(canvas));
        jobs.extend(of(false, None));
        if dull && !short && stale.is_empty() {
            jobs.push(canvas());
        }
        jobs.extend(stale);
        jobs.extend(of(false, Some(false)));
        jobs
    }

    /// Puts a new canvas in the place of the old one, with all that the old one shows, when nothing would vanish by it.
    fn adopt(&mut self, m: &Measure, hurry: bool) {
        let Some(mut next) = self.coming.take() else { return };
        let seen = m.pieces(m.seen(self.now));
        let mut lay = Vec::new();
        let mut whole = true;
        for id in next.room(m) {
            let (old, new) = (self.canvas.as_ref().and_then(|c| c.laid.get(&id)), self.pieces.get(&id));
            // as it is shown, else as it was drawn last
            let Some(piece) = [old, new].into_iter().flatten().find(|p| next.suits(p)) else {
                whole &= old.is_none() || !meet(&seen, &[id[0], id[1], id[0], id[1]]);
                continue;
            };
            if !next.laid.get(&id).is_some_and(|p| Arc::ptr_eq(p, piece)) {
                lay.push(piece.clone());
            }
        }
        let enough = self.canvas.as_ref().is_some_and(|c| c.covers(&m.seen(self.now)));
        if !whole && !hurry && enough {
            self.coming = Some(next);
            return;
        }
        for piece in lay {
            next.lay(m, &piece);
        }
        if let Some(old) = self.canvas.replace(next) {
            self.spares.put(old.view);
        }
    }
    /// Lays the pieces that have come: new ones and changed ones at once, those that differ by their light one after
    /// another. `hurry`: all of them.
    fn settle(&mut self, hurry: bool) {
        let Some(m) = self.measure else { return };
        self.adopt(&m, hurry);
        let Some(canvas) = &mut self.canvas else { return };
        let seen = m.seen(self.now);
        let view = m.pieces(seen);
        let mid = [(seen[0] + seen[2]) / 2, (seen[1] + seen[3]) / 2];
        let many = each(view).count();
        let mut wave: Vec<(i64, Arc<Piece>)> = Vec::new();
        let ids: Vec<Id> = canvas.room(&m).collect();
        for id in ids {
            let Some(new) = self.pieces.get(&id).filter(|p| canvas.suits(p)) else { continue };
            let jump = match canvas.laid.get(&id) {
                Some(old) if Arc::ptr_eq(old, new) => continue,
                Some(old) => old.key.quarter.abs_diff(new.key.quarter) <= 4 && old.key.season == new.key.season,
                None => false,
            };
            if !jump || hurry || canvas.laid[&id].key == new.key || !meet(&view, &[id[0], id[1], id[0], id[1]]) {
                canvas.lay(&m, new);
            } else {
                let off = [0, 1].map(|n| i64::from(id[n]) * m.side + m.side / 2 - mid[n]);
                wave.push((off[0] * off[0] + off[1] * off[1], new.clone()));
            }
        }
        if let Some((_, piece)) = wave.into_iter().min_by_key(|w| w.0) {
            if self.turned.elapsed().as_secs_f64() >= WAVE / many as f64 {
                canvas.lay(&m, &piece);
                self.turned = Instant::now();
            }
        }
    }

    /// The people with what moves in the street: flames, and doors that have been moved.
    fn movers(&self, canvas: &Canvas, folk: Option<Arc<World>>, clock: f64) -> Arc<World> {
        let mut world = folk.map_or_else(World::new, Arc::unwrap_or_clone);
        let people = world.lumps.len();
        for f in &canvas.lively.flames {
            let step = ((clock * scenery::scene::FLICKER).floor() + f64::from(f.thing) * 3.0).rem_euclid(scenery::scene::FLICKER);
            if let Some(k) = f.steps.get(step as usize) {
                world.take(k, &Take { at: f.item.at, turn: f.item.turn, scale: f.item.scale, thing: f.thing, useful: true, quiet: true, ..Take::default() });
            }
        }
        for leaf in &canvas.lively.leaves {
            let open = self.parts.get(&leaf.part).map_or(0.0, |p| p.0);
            for (k, set) in leaf.solids(open) {
                world.take(&k, &Take { useful: true, ..set });
            }
        }
        for lump in &mut world.lumps[people..] {
            lump.thing += OURS;
        }
        Arc::new(world)
    }
    /// The canvas, the measure and the first point of the screen of the last picture.
    fn last(&self) -> Option<(&Canvas, &Measure, [i64; 2])> {
        let m = self.measure.as_ref()?;
        Some((self.canvas.as_ref()?, m, m.corner(self.drawn?)))
    }
    /// The thing of the street that a number among those who move means.
    fn ours(canvas: &Canvas, thing: i32) -> Option<What> {
        canvas.lively.whats.get(usize::try_from(thing - OURS).ok()?).copied()
    }
}
/// Whether a thing of the street is what was picked.
fn is(what: What, pick: &Pick) -> bool {
    match (what, pick) {
        (What::Tile(a), Pick::Tile(b)) => a == *b,
        (What::Thing(a), Pick::Thing(b)) => a == *b,
        (What::Door { place, opening }, Pick::Door { place: p, level: 0, opening: o }) => place == *p && opening == *o,
        _ => false,
    }
}

impl Scene for Street {
    fn size(&mut self, w: usize, h: usize, threads: usize) {
        self.threads = threads;
        let measure = (w * h > 0).then(|| Measure::of(land::tile_m(&self.town), &self.styles.still, w, h));
        if measure == self.measure {
            return;
        }
        (self.measure, self.asked, self.round) = (measure, None, [0; 4]);
        self.surround();
        self.pieces.clear();
        (self.canvas, self.coming, self.drawn) = (None, None, None);
        // what was drawn for the size before is not taken
        self.version += 1;
        self.oldest = self.version;
        self.changes.clear();
        self.frame = [0, 0, 0, 255].repeat(w * h);
    }
    fn lay(&mut self, things: &[Lying]) {
        let street = |l: &&Lying| matches!(l.lies, Lies::Tile(_) | Lies::OnThing(_) | Lies::Floor(Spot { floor: crate::Floor::Out, .. }));
        let things: Vec<Lying> = things.iter().filter(street).cloned().collect();
        if things == *self.things {
            return;
        }
        // where a thing has gone from or come to
        type Known = BTreeMap<u32, (Lying, Option<[f64; 2]>)>;
        let known = |all: &[Lying]| -> Known { all.iter().map(|t| (t.id, (t.clone(), self.lies(all, t)))).collect() };
        let (old, new) = (known(&self.things), known(&things));
        let other = |a: &Known, b: &Known| -> Vec<[f64; 2]> { b.iter().filter(|&(id, t)| a.get(id) != Some(t)).filter_map(|(_, t)| t.1).collect() };
        for at in other(&old, &new).into_iter().chain(other(&new, &old)) {
            self.change(at, THING);
        }
        self.things = Arc::new(things);
        self.changed();
    }
    fn part(&mut self, part: Part, open: f64, burning: bool) {
        let Part::Door { place, level: 0, .. } = part else { return };
        if open <= 0.0 && !self.parts.contains_key(&part) {
            return;
        }
        // a door that moves for the first time leaves the still picture; after that only the live one changes
        if self.parts.insert(part, (open, burning)).is_none() {
            self.moved = Arc::new(self.parts.keys().copied().collect());
            if let Some(entry) = self.town.place(place).map(|p| p.entry) {
                self.change(land::middle(&self.town, entry), DOOR);
                self.changed();
            }
        }
    }
    fn watch(&mut self, eye: Spot, moment: &Moment) -> bool {
        self.present = true;
        self.stand(eye, moment);
        false
    }
    fn leave(&mut self) {
        if std::mem::take(&mut self.present) {
            (self.key, self.drawn) = (None, None);
        }
    }
    fn prepare(&mut self, eye: Spot, moment: &Moment) {
        if !self.present {
            self.stand(eye, moment);
        }
    }
    fn ready(&self) -> f64 {
        let (Some(m), Some(key)) = (&self.measure, &self.key) else { return 0.0 };
        let seen = m.seen(self.now);
        let canvas = self.canvas.as_ref().filter(|c| c.covers(&seen));
        let ids: Vec<Id> = each(m.pieces(seen)).collect();
        let good = |id: &&Id| canvas.map_or(self.pieces.get(*id), |c| c.laid.get(*id)).is_some_and(|p| self.fresh(p));
        let done = ids.iter().filter(good).count() as f64 / ids.len() as f64;
        done * 0.95 + if canvas.is_some_and(|c| c.key == *key) { 0.05 } else { 0.0 }
    }
    fn take(&mut self, hurry: bool) {
        for answer in self.answers.try_iter() {
            self.got += 1;
            match answer {
                Answer::Piece(p) => {
                    // one drawn for another size, or later than a newer one
                    let side = self.measure.map_or(0, |m| m.side as usize);
                    if p.cut.cols == side && p.version >= self.oldest {
                        self.pieces.insert(p.id, p);
                    }
                }
                Answer::Canvas(c) => {
                    if c.version >= self.oldest {
                        self.coming = Some(c);
                    }
                }
            }
        }
        if self.measure.is_some() {
            let keep = wider(self.round, 1);
            self.pieces.retain(|id, _| meet(&keep, &[id[0], id[1], id[0], id[1]]));
        }
        if hurry {
            self.settle(true);
        }
    }
    fn waits(&self) -> bool {
        !self.present && self.key.is_some() && self.ready() < 1.0
    }
    fn wish(&mut self) -> Option<Work> {
        let (m, key) = (self.measure?, self.key?);
        let jobs = self.jobs(&m, &key);
        let names = jobs.iter().map(|j| if let Job::Piece(id) = j { Some(*id) } else { None }).collect();
        let asked = Some((key, self.version, self.got, self.round, names));
        if self.asked == asked {
            return None;
        }
        self.asked = asked;
        let wish = Wish { got: self.got, measure: m, styles: self.styles.clone(), threads: crate::shared(self.threads)[0], key, version: self.version, things: self.things.clone(), moved: self.moved.clone(), detail: self.detail, round: self.round, jobs };
        Some(Work::Street(Arc::new(wish)))
    }
    fn draw(&mut self, folk: Option<Arc<World>>, clock: f64, threads: usize) -> &[u8] {
        self.settle(false);
        self.drawn = Some(self.now);
        let (Some(m), Some(mut canvas)) = (self.measure, self.canvas.take()) else {
            self.frame.as_chunks_mut::<4>().0.fill([0, 0, 0, 255]);
            return &self.frame;
        };
        let t = Instant::now();
        let movers = self.movers(&canvas, folk, clock);
        let (seen, p) = (m.seen(self.now), canvas.points);
        let on = |v: i64, first: i64, last: i64| (v.clamp(first, last) - first) as usize;
        canvas.view.show([on(seen[0], p[0], p[2]), on(seen[1], p[1], p[3]), on(seen[2], p[0], p[2]), on(seen[3], p[1], p[3])]);
        canvas.view.threads(threads).draw_live(Some(movers), clock);
        self.live[0] = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        let corner = m.corner(self.now);
        // where the watcher has run off the canvas its edge is shown
        let from = [0, 1].map(|n| (corner[n] - p[n] * m.point).clamp(0, ((p[n + 2] + 1 - p[n]) * m.point - [m.w, m.h][n] as i64).max(0)) as usize);
        canvas.view.compose_part(from, [m.w, m.h], &mut self.frame);
        self.live[1] = t.elapsed().as_secs_f64() * 1000.0;
        self.canvas = Some(canvas);
        &self.frame
    }
    fn see(&self, p: V3) -> Option<[f64; 2]> {
        let (_, m, corner) = self.last()?;
        let s = m.lens().see(p)?;
        let q = [0, 1].map(|n| s[n] * m.point as f64 - corner[n] as f64);
        (q[0] >= 0.0 && q[1] >= 0.0 && q[0] < m.w as f64 && q[1] < m.h as f64).then_some(q)
    }
    fn pick(&self, x: f64, y: f64) -> Option<Pick> {
        let (canvas, m, corner) = self.last()?;
        if !(x >= 0.0 && y >= 0.0 && x < m.w as f64 && y < m.h as f64) {
            return None;
        }
        let at = [x, y].map(|v| v.floor() as i64);
        let (what, flat) = match canvas.mover(m, corner, at) {
            Some(thing) if thing < OURS => return u32::try_from(thing).ok().map(Pick::Person),
            Some(thing) => (Street::ours(canvas, thing), false),
            None => canvas.thing(m, [0, 1].map(|n| (at[n] + corner[n]).div_euclid(m.point))).map_or((None, true), |(what, flat)| (Some(what), flat)),
        };
        Some(match what {
            Some(What::Thing(id)) => Pick::Thing(id),
            Some(What::Door { place, opening }) => Pick::Door { place, level: 0, opening },
            Some(What::Tile(p)) if !flat => Pick::Tile(p),
            _ => {
                let (place, t) = (canvas.place(m, corner, [x, y])?, land::tile_m(&self.town));
                Pick::Tile(world::Pos::new((place[0] / t).floor() as i32, (place[2] / t).floor() as i32))
            }
        })
    }
    fn runs(&self, pick: &Pick) -> Vec<(u32, u32, u32)> {
        let Some((canvas, m, corner)) = self.last() else { return Vec::new() };
        // the triangles of those who move that are meant, and in each piece the numbers that are
        let movers = canvas.view.sight.movers.as_ref().map_or(&[][..], |w| &w.lumps);
        let meant = |thing: i32| if thing < OURS { u32::try_from(thing).is_ok_and(|id| *pick == Pick::Person(id)) } else { Street::ours(canvas, thing).is_some_and(|w| is(w, pick)) };
        let spans: Vec<(i32, i32)> = movers.iter().filter(|l| meant(l.thing)).map(|l| (P0 + l.t0 as i32, P0 + l.t1 as i32)).collect();
        let numbers: HashMap<Id, Vec<u16>> = canvas.laid.iter().map(|(id, p)| (*id, (0..p.shown.len()).filter(|n| is(p.shown[*n].0, pick)).map(|n| n as u16).collect::<Vec<_>>())).filter(|(_, n)| !n.is_empty()).collect();
        let mut out = Vec::new();
        if spans.is_empty() && numbers.is_empty() {
            return out;
        }
        let ids = &canvas.view.live;
        for y in 0..m.h {
            let mut from: Option<usize> = None;
            for x in 0..=m.w {
                let on = x < m.w
                    && canvas.finer(m, corner, [x as i64, y as i64]).is_some_and(|(a, b)| {
                        let id = ids.ids[b * ids.w + a];
                        if id >= P0 {
                            return spans.iter().any(|(a, b)| id >= *a && id < *b);
                        }
                        let [px, py] = [(x as i64 + corner[0]).div_euclid(m.point), (y as i64 + corner[1]).div_euclid(m.point)];
                        let id = [px.div_euclid(m.side) as i32, py.div_euclid(m.side) as i32];
                        !numbers.is_empty() && numbers.get(&id).is_some_and(|n| n.contains(&canvas.laid[&id].at[(py.rem_euclid(m.side) * m.side + px.rem_euclid(m.side)) as usize]))
                    });
                match (on, from) {
                    (true, None) => from = Some(x),
                    (false, Some(a)) => {
                        out.push((y as u32, a as u32, x as u32 - 1));
                        from = None;
                    }
                    _ => {}
                }
            }
        }
        out
    }
}
