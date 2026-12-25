//! What is said to a `Setting` while it runs ends in the picture that a new `Setting`, told the same before its first
//! picture, draws: the same bytes. Most tests take no colours from the scene: after what does not change the map a running
//! `Setting` keeps its palette, and a new one makes its own of what it was told. A change of the map is compared with the
//! game's own palette too.
use setting::{Floor, Lies, Lying, Moment, Part, Season, Setting, Spot};
use solid::{Styling, Val, Weather};
use std::time::Duration;
use world::{PlaceKind, Pos, Tile, World};

mod common;

const STYLE: &str = include_str!("../../app-game/src/world-style.json");
const SIZE: [usize; 2] = [640, 480];

fn setting(world: &World, size: [usize; 2]) -> Setting {
    let style = STYLE.replace("\"use\":\"scene\"", "\"use\":\"none\"");
    assert_ne!(style, STYLE, "the style file names its palette otherwise");
    styled(world, size, &style)
}
fn styled(world: &World, size: [usize; 2], style: &str) -> Setting {
    let mut s = Setting::new(world, Styling::read(&Val::parse(style).expect("the style file")).expect("a styling"));
    s.size(size[0], size[1], 4);
    s
}
fn spot(p: Pos) -> Spot {
    Spot { floor: Floor::Out, x: p.x * 256 + 128, y: p.y * 256 + 128 }
}
/// The picture once the pieces and the light of what moves are drawn.
fn picture(s: &mut Setting, eye: Spot) -> Vec<u8> {
    let moment = Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
    let done = s.wait_until_ready(eye, &moment, 120_000);
    assert!(done >= 1.0, "the picture is not whole after two minutes: {done}");
    for _ in 0..200 {
        s.work(12.0);
        std::thread::sleep(Duration::from_millis(5));
    }
    s.draw(None, 1.0).to_vec()
}
fn differ(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len());
    a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a != b).count()
}
/// A running `Setting` that is told something against a new one that was told it at once.
fn same(world: &World, eye: Spot, tell: impl Fn(&mut Setting)) -> [Vec<u8>; 2] {
    let mut running = setting(world, SIZE);
    let before = picture(&mut running, eye);
    tell(&mut running);
    let after = picture(&mut running, eye);
    let mut new = setting(world, SIZE);
    tell(&mut new);
    let fresh = picture(&mut new, eye);
    assert_eq!(differ(&after, &fresh), 0, "points that differ from the new one");
    [before, after]
}
/// A tile that can be walked on with a wood round it.
fn wood(world: &World) -> Pos {
    let n = world.map.size();
    let trees = |p: Pos| (-5..=5).flat_map(|y| (-7..=7).map(move |x| (x, y))).filter(|(x, y)| world.map.get(Pos::new(p.x + x, p.y + y)) == Tile::Tree).count();
    (8..n - 8).flat_map(|y| (8..n - 8).map(move |x| Pos::new(x, y))).filter(|p| world.map.walkable(*p)).min_by_key(|p| trees(*p).abs_diff(70)).expect("a wood")
}
/// Open ground beside a tile.
fn beside(world: &World, p: Pos) -> Pos {
    [(2, 1), (-2, 1), (1, 2), (-1, -2), (3, 0), (0, 3), (-3, 0), (0, -3)].into_iter().map(|(x, y)| Pos::new(p.x + x, p.y + y)).find(|q| world.map.walkable(*q) && world.map.get(*q) != Tile::Door).expect("open ground beside")
}
fn barrel(at: Pos) -> Lying {
    Lying { id: 1, kind: world::things::Kind::Barrel, count: 1, lies: Lies::Tile(at) }
}

