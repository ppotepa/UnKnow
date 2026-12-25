//! What must hold without the mock-up at hand; the numbers themselves are compared by `examples/compare_paint.rs`.
use super::*;
use crate::light::{Light, Moment, Weather};
use crate::mesh::Material;
use crate::style::Style;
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
