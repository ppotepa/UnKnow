//! Packets 2G6 and 2G7: the mouse on every element and the cycle of marks. What is hovered,
//! what a right click offers, that a click on a far thing walks up first, that Shift runs, the
//! marks of a thing from hidden to done, the prompt beside the figure, and (ignored, for the
//! eye) the pictures of every state.

use crate::view::project;
use world::built::UNIT;
use crate::game::{Game, Target};
use crate::hover::{self, Mark, Piece};
use crate::lent::Lent;
use pane::Role;
use crate::pointer::{Goal, Word, ENDED_FRAMES};
use crate::screen::Screen;
use world::{Pos, Tile};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

/// A new game of a seed at a frame size, six hours in, with the picture of its town borrowed.
fn game(seed: u64, (w, h): (i32, i32)) -> Lent {
    let mut g = crate::session(&crate::parse_options(&args(&["--seed", &seed.to_string()])), false);
    g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
    g.sim.advance(6 * 3600);
    Lent::new(g)
}

/// The tiles of a kind, nearest the player first.
fn tiles_of(g: &Game, kind: Tile) -> Vec<Pos> {
    let map = &g.sim.world().map;
    let here = g.player_tile();
    let mut out: Vec<Pos> = (0..map.size()).flat_map(|y| (0..map.size()).map(move |x| Pos::new(x, y))).filter(|&p| map.get(p) == kind).collect();
    out.sort_by_key(|p| (p.steps_to(here), p.y, p.x));
    out
}

/// Puts the player on a free tile `gap` steps from a thing, with a way to it, and steps once so
/// that the marks are followed. The thing's goal, or none when no such tile is found.
fn stand_away(g: &mut Game, thing: Pos, gap: u32) -> Option<Goal> {
    let goal = Goal::Thing(thing);
    for dy in -(gap as i32)..=gap as i32 {
        for dx in -(gap as i32)..=gap as i32 {
            let at = Pos::new(thing.x + dx, thing.y + dy);
            if at.steps_to(thing) != gap || !g.standable(at) {
                continue;
            }
            g.place_player(&format!("{},{}", at.x, at.y));
            if g.player_tile() != at || g.plan(goal).is_none() {
                continue;
            }
            g.step();
            crate::view::settle(g);
            if on_screen(g, thing).is_some() {
                return Some(goal);
            }
        }
    }
    None
}

/// A pixel of the frame that shows a thing of the street.
fn on_screen(g: &Game, p: Pos) -> Option<(i32, i32)> {
    g.pixel_of(Goal::Thing(p))
}

/// The hover card names a person as the focus card does: the same title, and its first letter a
/// capital, as the focus card's title has.
#[test]
fn the_hover_card_names_a_person_as_the_focus_card_does() {
    let g = game(1, (960, 540));
    let who = (0..g.player.0).map(kernel::PersonId).find(|p| g.sim.bodies()[p.index()].inside().is_none()).expect("somebody outdoors");
    let goal = Goal::Person(who);
    let label = hover::label(&g, goal).expect("a label");
    let title = crate::side::focus::title(&g, Target::Person(who));
    assert_eq!(label, title, "the hover names the person as the focus card's title does");
    let head = hover::capital(&label);
    assert!(head.chars().next().is_some_and(char::is_uppercase), "{head}");
    assert!(hover::look(&g, goal).starts_with(&head), "{}", hover::look(&g, goal));
}

/// Moves the clock on until some public door is shut, and gives that place.
fn shut_door(g: &mut Game) -> kernel::PlaceId {
    for _ in 0..12 {
        if let Some(id) = g.sim.world().places.iter().find(|p| p.indoor && g.shut_words(p.id).is_some()).map(|p| p.id) {
            return id;
        }
        g.sim.advance(3 * 3600);
    }
    panic!("no door is ever shut");
}

/// A pixel of the world with nothing to act on under it.
fn bare(g: &Game) -> (i32, i32) {
    let v = g.screen.world;
    (v.x..v.x + v.w).rev().step_by(8).flat_map(|x| (v.y..v.y + v.h - 24).rev().step_by(8).map(move |y| (x, y))).find(|&(x, y)| matches!(crate::view::project::pick(g, x, y), Some(Goal::Tile(_)))).expect("bare ground")
}

