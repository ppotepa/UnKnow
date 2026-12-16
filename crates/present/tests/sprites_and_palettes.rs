//! Missing sprites and bad palettes, on the tile pictures (packet 8G1, seed suite list): every tile
//! picture draws something, in every size, variant, age and set of joins; every palette index it
//! uses is one of the 64 the palettes define; and in every palette each picture shows more than one
//! colour. Tests only: nothing here changes the drawing.

use platform::Frame;
use present::canvas::Canvas;
use present::palette::PALETTES;
use present::tiles::{tile_joined, TileArt, ALL};

/// The value a frame starts with; a pixel still holding it was not drawn.
const UNDRAWN: u8 = 255;

/// The palettes define 64 colours; any index from 64 up draws black or nothing.
const PALETTE_SIZE: u8 = 64;

const SIZES: [i32; 3] = [16, 24, 32];

/// The palette indexes a picture draws, in order, with the frame cleared to `UNDRAWN` first.
fn drawn(art: TileArt, size: i32, variant: u32, age: u64, mask: u8) -> Vec<u8> {
    let mut f = Frame::new(64, 64);
    f.pixels.fill(UNDRAWN);
    tile_joined(&mut Canvas::new(&mut f), 0, 0, size, art, variant, age, mask);
    f.pixels.into_iter().filter(|&v| v != UNDRAWN).collect()
}

#[test]
fn every_tile_art_draws_something_with_palette_indexes_in_range() {
    for art in ALL {
        for size in SIZES {
            for variant in 0..6u32 {
                for age in [0u64, 1_000] {
                    for mask in 0..16u8 {
                        let px = drawn(art, size, variant, age, mask);
                        assert!(!px.is_empty(), "{art:?} at size {size} variant {variant} age {age} mask {mask} draws nothing");
                        let bad = px.iter().find(|&&v| v >= PALETTE_SIZE);
                        assert!(bad.is_none(), "{art:?} at size {size} uses index {:?}, outside the 64 the palettes define", bad);
                    }
                }
            }
        }
    }
}

#[test]
fn every_tile_art_shows_more_than_one_colour_in_every_palette() {
    for p in PALETTES {
        for art in ALL {
            let mut colours = std::collections::BTreeSet::new();
            for variant in 0..6u32 {
                for v in drawn(art, 32, variant, 0, 0) {
                    let c = p.colors[v as usize];
                    colours.insert((c.r, c.g, c.b));
                }
            }
            assert!(colours.len() >= 2, "{}: {art:?} shows {} colour(s)", p.name, colours.len());
        }
    }
}
