//! The light of the town: the places that glow, the shade of the sun, and the lifted tiles near a window or a door.

use super::room_light::place_fire;
use super::*;
use present::lighting::Fire;

/// The buildings that show a light: a home when its hearth burns (decision 350, K17: a cold hearth, a dark
/// window; with embers only a faint glow, see `light_sources`), any other building with someone inside who is
/// awake, and a public place while it is open (the inn at its hours). Their windows take the warm colour from
/// the palette, which follows the light of the minute, so a glow fades in as the light falls. Nothing is lit by
/// full day, where the colours are the same.
pub(super) fn lit_places(g: &Game) -> Vec<&world::Place> {
    let now = g.sim.now();
    if !pal::glows(now.hour() * 60 + now.minute()) {
        return Vec::new();
    }
    let awake = |p: &world::Place| g.sim.bodies().iter().any(|b| b.inside == Some(p.id) && b.activity != Activity::Sleep);
    let lit = |p: &world::Place| match p.kind {
        world::PlaceKind::Home => matches!(place_fire(g, p), Some(Fire::Hearth | Fire::Embers)),
        _ => awake(p) || g.public_open(p.id),
    };
    g.sim.world().places.iter().filter(|p| p.indoor && lit(p)).collect()
}

/// Whether the tile (x, y) lies in the footprint of a building.
pub(super) fn in_footprint(p: &world::Place, x: i32, y: i32) -> bool {
    (p.corner.x..p.corner.x + p.width).contains(&x) && (p.corner.y..p.corner.y + p.height).contains(&y)
}

/// Reach of a lit window's light, in tiles: the ground in front of the wall. A home whose hearth is down to
/// embers shows its windows at half of it.
pub(super) const WINDOW_REACH: i32 = 2;
const EMBER_WINDOW_REACH: i32 = 1;
/// Reach of a hearth's light through the door of its building, in tiles.
pub(super) const DOOR_REACH: i32 = 3;

/// The sources of local light in view: each window of a lit building (a wall tile of its front
/// row), and the door of a lit building whose room has a hearth, the fire seen through the door.
/// Lamps, torches and fires outside are not in the world, so there are none.
pub(super) fn light_sources(g: &Game, lit: &[&world::Place]) -> Vec<light::Source> {
    let world = g.sim.world();
    let mut out = Vec::new();
    for p in lit {
        let reach = if p.kind == world::PlaceKind::Home && place_fire(g, p) == Some(Fire::Embers) { EMBER_WINDOW_REACH } else { WINDOW_REACH };
        for y in p.corner.y..p.corner.y + p.height {
            for x in p.corner.x..p.corner.x + p.width {
                // Only the south face shows its windows: a wall with open ground to the south. The other walls
                // would make a glow round the whole building, boxed by its footprint.
                let front = world.map.get(Pos::new(x, y)) == Tile::Wall && world.map.get(Pos::new(x, y + 1)) != Tile::Wall;
                if front {
                    out.push(light::Source { x, y, reach });
                }
            }
        }
        if rooms::lay(world, p.id).furniture.iter().any(|(f, _)| *f == rooms::Furn::Hearth) {
            out.push(light::Source { x: p.entry.x, y: p.entry.y, reach: DOOR_REACH });
        }
    }
    out
}

/// The sun moves in steps of this many game minutes for the shadows; the mask is rebuilt on a step.
pub(crate) const SUN_STEP: u32 = 10;

/// The sun of a minute, held to its step.
pub(super) fn stepped_sun(minute: u32) -> (u32, Option<light::Sun>) {
    let m = minute % (24 * 60) / SUN_STEP * SUN_STEP;
    (m, light::sun(m))
}

/// Whether a tile stops light: the walls and roofs of buildings, their doors, trees and rocks.
pub(super) fn stops_light(map: &world::Map, x: i32, y: i32) -> bool {
    matches!(map.get(Pos::new(x, y)), Tile::Wall | Tile::Roof | Tile::Door | Tile::Tree | Tile::Rock)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cold_hearth_lights_no_window_outdoors() {
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        let (mut cold, mut burning) = (0, 0);
        for _ in 0..12 {
            // 20:00 of each day: a hearth that is lit burns, one in eight evenings it stays cold.
            let now = g.sim.now().0 % kernel::GameTime::DAY;
            let want = 20 * kernel::GameTime::HOUR;
            g.sim.advance(((want + kernel::GameTime::DAY - now) % kernel::GameTime::DAY + kernel::GameTime::DAY) as u32);
            let lit = lit_places(&g);
            for p in g.sim.world().places.iter().filter(|p| p.indoor && p.kind == world::PlaceKind::Home) {
                let glows = lit.iter().any(|q| q.id == p.id);
                match place_fire(&g, p) {
                    None => {
                        cold += 1;
                        assert!(!glows, "{} has a cold hearth and a lit window", p.name);
                    }
                    Some(Fire::Hearth) => {
                        burning += 1;
                        assert!(glows, "{} has a burning hearth and a dark window", p.name);
                    }
                    Some(_) => {}
                }
            }
        }
        assert!(cold > 0 && burning > 0, "cold {cold}, burning {burning}: both must occur in 12 evenings");
    }
}
