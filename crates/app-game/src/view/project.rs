//! The one projection between the world and the frame: where a spot of the world is on the frame, and what a pixel of
//! the frame shows. Everything drawn over the world and every click on it asks here. The answers are those of the last
//! picture drawn; before the first, and in the dark between two places, there are none. This file has the mapping of
//! places and boxes; what a click finds is in `pick`, the rings and outlines in `marks`, and both are reached from here.

use super::stage::{outer_door, TILE_POINTS};
use super::ZOOM_MAX;
use crate::game::{spot_of_tile, spot_on, Game};
use crate::pointer::Goal;
use kernel::PersonId;
use setting::{Pick, Spot};
use world::built::Rect;
use world::Pos;

pub(crate) use super::marks::{foot, outline, ring};
#[cfg(test)]
pub(crate) use super::pick::pixel_of;
#[cfg(test)]
use super::pick::picked;
#[cfg(test)]
use crate::game::Fix;
#[cfg(test)]
use world::built::{Cell, FixtureKind, UNIT};
pub(crate) use super::pick::{behind, pick, pick_pile, runs};

/// A box of the frame: its corner, its width and its height.
pub(crate) type Box4 = (i32, i32, i32, i32);

/// How far words hang over a head, in pixels of the frame.
const OVER_HEAD: i32 = 3;
/// The height of a grown person nobody has drawn yet, in metres.
const GROWN: f64 = 1.78;
/// How near the sides of the world words may point, in pixels.
const EDGE: i32 = 10;
/// The height of a door's handle, in metres.
const HANDLE: f64 = 1.05;

/// The fineness of the picture and its zoom.
pub(super) fn scale(g: &Game) -> (i32, i32) {
    (g.screen.fine.max(1), g.zoom.clamp(1, ZOOM_MAX))
}

/// Pixels of the frame that a tile takes across.
pub(crate) fn tile_px(g: &Game) -> i32 {
    let (fine, zoom) = scale(g);
    (TILE_POINTS * zoom / fine).max(1)
}

/// A point of the picture as a pixel of the frame, in the world's rectangle or out of it.
fn on_frame(g: &Game, [x, y]: [f64; 2]) -> (i32, i32) {
    let ((fine, zoom), v) = (scale(g), g.screen.world);
    let of = |p: f64| (p * f64::from(zoom) / f64::from(fine)).floor().clamp(-1e5, 1e5) as i32;
    (v.x + of(x), v.y + of(y))
}

/// The point of the picture in the middle of a pixel of the frame.
pub(super) fn in_picture(g: &Game, x: i32, y: i32) -> (f64, f64) {
    let ((fine, zoom), v) = (scale(g), g.screen.world);
    let of = |p: i32| (f64::from(p) + 0.5) * f64::from(fine) / f64::from(zoom);
    (of(x - v.x), of(y - v.y))
}

/// The world as it was last drawn; none in the dark of a passage.
pub(super) fn shown(g: &Game) -> Option<&super::Stage> {
    g.stage.as_deref().filter(|s| s.passing.is_none())
}

/// Where a point `up` centimetres over a spot of the player's floor is on the frame; none when it is out of the picture.
pub(crate) fn spot_px(g: &Game, spot: Spot, up: i32) -> Option<(i32, i32)> {
    shown(g)?.setting.see(spot, up).map(|p| on_frame(g, p))
}

/// The same for a place in metres, which may be out of the picture.
fn place_px(g: &Game, place: [f64; 3]) -> Option<(i32, i32)> {
    shown(g)?.setting.toward_place(place).map(|p| on_frame(g, p))
}

/// Where a person or the player is.
pub(super) fn whose(g: &Game, who: PersonId) -> Spot {
    if who == g.player { g.spot() } else { g.spot_of(who) }
}

/// The top of a person's head, in metres: as they were last drawn, else as a grown person stands.
fn crown(g: &Game, who: PersonId) -> Option<[f64; 3]> {
    let stage = shown(g)?;
    stage.crown(who).or_else(|| {
        let spot = whose(g, who);
        let [x, y, z] = stage.setting.metres(spot);
        (spot.floor == g.spot().floor).then_some([x, y + GROWN, z])
    })
}

/// Where words over a person's head hang on the frame; none when the head is out of the picture.
pub(crate) fn head(g: &Game, who: PersonId) -> Option<(i32, i32)> {
    let (x, y) = place_px(g, crown(g, who)?)?;
    g.screen.world.contains(x, y).then_some((x, y - OVER_HEAD))
}

