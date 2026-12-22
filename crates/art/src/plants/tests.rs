//! Tests of the tree drawings: determinism, variety, size, cell bounds, seasons, sway and the foot.

use super::*;
use crate::cell::{Cell, CLEAR};
use present::palette as p;

const SPECIES: [Species; 5] = [Species::Oak, Species::Birch, Species::Pine, Species::Fruit, Species::Old];

fn spec(species: Species, growth: u8, season: u8, sway: u8, seed: u64) -> TreeSpec {
    TreeSpec { species, growth, season, sway, seed }
}

/// Pixels of any leaf colour, in any season.
fn leaf_pixels(c: &Cell) -> usize {
    [p::LEAF, p::LEAF_ALT, p::GRASS_ALT, p::GRASS, p::LEAF_BIRCH, p::LEAF_BIRCH + 1]
        .iter()
        .map(|&k| c.count(k))
        .sum()
}

#[test]
fn the_same_spec_draws_the_same_tree() {
    let s = spec(Species::Oak, 4, 1, 2, 77);
    assert_eq!(tree_of(&s, 32), tree_of(&s, 32));
}

#[test]
fn twenty_seeds_draw_at_least_eighteen_different_oaks() {
    let mut seen: Vec<Cell> = Vec::new();
    for seed in 0..20 {
        let c = tree_of(&spec(Species::Oak, 4, 1, 0, seed), 32);
        if !seen.contains(&c) {
            seen.push(c);
        }
    }
    assert!(seen.len() >= 18, "only {} different oaks", seen.len());
}

#[test]
fn every_species_stays_inside_its_cell() {
    for species in SPECIES {
        for growth in 0..=4 {
            for season in 0..=3 {
                for sway in 0..=3 {
                    for size in [16, 32, 48] {
                        let s = spec(species, growth, season, sway, 9);
                        let c = tree_of(&s, size);
                        let (fx, fy) = tree_foot(&s, size);
                        let what = format!("{:?} growth {} season {} sway {} size {}", species, growth, season, sway, size);
                        assert_eq!(c.px.len() as i32, c.w * c.h, "{}", what);
                        assert!(c.w <= 2 * size && c.h <= 3 * size, "{}: {}x{}", what, c.w, c.h);
                        assert!(fx >= 0 && fx < c.w && fy >= 0 && fy < c.h, "{}: foot outside", what);
                        assert!(c.get(fx, fy) != CLEAR, "{}: no trunk at the foot", what);
                    }
                }
            }
        }
    }
}

#[test]
fn a_sapling_has_fewer_pixels_than_a_grown_tree() {
    let sapling = tree_of(&spec(Species::Oak, 0, 1, 0, 3), 32);
    let grown = tree_of(&spec(Species::Oak, 4, 1, 0, 3), 32);
    assert!(sapling.w >= 3 && sapling.h >= 5, "sapling is {}x{}", sapling.w, sapling.h);
    assert!(sapling.visible() >= 10, "sapling shows {} pixels", sapling.visible());
    assert!(sapling.visible() < grown.visible());
}

#[test]
fn every_sapling_has_at_least_ten_pixels_at_size_16() {
    for species in SPECIES {
        for season in 0..=3 {
            let c = tree_of(&spec(species, 0, season, 0, 4), 16);
            assert!(c.visible() >= 10, "{:?} season {} shows {} pixels at size 16", species, season, c.visible());
        }
    }
}

#[test]
fn a_broadleaf_has_fewer_leaf_pixels_in_winter_than_in_summer() {
    for species in [Species::Oak, Species::Birch, Species::Fruit, Species::Old] {
        let summer = tree_of(&spec(species, 4, 1, 0, 5), 32);
        let winter = tree_of(&spec(species, 4, 3, 0, 5), 32);
        assert!(leaf_pixels(&winter) < leaf_pixels(&summer), "{:?}", species);
    }
}

