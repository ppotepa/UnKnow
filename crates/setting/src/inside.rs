//! A building from the inside: the level the watcher is on as a world of solids, seen by the set camera of the part of
//! the room they stand in. The still pictures are drawn on the painter's thread (`maker`), those of the cameras near by
//! ahead; here the finished ones are kept, one is shown, and what moves is drawn over it.

mod cameras;
pub(crate) mod furnish;
mod level;
mod maker;
mod rooms;

use crate::frame::Frame;
use crate::plan::Town;
use crate::worker::Spares;
use crate::{Floor, Lying, Moment, Part, Pick, Scene, Spot, Work};
use cameras::shot_at;
use kernel::PlaceId;
use level::{Level, States, What, BASE};
use maker::{alike, Answer, Drawn, Name, Want, Who};
pub(crate) use maker::{Maker, Wish as InsideWish};
use rooms::{lying_on, Room, Rooms};
use solid::{Styles, Styling, ViewKind, World, V3};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use world::built::Cell;

/// So many pictures are kept, and of so many cameras nearest to the watcher they are drawn ahead.
const PICTURES: usize = 9;
const NEAR: usize = 5;
/// A change of the hour by less does not ask for another picture.
const QUARTER: f64 = 0.25;

/// Where somebody stands in a building, and the light they are in.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Stand {
    place: PlaceId,
    nr: i8,
    cell: Cell,
    /// The camera, once those of the level are known.
    shot: Option<usize>,
    light: solid::Moment,
}

/// The scene of a building.
pub(crate) struct Inside {
    styles: Arc<Styles>,
    size: (usize, usize),
    threads: usize,
    lying: Arc<Vec<Lying>>,
    states: Arc<States>,
    rooms: Rooms,
    /// The finished pictures, the one asked for last at the end.
    pictures: Vec<Drawn>,
    now: Option<Stand>,
    ahead: Option<Stand>,
    /// The picture that was drawn last is the last picture.
    shown: Option<Name>,
    answers: Receiver<Answer>,
    got: u64,
    asked: Option<Arc<InsideWish>>,
    spares: Spares,
    frame: Vec<u8>,
}

/// Whether two hours are nearer than a quarter to each other.
fn near(a: f64, b: f64) -> bool {
    let d = (a - b).abs();
    d.min(24.0 - d) < QUARTER
}

