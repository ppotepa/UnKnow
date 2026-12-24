//! What draws the insides on the painter's thread: a level with its light, and one camera's picture after another. Each
//! finished picture goes to the game's thread as a view of its own.

use super::cameras::shot_at;
use super::level::{Level, States};
use super::rooms::{lying_on, Room, Rooms};
use crate::plan::Town;
use crate::Lying;
use kernel::PlaceId;
use scenery::scene::FLICKER;
use solid::{Light, Moment, Show, Styles, View, World};
use std::collections::VecDeque;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use world::built::Cell;

/// So many levels keep their light: the one the watcher is on, and the one they go to.
const LABS: usize = 2;

/// What names a picture: a level, one of its cameras, the light, and what stands still in it as a word
/// (`Level::still_key`).
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Name {
    pub place: PlaceId,
    pub nr: i8,
    pub shot: usize,
    pub light: Moment,
    pub still: String,
}
/// Whether two moments light a room alike.
pub(crate) fn alike(a: &Moment, b: &Moment) -> bool {
    a == b || a.weather == b.weather && Light::of(a) == Light::of(b)
}
impl Name {
    pub fn is(&self, o: &Name) -> bool {
        (self.place, self.nr, self.shot) == (o.place, o.nr, o.shot) && alike(&self.light, &o.light) && self.still == o.still
    }
}

/// Which camera of a level is wanted.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Who {
    Shot(usize),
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
    /// Threads that draw a picture, and those that will draw what moves.
    pub threads: [usize; 2],
    pub lying: Arc<Vec<Lying>>,
    pub states: Arc<States>,
    /// The pictures there are.
    pub have: Vec<Name>,
    pub wants: Vec<Want>,
}

/// A finished picture.
pub(crate) struct Drawn {
    pub name: Name,
    pub level: Arc<Level>,
    pub view: View,
}
/// What was made.
pub(crate) enum Answer {
    Room(Arc<Room>),
    Drawn(Box<Drawn>),
}

/// A level in one light and with its chests open or shut.
struct Lab {
    name: Name,
    view: View,
}
/// Views that are no longer shown: their layers are drawn on again.
pub(crate) type Spares = Arc<Mutex<Vec<View>>>;

/// Draws the insides.
pub(crate) struct Maker {
    rooms: Rooms,
    labs: VecDeque<Lab>,
    /// What was sent and not yet seen by the wish at work, with its number.
    sent: VecDeque<(u64, Name)>,
    count: u64,
    answers: Sender<Answer>,
    spares: Spares,
}
impl Maker {
    pub fn new(town: Arc<Town>, answers: Sender<Answer>, spares: Spares) -> Maker {
        Maker { rooms: Rooms::new(town), labs: VecDeque::new(), sent: VecDeque::new(), count: 0, answers, spares }
    }
    fn send(&mut self, answer: Answer) -> bool {
        self.count += 1;
        // nobody listens any more when the setting is being dropped
        self.answers.send(answer).is_ok()
    }
    /// Does the next thing of a wish; false when all of it is done.
    pub fn step(&mut self, wish: &Wish) -> bool {
        self.sent.retain(|s| s.0 > wish.got);
        for want in &wish.wants {
            let lying = lying_on(&wish.lying, want.place, want.nr);
            let known = self.rooms.find(want.place, want.nr).is_some_and(|r| r.lying == lying);
            let Some(room) = self.rooms.make(want.place, want.nr, lying) else { continue };
            if !known {
                return self.send(Answer::Room(room));
            }
            let shot = match want.who {
                Who::Shot(n) => Some(n),
                Who::At(cell) => shot_at(&room.shots, cell, None),
            };
            let Some(camera) = shot.and_then(|n| room.shots.get(n)).map(|s| &s.camera) else { continue };
            let name = Name { place: want.place, nr: want.nr, shot: shot.unwrap_or(0), light: want.light, still: room.level.still_key(&wish.states) };
            if wish.have.iter().chain(self.sent.iter().map(|s| &s.1)).any(|n| n.is(&name)) {
                continue;
            }
            self.light(&room.level, &name, wish);
            let Some(lab) = self.labs.back_mut() else { return false };
            lab.view.styled(&wish.styles, false).look(camera).draw(None);
            let mut view = lab.view.give(self.spares.lock().unwrap_or_else(PoisonError::into_inner).pop());
            view.threads(wish.threads[1]);
            // the solids of the flames are made here, not while the picture is shown
            for step in 0..FLICKER as i32 {
                room.level.live(&wish.states, (f64::from(step) + 0.5) / FLICKER, &mut World::new());
            }
            self.sent.push_back((self.count + 1, name.clone()));
            return self.send(Answer::Drawn(Box::new(Drawn { name, level: room.level.clone(), view })));
        }
        false
    }
    /// Puts the lab of a level and its light last, made if there is none.
    fn light(&mut self, level: &Level, name: &Name, wish: &Wish) {
        let same = |n: &Name| Name { shot: name.shot, ..n.clone() }.is(name);
        let mut lab = match self.labs.iter().position(|l| same(&l.name)) {
            Some(i) => self.labs.remove(i),
            // the same level in another light keeps what has not changed
            None => match self.labs.iter().position(|l| (l.name.place, l.name.nr) == (name.place, name.nr)) {
                Some(i) => self.labs.remove(i),
                None if self.labs.len() >= LABS => self.labs.pop_front(),
                None => None,
            },
        }
        .unwrap_or_else(|| Lab { name: name.clone(), view: View::new(0, 0) });
        let there = same(&lab.name) && lab.view.sight.world.nt() > 0;
        lab.view.threads(wish.threads[0]).resize(wish.size.0, wish.size.1);
        if !there {
            let still = (lab.name.place, lab.name.nr, &lab.name.still) == (name.place, name.nr, &name.still) && lab.view.sight.world.nt() > 0;
            let world = if still { lab.view.sight.world.clone() } else { Arc::new(level.still(&wish.states)) };
            lab.view.set_world(world, &name.light, &Show { inside: true, ..Show::default() });
            lab.name = name.clone();
        }
        self.labs.push_back(lab);
    }
}
