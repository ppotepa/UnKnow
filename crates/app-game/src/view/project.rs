//! The one projection between the world and the frame: where a spot of the world is on the frame, and what a pixel of
//! the frame shows. Everything drawn over the world and every click on it asks here. The answers are those of the last
//! picture drawn; before the first, and in the dark between two places, there are none.

use super::stage::{dropped, TILE_POINTS};
use super::ZOOM_MAX;
use crate::game::{spot_of_tile, spot_on, Game};
use crate::hover::Piece;
use crate::pointer::Goal;
use kernel::PersonId;
use setting::{Pick, Spot};
use world::built::{Cell, OpeningKind, UNIT};
use world::Pos;

/// A box of the frame: its corner, its width and its height.
pub(crate) type Box4 = (i32, i32, i32, i32);

/// How far words hang over a head, in centimetres.
const OVER_HEAD: i32 = 20;
/// The height of a grown person nobody has drawn yet, in centimetres.
const GROWN: i32 = 178;

/// The fineness of the picture and its zoom.
fn scale(g: &Game) -> (i32, i32) {
    (g.screen.fine.max(1), g.zoom.clamp(1, ZOOM_MAX))
}

/// Pixels of the frame that a tile takes across.
pub(crate) fn tile_px(g: &Game) -> i32 {
    let (fine, zoom) = scale(g);
    (TILE_POINTS * zoom / fine).max(1)
}

/// Where a point `up` centimetres over a spot of the player's floor is on the frame; none when it is out of the picture.
pub(crate) fn spot_px(g: &Game, spot: Spot, up: i32) -> Option<(i32, i32)> {
    let stage = g.stage.as_ref().filter(|s| s.passing.is_none())?;
    let [x, y] = stage.setting.see(spot, up)?;
    let ((fine, zoom), v) = (scale(g), g.screen.world);
    let of = |p: f64| (p * f64::from(zoom) / f64::from(fine)).floor() as i32;
    Some((v.x + of(x), v.y + of(y)))
}

/// Where a person or the player is.
fn whose(g: &Game, who: PersonId) -> Spot {
    if who == g.player { g.spot() } else { g.spot_of(who) }
}

/// How tall a person stands now, in centimetres.
fn tall(g: &Game, who: PersonId) -> i32 {
    g.stage.as_ref().and_then(|s| s.top_cm(who, whose(g, who))).unwrap_or(GROWN)
}

/// Where words over a person's head hang on the frame.
pub(crate) fn head(g: &Game, who: PersonId) -> Option<(i32, i32)> {
    spot_px(g, whose(g, who), tall(g, who) + OVER_HEAD)
}

/// The box of a person on the frame, from the top of the head to the feet.
pub(crate) fn person_box(g: &Game, who: PersonId) -> Option<Box4> {
    let spot = whose(g, who);
    let (x, y) = spot_px(g, spot, 0).or_else(|| spot_px(g, spot, tall(g, who) / 2))?;
    let top = spot_px(g, spot, tall(g, who)).map_or(y - tile_px(g), |p| p.1);
    let half = ((y - top) / 4).max(tile_px(g) / 4);
    Some((x - half, top, 2 * half, (y - top).max(1)))
}

/// The box round some points of the picture, each a spot and its height in centimetres.
fn round(g: &Game, points: impl IntoIterator<Item = (Spot, i32)>) -> Option<Box4> {
    let seen: Vec<(i32, i32)> = points.into_iter().filter_map(|(s, up)| spot_px(g, s, up)).collect();
    let (x0, x1) = (seen.iter().map(|p| p.0).min()?, seen.iter().map(|p| p.0).max()?);
    let (y0, y1) = (seen.iter().map(|p| p.1).min()?, seen.iter().map(|p| p.1).max()?);
    Some((x0, y0, (x1 - x0).max(1), (y1 - y0).max(1)))
}

/// The points of a box that stands on a rectangle of a floor.
fn standing((x0, y0, x1, y1): (i32, i32, i32, i32), of: Spot, up: i32) -> impl Iterator<Item = (Spot, i32)> {
    [0, up].into_iter().flat_map(move |h| [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].into_iter().map(move |(x, y)| (Spot { x, y, ..of }, h)))
}

/// The points of a box that stands on a tile of the street.
fn on_tile(p: Pos, up: i32) -> impl Iterator<Item = (Spot, i32)> {
    standing((p.x * UNIT, p.y * UNIT, (p.x + 1) * UNIT - 1, (p.y + 1) * UNIT - 1), spot_of_tile(p), up)
}

