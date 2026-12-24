//! Lamps: what kind a lamp is, decided by the places near it, and when it is lit.
//!
//! Pure queries over the map and the places. The lamp tile itself is `Tile::Lamp`,
//! which blocks walking; where lamps stand is decided by `genesis`.

use crate::{Map, Place, PlaceKind, Pos};

/// How far from a door or a footprint a lamp counts as belonging to it, in tiles.
const NEAR: i32 = 2;
/// Minutes of the day from which the night is dark.
const NIGHT_FROM: u32 = 19 * 60;
/// Minutes of the day until which the night lasts.
const NIGHT_TO: u32 = 6 * 60;
/// Minutes of the day from which a lantern is lit while its place is open.
const DUSK_FROM: u32 = 17 * 60;
const DAY_MINUTES: u32 = 24 * 60;

/// The kind of a lamp, which decides when it burns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LampKind {
    /// A lantern on a bracket by a tavern door: lit while the tavern is open, and at night.
    Lantern,
    /// A fire basket by a shrine: lit at night.
    Brazier,
    /// A lamp on a post: lit at night.
    Post,
}

/// The kind of the lamp at `pos`: a lantern if a tavern door lies within two tiles,
/// else a brazier if a shrine's footprint lies within two tiles, else a post.
pub fn lamp_kind(_map: &Map, places: &[Place], pos: Pos) -> LampKind {
    if places.iter().any(|p| p.kind == PlaceKind::Tavern && near_door(p, pos)) {
        LampKind::Lantern
    } else if places.iter().any(|p| p.kind == PlaceKind::Shrine && within(p, pos)) {
        LampKind::Brazier
    } else {
        LampKind::Post
    }
}

/// Whether a lamp burns at `minute` of the day, given whether its place is open.
/// A minute past one day is read as its minute of the day.
pub fn lamp_lit(kind: LampKind, minute: u32, place_open: bool) -> bool {
    let m = minute % DAY_MINUTES;
    let night = !(NIGHT_TO..NIGHT_FROM).contains(&m);
    match kind {
        LampKind::Lantern => night || (place_open && m >= DUSK_FROM),
        LampKind::Brazier | LampKind::Post => night,
    }
}

/// True when the tile is within `NEAR` tiles (Chebyshev distance) of the place's door.
fn near_door(place: &Place, pos: Pos) -> bool {
    chebyshev(place.entry, pos) <= NEAR
}

/// True when the tile is within `NEAR` tiles of the place's footprint.
fn within(place: &Place, pos: Pos) -> bool {
    let dx = (place.corner.x - pos.x).max(pos.x - (place.corner.x + place.width - 1)).max(0);
    let dy = (place.corner.y - pos.y).max(pos.y - (place.corner.y + place.height - 1)).max(0);
    dx.max(dy) <= NEAR
}

fn chebyshev(a: Pos, b: Pos) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tile;
    use kernel::PlaceId;

    fn place(kind: PlaceKind, corner: Pos, w: i32, h: i32, entry: Pos, indoor: bool) -> Place {
        Place { id: PlaceId(0), kind, name: String::new(), corner, width: w, height: h, entry, indoor }
    }

    #[test]
    fn a_lamp_blocks_walking() {
        assert!(!Tile::Lamp.walkable());
        let mut map = Map::new(6, Tile::Grass);
        map.set(Pos::new(2, 2), Tile::Lamp);
        assert!(!map.walkable(Pos::new(2, 2)));
        assert!(map.walkable(Pos::new(2, 3)));
    }

    #[test]
    fn lamp_lit_follows_the_night_and_the_inn() {
        let (day, dusk, night, small_hours) = (12 * 60, 18 * 60, 20 * 60, 3 * 60);
        // Posts and braziers burn at night only.
        for kind in [LampKind::Post, LampKind::Brazier] {
            assert!(!lamp_lit(kind, day, true));
            assert!(!lamp_lit(kind, dusk, true));
            assert!(lamp_lit(kind, night, false));
            assert!(lamp_lit(kind, small_hours, false));
        }
        // A lantern burns at night, and by dusk only while its tavern is open.
        assert!(!lamp_lit(LampKind::Lantern, day, true));
        assert!(lamp_lit(LampKind::Lantern, dusk, true));
        assert!(!lamp_lit(LampKind::Lantern, dusk, false));
        assert!(lamp_lit(LampKind::Lantern, night, false));
        assert!(lamp_lit(LampKind::Lantern, small_hours, false));
        // The edges: night starts at 19:00 and ends at 06:00; a lantern is lit from 17:00 while open.
        assert!(!lamp_lit(LampKind::Post, 18 * 60 + 59, true));
        assert!(lamp_lit(LampKind::Post, 19 * 60, true));
        assert!(lamp_lit(LampKind::Post, 6 * 60 - 1, true));
        assert!(!lamp_lit(LampKind::Post, 6 * 60, true));
        assert!(!lamp_lit(LampKind::Lantern, 16 * 60 + 59, true));
        assert!(lamp_lit(LampKind::Lantern, 17 * 60, true));
    }

    #[test]
    fn a_lamp_is_named_by_the_place_it_stands_beside() {
        let map = Map::new(30, Tile::Grass);
        let tavern = place(PlaceKind::Tavern, Pos::new(10, 10), 5, 4, Pos::new(12, 14), true);
        let shrine = place(PlaceKind::Shrine, Pos::new(20, 10), 5, 4, Pos::new(22, 14), true);
        let places = [tavern, shrine];
        assert_eq!(lamp_kind(&map, &places, Pos::new(12, 16)), LampKind::Lantern);
        assert_eq!(lamp_kind(&map, &places, Pos::new(22, 15)), LampKind::Brazier);
        assert_eq!(lamp_kind(&map, &places, Pos::new(16, 16)), LampKind::Post);
        // A tile three away from the door is no longer beside it.
        assert_eq!(lamp_kind(&map, &places, Pos::new(12, 17)), LampKind::Post);
    }
}
