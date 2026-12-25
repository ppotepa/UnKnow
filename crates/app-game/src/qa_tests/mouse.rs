//! The mouse: every row of every right-click menu does something (moved whole from `qa_tests.rs`).

use super::*;
use std::cell::RefCell;

/// The picture of the town, handed on from game to game: they are all of one town, and making it is the most of the work.
type Handed = RefCell<Option<Box<crate::view::Stage>>>;

// ---------------------------------------------------------------------------------------
// 7. The mouse: every row of every right-click menu does something
// ---------------------------------------------------------------------------------------

/// A new game of a seed at a frame size, at the hour the town is about, with the picture of the game before it.
fn mouse_game(seed: u64, (w, h): (i32, i32), stage: &Handed) -> Game {
    let mut g = crate::session(&crate::parse_options(&args(&["--seed", &seed.to_string()])), false);
    g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
    g.sim.advance(6 * 3600);
    g.stage = stage.take();
    crate::view::settle(&mut g);
    g
}

/// What a player could notice that an act on a thing changes, apart from where they stand: a
/// list or a talk opened, a window, a line, the room, health, coins, beasts, strikes.
fn mouse_print(g: &Game) -> String {
    let me = g.player.index();
    format!(
        "{:?}",
        (
            g.offer.is_some(),
            g.conv.is_some(),
            g.reading,
            g.toast.as_ref().map(|t| t.0.clone()),
            g.say.line,
            g.room_place(),
            g.winter_cursor(),
            crate::windows::state(g),
            (g.soc.health[me], g.soc.goods[me].coins),
            g.beasts.iter().filter(|b| b.alive).count(),
            g.strikes,
            g.carrying.is_some(),
        )
    )
}

/// Every thing the pointer can tell apart in the world, with a pixel that is over it.
pub(crate) fn things_in_view(g: &Game) -> Vec<(crate::pointer::Goal, (i32, i32))> {
    let v = g.screen.world;
    let mut out: Vec<(crate::pointer::Goal, (i32, i32))> = Vec::new();
    // the strip of the keys lies over the foot of the world
    for y in (v.y..v.y + v.h - crate::hints::strip_height(g)).step_by(4) {
        for x in (v.x..v.x + v.w).step_by(4) {
            let Some(goal) = crate::view::project::pick(g, x, y) else { continue };
            if !matches!(goal, crate::pointer::Goal::Tile(_) | crate::pointer::Goal::Cell(..)) && !out.iter().any(|o| o.0 == goal) {
                out.push((goal, (x, y)));
            }
        }
    }
    out
}

/// Right-clicks at a pixel.
fn right_click_at(g: &mut Game, (x, y): (i32, i32)) {
    g.word(crate::pointer::Word::Move(x, y));
    g.word(crate::pointer::Word::RClick);
}

/// Lets frames pass until the walk a click began is over and its act is done (at most 600).
fn settle(g: &mut Game) {
    for _ in 0..600 {
        g.step();
        if g.pointer.route.is_none() {
            break;
        }
    }
    for _ in 0..3 {
        g.step();
    }
}

/// For one thing of one game, every row of its menu on a fresh game: chosen, it changes what the
/// player could notice. The rows that did not are named.
fn dead_rows(make: &dyn Fn() -> Game, stage: &Handed, goal: crate::pointer::Goal, at: (i32, i32), label: &str, tried: &mut u32) -> Vec<String> {
    let mut dead = Vec::new();
    let mut g = make();
    right_click_at(&mut g, at);
    let Some(menu) = g.pointer.menu.clone() else { return vec![format!("{label}: a right click on {goal:?} opens nothing")] };
    stage.replace(g.stage.take());
    assert_eq!(menu.goal, goal, "{label}");
    for (i, (act, can)) in menu.rows.iter().enumerate() {
        let mut g = make();
        right_click_at(&mut g, at);
        let menu = g.pointer.menu.clone().expect("the menu again");
        let (rect, top, _) = crate::pointer::menu_layout(&g, &menu);
        let (x, y) = (rect.0 + 24, rect.1 + top + i as i32 * 14 + 4);
        assert_eq!(crate::pointer::menu_row(&g, &menu, x, y), Some(i), "{label}: the row {i} is where the layout says");
        let before = mouse_print(&g);
        g.word(crate::pointer::Word::Click(x, y));
        settle(&mut g);
        *tried += 1;
        if mouse_print(&g) == before {
            dead.push(format!("{label}: {goal:?} row {i} ({act:?}, can {can}) changed nothing"));
        }
        stage.replace(g.stage.take());
    }
    dead
}

mod slow {
    use super::*;

    /// The rows that do nothing in the street of a seed's town or in the first public place that lets the player in at
    /// this hour, how many were tried, and the kinds of thing.
    fn tried_in(seed: u64, room: bool) -> (Vec<String>, u32, Vec<std::mem::Discriminant<crate::pointer::Goal>>) {
        let stage = Handed::default();
        let make = || {
            let mut g = mouse_game(seed, (960, 540), &stage);
            if room {
                let places: Vec<kernel::PlaceId> = g.sim.world().places.iter().filter(|p| p.indoor).map(|p| p.id).collect();
                for &id in &places {
                    g.enter(id);
                    if g.indoors() {
                        break;
                    }
                }
                g.toast = None;
                g.step();
                crate::view::settle(&mut g);
            }
            g
        };
        let label = format!("seed {seed} {}", if room { "room" } else { "street" });
        let (mut dead, mut tried, mut kinds) = (Vec::new(), 0, Vec::new());
        let mut first = make();
        let things = things_in_view(&first);
        stage.replace(first.stage.take());
        for &(goal, at) in &things {
            if !room {
                kinds.push(std::mem::discriminant(&goal));
            }
            dead.extend(dead_rows(&make, &stage, goal, at, &label, &mut tried));
        }
        (dead, tried, kinds)
    }

    /// The mouse as `no_shown_key_does_nothing` is for the keys: on seeds 1 and 7, for every thing in
    /// view, a right click opens a menu, and every row it lists, chosen, changes something the
    /// player could notice (a list or a window opened, a line, a place entered, a talk typed). A row
    /// that cannot be done now is dimmed and says why in a line, which counts. Things of the street
    /// and of a room are both tried.
    #[test]
    fn no_shown_mouse_action_does_nothing() {
        // every row is tried on a game made anew; the four places are gone through side by side
        let parts: Vec<_> = std::thread::scope(|s| {
            let of = [(1, false), (1, true), (7, false), (7, true)].map(|(seed, room)| s.spawn(move || tried_in(seed, room)));
            of.into_iter().map(|t| t.join().expect("a street or a room")).collect()
        });
        let dead: Vec<String> = parts.iter().flat_map(|p| p.0.clone()).collect();
        let tried: u32 = parts.iter().map(|p| p.1).sum();
        let kinds: std::collections::HashSet<_> = parts.iter().flat_map(|p| p.2.clone()).collect();
        println!("QA mouse: {tried} rows tried, {} kinds of thing", kinds.len());
        assert!(tried >= 20 && kinds.len() >= 3, "too little was tried: {tried} rows, {} kinds", kinds.len());
        assert_eq!(dead, Vec::<String>::new(), "menu rows that do nothing");
    }
}
