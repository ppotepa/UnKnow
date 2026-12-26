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
fn a_palette_for_the_near_is_made_of_what_is_no_skin() {
    use crate::mesh::Stuff;
    let who = walker(0.0);
    let shades = |kind: Stuff| -> Vec<[u8; 3]> {
        let of = who.mats.iter().filter(|m| m.kind == kind);
        of.flat_map(|m| [0.25, 0.45, 0.62, 0.85].map(|l| crate::paint::ramp(m, l, 1.0).map(crate::layer::byte))).collect()
    };
    let (skin, coat) = (shades(Stuff::Skin), shades(Stuff::Cloth));
    assert!(!skin.is_empty() && !coat.is_empty());
    let holds = |seen: &crate::palette::Seen, c: &[u8; 3]| seen.pictures.iter().any(|p| p.as_chunks::<4>().0.iter().any(|q| q[..3] == c[..]));
    // seen from afar the skin is among the samples, and the palette makes its tones of the plain colour
    let plain = seen::seen_by(&[], Some(&who), false);
    assert!(!plain.lit && plain.skins.len() == 1);
    assert!(skin.iter().chain(&coat).all(|c| holds(&plain, c)));
    // seen from near it is given in nine lights, which the palette keeps for skin alone: no sample is left of it, or
    // colours would be made that nothing may use
    let lit = seen::seen_by(&[], Some(&who), true);
    assert!(lit.lit && lit.skins.len() == 9, "{:?}", lit.skins);
    assert!(coat.iter().all(|c| holds(&lit, c)));
    assert!(skin.iter().all(|c| !holds(&lit, c)));
    // and nobody to be seen leaves it as it was, whatever is asked
    assert!(!seen::seen_by(&[], None, true).lit);
}

