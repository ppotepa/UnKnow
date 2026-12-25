use super::*;

fn setting() -> (world::World, Setting) {
    let g = crate::game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
    let world = g.sim.world().clone();
    let style = solid::Val::parse(include_str!("../../world-style.json")).expect("the style file");
    let setting = Setting::new(&world, solid::Styling::read(&style).expect("a styling"));
    (world, setting)
}

/// The front door of every building.
fn doors(world: &world::World) -> Vec<(PlaceId, usize)> {
    world.built.iter().filter_map(|b| Some((b.place, crate::view::stage::outer_door(b)?))).collect()
}

/// The dark of a passage through `door`, `ms` after it began, in a picture of `w` by `h`.
fn dark(setting: &Setting, door: (PlaceId, usize), ms: u64, (w, h): (usize, usize)) -> Vec<u32> {
    let mut way = Doorway::default();
    way.near(setting, Some(door));
    let mut rgb = vec![0u32; w * h];
    forget();
    way.paint(&mut rgb, w, setting, Some(Passage::Door { place: door.0, into: true }), Duration::from_millis(ms));
    rgb
}

#[test]
fn a_shut_door_and_an_open_one_differ_and_the_step_alone_says_which() {
    let (world, setting) = setting();
    let door = doors(&world)[0];
    let size = (640, 480);
    let (shut, open) = (dark(&setting, door, 0, size), dark(&setting, door, 250, size));
    assert!(shut != open, "the leaf comes open");
    assert!(shut.iter().any(|&p| p != NIGHT));
    assert!(dark(&setting, door, 400, size) == open && dark(&setting, door, 20, size) == shut);
    assert!(dark(&setting, door, 0, size) == shut, "the same twice");
}

#[test]
fn the_same_step_is_not_painted_twice() {
    let (world, setting) = setting();
    let door = doors(&world)[0];
    let mut way = Doorway::default();
    way.near(&setting, Some(door));
    let mut rgb = vec![0u32; 640 * 480];
    let through = Some(Passage::Door { place: door.0, into: false });
    forget();
    way.paint(&mut rgb, 640, &setting, through, Duration::ZERO);
    rgb[1] = 1;
    way.paint(&mut rgb, 640, &setting, through, Duration::from_millis(20));
    assert_eq!(rgb[1], 1, "left as it is");
    way.paint(&mut rgb, 640, &setting, through, Duration::from_millis(40));
    assert_eq!(rgb[1], NIGHT, "the next step is drawn");
}

#[test]
fn stairs_and_the_first_picture_are_black() {
    let (world, setting) = setting();
    let door = doors(&world)[0];
    let mut way = Doorway::default();
    way.near(&setting, Some(door));
    for through in [None, Some(Passage::Stairs { place: door.0, up: true })] {
        let mut rgb = vec![0u32; 640 * 480];
        forget();
        way.paint(&mut rgb, 640, &setting, through, Duration::from_millis(100));
        assert!(rgb.iter().all(|&p| p == NIGHT), "{through:?}");
    }
}

#[test]
fn two_houses_with_different_doors_give_different_pictures() {
    let (world, setting) = setting();
    let doors = doors(&world);
    let first = dark(&setting, doors[0], 0, (640, 480));
    assert!(doors[1..].iter().any(|&d| dark(&setting, d, 0, (640, 480)) != first));
}

#[test]
fn a_low_window_shows_the_door_at_half_size() {
    let (world, setting) = setting();
    let door = doors(&world)[0];
    let lit = |(w, h): (usize, usize)| {
        let rgb = dark(&setting, door, 0, (w, h));
        let rows: Vec<usize> = (0..h).filter(|&y| rgb[y * w..(y + 1) * w].iter().any(|&p| p != NIGHT)).collect();
        rows.last().unwrap() - rows[0] + 1
    };
    let (low, high) = (lit((400, 300)), lit((640, 480)));
    assert!(low <= 200 && high > 200, "{low} {high}");
    // narrower and lower than the picture itself
    dark(&setting, door, 0, (100, 90));
}
