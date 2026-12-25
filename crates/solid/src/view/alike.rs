//! The same picture however it is made: by any number of threads, on another thread while people walk in the last one, and
//! with maps kept from before.
use super::tests::{a_view, walker};
use super::*;
use crate::looks::{start, Look};
use crate::yard;
use std::sync::mpsc;

/// What a view holds, bit for bit, with the name of each buffer.
fn all(v: &View) -> Vec<(String, Vec<u32>)> {
    let floats = |a: &[f32]| a.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let whole = |a: &[i32]| a.iter().map(|&x| x as u32).collect::<Vec<_>>();
    let bytes = |a: &[u8]| a.iter().map(|&x| u32::from(x)).collect::<Vec<_>>();
    let mut out = vec![("frame".to_string(), bytes(&v.compose()))];
    for (name, l) in [("still", &v.still), ("live", &v.live)] {
        let boxes = [&l.boxes, &l.touched, &l.bodies].map(|b| b.concat().iter().map(|&x| x as u32).collect::<Vec<_>>()).concat();
        // a mask is good inside the boxes touched only
        let mask = l.touched.iter().flat_map(|b| (b[1]..=b[3]).flat_map(|y| bytes(&l.mask[y * l.cols + b[0]..=y * l.cols + b[2]]))).collect();
        let colours = l.palette.as_ref().map_or(Vec::new(), |p| p.colours.iter().flatten().map(|&c| u32::from(c)).collect());
        out.extend([("key", floats(&l.key)), ("key0", floats(&l.key0)), ("z", floats(&l.z)), ("zn", floats(&l.zn)), ("raw", floats(&l.raw)), ("col", floats(&l.col))].map(|(n, b)| (format!("{name} {n}"), b)));
        out.extend([("ids", whole(&l.ids)), ("ids0", whole(&l.ids0)), ("part", whole(&l.part))].map(|(n, b)| (format!("{name} {n}"), b)));
        out.extend([("base", bytes(&l.base)), ("out", bytes(&l.out)), ("mask", mask), ("boxes", boxes), ("palette", colours)].map(|(n, b)| (format!("{name} {n}"), b)));
    }
    let s = &v.sight;
    // the map of those who move is good only while there are any
    let own = s.movers.as_ref().map(|_| ("own", &s.own));
    let maps = [("sun", &s.sun_map), ("sky", &s.sky_map), ("near", &s.near_map)].into_iter().chain(own).map(|(n, m)| (n.to_string(), m));
    let lamps = s.lamps.iter().enumerate().flat_map(|(n, l)| l.maps.iter().chain(&l.live).map(move |m| (format!("lamp {n}"), m)));
    out.extend(maps.chain(lamps).map(|(n, m)| (format!("map {n}"), floats(&m.key))));
    out
}
fn same(a: &[(String, Vec<u32>)], b: &[(String, Vec<u32>)], say: &str) {
    assert_eq!(a.len(), b.len(), "{say}");
    for ((name, a), (_, b)) in a.iter().zip(b) {
        let off = a.iter().zip(b).filter(|(a, b)| a != b).count();
        assert!(a.len() == b.len() && off == 0, "{say}: {name}, {off} of {} differ", a.len());
    }
}

fn eye(inside: bool) -> Camera {
    if inside {
        Camera { eye: Some([1.2, 1.5, 2.6]), at: [-1.5, 1.2, -2.0], fov: 62.0, ..Camera::default() }
    } else {
        Camera { at: [0.5, 0.6, 0.0], yaw: 25.0, span: 9.0, ..Camera::default() }
    }
}
fn styled(look: Option<&str>, kind: ViewKind) -> Styles {
    let mut styling = start();
    if let Some(look) = look.and_then(Look::named) {
        for id in Renderer::ALL {
            let one = styling.of_mut(id);
            (one.profile, one.from) = (look, None);
        }
    }
    Styles::of(&mut styling, kind)
}

