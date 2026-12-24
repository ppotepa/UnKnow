//! A building from the inside: the level the watcher is on as a world of solids, seen by the set camera of the part of
//! the room they stand in. Its still pictures are drawn in parts and kept while the watcher is in the building.

mod cameras;
mod furnish;
mod level;
mod stage;

use crate::frame::Frame;
use crate::plan::{house_of, House, Town};
use crate::{Floor, Lying, Moment, Part, Pick, Scene, Spot};
use cameras::{shot_at, shots, Shot};
use level::{Level, States, What, BASE};
use solid::{Styles, Styling, ViewKind, World, V3};
use stage::Stage;
use std::sync::Arc;
use std::time::{Duration, Instant};
use world::built::Cell;
use kernel::PlaceId;

/// So many pictures are kept, on so many stages.
const PICTURES: usize = 12;
const STAGES: usize = 4;
/// A change of the hour by less does not ask for another picture.
const QUARTER: f64 = 0.25;
/// So many levels are kept ready.
const LEVELS: usize = 6;

/// A level with its cameras.
struct Room {
    level: Arc<Level>,
    shots: Vec<Shot>,
}
/// A picture that is asked for.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Wish {
    place: PlaceId,
    nr: i8,
    shot: usize,
    light: solid::Moment,
}

/// The scene of a building.
pub(crate) struct Inside {
    town: Arc<Town>,
    styles: Styles,
    size: (usize, usize),
    lying: Vec<Lying>,
    states: States,
    houses: Vec<Arc<House>>,
    rooms: Vec<Room>,
    /// The one shown last is the last.
    stages: Vec<Stage>,
    now: Option<Wish>,
    ahead: Option<Wish>,
    /// The picture shown until the present one is drawn: its stage's level, light and still word, and its shot.
    shown: Option<(Wish, String)>,
    clock: u64,
    frame: Vec<u8>,
    /// What the last picture is asked with, and the level it shows.
    last: Option<(Frame, Arc<Level>)>,
}

/// Whether two hours are nearer than a quarter to each other.
fn near(a: f64, b: f64) -> bool {
    let d = (a - b).abs();
    d.min(24.0 - d) < QUARTER
}

