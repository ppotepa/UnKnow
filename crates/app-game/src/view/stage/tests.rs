//! The stage: what is kept of it from frame to frame, and who is marked in it.

use super::*;
use world::terrain::Edit;

fn town() -> Game {
    let mut g = noon();
    g.sim.advance(6 * 3600);
    g
}

/// The same at noon, when many are out of doors.
fn noon() -> Game {
    let mut g = crate::session(&crate::parse_options(&["--seed".to_string(), "1".to_string()]), false);
    g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
    g
}

/// Draws frames, as the loop does, until the picture of the world has stayed the same for a second.
fn rest(g: &mut Game) -> Vec<u32> {
    crate::view::settle(g);
    let mut frame = platform::Frame::new(960, 540);
    let from = Instant::now();
    let (mut last, mut since) = (Vec::new(), Instant::now());
    while since.elapsed() < Duration::from_secs(1) && from.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(5));
        crate::view::frame(&mut frame, g);
        let now = g.stage.as_ref().unwrap().picture().rgb;
        if now != last {
            (last, since) = (now.to_vec(), Instant::now());
        }
    }
    last
}

/// The mature tree nearest to the player with a place to stand beside it, and that place; the player is put there.
fn by_a_tree(g: &mut Game) -> world::Pos {
    let here = g.player_tile();
    let terrain = g.life.living().expect("a living town").terrain.clone();
    let size = terrain.map().size();
    let mut tiles: Vec<world::Pos> = (0..size * size).map(|i| world::Pos::new(i % size, i / size)).collect();
    tiles.sort_by_key(|p| (p.x - here.x).abs() + (p.y - here.y).abs());
    let beside = |p: world::Pos| [(0, 1), (-1, 0), (1, 0), (0, -1)].map(|(x, y)| world::Pos::new(p.x + x, p.y + y));
    let (tree, place) = tiles
        .into_iter()
        .filter(|&p| terrain.clone().apply(Edit::Fell(p), 0).is_ok())
        .find_map(|p| beside(p).into_iter().find(|&q| g.standable(q)).map(|q| (p, q)))
        .expect("a tree to fell");
    g.stand_on(place);
    tree
}

/// Fells a tree and tells the simulation.
fn fell(g: &mut Game, tree: world::Pos) {
    let mut terrain = g.life.living().expect("a living town").terrain.clone();
    terrain.apply(Edit::Fell(tree), 0).expect("a mature tree");
    g.sim.set_terrain(&terrain);
}

#[test]
fn a_felled_tree_keeps_the_stage_and_shows_as_a_new_stage_would() {
    let mut g = town();
    let tree = by_a_tree(&mut g);
    let before = rest(&mut g);
    let stage: *const Stage = &**g.stage.as_ref().unwrap();
    let map = mark_of(&g.sim.world().map);
    fell(&mut g, tree);
    assert_ne!(map, mark_of(&g.sim.world().map));
    let mut frame = platform::Frame::new(960, 540);
    crate::view::frame(&mut frame, &mut g);
    assert!(!crate::view::waiting(&g), "a felled tree brings no dark");
    assert!(std::ptr::eq(stage, &**g.stage.as_ref().unwrap()), "the stage is the same one");
    let kept = rest(&mut g);
    assert!(before != kept, "the felling is seen");
    g.stage = None;
    let fresh = rest(&mut g);
    // what lies under the leaves opened over the player is drawn in a window of its own: at the edge of a leaf a point
    // or two may fall to the other side, there and nowhere else
    let wide = g.stage.as_ref().unwrap().picture().wide;
    let by_player = |i: usize| (i % wide).abs_diff(wide / 2).max((i / wide).abs_diff(kept.len() / wide / 2)) < 64;
    let differ: Vec<usize> = (0..kept.len()).filter(|&i| kept[i] != fresh[i]).collect();
    assert!(differ.len() <= 4 && differ.iter().all(|&i| by_player(i)), "points differ from a new stage, in rows of {wide}: {differ:?}");
}

