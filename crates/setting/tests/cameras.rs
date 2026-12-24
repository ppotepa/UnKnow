//! The set cameras: every room has them, every place where one may stand belongs to one, and none looks from inside a
//! thing or through a wall.
mod common;

use common::{meets, town, triangle, Block, SEEDS};
use setting::plan::Town;
use setting::{Floor, Lies, Lying, Moment, Part, Pick, Season, Setting, Spot};
use solid::math::{add, sub};
use solid::Lens;
use world::built::Cell;

/// Whether the straight way from a to b goes through a triangle.
fn through(t: &[solid::V3; 3], a: solid::V3, b: solid::V3) -> bool {
    use solid::math::{cross, dot};
    let (e, f, d) = (sub(t[1], t[0]), sub(t[2], t[0]), sub(b, a));
    let h = cross(d, f);
    let det = dot(e, h);
    if det.abs() < 1e-12 {
        return false;
    }
    let s = sub(a, t[0]);
    let u = dot(s, h) / det;
    let q = cross(s, e);
    let v = dot(d, q) / det;
    let w = dot(f, q) / det;
    u >= 0.0 && v >= 0.0 && u + v <= 1.0 && w > 0.0 && w < 1.0
}

fn house_floor(town: &Town, place: kernel::PlaceId, level: i8) -> f64 {
    town.metres(Spot { floor: Floor::In { place, level }, x: 0, y: 0 })[1]
}
/// Whether the box from a to b touches the box of a thing.
fn crosses(a: solid::V3, b: solid::V3, l: &solid::Lump) -> bool {
    (0..3).all(|n| a[n].min(b[n]) <= l.hi[n] && a[n].max(b[n]) >= l.lo[n])
}

