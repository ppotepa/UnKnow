//! Tests of the generator: determinism, cells that stay in bounds, variants and frames.

use crate::cell::{Cell, CLEAR};
use crate::{all_leaves, draw, particles, style, Leaf, CATEGORIES};

const SIZES: [i32; 4] = [16, 24, 32, 48];

#[test]
fn same_description_and_seed_give_the_same_cell() {
    for size in SIZES {
        for leaf in all_leaves() {
            assert_eq!(draw(leaf, 99, size), draw(leaf, 99, size), "{leaf:?} at {size}");
        }
    }
}

#[test]
fn different_seeds_give_different_ground() {
    for size in SIZES {
        let a = draw(Leaf::Ground(crate::ground::Ground::Grass), 1, size);
        let b = draw(Leaf::Ground(crate::ground::Ground::Grass), 2, size);
        assert!(a != b);
    }
}

#[test]
fn every_leaf_draws_inside_its_cell_with_valid_colours() {
    for size in SIZES {
        for leaf in all_leaves() {
            let cell = draw(leaf, 5, size);
            assert_eq!(cell.px.len(), (cell.w * cell.h) as usize);
            assert!(cell.w >= size && cell.h >= size * 3 / 4, "{leaf:?} at {size}: {}x{}", cell.w, cell.h);
            assert!(cell.px.iter().all(|&v| v == CLEAR || v < crate::style::COLOURS), "{leaf:?}");
            assert!(cell.visible() > 0, "{leaf:?} at {size} draws nothing");
        }
    }
}

// ---- The categories: variants, levels of detail, frames, determinism.

/// Sizes of the two levels of detail every asset is checked at (and 48 for determinism).
const LEVELS: [i32; 2] = [16, 32];

#[test]
fn every_category_has_variants() {
    let mut short = Vec::new();
    for cat in CATEGORIES {
        for leaf in cat.leaves() {
            let mut seen: Vec<Cell> = Vec::new();
            for seed in 1..=8u64 {
                let c = draw(leaf, seed, 32);
                if !seen.contains(&c) {
                    seen.push(c);
                }
            }
            if seen.len() < 3 {
                short.push(format!("{}: {leaf:?} has {} variants in 8 seeds", cat.name(), seen.len()));
            }
        }
    }
    assert!(short.is_empty(), "{}", short.join("\n"));
}

#[test]
fn levels_of_detail_share_the_palette() {
    for leaf in all_leaves() {
        for seed in 1..=4u64 {
            let small = style::colours(&draw(leaf, seed, LEVELS[0]));
            let big = style::colours(&draw(leaf, seed, LEVELS[1]));
            assert!(small.iter().all(|c| big.contains(c)), "{leaf:?} seed {seed}: small {small:?} is not in big {big:?}");
            for size in LEVELS {
                assert!(style::in_palette(&draw(leaf, seed, size)), "{leaf:?} at {size}: a colour outside the palette");
            }
        }
    }
}

#[test]
fn particles_have_frames() {
    for kind in particles::ALL {
        let leaf = Leaf::Particle(kind, 0);
        assert_eq!(leaf.frames(), particles::FRAMES, "{kind:?}");
        let frames: Vec<Cell> = (0..particles::FRAMES).map(|s| draw(Leaf::Particle(kind, s), 3, 32)).collect();
        assert!(frames.iter().all(|f| f.visible() > 0), "{kind:?}: an empty frame");
        let mut distinct: Vec<&Cell> = Vec::new();
        for f in &frames {
            if !distinct.contains(&f) {
                distinct.push(f);
            }
        }
        assert!(distinct.len() >= 3, "{kind:?}: {} distinct frames", distinct.len());
    }
}

#[test]
fn the_same_seed_draws_the_same_asset() {
    for leaf in all_leaves() {
        for size in [16, 24, 32, 48] {
            assert_eq!(draw(leaf, 17, size), draw(leaf, 17, size), "{leaf:?} at {size}");
        }
    }
}
