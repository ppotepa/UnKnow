//! Tests of the generator: determinism, the helmet on figure and portrait, cells that stay in bounds,
//! and the layers of a person (their order, equipment, the portrait's colours, every value drawn).

use crate::cell::{Cell, CLEAR};
use crate::people::layers::{Layer, ORDER};
use crate::people::{self, figure, Accessory, Age, BodyWear, Build, Clothing, Facing, HairStyle, HeadWear, Held, Person};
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

/// The pixels of two cells of one size that differ, as (x, y).
fn differing(a: &Cell, b: &Cell) -> Vec<(i32, i32)> {
    assert_eq!((a.w, a.h), (b.w, b.h));
    let mut out = Vec::new();
    for y in 0..a.h {
        for x in 0..a.w {
            if a.get(x, y) != b.get(x, y) {
                out.push((x, y));
            }
        }
    }
    out
}

/// Whether a pixel of a figure's cell lies inside a box given in pen units (x0, y0, x1, y1).
fn inside_units(px: (i32, i32), cell: &Cell, (x0, y0, x1, y1): (i32, i32, i32, i32)) -> bool {
    let (ux, uy) = (px.0 * 64 / cell.w, px.1 * 96 / cell.h);
    (x0 - 1..=x1 + 1).contains(&ux) && (y0 - 1..=y1 + 1).contains(&uy)
}

#[test]
fn layers_are_drawn_in_order() {
    assert_eq!(ORDER.to_vec(), vec![Layer::Skin, Layer::Face, Layer::Hair, Layer::Clothing, Layer::Armour, Layer::Headwear, Layer::Accessory, Layer::Held]);
    for size in SIZES {
        for seed in 0..12 {
            let who = Person::from_seed(seed);
            for facing in [Facing::Down, Facing::Up, Facing::Right] {
                let parts = figure::layers(&who, facing, 1, seed, size);
                assert_eq!(parts.iter().map(|(l, _)| *l).collect::<Vec<_>>(), ORDER.to_vec());
                let whole = figure::body(&who, facing, 1, seed, size);
                for y in 0..whole.h {
                    for x in 0..whole.w {
                        let top = parts.iter().rev().map(|(_, c)| c.get(x, y)).find(|&v| v != CLEAR).unwrap_or(CLEAR);
                        assert_eq!(whole.get(x, y), top, "seed {seed} {facing:?} at {size}: pixel {x},{y} is not the top layer");
                    }
                }
            }
            // A bare head with no beard: no later layer covers the features of the face (eyes, nose,
            // mouth). A beard is in the face layer too, and its lower edge may lie under the collar.
            let bare = Person { head: HeadWear::Bare, held: Held::Nothing, beard: false, ..who };
            let parts = figure::layers(&bare, Facing::Down, 0, seed, size);
            let face = &parts[1].1;
            let whole = figure::body(&bare, Facing::Down, 0, seed, size);
            for y in 0..face.h {
                for x in 0..face.w {
                    let v = face.get(x, y);
                    if v != CLEAR {
                        assert_eq!(whole.get(x, y), v, "seed {seed} at {size}: a feature at {x},{y} is covered");
                    }
                }
            }
        }
    }
}

#[test]
fn a_change_of_equipment_shows_at_once() {
    for size in SIZES {
        for seed in 0..10 {
            let base = Person { held: Held::Nothing, head: HeadWear::Bare, ..Person::from_seed(seed) };
            let before = figure::body(&base, Facing::Down, 0, seed, size);
            let hat = figure::body(&Person { head: HeadWear::Hat, ..base }, Facing::Down, 0, seed, size);
            let changed = differing(&before, &hat);
            assert!(!changed.is_empty(), "seed {seed} at {size}: a hat draws nothing");
            let head = figure::head_box(&base, size);
            for px in changed {
                assert!(inside_units(px, &before, head), "seed {seed} at {size}: a hat changes {px:?} outside the head");
            }
            let knife = figure::body(&Person { held: Held::Knife, ..base }, Facing::Down, 0, seed, size);
            let changed = differing(&before, &knife);
            assert!(!changed.is_empty(), "seed {seed} at {size}: a knife draws nothing");
            let (hx, hy) = figure::hand(&base, Facing::Down, 0, size);
            let hand = (hx - 10, hy - 30, hx + 10, hy + 12);
            for px in changed {
                assert!(inside_units(px, &before, hand), "seed {seed} at {size}: a knife changes {px:?} away from the hand");
            }
        }
    }
}

