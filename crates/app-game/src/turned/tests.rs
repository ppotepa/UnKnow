use super::*;

fn game() -> Game {
    crate::session(&crate::parse_options(&["--seed".to_string(), "1".to_string()]), false)
}
/// Somewhere with nothing in the way for some tiles.
fn open(g: &mut Game) {
    let world = g.sim.world();
    let n = world.map.size();
    let free = |x: i32, y: i32| (-4..=4).all(|dx| (-4..=4).all(|dy| world.map.walkable(world::Pos::new(x + dx, y + dy))));
    let at = (6..n - 6).flat_map(|y| (6..n - 6).map(move |x| (x, y))).find(|&(x, y)| free(x, y)).expect("open ground");
    g.teleport(sim::Floor::Out, at.0 * 256 + 128, at.1 * 256 + 128);
}
/// So far the player gets with this key held for some frames.
fn walked(g: &mut Game, key: Key) -> (i32, i32) {
    open(g);
    let from = (g.x, g.y);
    g.key(key, true);
    for _ in 0..40 {
        g.step();
    }
    g.key(key, false);
    (g.x - from.0, g.y - from.1)
}

#[test]
fn the_walk_goes_by_the_picture() {
    let mut g = game();
    let far = -walked(&mut g, Key::WalkUp).1;
    assert!(far > 100, "{far}");
    for (turn, up) in [(90.0, (-1, 0)), (180.0, (0, 1)), (270.0, (1, 0))] {
        g.turned.turn = turn;
        assert_eq!(walked(&mut g, Key::WalkUp), (up.0 * far, up.1 * far), "at {turn}");
        assert_eq!(walked(&mut g, Key::WalkRight), (-up.1 * far, up.0 * far), "at {turn}");
    }
    g.turned.turn = 45.0;
    let (x, y) = walked(&mut g, Key::WalkUp);
    // a step is whole units on each axis: 6 and 6 of the 8 that go north
    assert!(x == y && x < 0 && ((x * x + y * y) - far * far).abs() < far * far / 6, "{x} {y}, {far} to the north");
}

#[test]
fn alt_and_the_mouse_turn_the_view_and_del_sets_it_back() {
    let mut g = game();
    let to = |x: i32| Mouse { x, y: 200, over: true, ..Mouse::default() };
    g.mouse(to(100));
    assert_eq!(g.turned.turn, 0.0, "without Alt the mouse only points");
    g.key(Key::Turn, true);
    g.mouse(to(200));
    assert_eq!(g.turned.turn, 0.0, "nothing jumps to where the mouse is");
    g.mouse(to(260));
    let turn = g.turned.turn;
    assert!(turn > 1.0 && turn < 180.0, "{turn}");
    g.mouse(to(200));
    assert!(g.turned.turn.abs() < 1e-9 || (g.turned.turn - 360.0).abs() < 1e-9);
    g.mouse(to(260));
    g.key(Key::Turn, false);
    g.mouse(to(400));
    assert_eq!(g.turned.turn, turn, "it stays when Alt is let go");
    let before = g.hash();
    g.key(Key::Delete, true);
    assert_eq!(g.turned.turn, 0.0);
    assert_eq!(g.hash(), before, "the side it is seen from is no part of the game");
}

#[test]
fn del_in_a_line_that_is_typed_does_not_touch_the_view() {
    let mut g = game();
    g.turned.turn = 45.0;
    g.say.on = true;
    g.open_line();
    assert!(g.typing(), "the line is open");
    g.key(Key::Delete, true);
    assert_eq!(g.turned.turn, 45.0);
}

#[test]
fn a_step_there_and_back_is_the_same_way() {
    for turn in [0.0, 30.0, 90.0, 211.0] {
        let t = Turned { turn, ..Turned::default() };
        let (right, down) = t.in_picture(t.on_map((1, 0)));
        assert!((right - 256.0).abs() < 1.0 && down.abs() < 1.0, "at {turn}: {right} {down}");
    }
    assert_eq!(Turned::default().on_map((1, -1)), (181, -181));
}
