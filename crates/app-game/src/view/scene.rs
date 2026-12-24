//! The pictures set in the world (decision 342): buildings, trees and yard props, each a cached cell put into the
//! depth list by its foot, so that a figure behind a crown or a roof is under it and one in front is over it.

use super::layers::{Layer, What};
use super::sprites::Placed;
use crate::game::Game;
use world::{Pos, Tile};

/// Ranks in a tie of bases: a building under a tree under a prop.
const BUILDING: u8 = 1;
const STANDING: u8 = 2;

/// The sprites in view, as layers. `first` and `count` are the tiles in view.
pub(super) fn sprites(g: &Game, first: (i32, i32), count: (i32, i32), lit_lamps: &[(i32, i32)]) -> Vec<Layer> {
    let t = g.tile;
    let world = g.sim.world();
    // Two tiles of margin round the view: a crown or a roof reaches past its tile.
    let view = ((first.0 - 2) * t, (first.1 - 2) * t, (count.0 + 4) * t, (count.1 + 6) * t);
    let mut out = Vec::new();
    let lit = super::lighting::lit_places(g);
    for place in world.places.iter().filter(|p| p.indoor && p.width > 0 && p.height > 0) {
        push(&mut out, view, building(g, place, t, &lit), BUILDING);
    }
    for s in super::trees::trees(g, first, count) {
        push(&mut out, view, s, STANDING);
    }
    for s in super::props::props(g) {
        push(&mut out, view, s, STANDING);
    }
    for s in lamps(g, first, count, lit_lamps) {
        push(&mut out, view, s, STANDING);
    }
    out
}

/// The lamps in view as pictures (art::things::lamp), lit or not, the flame in four frames; `lit` are the
/// tiles of the lamps that burn now (view/lights.rs).
fn lamps(g: &Game, first: (i32, i32), count: (i32, i32), lit: &[(i32, i32)]) -> Vec<Placed> {
    use super::sprites::{sprite, SpriteKey};
    use art::things::{lamp, lamp_foot, LampArt};
    let t = g.tile;
    let world = g.sim.world();
    let mut out = Vec::new();
    for y in first.1 - 1..first.1 + count.1 + 2 {
        for x in first.0 - 1..first.0 + count.0 + 1 {
            let pos = Pos::new(x, y);
            if world.map.get(pos) != Tile::Lamp {
                continue;
            }
            let (kind, n) = match world::lamps::lamp_kind(&world.map, &world.places, pos) {
                world::lamps::LampKind::Post => (LampArt::Post, 0u16),
                world::lamps::LampKind::Lantern => (LampArt::Lantern, 1),
                world::lamps::LampKind::Brazier => (LampArt::Brazier, 2),
            };
            let on = lit.contains(&(x, y));
            let flame = if on { ((g.anim / 7 + (x * 3 + y) as u64) % 4) as u8 } else { 0 };
            let cell = sprite(SpriteKey::Other(1100 + n * 2 + on as u16, u64::from(flame), t), move || lamp(kind, on, flame, t));
            let (fx, fy) = lamp_foot(kind, t);
            out.push(Placed { x: x * t + t / 2, y: y * t + t, cell, fx, fy });
        }
    }
    out
}

/// A building's picture. Its facade reads the residents' purses and the rooms, so it is worked out once an hour of
/// game time and a change of the lit places, not every frame.
fn building(g: &Game, place: &world::Place, t: i32, lit: &[&world::Place]) -> Placed {
    let facade = facade_cached(g, place, lit);
    crate::facade::sprite_of(place, facade, t)
}

/// The facade of a building, worked out once an hour of game time and a change of its light.
fn facade_cached(g: &Game, place: &world::Place, lit: &[&world::Place]) -> art::buildings::FacadeArt {
    let now = g.sim.now();
    let hour = now.day() * 24 + now.hour() as u64;
    let is_lit = lit.iter().any(|p| p.id == place.id);
    let key = (place.id.0, hour, is_lit);
    FACADES.with(|f| {
        let mut f = f.borrow_mut();
        if let Some(a) = f.get(&key) {
            return *a;
        }
        if f.len() > 256 {
            f.clear();
        }
        let a = crate::facade::facade_of(g, place, lit);
        f.insert(key, a);
        a
    })
}