fn settle(g: &mut Game) {
    for _ in 0..600 {
        g.step();
        if g.pointer.route.is_none() {
            break;
        }
    }
    g.step();
}

fn toast(g: &Game) -> String {
    g.toast.as_ref().map(|t| t.0.clone()).unwrap_or_default()
}

#[test]
fn a_hover_gives_every_thing_in_view_a_card() {
    for seed in [1u64, 7] {
        let mut g = game(seed, (960, 540));
        // The street: a tree, a well and a stall are among the things, as are the people.
        for kind in [Tile::Well, Tile::Tree, Tile::Stall] {
            let at = tiles_of(&g, kind)[0];
            stand_away(&mut g, at, 3).unwrap_or_else(|| panic!("seed {seed}: no way to a {kind:?}"));
            let things = crate::qa_tests::things_in_view(&g);
            assert!(things.iter().any(|(goal, _)| matches!(goal, Goal::Thing(_))), "seed {seed}");
            for (goal, (x, y)) in things {
                g.word(Word::Move(x, y));
                assert_eq!(hover::hovered(&g), Some(goal), "seed {seed}: the pointer over {goal:?}");
                let label = hover::label(&g, goal).expect("a label");
                assert!(!label.is_empty(), "{goal:?}");
                // What the edge of the picture cuts may have its foot and its top out of it.
                let (v, t) = (g.screen.world, 2 * project::tile_px(&g));
                let whole = (v.x + t..v.x + v.w - t).contains(&x) && (v.y + t..v.y + v.h - t).contains(&y);
                assert!(!whole || matches!(goal, Goal::Door(_)) || project::box_of(&g, goal).is_some(), "seed {seed}: {goal:?} at {x},{y} has a box");
                assert!(!hover::about(&g, goal).is_empty(), "seed {seed}: {goal:?} has a line of its card");
                assert!(hover::look(&g, goal).starts_with(&hover::capital(&label)), "{goal:?}");
                assert!(hover::actionable(&g), "{goal:?}: the pointer is a hand");
            }
        }
        // Bare ground says nothing and the pointer stays an arrow.
        let (x, y) = bare(&g);
        g.word(Word::Move(x, y));
        assert_eq!(hover::hovered(&g), None);
        assert!(!hover::actionable(&g));
    }
}

#[test]
fn a_look_at_a_well_a_tree_and_a_stall_is_a_line_in_the_style_of_the_cards() {
    for seed in [1u64, 7] {
        let mut g = game(seed, (960, 540));
        let well = tiles_of(&g, Tile::Well)[0];
        assert_eq!(hover::look(&g, Goal::Thing(well)), "A well. The water is cold.");
        let tree = tiles_of(&g, Tile::Tree)[0];
        assert_eq!(hover::look(&g, Goal::Thing(tree)), "A tree. Its bark is rough.");
        let stall = tiles_of(&g, Tile::Stall)[0];
        let line = hover::look(&g, Goal::Thing(stall));
        assert!(line.starts_with("A stall. "), "{line}");
        assert_eq!(hover::piece(&g, stall), Some(Piece::Stall));
        // Right click: a look is listed, and it says the line on the spot.
        for at in [well, tree, stall] {
            stand_away(&mut g, at, 3).expect("a way");
            g.pointer.menu = None;
            let (x, y) = on_screen(&g, at).unwrap();
            g.word(Word::Move(x, y));
            g.word(Word::RClick);
            let menu = g.pointer.menu.clone().unwrap_or_else(|| panic!("seed {seed}: no menu on {at:?}"));
            let at_head = if menu.rows[0].0 == crate::pointer::Act::Chat { menu.rows[1] } else { menu.rows[0] };
            assert_eq!(at_head, (crate::pointer::Act::Look, true), "Look heads the menu, after Talk for a person");
        }
    }
}

