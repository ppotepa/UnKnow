//! What the comparison with the mock-up does not reach: parts, taking away what moved, finish and palettes together, and sizes a game may ask for.
use super::*;
use crate::yard;
use crate::looks::{start, Look};
use crate::palette::PaletteUse;
use crate::style::Drawing;
use std::sync::Arc;

pub(super) fn a_view(inside: bool) -> View {
    let mut v = View::new(80, 50);
    v.styled(&Styles { stand_out: 0.5, ..Styles::default() }, false);
    v.set_world(Arc::new(yard::world()), &Moment { hour: 21.0, ..Moment::default() }, &Show { inside, ..Show::default() });
    v.look(&Camera { at: [0.5, 0.6, 0.0], yaw: 25.0, span: 9.0, ..Camera::default() });
    v
}
pub(super) fn walker(x: f64) -> Arc<World> {
    let mut k = crate::Kit::new();
    yard::walker(&mut k);
    let mut w = World::new();
    w.take(&k.mesh, &crate::Take { at: [x, 0.0, 1.1], thing: 5, ..crate::Take::default() });
    Arc::new(w)
}

/// The colours of the points that a layer covers, with their places. Where it covers nothing the painter leaves the colour
/// of the point before, which hangs on where the rows were cut.
fn covered(l: &Layer) -> Vec<(usize, [f32; 4])> {
    l.raw.as_chunks::<4>().0.iter().copied().enumerate().filter(|(_, p)| p[3] != 0.0).collect()
}

#[test]
fn a_picture_in_parts_is_the_same_picture() {
    let (mut whole, mut slow) = (a_view(true), a_view(true));
    whole.draw(None);
    let steps: Vec<f64> = slow.parts(7, None).collect();
    assert_eq!((steps[0], steps[steps.len() - 1]), (0.0, 1.0));
    assert!(steps.len() > 10 && steps.windows(2).all(|s| s[0] <= s[1]), "{steps:?}");
    assert_eq!(whole.compose(), slow.compose());
    assert!(whole.live.boxes.len() == 1 && whole.still.raw == slow.still.raw && covered(&whole.live) == covered(&slow.live));
}

#[test]
fn what_moved_is_taken_away_again() {
    let mut v = a_view(true);
    let empty = v.draw(None).compose();
    let here = v.draw_live(Some(walker(-0.4)), 0.0).compose();
    assert_ne!(here, empty);
    let spot = v.live.bodies[0];
    let (x, y) = ((spot[0] + spot[2]) as f64 / 2.0, (spot[1] + spot[3]) as f64 / 2.0);
    assert!(v.at(x, y).is_some_and(|s| s.moving && s.thing == 5));
    v.draw_live(Some(walker(1.4)), 0.1);
    assert_eq!(v.draw_live(None, 0.2).compose(), empty);
    assert!(v.live.key == v.live.key0 && v.live.ids == v.live.ids0 && v.sight.lamps.iter().all(|l| l.live.is_empty()));
    assert_eq!(v.draw_live(Some(walker(-0.4)), 0.3).compose(), here);
}

#[test]
fn people_between_two_steps_leave_no_trace() {
    let (mut whole, mut slow) = (a_view(true), a_view(true));
    whole.draw(None);
    slow.draw(None).draw_live(Some(walker(-0.4)), 0.0);
    let mut work = slow.start(7, None);
    while slow.advance(&mut work).is_some() {
        if !matches!(slow.advance(&mut work), Some(done) if done == 1.0) {
            slow.draw_live(Some(walker(0.9)), 0.1);
        }
    }
    // what is done is not taken away by asking once more
    slow.draw_live(Some(walker(0.9)), 0.1);
    assert!(slow.advance(&mut work).is_none() && slow.sight.movers.is_some());
    assert!(whole.still.raw == slow.still.raw && covered(&whole.live) == covered(&slow.live) && !covered(&whole.live).is_empty());
    assert_eq!(whole.compose(), slow.draw_live(None, 0.2).compose());
}

#[test]
fn another_world_may_come_while_people_walk() {
    let mut v = a_view(true);
    v.draw(None).draw_live(Some(walker(-0.4)), 0.0);
    let small = Arc::new((*walker(0.0)).clone());
    v.set_world(Arc::clone(&small), &Moment { hour: 21.0, ..Moment::default() }, &Show::default());
    assert_eq!(v.draw_live(Some(walker(0.4)), 0.0).at(1.0, 1.0), None);
    let mut work = v.start(9, None);
    while v.advance(&mut work).is_some() {
        v.draw_live(Some(walker(0.4)), 0.1);
    }
    let after = v.draw_live(None, 0.2).compose();
    let mut fresh = a_view(true);
    fresh.set_world(small, &Moment { hour: 21.0, ..Moment::default() }, &Show::default());
    assert_eq!(after, fresh.draw(None).compose());
}

/// The colours a layer shows where it covers at all.
fn shown(l: &Layer) -> Vec<[u8; 3]> {
    l.base.as_chunks::<4>().0.iter().filter(|p| p[3] > 0).map(|p| [p[0], p[1], p[2]]).collect()
}