#[test]
fn the_portrait_matches_the_figure() {
    for seed in 0..40 {
        let who = Person::from_seed(seed);
        let fig = people::figure(&who, Facing::Down, 0, seed, 64);
        let por = people::portrait(&who, seed, 128);
        assert!(por.count(who.skin_color()) > 0 && fig.count(who.skin_color()) > 0, "seed {seed}: skin");
        // Where a colour is seen at all: hair shows on a bare head that has hair (a hat's brim covers
        // the brows at figure size, so the brows do not count), and the garment shows under no armour.
        let mut roles = vec![("skin", who.skin_color())];
        if who.head == HeadWear::Bare && who.hair_style != HairStyle::Bald {
            roles.push(("hair", who.hair_color()));
        }
        if who.body == BodyWear::Nothing {
            roles.push(("clothing", who.cloth_color()));
        }
        for (role, colour) in roles {
            assert_eq!(fig.count(colour) > 0, por.count(colour) > 0, "seed {seed}: the {role} colour {colour} differs between figure and portrait");
        }
    }
}

#[test]
fn every_layer_value_is_drawn() {
    let base = Person {
        build: Build::Average,
        age: Age::Adult,
        skin: 0,
        hair_style: HairStyle::Short,
        hair: 0,
        beard: false,
        clothing: Clothing::Tunic,
        cloth: 0,
        held: Held::Nothing,
        head: HeadWear::Bare,
        head_color: 0,
        body: BodyWear::Nothing,
        accessory: Accessory::Nothing,
    };
    let size = 48;
    // (name, the changed person, whether the portrait shows it: a belt pouch is below the portrait)
    let changes: Vec<(&str, Person, bool)> = vec![
        ("body build", Person { build: Build::Stocky, ..base }, true),
        ("age", Person { age: Age::Old, ..base }, true),
        ("skin", Person { skin: 2, ..base }, true),
        ("beard", Person { beard: true, ..base }, true),
        ("hair colour", Person { hair: 4, ..base }, true),
        ("hair style", Person { hair_style: HairStyle::Long, ..base }, true),
        ("clothing", Person { clothing: Clothing::Dress, ..base }, true),
        ("cloth colour", Person { cloth: 6, ..base }, true),
        ("jerkin", Person { body: BodyWear::Jerkin, ..base }, true),
        ("mail", Person { body: BodyWear::Mail, ..base }, true),
        ("hat", Person { head: HeadWear::Hat, ..base }, true),
        ("helmet", Person { head: HeadWear::Helmet, ..base }, true),
        ("hood", Person { head: HeadWear::Hood, ..base }, true),
        ("pouch", Person { accessory: Accessory::Pouch, ..base }, false),
        ("scarf", Person { accessory: Accessory::Scarf, ..base }, true),
        ("axe", Person { held: Held::Axe, ..base }, true),
        ("spear", Person { held: Held::Spear, ..base }, true),
        ("knife", Person { held: Held::Knife, ..base }, true),
        ("bow", Person { held: Held::Bow, ..base }, true),
        ("basket", Person { held: Held::Basket, ..base }, true),
    ];
    for (name, changed, in_portrait) in &changes {
        assert!(figure::body(&base, Facing::Down, 0, 3, size) != figure::body(changed, Facing::Down, 0, 3, size), "{name} is not drawn on the figure");
        if *in_portrait {
            assert!(people::portrait(&base, 3, 2 * size) != people::portrait(changed, 3, 2 * size), "{name} is not drawn on the portrait");
        }
    }
    let walk = figure::body(&base, Facing::Right, 0, 3, size);
    assert!(walk != figure::body(&base, Facing::Right, 1, 3, size), "the walk's frame is not drawn");
}
