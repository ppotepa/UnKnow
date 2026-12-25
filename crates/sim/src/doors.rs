//! Which doors have been shut and which hatches opened. A door nobody has shut and a hatch nobody has opened are as
//! the town was made, so an empty store changes nothing and adds nothing to a hash.
//!
//! Who passes a shut door (decision 474): a public place lets anybody through while its hours keep it open; a person
//! always passes the doors of their home and of the place they work at or keep; the shut door of any other place
//! stops them. Passing out of a building is always allowed. Breaking in is not modelled.

use std::collections::BTreeSet;

use kernel::{Hash64, PersonId, PlaceId};
use world::built::{Building, OpeningKind, Rect};
use world::{items::stock_for, Activity, PlaceKind, World};

use crate::Sim;

/// A door of a building: the level and the number of the opening among the level's openings.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct DoorId {
    pub place: PlaceId,
    pub level: i8,
    pub opening: u16,
}

impl DoorId {
    /// The outer door of a place: the doorway of the ground floor that the building's door cell lies in. A place
    /// with no such doorway (or no building) still has one name for its door.
    pub fn front(place: PlaceId, b: Option<&Building>) -> DoorId {
        let found = b.and_then(|b| b.level(0)?.openings.iter().position(|o| o.doorway() && o.cells.holds(b.door.x, b.door.y)));
        DoorId { place, level: 0, opening: found.map_or(u16::MAX, |i| i as u16) }
    }
}

/// A hatch: the level and the number of the fixture among the level's fixtures.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct HatchId {
    pub place: PlaceId,
    pub level: i8,
    pub nr: u16,
}

/// The hatches that stand open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hatches(BTreeSet<HatchId>);

impl Hatches {
    /// Whether any hatch of a building stands open.
    pub fn contains(&self, place: &PlaceId) -> bool {
        self.0.iter().any(|h| h.place == *place)
    }

    /// Opens a hatch.
    pub fn open(&mut self, id: HatchId) {
        self.0.insert(id);
    }

    /// Shuts every hatch of a building.
    pub fn shut_all(&mut self, place: PlaceId) {
        self.0.retain(|h| h.place != place);
    }
}

/// The state of the doors and hatches of a town.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Doors {
    shut: BTreeSet<DoorId>,
    pub hatches: Hatches,
}

impl Doors {
    /// Whether a door has been shut.
    pub fn shut(&self, id: DoorId) -> bool {
        self.shut.contains(&id)
    }

    /// Whether no door at all is shut: then no walk asks about doors.
    pub fn none_shut(&self) -> bool {
        self.shut.is_empty()
    }

    /// Shuts a door, or opens it again.
    pub fn set(&mut self, id: DoorId, shut: bool) {
        if shut {
            self.shut.insert(id);
        } else {
            self.shut.remove(&id);
        }
    }

    /// Adds the state to a hash; nothing at all while no door is shut and no hatch is open.
    pub fn hash_into(&self, h: &mut Hash64) {
        if !self.shut.is_empty() {
            h.u8(0xD7).u64(self.shut.len() as u64);
            for d in &self.shut {
                h.u32(d.place.0).u8(d.level as u8).u32(u32::from(d.opening));
            }
        }
        if !self.hatches.0.is_empty() {
            h.u8(0xD8).u64(self.hatches.0.len() as u64);
            for d in &self.hatches.0 {
                h.u32(d.place.0).u8(d.level as u8).u32(u32::from(d.nr));
            }
        }
    }
}

/// The hours a public place is open, from the hour to before the hour; none for a home, a farm and the open places.
/// The same table as `town::public_hours`: a store follows the routine of whoever keeps it.
pub fn open_hours(world: &World, place: PlaceId) -> Option<(u8, u8)> {
    match world.places.get(place.index())?.kind {
        PlaceKind::Store => keeper_hours(world, place).or(Some((8, 18))),
        PlaceKind::Tavern => Some((10, 23)),
        PlaceKind::Shrine => Some((6, 21)),
        PlaceKind::Workshop => Some((7, 18)),
        _ => None,
    }
}

