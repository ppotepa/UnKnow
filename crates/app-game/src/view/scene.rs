//! The pictures set in the world (decision 315): buildings, trees and yard props, each a cached cell put into the
//! depth list by its foot, so that a figure behind a crown or a roof is under it and one in front is over it.

use super::layers::{Layer, What};
use super::sprites::Placed;
use crate::game::Game;
use world::{Pos, Tile};

/// Ranks in a tie of bases: a building under a tree under a prop.
const BUILDING: u8 = 1;
const STANDING: u8 = 2;

/// The sprites in view, as layers. `first` and `count` are the tiles in view.
pub(super) fn sprites(g: &Game, first: (i32, i32), count: (i32, i32)) -> Vec<Layer> {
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
        Tile::Tree => true,
        Tile::Wall | Tile::Roof | Tile::Door => {
            let p = Pos::new(x, y);
            g.sim.world().places.iter().any(|pl| pl.indoor && super::lighting::in_footprint(pl, p.x, p.y))
        }
        _ => false,
    }
}

/// Whether a tile's look comes whole from the ground chunks: plain ground and what stands on it as a sprite.
/// Water and paths (which join their neighbours and move), fences, rocks, the well, stalls and lamps are drawn tile
/// by tile over the chunk.
pub(super) fn in_chunk(tile: Tile) -> bool {
    matches!(tile, Tile::Grass | Tile::Tuft | Tile::Dirt | Tile::Field | Tile::Tree)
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
    for y in y0..y1 {
        let row = ((y - at.1) * cell.w) as usize;
        for x in x0..x1 {
            c.pixel(x, y, cell.px[row + (x - at.0) as usize]);
        }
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
    lamps: &[(present::light::Source, std::rc::Rc<present::light::Grid>)],
) {
    let lights: Vec<(i32, i32)> = windows.iter().map(|s| (s.x, s.y)).chain(lamps.iter().map(|(s, _)| (s.x, s.y))).collect();
    super::water::water_over(c, g, v, cam, view.0, view.1, &lights);
}

/// What lies over the whole scene outdoors: the night's darkness away from the light (view/night.rs, decision
/// 318), then the weather and the chimneys' smoke (view/weather.rs).
pub(super) fn air(c: &mut present::canvas::Canvas, g: &Game, v: pane::Rect, cam: (i32, i32), first: (i32, i32), n: (i32, i32)) {
    use present::light;
    let t = g.tile;
    let now = g.sim.now();
    let minute = now.hour() * 60 + now.minute();
    let lit = super::lighting::lit_places(g);
    if light::fade(minute) > 0 {
        let windows = super::lighting::light_sources(g, &lit);
        let lamps = super::lights::lamp_sources(g, first, n);
        let fade = light::fade(minute);
        // Which tiles any light reaches at all, so that a dark pixel costs one look-up.
        let (w, h) = (n.0 + 2, n.1 + 2);
        let mut reach = vec![false; (w * h) as usize];
        for s in windows.iter().chain(lamps.iter().map(|(s, _)| s)) {
            for y in s.y - s.reach..=s.y + s.reach {
                for x in s.x - s.reach..=s.x + s.reach {
                    let (i, j) = (x - first.0 + 1, y - first.1 + 1);
                    if (0..w).contains(&i) && (0..h).contains(&j) {
                        reach[(j * w + i) as usize] = true;
                    }
                }
            }
        }
        let lit_at = |wx: i32, wy: i32| {
            let (i, j) = (wx.div_euclid(t) - first.0 + 1, wy.div_euclid(t) - first.1 + 1);
            if !(0..w).contains(&i) || !(0..h).contains(&j) || !reach[(j * w + i) as usize] {
                return 0;
            }
            light::intensity_at(&windows, t, wx, wy).max(light::intensity_with(lamps.iter(), t, wx, wy)) * fade / light::FULL
        };
        super::night::darkness(c, v, cam, t, minute, now.moon(), lit_at);
    }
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
