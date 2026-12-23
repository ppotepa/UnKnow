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

#[test]
fn every_hurt_and_stage_changes_the_figure() {
    use super::{Healing, Hurt, HurtKind, HurtPart};
    let base = Person { head: HeadWear::Bare, body: BodyWear::Nothing, accessory: Accessory::Nothing, held: Held::Nothing, carrying: false, ..Person::from_seed(3) };
    for size in [32, 48] {
        let sound = figure::draw(&base, Facing::Down, 0, 3, size);
        for part in [HurtPart::Brow, HurtPart::Cheek, HurtPart::Jaw, HurtPart::Arm, HurtPart::Body, HurtPart::Leg] {
            for healing in [Healing::Fresh, Healing::Dressed, Healing::Scab, Healing::Fading, Healing::Scar] {
                for right in [false, true] {
                    let mut who = base;
                    who.marks.hurts[0] = Hurt { kind: HurtKind::Cut, part, right, depth: 2, healing };
                    assert!(differing(&sound, &figure::draw(&who, Facing::Down, 0, 3, size)) > 0, "{part:?} {healing:?} right {right} at {size}");
                }
            }
        }
    }
}

/// Where a picture has anything at all: the outline of the pose, whatever is painted on it.
fn shape(c: &Cell) -> Vec<bool> {
    c.px.iter().map(|&v| v != CLEAR).collect()
}

#[test]
fn a_lame_leg_changes_the_walk_and_a_fading_one_does_not() {
    use super::{Healing, Hurt, HurtKind, HurtPart};
    let base = Person { held: Held::Nothing, carrying: false, ..Person::from_seed(3) };
    for size in [32, 48] {
        for facing in super::FACINGS {
            for right in [false, true] {
                let changed = |healing| {
                    let mut who = base;
                    who.marks.hurts[0] = Hurt { kind: HurtKind::Cut, part: HurtPart::Leg, right, depth: 2, healing };
                    (0..4).any(|step| shape(&figure::draw(&base, facing, step, 3, size)) != shape(&figure::draw(&who, facing, step, 3, size)))
                };
                assert!(changed(Healing::Fresh), "no limp {facing:?} right {right} at {size}");
                assert!(!changed(Healing::Fading), "a fading hurt limps {facing:?} right {right} at {size}");
            }
        }
    }
}

#[test]
fn a_deep_hurt_in_the_body_brings_a_hand_to_the_side() {
    use super::{Action, Healing, Hurt, HurtKind, HurtPart};
    let base = Person { held: Held::Nothing, carrying: false, action: Action::Idle, accessory: Accessory::Nothing, body: BodyWear::Nothing, ..Person::from_seed(3) };
    for size in [32, 48] {
        for facing in [Facing::Down, Facing::Left, Facing::Right] {
            for right in [false, true] {
                let mut who = base;
                who.marks.hurts[0] = Hurt { kind: HurtKind::Cut, part: HurtPart::Body, right, depth: 3, healing: Healing::Fresh };
                let skin = |p: &Person| figure::draw(p, facing, 0, 3, size).px.iter().map(|&v| v == p.skin_color()).collect::<Vec<_>>();
                assert!(skin(&base) != skin(&who), "the hand stays {facing:?} right {right} at {size}");
            }
        }
    }
}
