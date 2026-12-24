//! Tests of the beasts' pictures: determinism, cells that stay in bounds, variants and levels of detail.

use crate::beasts::{draw, ALL};
use crate::cell::{Cell, CLEAR};
use crate::style;

const SIZES: [i32; 4] = [16, 24, 32, 48];

#[test]
fn the_same_seed_draws_the_same_beast() {
    for size in SIZES {
        for beast in ALL {
            assert_eq!(draw(beast, 99, 1, size), draw(beast, 99, 1, size), "{beast:?} at {size}");
        }
    }
}

#[test]
fn every_beast_draws_inside_its_cell_with_valid_colours() {
    for size in SIZES {
        for beast in ALL {
            for seed in 1..=50u64 {
                let cell = draw(beast, seed, 1, size);
                assert_eq!(cell.px.len(), (cell.w * cell.h) as usize);
                assert!(cell.w >= size && cell.h >= size * 3 / 4, "{beast:?} at {size}: {}x{}", cell.w, cell.h);
                assert!(cell.px.iter().all(|&v| v == CLEAR || v < style::COLOURS), "{beast:?} seed {seed}");
                assert!(cell.visible() > 0, "{beast:?} seed {seed} at {size} draws nothing");
            }
        }
    }
}

#[test]
fn every_beast_has_variants() {
    for beast in ALL {
        let mut seen: Vec<Cell> = Vec::new();
        for seed in 1..=8u64 {
            let cell = draw(beast, seed, 1, 32);
            if !seen.contains(&cell) {
                seen.push(cell);
            }
        }
        assert!(seen.len() >= 3, "{beast:?} has {} variants in 8 seeds", seen.len());
    }
}

#[test]
fn levels_of_detail_share_the_palette() {
    for beast in ALL {
        for seed in 1..=4u64 {
            let small = style::colours(&draw(beast, seed, 1, 16));
            let big = style::colours(&draw(beast, seed, 1, 32));
            assert!(small.iter().all(|c| big.contains(c)), "{beast:?} seed {seed}: small {small:?} is not in big {big:?}");
        }
    }
}
