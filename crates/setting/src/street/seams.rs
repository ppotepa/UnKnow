//! Seams do not show: the picture laid together from pieces, each drawn from a world of its own, is the picture that one
//! view draws of the whole screen.

use super::build::{Ask, Cache};
use super::maker::Lab;
use super::glass::Glass;
use super::piece::{Key, Piece};
use super::view::{each, Measure, Points};
use super::{land, stand, styles_of};
use crate::plan::Town;
use crate::{Lies, Lying, Season};
use solid::{Styling, Val, Weather};
use std::collections::BTreeSet;
use std::sync::Arc;
use world::things::Kind;
use world::{Params, PlaceKind, Pos, Tile};

const STYLE: &str = include_str!("../../../app-game/src/world-style.json");
const SIZE: [usize; 2] = [1152, 918];

/// The middle of the square, the door of a home, and a place among trees.
fn places(world: &world::World) -> [Pos; 3] {
    let of = |kind: PlaceKind| world.places.iter().find(|p| p.kind == kind).expect("such a place");
    let square = of(PlaceKind::Square);
    let square = Pos::new(square.corner.x + square.width / 2, square.corner.y + square.height / 2);
    let n = world.map.size();
    let trees = |p: Pos| (-6..=6).flat_map(|y| (-8..=8).map(move |x| (x, y))).filter(|(x, y)| world.map.get(Pos::new(p.x + x, p.y + y)) == Tile::Tree).count();
    // half of the ground there is wood
    let wood = (12..n - 12).flat_map(|y| (12..n - 12).map(move |x| Pos::new(x, y))).min_by_key(|p| trees(*p).abs_diff(90)).expect("a wood");
    [square, of(PlaceKind::Home).entry, wood]
}

#[test]
fn the_picture_from_pieces_is_the_whole_one() {
    pieces_against_whole(3, &[8 * 4, 17 * 4 + 1, 22 * 4], &[0.0]);
}
#[test]
fn it_is_so_at_other_turns_too() {
    pieces_against_whole(1, &[17 * 4 + 1], &[30.0, 45.0, 90.0, 137.0, 180.0, 225.0, 301.0]);
}

/// Draws the first places at these quarters of an hour and turns of the camera, whole and in pieces.
fn pieces_against_whole(first: usize, quarters: &[i64], turns: &[f64]) {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let town = Arc::new(Town::of(&world));
    let styles = styles_of(&mut Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
    let north = Measure::of(land::tile_m(&town), &styles.still, SIZE[0], SIZE[1]);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get().min(6));
    let mut cache = Cache::default();
    let (mut points, mut other, mut most, mut lost) = (0_usize, 0, 0, 0);
    for (n, p) in places(&world).into_iter().enumerate().take(first) {
        let things = [(3, 1), (-2, 2), (1, -2)].map(|(x, y)| Lying { id: (n as i32 * 10 + y + 5) as u32, kind: Kind::Barrel, count: 1, lies: Lies::Tile(Pos::new(p.x + x, p.y + y)) });
        for (quarter, m) in quarters.iter().flat_map(|q| turns.iter().map(|t| (*q, north.turned(*t)))) {
            let key = Key { quarter, weather: Weather::named("clear").expect("clear"), season: Season::Summer };
            let moved = BTreeSet::new();
            let ask = Ask { town: &town, things: &things, moved: &moved, season: key.season, detail: stand::WOOD_DETAIL, hour: key.hour(), ground: true, threads };
            let [x, z] = land::middle(&town, p);
            // a step off the net of the pieces
            let centre = m.centre(x + 0.37, z + 0.21);
            // the painter's nets lie on the town, four points wide: so the one view starts on them too
            let [x0, y0, x1, y1] = m.seen(centre);
            let seen = [x0.div_euclid(4) * 4, y0.div_euclid(4) * 4, x1, y1];
            let mut draw = |points: Points, palette: Option<Option<solid::Palette>>| {
                let mut lab = Lab::default();
                lab.view.threads(threads);
                lab.build(&m, points, &key, 0, &ask, &mut cache);
                lab.light(&m, &key, palette.clone().flatten());
                let palette = palette.unwrap_or_else(|| lab.palette(&m, &styles, threads));
                lab.light(&m, &key, palette.clone());
                lab.draw(&m, points, &styles);
                (palette, lab)
            };
            let (palette, lab) = draw(seen, None);
            let (e, l) = (m.edge as usize, &lab.view.still);
            let (whole, _) = lab.view.cut_out([e, e, l.cols - 1 - e, l.rows - 1 - e]);
            let mut glass = Glass::new(&m, &styles);
            glass.aim(&m, centre);
            for id in each(m.pieces(seen)) {
                let points = m.points([id[0], id[1], id[0], id[1]]);
                let (_, lab) = draw(points, Some(palette.clone()));
                let piece = Piece::of(id, m, key, 0, lab.cut(&m, points, id), lab.built().expect("a world"));
                glass.lay(&m, &Arc::new(piece));
            }
            // the points of the screen under the glass, which reaches a little farther
            let (a, l) = (whole.picture(), &glass.view.still);
            let from = [0, 1].map(|n| (seen[n] - glass.first[n]) as usize);
            let b: Vec<[u8; 4]> = (0..whole.rows).flat_map(|y| &l.base.as_chunks::<4>().0[(y + from[1]) * l.cols + from[0]..][..whole.cols]).copied().collect();
            assert_eq!(a.len(), b.len());
            let off = |(a, b): (&[u8; 3], &[u8; 4])| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
            let wrong: Vec<(usize, u8)> = a.iter().zip(&b).map(off).enumerate().filter(|(_, d)| *d > 0).collect();
            let drawn = b.iter().filter(|p| p[3] > 0).count();
            println!("{p:?} {}:00 at {}: {} points, {} differ, by {} at most, first {:?}", key.hour(), m.turn, a.len(), wrong.len(), wrong.iter().map(|w| w.1).max().unwrap_or(0), wrong.first().map(|w| [w.0 % whole.cols, w.0 / whole.cols]));
            points += a.len();
            other += wrong.len();
            most = most.max(wrong.iter().map(|w| w.1).max().unwrap_or(0));
            lost += a.len() - drawn;
        }
    }
    println!("{points} points, {other} differ, by {most} at most; {lost} show nothing");
    assert_eq!((other, lost), (0, 0));
}