#[test]
fn a_change_of_size_brings_no_dark() {
    let mut g = town();
    let mut frame = platform::Frame::new(960, 540);
    crate::view::frame(&mut frame, &mut g);
    assert!(crate::view::waiting(&g), "the first picture is made in the dark");
    crate::view::settle(&mut g);
    g.zoom_by(1);
    crate::view::frame(&mut frame, &mut g);
    assert!(!crate::view::waiting(&g), "a zoom step keeps the picture and the world going");
}

/// The first tile the player can stand on that `wanted` takes.
fn place(g: &Game, wanted: impl Fn(world::Pos) -> bool) -> world::Pos {
    let n = g.sim.world().map.size();
    (1..n - 1).flat_map(|y| (1..n - 1).map(move |x| world::Pos::new(x, y))).find(|&p| g.standable(p) && wanted(p)).expect("such a place")
}

/// How many points of the picture the marks change where the player stands.
fn changed_by_marks(g: &mut Game) -> usize {
    let with = rest(g);
    let mut stage = g.stage.take().unwrap();
    assert_eq!(stage.marked[0], g.player.0);
    stage.setting.mark(&[]);
    stage.paint(g);
    let differ = with.iter().zip(stage.picture().rgb).filter(|(a, b)| a != b).count();
    g.stage = Some(stage);
    differ
}

#[test]
fn the_player_shows_behind_a_house_and_in_the_open_as_they_are() {
    let mut g = town();
    // the tile north of a house, at the middle of its wall
    let walls: Vec<world::Pos> = g.sim.world().built.iter().map(|b| g.sim.world().place(b.place)).map(|p| world::Pos::new(p.corner.x + p.width / 2, p.corner.y - 1)).collect();
    let behind = place(&g, |p| walls.contains(&p));
    g.stand_on(behind);
    let differ = changed_by_marks(&mut g);
    assert!(differ > 200, "{differ} points of the shape behind a house");
    assert!(crate::view::project::hidden(&g, g.player) && crate::view::project::shows(&g, g.player));
    // wide open ground; no tuft at the feet, whose leaves open too
    let tuft = |g: &Game, p: world::Pos| g.sim.world().map.get(p) == world::Tile::Tuft;
    let free = |x: i32, y: i32, p: world::Pos| g.standable(p) && !(x.abs() <= 1 && y.abs() <= 2 && tuft(&g, p));
    let open = place(&g, |p| (-2..=4).all(|y| (-2..=2).all(|x| free(x, y, world::Pos::new(p.x + x, p.y + y)))));
    g.stand_on(open);
    assert_eq!(changed_by_marks(&mut g), 0, "nothing hides the player at {open:?}");
}

#[test]
fn a_picture_asked_for_whole_has_the_leaves_over_the_player_open() {
    let mut g = town();
    let tree = |g: &Game, x: i32, y: i32| g.sim.world().map.get(world::Pos::new(x, y)) == world::Tile::Tree;
    let under = place(&g, |p| tree(&g, p.x, p.y + 1));
    g.stand_on(under);
    crate::view::settle(&mut g);
    let whole = g.stage.as_ref().unwrap().picture().rgb.to_vec();
    let later = rest(&mut g);
    assert_eq!(whole.iter().zip(&later).filter(|(a, b)| a != b).count(), 0, "points came later at {under:?}");
    let differ = changed_by_marks(&mut g);
    assert!(differ > 400, "{differ} points of the opened leaves at {under:?}");
}

