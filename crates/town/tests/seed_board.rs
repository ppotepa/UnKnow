//! Unreachable interactions, the notice board (seed suite, packet 8G1): on seeds 1 to 50 the
//! board's tile lies on the square, is walkable, and the square's entry reaches it. Tests only.

use std::collections::VecDeque;

use genesis::generate;
use town::Board;
use world::{Params, PlaceKind, Pos, World};

fn town(seed: u64) -> World {
    generate(&Params { seed, ..Params::default() })
}

/// Breadth-first search over walkable tiles from `start`; true when `goal` is reached.
fn reaches(w: &World, start: Pos, goal: Pos) -> bool {
    let n = w.map.size();
    let mut seen = vec![false; (n * n) as usize];
    let index = |p: Pos| (p.y * n + p.x) as usize;
    let mut queue = VecDeque::from([start]);
    seen[index(start)] = true;
    while let Some(p) = queue.pop_front() {
        if p == goal {
            return true;
        }
        for q in [Pos::new(p.x + 1, p.y), Pos::new(p.x - 1, p.y), Pos::new(p.x, p.y + 1), Pos::new(p.x, p.y - 1)] {
            if w.map.walkable(q) && !seen[index(q)] {
                seen[index(q)] = true;
                queue.push_back(q);
            }
        }
    }
    false
}

#[test]
fn the_board_is_on_the_square_and_the_square_reaches_it() {
    let mut failures = Vec::new();
    for seed in 1..=50u64 {
        let w = town(seed);
        let sq = w.places.iter().find(|p| p.kind == PlaceKind::Square).expect("a square");
        let board = Board::on_square(&w).at;
        let on_square = board.x >= sq.corner.x && board.x < sq.corner.x + sq.width && board.y >= sq.corner.y && board.y < sq.corner.y + sq.height;
        if !on_square {
            failures.push(format!("seed {seed}: the board at {},{} is off the square", board.x, board.y));
        } else if !w.map.walkable(board) {
            failures.push(format!("seed {seed}: the board tile {},{} is not walkable", board.x, board.y));
        } else if !reaches(&w, sq.entry, board) {
            failures.push(format!("seed {seed}: the board at {},{} is cut off from the square's entry", board.x, board.y));
        }
    }
    assert!(failures.is_empty(), "{} seed(s) failed:\n{}", failures.len(), failures.join("\n"));
}
