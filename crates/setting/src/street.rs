//! The street: the map as ground and things, and the outsides of the buildings, seen flat from above. The still picture
//! is drawn larger than the screen and shifted by whole points as the watcher walks; when the camera has left it or the
//! light has moved, the next one is drawn in parts while the kept one is shown.

mod build;
mod land;
mod stand;
#[cfg(test)]
mod tests;
mod view;

use crate::frame::Frame;
use crate::plan::Town;
use crate::{Lies, Lying, Moment, Part, Pick, Scene, Season, Spot};
use build::{Built, Cache};
use solid::view::Work;
use solid::{Show, Styles, Styling, Take, View, ViewKind, Weather, World, V3};
use stand::What;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;
use view::{cut, far, off, Centre, Measure, AHEAD, PAD};

/// How strong the wind is.
const WIND: f64 = 0.5;
/// Rows of the still picture worked out at a time.
const ROWS: usize = 32;
/// Things of the street among the people's numbers: they are counted from here.
const OURS: i32 = 1 << 30;

/// How long the steps of the last pictures took, in milliseconds, and how large the world is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Times {
    /// Making the solids and the world of them.
    pub build: f64,
    /// The maps of what the lights see.
    pub maps: f64,
    /// The still picture.
    pub still: f64,
    /// Those who move, drawn over it, at the last `draw`.
    pub live: f64,
    /// The screen's part of both layers put together, at the last `draw`.
    pub compose: f64,
    /// Triangles of the still world.
    pub triangles: usize,
}

/// What a kept picture was drawn for.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Key {
    quarter: i64,
    weather: Weather,
    season: Season,
    version: u64,
}

/// A finished still picture.
struct Picture {
    view: View,
    centre: Centre,
    key: Key,
    built: Built,
}
enum Stage {
    Build,
    Set(Built),
    Paint(Built, Box<View>, Work, f64),
}
/// A picture that is being drawn.
struct Pending {
    centre: Centre,
    key: Key,
    moment: Moment,
    stage: Stage,
}

/// What the last `draw` showed, for questions.
struct Shown {
    frame: Frame,
    /// Where the screen begins in the larger picture.
    from: [usize; 2],
}