#[test]
fn the_player_then_who_they_talk_with_then_the_nearest_who_speak_are_marked() {
    use crate::bubbles::{Mark, SpeechBubble};
    let mut g = noon();
    g.hearing.speech.bubbles.clear();
    g.hearing.talks.clear();
    assert_eq!(marked(&g), [g.player.0]);
    let mut out: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|&p| g.with_player(p)).collect();
    assert!(out.len() >= 7, "{} people in the street", out.len());
    let last = out.pop().unwrap();
    let bubble = |g: &Game, who: PersonId, until: u64| SpeechBubble { id: town::organic::SpeechId(1000 + u64::from(who.0)), who, mark: Mark::Talking, whisper: false, until: g.age + until };
    // each of them twice, and one whose words are gone
    for &who in out.iter().chain(&out) {
        let b = bubble(&g, who, 100);
        g.hearing.speech.bubbles.push(b);
    }
    let gone = bubble(&g, last, 0);
    g.hearing.speech.bubbles.push(gone);
    let near = |g: &Game, p: PersonId| (i64::from(g.feet(p).0 - g.x).pow(2) + i64::from(g.feet(p).1 - g.y).pow(2), p.0);
    out.sort_by_key(|&p| near(&g, p));
    let first = |g: &Game, own: &[PersonId]| -> Vec<u32> { std::iter::once(g.player).chain(own.iter().copied()).take(MARKED).map(|p| p.0).collect() };
    assert_eq!(marked(&g), first(&g, &out));
    g.hearing.speech.bubbles.reverse();
    assert_eq!(marked(&g), first(&g, &out), "the order they spoke in does not matter");
    g.begin_menu_talk(out[5]);
    assert_eq!(marked(&g)[..2], [g.player.0, out[5].0], "the one of the talk comes before those who are nearer");
    assert_eq!(marked(&g).len(), MARKED);
}

/// The people as they are now. Asked again they are in their next pose, so pictures are compared with the same ones.
fn people(g: &mut Game) -> std::sync::Arc<solid::World> {
    let mut stage = g.stage.take().unwrap();
    let all = stage.folk.solids(g, &stage.setting, (20, 20));
    g.stage = Some(stage);
    all
}

/// Tells a stage of the world until the doors stand still, which open a step at each telling, and draws it to its end.
fn steady(stage: &mut Stage, g: &Game) {
    for _ in 0..24 {
        stage.tell(g);
    }
    stage.finish();
}

/// The same with the stage of the game.
fn steady_now(g: &mut Game) {
    let mut stage = Stage::of(g);
    steady(&mut stage, g);
    g.stage = Some(stage);
}

/// Presses the keys of the looks one by one: each change is seen, and shows as a stage made anew would.
fn tried_on(mut g: Game) {
    use platform::Key::{Dev5, Dev6, Dev7, Dev8};
    let show = |stage: &mut Stage, all: &std::sync::Arc<solid::World>| stage.setting.draw_words(Some(all.clone()), 1.0).to_vec();
    g.dev = true;
    steady_now(&mut g);
    let mut all = people(&mut g);
    // the people alone, five times; then with another background, other points and another build
    for (n, key) in [Dev5, Dev5, Dev5, Dev5, Dev5, Dev6, Dev5, Dev8, Dev5, Dev7].into_iter().enumerate() {
        let before = show(g.stage.as_mut().unwrap(), &all);
        g.key(key, true);
        steady_now(&mut g);
        if key == Dev7 {
            all = people(&mut g);
        }
        let kept = show(g.stage.as_mut().unwrap(), &all);
        // the first look of the people is the one the game has already
        if n < 5 {
            assert_eq!(kept == before, n == 0, "whether key {n}, {key:?}, is seen");
        }
        let mut fresh = Stage::new(&g);
        steady(&mut fresh, &g);
        let fresh = show(&mut fresh, &all);
        let differ = kept.iter().zip(&fresh).filter(|(a, b)| a != b).count();
        assert_eq!(differ, 0, "key {n}, {key:?}: points that differ from a new stage");
    }
}

#[test]
fn looks_tried_on_in_the_street_show_as_a_new_stage_would() {
    tried_on(noon());
}

#[test]
fn looks_tried_on_in_a_room_show_as_a_new_stage_would() {
    let mut g = noon();
    let b = g.sim.world().built[0].clone();
    let (x, y) = b.door.middle();
    let spot = spot_on(Floor::In { place: b.place, level: 0 }, x, y);
    (g.floor, g.x, g.y) = (Floor::In { place: b.place, level: 0 }, spot.x, spot.y);
    tried_on(g);
}