#[test]
fn any_number_of_threads_draws_the_same() {
    let _share = crate::crew::sharing_from(2);
    let world = Arc::new(yard::world());
    for (kind, look, rows) in [(ViewKind::Above, None, 1000), (ViewKind::Room, None, 17), (ViewKind::Above, Some("comic"), 1000), (ViewKind::Room, Some("plain"), 23), (ViewKind::Room, Some("facets"), 1000)] {
        let inside = kind == ViewKind::Room;
        let mut first: Vec<Vec<(String, Vec<u32>)>> = Vec::new();
        for n in [1, 2, 5, 12] {
            let mut v = View::new(97, 61);
            v.threads(n).styled(&styled(look, kind), false);
            v.set_world(Arc::clone(&world), &Moment { hour: 19.6, ..Moment::default() }, &Show { inside, hide: vec!["roof".into()], ..Show::default() });
            v.look(&eye(inside)).parts(rows, Some(walker(0.0))).for_each(drop);
            v.wind = 0.7;
            let mut got = vec![all(&v)];
            for (x, clock) in [(-0.4, 0.3), (0.2, 0.9)] {
                got.push(all(v.draw_live(Some(walker(x)), clock)));
            }
            got.push(all(v.draw_live(None, 1.4)));
            if first.is_empty() {
                first = got;
                continue;
            }
            for (step, (a, b)) in first.iter().zip(&got).enumerate() {
                same(a, b, &format!("{} {look:?}, {n} threads, step {step}", kind.name()));
            }
        }
    }
}

#[test]
fn the_next_picture_is_made_on_a_thread_while_people_walk_in_the_last() {
    let _share = crate::crew::sharing_from(2);
    let (mut shown, mut next) = (a_view(true), a_view(true));
    shown.threads(2).draw(None);
    let turned = Camera { yaw: 70.0, ..eye(false) };
    let world = Arc::clone(&shown.sight.world);
    // the two views share the world and nothing else
    next.set_world(Arc::clone(&world), &Moment { hour: 21.0, ..Moment::default() }, &Show { inside: true, ..Show::default() });
    let (give, take) = mpsc::channel();
    let worker = std::thread::spawn({
        let turned = turned.clone();
        move || {
            let _share = crate::crew::sharing_from(2);
            next.threads(3).look(&turned);
            let mut work = next.start(5, None);
            while next.advance(&mut work).is_some() {}
            give.send(next).is_ok()
        }
    });
    let mut frames = 0;
    let mut next = loop {
        shown.draw_live(Some(walker(-0.4 + 0.05 * f64::from(frames))), f64::from(frames) * 0.1);
        frames += 1;
        if let Ok(next) = take.try_recv() {
            break next;
        }
    };
    assert!(worker.join().unwrap() && frames > 0);
    // the last picture is as it was, the next one as if it had been made here
    let mut last = a_view(true);
    same(&all(last.draw(None)), &all(shown.draw_live(None, 0.0)), "the last picture");
    std::mem::swap(&mut shown, &mut next);
    let mut here = a_view(true);
    here.look(&turned).parts(5, None).for_each(drop);
    here.draw_live(Some(walker(0.3)), 0.2);
    same(&all(&here), &all(shown.draw_live(Some(walker(0.3)), 0.2)), "the next picture");
}

#[test]
fn maps_kept_from_before_are_the_maps_made_anew() {
    static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let world = Arc::new(yard::world());
    let mut kept = a_view(true);
    kept.watch = Some(|_| {
        MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    });
    let shows = [Show::default(), Show { most: 1, ..Show::default() }, Show { hide: vec!["roof".into()], inside: true, ..Show::default() }, Show { inside: true, ..Show::default() }];
    for (n, hour) in [21.0, 21.0, 22.0, 12.0, 19.0, 21.0].into_iter().enumerate() {
        for show in &shows {
            let moment = Moment { hour, ..Moment::default() };
            // now and then the world is another one, though it looks the same
            let world = if n == 4 { Arc::new((*world).clone()) } else { Arc::clone(&world) };
            kept.set_world(Arc::clone(&world), &moment, show).draw(None);
            let mut fresh = a_view(true);
            fresh.set_world(world, &moment, show).draw(None);
            same(&all(&fresh), &all(&kept), &format!("{hour} o'clock, {show:?}"));
        }
    }
    let before = MADE.load(std::sync::atomic::Ordering::Relaxed);
    kept.set_world(Arc::clone(&kept.sight.world), &Moment { hour: 21.0, ..Moment::default() }, &shows[3]);
    assert_eq!(MADE.load(std::sync::atomic::Ordering::Relaxed), before);
}
