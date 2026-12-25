//! The one projection between the world and the frame: where a spot of the world is on the frame, and what a pixel of
//! the frame shows. Everything drawn over the world and every click on it asks here. The answers are those of the last
//! picture drawn; before the first, and in the dark between two places, there are none.

use super::stage::{dropped, outer_door, TILE_POINTS};
use super::ZOOM_MAX;
use crate::game::{spot_of_tile, spot_on, Fix, Game};
use crate::pointer::Goal;
use kernel::PersonId;
use setting::{Pick, Spot};
use world::built::{Cell, FixtureKind, Rect, UNIT};
use world::Pos;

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
/// What is no higher over a floor than this, in metres, is the floor itself; and what one steps on without a thought.
const FLAT: f64 = 0.05;
const STEP: f64 = 0.25;

/// The fineness of the picture and its zoom.
fn scale(g: &Game) -> (i32, i32) {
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
fn in_picture(g: &Game, x: i32, y: i32) -> (f64, f64) {
    let ((fine, zoom), v) = (scale(g), g.screen.world);
    let of = |p: i32| (f64::from(p) + 0.5) * f64::from(fine) / f64::from(zoom);
    (of(x - v.x), of(y - v.y))
}

/// The world as it was last drawn; none in the dark of a passage.
fn shown(g: &Game) -> Option<&super::Stage> {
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
fn whose(g: &Game, who: PersonId) -> Spot {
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
fn flat_shape(g: &Game, at: Pos) -> Option<Box4> {
    let (x, y, w, h) = flat_box(g, at)?;
    let up = if at == g.board.at { (crate::beasts::board_height(h) - h).max(0) } else { 0 };
    Some((x, y - up, w, h + up))
}

/// The box round a rectangle of the player's floor, in units.
fn ground(g: &Game, r: Rect) -> Option<Box4> {
    let setting = &shown(g)?.setting;
    round(g, [(r.x0, r.y0), (r.x1, r.y0), (r.x0, r.y1), (r.x1, r.y1)].map(|(x, y)| setting.metres(spot_on(g.floor, x, y))))
}

/// What the picture calls a goal; none for ground and for flat pictures.
fn named(g: &Game, goal: Goal) -> Option<Pick> {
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

/// The part of the floor a goal takes, in units, and how far round it its ring goes: feet, a tile, a cell, a threshold,
/// the foot of a piece of furniture.
pub(crate) fn foot(g: &Game, goal: Goal) -> Option<(Rect, i32)> {
    let point = |(x, y): (i32, i32)| Rect::new(x, y, x, y);
    let tile = |p: Pos| Rect::new(p.x * UNIT, p.y * UNIT, (p.x + 1) * UNIT, (p.y + 1) * UNIT);
    let mid = |p: Pos| point(world::built::units_of_tile(p));
    let cm = |n: i32| n * UNIT / i32::from(g.sim.world().params.tile_cm);
    Some(match goal {
        Goal::Person(p) => {
            let s = whose(g, p);
            (s.floor == g.spot().floor).then_some((point((s.x, s.y)), cm(40)))?
        }
        Goal::Beast(i) => (mid(g.beasts.get(i)?.at), cm(50)),
        Goal::Board => (mid(g.board.at), cm(50)),
        Goal::Door(id) => (mid(g.sim.world().building(id)?.step), cm(45)),
        Goal::Exit => (point(g.building()?.door.middle()), cm(40)),
        Goal::Way(level, opening) => (g.building()?.level(level).filter(|_| level == g.floor.level())?.openings.get(opening)?.cells.in_units(), cm(5)),
        Goal::Thing(p) => (tile(p), 0),
        Goal::Tile(p) => (mid(p), cm(25)),
        Goal::Cell(level, c) => (level == g.floor.level()).then(|| (point(c.middle()), cm(17)))?,
        Goal::Fixture(f) => (g.fixture(f).filter(|_| f.level == g.floor.level())?.floor, cm(8)),
    })
}

/// Gives `dot` the pixels of a ring on the floor round a goal, as the camera sees it: what stands nearer hides it.
pub(crate) fn ring(g: &Game, goal: Goal, mut dot: impl FnMut(i32, i32)) {
    let (Some((r, off)), Some(stage)) = (foot(g, goal), shown(g)) else { return };
    let wide = Rect::new(r.x0 - off, r.y0 - off, r.x1 + off, r.y1 + off);
    let Some((x0, y0, w, h)) = ground(g, wide) else { return };
    let v = g.screen.world;
    let (x0, y0) = ((x0 - 2).max(v.x), (y0 - 2).max(v.y));
    let (w, h) = ((w + 4).min(v.x + v.w - x0) as usize, (h + 4).min(v.y + v.h - y0) as usize);
    // for each pixel whether its place of the floor is in the ring, and whether it is seen
    let floor: Vec<(bool, bool)> = (0..w * h)
        .map(|n| {
            let (x, y) = in_picture(g, x0 + (n % w) as i32, y0 + (n / w) as i32);
            stage.setting.floor_at(x, y).map_or((false, false), |(s, over)| (r.apart2(s.x, s.y) < i64::from(off).pow(2).max(1), over.abs() < FLAT))
        })
        .collect();
    for y in 0..h {
        for x in 0..w {
            let n = y * w + x;
            let edge = floor[n].0 && [(x > 0).then(|| n - 1), (x + 1 < w).then_some(n + 1), (y > 0).then(|| n - w), (y + 1 < h).then_some(n + w)].into_iter().flatten().any(|k| !floor[k].0);
            // the line is two pixels wide, one on each side of the edge
            let beside = !floor[n].0 && [(x > 0).then(|| n - 1), (x + 1 < w).then_some(n + 1), (y > 0).then(|| n - w), (y + 1 < h).then_some(n + w)].into_iter().flatten().any(|k| floor[k].0);
            if (edge || beside) && floor[n].1 {
                dot(x0 + x as i32, y0 + y as i32);
            }
        }
    }
}

/// Says for pixels of the frame whether what the picture shows there stands before an upright board on a tile: where the
/// board stands is found once, for all of them. None when the board has no place in the picture.
pub(crate) fn behind(g: &Game, board: Pos) -> Option<impl Fn(i32, i32) -> bool + '_> {
    // it stands on the foot of its square, which is nearer than the middle of the tile
    let (bx, by, bw, bh) = flat_box(g, board)?;
    let (fx, fy) = in_picture(g, bx + bw / 2, by + bh);
    let stage = shown(g)?;
    let (foot, _) = stage.setting.floor_at(fx, fy)?;
    Some(move |x, y| {
        let (px, py) = in_picture(g, x, y);
        stage.setting.before(px, py, foot)
    })
}

/// True when what the picture shows at a pixel of the frame stands before an upright board on a tile.
pub(crate) fn before(g: &Game, x: i32, y: i32, board: Pos) -> bool {
    behind(g, board).is_some_and(|b| b(x, y))
}

/// What the picture shows at a pixel of the frame, as `setting` names it.
fn picked(g: &Game, x: i32, y: i32) -> Option<Pick> {
    let (px, py) = in_picture(g, x, y);
    shown(g).filter(|_| g.screen.world.contains(x, y))?.setting.pick(px, py)
}

/// What the player dropped at a pixel of the frame, as its number in `Game::ground`.
pub(crate) fn pick_pile(g: &Game, x: i32, y: i32) -> Option<usize> {
    match picked(g, x, y)? {
        Pick::Thing(id) => dropped(id),
        _ => None,
    }
}

/// What a click at a pixel of the frame is for: what the eye sees there. None on a wall, on a roof and where nobody can
/// stand.
pub(crate) fn pick(g: &Game, x: i32, y: i32) -> Option<Goal> {
    let picked = picked(g, x, y);
    // The beasts and the board are flat pictures among the solids: seen where nothing stands before them.
    if !g.indoors() && g.screen.world.contains(x, y) {
        let on = |at: Pos| flat_shape(g, at).is_some_and(|b| (b.0..b.0 + b.2).contains(&x) && (b.1..b.1 + b.3).contains(&y)) && !before(g, x, y, at);
        let beast = (0..g.beasts.len()).filter(|&i| g.beasts[i].alive && on(g.beasts[i].at)).max_by_key(|&i| g.beasts[i].at.y);
        if let Some(i) = beast {
            return Some(Goal::Beast(i));
        }
        if on(g.board.at) {
            return Some(Goal::Board);
        }
    }
    let Some(picked) = picked else { return down_a_hole(g, x, y) };
    match picked {
        Pick::Person(id) if id == g.player.0 => under_foot(g),
        Pick::Person(id) => Some(Goal::Person(PersonId(id))),
        Pick::Thing(id) => thing(g, id),
        Pick::Fixture { place, level, fixture, .. } => {
            let f = Fix { place, level, nr: fixture };
            // what lies flat on the floor is walked over
            if g.fixture(f)?.kind == FixtureKind::Rug { on_floor(g, x, y) } else { Some(Goal::Fixture(f)) }
        }
        Pick::Door { place, .. } if !g.indoors() => Some(Goal::Door(place)),
        Pick::Door { level, opening, .. } => {
            let outer = g.building()?.level(level)?.openings.get(opening)?.out.is_some();
            Some(if outer { Goal::Exit } else { Goal::Way(level, opening) })
        }
        Pick::Tile(p) if crate::hover::piece(g, p).is_some() => Some(Goal::Thing(p)),
        Pick::Tile(_) | Pick::Floor(_) => on_floor(g, x, y).or_else(|| down_a_hole(g, x, y)),
    }
}

/// The place of the player's floor seen at a pixel of the frame.
fn on_floor(g: &Game, x: i32, y: i32) -> Option<Goal> {
    let (px, py) = in_picture(g, x, y);
    let (spot, over) = shown(g)?.setting.floor_at(px, py)?;
    // a doorstep and a rug are floor, a wall and a roof are not
    if over.abs() < STEP { floor(g, spot) } else { None }
}

/// The stairs or the ladder down a hole in the floor, when a pixel of the frame shows the inside of the hole.
fn down_a_hole(g: &Game, x: i32, y: i32) -> Option<Goal> {
    let (px, py) = in_picture(g, x, y);
    let (spot, over) = shown(g)?.setting.floor_at(px, py)?;
    let setting::Floor::In { place, level } = spot.floor else { return None };
    let l = g.building()?.level(level)?;
    let down = |f: &world::built::Fixture| matches!(f.kind, FixtureKind::Stairs | FixtureKind::Hatch) && f.floor.apart2(spot.x, spot.y) == 0;
    (over < -STEP).then(|| l.fixtures.iter().position(down)).flatten().map(|nr| Goal::Fixture(Fix { place, level, nr }))
}

/// The ground under the player.
fn under_foot(g: &Game) -> Option<Goal> {
    Some(match g.floor {
        sim::Floor::Out => Goal::Tile(g.player_tile()),
        sim::Floor::In { level, .. } => Goal::Cell(level, Cell::of(g.x, g.y)),
    })
}

/// What a click on a place of a floor is for: the outer doorway, the ground of a tile, or the cell with room for a body
/// that is nearest to it.
fn floor(g: &Game, s: Spot) -> Option<Goal> {
    let setting::Floor::In { level, .. } = s.floor else {
        let p = Pos::new(s.x.div_euclid(UNIT), s.y.div_euclid(UNIT));
        return if p == g.board.at { Some(Goal::Board) } else { g.standable(p).then_some(Goal::Tile(p)) };
    };
    let l = g.building()?.level(level)?;
    if l.doorway_at(s.x, s.y).is_some_and(|o| l.openings[o].out.is_some()) {
        return Some(Goal::Exit);
    }
    g.cell_near(level, (s.x, s.y), i64::from(UNIT) * 2 / 5).map(|c| Goal::Cell(level, c))
}

/// A loose thing: the furniture it lies on, else the ground under it.
fn thing(g: &Game, id: u32) -> Option<Goal> {
    use world::things::{At, ThingId};
    if let Some(d) = dropped(id).and_then(|i| g.ground.get(i)) {
        return floor(g, spot_on(d.floor, d.x, d.y));
    }
    match g.life.living()?.things.root(ThingId(id)) {
        At::Tile(p) if crate::hover::piece(g, p).is_some() => Some(Goal::Thing(p)),
        At::Tile(p) => floor(g, spot_of_tile(p)),
        At::Floor { place, level, x, y } if (Some(place), level) == (g.room_place(), g.floor.level()) => match g.fixture_at(x, y) {
            Some(f) => Some(Goal::Fixture(f)),
            None => floor(g, spot_on(g.floor, x, y)),
        },
        _ => None,
    }
}

/// The points of a goal on the frame, as runs `(y, x0, x1)` with both ends in it: all that `pick` answers it for, what
/// lies on a piece of furniture too. Empty for what is no solid of the picture.
pub(crate) fn runs(g: &Game, goal: Goal) -> Vec<(i32, i32, i32)> {
    let (Some(stage), Some(pick)) = (shown(g), named(g, goal)) else { return Vec::new() };
    let mut picks = vec![pick];
    if matches!(goal, Goal::Fixture(_) | Goal::Thing(_)) {
        if let Some(l) = g.life.living() {
            picks.extend(l.things.ids().into_iter().filter(|id| thing(g, id.0) == Some(goal)).map(|id| Pick::Thing(id.0)));
        }
    }
    let ((fine, zoom), v) = (scale(g), g.screen.world);
    let of = |p: u32| p as i32 * zoom / fine;
    let last = |p: u32| ((p as i32 + 1) * zoom - 1) / fine;
    let mut out: Vec<(i32, i32, i32)> = Vec::new();
    for (y, x0, x1) in stage.setting.runs_of(&picks) {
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

/// A pixel of the frame where the picture shows a goal and a click finds it: the middle of what is seen of it, else the
/// middle of its widest run.
#[cfg(test)]
pub(crate) fn pixel_of(g: &Game, goal: Goal) -> Option<(i32, i32)> {
    let hit = |&(x, y): &(i32, i32)| pick(g, x, y) == Some(goal);
    let mut runs = runs(g, goal);
    if runs.is_empty() {
        let (x, y, w, h) = box_of(g, goal)?;
        runs = (y..y + h).map(|row| (row, x, x + w - 1)).collect();
    }
    let n = runs.iter().map(|r| i64::from(r.2 - r.1 + 1)).sum::<i64>().max(1);
    let mean = |of: &dyn Fn(&(i32, i32, i32)) -> i64| (runs.iter().map(of).sum::<i64>() / n) as i32;
    let mid = (mean(&|r| i64::from(r.2 - r.1 + 1) * i64::from(r.1 + r.2) / 2), mean(&|r| i64::from(r.2 - r.1 + 1) * i64::from(r.0)));
    let seen = runs.iter().any(|r| r.0 == mid.1 && (r.1..=r.2).contains(&mid.0));
    Some(mid).filter(|m| seen && hit(m)).or_else(|| {
        runs.sort_by_key(|r| (r.1 - r.2, r.0));
        runs.iter().map(|&(y, x0, x1)| ((x0 + x1) / 2, y)).find(hit)
    })
}

/// Gives `dot` each pixel of the frame just outside a goal, `wide` of them deep, with how far out it is from 1: round its
/// own shape, else round its box.
pub(crate) fn outline(g: &Game, goal: Goal, wide: u8, mut dot: impl FnMut(i32, i32, u8)) {
    let mut runs = runs(g, goal);
    if runs.is_empty() {
        let Some((x, y, w, h)) = box_of(g, goal) else { return };
        runs = (y..y + h).map(|row| (row, x, x + w - 1)).collect();
    }
    let (Some(top), Some(foot)) = (runs.iter().map(|r| r.0).min(), runs.iter().map(|r| r.0).max()) else { return };
    let out = i32::from(wide);
    let left = runs.iter().map(|r| r.1).min().unwrap_or(0) - out;
    let right = runs.iter().map(|r| r.2).max().unwrap_or(0) + out;
    let (w, h) = ((right - left + 1) as usize, (foot - top + 1 + 2 * out) as usize);
    // 0 for what is outside, 1 for the shape, 2 and on for the rings round it
    let mut shape = vec![0u8; w * h];
    for &(y, x0, x1) in &runs {
        shape[(y - top + out) as usize * w..][(x0 - left) as usize..=(x1 - left) as usize].fill(1);
    }
    let v = g.screen.world;
    for ring in 1..=wide {
        for y in 0..h {
            for x in 0..w {
                let n = y * w + x;
                let near = [(x > 0).then(|| n - 1), (x + 1 < w).then_some(n + 1), (y > 0).then(|| n - w), (y + 1 < h).then_some(n + w)];
                if shape[n] == 0 && near.into_iter().flatten().any(|k| shape[k] == ring) {
                    shape[n] = ring + 1;
                    let (px, py) = (left + x as i32, top - out + y as i32);
                    if v.contains(px, py) {
                        dot(px, py, ring);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