/// The same for who speaks: a head out of the picture hangs its words at the edge of the world. On the street that is
/// so only for who is seen in part; in a room for everybody in it.
pub(crate) fn mouth(g: &Game, who: PersonId) -> Option<(i32, i32)> {
    let (x, y) = place_px(g, crown(g, who)?)?;
    let v = g.screen.world;
    (g.indoors() || person_box(g, who).is_some()).then(|| (x.clamp(v.x + EDGE, v.x + v.w - 1 - EDGE), (y - OVER_HEAD).clamp(v.y, v.y + v.h - 1)))
}

/// True when neither the head nor the chest of a person is seen: something stands before them.
pub(crate) fn hidden(g: &Game, who: PersonId) -> bool {
    let (Some(stage), Some([x, y, z])) = (shown(g), crown(g, who)) else { return true };
    [0.12, 0.5].iter().all(|down| {
        let Some([px, py]) = stage.setting.toward_place([x, y - down, z]) else { return true };
        stage.setting.before(px, py, whose(g, who)) && stage.setting.pick(px, py) != Some(Pick::Person(who.0))
    })
}

/// The part of the world's rectangle that a box takes.
fn clipped(g: &Game, (x0, y0): (i32, i32), (x1, y1): (i32, i32)) -> Option<Box4> {
    let v = g.screen.world;
    let ((x0, y0), (x1, y1)) = ((x0.max(v.x), y0.max(v.y)), (x1.min(v.x + v.w), y1.min(v.y + v.h)));
    (x1 > x0 && y1 > y0).then_some((x0, y0, x1 - x0, y1 - y0))
}

/// The box round some places, in metres, within the world's rectangle.
fn round(g: &Game, places: impl IntoIterator<Item = [f64; 3]>) -> Option<Box4> {
    let seen: Vec<(i32, i32)> = places.into_iter().filter_map(|p| place_px(g, p)).collect();
    let (x0, x1) = (seen.iter().map(|p| p.0).min()?, seen.iter().map(|p| p.0).max()?);
    let (y0, y1) = (seen.iter().map(|p| p.1).min()?, seen.iter().map(|p| p.1).max()?);
    clipped(g, (x0, y0), (x1 + 1, y1 + 1))
}

/// Whether somebody may show in the picture at all, asked before anything that costs more. Only out of doors: there the
/// camera looks down evenly, and nobody whose feet are four tiles outside the world's rectangle reaches into it.
pub(crate) fn may_show(g: &Game, who: PersonId) -> bool {
    let Some(stage) = shown(g) else { return false };
    if g.indoors() {
        return true;
    }
    let Some(p) = stage.setting.toward(whose(g, who), 0) else { return true };
    let ((x, y), v, m) = (on_frame(g, p), g.screen.world, 4 * tile_px(g));
    (v.x - m..v.x + v.w + m).contains(&x) && (v.y - m..v.y + v.h + m).contains(&y)
}

/// The box of a person on the frame, from the top of the head to the feet; found once a frame.
pub(crate) fn person_box(g: &Game, who: PersonId) -> Option<Box4> {
    shown(g)?;
    let stood = (whose(g, who), crown(g, who).map(|c| c.map(f64::to_bits)));
    crate::bubbles::person_box(g, who, stood, || box_of_person(g, who))
}

fn box_of_person(g: &Game, who: PersonId) -> Option<Box4> {
    if !may_show(g, who) {
        return None;
    }
    let setting = &shown(g)?.setting;
    let at = whose(g, who);
    let [lo, hi] = setting.extent(&Pick::Person(who.0)).or_else(|| {
        let [x, y, z] = setting.metres(at);
        (at.floor == g.spot().floor).then_some([[x - 0.25, y, z - 0.25], [x + 0.25, y + GROWN, z + 0.25]])
    })?;
    // a hand raised over the head is left out
    let top = crown(g, who).map_or(hi[1], |c| c[1].min(hi[1]));
    // the middles of the sides: the corners of the box round somebody are empty
    let mid = |a: usize| (lo[a] + hi[a]) / 2.0;
    let (x, y, w, h) = round(g, [lo[1], top].into_iter().flat_map(|y| [[lo[0], y, mid(2)], [hi[0], y, mid(2)], [mid(0), y, lo[2]], [mid(0), y, hi[2]]]))?;
    // seen from above, the far side of the box ends higher than the head
    let down = crown(g, who).and_then(|c| place_px(g, c)).map_or(0, |c| (c.1 - y).clamp(0, h - 1));
    Some((x, y + down, w, h - down))
}

