//! Tests of the ground: determinism, seamless edges, paved squares, wear and winter.

use super::*;
use present::palette as p;

#[test]
fn the_same_place_draws_the_same_ground() {
    let a = patch(&Around::all(Mat::Grass), 7, (3, 4), 64, 1);
    assert_eq!(a, patch(&Around::all(Mat::Grass), 7, (3, 4), 64, 1));
    assert!(a != patch(&Around::all(Mat::Grass), 7, (4, 4), 64, 1));
}

#[test]
fn a_square_of_road_has_no_grass_holes() {
    let c = patch(&Around::all(Mat::Road), 7, (3, 4), 64, 1);
    assert_eq!(c.count(p::GRASS) + c.count(p::GRASS_ALT), 0);
}

#[test]
fn a_single_road_leaves_grass_on_both_sides() {
    let mut a = Around::all(Mat::Grass);
    a.mat[1] = Mat::Road;
    a.mat[4] = Mat::Road;
    a.mat[7] = Mat::Road;
    let c = patch(&a, 7, (3, 4), 64, 1);
    for y in 0..64 {
        let green = |x: i32| matches!(c.get(x, y), p::GRASS | p::GRASS_ALT | p::LEAF_ALT | p::DIRT);
        assert!(green(1) && green(62), "row {y}");
        assert!(!matches!(c.get(32, y), p::GRASS | p::GRASS_ALT), "row {y}");
    }
}

#[test]
fn water_has_no_grass_and_grass_no_water() {
    let water = patch(&Around::all(Mat::Water), 1, (0, 0), 64, 1);
    assert_eq!(water.count(p::GRASS) + water.count(p::GRASS_ALT), 0);
    let grass = patch(&Around::all(Mat::Grass), 1, (0, 0), 64, 1);
    assert_eq!(grass.count(p::WATER) + grass.count(p::WATER_DEEP), 0);
}

#[test]
fn winter_lays_snow_on_grass_and_field() {
    let snowy = |mat: Mat, season: u8| {
        (0..4).map(|i| patch(&Around::all(mat), 5, (i * 3, i), 32, season).count(p::SNOW + 1)).sum::<usize>()
    };
    for mat in [Mat::Grass, Mat::Field] {
        assert_eq!(snowy(mat, 1), 0);
        assert!(snowy(mat, 3) > 0, "{mat:?}");
    }
}
