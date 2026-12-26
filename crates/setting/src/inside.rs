//! A building from the inside: the level the watcher is on as a world of solids, seen by the set camera of the part of
//! the room they stand in. The still pictures are drawn on the painter's thread (`maker`), those of the cameras near by
//! ahead; here the finished ones are kept, one is shown, and what moves is drawn over it.

mod cameras;
pub(crate) mod furnish;
mod level;
#[cfg(test)]
mod look;
mod maker;
mod rooms;

use crate::frame::Frame;
use crate::plan::Town;
use crate::worker::Spares;
use crate::{Floor, Lying, Moment, Part, Pick, Scene, Spot, Work};
use cameras::shot_at;
use kernel::PlaceId;
use level::{Level, States, What, BASE};
use maker::{Answer, Drawn, Name, Tools, Want, Who};
pub(crate) use maker::{Maker, Wish as InsideWish};
use rooms::{lying_on, Room, Rooms};
use scenery::scene::FLICKER;
use solid::{Styles, Styling, View, ViewKind, World, V3};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use world::built::Cell;

/// Finished pictures, their worlds and their maps of the light take no more bytes than this, unless those wanted now do;
/// and of so many cameras nearest to the watcher they are drawn ahead.
const ROOM: usize = 130 << 20;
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
    /// The eyes they look through in a talk face to face.
    eye: Option<crate::Eye>,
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
    /// The names of the pictures of `now` and `ahead`, kept until what they are made of changes (`rename`).
    now_name: OnceLock<Option<Name>>,
    ahead_name: OnceLock<Option<Name>>,
    /// The picture that was drawn last is the last picture.
    shown: Option<Name>,
    answers: Receiver<Answer>,
    got: u64,
    asked: Option<Arc<InsideWish>>,
    spares: Spares,
    tools: Arc<Mutex<Tools>>,
    /// Who shall not be lost from sight, the watcher first.
    marked: Vec<u32>,
    /// The eyes of the watcher in a talk face to face (`Setting::meet`).
    eye: Option<crate::Eye>,
    frame: Vec<u32>,
    /// What `frame` was drawn from: while all of it is the same, the frame is not drawn again.
    from: Option<From>,
    /// The colours of the people drawn last, for the palette of a talk's picture (`InsideWish::folk`).
    folk: Option<Arc<World>>,
}

/// What a frame of a room is made of, besides the styles and the size: the picture and the answers there were when it
/// was taken, the people, who is marked, the parts that move and the beat of the flames.
struct From {
    name: Name,
    got: u64,
    /// Not held: a world that is nobody else's is taken as it is, not copied.
    folk: Option<Weak<World>>,
    marked: Vec<u32>,
    states: Arc<States>,
    beat: i64,
}

/// Whether two hours are nearer than a quarter to each other.
fn near(a: f64, b: f64) -> bool {
    let d = (a - b).abs();
    d.min(24.0 - d) < QUARTER
}

/// About how many bytes these pictures take, with their worlds and maps: what they share is counted once.
fn taken<'a>(views: impl Iterator<Item = &'a View>) -> usize {
    let (mut shared, mut sum) = (BTreeMap::new(), 0);
    for v in views {
        sum += v.bytes();
        shared.extend(v.maps());
        shared.insert(Arc::as_ptr(&v.sight.world) as usize, v.sight.world.bytes());
    }
    sum + shared.values().sum::<usize>()
}

