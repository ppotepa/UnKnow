//! Depth in the world draw: what stands taller than its tile hides a figure behind it and is
//! hidden by a figure in front of it (docs/gameplay.md, requirement 7). The draw list
//! (`view::paint`) is checked by rendering small scenes and counting the pixels of a figure.

use crate::view::{ground, paint, tall, Layer, What};
use platform::Frame;
use present::canvas::Canvas;
use present::palette as pal;
use present::sprite::{Face, Figure};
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
    }
}

#[test]
fn the_tall_table_matches_the_art() {
    for tile in EVERY {
        let mut highest = 0;
        for (variant, mask) in [(0u32, 0u8), (1, 0), (2, 15), (5, 16), (7, 6)] {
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

fn person() -> Figure {
    Figure { skin: 1, hair: 2, hair_style: 0, cloth: 3, build: 1, facing: sprite_facing(), face: Face::Neutral, stride: 0, dip: 0, blink: false }
}

fn sprite_facing() -> present::sprite::Facing {
    present::sprite::Facing::Down
}

fn is_figure(colour: u8) -> bool {
    (pal::SKIN..pal::SKIN + 4).contains(&colour)
        || (pal::CLOTH..pal::CLOTH + 8).contains(&colour)
        || (pal::CLOTH_DARK..pal::CLOTH_DARK + 8).contains(&colour)
        || (pal::HAIR..pal::HAIR + 8).contains(&colour)
}

/// The pixels of a figure inside the rectangle of a scene drawn from `layers` over the
/// ground tile `tile` at (16, 16) (a tile of 16 pixels), after the list is painted.
fn figure_pixels(tile: Option<Tile>, layers: Vec<Layer>, rect: (usize, usize, usize, usize)) -> usize {
    let mut f = Frame::new(64, 64);
    let mut c = Canvas::new(&mut f);
    c.clear(BLANK);
    if let Some(tile) = tile {
        tiles::tile_joined(&mut c, 16, 16, 16, art(tile), 0, 0, 0);
    }
    paint(&mut c, layers, (0, 0), 16);
    let (x0, y0, w, h) = rect;
    (y0..y0 + h).map(|y| (x0..x0 + w).filter(|&x| is_figure(f.pixels[y * 64 + x])).count()).sum()
}

fn who(feet: i32) -> Layer {
    Layer { base: feet, rank: 3, x: 24, what: What::Person(person()) }
}

fn tree() -> Layer {
    Layer { base: 32, rank: 0, x: 16, what: What::Tile(Tile::Tree, 0, 0, 16) }
}

const TREE_TILE: (usize, usize, usize, usize) = (16, 16, 16, 16);

#[test]
fn a_figure_behind_a_tree_is_hidden_by_it() {
    // Feet 4 pixels into the tree's tile, so the figure is north of the tree's base.
    let alone = figure_pixels(Some(Tile::Tree), vec![who(20)], TREE_TILE);
    assert!(alone > 0, "without the standing part the figure shows over the tree");
    let behind = figure_pixels(Some(Tile::Tree), vec![who(20), tree()], (21, 17, 6, 3));
    assert_eq!(behind, 0, "the crown covers the figure's feet");
    // The list is sorted whatever the order it is given in.
    let swapped = figure_pixels(Some(Tile::Tree), vec![tree(), who(20)], (21, 17, 6, 3));
    assert_eq!(swapped, 0);
}

#[test]
fn a_figure_in_front_of_a_tree_covers_it() {
    let alone = figure_pixels(Some(Tile::Tree), vec![who(33)], TREE_TILE);
    let front = figure_pixels(Some(Tile::Tree), vec![who(33), tree()], TREE_TILE);
    assert!(front > 0);
    assert_eq!(front, alone, "the tree does not take away a pixel of the figure in front of it");
}

#[test]
fn the_board_post_hides_a_figure_behind_it() {
    let post = || Layer { base: 31, rank: 2, x: 16, what: What::Post };
    // Feet at 14: the board's paper (x 18 to 30, from y 13) is south of the feet.
    let alone = figure_pixels(None, vec![who(14)], (18, 11, 12, 4));
    assert!(alone > 0, "the figure reaches the rows of the board");
    let behind = figure_pixels(None, vec![who(14), post()], (18, 11, 12, 4));
    assert_eq!(behind, 0, "the board covers the figure's feet");
    let front = figure_pixels(None, vec![who(40), post()], (18, 11, 12, 4));
    assert_eq!(front, 0, "a figure far south does not reach the board's rows");
    let near = figure_pixels(None, vec![who(33), post()], (18, 13, 12, 10));
    let near_alone = figure_pixels(None, vec![who(33)], (18, 13, 12, 10));
    assert_eq!(near, near_alone, "the post does not cover a figure in front of it");
}
