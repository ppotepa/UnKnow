//! Tests of the generator: determinism, the helmet on figure and portrait, and cells that stay in bounds.

use crate::cell::CLEAR;
use crate::people::{self, BodyWear, Facing, HeadWear, Held, Person};
use crate::{all_leaves, draw, Leaf};
use present::palette as p;

const SIZES: [i32; 4] = [16, 24, 32, 48];

fn helmeted() -> Person {
    let mut who = Person::from_seed(5);
    who.head = HeadWear::Helmet;
    who.held = Held::Nothing;
    who.body = BodyWear::Nothing;
    who.hair_style = people::HairStyle::Short;
    who
}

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
fn figure_and_portrait_of_a_helmeted_person_show_the_helmet_colour() {
    let (with, without) = (helmeted(), Person { head: HeadWear::Bare, ..helmeted() });
    for size in SIZES {
        for facing in people::FACINGS {
            let fig = people::figure(&with, facing, 0, 3, size);
            assert!(fig.count(p::ROCK) > 0, "figure {facing:?} at {size}");
            assert_eq!(people::figure(&without, facing, 0, 3, size).count(p::ROCK), 0);
        }
        assert!(people::portrait(&with, 3, 2 * size).count(p::ROCK) > 0, "portrait at {size}");
        assert_eq!(people::portrait(&without, 3, 2 * size).count(p::ROCK), 0);
    }
}

#[test]
fn an_axe_shows_on_figure_and_portrait() {
    let with = Person { held: Held::Axe, body: BodyWear::Nothing, head: HeadWear::Bare, ..helmeted() };
    for size in SIZES {
        assert!(people::figure(&with, Facing::Down, 0, 3, size).count(p::ROCK_LIGHT) > 0);
        assert!(people::portrait(&with, 3, 2 * size).count(p::ROCK_LIGHT) > 0);
    }
}

#[test]
fn every_leaf_draws_inside_its_cell_with_valid_colours() {
    for size in SIZES {
        for leaf in all_leaves() {
            let cell = draw(leaf, 5, size);
            assert_eq!(cell.px.len(), (cell.w * cell.h) as usize);
            assert!(cell.w >= size && cell.h >= size * 3 / 4, "{leaf:?} at {size}: {}x{}", cell.w, cell.h);
            assert!(cell.px.iter().all(|&v| v == CLEAR || v < 64), "{leaf:?}");
            assert!(cell.visible() > 0, "{leaf:?} at {size} draws nothing");
        }
    }
}

#[test]
fn people_figures_have_margin_and_nothing_touches_the_cell_edge_at_the_top() {
    for size in SIZES {
        for seed in 0..40 {
            let who = Person::from_seed(seed);
            for facing in people::FACINGS {
                let fig = people::figure(&who, facing, 1, seed, size);
                let top_row = (0..fig.w).any(|x| fig.get(x, 0) != CLEAR);
                assert!(!top_row, "seed {seed} {facing:?} at {size} reaches the top edge: {who:?}");
            }
        }
    }
}

#[test]
fn larger_sizes_show_more_features() {
    let who = people::Person::from_seed(12);
    let mut colours = Vec::new();
    for size in SIZES {
        let mut seen = [false; 64];
        for &v in &people::portrait(&who, 1, 2 * size).px {
            seen[v as usize % 64] = true;
        }
        colours.push(seen.iter().filter(|&&s| s).count());
    }
    assert!(colours[3] >= colours[0], "{colours:?}");
}