/// The scene of the street.
pub(crate) struct Street {
    town: Arc<Town>,
    styling: Styling,
    size: (usize, usize),
    things: Vec<Lying>,
    /// The make of the trees of a wood.
    detail: f64,
    parts: BTreeMap<Part, (f64, bool)>,
    version: u64,
    cache: Cache,
    now: Centre,
    moment: Option<Moment>,
    kept: Option<Picture>,
    next: Option<Pending>,
    spare: Option<View>,
    shown: Option<Shown>,
    frame: Vec<u8>,
    times: Times,
}
impl Street {
    pub fn new(town: Arc<Town>, styling: Styling) -> Street {
        Street { town, styling, size: (0, 0), things: Vec::new(), detail: stand::WOOD_DETAIL, parts: BTreeMap::new(), version: 0, cache: Cache::default(), now: [0; 2], moment: None, kept: None, next: None, spare: None, shown: None, frame: Vec::new(), times: Times::default() }
    }
    /// How long the steps of the last pictures took.
    pub fn times(&self) -> Times {
        self.times
    }
    /// Sets the make of the trees of a wood, 1 for the full one; the picture is drawn anew.
    pub fn detail(&mut self, detail: f64) {
        if detail != self.detail {
            self.detail = detail;
            self.changed();
        }
    }
    fn measure(&self) -> Measure {
        Measure::of(land::tile_m(&self.town))
    }
    /// The size of the larger picture.
    fn large(&self) -> (usize, usize) {
        (self.size.0 + 2 * PAD as usize, self.size.1 + 2 * PAD as usize)
    }
    fn key(&self, moment: &Moment) -> Key {
        Key { quarter: (moment.hour * 4.0).floor() as i64, weather: moment.weather, season: moment.season, version: self.version }
    }
    fn centre_of(&self, eye: Spot) -> Centre {
        let [x, _, z] = self.town.metres(eye);
        self.measure().centre(x, z)
    }
    /// Begins the picture for a centre unless the kept one or the one begun serves.
    fn want(&mut self, centre: Centre, moment: &Moment) {
        let key = self.key(moment);
        if self.size.0 == 0 || self.kept.as_ref().is_some_and(|k| k.key == key && far(k.centre, centre) <= AHEAD) {
            return;
        }
        if self.next.as_ref().is_some_and(|n| n.key == key && far(n.centre, centre) <= PAD - AHEAD) {
            return;
        }
        self.next = Some(Pending { centre, key, moment: *moment, stage: Stage::Build });
    }
    /// Begins anew what has changed under the camera.
    fn changed(&mut self) {
        self.version += 1;
        if let Some(moment) = self.moment {
            self.want(self.now, &moment);
        }
    }
    /// One step of the picture that is being drawn.
    fn step(&mut self) {
        let Some(mut next) = self.next.take() else {
            return;
        };
        let (bw, bh) = self.large();
        let from = Instant::now();
        let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
        let camera = self.measure().camera(next.centre, bh);
        next.stage = match next.stage {
            Stage::Build => {
                let shown = self.measure().shown(next.centre, bw, bh);
                let built = build::build(&self.town, &mut self.cache, &self.things, &self.parts, shown, next.moment.season, next.moment.hour, self.detail);
                (self.times.build, self.times.triangles) = (ms(from), built.world.nt());
                Stage::Set(built)
            }
            Stage::Set(built) => {
                let mut view = self.spare.take().unwrap_or_else(|| View::new(bw, bh));
                view.resize(bw, bh).styled(&Styles::of(&mut self.styling, ViewKind::Above), false);
                view.wind = WIND;
                view.set_world(built.world.clone(), &next.moment.light(), &Show::default()).look(&camera);
                let work = view.start(ROWS, None);
                (self.times.maps, self.times.still) = (ms(from), 0.0);
                Stage::Paint(built, Box::new(view), work, 0.0)
            }
            Stage::Paint(built, mut view, mut work, _) => {
                let done = view.advance(&mut work).unwrap_or(1.0);
                self.times.still += ms(from);
                if done >= 1.0 {
                    let old = self.kept.replace(Picture { view: *view, centre: next.centre, key: next.key, built });
                    self.spare = old.map(|p| p.view);
                    return;
                }
                Stage::Paint(built, view, work, done)
            }
        };
        self.next = Some(next);
    }
    /// The people with what moves in the street: flames, and doors that have been moved.
    fn movers(&self, folk: Option<Arc<World>>, clock: f64) -> Arc<World> {
        let mut world = folk.map_or_else(World::new, Arc::unwrap_or_clone);
        let Some(kept) = &self.kept else {
            return Arc::new(world);
        };
        let people = world.lumps.len();
        for (thing, item) in &kept.built.flames {
            let mut d = item.d.clone();
            d.set("flicker", ((clock * scenery::scene::FLICKER).floor() + f64::from(*thing) * 3.0).rem_euclid(8.0));
            if let Some(k) = scenery::scene::solid_of(&d) {
                world.take(&k, &Take { at: item.at, turn: item.turn, scale: item.scale, thing: *thing, useful: true, quiet: true, ..Take::default() });
            }
        }
        for leaf in &kept.built.leaves {
            let open = self.parts.get(&leaf.part).map_or(0.0, |p| p.0);
            leaf.take(&mut world, open, &Take { useful: true, ..Take::default() });
        }
        for lump in &mut world.lumps[people..] {
            lump.thing += OURS;
        }
        Arc::new(world)
    }
    /// The thing of the street that a number of a hit means.
    fn what(&self, thing: i32) -> Option<What> {
        let i = usize::try_from(if thing >= OURS { thing - OURS } else { thing }).ok()?;
        self.kept.as_ref()?.built.whats.get(i).copied()
    }
    /// Whether a number of a hit is what `pick` names.
    fn shows(&self, pick: &Pick, thing: i32, moving: bool) -> bool {
        if moving && (0..OURS).contains(&thing) {
            return *pick == Pick::Person(thing as u32);
        }
        match (self.what(thing), pick) {
            (Some(What::Tile(a)), Pick::Tile(b)) => a == *b,
            (Some(What::Thing(a)), Pick::Thing(b)) => a == *b,
            (Some(What::Door { place, opening }), Pick::Door { place: p, level: 0, opening: o }) => place == *p && opening == *o,
            _ => false,
        }
    }
}
impl Scene for Street {
    fn size(&mut self, w: usize, h: usize, _threads: usize) {
        if self.size == (w, h) {
            return;
        }
        self.size = (w, h);
        (self.kept, self.next, self.spare, self.shown) = (None, None, None, None);
        self.frame = [0, 0, 0, 255].repeat(w * h);
        if let Some(moment) = self.moment {
            self.want(self.now, &moment);
        }
    }
    fn lay(&mut self, things: &[Lying]) {
        let street = |l: &&Lying| matches!(l.lies, Lies::Tile(_) | Lies::OnThing(_) | Lies::Floor(Spot { floor: crate::Floor::Out, .. }));
        let things: Vec<Lying> = things.iter().filter(street).cloned().collect();
        if things != self.things {
            self.things = things;
            self.changed();
        }
    }
    fn part(&mut self, part: Part, open: f64, burning: bool) {
        if !matches!(part, Part::Door { level: 0, .. }) || (open <= 0.0 && !self.parts.contains_key(&part)) {
            return;
        }
        // a door that moves for the first time leaves the still picture; after that only the live one changes
        if self.parts.insert(part, (open, burning)).is_none() {
            self.changed();
        }
    }
    fn watch(&mut self, eye: Spot, moment: &Moment) -> bool {
        (self.now, self.moment) = (self.centre_of(eye), Some(*moment));
        self.want(self.now, moment);
        false
    }
    fn leave(&mut self) {
        self.moment = None;
    }
    fn prepare(&mut self, eye: Spot, moment: &Moment) {
        let centre = self.centre_of(eye);
        self.now = centre;
        self.want(centre, moment);
    }
    fn ready(&self) -> f64 {
        let moment = self.moment.or(self.next.as_ref().map(|n| n.moment));
        let served = self.kept.as_ref().is_some_and(|k| far(k.centre, self.now) <= PAD && moment.is_none_or(|m| k.key == self.key(&m)));
        match &self.next {
            _ if served => 1.0,
            Some(Pending { stage: Stage::Build, .. }) => 0.0,
            Some(Pending { stage: Stage::Set(_), .. }) => 0.05,
            Some(Pending { stage: Stage::Paint(.., done), .. }) => 0.1 + 0.89 * done,
            None => f64::from(u8::from(self.kept.is_some())),
        }
    }
    fn work(&mut self, budget_ms: f64) -> f64 {
        let from = Instant::now();
        // the watcher may have walked on while the last picture was drawn
        if let (None, Some(moment)) = (&self.next, self.moment) {
            self.want(self.now, &moment);
        }
        while self.next.is_some() {
            self.step();
            if from.elapsed().as_secs_f64() * 1000.0 >= budget_ms {
                break;
            }
        }
        self.ready()
    }
    fn draw(&mut self, folk: Option<Arc<World>>, clock: f64) -> &[u8] {
        let movers = self.movers(folk, clock);
        let (w, h) = self.size;
        let now = self.now;
        let Some(kept) = &mut self.kept else {
            return &self.frame;
        };
        let t = Instant::now();
        kept.view.draw_live(Some(movers), clock);
        self.times.live = t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        let [dx, dy] = off(now, kept.centre, PAD);
        let from = [(PAD + dx) as usize, (PAD + dy) as usize];
        self.frame.fill(0);
        cut(&kept.view, from, w, h, &mut self.frame);
        self.times.compose = t.elapsed().as_secs_f64() * 1000.0;
        self.shown = Some(Shown { frame: Frame::of(&kept.view), from });
        &self.frame
    }
    fn see(&self, p: V3) -> Option<[f64; 2]> {
        let shown = self.shown.as_ref()?;
        let q = shown.frame.see(p)?;
        let q = [q[0] - shown.from[0] as f64, q[1] - shown.from[1] as f64];
        (q[0] >= 0.0 && q[1] >= 0.0 && q[0] < self.size.0 as f64 && q[1] < self.size.1 as f64).then_some(q)
    }
    fn pick(&self, x: f64, y: f64) -> Option<Pick> {
        let shown = self.shown.as_ref()?;
        if !(x >= 0.0 && y >= 0.0 && x < self.size.0 as f64 && y < self.size.1 as f64) {
            return None;
        }
        let hit = shown.frame.at(x + shown.from[0] as f64, y + shown.from[1] as f64)?;
        if hit.moving && (0..OURS).contains(&hit.thing) {
            return Some(Pick::Person(hit.thing as u32));
        }
        let t = land::tile_m(&self.town);
        let tile = Pick::Tile(world::Pos::new((hit.place[0] / t).floor() as i32, (hit.place[2] / t).floor() as i32));
        Some(match self.what(hit.thing) {
            Some(What::Thing(id)) => Pick::Thing(id),
            Some(What::Door { place, opening }) => Pick::Door { place, level: 0, opening },
            Some(What::Tile(p)) if !hit.ground => Pick::Tile(p),
            _ => tile,
        })
    }
    fn runs(&self, picks: &[Pick]) -> Vec<(u32, u32, u32)> {
        let Some(shown) = &self.shown else {
            return Vec::new();
        };
        let runs = shown.frame.runs(|thing, _, moving| picks.iter().any(|pick| self.shows(pick, thing, moving)));
        let ([fx, fy], (w, h)) = (shown.from.map(|v| v as u32), (self.size.0 as u32, self.size.1 as u32));
        runs.into_iter()
            .filter(|&(y, x0, x1)| y >= fy && y < fy + h && x1 >= fx && x0 < fx + w)
            .map(|(y, x0, x1)| (y - fy, x0.max(fx) - fx, x1.min(fx + w - 1) - fx))
            .collect()
    }
    fn last(&self) -> Option<(&Frame, [f64; 2])> {
        self.shown.as_ref().map(|s| (&s.frame, s.from.map(|v| v as f64)))
    }
    fn extent(&self, pick: &Pick) -> Option<[V3; 2]> {
        self.shown.as_ref()?.frame.extent(|thing, _, moving| self.shows(pick, thing, moving))
    }
}