#[test]
fn a_left_click_on_a_far_well_walks_up_first_then_looks() {
    for seed in [1u64, 7] {
        for kind in [Tile::Well, Tile::Tree] {
            let mut g = game(seed, (960, 540));
            let at = tiles_of(&g, kind)[0];
            let goal = stand_away(&mut g, at, 4).expect("a way");
            let (x, y) = on_screen(&g, at).unwrap();
            let start = g.player_tile();
            g.toast = None;
            g.word(Word::Click(x, y));
            assert!(g.pointer.route.is_some(), "the click began a walk");
            assert_eq!(toast(&g), "", "nothing is said before the player is there");
            settle(&mut g);
            assert_ne!(g.player_tile(), start);
            assert!(g.player_tile().steps_to(at) <= 1, "seed {seed}: the player walked up to the {kind:?} at {at:?}, not to {:?}: {:?}", g.player_tile(), g.pointer.ended);
            let want = if kind == Tile::Well { "A well. The water is cold." } else { "A tree. Its bark is rough." };
            assert_eq!(toast(&g), want, "seed {seed}");
            assert_eq!(g.pointer.ended.map(|e| (e.goal, e.ok)), Some((goal, true)));
        }
    }
}

#[test]
fn the_mark_of_a_thing_goes_through_its_cycle() {
    let mut g = game(1, (960, 540));
    let well = tiles_of(&g, Tile::Tree)[0];
    let goal = stand_away(&mut g, well, 3).expect("a way");
    { let b = bare(&g); g.word(Word::Move(b.0, b.1)); };
    g.step();
    assert_eq!(hover::mark_of(&g, goal), Mark::Hidden, "far and not pointed at");
    // Hovered.
    let (x, y) = on_screen(&g, well).unwrap();
    g.word(Word::Move(x, y));
        assert_eq!(hover::mark_of(&g, goal), Mark::Hovered);
    // Selected: the menu is open on it.
    g.word(Word::RClick);
    assert_eq!(hover::mark_of(&g, goal), Mark::Selected);
    // Executing: Look is chosen from afar, so the player walks up.
    let menu = g.pointer.menu.clone().unwrap();
    let (rect, top, _) = crate::pointer::menu_layout(&g, &menu);
    g.word(Word::Click(rect.0 + 24, rect.1 + top + 4));
    assert_eq!(hover::mark_of(&g, goal), Mark::Done, "a look is at once");
    // A walk is executing until the player is there.
    let mut g = game(1, (960, 540));
    let goal = stand_away(&mut g, well, 4).expect("a way");
    { let b = bare(&g); g.word(Word::Move(b.0, b.1)); };
    let (x, y) = on_screen(&g, well).unwrap();
    g.word(Word::Click(x, y));
    { let b = bare(&g); g.word(Word::Move(b.0, b.1)); };
    assert_eq!(hover::mark_of(&g, goal), Mark::Executing);
    settle(&mut g);
    // Done, for a moment; then, in reach, available.
    assert_eq!(hover::mark_of(&g, goal), Mark::Done);
    for _ in 0..ENDED_FRAMES + 1 {
        g.step();
    }
    assert_eq!(g.pointer.ended, None);
    assert_eq!(hover::mark_of(&g, goal), Mark::Available, "next to the well");
    // Failed: nothing to walk through to a well behind the water.
    g.pointer.ended = Some(crate::pointer::Ended { goal, ok: false, until: g.age + 10 });
    assert_eq!(hover::mark_of(&g, goal), Mark::Failed);
}

#[test]
fn an_available_mark_fades_in_and_a_done_mark_fades_out() {
    let mut g = game(1, (960, 540));
    let well = tiles_of(&g, Tile::Well)[0];
    stand_away(&mut g, well, 1).expect("a way");
    { let b = bare(&g); g.word(Word::Move(b.0, b.1)); };
    let shot = |g: &Game| {
        let mut frame = crate::screen::test_frame();
        present::palette::apply(&present::palette::PALETTES[0], &mut frame);
        crate::view::game(&mut present::canvas::Canvas::new(&mut frame), g);
        frame.pixels
    };
    // The pixels of the sign over the well, counted at each stage of its fade.
    let (x, y, w, _) = project::box_of(&g, Goal::Thing(well)).expect("the well is in the picture");
    let area = (x - 4, y - 34, w + 8, 30);
    let ink = |g: &Game| {
        let px = shot(g);
        let px = &px;
        let w = crate::screen::test_frame().w;
        (area.1..area.1 + area.3).flat_map(|y| (area.0..area.0 + area.2).map(move |x| px[(y as usize) * w + x as usize])).filter(|&p| p == present::palette::ACCENT).count()
    };
    g.pointer.reach = Some((Goal::Thing(well), g.age));
    let first = ink(&g);
    g.age += 20;
    let full = ink(&g);
    assert!(first < full, "the sign fades in: {first} then {full} accent pixels");
    // Done: a check that thins out as its time runs short.
    g.pointer.ended = Some(crate::pointer::Ended { goal: Goal::Thing(well), ok: true, until: g.age + ENDED_FRAMES });
    let young = ink(&g);
    g.pointer.ended = Some(crate::pointer::Ended { goal: Goal::Thing(well), ok: true, until: g.age + 1 });
    let old = ink(&g);
    assert!(old < young, "the sign fades out: {young} then {old}");
}

