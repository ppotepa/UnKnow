//! Nobody who matters is lost from sight: behind a house, under a tree and behind what stands in a room the shape of the
//! watcher is drawn, and in the open nothing is.
use setting::{Floor, Moment, Season, Setting, Spot};
use solid::{yard, Kit, Styling, Take, Val, Weather, World as Solids};
use std::sync::Arc;
use world::{Params, PlaceKind, Pos, Tile, World};

const STYLE: &str = include_str!("../../app-game/src/world-style.json");
const SIZE: [usize; 2] = [1152, 918];

fn setting(world: &World) -> Setting {
    let mut s = Setting::new(world, Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
    s.size(SIZE[0], SIZE[1], 4);
    s
}
fn noon() -> Moment {
    Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 }
}
fn spot(p: Pos) -> Spot {
    Spot { floor: Floor::Out, x: p.x * 256 + 128, y: p.y * 256 + 128 }
}
/// Somebody with this number at a spot.
fn person(s: &Setting, at: Spot, thing: i32) -> Arc<Solids> {
    let (mut k, mut w) = (Kit::new(), Solids::new());
    yard::walker(&mut k);
    w.take(&k.mesh, &Take { at: s.metres(at), thing, ..Take::default() });
    Arc::new(w)
}
/// How many points of the shape of the watcher are drawn when they are marked, how many points of their body are seen
/// without it, and about how many points the whole of them takes.
fn shown(s: &mut Setting, eye: Spot) -> [usize; 3] {
    s.mark(&[7]);
    let done = s.wait_until_ready(eye, &noon(), 120_000);
    assert!(done >= 1.0, "the picture at {eye:?} is not whole after two minutes: {done}");
    // what is under the leaves comes a little later
    for _ in 0..40 {
        s.work(12.0);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let folk = person(s, eye, 7);
    s.mark(&[]);
    let without = s.draw(Some(folk.clone()), 1.0).to_vec();
    let body: usize = s.runs(&setting::Pick::Person(7)).iter().map(|r| (r.2 + 1 - r.1) as usize).sum();
    s.mark(&[7]);
    let with = s.draw(Some(folk), 1.0).to_vec();
    let [Some(head), Some(foot)] = [170, 0].map(|up| s.see(eye, up)) else { return [0, body, 0] };
    let high = foot[1] - head[1];
    // the shape has one colour; what else differs round it is the window in a crown
    let mut colours = std::collections::HashMap::<&[u8], usize>::new();
    for (n, (a, b)) in without.chunks(4).zip(with.chunks(4)).enumerate() {
        let (x, y) = ((n % SIZE[0]) as f64, (n / SIZE[0]) as f64);
        if a != b && (x - foot[0]).abs() < high * 0.25 && y > head[1] - high * 0.1 && y < foot[1] + high * 0.1 {
            *colours.entry(b).or_default() += 1;
        }
    }
    [colours.into_values().max().unwrap_or(0), body, (high * high * 0.35) as usize]
}

#[test]
fn the_watcher_is_seen_behind_a_house_and_in_the_open_as_they_are() {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let mut s = setting(&world);
    let open = |p: Pos| world.map.walkable(p) && world.map.get(p) != Tile::Door;
    // the tile north of a house, at the middle of its wall
    let behind = world.places.iter().filter(|p| world.built.iter().any(|b| b.place == p.id)).map(|p| Pos::new(p.corner.x + p.width / 2, p.corner.y - 1)).find(|p| open(*p)).expect("a way behind a house");
    let [differ, body, all] = shown(&mut s, spot(behind));
    println!("behind a house: {differ} points drawn, {body} of the body seen, of about {all}");
    assert!(differ * 10 >= all * 3, "{differ} of {all}");
    // wide open ground
    let n = world.map.size();
    let free = |p: Pos| (-2..=4).all(|y| (-2..=2).all(|x| open(Pos::new(p.x + x, p.y + y))));
    let wide = (8..n - 8).flat_map(|y| (8..n - 8).map(move |x| Pos::new(x, y))).find(|p| free(*p)).expect("open ground");
    let [differ, body, all] = shown(&mut s, spot(wide));
    println!("in the open at {wide:?}: {differ} points drawn, {body} of the body seen, of about {all}");
    assert!(differ == 0 && body * 2 > all, "{differ} {body} {all}");
}

#[test]
fn the_watcher_is_seen_under_an_oak() {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let mut s = setting(&world);
    let n = world.map.size();
    let tree = |p: Pos| world.map.get(p) == Tile::Tree;
    // north of a lone tree: its crown hangs before whoever stands there
    let alone = |p: Pos| tree(Pos::new(p.x, p.y + 1)) && (-1..=1).all(|x| (-1..=0).all(|y| world.map.walkable(Pos::new(p.x + x, p.y + y))));
    let mut best = [0, 0, 1];
    for p in (8..n - 8).flat_map(|y| (8..n - 8).map(move |x| Pos::new(x, y))).filter(|p| alone(*p)).step_by(3).take(5) {
        let got = shown(&mut s, spot(p));
        println!("under a tree at {p:?}: {} points drawn, {} of the body seen, of about {}", got[0], got[1], got[2]);
        assert!((got[0] + got[1]) * 10 >= got[2] * 3, "{got:?}");
        if got[0] > best[0] {
            best = got;
        }
    }
    assert!(best[0] * 10 >= best[2] * 3, "no crown hid anybody: {best:?}");
}

#[test]
fn the_watcher_is_seen_behind_what_stands_in_a_room() {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let mut s = setting(&world);
    let tavern = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("a tavern").id;
    let b = world.built.iter().find(|b| b.place == tavern).expect("a building");
    let level = b.level(0).expect("a ground floor");
    let lattice = level.lattice(i32::from(world.params.tile_cm));
    let mut most = [0, 0, 1];
    for room in level.rooms.iter().filter(|r| r.cells.width() * r.cells.height() > 200) {
        let cells = (room.cells.y0..room.cells.y1).step_by(3).flat_map(|y| (room.cells.x0..room.cells.x1).step_by(3).map(move |x| world::built::Cell::new(x, y)));
        for c in cells.filter(|c| lattice.free(*c)) {
            let (x, y) = c.middle();
            let got = shown(&mut s, Spot { floor: Floor::In { place: tavern, level: 0 }, x, y });
            // the least of the body that is seen without the shape
            if got[2] > 0 && got[1] * most[2] < got[2] * most[1].max(1) && got[0] > 0 || most[0] == 0 {
                most = got;
            }
        }
    }
    println!("in the tavern: {} points drawn, {} of the body seen, of about {}", most[0], most[1], most[2]);
    assert!((most[0] + most[1]) * 10 >= most[2] * 3 && most[0] > 0, "{most:?}");
}

#[test]
fn a_post_before_the_watcher_hides_nobody() {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let mut s = setting(&world);
    let n = world.map.size();
    let free = |p: Pos| world.map.walkable(p) && world.map.get(p) != Tile::Door;
    // on the tile north of a post, with nothing else before them
    let clear = |p: Pos| free(p) && world.map.get(Pos::new(p.x, p.y + 1)) == Tile::Lamp && (2..=4).all(|y| (-1..=1).all(|x| free(Pos::new(p.x + x, p.y + y))));
    let behind = (8..n - 8).flat_map(|y| (8..n - 8).map(move |x| Pos::new(x, y))).find(|p| clear(*p)).expect("a post in the open");
    let [differ, body, all] = shown(&mut s, spot(behind));
    println!("behind a post at {behind:?}: {differ} points drawn, {body} of the body seen, of about {all}");
    assert!(differ == 0 && body * 3 > all, "{differ} {body} {all}");
}
