//! What draws the insides on the painter's thread: a level with its light, and one camera's picture after another. Each
//! finished picture goes to the game's thread as a view of its own.

use super::cameras::shot_at;
use super::level::{Level, States};
use super::rooms::{lying_on, Room, Rooms};
use crate::plan::Town;
use crate::worker::Spares;
use crate::Lying;
use kernel::PlaceId;
use scenery::scene::FLICKER;
use solid::{Aside, Light, Moment, Show, Styles, View, World};
use std::collections::VecDeque;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use world::built::Cell;

/// So many lamps light somebody point by point; the others are one soft sum for each of them (`View::few`).
pub(crate) const FEW: usize = 3;

/// What names a picture: a level, one of its cameras, the light, and what stands still in it as a word
/// (`Level::still_key`).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Name {
    pub place: PlaceId,
    pub nr: i8,
    pub shot: usize,
    /// The eyes of a talk face to face; `None` for the set camera.
    pub eye: Option<crate::Eye>,
    pub light: Moment,
    pub still: String,
}
/// Whether two moments light a room alike.
pub(crate) fn alike(a: &Moment, b: &Moment) -> bool {
    a == b || a.weather == b.weather && Light::of(a) == Light::of(b)
}
impl Name {
    pub fn is(&self, o: &Name) -> bool {
        (self.place, self.nr, self.shot, self.eye) == (o.place, o.nr, o.shot, o.eye) && alike(&self.light, &o.light) && self.still == o.still
    }
}

/// Which camera of a level is wanted.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Who {
    Shot(usize),
    /// What these eyes see, in the zone of this camera.
    Eye(usize, crate::Eye),
    /// That of a watcher in this cell, for a level whose cameras the game does not know yet.
    At(Cell),
}
/// A picture that is wanted.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Want {
    pub place: PlaceId,
    pub nr: i8,
    pub who: Who,
    pub light: Moment,
}
/// What the insides want drawn: the first of the wants first.
pub(crate) struct Wish {
    /// So many answers had come when it was written.
    pub got: u64,
    pub size: (usize, usize),
    pub styles: Arc<Styles>,
    pub threads: usize,
    pub lying: Arc<Vec<Lying>>,
    pub states: Arc<States>,
    /// The colours of the people who were in the room last (`World::colours`): the palette of a picture through
    /// somebody's eyes is made with them. They do not make a wish another wish.
    pub folk: Option<Arc<World>>,
    /// The pictures there are.
    pub have: Vec<Name>,
    pub wants: Vec<Want>,
}

/// A finished picture.
pub(crate) struct Drawn {
    pub name: Name,
    pub level: Arc<Level>,
    pub view: View,
    /// What it was drawn in.
    pub styles: Arc<Styles>,
}
/// What was made.
pub(crate) enum Answer {
    Room(Arc<Room>),
    Drawn(Box<Drawn>),
}

/// What the painter's thread holds beside the finished pictures: the bytes of its layers, and its maps of the light, as
/// `View::maps` tells them.
#[derive(Default)]
pub(crate) struct Tools {
    pub layers: usize,
    pub maps: Vec<(usize, usize)>,
}