#[test]
fn no_crown_has_a_checker() {
    // A checker is a two-colour alternation laid over an area (a per-pixel autumn mix). Every 2x2 block of
    // alternating colours was listed for the five species in three seasons (Oak, Birch, Fruit, Old): none of
    // them lies in a fill. They are one-pixel diagonal lines of a lighter or darker colour inside the crown (the
    // inner rim beside the outline ring, a bough line), and each pixel of such a line makes a block with the two
    // pixels beside it, so the blocks run along a diagonal; two such lines two pixels apart make a block pair
    // side by side at most. So the rule is: no three blocks in a row across or down (a 4x2 or 2x4 alternation) and
    // no 3x3 alternating patch (four blocks round one pixel), which is what an area of checker gives at once.
    for species in SPECIES {
        for season in 0..=2 {
            let c = tree_of(&spec(species, 4, season, 0, 21), 32);
            let checker = |x: i32, y: i32| {
                let (a, b, d, e) = (c.get(x, y), c.get(x + 1, y), c.get(x, y + 1), c.get(x + 1, y + 1));
                [a, b, d, e].iter().all(|&v| v != CLEAR) && a == e && b == d && a != b
            };
            for y in 0..c.h - 2 {
                for x in 0..c.w - 2 {
                    let patch = checker(x, y) && checker(x + 1, y) && checker(x, y + 1) && checker(x + 1, y + 1);
                    let across = checker(x, y) && checker(x + 1, y) && checker(x + 2, y);
                    let down = checker(x, y) && checker(x, y + 1) && checker(x, y + 2);
                    assert!(!(patch || across || down), "{:?} season {} checkers at {},{}", species, season, x, y);
                }
            }
        }
    }
}

#[test]
fn a_crown_has_a_dark_outline() {
    // The outline is the darkest colour of the ramp, and it goes round the top of the crown: the highest
    // drawn row of an oak in summer holds it.
    let c = tree_of(&spec(Species::Oak, 4, 1, 0, 5), 32);
    let top = (0..c.h).find(|&y| (0..c.w).any(|x| c.get(x, y) != CLEAR)).expect("the tree draws something");
    assert!((0..c.w).any(|x| c.get(x, top) == p::LEAF), "no outline on the top row {}", top);
    assert!(c.count(p::LEAF) > 0);
}

#[test]
fn the_foot_lies_at_the_bottom_middle() {
    for species in SPECIES {
        let s = spec(species, 4, 1, 0, 11);
        let c = tree_of(&s, 32);
        let (fx, fy) = tree_foot(&s, 32);
        assert_eq!(fx, c.w / 2, "{:?} foot column", species);
        assert_eq!(fy, c.h - 2, "{:?} foot row", species);
        assert_eq!(c.get(fx, c.h - 1), p::LEAF_ALT, "{:?}: the ground shadow lies under the foot", species);
    }
}

/// Number of separate groups (4-connected) of pixels of one colour.
fn groups_of(c: &Cell, colour: u8) -> usize {
    let mut seen = vec![false; (c.w * c.h) as usize];
    let mut groups = 0;
    for y in 0..c.h {
        for x in 0..c.w {
            let start = (y * c.w + x) as usize;
            if seen[start] || c.get(x, y) != colour {
                continue;
            }
            groups += 1;
            seen[start] = true;
            let mut stack = vec![(x, y)];
            while let Some((sx, sy)) = stack.pop() {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (sx + dx, sy + dy);
                    let i = (ny * c.w + nx) as usize;
                    if nx >= 0 && ny >= 0 && nx < c.w && ny < c.h && !seen[i] && c.get(nx, ny) == colour {
                        seen[i] = true;
                        stack.push((nx, ny));
                    }
                }
            }
        }
    }
    groups
}

#[test]
fn a_crowd_of_pines_shows_every_tip() {
    // Twenty-five grown pines on a 5x5 grid, one tile (32 px) apart, drawn in foot order (back rows first).
    // A tip is the lit top of a pine's top tier. The tier sits about 7 px below the crown top, and the crown
    // of the pine in front starts about 25 px lower, so no later pine covers a tip. Neighbours are 32 px away,
    // wider than a top tier, so the tips stay apart.
    let size = 32;
    let mut canvas = Cell::new(256, 240);
    for row in 0..5 {
        for col in 0..5 {
            let s = spec(Species::Pine, 4, 1, 0, (row * 5 + col) as u64);
            let tree = tree_of(&s, size);
            let (fx, fy) = tree_foot(&s, size);
            canvas.blit(&tree, 64 + col * 32 - fx, 96 + row * 32 - fy);
        }
    }
    assert_eq!(groups_of(&canvas, p::PINE + 3), 25);
}

#[test]
fn sway_moves_the_crown_but_not_the_trunk() {
    let still = tree_of(&spec(Species::Oak, 4, 1, 0, 5), 32);
    let swayed = tree_of(&spec(Species::Oak, 4, 1, 1, 5), 32);
    let top = still.h / 3;
    let crown_moved = (0..top).any(|y| (0..still.w).any(|x| still.get(x, y) != swayed.get(x, y)));
    let trunk_still = (still.h * 3 / 4..still.h).all(|y| (0..still.w).all(|x| still.get(x, y) == swayed.get(x, y)));
    assert!(crown_moved, "the crown did not move");
    assert!(trunk_still, "the trunk moved");
}