#[test]
fn a_changed_map_is_the_map() {
    let old = common::town(1);
    let here = old.places[0].entry;
    let mut new = old.clone();
    new.map.set(beside(&old, here), Tile::Rock);
    let mut running = setting(&old, SIZE);
    let before = picture(&mut running, spot(here));
    assert!(running.change(&new), "the houses are the same");
    let after = picture(&mut running, spot(here));
    let fresh = picture(&mut setting(&new, SIZE), spot(here));
    assert!(differ(&before, &after) > 0, "the rock shows");
    assert_eq!(differ(&after, &fresh), 0, "points that differ from the new one");
}

#[test]
fn a_changed_map_is_the_map_in_the_colours_of_the_scene() {
    assert!(STYLE.contains("\"use\":\"scene\""), "the game takes its colours from the scene");
    let old = common::town(1);
    let here = old.places[0].entry;
    let mut new = old.clone();
    new.map.set(beside(&old, here), Tile::Rock);
    let mut running = styled(&old, SIZE, STYLE);
    let before = picture(&mut running, spot(here));
    assert!(running.change(&new), "the houses are the same");
    let after = picture(&mut running, spot(here));
    let fresh = picture(&mut styled(&new, SIZE, STYLE), spot(here));
    assert!(differ(&before, &after) > 0, "the rock shows");
    assert_eq!(differ(&after, &fresh), 0, "points that differ from the new one");
}

#[test]
fn the_make_of_the_trees_can_be_set_while_running() {
    let world = common::town(1);
    let [before, after] = same(&world, spot(wood(&world)), |s| s.detail(1.0));
    assert!(differ(&before, &after) > 0, "the full trees show");
}

#[test]
fn a_front_door_opened_while_running_is_open() {
    let world = common::town(1);
    let home = world.places.iter().find(|p| p.kind == PlaceKind::Home).expect("a home");
    let (place, eye) = (home.id, spot(home.entry));
    let [before, after] = same(&world, eye, |s| {
        let opening = (0..64).find(|o| s.door_of(place, *o).is_some()).expect("a front door");
        s.part(Part::Door { place, level: 0, opening }, 1.0, false);
    });
    assert!(differ(&before, &after) > 0, "the open door shows");
}

#[test]
fn more_changes_than_are_remembered_end_in_the_last_one() {
    let world = common::town(1);
    let here = world.places[0].entry;
    let places = [beside(&world, here), Pos::new(here.x, here.y)];
    let [before, after] = same(&world, spot(here), |s| {
        // far more than the changes that are kept, with no piece drawn between them
        for n in 0..101 {
            s.lay(&[barrel(places[n % 2])]);
        }
    });
    assert!(differ(&before, &after) > 0, "the barrel shows");
}

#[test]
fn another_size_while_running_is_the_picture_of_that_size() {
    let world = common::town(1);
    let eye = spot(world.places[0].entry);
    let other = [800, 600];
    let mut running = setting(&world, SIZE);
    picture(&mut running, eye);
    running.size(other[0], other[1], 4);
    let after = picture(&mut running, eye);
    let fresh = picture(&mut setting(&world, other), eye);
    assert_eq!(differ(&after, &fresh), 0, "points that differ from the new one");
}

#[test]
fn a_notice_board_put_up_while_running_stands_there() {
    let world = common::town(1);
    let here = world.places[0].entry;
    let at = beside(&world, here);
    let [before, after] = same(&world, spot(here), |s| s.board(Some(at)));
    assert!(differ(&before, &after) > 0, "the board shows");
}

#[test]
fn every_house_has_one_front_door_with_a_picture() {
    let world = common::town(1);
    let s = setting(&world, SIZE);
    for b in &world.built {
        let mut doors: Vec<_> = (0..64).filter_map(|o| s.door_of(b.place, o)).collect();
        assert_eq!(doors.len(), 1, "{:?}", b.place);
        let points = setting::Door::SIZE[0] * setting::Door::SIZE[1];
        let picture = doors[0].picture(0.5);
        assert_eq!(picture.len(), points * 4);
        assert!(picture.chunks(4).any(|p| p[3] > 0), "nothing is seen");
        assert_eq!(picture[3], 0, "the corner is clear");
    }
}
