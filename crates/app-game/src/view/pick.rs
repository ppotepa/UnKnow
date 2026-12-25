//! What the picture shows at a pixel of the frame and what a click there is for, with the rules of the game about what
//! can be stood on, walked over and climbed; and the other way round, all the points of a goal.

#[cfg(test)]
use super::project::box_of;
use super::project::{flat_box, flat_shape, in_picture, named, scale, shown};
use super::stage::dropped;
use crate::game::{spot_of_tile, spot_on, Fix, Game};
use crate::pointer::Goal;
use kernel::PersonId;
use setting::{Pick, Spot};
use world::built::{Cell, FixtureKind, UNIT};
use world::Pos;

/// What is no higher or lower than this against a floor, in metres, one steps on without a thought.
const STEP: f64 = 0.25;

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
pub(super) fn picked(g: &Game, x: i32, y: i32) -> Option<Pick> {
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
