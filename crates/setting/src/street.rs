//! The street: the map as ground and things, and the outsides of the buildings, seen flat from above. The still picture
//! is drawn in pieces fixed to the map, on the painter's thread (`maker`); here they are laid under a view as large as the
//! screen (`glass`) that is moved by whole points as the watcher walks, and what moves is drawn over them.

mod ask;
mod build;
mod changes;
mod glass;
mod land;
mod maker;
mod meeting;
mod movers;
mod piece;
mod reach;
mod scene;
mod scheduler;
mod stand;
#[cfg(test)]
mod seams;
#[cfg(test)]
mod tests;
mod turning;
mod view;

use crate::plan::Town;
use crate::things::foot;
use crate::{Lies, Lying, Moment, Spot};
use changes::Changes;
use glass::Glass;
use maker::Steps;
pub(crate) use maker::{Maker, Wish as StreetWish};
use movers::Movers;
use scheduler::Scheduler;
use solid::math::app;
use solid::{Light, PaletteUse, Styles, Styling, ViewKind};
use std::collections::BTreeSet;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, PoisonError};
pub(crate) use turning::Facing;
use turning::{Next, Ways};
use view::{each, meet, wider, Centre, Measure};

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
/// So many steps a second the wind moves the leaves in: between two of them an unchanged picture is kept.
const SWAY: f64 = 8.0;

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

/// The scene of the street.
pub(crate) struct Street {
    town: Arc<Town>,
    /// The map whose colours the palettes are of: the map as it was at the last change near the picture.
    painted: Arc<Town>,
    /// Its own styles, and those of the picture that is shown: while the view turns it is a plainer one.
    styles: Arc<Styles>,
    worn: Arc<Styles>,
    /// How it is seen to the north, by the size of the screen, and the way the watcher wants to look.
    ways: Option<Ways>,
    facing: Facing,
    /// The place of the watcher, in metres.
    eye: [f64; 2],
    /// The measure of the picture that is shown, and the picture that will follow it.
    measure: Option<Measure>,
    next: Option<Next>,
    threads: usize,
    /// The make of the trees of a wood.
    detail: f64,
    things: Arc<Vec<Lying>>,
    /// The parts that have left the still picture.
    moved: Arc<BTreeSet<crate::Part>>,
    changes: Changes,
    plan: Scheduler,
    movers: Movers,
    glass: Option<Box<Glass>>,
    steps: Arc<Mutex<Steps>>,
    /// The place the last picture looked at.
    drawn: Option<Centre>,
    frame: Vec<u32>,
    live: [f64; 2],
    /// What `frame` was drawn of, and how often it was drawn.
    kept: Option<scene::Look>,
    live_draws: u64,
    /// The street through the watcher's eyes, in a talk face to face.
    meeting: meeting::Meeting,
}