#[test]
fn a_menu_is_dimmed_where_a_row_cannot_be_done_and_a_key_or_a_second_click_closes_it() {
    let mut g = game(1, (960, 540));
    // A shut place: its door lists "Enter" dimmed, and choosing it says why.
    let id = shut_door(&mut g);
    let rows = g.menu_rows(Goal::Door(id));
    assert!(rows.iter().any(|(a, can)| matches!(a, crate::pointer::Act::Do(_)) && !can), "{rows:?}");
    assert_eq!(rows[0], (crate::pointer::Act::Look, true));
    // A key puts the menu away.
    crate::view::settle(&mut g);
    let things = crate::qa_tests::things_in_view(&g);
    let (goal, at) = things[0];
    g.word(Word::Move(at.0, at.1));
    g.word(Word::RClick);
    assert_eq!(g.pointer.menu.as_ref().map(|m| m.goal), Some(goal));
    g.key(platform::Key::Hints, true);
    g.key(platform::Key::Hints, false);
    assert!(g.pointer.menu.is_none());
    // A second right click does too.
    g.word(Word::RClick);
    assert!(g.pointer.menu.is_some());
    g.word(Word::RClick);
    assert!(g.pointer.menu.is_none());
    // A click away from the rows puts it away and acts on nothing.
    g.word(Word::RClick);
    g.word(Word::Click(2, 2));
    assert!(g.pointer.menu.is_none() && g.pointer.route.is_none());
}

#[test]
fn the_menu_and_the_marks_are_in_no_hash() {
    let mut a = game(1, (960, 540));
    let mut b = game(1, (960, 540));
    for g in [&mut a, &mut b] {
        crate::view::settle(g);
        let things = crate::qa_tests::things_in_view(g);
        let (_, at) = things[0];
        g.word(Word::Move(at.0, at.1));
    }
    assert_eq!(a.hash(), b.hash());
    a.word(Word::RClick);
    assert!(a.pointer.menu.is_some());
    a.pointer.ended = Some(crate::pointer::Ended { goal: Goal::Board, ok: true, until: 99 });
    a.pointer.reach = Some((Goal::Board, 1));
    assert_eq!(a.hash(), b.hash());
    a.pointer.menu = None;
    // A plain walk still hashes as before: with no act to go on to nothing is added.
    let well = tiles_of(&a, Tile::Well)[0];
    stand_away(&mut a, well, 4).unwrap();
    stand_away(&mut b, well, 4).unwrap();
    let (x, y) = on_screen(&a, well).unwrap();
    a.word(Word::Click(x, y));
    b.word(Word::Click(x, y));
    assert_eq!(a.hash(), b.hash());
}

#[test]
fn shift_runs_a_walk_begun_by_a_click() {
    let frames = |run: bool| {
        let mut g = game(1, (960, 540));
        let well = tiles_of(&g, Tile::Well)[0];
        stand_away(&mut g, well, 7).expect("a way");
        let (x, y) = on_screen(&g, well).expect("in view");
        g.set_running(run);
        g.word(Word::Click(x, y));
        let mut n = 0;
        while g.pointer.route.is_some() && n < 900 {
            g.step();
            n += 1;
        }
        assert!(g.player_tile().steps_to(well) <= 1);
        n
    };
    let (walk, run) = (frames(false), frames(true));
    assert!(run * 3 < walk * 2, "running took {run} frames, walking {walk}");
}