impl Inside {
    pub fn new(town: Arc<Town>, mut styling: Styling) -> Inside {
        let styles = Styles::of(&mut styling, ViewKind::Room);
        Inside { town, styles, size: (0, 0), lying: Vec::new(), states: States::new(), houses: Vec::new(), rooms: Vec::new(), stages: Vec::new(), now: None, ahead: None, shown: None, clock: 0, frame: Vec::new(), last: None }
    }
    /// The level of a building with its cameras, made when it is first asked for.
    fn room(&mut self, place: PlaceId, nr: i8) -> Option<&Room> {
        if let Some(i) = self.rooms.iter().position(|r| r.level.place == place && r.level.nr == nr) {
            let r = self.rooms.remove(i);
            self.rooms.push(r);
            return self.rooms.last();
        }
        let house = match self.houses.iter().find(|h| h.place == place) {
            Some(h) => h.clone(),
            None => {
                let h = Arc::new(house_of(&self.town, place)?);
                if self.houses.len() >= LEVELS {
                    self.houses.remove(0);
                }
                self.houses.push(h.clone());
                h
            }
        };
        let level = Level::new(&self.town, house, nr, &self.lying)?;
        let shots = shots(&self.town, &level);
        if self.rooms.len() >= LEVELS {
            self.rooms.remove(0);
        }
        self.rooms.push(Room { level: Arc::new(level), shots });
        self.rooms.last()
    }
    /// The light a moment is shown in: that of a picture there is, when the hour is near enough.
    fn light(&self, moment: &Moment) -> solid::Moment {
        let m = moment.light();
        let same = |l: &solid::Moment| l.weather == m.weather && l.haze == m.haze && near(l.hour, m.hour);
        let now = self.now.map(|w| w.light).into_iter().chain(self.ahead.map(|w| w.light));
        now.chain(self.stages.iter().map(|s| s.moment)).find(|l| same(l)).unwrap_or(m)
    }
    /// The picture a watcher at a spot sees.
    fn wish(&mut self, eye: Spot, moment: &Moment) -> Option<Wish> {
        let Floor::In { place, level: nr } = eye.floor else { return None };
        // under the ground it is always night
        let light = if nr < 0 { solid::Moment { hour: 0.0, ..solid::Moment::default() } } else { self.light(moment) };
        let before = self.now.filter(|w| w.place == place && w.nr == nr).map(|w| w.shot);
        let shot = shot_at(&self.room(place, nr)?.shots, Cell::of(eye.x, eye.y), before)?;
        Some(Wish { place, nr, shot, light })
    }
    /// The stage a picture belongs to, if it was begun; it must have this still word.
    fn stage(&self, wish: &Wish, still: &str) -> Option<usize> {
        let light = |s: &Stage| s.moment == wish.light || solid::Light::of(&s.moment) == solid::Light::of(&wish.light) && s.moment.weather == wish.light.weather;
        self.stages.iter().position(|s| s.level.place == wish.place && s.level.nr == wish.nr && s.still == still && light(s))
    }
    fn still(&self, wish: &Wish) -> Option<String> {
        let r = self.rooms.iter().find(|r| r.level.place == wish.place && r.level.nr == wish.nr)?;
        Some(r.level.still_key(&self.states))
    }
    /// How much of a picture is drawn.
    fn done(&self, wish: &Wish) -> f64 {
        let stage = self.still(wish).and_then(|still| self.stage(wish, &still));
        stage.map_or(0.0, |i| self.stages[i].done(wish.shot))
    }
    /// Draws on at a picture until the time is over.
    fn draw_on(&mut self, wish: &Wish, until: Instant) -> f64 {
        self.clock += 1;
        let (size, clock) = (self.size, self.clock);
        if size.0 * size.1 == 0 || self.room(wish.place, wish.nr).is_none() {
            return 0.0;
        }
        let Some(still) = self.still(wish) else { return 0.0 };
        let Some(room) = self.rooms.iter().find(|r| r.level.place == wish.place && r.level.nr == wish.nr) else { return 0.0 };
        let Some(camera) = room.shots.get(wish.shot).map(|s| s.camera.clone()) else { return 0.0 };
        let i = match self.stage(wish, &still) {
            Some(i) => i,
            None => {
                let stage = Stage::new(room.level.clone(), &self.states, wish.light, size);
                self.make_room();
                self.stages.push(stage);
                self.stages.len() - 1
            }
        };
        let s = &mut self.stages[i];
        if s.done(wish.shot) >= 1.0 {
            return 1.0;
        }
        s.show(wish.shot, &camera, &self.styles, clock);
        let done = s.work(until);
        self.forget();
        done
    }
    /// The stage of the picture that is shown.
    fn shown_at(&self) -> Option<usize> {
        self.shown.as_ref().and_then(|(wish, still)| self.stage(wish, still))
    }
    /// Lets the stage go that was used the longest ago when there are too many; not the one that is shown.
    fn make_room(&mut self) {
        while self.stages.len() >= STAGES {
            let keep = self.shown_at();
            let last = |s: &Stage| s.last();
            let Some(i) = (0..self.stages.len()).filter(|i| Some(*i) != keep).min_by_key(|i| last(&self.stages[*i])) else { return };
            self.stages.remove(i);
        }
    }
    /// Lets the pictures go that were asked for the longest ago when there are too many.
    fn forget(&mut self) {
        while self.stages.iter().map(Stage::len).sum::<usize>() > PICTURES {
            let keep = self.shown_at();
            let shot = self.shown.as_ref().map(|(w, _)| w.shot);
            let oldest = self.stages.iter().enumerate().filter_map(|(i, s)| s.oldest(shot.filter(|_| keep == Some(i))).map(|(used, shot)| (used, i, shot))).min();
            let Some((_, i, shot)) = oldest else { return };
            self.stages[i].drop_shot(shot);
            if self.stages[i].len() == 0 {
                self.stages.remove(i);
            }
        }
    }
    /// The cameras of a level: the room, its zone and the camera of each.
    pub fn cameras(&mut self, place: PlaceId, nr: i8) -> Vec<crate::Set> {
        let shots = self.room(place, nr).map(|r| r.shots.clone()).unwrap_or_default();
        shots.into_iter().map(|s| crate::Set { room: s.room, zone: s.zone, camera: s.camera }).collect()
    }
    /// The still world of a level with everything shut.
    pub fn world(&mut self, place: PlaceId, nr: i8) -> Option<World> {
        let level = self.room(place, nr)?.level.clone();
        Some(level.still(&self.states))
    }
    /// What a thing of the world that `world` gave is.
    pub fn named(&mut self, place: PlaceId, nr: i8, thing: i32) -> Option<Pick> {
        self.room(place, nr)?.level.pick(thing, "")
    }
}