/// The box round a goal on the frame.
pub(crate) fn box_of(g: &Game, goal: Goal) -> Option<Box4> {
    match goal {
        Goal::Person(p) => person_box(g, p),
        Goal::Beast(i) => round(g, on_tile(g.beasts.get(i)?.at, 60)),
        Goal::Door(id) => round(g, on_tile(g.sim.world().building(id)?.door.tile(), 200)),
        Goal::Board => round(g, on_tile(g.board.at, 170)),
        Goal::Exit => {
            let c = g.building()?.door;
            let ((x, y), r) = (c.middle(), UNIT * 3 / 8);
            round(g, standing((x - r, y - r / 2, x + r, y + r / 2), g.spot(), 200))
        }
        Goal::Tile(p) => round(g, on_tile(p, 0)),
        Goal::Thing(p) => {
            let up = match crate::hover::piece(g, p)? {
                Piece::Tree => 320,
                Piece::Stall => 230,
                Piece::Well => 190,
                _ => 100,
            };
            round(g, on_tile(p, up))
        }
        Goal::Fixture(f) => {
            let r = g.fixture(f)?.floor;
            round(g, standing((r.x0, r.y0, r.x1, r.y1), Spot { floor: spot_on(sim::Floor::In { place: f.place, level: f.level }, 0, 0).floor, x: 0, y: 0 }, 90))
        }
        Goal::Cell(level, c) => {
            let (x, y) = c.middle();
            round(g, [(spot_on(sim::Floor::In { place: g.room_place()?, level }, x, y), 0)])
        }
    }
}

/// What the picture shows at a pixel of the frame, as `setting` names it.
fn picked(g: &Game, x: i32, y: i32) -> Option<Pick> {
    let v = g.screen.world;
    if !v.contains(x, y) {
        return None;
    }
    let (fine, zoom) = scale(g);
    let of = |p: i32| (f64::from(p) + 0.5) * f64::from(fine) / f64::from(zoom);
    g.stage.as_ref().filter(|s| s.passing.is_none())?.setting.pick(of(x - v.x), of(y - v.y))
}

/// What the player dropped at a pixel of the frame, as its number in `Game::ground`.
pub(crate) fn pick_pile(g: &Game, x: i32, y: i32) -> Option<usize> {
    match picked(g, x, y)? {
        Pick::Thing(id) => dropped(id),
        _ => None,
    }
}

/// What a click at a pixel of the frame is for.
pub(crate) fn pick(g: &Game, x: i32, y: i32) -> Option<Goal> {
    // The beasts and the board are flat pictures over the world: they are asked first.
    let within = |b: Box4| (b.0..b.0 + b.2).contains(&x) && (b.1..b.1 + b.3).contains(&y);
    let picked = picked(g, x, y)?;
    if !g.indoors() && !matches!(picked, Pick::Person(_)) {
        let beast = (0..g.beasts.len()).filter(|&i| g.beasts[i].alive).find(|&i| box_of(g, Goal::Beast(i)).is_some_and(within));
        if let Some(i) = beast {
            return Some(Goal::Beast(i));
        }
        if box_of(g, Goal::Board).is_some_and(within) {
            return Some(Goal::Board);
        }
    }
    Some(match picked {
        Pick::Person(id) if id == g.player.0 => under_foot(g),
        Pick::Person(id) => Goal::Person(PersonId(id)),
        Pick::Thing(id) => thing(g, id)?,
        Pick::Fixture { place, level, fixture, .. } => Goal::Fixture(crate::game::Fix { place, level, nr: fixture }),
        Pick::Door { place, .. } if !g.indoors() => Goal::Door(place),
        Pick::Door { level, opening, .. } => {
            let o = g.building()?.level(level)?.openings.get(opening)?;
            if o.out.is_some() && o.kind == OpeningKind::Door {
                Goal::Exit
            } else {
                Goal::Cell(level, Cell::new((o.cells.x0 + o.cells.x1) / 2, (o.cells.y0 + o.cells.y1) / 2))
            }
        }
        Pick::Tile(p) => tile(g, p),
        Pick::Floor(s) => floor(g, s)?,
    })
}

/// The ground under the player.
fn under_foot(g: &Game) -> Goal {
    match g.floor {
        sim::Floor::Out => Goal::Tile(g.player_tile()),
        sim::Floor::In { level, .. } => Goal::Cell(level, Cell::of(g.x, g.y)),
    }
}

/// A tile of the street: what stands on it, the building it is a part of, or the ground.
fn tile(g: &Game, p: Pos) -> Goal {
    if p == g.board.at {
        return Goal::Board;
    }
    if crate::hover::piece(g, p).is_some() {
        return Goal::Thing(p);
    }
    let building = g.sim.world().places.iter().find(|b| b.indoor && (b.corner.x..b.corner.x + b.width).contains(&p.x) && (b.corner.y..b.corner.y + b.height).contains(&p.y));
    building.map_or(Goal::Tile(p), |b| Goal::Door(b.id))
}

