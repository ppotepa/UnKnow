//! The light of the town: the places that glow, the shade of the sun, and the lifted tiles near a window or a door.

use super::*;
use super::lights::Lights;

/// The buildings that show a light: those with someone inside who is awake, and a public place
/// while it is open (the inn at its hours). Their windows take the warm colour from the palette,
/// which follows the light of the minute, so a glow fades in as the light falls. Nothing is lit by
/// full day, where the colours are the same.
pub(super) fn lit_places(g: &Game) -> Vec<&world::Place> {
    let now = g.sim.now();
    if !pal::glows(now.hour() * 60 + now.minute()) {
        return Vec::new();
    }
    let awake = |p: &world::Place| g.sim.bodies().iter().any(|b| b.inside == Some(p.id) && b.activity != Activity::Sleep);
    g.sim.world().places.iter().filter(|p| p.indoor && (awake(p) || g.public_open(p.id))).collect()
}

/// Whether the tile (x, y) lies in the footprint of a building.
pub(super) fn in_footprint(p: &world::Place, x: i32, y: i32) -> bool {
    (p.corner.x..p.corner.x + p.width).contains(&x) && (p.corner.y..p.corner.y + p.height).contains(&y)
}

/// Reach of a lit window's light, in tiles: the ground in front of the wall.
pub(super) const WINDOW_REACH: i32 = 2;
/// Reach of a hearth's light through the door of its building, in tiles.
pub(super) const DOOR_REACH: i32 = 3;

/// The sources of local light in view: each window of a lit building (a wall tile of its front
/// row), and the door of a lit building whose room has a hearth, the fire seen through the door.
/// Lamps, torches and fires outside are not in the world, so there are none.
pub(super) fn light_sources(g: &Game, lit: &[&world::Place]) -> Vec<light::Source> {
    let world = g.sim.world();
    let mut out = Vec::new();
    for p in lit {
        for y in p.corner.y..p.corner.y + p.height {
            for x in p.corner.x..p.corner.x + p.width {
                // Only the south face shows its windows: a wall with open ground to the south. The other walls
                // would make a glow round the whole building, boxed by its footprint.
                let front = world.map.get(Pos::new(x, y)) == Tile::Wall && world.map.get(Pos::new(x, y + 1)) != Tile::Wall;
                if front {
                    out.push(light::Source { x, y, reach: WINDOW_REACH });
                }
            }
        }
        if rooms::lay(world, p.id).furniture.iter().any(|(f, _)| *f == rooms::Furn::Hearth) {
            out.push(light::Source { x: p.entry.x, y: p.entry.y, reach: DOOR_REACH });
        }
    }
    out
}

/// How tall a tile stands for the shadow it throws, in 16ths of a tile: buildings 20, trees 14,
/// the well and the stall 12, rocks 6; lamps, fences and flat ground cast none. The tiles with a
/// height block the light of a lamp (`lights::lamp_grid`).
pub(super) fn cast_height(tile: Tile) -> u32 {
    match tile {
        Tile::Wall | Tile::Roof | Tile::Door => 20,
        Tile::Tree => 14,
        Tile::Well | Tile::Stall => 12,
        // A lamp is a slim post: it throws no tile of shadow and lets other lamps' light past.
        Tile::Lamp => 0,
        Tile::Rock => 6,
        _ => 0,
    }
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

/// Lifts the ground of one flat tile at its place on the screen `at`, `t` pixels a tile, where the local
/// light of the frame reaches it (`lights::Lights`). From 32 pixels a tile, the light is worked out once for
/// each 2 by 2 block of world pixels and shared by its four pixels: the warm bands hide the difference. A
/// lamp's shadow bits (`blocked`) are read per pixel, and a pixel whose bits differ from its block's takes
/// its own light. Each pixel takes the warm level of its light (`lights::warm_level`) and the warm shade of
/// the colour drawn there (`palette::Shades::warm`).
pub(super) fn lift_tile(
    c: &mut Canvas,
    v: pane::Rect,
    local: &Lights,
    map: &world::Map,
    tile: (i32, i32),
    at: (i32, i32),
    t: i32,
    blocked: impl Fn(i32, i32) -> u32,
) {
    let near = local.near_of(map, tile);
    if near.is_empty() {
        return;
    }
    let shades = lights::shades();
    let block = if t >= 32 { 2 } else { 1 };
    for by in (0..t).step_by(block as usize) {
        for bx in (0..t).step_by(block as usize) {
            // The first pixel of the block gives the block's light.
            let (ax, ay) = (tile.0 * t + bx, tile.1 * t + by);
            let anchor_bits = blocked(ax, ay);
            let anchor = local.value(&near, t, ax, ay, anchor_bits);
            for py in by..(by + block).min(t) {
                for px in bx..(bx + block).min(t) {
                    let (sx, sy) = (at.0 + px, at.1 + py);
                    if !v.contains(sx, sy) {
                        continue;
                    }
                    let (wx, wy) = (tile.0 * t + px, tile.1 * t + py);
                    let bits = if (px, py) == (bx, by) { anchor_bits } else { blocked(wx, wy) };
                    let f = if bits == anchor_bits { anchor } else { local.value(&near, t, wx, wy, bits) };
                    local.record(wx, wy, f);
                    let level = lights::warm_level(f);
                    if level == 0 {
                        continue;
                    }
                    if let Some(i) = c.at(sx, sy) {
                        c.pixel(sx, sy, shades.warm(i, level));
                    }
                }
            }
        }
    }
}