impl Inside {
    /// The scene, and who draws for it on the painter's thread.
    pub fn new(town: Arc<Town>, mut styling: Styling) -> (Inside, Maker) {
        let (send, answers) = channel();
        let spares = Spares::default();
        let maker = Maker::new(town.clone(), send, spares.clone());
        let inside = Inside {
            styles: Arc::new(Styles::of(&mut styling, ViewKind::Room)),
            size: (0, 0),
            threads: 1,
            lying: Arc::default(),
            states: Arc::default(),
            rooms: Rooms::new(town),
            pictures: Vec::new(),
            now: None,
            ahead: None,
            shown: None,
            answers,
            got: 0,
            asked: None,
            spares,
            frame: Vec::new(),
        };
        (inside, maker)
    }
    /// The light a moment is shown in: that of a picture there is, when the hour is near enough.
    fn light(&self, moment: &Moment) -> solid::Moment {
        let m = moment.light();
        let same = |l: &solid::Moment| l.weather == m.weather && l.haze == m.haze && near(l.hour, m.hour);
        let now = self.now.map(|w| w.light).into_iter().chain(self.ahead.map(|w| w.light));
        now.chain(self.pictures.iter().map(|p| p.name.light)).find(same).unwrap_or(m)
    }
    /// Where a watcher at a spot stands.
    fn stand(&self, eye: Spot, moment: &Moment) -> Option<Stand> {
        let Floor::In { place, level: nr } = eye.floor else { return None };
        self.rooms.town.level(place, nr)?;
        // under the ground it is always night
        let light = if nr < 0 { solid::Moment { hour: 0.0, ..solid::Moment::default() } } else { self.light(moment) };
        let before = self.now.filter(|w| w.place == place && w.nr == nr).and_then(|w| w.shot);
        let cell = Cell::of(eye.x, eye.y);
        let shot = self.rooms.find(place, nr).and_then(|r| shot_at(&r.shots, cell, before));
        Some(Stand { place, nr, cell, shot, light })
    }
    /// The name of the picture that somebody would see; `None` until what stands on their level is known.
    fn name(&self, s: &Stand) -> Option<Name> {
        let room = self.rooms.find(s.place, s.nr).filter(|r| r.lying == lying_on(&self.lying, s.place, s.nr))?;
        Some(Name { place: s.place, nr: s.nr, shot: s.shot?, light: s.light, still: room.level.still_key(&self.states) })
    }
    fn have(&self, s: &Stand) -> Option<usize> {
        let name = self.name(s)?;
        self.pictures.iter().position(|p| p.name.is(&name))
    }
    /// The picture to show: the one wanted, else the last one of its camera, else the one that is shown.
    fn best(&self) -> Option<usize> {
        let of = |s: &Stand| self.have(s).or_else(|| self.pictures.iter().rposition(|p| (p.name.place, p.name.nr, Some(p.name.shot)) == (s.place, s.nr, s.shot)));
        let shown = || self.shown.as_ref().and_then(|n| self.pictures.iter().position(|p| p.name.is(n)));
        self.now.as_ref().and_then(of).or_else(shown)
    }
    /// What should be drawn, the first thing first.
    fn wants(&self) -> Vec<Want> {
        let of = |s: &Stand| Want { place: s.place, nr: s.nr, who: s.shot.map_or(Who::At(s.cell), Who::Shot), light: s.light };
        let mut out: Vec<Want> = self.now.iter().chain(&self.ahead).map(of).collect();
        // then the cameras whose zones are the nearest
        if let Some((s, room)) = self.now.as_ref().and_then(|s| Some((s, self.rooms.find(s.place, s.nr)?))) {
            let far = |n: usize| {
                let (z, c) = (&room.shots[n].zone, s.cell);
                (z.x0 - c.x).max(c.x - z.x1 + 1).max(0) + (z.y0 - c.y).max(c.y - z.y1 + 1).max(0)
            };
            let mut all: Vec<usize> = (0..room.shots.len()).filter(|n| Some(*n) != s.shot).collect();
            all.sort_by_key(|n| far(*n));
            out.extend(all.into_iter().take(NEAR).map(|n| Want { who: Who::Shot(n), ..of(s) }));
        }
        out
    }
    /// Lets pictures go: those of other lights of a camera, and the oldest when there are too many. What would be asked
    /// for again at once is kept.
    fn forget(&mut self) {
        let (shown, wants) = (self.best(), self.wants());
        let keep = |p: &Name| self.shown.as_ref().is_some_and(|n| n.is(p));
        let wanted = |p: &Name| wants.iter().any(|w| (w.place, w.nr, w.who) == (p.place, p.nr, Who::Shot(p.shot)));
        let mut n = 0;
        let mut gone = Vec::new();
        for i in 0..self.pictures.len() {
            let name = &self.pictures[i].name;
            let newer = self.pictures[i + 1..].iter().any(|p| (p.name.place, p.name.nr, p.name.shot) == (name.place, name.nr, name.shot));
            if !keep(name) && Some(i) != shown && (newer || self.pictures.len() - n > PICTURES && !wanted(name)) {
                gone.push(i);
                n += 1;
            }
        }
        for i in gone.into_iter().rev() {
            let old = self.pictures.remove(i);
            self.spares.put(old.view);
        }
    }
    /// The present level, made here when the painter has not yet.
    fn room(&mut self, place: PlaceId, nr: i8) -> Option<Arc<Room>> {
        self.rooms.make(place, nr, lying_on(&self.lying, place, nr))
    }
    /// The cameras of a level: the room, its zone and the camera of each.
    pub fn cameras(&mut self, place: PlaceId, nr: i8) -> Vec<crate::Set> {
        let shots = self.room(place, nr).map(|r| r.shots.clone()).unwrap_or_default();
        shots.iter().map(|s| crate::Set { room: s.room, zone: s.zone, camera: s.camera.clone() }).collect()
    }
    /// The still world of a level with everything shut.
    pub fn world(&mut self, place: PlaceId, nr: i8) -> Option<World> {
        Some(self.room(place, nr)?.level.still(&self.states))
    }
    /// What a thing of the world that `world` gave is.
    pub fn named(&mut self, place: PlaceId, nr: i8, thing: i32) -> Option<Pick> {
        self.room(place, nr)?.level.pick(thing, "")
    }
    /// About how many bytes the pictures take; the maps of the light are shared by those of a level, and counted once.
    pub fn bytes(&self) -> usize {
        let mut levels: Vec<&Name> = Vec::new();
        let mut sum = 0;
        for p in &self.pictures {
            let [layers, maps] = p.view.bytes();
            let near = p.view.sight.near_map.key.len() * 4;
            sum += layers + near;
            if !levels.iter().any(|n| (n.place, n.nr) == (p.name.place, p.name.nr) && alike(&n.light, &p.name.light)) {
                levels.push(&p.name);
                sum += maps - near;
            }
        }
        sum
    }
    /// Whether the last picture was that of the present camera, in whatever light.
    pub fn shows(&self) -> bool {
        self.shown.as_ref().zip(self.now.as_ref()).is_some_and(|(n, s)| (n.place, n.nr, Some(n.shot)) == (s.place, s.nr, s.shot))
    }
    /// The last picture and what it is asked with.
    fn last(&self) -> Option<(&Drawn, Frame<'_>)> {
        let shown = self.shown.as_ref()?;
        let p = self.pictures.iter().find(|p| p.name.is(shown))?;
        Some((p, Frame::of(&p.view)))
    }
}

