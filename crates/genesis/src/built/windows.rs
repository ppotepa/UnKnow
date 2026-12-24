//! Windows: holes in the outer walls of a furnished level, where no door, stairs or tall thing stands.

use world::built::{Level, Opening, OpeningKind, Rect, Side, CELL};

use super::draft::Wall;
use super::sizes::tall;
use crate::rng::Rng;

/// Cells a window is wide.
const WIDE: i32 = 2;
/// One window to so many cells of wall.
const APART: i32 = 7;

/// Adds windows to the rooms of a level. A cellar has none.
pub(crate) fn add(rng: &mut Rng, level: &mut Level) {
    let (whole, mut new) = (super::plan::inside(level.cells), Vec::<Opening>::new());
    for room in &level.rooms {
        let mut first: Vec<Opening> = Vec::new();
        let before = new.len();
        for side in Side::ALL {
            let wall = Wall { side, room: room.cells };
            let edge = wall.rect(0, wall.length(), -1, 0);
            // an outer wall: its cells are outside the inner floor
            if whole.holds(edge.x0, edge.y0) {
                continue;
            }
            let window = |a: i32| Opening { kind: OpeningKind::Window, cells: wall.rect(a, a + WIDE, -1, 0), out: Some(side) };
            let mut spots: Vec<i32> = (1..wall.length() - WIDE).filter(|&a| light(level, wall, a)).collect();
            first.extend(spots.iter().map(|&a| window(a)));
            let wanted = (wall.length() / APART).max(1);
            for _ in 0..rng.range(i32::from(side == Side::South), wanted) {
                if spots.is_empty() {
                    break;
                }
                let a = *rng.pick(&spots);
                new.push(window(a));
                spots.retain(|&b| (a - b).abs() > WIDE + 1);
            }
        }
        // no room stays dark that has a wall for a window
        if new.len() == before && !first.is_empty() {
            new.push(*rng.pick(&first));
        }
    }
    level.openings.extend(new);
}

/// Whether a window at cell `a` of a wall would be clear of doors and of tall things.
fn light(level: &Level, wall: Wall, a: i32) -> bool {
    let hole = wall.rect(a - 1, a + WIDE + 1, -1, 0);
    let door = level.openings.iter().any(|o| meets(o.cells, hole));
    // half a cell away from the wall counts as standing at it
    let before = Wall { side: wall.side, room: wall.room.in_units() }.rect(a * CELL, (a + WIDE) * CELL, 0, CELL / 2);
    !door && !level.fixtures.iter().any(|f| tall(f.kind) && meets(f.floor, before))
}

fn meets(a: Rect, b: Rect) -> bool {
    a.x0 < b.x1 && b.x0 < a.x1 && a.y0 < b.y1 && b.y0 < a.y1
}