#[test]
fn a_person_offers_a_look_and_a_chat_and_a_click_on_them_walks_up_then_opens_the_line() {
    let mut g = game(1, (960, 540));
    let who = (0..g.player.0).map(kernel::PersonId).find(|&p| g.with_player(p) && g.tile_of(p).steps_to(g.player_tile()) > 4).expect("someone away");
    let rows = g.menu_rows(Goal::Person(who));
    assert_eq!(rows[0].0, crate::pointer::Act::Chat, "Talk is first");
    assert_eq!(rows[1].0, crate::pointer::Act::Look);
    assert!(g.typed_talk(), "organic speech by default");
    assert!(rows.iter().any(|r| r.0 == crate::pointer::Act::Chat));
    g.go_then(Goal::Person(who), Some(crate::pointer::Act::Chat));
    for _ in 0..900 {
        if g.pointer.route.is_none() {
            break;
        }
        g.step();
    }
    g.step();
    assert!(g.say.line && g.say.to == Some(who), "the typed line is open, to them: line {} to {:?} route left {} ended {:?} toast {:?}", g.say.line, g.say.to, g.pointer.route.is_some(), g.pointer.ended.as_ref().map(|e| e.ok), g.toast);
}

#[test]
fn the_prompt_stands_beside_the_figure_and_never_over_the_players_head_or_a_bubble() {
    // The rule, on boxes.
    let r = pane::Rect::new(0, 0, 576, 300);
    let at = (200, 100, 32, 64);
    let player = (160, 90, 32, 64);
    let bubble = (232, 80, 120, 30);
    let b = crate::hints::prompt_place(r, at, 80, 30, &[player, bubble]);
    for a in [player, bubble, at] {
        assert!(b.x + b.w <= a.0 || a.0 + a.2 <= b.x || b.y + b.h <= a.1 || a.1 + a.3 <= b.y, "{b:?} over {a:?}");
    }
    assert!(b.x >= 0 && b.y >= 0 && b.x + b.w <= 576 && b.y + b.h <= 300);
    // In the game: every person in reach, at both sizes, with the bubbles of the frame.
    for (size, seed) in [((960, 540), 1u64), ((640, 480), 1), ((960, 540), 7)] {
        let mut g = game(seed, size);
        let mut tried = 0;
        for i in 0..g.player.0 {
            let who = kernel::PersonId(i);
            if g.sim.bodies()[who.index()].inside().is_some() {
                continue;
            }
            let (fx, fy) = g.feet(who);
            g.teleport(sim::Floor::Out, fx + UNIT * 3 / 4, fy);
            if g.target() != Some(Target::Person(who)) {
                continue;
            }
            g.step();
            crate::view::settle(&mut g);
            let mut frame = platform::Frame::new(size.0 as usize, size.1 as usize);
            let bubbles = crate::bubbles::rects(&present::canvas::Canvas::new(&mut frame), &g);
            let v = crate::winter_view::strip_area(&g);
            let region = pane::Rect::new(v.x, v.y, v.w, (v.h - crate::hints::strip_height(&g)).max(0));
            let (at, avoid) = crate::hints::prompt_keep_clear(&g, &bubbles).expect("in the ring");
            let font = pane::Font::proportional();
            let (pw, ph) = (font.measure_as("Talk", Role::Body) + 40, 20);
            let b = crate::hints::prompt_place(region, at, pw, ph, &avoid);
            for a in avoid.iter().chain([&at]) {
                assert!(b.x + b.w <= a.0 || a.0 + a.2 <= b.x || b.y + b.h <= a.1 || a.1 + a.3 <= b.y, "{size:?}: the prompt {b:?} is over {a:?}");
            }
            tried += 1;
        }
        assert!(tried >= 1, "{size:?}: nobody could be put in the ring");
    }
}