thread_local! {
    static FACADES: std::cell::RefCell<std::collections::BTreeMap<(u32, u64, bool), art::buildings::FacadeArt>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

fn push(out: &mut Vec<Layer>, view: (i32, i32, i32, i32), s: Placed, rank: u8) {
    let layer = Layer { base: s.y, rank, x: s.x, what: What::Sprite(s.cell, s.fx, s.fy) };
    if super::layers::overlaps(layer.bounds(0), view) {
        out.push(layer);
    }
}

/// Whether a tile's own standing art is replaced by a sprite: trees by the tree sprites, the walls, roofs and doors
/// of a building by its facade. Such a tile draws only its ground and is never drawn again over a mover.
pub(super) fn drawn_by_sprite(g: &Game, x: i32, y: i32, tile: Tile) -> bool {
    match tile {
        Tile::Tree | Tile::Lamp => true,
        Tile::Wall | Tile::Roof | Tile::Door => {
            let p = Pos::new(x, y);
            g.sim.world().places.iter().any(|pl| pl.indoor && super::lighting::in_footprint(pl, p.x, p.y))
        }
        _ => false,
    }
}

/// Whether a tile's look comes whole from the ground chunks: plain ground and what stands on it as a sprite.
/// Water and paths (which join their neighbours and move), fences, rocks, the well and stalls are drawn tile by
/// tile over the chunk; a lamp is a picture over the chunk's grass.
pub(super) fn in_chunk(tile: Tile) -> bool {
    matches!(tile, Tile::Grass | Tile::Tuft | Tile::Dirt | Tile::Field | Tile::Tree | Tile::Lamp)
}

/// The ground chunks under the view, each drawn once and copied here, clipped to the world's rectangle.
pub(super) fn ground(c: &mut present::canvas::Canvas, g: &Game, v: pane::Rect, cam: (i32, i32), first: (i32, i32), n: (i32, i32)) {
    use super::ground_cache::{chunk, SIDE};
    let t = g.tile;
    let (cx0, cy0) = (first.0.div_euclid(SIDE), first.1.div_euclid(SIDE));
    let (cx1, cy1) = ((first.0 + n.0).div_euclid(SIDE), (first.1 + n.1).div_euclid(SIDE));
    for cy in cy0..=cy1 {
        for cx in cx0..=cx1 {
            let cell = chunk(g, cx, cy, t);
            copy_clipped(c, v, (cx * SIDE * t - cam.0, cy * SIDE * t - cam.1), &cell);
        }
    }
}

/// An opaque cell onto the canvas at `at`, only where it lies inside `v`.
fn copy_clipped(c: &mut present::canvas::Canvas, v: pane::Rect, at: (i32, i32), cell: &art::Cell) {
    let (x0, x1) = (at.0.max(v.x), (at.0 + cell.w).min(v.x + v.w));
    let (y0, y1) = (at.1.max(v.y), (at.1 + cell.h).min(v.y + v.h));
    if x0 >= x1 {
        return;
    }
    for y in y0..y1 {
        let row = ((y - at.1) * cell.w + (x0 - at.0)) as usize;
        c.put_row(x0, y, &cell.px[row..row + (x1 - x0) as usize]);
    }
}

/// Foam and the glints of lit lamps and windows on the water (view/water.rs), over the ground and under the figures.
pub(super) fn water(
    c: &mut present::canvas::Canvas,
    g: &Game,
    v: pane::Rect,
    cam: (i32, i32),
    view: ((i32, i32), (i32, i32)),
    windows: &[present::light::Source],
    lamps: &[super::lights::Lamp],
) {
    let lights: Vec<(i32, i32)> = windows.iter().map(|s| (s.x, s.y)).chain(lamps.iter().map(|l| (l.x, l.y))).collect();
    super::water::water_over(c, g, v, cam, view.0, view.1, &lights);
}

/// The world rectangle's indices once the world is drawn: a pixel still so at the end of the frame takes the light.
pub(super) fn snapshot(c: &present::canvas::Canvas, v: pane::Rect, mut out: Vec<u8>) -> Vec<u8> {
    let w = v.w.max(0) as usize;
    out.resize(w * v.h.max(0) as usize, 0);
    if w > 0 {
        for (k, row) in out.chunks_exact_mut(w).enumerate() {
            c.read_row(v.x, v.y + k as i32, row, 0);
        }
    }
    out
}

/// What lies over the whole scene outdoors: the weather and the chimneys' smoke (view/weather.rs); the night's
/// darkness is the light map's (view/lightmap.rs).
pub(super) fn air(c: &mut present::canvas::Canvas, g: &Game, v: pane::Rect, cam: (i32, i32)) {
    let t = g.tile;
    let lit = super::lighting::lit_places(g);
    let chimneys: Vec<(i32, i32)> = g
        .sim
        .world()
        .places
        .iter()
        .filter(|p| p.indoor && p.width > 0 && p.height > 0)
        .filter_map(|p| {
            let f = facade_cached(g, p, &lit);
            let col = f.chimney.filter(|_| f.smoke)?;
            Some(((p.corner.x + col as i32) * t + t / 2, p.corner.y * t - t / 2))
        })
        .collect();
    super::weather::weather(c, g, v, cam, &chimneys);
}