#[test]
fn nothing_of_a_close_look_changes_what_stands_still() {
    // somebody in the yard in the afternoon, seen from two and a half metres
    let shot = |close: Close, few: Option<usize>| {
        let mut v = View::new(80, 50);
        v.styled(&Styles { stand_out: 0.5, ..Styles::default() }, false);
        v.set_world(Arc::new(yard::world()), &Moment { hour: 15.0, ..Moment::default() }, &Show::default());
        v.look(&Camera { eye: Some([2.6, 1.4, 4.4]), at: [2.0, 0.9, 2.0], fov: 50.0, ..Camera::default() });
        (v.sight.close, v.few) = (close, few);
        let mut k = crate::Kit::new();
        yard::walker(&mut k);
        let mut w = World::new();
        w.take(&k.mesh, &crate::Take { at: [2.0, 0.0, 2.0], thing: 5, ..crate::Take::default() });
        let w = Arc::new(w);
        v.draw(Some(w.clone())).draw_live(Some(w), 0.0);
        v
    };
    let other = |a: &View, b: &View| a.live.out.as_chunks::<4>().0.iter().zip(b.live.out.as_chunks::<4>().0).filter(|(x, y)| x != y).count();
    let fore = Some(Fore { strength: 0.35, keep: 0.85, side: 0.7, up: 0.5 });
    let plain = shot(Close::default(), None);
    for (name, close) in [("wrap", Close { wrap: 0.45, ..Close::default() }), ("fore", Close { fore, ..Close::default() }), ("blend", Close { blend: true, ..Close::default() })] {
        let near = shot(close, None);
        assert!(plain.still.raw == near.still.raw && plain.still.out == near.still.out, "{name}: the still picture is another one");
        assert!(other(&plain, &near) > 50, "{name}: who moves is drawn as from afar");
    }
    // where people are lit as a crowd, little is asked of them unless all is wanted
    let (crowd, whole) = (shot(Close::default(), Some(3)), shot(Close { whole: true, ..Close::default() }, Some(3)));
    assert!(crowd.still.out == whole.still.out && other(&crowd, &whole) > 0);
    // a picture handed on keeps how its people are to be drawn
    let near = Close { wrap: 0.45, blend: true, whole: true, fore, skins: true };
    assert_eq!(shot(near, None).hand().sight.close, near);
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

/// Several who walk, far enough apart that no box round one of them holds another.
fn walkers(places: &[[f64; 2]], quiet: bool) -> Arc<World> {
    let mut k = crate::Kit::new();
    yard::walker(&mut k);
    let mut w = World::new();
    for (n, &[x, z]) in places.iter().enumerate() {
        w.take(&k.mesh, &crate::Take { at: [x, 0.0, z], thing: n as i32, quiet, ..crate::Take::default() });
    }
    Arc::new(w)
}

/// A pane as large as `size` over one cutting of the yard by night, `cut` of its points laid from its first one on.
fn a_pane(threads: usize, size: [usize; 2], cut: [usize; 2], few: Option<usize>) -> View {
    let lens = crate::lens::Lens::of(&Camera { pitch: 45.0, span: 1.0, ..Camera::default() }, 1.0, 1.0, 1.0);
    let lens = crate::lens::Lens::new(lens.r, [0.0; 3], 20.0, 0.0, 0.0, 400.0, true);
    let styles = Styles { stand_out: 0.5, ..Styles::default() };
    let w = crate::layer::Window { first: [-80, -60], cols: size[0], rows: size[1], point: 2, fine: 2, lens };
    let mut still = a_view(false);
    still.draw_window(&crate::layer::Window { cols: cut[0], rows: cut[1], ..w.clone() }, size, &styles.still);
    let (cutting, _) = still.cut_out([0, 0, cut[0] - 1, cut[1] - 1]);
    let sight = Sight { world: Arc::default(), ..still.sight.clone() };
    let mut v = View::new(0, 0);
    (v.wind, v.few) = (0.5, few);
    v.threads(threads).pane(&w, size, &styles).shine(sight, None).lay([-80, -60], &Arc::new(cutting));
    v
}

/// The whole screen of a pane, from a place that lies between its points.
fn screen(v: &View) -> Vec<u8> {
    let (w, h) = (v.live.cols * 2 - 8, v.live.rows * 2 - 8);
    let mut out = vec![0; w * h * 4];
    v.compose_part([3, 5], [w, h], &mut out);
    out
}

const APART: [[f64; 2]; 4] = [[-2.5, -1.0], [-0.4, 1.1], [1.4, 0.2], [3.2, -1.4]];

#[test]
fn a_pane_is_composed_alike_by_any_number_of_threads() {
    let _share = crate::crew::sharing_from(2);
    for few in [None, Some(3)] {
        let [one, twelve] = [1, 12].map(|n| {
            let mut v = a_pane(n, [160, 120], [160, 120], few);
            let got = [0.3, 0.9].map(|clock| screen(v.draw_live(Some(walkers(&APART, false)), clock)));
            let lamps: Vec<(usize, Vec<usize>, Vec<f32>)> = v.sight.lamps.iter().enumerate().map(|(n, l)| (n, l.who.clone(), l.live.iter().flat_map(|m| m.key.iter().copied()).collect())).collect();
            assert!(lamps.iter().any(|l| !l.1.is_empty()), "no lamp shows anybody");
            (got, lamps)
        });
        assert!(one.0 == twelve.0 && one.1 == twelve.1, "few {few:?}");
    }
}

#[test]
fn bodies_are_drawn_with_few_lamps_and_with_all() {
    let _share = crate::crew::sharing_from(2);
    for few in [None, Some(3)] {
        let mut v = a_pane(4, [160, 120], [160, 120], few);
        let empty = screen(&v);
        v.draw_live(Some(walkers(&APART, false)), 0.0);
        assert!(!covered(&v.live).is_empty() || v.live.out.chunks(4).any(|p| p[3] != 0), "few {few:?}");
        assert_ne!(screen(&v), empty, "few {few:?}");
    }
}

#[test]
fn a_pane_that_a_cutting_does_not_fill_keeps_nothing_of_the_moment_before() {
    let _share = crate::crew::sharing_from(2);
    let mut once = a_pane(2, [160, 120], [96, 80], Some(3));
    let mut twice = a_pane(2, [160, 120], [96, 80], Some(3));
    twice.draw_live(Some(walkers(&APART, false)), 0.2);
    let there = [[-1.0, 0.0], [1.0, 0.5], [2.0, -0.5]];
    once.draw_live(Some(walkers(&there, false)), 0.4);
    twice.draw_live(Some(walkers(&there, false)), 0.4);
    assert!(screen(&once) == screen(&twice));
    assert!(once.nearest(once.live.w - 1, once.live.h - 1).is_none() && once.nearest(8, 8).is_some());
}

#[test]
fn flames_and_door_leaves_have_no_map_of_the_sun() {
    let mut v = a_view(false);
    v.draw(None).draw_live(Some(walkers(&APART, true)), 0.0);
    assert!(!v.sight.own_used);
    v.draw_live(Some(walkers(&APART, false)), 0.1);
    assert!(v.sight.own_used);
}

/// The window that the pane tests show: 160 by 120 points from this one on.
fn a_window() -> (crate::layer::Window, Styles) {
    let lens = crate::lens::Lens::of(&Camera { pitch: 45.0, span: 1.0, ..Camera::default() }, 1.0, 1.0, 1.0);
    let lens = crate::lens::Lens::new(lens.r, [0.0; 3], 20.0, 0.0, 0.0, 400.0, true);
    (crate::layer::Window { first: [-80, -60], cols: 160, rows: 120, point: 2, fine: 2, lens }, Styles { stand_out: 0.5, ..Styles::default() })
}

#[test]
fn a_pane_over_its_cuttings_shows_what_the_whole_draw_shows() {
    let _share = crate::crew::sharing_from(2);
    let (w, styles) = a_window();
    let mut whole = a_view(false);
    whole.threads(3).draw_window(&w, [160, 120], &styles.still);
    let mut v = View::new(0, 0);
    v.threads(3).pane(&w, [160, 120], &styles);
    // in two cuttings side by side
    for [x0, x1] in [[0, 79], [80, 159]] {
        let (cutting, _) = whole.cut_out([x0, 0, x1, 119]);
        v.lay([w.first[0] + x0 as i64, w.first[1]], &Arc::new(cutting));
    }
    // the pane is moved by whole fours; what the whole has not is black
    for [dx, dy] in [[0, 0], [8, 4], [-12, 8], [4, -16]] {
        v.aim([w.first[0] + dx, w.first[1] + dy]);
        let (from, size) = ([3, 5], [301, 219]);
        let mut got = vec![0; size[0] * size[1] * 4];
        v.compose_part(from, size, &mut got);
        let base = whole.still.base.as_chunks::<4>().0;
        for (i, got) in got.as_chunks::<4>().0.iter().enumerate() {
            let x = ((from[0] + i % size[0]) / 2) as i64 + dx;
            let y = ((from[1] + i / size[0]) / 2) as i64 + dy;
            let want = if (0..160).contains(&x) && (0..120).contains(&y) {
                let [r, g, b, a] = base[(y * 160 + x) as usize];
                if a == 0 { [0, 0, 0, 255] } else { [r, g, b, 255] }
            } else {
                [0, 0, 0, 255]
            };
            assert_eq!(*got, want, "moved by {dx}, {dy}: point {x}, {y}");
        }
    }
}

#[test]
fn a_pane_moved_while_people_walk_is_alike_on_one_and_on_twelve_threads() {
    let _share = crate::crew::sharing_from(2);
    for few in [None, Some(3)] {
        let moves: [[i64; 2]; 5] = [[0, 0], [8, 0], [-4, 8], [12, -4], [0, 0]];
        let [one, twelve] = [1, 12].map(|n| {
            let mut v = a_pane(n, [160, 120], [160, 120], few);
            let draws = moves.iter().enumerate().map(|(i, [dx, dy])| {
                let there = APART.map(|[x, z]| [x + 0.1 * i as f64, z]);
                v.aim([-80 + dx, -60 + dy]).draw_live(Some(walkers(&there, false)), 0.1 * i as f64);
                screen(&v)
            });
            draws.collect::<Vec<_>>()
        });
        assert!(one == twelve, "few {few:?}");
        // and as a pane that was never anywhere else
        let mut fresh = a_pane(2, [160, 120], [160, 120], few);
        let there = APART.map(|[x, z]| [x + 0.4, z]);
        fresh.draw_live(Some(walkers(&there, false)), 0.4);
        assert!(screen(&fresh) == one[4], "walked, few {few:?}");
    }
}

fn words(bytes: &[u8]) -> Vec<u32> {
    bytes.as_chunks::<4>().0.iter().map(|c| u32::from_be_bytes([0, c[0], c[1], c[2]])).collect()
}

/// Rows `stride` apart hold `want`, `w` to a row, and what lies between them is as it was.
fn rows_hold(got: &[u32], want: &[u32], w: usize, stride: usize) {
    for (got, want) in got.chunks(stride).zip(want.chunks(w)) {
        assert_eq!(&got[..w], want);
        assert!(got[w..].iter().all(|&p| p == 7));
    }
}

#[test]
fn words_are_the_bytes_converted() {
    let _share = crate::crew::sharing_from(2);
    for threads in [1, 12] {
        let mut pane = a_pane(threads, [160, 120], [96, 80], None);
        pane.draw_live(Some(walkers(&APART, false)), 0.3);
        // past the right and the lower border too
        let (from, [w, h]) = ([3, 5], [330, 250]);
        let mut bytes = vec![0; w * h * 4];
        pane.compose_part(from, [w, h], &mut bytes);
        let mut got = vec![7; (w + 9) * h];
        pane.compose_part_words(from, [w, h], &mut got, w + 9);
        rows_hold(&got, &words(&bytes), w, w + 9);
        let mut view = a_view(true);
        view.threads(threads).draw(None).draw_live(Some(walker(-0.4)), 0.0);
        // a screen larger than the layers, and one as large
        for [w, h] in [[80, 50], [100, 60]] {
            view.resize(w, h);
            let mut got = vec![7; (w + 9) * h];
            view.compose_words(&mut got, w + 9);
            rows_hold(&got, &words(&view.compose()), w, w + 9);
        }
    }
}

/// The places of all leaves of a pane, looked for one by one.
fn all_leaves(l: &Layer) -> Vec<u32> {
    let inner = |i: usize| (2..l.cols - 2).contains(&(i % l.cols)) && (2..l.rows - 2).contains(&(i / l.cols));
    (0..l.cols * l.rows).filter(|&i| inner(i) && l.leafy[i] != 0).map(|i| i as u32).collect()
}

/// A cutting of the window of the pane tests in which every `every`th point shows leaves.
fn leafy_cutting(area: [usize; 4], every: usize) -> Arc<Cutting> {
    let (w, styles) = a_window();
    let mut whole = a_view(false);
    whole.draw_window(&w, [160, 120], &styles.still);
    let (mut cutting, _) = whole.cut_out(area);
    // the numbers from 2 * 128 * 128 on are those of leaves
    cutting.slope.iter_mut().step_by(every).for_each(|s| *s = 32_768);
    Arc::new(cutting)
}

#[test]
fn the_leaves_after_a_lay_are_those_of_a_full_search() {
    let (w, styles) = a_window();
    let mut v = View::new(0, 0);
    v.pane(&w, [160, 120], &styles);
    v.leaves_shown();
    // within the pane, over its borders, and in the place of one that lay there
    for (area, at, every) in [([0, 0, 79, 59], [0, 0], 3), ([0, 0, 63, 47], [50, 40], 5), ([0, 0, 63, 47], [-20, 100], 2), ([0, 0, 79, 59], [120, -10], 7), ([0, 0, 63, 47], [50, 40], 11)] {
        v.lay([w.first[0] + at[0], w.first[1] + at[1]], &leafy_cutting(area, every));
        let got = v.still.leaves.clone().unwrap();
        assert!(!got.is_empty() && got == all_leaves(&v.still), "laid at {at:?}");
    }
}

#[test]
fn a_shifted_pane_holds_what_a_pane_drawn_afresh_holds() {
    let _share = crate::crew::sharing_from(2);
    let (w, styles) = a_window();
    let cutting = leafy_cutting([0, 0, 159, 119], 3);
    for threads in [1, 12] {
        let pane = |first: [i64; 2]| {
            let mut v = View::new(0, 0);
            v.threads(threads).pane(&crate::layer::Window { first, ..w.clone() }, [160, 120], &styles).lay(w.first, &cutting);
            v.leaves_shown();
            v
        };
        let mut walked = pane(w.first);
        for [dx, dy] in [[8, 0], [0, -4], [-12, 8], [4, 4]] {
            let first = [w.first[0] + dx, w.first[1] + dy];
            walked.aim(first);
            walked.leaves_shown();
            let fresh = pane(first);
            let [a, b] = [&walked.still, &fresh.still];
            assert!(a.key == b.key && a.ids == b.ids && a.raw == b.raw, "{dx}, {dy}");
            assert!(a.base == b.base && a.out == b.out && a.leafy == b.leafy && a.leaves == b.leaves, "{dx}, {dy}");
        }
    }
}