/// Writes pictures of each state to the folder in `MOUSE_PICS` (BMP), to look at. Ignored: run it
/// by hand with `cargo test -p app-game mouse_pictures -- --ignored`.
#[test]
#[ignore]
fn mouse_pictures() {
    let dir = std::env::var("MOUSE_PICS").unwrap_or_else(|_| "D:\\Temp\\w-g3\\pics".to_string());
    std::fs::create_dir_all(&dir).unwrap();
    for size in [(960, 540), (640, 480)] {
        let snap = |g: &Game, name: &str| {
            let mut frame = platform::Frame::new(size.0 as usize, size.1 as usize);
            present::palette::apply(&present::palette::PALETTES[0], &mut frame);
            crate::view::game(&mut present::canvas::Canvas::new(&mut frame), g);
            crate::side::draw(&mut frame, g);
            crate::pointer::draw(&mut present::canvas::Canvas::new(&mut frame), g);
            std::fs::write(format!("{dir}\\{name}-{}x{}.bmp", size.0, size.1), crate::shot::bmp(&frame)).unwrap();
        };
        let mut g = game(1, size);
        let well = tiles_of(&g, Tile::Well)[0];
        let goal = stand_away(&mut g, well, 4).unwrap();
        { let b = bare(&g); g.word(Word::Move(b.0, b.1)); };
        for _ in 0..30 {
            g.step();
        }
        snap(&g, "mark-hidden");
        let (x, y) = on_screen(&g, well).unwrap();
        g.word(Word::Move(x, y));
        snap(&g, "mark-hovered-a");
        for _ in 0..20 {
            g.step();
        }
        snap(&g, "mark-hovered-b");
        g.word(Word::RClick);
        snap(&g, "menu-well");
        let rows = g.pointer.menu.as_ref().unwrap().rows.len();
        assert!(rows >= 1);
        g.word(Word::RClick);
        g.word(Word::Click(x, y));
        { let b = bare(&g); g.word(Word::Move(b.0, b.1)); };
        for _ in 0..8 {
            g.step();
        }
        assert_eq!(hover::mark_of(&g, goal), Mark::Executing);
        snap(&g, "mark-executing");
        settle(&mut g);
        snap(&g, "mark-done");
        for _ in 0..ENDED_FRAMES + 2 {
            g.step();
        }
        snap(&g, "mark-available-faded-in");
        // The fade at its start.
        g.pointer.reach = Some((goal, g.age));
        snap(&g, "mark-available-start");
        g.pointer.ended = Some(crate::pointer::Ended { goal, ok: false, until: g.age + 20 });
        snap(&g, "mark-failed");
        g.pointer.ended = None;
        // Selected: a person's menu, with the ring prompt beside them.
        let mut p = game(1, size);
        let who = (0..p.player.0).map(kernel::PersonId).find(|&w| p.sim.bodies()[w.index()].inside().is_none()).unwrap();
        p.stand_where(who);
        let (x, y) = p.feet(who);
        p.teleport(sim::Floor::Out, x + UNIT * 2 / 3, y);
        for _ in 0..3 {
            p.step();
        }
        crate::view::settle(&mut p);
        let (px, py) = project::spot_px(&p, p.spot_of(who), 90).unwrap();
        p.word(Word::Move(px, py));
        snap(&p, "ring-prompt-and-hover-person");
        p.word(Word::RClick);
        snap(&p, "menu-person");
        // A shut door: its row dimmed.
        let mut d = game(1, size);
        let shut = shut_door(&mut d);
        let entry = d.sim.world().place(shut).entry;
        d.place_player(&format!("{},{}", entry.x, entry.y + 4));
        d.step();
        crate::view::settle(&mut d);
        let at = on_screen(&d, entry).unwrap();
        d.word(Word::Move(at.0, at.1));
        d.word(Word::RClick);
        let hover_row = d.pointer.menu.as_ref().map(|m| m.rows.len()).unwrap_or(0);
        assert!(hover_row >= 2);
        let m = d.pointer.menu.clone().unwrap();
        let (rect, top, _) = crate::pointer::menu_layout(&d, &m);
        d.word(Word::Move(rect.0 + 24, rect.1 + top + 14 + 4));
        snap(&d, "menu-shut-door-dimmed-row");
    }
}

/// A keeper of the town, if the town has one.
fn a_keeper(g: &Game) -> Option<kernel::PersonId> {
    (0..g.player.0).map(kernel::PersonId).find(|&p| g.is_keeper(p))
}

