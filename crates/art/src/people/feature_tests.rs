//! The features of the record drawn at the sizes they are used at: every new hair style, outfit,
//! pattern, facial hair, posture and mark, in each facing, at 16 and 32 pixels, and in the portrait at 48.

use super::figure;
use super::{Accessory, BodyWear, Clothing, FacialHair, Facing, Held, HairStyle, HeadWear, Marks, Outfit, Pattern, Person, Posture};
use crate::cell::{Cell, CLEAR};

/// How many pixels of two cells of one size differ.
fn differing(a: &Cell, b: &Cell) -> usize {
    a.px.iter().zip(&b.px).filter(|(x, y)| x != y).count()
}

#[test]
fn every_outfit_is_seen_at_tile_32() {
    // A bare head and no armour, accessory or load, so that nothing over the garment hides the outfit.
    for seed in 1..=4u64 {
        let base = Person {
            head: HeadWear::Bare,
            body: BodyWear::Nothing,
            accessory: Accessory::Nothing,
            held: Held::Nothing,
            clothing: Clothing::Tunic,
            carrying: false,
            outfit: Outfit::Plain,
            ..Person::from_seed(seed)
        };
        let plain = figure::draw(&base, Facing::Down, 0, seed, 32);
        for outfit in [Outfit::Apron, Outfit::LeatherApron, Outfit::StrawHat, Outfit::Hood, Outfit::Tabard, Outfit::Smock] {
            let worn = figure::draw(&Person { outfit, ..base }, Facing::Down, 0, seed, 32);
            let n = differing(&plain, &worn);
            assert!(n >= 12, "{outfit:?} differs from plain in {n} pixels at 32 (seed {seed})");
        }
    }
}

fn drawn(p: &Person, facing: Facing, size: i32) -> bool {
    let c = figure::draw(p, facing, 1, 9, size);
    c.px.iter().any(|&v| v != CLEAR)
}

#[test]
fn every_new_feature_draws_at_16_and_32() {
    let base = Person::from_seed(7);
    let styles = [HairStyle::Braid, HairStyle::Bun, HairStyle::Receding, HairStyle::LongFringe, HairStyle::ShavedSides];
    let outfits = [Outfit::Apron, Outfit::StrawHat, Outfit::Hood, Outfit::Tabard, Outfit::Smock, Outfit::LeatherApron];
    let patterns = [Pattern::Stripes, Pattern::Patches, Pattern::Check];
    let facial = [FacialHair::Stubble, FacialHair::Moustache, FacialHair::Beard];
    let postures = [Posture::Stooped, Posture::Swaying];
    for size in [16, 32] {
        for facing in [Facing::Down, Facing::Up, Facing::Right] {
            for &hair_style in &styles {
                assert!(drawn(&Person { hair_style, ..base }, facing, size), "{hair_style:?} at {size}");
            }
            for &outfit in &outfits {
                assert!(drawn(&Person { outfit, ..base }, facing, size), "{outfit:?} at {size}");
            }
            for &pattern in &patterns {
                assert!(drawn(&Person { pattern, ..base }, facing, size), "{pattern:?} at {size}");
            }
            for &facial in &facial {
                assert!(drawn(&Person { facial, beard: facial == FacialHair::Beard, ..base }, facing, size), "{facial:?} at {size}");
            }
            for &posture in &postures {
                assert!(drawn(&Person { posture, ..base }, facing, size), "{posture:?} at {size}");
            }
            let marked = Person { freckles: true, marks: Marks { scar: 2, bandage: 2, ..Marks::default() }, wrinkles: 2, barefoot: true, ..base };
            assert!(drawn(&marked, facing, size), "the marks at {size}");
        }
    }
}

#[test]
fn the_portrait_draws_the_new_features_at_48() {
    let base = Person::from_seed(7);
    let p = Person { outfit: Outfit::StrawHat, facial: FacialHair::Moustache, freckles: true, marks: Marks { scar: 2, bandage: 2, ..Marks::default() }, ..base };
    let c = super::portrait::draw(&p, 9, 48);
    assert!(c.px.iter().any(|&v| v != CLEAR));
}