/// From the first hour of the keeper's work at a place to the end of the last.
fn keeper_hours(world: &World, place: PlaceId) -> Option<(u8, u8)> {
    let r = &world.people.iter().find(|p| p.work == place && !stock_for(&p.trade).is_empty())?.routine;
    let works = |s: &world::Slot| s.activity == Activity::Work && s.place == place;
    let first = r.iter().position(works)?;
    let close = r.get(r.iter().rposition(works)? + 1)?.minute;
    Some(((r[first].minute / 60) as u8, close.div_ceil(60) as u8))
}

impl Sim {
    /// Whether a door lets a person in now.
    pub fn passes(&self, who: PersonId, door: DoorId) -> bool {
        #[cfg(test)]
        self.asked_doors.set(self.asked_doors.get() + 1);
        !self.doors.shut(door) || self.welcome(who, door.place)
    }

    /// Whether the shut doors of a place let a person through: it is their home or their work, or it is public and
    /// open at this hour.
    fn welcome(&self, who: PersonId, place: PlaceId) -> bool {
        let p = self.world.person(who);
        let hour = self.now.hour() as u8;
        p.home == place || p.work == place || open_hours(&self.world, place).is_some_and(|(open, close)| hour >= open && hour < close)
    }

    /// The inner doorways of a building that a person may not go through, each with its level. The outer door is
    /// asked about where a walk comes in.
    pub(crate) fn barred(&self, who: usize, k: usize) -> Vec<(i8, Rect)> {
        let b = &self.world.built[k];
        if self.doors.none_shut() || self.welcome(PersonId(who as u32), b.place) {
            return Vec::new();
        }
        let front = DoorId::front(b.place, Some(b));
        let shut = |level: i8, i: usize| {
            let id = DoorId { place: b.place, level, opening: i as u16 };
            id != front && self.doors.shut(id)
        };
        let of = b.levels.iter().flat_map(|l| l.openings.iter().enumerate().filter(move |(i, o)| o.kind == OpeningKind::Door && shut(l.nr, *i)).map(move |(_, o)| (l.nr, o.cells)));
        of.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Pos;

    fn hash(d: &Doors) -> u64 {
        let mut h = Hash64::new();
        h.u32(7);
        d.hash_into(&mut h);
        h.finish()
    }

    fn door(place: u32) -> DoorId {
        DoorId { place: PlaceId(place), level: 0, opening: 1 }
    }

    #[test]
    fn an_empty_store_leaves_a_hash_as_it_was() {
        let mut bare = Hash64::new();
        bare.u32(7);
        let mut d = Doors::default();
        assert_eq!(hash(&d), bare.finish());
        d.set(door(1), true);
        assert_ne!(hash(&d), bare.finish());
        d.set(door(1), false);
        d.hatches.open(HatchId { place: PlaceId(1), level: 0, nr: 3 });
        d.hatches.shut_all(PlaceId(1));
        assert_eq!(hash(&d), bare.finish());
    }

    #[test]
    fn what_is_set_is_read() {
        let mut d = Doors::default();
        d.set(door(1), true);
        assert!(d.shut(door(1)) && !d.shut(door(2)));
        d.set(door(1), false);
        assert!(!d.shut(door(1)));
        d.hatches.open(HatchId { place: PlaceId(2), level: -1, nr: 0 });
        assert!(d.hatches.contains(&PlaceId(2)) && !d.hatches.contains(&PlaceId(1)));
    }

    #[test]
    fn the_order_of_setting_does_not_change_the_hash() {
        let (mut a, mut b) = (Doors::default(), Doors::default());
        for p in [1, 2, 3] {
            a.set(door(p), true);
            a.hatches.open(HatchId { place: PlaceId(p), level: 0, nr: 0 });
        }
        for p in [3, 1, 2] {
            b.set(door(p), true);
            b.hatches.open(HatchId { place: PlaceId(p), level: 0, nr: 0 });
        }
        assert_eq!(hash(&a), hash(&b));
    }

    #[test]
    fn the_outer_door_is_the_doorway_under_the_door_cell() {
        let b = Building::sample(PlaceId(4), Pos::new(0, 0));
        let id = DoorId::front(b.place, Some(&b));
        assert!(b.level(0).unwrap().openings[usize::from(id.opening)].cells.holds(b.door.x, b.door.y));
    }
}