impl Inside {
    /// The scene, and who draws for it on the painter's thread.
    pub fn new(town: Arc<Town>, mut styling: Styling) -> (Inside, Maker) {
        let (send, answers) = channel();
        let spares = Spares::default();
        let tools = Arc::<Mutex<Tools>>::default();
        let maker = Maker::new(town.clone(), send, spares.clone(), tools.clone());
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
            now_name: OnceLock::new(),
            ahead_name: OnceLock::new(),
            shown: None,
            answers,
            got: 0,
            asked: None,
            spares,
            tools,
            marked: Vec::new(),
            eye: None,
            frame: Vec::new(),
            from: None,
            folk: None,
        };
        (inside, maker)
    }
    /// Other styles: every picture is drawn anew.
    pub fn dress(&mut self, styling: &mut Styling) {
        self.styles = Arc::new(Styles::of(styling, ViewKind::Room));
        self.pictures.clear();
        (self.shown, self.asked) = (None, None);
    }
    /// The light a moment is shown in: that of a picture there is, when the hour is near enough.
    fn light(&self, moment: &Moment) -> solid::Moment {
        let m = moment.light();
        let same = |l: &solid::Moment| l.weather == m.weather && l.haze == m.haze && near(l.hour, m.hour);
        let now = self.now.map(|w| w.light).into_iter().chain(self.ahead.map(|w| w.light));
        now.chain(self.pictures.iter().map(|p| p.name.light)).find(same).unwrap_or(m)
    }
    /// The watcher looks through these eyes from now on, or through the set camera again.
    pub fn meet(&mut self, eye: Option<crate::Eye>) {
        self.eye = eye;
    }
    /// Where a watcher at a spot stands; `own`: the eyes they look through.
    fn stand(&self, eye: Spot, moment: &Moment, own: Option<crate::Eye>) -> Option<Stand> {
        let Floor::In { place, level: nr } = eye.floor else { return None };
        self.rooms.town.level(place, nr)?;
        // under the ground it is always night
        let light = if nr < 0 { solid::Moment { hour: 0.0, ..solid::Moment::default() } } else { self.light(moment) };
        let before = self.now.filter(|w| w.place == place && w.nr == nr).and_then(|w| w.shot);
        let cell = Cell::of(eye.x, eye.y);
        let shot = self.rooms.find(place, nr).and_then(|r| shot_at(&r.shots, cell, before));
        Some(Stand { place, nr, cell, shot, eye: own.filter(|_| shot.is_some()), light })
    }
    /// The name of the picture that somebody would see; `None` until what stands on their level is known.
    fn name(&self, s: &Stand) -> Option<Name> {
        let room = self.rooms.find(s.place, s.nr).filter(|r| r.lying == lying_on(&self.lying, s.place, s.nr))?;
        Some(Name { place: s.place, nr: s.nr, shot: s.shot?, eye: s.eye, light: s.light, still: room.level.still_key(&self.states) })
    }
    fn now_name(&self) -> Option<&Name> {
        self.now_name.get_or_init(|| self.now.as_ref().and_then(|s| self.name(s))).as_ref()
    }
    fn ahead_name(&self) -> Option<&Name> {
        self.ahead_name.get_or_init(|| self.ahead.as_ref().and_then(|s| self.name(s))).as_ref()
    }
    /// What lies, a state, a stand or a level has changed: the names are made anew when next asked for.
    fn rename(&mut self) {
        (self.now_name, self.ahead_name) = (OnceLock::new(), OnceLock::new());
    }
    fn have(&self, name: Option<&Name>) -> Option<usize> {
        let name = name?;
        self.pictures.iter().position(|p| p.name.is(name))
    }
    /// The picture to show: the one wanted, else the last one of its camera (of the same eyes first, then the set one),
    /// else the one that is shown.
    fn best(&self) -> Option<usize> {
        let last = |s: &Stand, eye| self.pictures.iter().rposition(|p| (p.name.place, p.name.nr, Some(p.name.shot), p.name.eye) == (s.place, s.nr, s.shot, eye));
        let of = |s: &Stand| self.have(self.now_name()).or_else(|| last(s, s.eye)).or_else(|| last(s, None));
        let shown = || self.shown.as_ref().and_then(|n| self.pictures.iter().position(|p| p.name.is(n)));
        self.now.as_ref().and_then(of).or_else(shown)
    }
    /// What should be drawn, the first thing first.
    fn wants(&self) -> Vec<Want> {
        let who = |s: &Stand| match (s.shot, s.eye) {
            (Some(n), Some(eye)) => Who::Eye(n, eye),
            (Some(n), None) => Who::Shot(n),
            (None, _) => Who::At(s.cell),
        };
        let of = |s: &Stand| Want { place: s.place, nr: s.nr, who: who(s), light: s.light };
        let mut out: Vec<Want> = self.now.iter().chain(&self.ahead).map(of).collect();
        // the set camera of who talks face to face: its picture is shown the moment the talk ends
        out.extend(self.now.iter().filter(|s| s.eye.is_some()).map(|s| Want { who: Who::Shot(s.shot.unwrap_or(0)), ..of(s) }));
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
    /// Lets pictures go: those of other lights of a camera, and the oldest when all take too much. What would be asked
    /// for again at once is kept.
    fn forget(&mut self) {
        let (shown, wants) = (self.best(), self.wants());
        let keep = |p: &Name| self.shown.as_ref().is_some_and(|n| n.is(p));
        let wanted = |p: &Name| wants.iter().any(|w| (w.place, w.nr, w.who) == (p.place, p.nr, p.eye.map_or(Who::Shot(p.shot), |eye| Who::Eye(p.shot, eye))));
        let mut gone = vec![false; self.pictures.len()];
        for i in 0..self.pictures.len() {
            let name = &self.pictures[i].name;
            let newer = self.pictures[i + 1..].iter().any(|p| (p.name.place, p.name.nr, p.name.shot, p.name.eye) == (name.place, name.nr, name.shot, name.eye));
            // the eyes of a talk that is over are not looked through again
            let newer = newer || name.eye.is_some() && !wanted(name);
            let much = || taken(self.pictures.iter().zip(&gone).filter(|(_, gone)| !**gone).map(|(p, _)| &p.view)) > ROOM;
            gone[i] = !keep(name) && Some(i) != shown && (newer || !wanted(name) && much());
        }
        for i in (0..gone.len()).rev().filter(|i| gone[*i]) {
            let old = self.pictures.remove(i);
            self.spares.put(old.view);
        }
    }
    /// The present level, made here when the painter has not yet.
    fn room(&mut self, place: PlaceId, nr: i8) -> Option<Arc<Room>> {
        let before = self.rooms.changes;
        let room = self.rooms.make(place, nr, lying_on(&self.lying, place, nr));
        if self.rooms.changes != before {
            self.rename();
        }
        room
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
    /// About how many bytes the pictures with their worlds take, and what the painter's thread draws them with.
    pub fn bytes(&self) -> usize {
        let mine = taken(self.pictures.iter().map(|p| &p.view));
        let tools = self.tools.lock().unwrap_or_else(PoisonError::into_inner);
        let shown: BTreeSet<usize> = self.pictures.iter().flat_map(|p| p.view.maps()).map(|m| m.0).collect();
        let theirs: BTreeMap<usize, usize> = tools.maps.iter().copied().filter(|m| !shown.contains(&m.0)).collect();
        mine + tools.layers + theirs.values().sum::<usize>()
    }
    /// Whether somebody among the movers stands in another room than the camera, so that walls hide them.
    fn apart(&self, name: &Name, movers: &World, who: u32) -> bool {
        let room = || {
            let shot = self.rooms.find(name.place, name.nr)?.shots.get(name.shot)?.room;
            let l = movers.lumps.iter().find(|l| u32::try_from(l.thing) == Ok(who))?;
            let (x, y) = self.rooms.town.units([(l.lo[0] + l.hi[0]) / 2.0, 0.0, (l.lo[2] + l.hi[2]) / 2.0]);
            // in a doorway they belong to both rooms
            Some(self.rooms.town.level(name.place, name.nr)?.room_at(x, y)? != shot)
        };
        room().unwrap_or(false)
    }
    /// Whether the last picture was that of the present camera, in whatever light.
    pub fn shows(&self) -> bool {
        self.shown.as_ref().zip(self.now.as_ref()).is_some_and(|(n, s)| (n.place, n.nr, Some(n.shot), n.eye) == (s.place, s.nr, s.shot, s.eye))
    }
    /// The last picture and what it is asked with.
    fn last(&self) -> Option<(&Drawn, Frame<'_>)> {
        let shown = self.shown.as_ref()?;
        let p = self.pictures.iter().find(|p| p.name.is(shown))?;
        Some((p, Frame::of(&p.view)))
    }
}

impl Scene for Inside {
    fn mark(&mut self, who: &[u32]) {
        self.marked = who.to_vec();
    }
    fn size(&mut self, w: usize, h: usize, threads: usize) {
        self.threads = threads;
        if self.size != (w, h) {
            self.size = (w, h);
            (self.shown, self.asked) = (None, None);
            self.pictures.clear();
            self.frame = vec![0; w * h];
            self.from = None;
        }
    }
    fn lay(&mut self, things: &[Lying]) {
        if *self.lying != things {
            self.lying = Arc::new(things.to_vec());
            self.rename();
        }
    }
    fn part(&mut self, part: Part, open: f64, burning: bool) {
        let state = (open.clamp(0.0, 1.0), burning);
        if self.states.get(&part) != Some(&state) {
            Arc::make_mut(&mut self.states).insert(part, state);
            self.rename();
        }
    }
    fn watch(&mut self, eye: Spot, moment: &Moment) -> bool {
        let stand = self.stand(eye, moment, self.eye);
        let cut = match (self.now, stand) {
            // that the cameras of the level have become known is no cut
            (Some(a), Some(b)) => (a.place, a.nr) != (b.place, b.nr) || a.shot.is_some() && a.shot != b.shot,
            (a, b) => a.is_some() != b.is_some(),
        };
        // a step within the zone of a camera leaves the name of the picture as it is
        let named = |s: Option<Stand>| s.map(|s| (s.place, s.nr, s.shot, s.eye, s.light));
        if named(self.now) != named(stand) {
            self.rename();
        }
        self.now = stand;
        if self.ahead.zip(stand).is_some_and(|(a, b)| (a.place, a.nr) == (b.place, b.nr)) {
            self.ahead = None;
            self.rename();
        }
        cut
    }
    fn leave(&mut self) {
        if let Some(gone) = self.now.take() {
            let (out, keep) = std::mem::take(&mut self.pictures).into_iter().partition(|p| p.name.place == gone.place);
            self.pictures = keep;
            Vec::into_iter(out).for_each(|p| self.spares.put(p.view));
            self.shown = None;
            self.rename();
            // the painter was told these pictures are had: coming back at the same place asks for them anew
            self.asked = None;
        }
    }
    fn prepare(&mut self, eye: Spot, moment: &Moment) {
        self.ahead = self.stand(eye, moment, None);
        self.rename();
    }
    fn ready(&self) -> f64 {
        let done = self.have(self.now_name()).is_some();
        f64::from(u8::from(done))
    }
    fn waits(&self) -> bool {
        self.ahead.is_some() && self.have(self.ahead_name()).is_none()
    }
    fn take(&mut self, _hurry: bool) {
        let mut news = false;
        for answer in self.answers.try_iter() {
            (self.got, news) = (self.got + 1, true);
            match answer {
                Answer::Room(room) => self.rooms.keep(room),
                // one drawn for another size or in other styles is late
                Answer::Drawn(d) if (d.view.bw, d.view.bh) == self.size && Arc::ptr_eq(&d.styles, &self.styles) => self.pictures.push(*d),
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
        self.rename();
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
        let wish = Arc::new(InsideWish { got: self.got, size: self.size, styles: self.styles.clone(), threads: crate::shared(self.threads)[0], lying: self.lying.clone(), states: self.states.clone(), folk: self.folk.clone(), have, wants });
        self.asked = Some(wish.clone());
        Some(Work::Inside(wish))
    }
    fn draw(&mut self, folk: Option<Arc<World>>, clock: f64, threads: usize) {
        let Some(i) = self.best() else {
            // nothing is drawn yet
            self.frame.fill(0);
            (self.shown, self.from) = (None, None);
            return;
        };
        // people are other people eight times a second, and a flame another flame: between two beats of both, with the
        // same picture under them, the frame is the frame there is
        let beat = (clock * FLICKER).floor() as i64;
        let people = |a: &Option<Weak<World>>, b: &Option<Arc<World>>| match (a, b) {
            (Some(a), Some(b)) => std::ptr::eq(a.as_ptr(), Arc::as_ptr(b)),
            (None, None) => true,
            _ => false,
        };
        let same = |f: &From| f.name == self.pictures[i].name && f.got == self.got && people(&f.folk, &folk) && f.marked == self.marked && Arc::ptr_eq(&f.states, &self.states) && f.beat == beat;
        if self.from.as_ref().is_some_and(same) {
            return;
        }
        self.from = Some(From { name: self.pictures[i].name.clone(), got: self.got, folk: folk.as_ref().map(Arc::downgrade), marked: self.marked.clone(), states: self.states.clone(), beat });
        // the one shown last is the last to go
        let mut p = self.pictures.remove(i);
        self.shown = Some(p.name.clone());
        // their colours are kept for the palette of a talk that may begin
        self.folk = folk.as_ref().map(|folk| Arc::new(folk.colours(|l| l.thing >= 0)));
        // the people come first: they get the shadows of the lamps
        let mut movers = folk.map_or_else(World::new, Arc::unwrap_or_clone);
        p.level.live(&self.states, clock, &mut movers);
        // who looks through their own eyes loses nobody from sight
        let marked = if p.name.eye.is_some() { &[][..] } else { &self.marked[..] };
        p.view.marks.who = marked.iter().map(|&who| (who as i32, self.apart(&p.name, &movers, who))).collect();
        p.view.threads(threads).draw_live(Some(Arc::new(movers)), clock);
        p.view.compose_words(&mut self.frame, self.size.0);
        self.pictures.push(p);
    }
    fn words(&self) -> &[u32] {
        &self.frame
    }
    fn opacity(&self) -> u8 {
        if self.shown.is_some() {
            255
        } else {
            0
        }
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
    fn through_eyes(&self) -> bool {
        self.best().is_some_and(|i| self.pictures[i].name.eye.is_some())
    }
    fn looking(&self) -> Option<crate::Looking> {
        // through the watcher's own eyes no set camera looks
        let name = Some(&self.pictures[self.best()?].name).filter(|n| n.eye.is_none())?;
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
