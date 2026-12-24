//! Depth in the world draw: what stands taller than its tile hides a figure behind it and is
//! hidden by a figure in front of it (docs/gameplay.md, requirement 7). The draw list
//! (`view::paint`) is checked by rendering small scenes and counting the pixels of a figure.

use crate::view::{ground, paint, tall, Layer, What};
use platform::Frame;
use present::canvas::Canvas;
use present::palette as pal;
use crate::figures::Dress;
use present::tiles::{self, TileArt};
use world::Tile;

const EVERY: [Tile; 15] = [
    Tile::Grass,
    Tile::Tuft,
    Tile::Dirt,
    Tile::Path,
    Tile::Water,
    Tile::Tree,
    Tile::Rock,
    Tile::Field,
    Tile::Fence,
    Tile::Wall,
    Tile::Roof,
    Tile::Door,
    Tile::Well,
    Tile::Stall,
    Tile::Bridge,
];

const BLANK: u8 = 1;

fn art(tile: Tile) -> TileArt {
    match tile {
        Tile::Grass => TileArt::Grass,
        Tile::Tuft => TileArt::Tuft,
        Tile::Dirt => TileArt::Dirt,
        Tile::Path => TileArt::Path,
        Tile::Water => TileArt::Water,
        Tile::Tree => TileArt::Tree,
        Tile::Rock => TileArt::Rock,
        Tile::Field => TileArt::Field,
        Tile::Fence => TileArt::Fence,
        Tile::Wall => TileArt::Wall,
        Tile::Roof => TileArt::Roof,
        Tile::Door => TileArt::Door,
        Tile::Well => TileArt::Well,
        Tile::Stall => TileArt::Stall,
        Tile::Bridge => TileArt::Bridge,
        // A gate is drawn as its fence until the game draws the art crate's gates; open it is a way through.
        Tile::Gate => TileArt::Grass,
        Tile::GateOpen => TileArt::Dirt,
        Tile::Lamp => TileArt::Grass,
    }
}

#[test]
fn the_tall_table_matches_the_art() {
    for tile in EVERY {
        let mut highest = 0;
        // Every variant the drawing tells apart (it reads the variant by 2, by 5 and by a hash)
        // with every mask.
        for (variant, mask) in (0u32..64).flat_map(|v| (0u8..32).map(move |m| (v, m))) {
            // A tile at (16, 16) in a 48 by 48 frame of blank pixels.
            let mut f = Frame::new(48, 48);
            let mut c = Canvas::new(&mut f);
            c.clear(BLANK);
            tiles::tile_joined(&mut c, 16, 16, 16, art(tile), variant, 0, mask);
            let at = |x: usize, y: usize| f.pixels[y * 48 + x];
            for y in 0..16 {
                for x in 0..48 {
                    assert_eq!(at(x, y), BLANK, "{tile:?} draws above its top edge at {x},{y}");
                }
            }
            let colours = ground(tile);
            // Flat tiles (grass, tufts, dirt, path, water, field, bridge) are the ground itself: a
            // figure on them or beside them is always over them, so they are excluded from the
            // measure. The bridge's rails reach all 16 rows, but they are a floor to walk on.
            if tall(tile) == 0 {
                assert!(colours.is_empty(), "{tile:?} is flat and has no standing part");
                highest = tall(tile) as usize;
                continue;
            }
            let top = (16..32).find(|&y| (16..32).any(|x| !colours.contains(&at(x, y)))).expect("something stands");
            highest = highest.max(32 - top);
        }
        // The table gives the most any mask or variant stands (a fence with an arm to the north).
        assert_eq!(highest, tall(tile) as usize, "{tile:?} stands {highest} rows, the table says {}", tall(tile));
    }
}

fn person() -> Dress {
    let look = world::Look { skin: 1, hair: 2, hair_style: 0, cloth: 3, build: 1 };
    Dress { who: crate::figures::person_of(kernel::PersonId(1), look, 30, &Default::default()), seed: 2, stance: faces::Stance::at(0, art::people::Action::Idle) }
}

fn is_figure(colour: u8, ink: bool) -> bool {
    (ink && colour == pal::INK)
        || (pal::SKIN..pal::SKIN + 4).contains(&colour)
        || (pal::CLOTH..pal::CLOTH + 8).contains(&colour)
        || (pal::CLOTH_DARK..pal::CLOTH_DARK + 8).contains(&colour)
        || (pal::HAIR..pal::HAIR + 8).contains(&colour)
}