#[test]
fn a_keeper_has_browse_and_trade_rows() {
    use crate::pointer::Act;
    let g = game(1, (960, 540));
    let keeper = a_keeper(&g).expect("a keeper in the town");
    let rows = g.menu_rows(Goal::Person(keeper));
    assert_eq!((rows[0].0, rows[1]), (Act::Chat, (Act::Look, true)), "Talk first, then Look");
    assert!(rows.iter().any(|r| r.0 == Act::Browse && r.1), "{rows:?}");
    assert!(rows.iter().any(|r| r.0 == Act::Trade && r.1), "{rows:?}");
    // The count shows beside the browse row.
    let lines = g.menu_lines(Goal::Person(keeper));
    assert!(lines.iter().any(|l| l.0 == Act::Browse && (l.2.ends_with("items") || l.2.ends_with("item"))), "{lines:?}");
    // The trade is one row, not two.
    assert_eq!(rows.iter().filter(|r| matches!(r.0, Act::Trade | Act::Do(crate::game::Offer::Trade))).count(), 1);
}

#[test]
fn a_person_with_nothing_has_only_the_base_rows() {
    use crate::pointer::Act;
    let mut g = game(1, (960, 540));
    let who = kernel::PersonId(0);
    g.soc.trades[who.index()] = "warden".to_string();
    g.soc.goods[who.index()] = world::items::Holdings::default();
    let rows = g.menu_rows(Goal::Person(who));
    assert_eq!((rows[0].0, rows[1]), (Act::Chat, (Act::Look, true)), "Talk first, then Look");
    assert!(!rows.iter().any(|r| matches!(r.0, Act::Browse | Act::Trade | Act::Offer)), "{rows:?}");
}

#[test]
fn a_disabled_row_says_why() {
    use crate::pointer::Act;
    let mut g = game(1, (960, 540));
    let keeper = a_keeper(&g).expect("a keeper in the town");
    let player = g.player;
    g.soc.minds.adjust(keeper, player, 30, -40, -70);
    let rows = g.menu_rows(Goal::Person(keeper));
    assert!(rows.iter().any(|r| r.0 == Act::Trade && !r.1), "{rows:?}");
    assert_eq!(g.why_not(Goal::Person(keeper), Act::Trade).as_deref(), Some("They will not deal with you."));
}

#[test]
fn choosing_trade_opens_the_trade_window() {
    use crate::pointer::Act;
    let mut g = game(1, (960, 540));
    // A keeper out of doors: one inside a shop cannot be reached from the street.
    let keeper = (0..g.player.0).map(kernel::PersonId).find(|&p| g.is_keeper(p) && g.sim.bodies()[p.index()].inside().is_none()).expect("a keeper out of doors");
    let (x, y) = g.feet(keeper);
    let floor = g.sim.bodies()[keeper.index()].floor;
    g.teleport(floor, x, y + UNIT);
    g.go_then(Goal::Person(keeper), Some(Act::Trade));
    for _ in 0..900 {
        if g.pointer.route.is_none() {
            break;
        }
        g.step();
    }
    g.step();
    assert!(g.conv.as_ref().is_some_and(|c| c.who == keeper && c.trade), "the trade is open with them");
    assert_eq!(crate::windows::kind(&g), Some(crate::windows::Win::Trade));
}

#[test]
fn alt_marks_show_only_known_facts() {
    let mut g = game(1, (960, 540));
    let keeper = a_keeper(&g).expect("a keeper in the town");
    let (x, y) = g.feet(keeper);
    let floor = g.sim.bodies()[keeper.index()].floor;
    g.teleport(floor, x, y + UNIT);
    g.known = Default::default();
    assert!(hover::alt_marks_of(&g).is_empty(), "off: no marks");
    g.set_alt_marks(true);
    assert!(hover::alt_marks_of(&g).is_empty(), "on, but nothing is known of anyone: no marks");
    g.known.trade_seen(keeper, "keeper", 0);
    if g.with_player(keeper) {
        assert!(hover::alt_marks_of(&g).iter().any(|m| m.0 == keeper && m.1), "a known trade is marked");
    }
    g.set_alt_marks(false);
    assert!(hover::alt_marks_of(&g).is_empty());
}