/// Draws the insides. One view draws all of them; it keeps the light of two levels, the one the watcher is on and the one
/// they go to: the first in the view, the other aside.
pub(crate) struct Maker {
    rooms: Rooms,
    view: View,
    /// The level the view has the light of, with its chests open or shut, and the other one.
    name: Option<Name>,
    aside: Option<(Name, Aside)>,
    /// What was sent and not yet seen by the wish at work, with its number.
    sent: VecDeque<(u64, Name)>,
    count: u64,
    answers: Sender<Answer>,
    spares: Spares,
    tools: Arc<Mutex<Tools>>,
}
impl Maker {
    pub fn new(town: Arc<Town>, answers: Sender<Answer>, spares: Spares, tools: Arc<Mutex<Tools>>) -> Maker {
        let mut view = View::new(0, 0);
        view.few = Some(FEW);
        Maker { rooms: Rooms::new(town), view, name: None, aside: None, sent: VecDeque::new(), count: 0, answers, spares, tools }
    }
    fn send(&mut self, answer: Answer) -> bool {
        self.count += 1;
        // nobody listens any more when the setting is being dropped
        self.answers.send(answer).is_ok()
    }
    /// Does the next thing of a wish; false when all of it is done.
    pub fn step(&mut self, wish: &Wish) -> bool {
        self.sent.retain(|s| s.0 > wish.got);
        self.spares.trim();
        for want in &wish.wants {
            let lying = lying_on(&wish.lying, want.place, want.nr);
            let known = self.rooms.find(want.place, want.nr).is_some_and(|r| r.lying == lying);
            let Some(room) = self.rooms.make(want.place, want.nr, lying) else { continue };
            if !known {
                return self.send(Answer::Room(room));
            }
            let (shot, eye) = match want.who {
                Who::Shot(n) => (Some(n), None),
                Who::Eye(n, eye) => (Some(n), Some(eye)),
                Who::At(cell) => (shot_at(&room.shots, cell, None), None),
            };
            let Some(set) = shot.and_then(|n| room.shots.get(n)).map(|s| &s.camera) else { continue };
            let own = eye.map(|e| e.camera());
            let camera = own.as_ref().unwrap_or(set);
            let name = Name { place: want.place, nr: want.nr, shot: shot.unwrap_or(0), eye, light: want.light, still: room.level.still_key(&wish.states) };
            if wish.have.iter().chain(self.sent.iter().map(|s| &s.1)).any(|n| n.is(&name)) {
                continue;
            }
            self.light(&room.level, &name, wish);
            // through somebody's eyes the people are near: their colours go into the palette and the light is soft on them
            self.view.sight.close = if eye.is_some() { crate::MET_INSIDE } else { solid::Close::default() };
            self.view.styled(&wish.styles, false).look(camera).draw(eye.and(wish.folk.clone()));
            let mut view = self.view.hand();
            view.marks.walls = room.level.walls(&view.sight.world);
            let mut maps = self.view.maps();
            maps.extend(self.aside.iter().flat_map(|a| a.1.maps()));
            *self.tools.lock().unwrap_or_else(PoisonError::into_inner) = Tools { layers: self.view.bytes(), maps };
            // the solids of the flames are made here, not while the picture is shown
            for step in 0..FLICKER as i32 {
                room.level.live(&wish.states, (f64::from(step) + 0.5) / FLICKER, &mut World::new());
            }
            self.sent.push_back((self.count + 1, name.clone()));
            return self.send(Answer::Drawn(Box::new(Drawn { name, level: room.level.clone(), view, styles: wish.styles.clone() })));
        }
        false
    }
    /// Puts the world of a level and its light into the view.
    fn light(&mut self, level: &Level, name: &Name, wish: &Wish) {
        let same = |n: &Name| Name { shot: name.shot, eye: name.eye, ..n.clone() }.is(name);
        let here = |n: &Name| (n.place, n.nr) == (name.place, name.nr);
        self.view.threads(wish.threads).resize(wish.size.0, wish.size.1);
        // the same level in another light keeps what has not changed
        if !self.name.as_ref().is_some_and(here) {
            let kept = self.aside.take();
            let (next, light) = kept.filter(|a| here(&a.0)).unzip();
            let before = self.view.change_world(light);
            self.aside = std::mem::replace(&mut self.name, next).map(|n| (n, before));
        }
        if self.name.as_ref().is_some_and(same) {
            return;
        }
        let still = self.name.as_ref().is_some_and(|n| n.still == name.still);
        let world = if still { self.view.sight.world.clone() } else { Arc::new(level.still(&wish.states)) };
        self.view.set_world(world, &name.light, &Show { inside: true, ..Show::default() });
        self.name = Some(name.clone());
    }
}