impl Scene for Inside {
    fn size(&mut self, w: usize, h: usize, threads: usize) {
        self.threads = threads;
        if self.size != (w, h) {
            self.size = (w, h);
            (self.shown, self.asked) = (None, None);
            self.pictures.clear();
            self.frame = vec![0; w * h * 4];
        }
    }
    fn lay(&mut self, things: &[Lying]) {
        if *self.lying != things {
            self.lying = Arc::new(things.to_vec());
        }
    }
    fn part(&mut self, part: Part, open: f64, burning: bool) {
        let state = (open.clamp(0.0, 1.0), burning);
        if self.states.get(&part) != Some(&state) {
            Arc::make_mut(&mut self.states).insert(part, state);
        }
    }
    fn watch(&mut self, eye: Spot, moment: &Moment) -> bool {
        let stand = self.stand(eye, moment);
        let cut = match (self.now, stand) {
            // that the cameras of the level have become known is no cut
            (Some(a), Some(b)) => (a.place, a.nr) != (b.place, b.nr) || a.shot.is_some() && a.shot != b.shot,
            (a, b) => a.is_some() != b.is_some(),
        };
        self.now = stand;
        if self.ahead.zip(stand).is_some_and(|(a, b)| (a.place, a.nr) == (b.place, b.nr)) {
            self.ahead = None;
        }
        cut
    }
    fn leave(&mut self) {
        if let Some(gone) = self.now.take() {
            let (out, keep) = std::mem::take(&mut self.pictures).into_iter().partition(|p| p.name.place == gone.place);
            self.pictures = keep;
            Vec::into_iter(out).for_each(|p| self.spares.put(p.view));
            self.shown = None;
        }
    }
    fn prepare(&mut self, eye: Spot, moment: &Moment) {
        self.ahead = self.stand(eye, moment);
    }
    fn ready(&self) -> f64 {
        let done = self.now.as_ref().is_some_and(|s| self.have(s).is_some());
        f64::from(u8::from(done))
    }
    fn waits(&self) -> bool {
        self.ahead.as_ref().is_some_and(|s| self.have(s).is_none())
    }
    fn take(&mut self, _hurry: bool) {
        let mut news = false;
        for answer in self.answers.try_iter() {
            (self.got, news) = (self.got + 1, true);
            match answer {
                Answer::Room(room) => self.rooms.keep(room),
                // one drawn for another size is late
                Answer::Drawn(d) if (d.view.bw, d.view.bh) == self.size => self.pictures.push(*d),
                Answer::Drawn(_) => {}
            }
        }
        if !news {
            return;
        }
        // the cameras of a level may have become known
        for s in [&mut self.now, &mut self.ahead].into_iter().flatten().filter(|s| s.shot.is_none()) {
            s.shot = self.rooms.find(s.place, s.nr).and_then(|r| shot_at(&r.shots, s.cell, None));
        }
        self.forget();
    }
    fn wish(&mut self) -> Option<Work> {
        if self.size.0 * self.size.1 == 0 || self.now.is_none() && self.ahead.is_none() {
            return None;
        }
        let wants = self.wants();
        let same = |w: &InsideWish| w.got == self.got && w.wants == wants && w.size == self.size && w.threads == crate::shared(self.threads)[0] && Arc::ptr_eq(&w.lying, &self.lying) && w.states == self.states;
        if self.asked.as_deref().is_some_and(same) {
            return None;
        }
        let have = self.pictures.iter().map(|p| p.name.clone()).collect();
        let wish = Arc::new(InsideWish { got: self.got, size: self.size, styles: self.styles.clone(), threads: crate::shared(self.threads)[0], lying: self.lying.clone(), states: self.states.clone(), have, wants });
        self.asked = Some(wish.clone());
        Some(Work::Inside(wish))
    }
    fn draw(&mut self, folk: Option<Arc<World>>, clock: f64, threads: usize) -> &[u8] {
        let Some(i) = self.best() else {
            // nothing is drawn yet
            self.frame.fill(0);
            self.shown = None;
            return &self.frame;
        };
        // the one shown last is the last to go
        let mut p = self.pictures.remove(i);
        self.shown = Some(p.name.clone());
        // the people come first: they get the shadows of the lamps
        let mut movers = folk.map_or_else(World::new, Arc::unwrap_or_clone);
        p.level.live(&self.states, clock, &mut movers);
        p.view.threads(threads).draw_live(Some(Arc::new(movers)), clock);
        p.view.compose_into(&mut self.frame);
        self.pictures.push(p);
        &self.frame
    }
    fn see(&self, p: V3) -> Option<[f64; 2]> {
        self.last()?.1.see(p)
    }
    fn pick(&self, x: f64, y: f64) -> Option<Pick> {
        let (drawn, frame) = self.last()?;
        let (level, town) = (&drawn.level, &self.rooms.town);
        let hit = frame.at(x, y)?;
        if hit.moving && hit.thing < BASE {
            return u32::try_from(hit.thing).ok().map(Pick::Person);
        }
        level.pick(hit.thing, &hit.part).or_else(|| {
            // a floor is where the line of sight meets its height
            let floor = level.house.floor(level.nr);
            let on = hit.ground || level.is_shell(hit.thing) && (hit.place[1] - floor).abs() < 0.06;
            let (x, y) = town.units(frame.floor_at(x, y, floor).filter(|_| on)?);
            let c = Cell::of(x, y);
            let plan = town.level(level.place, level.nr)?;
            plan.floor(c).then_some(Pick::Floor(Spot { floor: Floor::In { place: level.place, level: level.nr }, x, y }))
        })
    }
    fn runs(&self, picks: &[Pick]) -> Vec<(u32, u32, u32)> {
        let Some((Drawn { level, .. }, frame)) = self.last() else { return Vec::new() };
        frame.runs(|thing, part, moving| picks.iter().any(|pick| shows(level, pick, thing, part, moving)))
    }
    fn toward(&self, p: V3) -> Option<[f64; 2]> {
        Some(self.last()?.1.toward(p))
    }
    fn level_at(&self, [x, y]: [f64; 2], up: f64) -> Option<(V3, f64)> {
        self.last()?.1.level_at(x, y, up)
    }
    fn before(&self, [x, y]: [f64; 2], board: V3) -> bool {
        self.last().is_some_and(|(_, frame)| frame.before(x, y, board))
    }
    fn extent(&self, pick: &Pick) -> Option<[V3; 2]> {
        let (Drawn { level, .. }, frame) = self.last()?;
        frame.extent(|thing, part, moving| shows(level, pick, thing, part, moving))
    }
    fn looking(&self) -> Option<crate::Looking> {
        let name = &self.pictures[self.best()?].name;
        let shots = &self.rooms.find(name.place, name.nr)?.shots;
        let shot = shots.get(name.shot)?;
        Some(crate::Looking { nr: name.shot, of: shots.len(), room: shot.room, eye: shot.camera.eye? })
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
