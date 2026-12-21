//! The features of the record drawn at the sizes they are used at: every new hair style, outfit,
//! pattern, facial hair, posture and mark, in each facing, at 16 and 32 pixels, and in the portrait at 48.

use super::figure;
use super::{FacialHair, HairStyle, Outfit, Pattern, Person, Posture};
use crate::cell::CLEAR;
use super::Facing;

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
            let marked = Person { freckles: true, scar: true, wrinkles: 2, bandage: true, barefoot: true, ..base };
            assert!(drawn(&marked, facing, size), "the marks at {size}");
        }
    }
}

#[test]
fn the_portrait_draws_the_new_features_at_48() {
    let base = Person::from_seed(7);
    let p = Person { outfit: Outfit::StrawHat, facial: FacialHair::Moustache, freckles: true, scar: true, bandage: true, ..base };
    let c = super::portrait::draw(&p, 9, 48);
    assert!(c.px.iter().any(|&v| v != CLEAR));
}