/// The box round the solids that show something.
fn solids(g: &Game, pick: &Pick) -> Option<Box4> {
    let [lo, hi] = shown(g)?.setting.extent(pick)?;
    round(g, (0..8).map(|n| [if n & 1 == 0 { lo[0] } else { hi[0] }, if n & 2 == 0 { lo[1] } else { hi[1] }, if n & 4 == 0 { lo[2] } else { hi[2] }]))
}

/// The square a flat picture of a tile is drawn in: its foot is the middle of the tile. It may reach out of the world.
pub(crate) fn flat_box(g: &Game, at: Pos) -> Option<Box4> {
    let (setting, t) = (&shown(g)?.setting, tile_px(g));
    let (x, y) = on_frame(g, setting.toward(spot_of_tile(at), 0)?);
    clipped(g, (x - t / 2, y + t / 4 - t), (x + t / 2, y + t / 4))?;
    Some((x - t / 2, y + t / 4 - t, t, t))
}

/// What a flat picture covers: its square, and for the board, which is taller, what stands over it.
pub(super) fn flat_shape(g: &Game, at: Pos) -> Option<Box4> {
    let (x, y, w, h) = flat_box(g, at)?;
    let up = if at == g.board.at { (crate::beasts::board_height(h) - h).max(0) } else { 0 };
    Some((x, y - up, w, h + up))
}

/// The box round a rectangle of the player's floor, in units.
pub(super) fn ground(g: &Game, r: Rect) -> Option<Box4> {
    let setting = &shown(g)?.setting;
    round(g, [(r.x0, r.y0), (r.x1, r.y0), (r.x0, r.y1), (r.x1, r.y1)].map(|(x, y)| setting.metres(spot_on(g.floor, x, y))))
}

/// What the picture calls a goal; none for ground and for flat pictures.
pub(super) fn named(g: &Game, goal: Goal) -> Option<Pick> {
    Some(match goal {
        Goal::Person(p) => Pick::Person(p.0),
        Goal::Fixture(f) => Pick::Fixture { place: f.place, level: f.level, fixture: f.nr, part: String::new() },
        Goal::Thing(p) => Pick::Tile(p),
        Goal::Door(place) => Pick::Door { place, level: 0, opening: outer_door(g.sim.world().building(place)?)? },
        Goal::Exit => Pick::Door { place: g.room_place()?, level: 0, opening: outer_door(g.building()?)? },
        Goal::Way(level, opening) => Pick::Door { place: g.room_place()?, level, opening },
        Goal::Beast(_) | Goal::Board | Goal::Tile(_) | Goal::Cell(..) => return None,
    })
}

/// The box round a goal on the frame, within the world.
pub(crate) fn box_of(g: &Game, goal: Goal) -> Option<Box4> {
    let flat = |at| flat_shape(g, at).and_then(|(x, y, w, h)| clipped(g, (x, y), (x + w, y + h)));
    match goal {
        Goal::Person(p) => person_box(g, p),
        Goal::Beast(i) => flat(g.beasts.get(i)?.at),
        Goal::Board => flat(g.board.at),
        Goal::Tile(_) | Goal::Cell(..) => ground(g, foot(g, goal)?.0),
        Goal::Exit | Goal::Door(_) | Goal::Way(..) | Goal::Thing(_) | Goal::Fixture(_) => solids(g, &named(g, goal)?),
    }
}

/// Where a mark over a goal has its foot: on top of the head, of the solid or of the flat picture.
pub(crate) fn top(g: &Game, goal: Goal) -> Option<(i32, i32)> {
    let v = g.screen.world;
    if let Goal::Person(p) = goal {
        return head(g, p);
    }
    let (x, y) = match named(g, goal) {
        Some(pick) => {
            let [lo, hi] = shown(g)?.setting.extent(&pick)?;
            place_px(g, [(lo[0] + hi[0]) / 2.0, hi[1], (lo[2] + hi[2]) / 2.0])?
        }
        None => {
            let (x, y, w, _) = box_of(g, goal)?;
            (x + w / 2, y)
        }
    };
    v.contains(x, y).then_some((x, y))
}

/// What the words of an act at a goal stand beside: a door at the height of its handle, else the goal's box.
pub(crate) fn hold(g: &Game, goal: Goal) -> Option<Box4> {
    if !matches!(goal, Goal::Door(_) | Goal::Exit | Goal::Way(..)) {
        return box_of(g, goal);
    }
    let [lo, hi] = shown(g)?.setting.extent(&named(g, goal)?)?;
    let (x, y) = place_px(g, [(lo[0] + hi[0]) / 2.0, lo[1] + HANDLE, (lo[2] + hi[2]) / 2.0])?;
    clipped(g, (x - 1, y - 1), (x + 1, y + 1))
}

#[cfg(test)]
mod tests;