impl crate::Setting {
    /// What stands on the street so many metres round a spot, with the ground, as a world of solids at an hour of a
    /// season: for tests and tools.
    pub fn street_world(&self, at: Spot, by: f64, hour: f64, season: crate::Season) -> solid::World {
        let [x, _, z] = self.metres(at);
        let street = &self.street;
        let ground = reach::Ground { rect: [x - by, z - by, x + by, z + by], way: solid::math::ry(0.0) };
        let light = solid::Light::of(&solid::Moment { hour, ..solid::Moment::default() });
        let mut reach = reach::Reach::of(ground, true, &[light.dir], light.night > 0.02);
        let ask = build::Ask { town: &street.town, things: &street.things, moved: &street.moved, season, detail: street.detail, hour, ground: true, threads: street.threads.max(1) };
        Arc::unwrap_or_clone(build::build(&ask, &mut build::Cache::default(), &mut reach).world)
    }
    /// The street as a talk through these eyes builds it for a picture of this size: for tests and tools.
    pub fn street_seen(&self, eye: &crate::Eye, size: [usize; 2], hour: f64, season: crate::Season) -> solid::World {
        let street = &self.street;
        let (ground, seen) = meeting::before(eye, size);
        let light = solid::Light::of(&solid::Moment { hour, ..solid::Moment::default() });
        let mut reach = reach::Reach::of(ground, true, &[light.dir], light.night > 0.02).before(seen);
        let ask = build::Ask { town: &street.town, things: &street.things, moved: &street.moved, season, detail: street.detail, hour, ground: true, threads: street.threads.max(1) };
        Arc::unwrap_or_clone(build::build(&ask, &mut build::Cache::default(), &mut reach).world)
    }
    /// How often the street has drawn what moves anew, rather than given the last picture again: for tests.
    #[doc(hidden)]
    pub fn live_draws(&self) -> u64 {
        self.street.live_draws
    }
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
    /// What moves is drawn in another style; the pieces that are drawn stay, so the still layer must not have changed.
    pub fn dress(&mut self, styling: &mut Styling) {
        self.styles = Arc::new(styles_of(styling));
        self.next = None;
        let Some(m) = &self.measure else { return };
        let ways = Ways::of(land::tile_m(&self.town), &self.styles, m.w, m.h);
        self.worn = if m.point == ways.full.measure.point { &ways.full } else { &ways.quick }.styles.clone();
        self.ways = Some(ways);
        let mut glass = Glass::new(m, &self.worn);
        if let Some(shine) = self.glass.take().and_then(|old| old.shine) {
            glass.light(shine);
        }
        (self.glass, self.kept) = (Some(Box::new(glass)), None);
    }
    /// The scene, and who draws for it on the painter's thread.
    pub fn new(town: Arc<Town>, mut styling: Styling) -> (Street, Maker) {
        let (send, answers) = channel();
        let steps = Arc::<Mutex<Steps>>::default();
        let maker = Maker::new(send, steps.clone());
        let styles = Arc::new(styles_of(&mut styling));
        let street = Street {
            painted: town.clone(),
            town,
            worn: styles.clone(),
            styles,
            ways: None,
            facing: Facing::default(),
            eye: [0.0; 2],
            measure: None,
            next: None,
            threads: 1,
            detail: stand::WOOD_DETAIL,
            things: Arc::default(),
            moved: Arc::default(),
            changes: Changes::default(),
            plan: Scheduler::new(answers),
            movers: Movers::default(),
            glass: None,
            steps,
            drawn: None,
            frame: Vec::new(),
            live: [0.0; 2],
            kept: None,
            live_draws: 0,
            meeting: meeting::Meeting::default(),
        };
        (street, maker)
    }
    /// The watcher looks through these eyes from now on (`Setting::meet`), or from above again.
    pub fn meet(&mut self, eye: Option<crate::Eye>) {
        self.meeting.eye = eye;
    }
    /// How long the steps of the last pictures took.
    pub fn times(&self) -> Times {
        let s = *self.steps.lock().unwrap_or_else(PoisonError::into_inner);
        Times { build: s.build, maps: s.maps, still: s.still, live: self.live[0], compose: self.live[1], triangles: s.triangles }
    }
    /// Sets the make of the trees of a wood, 1 for the full one; everything is drawn anew.
    pub fn detail(&mut self, detail: f64) {
        if detail != self.detail {
            self.detail = detail;
            self.changes.anew();
        }
    }
    /// About how many bytes the pieces, the view over them and the world on the painter's thread take.
    pub fn bytes(&self) -> usize {
        let world = self.steps.lock().unwrap_or_else(PoisonError::into_inner).bytes;
        let old = self.glass.iter().flat_map(|g| &g.laid).filter(|(id, p)| self.plan.pieces.get(*id).is_none_or(|q| !Arc::ptr_eq(p, q)));
        let pieces = self.plan.pieces.values().chain(old.map(|p| p.1)).map(|p| p.bytes()).sum::<usize>();
        let bares = self.plan.bares.values().map(|b| b.under.len() * 4).sum::<usize>();
        pieces + bares + self.glass.as_ref().map_or(0, |g| g.bytes()) + world
    }
    /// How many pieces of the last picture were not drawn yet; one more while there is no light for who walks there.
    pub fn gaps(&self) -> usize {
        let (Some(m), Some(at), Some(glass)) = (&self.measure, self.drawn, &self.glass) else { return 1 };
        each(m.pieces(m.seen(at))).filter(|id| !glass.laid.contains_key(id)).count() + usize::from(glass.shine.is_none())
    }
    /// The map has changed at these tiles; the houses are the same.
    pub fn turn(&mut self, town: Arc<Town>, tiles: &[world::Pos]) {
        let season = self.plan.last.map_or(Default::default(), |k| k.season);
        let mut near = false;
        for (at, size, shades) in stand::changes(&self.town, &town, tiles, season, self.detail) {
            near |= self.change(at, size, shades);
        }
        self.town = town;
        // Colours taken from the scene move with what stands in it: with them every piece is another one, as in a
        // street that starts on this map. A change far away leaves the colours as they are.
        if near {
            self.painted = self.town.clone();
            if self.styles.palettes[0].from == PaletteUse::Scene {
                self.changes.everywhere();
            }
        }
        self.changes.commit();
    }