#[test]
fn every_room_has_cameras_that_stand_free_in_it_and_every_free_cell_has_one() {
    let (mut rooms, mut cameras, mut cells, mut least, mut most) = (0, 0, 0, usize::MAX, 0);
    let (mut walkers, mut seen) = (0_usize, 0_usize);
    let mut faults = Vec::new();
    for seed in SEEDS {
        let world = town(seed);
        let town = Town::of(&world);
        let mut setting = Setting::new(&world, solid::looks::start());
        for b in &world.built {
            for level in &b.levels {
                let name = format!("seed {seed} place {} level {}", b.place.0, level.nr);
                let all = setting.cameras(b.place, level.nr);
                let w = setting.level_world(b.place, level.nr).unwrap();
                rooms += level.rooms.len();
                cameras += all.len();
                for (n, room) in level.rooms.iter().enumerate() {
                    let own: Vec<_> = all.iter().filter(|s| s.room == n).collect();
                    least = least.min(own.len());
                    most = most.max(own.len());
                    if own.is_empty() {
                        faults.push(format!("{name}: room {n} has no camera"));
                    }
                    for y in room.cells.y0..room.cells.y1 {
                        for x in room.cells.x0..room.cells.x1 {
                            cells += 1;
                            if own.iter().filter(|s| s.zone.holds(x, y)).count() != 1 {
                                faults.push(format!("{name}: cell ({x}, {y}) of room {n} is not in one zone"));
                            }
                        }
                    }
                }
                let lattice = level.lattice(town.tile_cm);
                for s in &all {
                    let eye = s.camera.eye.unwrap();
                    // who stands in the zone: is their chest in the picture, and does nothing stand before it
                    let lens = Lens::of(&s.camera, 640.0, 400.0, 1.0);
                    for (x, y) in (s.zone.y0..s.zone.y1).flat_map(|y| (s.zone.x0..s.zone.x1).map(move |x| (x, y))) {
                        if !lattice.free(Cell::new(x, y)) {
                            continue;
                        }
                        walkers += 1;
                        let [mx, mz] = town.span(world::built::Rect::new(x, y, x + 1, y + 1).in_units()).mid();
                        let chest = [mx, house_floor(&town, b.place, level.nr) + 1.35, mz];
                        let on = lens.see(chest).is_some_and(|q| q[0] > 0.0 && q[0] < 640.0 && q[1] > 0.0 && q[1] < 400.0);
                        let shut = || w.lumps.iter().any(|l| crosses(eye, chest, l) && (l.t0..l.t1).any(|t| through(&triangle(&w.v, &w.i, t), eye, chest)));
                        if on && !shut() {
                            seen += 1;
                        }
                    }
                    let within = town.span(level.rooms[s.room].cells.in_units());
                    if !within.holds(eye[0], eye[2]) {
                        faults.push(format!("{name}: a camera of room {} stands outside it", s.room));
                    }
                    let round = Block { lo: add(eye, [-0.06; 3]), hi: add(eye, [0.06; 3]) };
                    let [x, z] = town.span(s.zone.in_units()).mid();
                    let head = [x, eye[1] - 0.05, z];
                    for l in &w.lumps {
                        let who = setting.named(b.place, level.nr, l.thing);
                        for t in l.t0..l.t1 {
                            let p = triangle(&w.v, &w.i, t);
                            if meets(&p, &round) {
                                faults.push(format!("{name}: the camera of room {} at {eye:.2?} is in {who:?}", s.room));
                                break;
                            }
                            // what is no fixture is a wall
                            if who.is_none() && through(&p, eye, head) {
                                faults.push(format!("{name}: a wall between the camera of room {} at {eye:.2?} and its zone", s.room));
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{rooms} rooms, {cameras} cameras ({least} to {most} a room, {:.2} on average), {cells} cells, {} faults", cameras as f64 / rooms as f64, faults.len());
    println!("{seen} of {walkers} places are seen from their camera");
    assert!(seen * 100 >= walkers * 90, "too few walkers are seen: {seen} of {walkers}");
    faults.iter().take(40).for_each(|f| println!("{f}"));
    assert!(faults.is_empty());
}

/// Draws until the picture is ready.
fn finish(setting: &mut Setting) {
    for _ in 0..10_000 {
        if setting.work(50.0) >= 1.0 {
            return;
        }
    }
    panic!("the picture is never ready");
}

#[test]
fn a_spot_that_is_picked_is_seen_where_it_was_picked() {
    let world = town(SEEDS[1]);
    let mut setting = Setting::new(&world, solid::looks::start());
    setting.size(200, 125, 1);
    let moment = Moment { hour: 14.0, weather: solid::Weather::Clear, season: Season::Summer, day: 3 };
    let (mut floors, mut fixtures, mut doors) = (0, 0, 0);
    for b in world.built.iter().take(6) {
        for level in &b.levels {
            let c = level.rooms[0].cells;
            let (x, y) = Cell::new((c.x0 + c.x1) / 2, (c.y0 + c.y1) / 2).middle();
            let floor = Floor::In { place: b.place, level: level.nr };
            setting.watch(Spot { floor, x, y }, &moment);
            finish(&mut setting);
            assert_eq!(setting.draw(None, 1.0).len(), 200 * 125 * 4);
            for py in (2..125).step_by(9) {
                for px in (2..200).step_by(9) {
                    let (px, py) = (f64::from(px) + 0.5, f64::from(py) + 0.5);
                    let pick = setting.pick(px, py);
                    match &pick {
                        Some(Pick::Floor(spot)) => {
                            floors += 1;
                            let q = setting.see(*spot, 0).unwrap();
                            assert!((q[0] - px).hypot(q[1] - py) < 1.5, "{px} {py} came back as {q:?}");
                        }
                        Some(p) => {
                            if matches!(p, Pick::Fixture { .. }) {
                                fixtures += 1;
                            } else {
                                doors += 1;
                            }
                            let runs = setting.runs(p);
                            assert!(runs.iter().any(|(y, a, b)| *y == py as u32 && (*a..=*b).contains(&(px as u32))), "{p:?} has no run at {px} {py}");
                        }
                        None => {}
                    }
                }
            }
        }
    }
    println!("{floors} floors, {fixtures} fixtures, {doors} doors");
    assert!(floors > 100 && fixtures > 100 && doors > 5);
}

#[test]
fn pictures_are_kept_and_drawn_anew_only_when_they_must_be() {
    let world = town(SEEDS[0]);
    let b = world.built.iter().find(|b| b.levels.iter().any(|l| l.nr == 1)).unwrap();
    let mut setting = Setting::new(&world, solid::looks::start());
    setting.size(120, 80, 1);
    let at = |setting: &mut Setting, level: i8, hour: f64| {
        let (x, y) = b.level(level).unwrap().stations[0].stand.middle();
        let spot = Spot { floor: Floor::In { place: b.place, level }, x, y };
        (setting.watch(spot, &Moment { hour, weather: solid::Weather::Clear, season: Season::Summer, day: 1 }), spot)
    };
    let (change, spot) = at(&mut setting, 0, 12.0);
    assert!(change.cut && change.passage.is_none() && setting.ready() < 1.0);
    // nothing is drawn yet, and it says so
    assert!(setting.draw(None, 0.0).iter().all(|b| *b == 0));
    finish(&mut setting);
    let first = setting.draw(None, 0.0).to_vec();
    assert!(first != vec![0; 120 * 80 * 4]);
    assert_eq!(first, setting.draw(None, 0.0));
    // a little later it is the same picture, an hour later another one, and the old one is shown until it is there
    assert!(!at(&mut setting, 0, 12.2).0.cut && setting.ready() == 1.0);
    at(&mut setting, 0, 13.0);
    assert!(setting.ready() < 1.0);
    assert_eq!(first, setting.draw(None, 0.0));
    finish(&mut setting);
    assert!(first != setting.draw(None, 0.0));
    // the picture ahead is ready when the watcher comes
    let up = b.level(1).unwrap().rooms[0].cells;
    let (x, y) = Cell::new((up.x0 + up.x1) / 2, (up.y0 + up.y1) / 2).middle();
    let above = Spot { floor: Floor::In { place: b.place, level: 1 }, x, y };
    let moment = Moment { hour: 13.1, weather: solid::Weather::Clear, season: Season::Summer, day: 1 };
    setting.prepare(above, &moment);
    for _ in 0..2000 {
        setting.work(20.0);
    }
    let change = setting.watch(above, &moment);
    assert_eq!((change.cut, change.passage), (true, Some(setting::Passage::Stairs { place: b.place, up: true })));
    assert_eq!(setting.ready(), 1.0);
    // a door that opens moves in the picture and needs no new one
    setting.watch(spot, &moment);
    assert_eq!(setting.ready(), 1.0);
    let level = b.level(0).unwrap();
    for opening in 0..level.openings.len() {
        setting.part(Part::Door { place: b.place, level: 0, opening }, 1.0, false);
    }
    assert_eq!(setting.ready(), 1.0);
    // a thing on the floor does
    let thing = Lying { id: 7, kind: world::things::Kind::Basket, count: 1, lies: Lies::Floor(spot) };
    setting.lay(&[thing]);
    assert!(setting.ready() < 1.0);
    finish(&mut setting);
    setting.draw(None, 0.0);
    let seen = setting.see(spot, 5).unwrap();
    assert!(!setting.runs(&Pick::Thing(7)).is_empty(), "the basket at {seen:?} is not in the picture");
}