#[test]
fn each_layer_gets_its_palette_or_both_the_first() {
    let choice = |name| PaletteChoice { from: PaletteUse::named(name).unwrap(), count: 12.0, ..PaletteChoice::default() };
    let mut v = a_view(false);
    let mut set = Styles { stand_out: 0.5, palettes: [choice("scene"), choice("greens")], ..Styles::default() };
    v.styled(&set, false).draw(None);
    let [still, live] = [&v.still, &v.live].map(|l| l.palette.as_ref().unwrap().colours.clone());
    assert_ne!(still, live);
    assert!(shown(&v.still).iter().all(|c| still.contains(c)) && shown(&v.live).iter().all(|c| live.contains(c)) && !shown(&v.live).is_empty());
    // one palette for both is made from both, and who will walk there
    set.one_palette = true;
    v.styled(&set, false).develop(Some(&walker(0.0)));
    let both = v.still.palette.as_ref().unwrap().colours.clone();
    assert_eq!(v.live.palette.as_ref().unwrap().colours, both);
    assert_ne!(both, still);
    assert!(shown(&v.live).iter().all(|c| both.contains(c)));
    // and none at all shows the colours as they are
    v.styled(&Styles::default(), false).develop(None);
    assert!(v.still.palette.is_none() && v.still.base.iter().zip(&v.still.raw).all(|(a, b)| f32::from(*a) == b.round_ties_even()));
}

#[test]
fn light_of_the_background_falls_on_what_lives() {
    let mut v = a_view(false);
    v.draw(None);
    // a window as bright as can be, painted by hand
    v.still.raw[..4 * 80 * 25].fill(255.0);
    // only finish and palettes are made anew: the painter lifts what stands out by itself
    let mut lit = |stand_out: f64, bloom: f64| {
        v.styled(&Styles { still: Style { bloom, ..Style::plain() }, stand_out, ..Styles::default() }, false).develop(None);
        shown(&v.live).iter().flatten().map(|&c| u64::from(c)).sum::<u64>()
    };
    let (near, less, none, dark) = (lit(0.0, 1.0), lit(0.8, 1.0), lit(0.96, 1.0), lit(0.0, 0.0));
    assert!(near > less && less > none && none == dark, "{near} {less} {none} {dark}");
}

#[test]
fn another_size_before_its_styles_shows_what_there_is() {
    let mut v = a_view(false);
    let small = v.draw(None).compose();
    let large = v.resize(100, 60).compose();
    assert_eq!((large.len(), &large[..80 * 4], &large[80 * 4..100 * 4]), (100 * 60 * 4, &small[..80 * 4], &[0, 0, 0, 255].repeat(20)[..]));
    assert_eq!(v.resize(40, 20).compose()[..40 * 4], small[..40 * 4]);
}

#[test]
fn no_size_is_too_small() {
    for (w, h) in [(0, 0), (0, 9), (9, 0), (1, 1), (2, 1), (1, 3), (5, 4)] {
        for (look, samples) in [("old", 1.0), ("old", 4.0), ("console", 1.0), ("cartoon", 4.0)] {
            for world in [World::new(), yard::world()] {
                let mut styling = start();
                for id in Renderer::ALL {
                    styling.of_mut(id).profile = Look::named(look).unwrap();
                }
                let mut set = Styles::of(&mut styling, ViewKind::Room);
                (set.still.samples, set.live.samples) = (samples, samples);
                let mut v = View::new(w, h);
                assert_eq!((v.at(0.0, 0.0), v.draw(None).draw_live(None, 0.0).at(0.0, 0.0)), (None, None));
                v.styled(&set, false).set_world(Arc::new(world), &Moment { hour: 21.0, ..Moment::default() }, &Show { inside: true, ..Show::default() });
                v.look(&Camera { eye: Some([1.2, 1.5, 2.6]), at: [-1.5, 1.2, -2.0], fov: 62.0, ..Camera::default() });
                v.draw(Some(walker(0.0))).draw_live(Some(walker(0.0)), 0.0).at(0.5, 0.5);
                assert_eq!(v.compose().len(), w * h * 4);
            }
        }
    }
}

#[test]
fn a_styling_gives_a_view_its_two_layers() {
    let mut styling = start();
    let room = Styles::of(&mut styling, ViewKind::Room);
    assert_eq!((room.still.draw, room.live.lines, room.stand_out, room.one_palette), (Drawing::Fine, 240.0, 0.5, true));
    styling.scope = crate::styles::PaletteScope::Renderer;
    assert!(!Styles::of(&mut styling, ViewKind::Above).one_palette);
    assert_eq!(styling.palettes.len(), 3);
}

#[test]
fn a_view_can_be_handed_to_a_thread() {
    fn goes<T: Send + Sync>() {}
    goes::<View>();
    goes::<Layer>();
    goes::<Work>();
    goes::<Styling>();
}