    /// The watcher is, or will be, here at this moment.
    fn stand(&mut self, eye: Spot, moment: &Moment) {
        self.plan.at(moment);
        let [x, _, z] = self.town.metres(eye);
        self.eye = [x, z];
        let Some(m) = &self.measure else { return };
        self.plan.walk(m, m.centre(x, z));
    }
    /// Something has changed at a place of the ground, so wide and so high: the pieces that show it or its shadow, in
    /// the light before or after, have to be drawn anew. Far away nothing is drawn yet. `shades`: it changes what throws
    /// shadows on those who walk there, or a lamp. False when it is too far to be seen.
    fn change(&mut self, [x, z]: [f64; 2], [wide, tall]: [f64; 2], shades: bool) -> bool {
        let (Some(m), Some(key)) = (&self.measure, &self.plan.last) else {
            self.changes.everywhere();
            return true;
        };
        let light = Light::of(&key.light());
        // all as it lies before the camera
        let way = m.way();
        let (dir, [x, _, z]) = (app(&way, light.dir), app(&way, [x, 0.0, z]));
        let wide = wide * (way[0][0].abs() + way[0][2].abs());
        let [dx, dz] = [dir[0], dir[2]].map(|d| -d / dir[1].max(0.1) * tall);
        let (x0, x1, z0, z1) = (x - wide + dx.min(0.0), x + wide + dx.max(0.0), z - wide - tall + dz.min(0.0), z + wide + dz.max(0.0));
        let on = |v: f64, by: f64| ((v * by).floor() as i64).div_euclid(m.point);
        let ids = m.pieces([on(x0, m.across), on(z0, m.down), on(x1, m.across), on(z1, m.down)]);
        if !meet(&ids, &wider(m.pieces(m.seen(self.plan.now)), 5)) {
            return false;
        }
        self.changes.record(ids, shades);
        true
    }
    /// Where a loose thing of the street lies on the ground.
    fn lies(&self, all: &[Lying], t: &Lying) -> Option<[f64; 2]> {
        match foot(all, t)?.0 {
            Lies::Tile(p) => Some(land::middle(&self.town, p)),
            Lies::Floor(s) => Some(self.town.metres(s)).map(|p| [p[0], p[2]]),
            _ => None,
        }
    }

    /// Lays the pieces that have come. `keep`: nothing is drawn after this.
    fn settle(&mut self, hurry: bool, keep: bool) {
        let (Some(m), Some(glass)) = (&self.measure, &mut self.glass) else { return };
        self.plan.settle(m, glass, &self.changes, hurry, keep);
    }
    /// The view, the measure and the first point of the screen of the last picture.
    fn last(&self) -> Option<(&Glass, &Measure, [i64; 2])> {
        let m = self.measure.as_ref()?;
        Some((self.glass.as_ref()?, m, m.corner(self.drawn?)))
    }
}