/// The pixels of a figure inside the rectangle of a scene drawn from `layers` over the
/// ground tile `tile` at (16, 16) (a tile of 16 pixels), after the list is painted.
fn figure_pixels(tile: Option<Tile>, layers: Vec<Layer>, rect: (usize, usize, usize, usize), ink: bool) -> usize {
    let mut f = Frame::new(64, 64);
    let mut c = Canvas::new(&mut f);
    c.clear(BLANK);
    if let Some(tile) = tile {
        tiles::tile_joined(&mut c, 16, 16, 16, art(tile), 0, 0, 0);
    }
    paint(&mut c, layers, (0, 0), 16);
    let (x0, y0, w, h) = rect;
    (y0..y0 + h).map(|y| (x0..x0 + w).filter(|&x| is_figure(f.pixels[y * 64 + x], ink)).count()).sum()
}

fn who(feet: i32) -> Layer {
    Layer { base: feet, rank: 3, x: 24, what: What::Person(person(), None) }
}

fn tree() -> Layer {
    Layer { base: 32, rank: 0, x: 16, what: What::Tile(Tile::Tree, 0, 0, 16) }
}

const TREE_TILE: (usize, usize, usize, usize) = (16, 16, 16, 16);

#[test]
fn a_figure_behind_a_tree_is_hidden_by_it() {
    // Feet 4 pixels into the tree's tile, so the figure is north of the tree's base.
    let alone = figure_pixels(Some(Tile::Tree), vec![who(20)], TREE_TILE, true);
    assert!(alone > 0, "without the standing part the figure shows over the tree");
    let behind = figure_pixels(Some(Tile::Tree), vec![who(20), tree()], (21, 17, 6, 3), true);
    assert_eq!(behind, 0, "the crown covers the figure's feet");
    // The list is sorted whatever the order it is given in.
    let swapped = figure_pixels(Some(Tile::Tree), vec![tree(), who(20)], (21, 17, 6, 3), true);
    assert_eq!(swapped, 0);
}

#[test]
fn a_figure_in_front_of_a_tree_covers_it() {
    let alone = figure_pixels(Some(Tile::Tree), vec![who(33)], TREE_TILE, true);
    let front = figure_pixels(Some(Tile::Tree), vec![who(33), tree()], TREE_TILE, true);
    assert!(front > 0);
    assert_eq!(front, alone, "the tree does not take away a pixel of the figure in front of it");
}

fn roof() -> Layer {
    Layer { base: 32, rank: 0, x: 16, what: What::Tile(Tile::Roof, 0, 0, 16) }
}

#[test]
fn a_figure_behind_a_roof_is_hidden_by_it() {
    // Feet 4 pixels into the roof's tile, so the figure is north of the roof's base.
    let alone = figure_pixels(Some(Tile::Roof), vec![who(20)], TREE_TILE, true);
    assert!(alone > 0, "without the roof the figure shows over the roof tile");
    let behind = figure_pixels(Some(Tile::Roof), vec![who(20), roof()], (21, 17, 6, 3), true);
    assert_eq!(behind, 0, "the roof covers the figure's feet");
    // The list is sorted whatever the order it is given in.
    let swapped = figure_pixels(Some(Tile::Roof), vec![roof(), who(20)], (21, 17, 6, 3), true);
    assert_eq!(swapped, 0);
}

#[test]
fn a_figure_in_front_of_a_roof_is_not_hidden_by_it() {
    let alone = figure_pixels(Some(Tile::Roof), vec![who(33)], TREE_TILE, true);
    let front = figure_pixels(Some(Tile::Roof), vec![who(33), roof()], TREE_TILE, true);
    assert!(front > 0);
    assert_eq!(front, alone, "the roof does not take away a pixel of the figure in front of it");
}

#[test]
fn the_board_post_hides_a_figure_behind_it() {
    let post = || Layer { base: 32, rank: 2, x: 16, what: What::Post };
    // Feet at 14: the board's paper (x 18 to 30, from y 13) is south of the feet.
    let alone = figure_pixels(None, vec![who(14)], (18, 11, 12, 4), false);
    assert!(alone > 0, "the figure reaches the rows of the board");
    let behind = figure_pixels(None, vec![who(14), post()], (18, 11, 12, 4), false);
    assert_eq!(behind, 0, "the board covers the figure's feet");
    let front = figure_pixels(None, vec![who(40), post()], (18, 11, 12, 4), false);
    assert_eq!(front, 0, "a figure far south does not reach the board's rows");
    let near = figure_pixels(None, vec![who(33), post()], (18, 13, 12, 10), false);
    let near_alone = figure_pixels(None, vec![who(33)], (18, 13, 12, 10), false);
    assert_eq!(near, near_alone, "the post does not cover a figure in front of it");
}

fn ring_layer(x: i32, base: i32) -> Layer {
    Layer { base, rank: 1, x, what: What::Ring }
}

