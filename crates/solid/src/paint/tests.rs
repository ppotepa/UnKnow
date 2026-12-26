//! What must hold without the mock-up at hand; the numbers themselves are compared by `examples/compare_paint.rs`.
use super::*;
use crate::light::{Light, Moment, Weather};
use crate::mesh::Material;
use crate::style::{Drawing, Style};
use crate::view::{Show, Styles, View};
use crate::{yard, Camera};
use std::sync::Arc;

fn seen(hour: f64) -> View {
    let mut v = View::new(48, 32);
    let camera = Camera { at: [0.5, 0.6, 0.0], yaw: 25.0, span: 9.0, ..Camera::default() };
    v.styled(&Styles::default(), false).set_world(Arc::new(yard::world()), &Moment { hour, ..Moment::default() }, &Show::default());
    v.look(&camera).draw(None);
    v
}
fn brightness(v: &View) -> f64 {
    v.still.raw.as_chunks::<4>().0.iter().map(|p| f64::from(p[0] + p[1] + p[2])).sum()
}

#[test]
fn a_day_is_brighter_than_a_night() {
    let (day, night) = (seen(13.0), seen(23.0));
    assert!(brightness(&day) > 2.0 * brightness(&night));
    assert!(day.still.raw.iter().all(|v| v.is_finite()));
    assert!(day.still.raw.as_chunks::<4>().0.iter().all(|p| p[3] >= SKIN));
}

#[test]
fn rows_painted_apart_are_the_picture_painted_at_once() {
    let v = seen(13.0);
    let l = &v.still;
    let mut rows = vec![0.0; l.gw * 4 * 3];
    paint(l, &v.sight, [0, 9, l.gw - 1, 11], &mut rows);
    assert_eq!(rows, l.raw[9 * l.gw * 4..12 * l.gw * 4]);
}

/// The yard made fine and then small, with soft shadows: all finer points painted, or only those at edges.
fn fine(edges: f64, threads: usize) -> View {
    let mut v = View::new(96, 64);
    let still = Style { draw: Drawing::Fine, samples: 3.0, fine_edges: edges, blur: 1.2, ..Style::plain() };
    let camera = Camera { at: [0.5, 0.6, 0.0], yaw: 25.0, span: 9.0, ..Camera::default() };
    let styles = Styles { still, ..Styles::default() };
    v.threads(threads).styled(&styles, false).set_world(Arc::new(yard::world()), &Moment { hour: 13.0, ..Moment::default() }, &Show::default());
    v.look(&camera).draw(None);
    v
}

#[test]
fn fine_only_at_edges_is_the_same_on_any_number_of_threads_and_painted_in_parts() {
    let _share = crate::crew::sharing_from(64);
    let one = fine(1.0, 1);
    let l = &one.still;
    assert_eq!((l.k, l.q), (3, 1));
    for threads in [4, 12] {
        assert!(fine(1.0, threads).still.raw == l.raw, "{threads} threads paint another picture");
    }
    // two rows of points from the middle of the picture, by themselves
    let (from, to) = (9 * l.k, 11 * l.k);
    let mut rows = vec![0.0; l.gw * 4 * (to - from)];
    paint(l, &one.sight, [0, from, l.gw - 1, to - 1], &mut rows);
    assert!(rows == l.raw[from * l.gw * 4..to * l.gw * 4]);
}

#[test]
fn fine_only_at_edges_is_near_the_picture_of_all_finer_points() {
    let (all, edges) = (fine(0.0, 4), fine(1.0, 4));
    let (a, b) = (&all.still.col, &edges.still.col);
    assert!(a != b, "nothing was left out");
    let apart: f64 = a.iter().zip(b).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>() / a.len() as f64;
    assert!(apart < 1.5, "the pictures are {apart:.2} of 255 apart in the middle");
    // where a point is all sky or one flat wall its finer points are one colour
    let l = &edges.still;
    let flat = (0..l.rows).flat_map(|y| (0..l.cols).map(move |x| (x, y))).filter(|&(x, y)| {
        let first = l.raw[(y * l.k * l.gw + x * l.k) * 4..][..4].to_vec();
        (0..l.k).all(|v| (0..l.k).all(|u| l.raw[((y * l.k + v) * l.gw + x * l.k + u) * 4..][..4] == first[..]))
    });
    assert!(flat.count() * 3 > l.cols * l.rows, "under a third of the points are painted once");
}

#[test]
fn wind_moves_only_leaves() {
    let mut v = seen(13.0);
    sway(&mut v.still, &v.sight, 1.3, 1.0);
    let l = &v.still;
    assert!(l.leafy.contains(&1));
    for (i, (a, b)) in l.out.as_chunks::<4>().0.iter().zip(l.base.as_chunks::<4>().0).enumerate() {
        assert!(a == b || l.leafy[i] == 1);
    }
}

#[test]
fn tones_go_in_steps_and_are_made_anew_for_another_shade() {
    let three = Style { tones: 3.0, ..Style::plain() };
    assert_eq!(banded(&three, Stuff::Wood, 0.3, 0, 0), 1.0 / 3.0);
    assert_eq!(banded(&Style { tones: 0.0, ..three }, Stuff::Wood, 0.3, 0, 0), 0.3);
    let m = Material { c: [100.0, 80.0, 60.0], kind: Stuff::Wood, tex: None, weight: 1.0, glow: 0.0, always: false, through: false, base: 0 };
    let mut kept = Vec::new();
    tones::keep(3, &mut kept, std::slice::from_ref(&m), 1.0);
    let before = kept[0].at(0.1);
    tones::keep(3, &mut kept, std::slice::from_ref(&m), 0.0);
    assert_ne!(kept[0].at(0.1), before);
    // light and shade at the ends of the scale, and a light beyond them
    assert_eq!(kept[0].at(5.0), kept[0].at(1.3));
    assert_eq!(kept[0].at(-1.0), kept[0].at(0.0));
}

#[test]
fn rain_falls_only_in_rain() {
    let rain = Moment { weather: Weather::Rain, ..Moment::default() };
    assert!(falling(320.0, 200.0, &Moment::default(), false, 1.0, 0.4).is_none());
    let (wet, snow) = (falling(320.0, 200.0, &rain, false, 1.0, 0.4), falling(320.0, 200.0, &rain, true, 1.0, 0.4));
    assert!(wet.is_some_and(|f| f.streaks.len() == 17 && matches!(f.streaks[0], Streak::Drop { .. })));
    assert!(snow.is_some_and(|f| f.streaks.len() == 25 && matches!(f.streaks[0], Streak::Flake { .. })));
    let light = Light::of(&rain);
    assert!(sky_into([0.0, 1.0, 0.0], &light, 3, 4).iter().all(|c| (0.0..=255.0).contains(c)));
}