/// A place of a floor: the outer doorway, or the nearest cell with room for a body.
fn floor(g: &Game, s: Spot) -> Option<Goal> {
    let setting::Floor::In { level, .. } = s.floor else { return Some(tile(g, Pos::new(s.x.div_euclid(UNIT), s.y.div_euclid(UNIT)))) };
    let l = g.building()?.level(level)?;
    if l.doorway_at(s.x, s.y).is_some_and(|o| l.openings[o].out.is_some()) {
        return Some(Goal::Exit);
    }
    g.cell_near(level, (s.x, s.y), 2 * i64::from(UNIT)).map(|c| Goal::Cell(level, c))
}

/// A loose thing: the furniture it lies on, else the ground under it.
fn thing(g: &Game, id: u32) -> Option<Goal> {
    use world::things::{At, ThingId};
    if let Some(d) = dropped(id).and_then(|i| g.ground.get(i)) {
        return floor(g, spot_on(d.floor, d.x, d.y));
    }
    match g.life.living()?.things.root(ThingId(id)) {
        At::Tile(p) => Some(tile(g, p)),
        At::Floor { place, level, x, y } if (Some(place), level) == (g.room_place(), g.floor.level()) => match g.fixture_at(x, y) {
            Some(f) => Some(Goal::Fixture(f)),
            None => floor(g, spot_on(g.floor, x, y)),
        },
        _ => None,
    }
}

/// The points of a goal on the frame, as runs `(y, x0, x1)` with both ends in it. Empty for what is no single thing of
/// the picture.
pub(crate) fn runs(g: &Game, goal: Goal) -> Vec<(i32, i32, i32)> {
    let world = g.sim.world();
    let pick = match goal {
        Goal::Person(p) => Pick::Person(p.0),
        Goal::Fixture(f) => Pick::Fixture { place: f.place, level: f.level, fixture: f.nr, part: String::new() },
        Goal::Thing(p) => Pick::Tile(p),
        Goal::Door(place) => match world.building(place).and_then(super::stage::outer_door) {
            Some(opening) => Pick::Door { place, level: 0, opening },
            None => return Vec::new(),
        },
        Goal::Exit => match g.building().and_then(|b| Some((b.place, super::stage::outer_door(b)?))) {
            Some((place, opening)) => Pick::Door { place, level: 0, opening },
            None => return Vec::new(),
        },
        Goal::Beast(_) | Goal::Board | Goal::Tile(_) | Goal::Cell(..) => return Vec::new(),
    };
    let Some(stage) = &g.stage else { return Vec::new() };
    let ((fine, zoom), v) = (scale(g), g.screen.world);
    let of = |p: u32| p as i32 * zoom / fine;
    let last = |p: u32| ((p as i32 + 1) * zoom - 1) / fine;
    let mut out: Vec<(i32, i32, i32)> = Vec::new();
    for (y, x0, x1) in stage.setting.runs(&pick) {
        for row in of(y)..=last(y) {
            let run = (v.y + row, v.x + of(x0), v.x + last(x1));
            if out.last() != Some(&run) {
                out.push(run);
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Gives `dot` each pixel of the frame just outside a goal: round its own shape, else round its box.
pub(crate) fn outline(g: &Game, goal: Goal, mut dot: impl FnMut(i32, i32)) {
    let mut runs = runs(g, goal);
    if runs.is_empty() {
        let Some((x, y, w, h)) = box_of(g, goal) else { return };
        runs = (y..y + h).map(|row| (row, x, x + w - 1)).collect();
    }
    let (Some(top), Some(foot)) = (runs.iter().map(|r| r.0).min(), runs.iter().map(|r| r.0).max()) else { return };
    let left = runs.iter().map(|r| r.1).min().unwrap_or(0) - 1;
    let right = runs.iter().map(|r| r.2).max().unwrap_or(0) + 1;
    let (w, h) = ((right - left + 1) as usize, (foot - top + 3) as usize);
    let mut shape = vec![false; w * h];
    for &(y, x0, x1) in &runs {
        shape[(y - top + 1) as usize * w..][(x0 - left) as usize..=(x1 - left) as usize].fill(true);
    }
    let v = g.screen.world;
    for y in 0..h {
        for x in 0..w {
            let beside = |dx: i32, dy: i32| {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                (0..w as i32).contains(&nx) && (0..h as i32).contains(&ny) && shape[ny as usize * w + nx as usize]
            };
            let (px, py) = (left + x as i32, top - 1 + y as i32);
            if !shape[y * w + x] && v.contains(px, py) && (beside(1, 0) || beside(-1, 0) || beside(0, 1) || beside(0, -1)) {
                dot(px, py);
            }
        }
    }
}