impl Scene for Inside {
    fn size(&mut self, w: usize, h: usize, _threads: usize) {
        if self.size != (w, h) {
            self.size = (w, h);
            self.stages.clear();
            (self.shown, self.last) = (None, None);
            self.frame = vec![0; w * h * 4];
        }
    }
    fn lay(&mut self, things: &[Lying]) {
        if self.lying == things {
            return;
        }
        self.lying = things.to_vec();
        for r in &mut self.rooms {
            let mut level = (*r.level).clone();
            level.lay(&self.town, things);
            r.level = Arc::new(level);
        }
    }
    fn part(&mut self, part: Part, open: f64, burning: bool) {
        self.states.insert(part, (open.clamp(0.0, 1.0), burning));
    }
    fn watch(&mut self, eye: Spot, moment: &Moment) -> bool {
        let wish = self.wish(eye, moment);
        // a building that is left takes its pictures along, but for the one still on the screen
        if let Some(w) = wish.filter(|w| self.now.is_some_and(|n| n.place != w.place)) {
            let shown = self.shown_at();
            let mut n = 0;
            self.stages.retain(|s| {
                n += 1;
                s.level.place == w.place || shown == Some(n - 1)
            });
        }
        let cut = match (self.now, wish) {
            (Some(a), Some(b)) => (a.place, a.nr, a.shot) != (b.place, b.nr, b.shot),
            (a, b) => a.is_some() != b.is_some(),
        };
        self.now = wish;
        if self.ahead == wish {
            self.ahead = None;
        }
        cut
    }
    fn leave(&mut self) {
        if let Some(gone) = self.now.take() {
            self.stages.retain(|s| s.level.place != gone.place);
            (self.shown, self.last) = (None, None);
        }
    }
    fn prepare(&mut self, eye: Spot, moment: &Moment) {
        self.ahead = self.wish(eye, moment);
    }
    fn ready(&self) -> f64 {
        self.now.map_or(0.0, |w| self.done(&w))
    }
    fn work(&mut self, budget_ms: f64) -> f64 {
        let until = Instant::now() + Duration::from_secs_f64(budget_ms.max(0.0) / 1000.0);
        let done = self.now.map_or(0.0, |w| self.draw_on(&w, until));
        if let Some(w) = self.ahead.filter(|_| (done >= 1.0 || self.now.is_none()) && Instant::now() < until) {
            if self.draw_on(&w, until) >= 1.0 {
                self.ahead = None;
            }
        }
        done
    }
    fn draw(&mut self, folk: Option<Arc<World>>, clock: f64) -> &[u8] {
        if let Some((w, still)) = self.now.and_then(|w| Some((w, self.still(&w)?))) {
            if self.stage(&w, &still).is_some_and(|i| self.stages[i].done(w.shot) >= 1.0) {
                self.shown = Some((w, still));
            }
        }
        let Some(i) = self.shown_at() else {
            // nothing is drawn yet
            self.frame.fill(0);
            self.last = None;
            return &self.frame;
        };
        let shot = self.shown.as_ref().map_or(0, |(w, _)| w.shot);
        self.clock += 1;
        let s = &mut self.stages[i];
        if s.done(shot) < 1.0 {
            return &self.frame;
        }
        s.show(shot, &solid::Camera::default(), &self.styles, self.clock);
        // the people come first: they get the shadows of the lamps
        let mut movers = folk.map_or_else(World::new, Arc::unwrap_or_clone);
        s.level.live(&self.states, clock, &mut movers);
        self.frame = s.draw(movers, clock);
        self.last = Some((Frame::of(&s.view), s.level.clone()));
        &self.frame
    }
    fn see(&self, p: V3) -> Option<[f64; 2]> {
        self.last.as_ref()?.0.see(p)
    }
    fn pick(&self, x: f64, y: f64) -> Option<Pick> {
        let (frame, level) = self.last.as_ref()?;
        let hit = frame.at(x, y)?;
        if hit.moving && hit.thing < BASE {
            return u32::try_from(hit.thing).ok().map(Pick::Person);
        }
        level.pick(hit.thing, &hit.part).or_else(|| {
            // a floor is where the line of sight meets its height
            let floor = level.house.floor(level.nr);
            let on = hit.ground || level.is_shell(hit.thing) && (hit.place[1] - floor).abs() < 0.06;
            let (x, y) = self.town.units(frame.floor_at(x, y, floor).filter(|_| on)?);
            let c = Cell::of(x, y);
            let plan = self.town.level(level.place, level.nr)?;
            plan.floor(c).then_some(Pick::Floor(Spot { floor: Floor::In { place: level.place, level: level.nr }, x, y }))
        })
    }
    fn runs(&self, picks: &[Pick]) -> Vec<(u32, u32, u32)> {
        let Some((frame, level)) = &self.last else { return Vec::new() };
        frame.runs(|thing, part, moving| picks.iter().any(|pick| shows(level, pick, thing, part, moving)))
    }
    fn last(&self) -> Option<(&Frame, [f64; 2])> {
        self.last.as_ref().map(|(frame, _)| (frame, [0.0; 2]))
    }
    fn extent(&self, pick: &Pick) -> Option<[V3; 2]> {
        let (frame, level) = self.last.as_ref()?;
        frame.extent(|thing, part, moving| shows(level, pick, thing, part, moving))
    }
    fn looking(&self) -> Option<crate::Looking> {
        let wish = self.now.filter(|w| self.done(w) >= 1.0).or(self.shown.as_ref().map(|(w, _)| *w))?;
        let room = self.rooms.iter().find(|r| r.level.place == wish.place && r.level.nr == wish.nr)?;
        let shot = room.shots.get(wish.shot)?;
        Some(crate::Looking { nr: wish.shot, of: room.shots.len(), room: shot.room, eye: shot.camera.eye? })
    }
}

/// Whether a thing of the worlds of a level, or a part of one, is what `pick` names.
fn shows(level: &Level, pick: &Pick, thing: i32, part: &str, moving: bool) -> bool {
    match pick {
        Pick::Person(id) => moving && thing < BASE && u32::try_from(thing) == Ok(*id),
        // a thing with all its parts, or one of its parts
        Pick::Fixture { place, level: nr, fixture, part: wanted } => {
            level.place == *place && level.what(thing) == Some(&What::Fixture { level: *nr, fixture: *fixture }) && (wanted.is_empty() || wanted == part)
        }
        Pick::Thing(_) | Pick::Door { .. } => thing >= BASE && level.pick(thing, part).as_ref() == Some(pick),
        Pick::Tile(_) | Pick::Floor(_) => false,
    }
}
