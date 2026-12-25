//! The marks drawn round a goal: the part of the floor it takes, the ring on that floor and the outline of its shape.

use super::project::{box_of, ground, in_picture, shown, whose};
use super::pick::runs;
use crate::game::Game;
use crate::pointer::Goal;
use world::built::{Rect, UNIT};
use world::Pos;

/// What is no higher over a floor than this, in metres, is the floor itself.
const FLAT: f64 = 0.05;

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
