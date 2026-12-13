//! The mock world of M0: endless terrain that is a pure function of the seed,
//! and one walker. It will be replaced by the `world` and `sim` crates.

use kernel::hash::Hash64;
use kernel::rng::{draw_below, stream};
use platform::Key;

/// What stands on one tile.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Grass,
    Tuft,
    Water,
    Tree,
    Rock,
}

impl Tile {
    pub fn walkable(self) -> bool {
        matches!(self, Tile::Grass | Tile::Tuft)
    }
}

/// Which way the walker looks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Facing {
    Down,
    Up,
    Left,
    Right,
}

/// Tiles between two points of the height lattice.
const CELL: i32 = 8;

fn lattice(seed: u64, gx: i32, gy: i32) -> i32 {
    draw_below(seed, stream::TERRAIN, gx as i64 as u64, gy as i64 as u64, 0, 256) as i32
}

/// Smooth height from 0 to 255 at a tile, interpolated between lattice points.
fn height(seed: u64, x: i32, y: i32) -> i32 {
    let (gx, gy) = (x.div_euclid(CELL), y.div_euclid(CELL));
    let (fx, fy) = (x.rem_euclid(CELL), y.rem_euclid(CELL));
    let top = lattice(seed, gx, gy) * (CELL - fx) + lattice(seed, gx + 1, gy) * fx;
    let bottom = lattice(seed, gx, gy + 1) * (CELL - fx) + lattice(seed, gx + 1, gy + 1) * fx;
    (top * (CELL - fy) + bottom * fy) / (CELL * CELL)
}

/// The tile at a position. The same seed and position always give the same tile.
pub fn tile_at(seed: u64, x: i32, y: i32) -> Tile {
    let h = height(seed, x, y);
    if h < 88 {
        return Tile::Water;
    }
    let roll = draw_below(seed, stream::TERRAIN, x as i64 as u64, y as i64 as u64, 1, 100);
    let trees = if h > 150 { 45 } else { 4 };
    if roll < trees {
        Tile::Tree
    } else if roll < trees + 2 {
        Tile::Rock
    } else if roll < trees + 27 {
        Tile::Tuft
    } else {
        Tile::Grass
    }
}

pub struct Scene {
    pub seed: u64,
    /// Tile size in pixels, an input of generation.
    pub tile: i32,
    /// The walker's feet, in world pixels.
    pub x: i32,
    pub y: i32,
    pub facing: Facing,
    /// Steps taken while moving; drives the walk animation.
    pub walked: u32,
    /// Steps since the scene began.
    pub age: u64,
    held: [bool; 4],
}

impl Scene {
    pub fn new(seed: u64, tile: i32) -> Self {
        // Start on the walkable tile nearest to the origin, searching rings outward.
        let mut start = (0, 0);
        'search: for ring in 0..64i32 {
            for y in -ring..=ring {
                for x in -ring..=ring {
                    if x.abs().max(y.abs()) == ring && tile_at(seed, x, y).walkable() {
                        start = (x, y);
                        break 'search;
                    }
                }
            }
        }
        Scene {
            seed,
            tile,
            x: start.0 * tile + tile / 2,
            y: start.1 * tile + tile * 3 / 4,
            facing: Facing::Down,
            walked: 0,
            age: 0,
            held: [false; 4],
        }
    }

    pub fn key(&mut self, key: Key, down: bool) {
        let slot = match key {
            Key::Up => 0,
            Key::Down => 1,
            Key::Left => 2,
            Key::Right => 3,
            _ => return,
        };
        self.held[slot] = down;
    }

    fn blocked(&self, x: i32, y: i32) -> bool {
        // The walker's feet are a box half a tile wide and a quarter tall.
        let half = self.tile / 4;
        let top = y - self.tile / 4;
        [(x - half, top), (x + half - 1, top), (x - half, y - 1), (x + half - 1, y - 1)]
            .iter()
            .any(|&(px, py)| {
                !tile_at(self.seed, px.div_euclid(self.tile), py.div_euclid(self.tile)).walkable()
            })
    }

    /// Advances the scene by one fixed step.
    pub fn step(&mut self) {
        self.age += 1;
        let speed = (self.tile / 16).max(1);
        let dx = (self.held[3] as i32 - self.held[2] as i32) * speed;
        let dy = (self.held[1] as i32 - self.held[0] as i32) * speed;
        if dx == 0 && dy == 0 {
            self.walked = 0;
            return;
        }
        self.facing = if dy > 0 {
            Facing::Down
        } else if dy < 0 {
            Facing::Up
        } else if dx < 0 {
            Facing::Left
        } else {
            Facing::Right
        };
        // Axes move separately so the walker slides along obstacles.
        let mut moved = false;
        if dx != 0 && !self.blocked(self.x + dx, self.y) {
            self.x += dx;
            moved = true;
        }
        if dy != 0 && !self.blocked(self.x, self.y + dy) {
            self.y += dy;
            moved = true;
        }
        self.walked = if moved { self.walked + 1 } else { 0 };
    }

    /// A hash of everything that makes up the scene's state.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.u64(self.seed).i32(self.tile).i32(self.x).i32(self.y).u32(self.walked).u64(self.age);
        h.u8(self.facing as u8);
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Holds one direction for a while, then the next, through all four.
    fn walk(seed: u64, tile: i32) -> Scene {
        let mut s = Scene::new(seed, tile);
        for (i, key) in [Key::Right, Key::Down, Key::Left, Key::Up].iter().enumerate() {
            s.key(*key, true);
            for _ in 0..(120 + 40 * i) {
                s.step();
            }
            s.key(*key, false);
        }
        s
    }

    #[test]
    fn same_seed_and_inputs_give_the_same_state() {
        assert_eq!(walk(7, 32).hash(), walk(7, 32).hash());
    }

    #[test]
    fn another_seed_gives_another_world() {
        let differing = (-40..40)
            .flat_map(|y| (-40..40).map(move |x| (x, y)))
            .filter(|&(x, y)| tile_at(1, x, y) != tile_at(2, x, y))
            .count();
        assert!(differing > 1000, "only {differing} of 6400 tiles differ");
    }

    #[test]
    fn the_walker_starts_on_walkable_ground_and_stays_on_it() {
        for seed in 1..40 {
            for tile in [16, 24, 32] {
                let s = walk(seed, tile);
                assert!(!s.blocked(s.x, s.y), "seed {seed}, tile {tile}");
            }
        }
    }

    #[test]
    fn the_walker_actually_moves() {
        let moved = (1..40).filter(|&seed| {
            let start = Scene::new(seed, 32);
            let end = walk(seed, 32);
            (start.x, start.y) != (end.x, end.y)
        });
        assert!(moved.count() > 30);
    }

    #[test]
    fn terrain_has_every_kind_of_tile() {
        let mut seen = [false; 5];
        for y in -60..60 {
            for x in -60..60 {
                seen[tile_at(3, x, y) as usize] = true;
            }
        }
        assert_eq!(seen, [true; 5]);
    }
}
