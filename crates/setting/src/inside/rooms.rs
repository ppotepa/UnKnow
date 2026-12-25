//! The levels of buildings with their cameras, made when they are first asked for and kept for a while. The game's
//! thread and the painter's each have their own list of the same rooms.

use super::cameras::{shots, Shot};
use super::level::Level;
use crate::plan::{house_of, House, Town};
use crate::things::foot;
use crate::{Floor, Lies, Lying, Spot};
use kernel::PlaceId;
use std::sync::Arc;

/// So many levels are kept ready.
const LEVELS: usize = 6;

/// A level with its cameras.
pub(crate) struct Room {
    pub level: Arc<Level>,
    pub shots: Arc<Vec<Shot>>,
    /// What lies on it.
    pub lying: Vec<Lying>,
}
impl Room {
    pub fn is(&self, place: PlaceId, nr: i8) -> bool {
        self.level.place == place && self.level.nr == nr
    }
}

/// The loose things that lie on a level, each with those it lies on.
pub(crate) fn lying_on(all: &[Lying], place: PlaceId, nr: i8) -> Vec<Lying> {
    let own = |p: PlaceId, l: i8| p == place && l == nr;
    let here = |t: &&Lying| match t.lies {
        Lies::Tile(_) => false,
        Lies::Floor(Spot { floor: Floor::Out, .. }) => false,
        _ => matches!(foot(all, t), Some((Lies::Floor(Spot { floor: Floor::In { place, level }, .. }) | Lies::OnFixture { place, level, .. }, _)) if own(place, level)),
    };
    all.iter().filter(here).cloned().collect()
}

/// The levels that were asked for last.
pub(crate) struct Rooms {
    pub town: Arc<Town>,
    houses: Vec<Arc<House>>,
    rooms: Vec<Arc<Room>>,
    /// How many times a level has been kept: what was said of a level may no longer hold after it moves.
    pub changes: u64,
}
impl Rooms {
    pub fn new(town: Arc<Town>) -> Rooms {
        Rooms { town, houses: Vec::new(), rooms: Vec::new(), changes: 0 }
    }
    /// A level that is kept.
    pub fn find(&self, place: PlaceId, nr: i8) -> Option<&Arc<Room>> {
        self.rooms.iter().find(|r| r.is(place, nr))
    }
    /// Keeps a level in the place of what was known of it.
    pub fn keep(&mut self, room: Arc<Room>) {
        self.rooms.retain(|r| !r.is(room.level.place, room.level.nr));
        if self.rooms.len() >= LEVELS {
            self.rooms.remove(0);
        }
        self.rooms.push(room);
        self.changes += 1;
    }
    /// A level with these things on it (those of `lying_on`), made or laid anew where it has to be.
    pub fn make(&mut self, place: PlaceId, nr: i8, lying: Vec<Lying>) -> Option<Arc<Room>> {
        let room = match self.find(place, nr).cloned() {
            Some(r) if r.lying == lying => return Some(r),
            Some(r) => {
                let mut level = (*r.level).clone();
                level.lay(&self.town, &lying);
                Room { level: Arc::new(level), shots: r.shots.clone(), lying }
            }
            None => {
                let house = self.house(place)?;
                let level = Level::new(&self.town, house, nr, &lying)?;
                let shots = Arc::new(shots(&self.town, &level));
                Room { level: Arc::new(level), shots, lying }
            }
        };
        let room = Arc::new(room);
        self.keep(room.clone());
        Some(room)
    }
    fn house(&mut self, place: PlaceId) -> Option<Arc<House>> {
        if let Some(h) = self.houses.iter().find(|h| h.place == place) {
            return Some(h.clone());
        }
        let h = Arc::new(house_of(&self.town, place)?);
        if self.houses.len() >= LEVELS {
            self.houses.remove(0);
        }
        self.houses.push(h.clone());
        Some(h)
    }
}
