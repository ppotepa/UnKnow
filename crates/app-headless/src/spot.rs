//! Where the game without a window puts a speaker: a real spot of a building's plan, or of the open ground.

use kernel::{PersonId, PlaceId};
use sim::Floor;
use town::handle::Stand;
use world::built::{Cell, Task, UNIT};
use world::things::At;
use world::{Place, World};

use crate::Town;

/// Stands the one visitor of a headless tool at `stand`: the town knows them as somebody who talks, and the simulation
/// is told where they are, as the game tells it (contacts and open doors depend on it).
pub(crate) fn put_visitor(town: &mut Town, stand: Stand, coins: u32) {
    let floor = stand.place.map_or(Floor::Out, |place| Floor::In { place, level: stand.level });
    town.sim.set_player(stand.x, stand.y, floor);
    town.life.set_visitors(vec![stand], coins);
}

/// Somebody standing where the resident `of` is: on their floor, at their position.
pub(crate) fn with(town: &Town, of: PersonId, speaker: PersonId) -> Stand {
    let b = &town.sim.bodies()[of.index()];
    Stand { who: speaker, place: b.inside(), level: b.floor.level(), x: b.x, y: b.y }
}

/// Somebody who hears `base` from about `tiles` tiles east of it (west when negative). Out of doors it is that far
/// off. In a building it is the free cell of the level nearest to there that is seen from `base`, so never beyond the
/// walls of what `base` sees.
pub(crate) fn beside(world: &World, base: Stand, speaker: PersonId, tiles: i32) -> Stand {
    let here = Stand { who: speaker, ..base };
    let off = Stand { x: base.x + tiles * UNIT, ..here };
    if base.place.is_none() {
        return off;
    }
    let level = base.place.and_then(|p| world.building(p)).and_then(|b| b.level(base.level));
    let Some(level) = level.filter(|_| tiles != 0) else { return here };
    let lattice = level.lattice(i32::from(world.params.tile_cm));
    let cells = (level.cells.y0..level.cells.y1).flat_map(|y| (level.cells.x0..level.cells.x1).map(move |x| Cell::new(x, y)));
    let seen = cells.filter(|&c| lattice.free(c) && level.sees((base.x, base.y), c.middle(), |_| false));
    let apart = |c: &Cell| {
        let (x, y) = c.middle();
        let (dx, dy) = (i64::from(x - off.x), i64::from(y - off.y));
        dx * dx + dy * dy
    };
    seen.min_by_key(apart).map_or(here, |c| Stand { x: c.middle().0, y: c.middle().1, ..here })
}

/// A visitor who comes to a place with nobody in it: where a buyer stands, else where one sits, else by the door of
/// the ground floor. At an open place the tile of its entry.
pub(crate) fn visit(world: &World, place: &Place, speaker: PersonId) -> Stand {
    let Some(b) = world.building(place.id) else { return Stand::outdoors(speaker, place.entry) };
    let found = [Task::Buy, Task::Sit].into_iter().find_map(|task| {
        b.levels.iter().find_map(|l| l.stations_of(task).next().map(|(_, s)| (l.nr, s.stand)))
    });
    let (level, cell) = found.unwrap_or((0, b.door));
    let (x, y) = cell.middle();
    Stand::inside(speaker, place.id, level, x, y)
}

/// The spot under somebody's feet, as a place to put a thing.
pub(crate) fn underfoot(stand: &Stand) -> At {
    match stand.place {
        Some(place) => At::Floor { place, level: stand.level, x: stand.x, y: stand.y },
        None => At::Tile(stand.tile()),
    }
}

/// Where goods brought to a place are put when none of its own lie there yet: the first fixture of the plan that
/// things are kept on or in, else a spare cell of a room. At an open place a tile of its ground.
pub(crate) fn goods_spot(world: &World, place: PlaceId) -> Option<At> {
    let Some(b) = world.building(place) else {
        let p = world.place(place);
        let mut ground = (p.corner.y..p.corner.y + p.height).flat_map(|y| (p.corner.x..p.corner.x + p.width).map(move |x| world::Pos::new(x, y)));
        return ground.find(|&t| world.map.walkable(t) && town::handle::place_at(world, At::Tile(t)) == Some(place)).map(At::Tile);
    };
    use world::built::FixtureKind as F;
    let fixture = b.levels.iter().flat_map(|l| l.fixtures.iter().map(move |f| (l.nr, f))).find(|(_, f)| matches!(f.kind, F::Counter | F::Shelf | F::Cupboard | F::Barrel | F::Chest | F::Table));
    if let Some((level, f)) = fixture {
        return Some(At::Floor { place, level, x: (f.floor.x0 + f.floor.x1) / 2, y: (f.floor.y0 + f.floor.y1) / 2 });
    }
    let tile_cm = i32::from(world.params.tile_cm);
    b.levels.iter().find_map(|l| {
        (0..l.rooms.len()).find_map(|room| b.spare_cells(l.nr, room, tile_cm).first().map(|c| At::Floor { place, level: l.nr, x: c.middle().0, y: c.middle().1 }))
    })
}