/// The pixels of a 64 by 64 scene drawn by `draw` over blank.
fn scene(draw: impl FnOnce(&mut Canvas)) -> Vec<u8> {
    let mut f = Frame::new(64, 64);
    let mut c = Canvas::new(&mut f);
    c.clear(BLANK);
    draw(&mut c);
    f.pixels
}

#[test]
fn the_ring_is_under_the_post_and_a_beast_on_its_tile() {
    // The ring at the bottom of the tile (16, 16); what stands on the tile covers it, as it always did.
    let ring_first = |c: &mut Canvas| crate::view::paint_scene(c, true, Some((24, 32)), vec![], (0, 0), 16);
    let post = scene(|c| paint(c, vec![Layer { base: 32, rank: 2, x: 16, what: What::Post }, ring_layer(24, 32)], (0, 0), 16));
    let post_old = scene(|c| {
        ring_first(c);
        crate::beasts::board_post(c, 16, 16, 16);
    });
    assert_eq!(post, post_old);
    let boar = scene(|c| paint(c, vec![Layer { base: 32, rank: 2, x: 24, what: What::Beast(overmind::Beast::Boar, crate::beasts::BeastPose::Idle, 3, 1) }, ring_layer(24, 32)], (0, 0), 16));
    let boar_old = scene(|c| {
        ring_first(c);
        crate::beasts::beast(c, overmind::Beast::Boar, 16, 16, 16, 3);
    });
    assert_eq!(boar, boar_old);
}

#[test]
fn indoors_the_ring_is_under_every_figure_as_before() {
    // A figure whose feet are one pixel north of the ring's middle: by base it would be under the ring.
    let drawn = scene(|c| crate::view::paint_scene(c, true, Some((24, 32)), vec![who(31)], (0, 0), 16));
    let old = scene(|c| {
        crate::view::paint_scene(c, true, Some((24, 32)), vec![], (0, 0), 16);
        paint(c, vec![who(31)], (0, 0), 16);
    });
    assert_eq!(drawn, old);
    let outdoors = scene(|c| crate::view::paint_scene(c, false, Some((24, 32)), vec![who(31)], (0, 0), 16));
    assert_ne!(outdoors, old, "outdoors the ring is in the list, so the test can tell the two apart");
}

#[test]
fn a_sign_is_drawn_with_its_own_figure() {
    const ROWS: [u8; 8] = [0x18; 8];
    let with_sign = |feet: i32| Layer { base: feet, rank: 3, x: 24, what: What::Person(person(), Some((&ROWS, pal::INK, 8))) };
    let drawn = scene(|c| paint(c, vec![with_sign(40), with_sign(36)], (0, 0), 16));
    let old = scene(|c| {
        for feet in [36, 40] {
            crate::figures::draw(c, 24, feet, 16, &person());
            crate::view::sign_box(c, 24, feet - 23, 1, &ROWS, pal::INK, pal::INK, 8);
        }
    });
    assert_eq!(drawn, old, "each sign follows its figure in the sorted list");
}

#[test]
fn the_boxes_cover_the_arms_of_a_broad_build_and_the_boars_snout() {
    // A broad figure lying across the view is the widest.
    let mut broad = person();
    broad.who.build = art::people::Build::Stocky;
    broad.stance = faces::Stance::at(2, art::people::Action::Sleep);
    let mut f = Frame::new(64, 64);
    let mut c = Canvas::new(&mut f);
    c.clear(BLANK);
    crate::figures::draw(&mut c, 32, 40, 16, &broad);
    let xs: Vec<usize> = (0..64).filter(|&x| (0..64).any(|y| f.pixels[y * 64 + x] != BLANK)).collect();
    let (left, right) = (xs[0] as i32, *xs.last().unwrap() as i32);
    let layer = Layer { base: 40, rank: 3, x: 32, what: What::Person(broad, None) };
    let b = layer.bounds(16);
    assert!(b.0 <= left && right < b.0 + b.2, "the box {b:?} holds the drawn columns {left} to {right}");
    let mut g = Frame::new(64, 64);
    let mut d = Canvas::new(&mut g);
    d.clear(BLANK);
    crate::beasts::beast(&mut d, overmind::Beast::Boar, 16, 16, 16, 0);
    let first = (0..64).find(|&x| (0..64).any(|y| g.pixels[y * 64 + x] != BLANK)).unwrap() as i32;
    let boar = Layer { base: 32, rank: 2, x: 24, what: What::Beast(overmind::Beast::Boar, crate::beasts::BeastPose::Idle, 0, 1) };
    assert!(boar.bounds(16).0 <= first, "the box holds the snout at column {first}");
}
