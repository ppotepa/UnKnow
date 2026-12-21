//! Tests of the building facades: the cell's size, the kinds, lit windows, the sign and the snow.

use super::*;
use crate::cell::Cell;
use present::palette as p;

const ICON: [u8; 8] = [0x18, 0x3C, 0x7E, 0xFF, 0xFF, 0x7E, 0x3C, 0x18];

fn facade(wall: WallKind, roof: RoofKind) -> FacadeArt {
    FacadeArt {
        wall,
        roof,
        chimney: Some(1),
        smoke: false,
        sign: None,
        door_col: 1,
        door: DoorKind::Plain,
        wear: 0,
        snow: false,
        lit: false,
        seed: 7,
    }
}

fn count(c: &Cell, keep: impl Fn(u8) -> bool) -> usize {
    c.px.iter().filter(|&&v| keep(v)).count()
}

#[test]
fn the_cell_is_one_tile_taller_than_the_footprint() {
    let c = building(&facade(WallKind::Stone, RoofKind::Shingle), 4, 2, 16);
    assert_eq!((c.w, c.h), (64, 48));
}

#[test]
fn every_wall_and_roof_kind_draws_differently() {
    let walls = [WallKind::Stone, WallKind::Timber, WallKind::Boards, WallKind::Clay];
    let roofs = [RoofKind::Thatch, RoofKind::Shingle, RoofKind::Slate];
    let mut drawn = Vec::new();
    for w in walls {
        for r in roofs {
            drawn.push(building(&facade(w, r), 4, 3, 16));
        }
    }
    for i in 0..drawn.len() {
        for j in i + 1..drawn.len() {
            assert_ne!(drawn[i], drawn[j], "combinations {i} and {j} draw the same");
        }
    }
}

#[test]
fn the_same_facade_draws_the_same_building() {
    let f = facade(WallKind::Timber, RoofKind::Thatch);
    assert_eq!(building(&f, 3, 2, 20), building(&f, 3, 2, 20));
}

#[test]
fn a_lit_building_shows_lit_windows() {
    let dark = facade(WallKind::Stone, RoofKind::Shingle);
    let lit = FacadeArt { lit: true, ..dark };
    assert_eq!(count(&building(&dark, 3, 2, 16), |v| v == p::WINDOW_LIT), 0);
    assert!(count(&building(&lit, 3, 2, 16), |v| v == p::WINDOW_LIT) > 0);
}

#[test]
fn a_sign_draws_its_icon() {
    let plain = facade(WallKind::Stone, RoofKind::Shingle);
    let signed = FacadeArt { sign: Some(ICON), ..plain };
    let (a, b) = (building(&plain, 3, 2, 16), building(&signed, 3, 2, 16));
    assert!(count(&b, |v| v == p::INK) > count(&a, |v| v == p::INK));
    // The sign lives in the top tile row only.
    let changed = (0..a.px.len()).filter(|&i| a.px[i] != b.px[i]);
    assert!(changed.clone().count() > 0);
    assert!(changed.into_iter().all(|i| (i as i32) / b.w < 16));
}

#[test]
fn snow_whitens_the_roof() {
    let bare = facade(WallKind::Stone, RoofKind::Slate);
    let snowy = FacadeArt { snow: true, ..bare };
    let is_snow = |v: u8| (p::SNOW..=p::SNOW + 3).contains(&v);
    assert_eq!(count(&building(&bare, 3, 2, 16), is_snow), 0);
    assert!(count(&building(&snowy, 3, 2, 16), is_snow) > 0);
}
