//! The lamps of the town and the windows that glow, as the light map reads them. Which lamps burn, and when,
//! is `world::lamps`. Where a lamp's light falls is the light map's (`lightmap.rs`), with the shadows of what
//! stands round the lamp (`shadows.rs`). A window is a small warm source on its wall (`lighting::light_sources`).

use super::lighting::{light_sources, lit_places};
use super::*;
use world::lamps::{lamp_kind, lamp_lit, LampKind};

/// A lit lamp: its tile, its reach in tiles, and its kind (0 a post, 1 a lantern, 2 a brazier), as
/// `present::lighting::lamp_light` takes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lamp {
    pub x: i32,
    pub y: i32,
    pub reach: i32,
    pub kind: u8,
}

/// How far a lamp's light reaches, in tiles: a lantern and a post 5, a brazier 4.
fn lamp_reach(kind: LampKind) -> i32 {
    match kind {
        LampKind::Brazier => 4,
        LampKind::Lantern | LampKind::Post => 5,
    }
}

/// The kind number of a lamp, as `present::lighting::lamp_light` reads it.
fn kind_number(kind: LampKind) -> u8 {
    match kind {
        LampKind::Post => 0,
        LampKind::Lantern => 1,
        LampKind::Brazier => 2,
    }
}

/// Whether the tile lies within two tiles of a place's footprint: a lamp there belongs to the place.
fn near_place(p: &world::Place, pos: world::Pos) -> bool {
    (p.corner.x - 2..p.corner.x + p.width + 2).contains(&pos.x) && (p.corner.y - 2..p.corner.y + p.height + 2).contains(&pos.y)
}

/// The lamps lit at `minute` in and near a range of tiles: every lamp tile within eight tiles of the range
/// `first` to `first + n` (the view and a margin). A lamp is lit by its kind and by whether a place within two
/// tiles of it is open (`open`).
pub(super) fn lamps_in(
    map: &world::Map,
    places: &[world::Place],
    minute: u32,
    open: impl Fn(kernel::PlaceId) -> bool,
    first: (i32, i32),
    n: (i32, i32),
) -> Vec<Lamp> {
    let mut out = Vec::new();
    for y in first.1 - 8..first.1 + n.1 + 8 {
        for x in first.0 - 8..first.0 + n.0 + 8 {
            let pos = world::Pos::new(x, y);
            if map.get(pos) != world::Tile::Lamp {
                continue;
            }
            let kind = lamp_kind(map, places, pos);
            let place_open = places.iter().any(|p| near_place(p, pos) && open(p.id));
            if !lamp_lit(kind, minute, place_open) {
                continue;
            }
            out.push(Lamp { x, y, reach: lamp_reach(kind), kind: kind_number(kind) });
        }
    }
    out
}

/// The lamps lit now in and near a range of tiles, from the game (see `lamps_in`).
pub(super) fn lamp_sources(g: &Game, first: (i32, i32), n: (i32, i32)) -> Vec<Lamp> {
    let now = g.sim.now();
    let world = g.sim.world();
    lamps_in(&world.map, &world.places, now.hour() * 60 + now.minute(), |id| g.public_open(id), first, n)
}

/// The local light of one frame, built once by `lights` and read by the light map (`lightmap::light_map`) and
/// the water: the windows and lamps lit at this minute.
pub(crate) struct Lights {
    fade: u32,
    windows: Vec<light::Source>,
    lamps: Vec<Lamp>,
}

/// The local light of the frame whose tiles are `first` to `first + n`. Nothing is built by day.
pub(crate) fn lights(g: &Game, first: (i32, i32), n: (i32, i32)) -> Lights {
    let now = g.sim.now();
    let minute = now.hour() * 60 + now.minute();
    let fade = light::fade(minute);
    if fade == 0 {
        return Lights { fade, windows: Vec::new(), lamps: Vec::new() };
    }
    Lights { fade, windows: light_sources(g, &lit_places(g)), lamps: lamp_sources(g, first, n) }
}

impl Lights {
    /// The fade of the light at this minute, 0 by day to 256 at night.
    pub(super) fn fade(&self) -> u32 {
        self.fade
    }

    /// The lamps lit at this minute.
    pub(super) fn lamps(&self) -> &[Lamp] {
        &self.lamps
    }

    /// The windows lit at this minute, as the light map and the water's glints take them.
    pub(super) fn windows(&self) -> &[light::Source] {
        &self.windows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map of grass, `size` tiles square, with a lamp at (5, 5).
    fn lamp_map() -> world::Map {
        let mut map = world::Map::new(14, world::Tile::Grass);
        map.set(world::Pos::new(5, 5), world::Tile::Lamp);
        map
    }

    #[test]
    fn a_lit_lamp_is_listed_at_night() {
        let map = lamp_map();
        let at_night = lamps_in(&map, &[], 23 * 60, |_| false, (0, 0), (12, 12));
        assert_eq!(at_night, vec![Lamp { x: 5, y: 5, reach: 5, kind: 0 }], "the post is lit at night");
    }

    #[test]
    fn a_lamp_gives_no_light_by_day() {
        let map = lamp_map();
        for minute in [6 * 60, 9 * 60, 12 * 60, 18 * 60] {
            assert!(lamps_in(&map, &[], minute, |_| false, (0, 0), (12, 12)).is_empty(), "minute {minute}");
        }
        assert_eq!(light::fade(12 * 60), 0, "the fade of the light is 0 at noon");
    }
}
