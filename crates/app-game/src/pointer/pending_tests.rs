//! A click made while there is no picture of the world is kept and answered by the first one.

use crate::game::Game;
use crate::pointer::Goal;
use crate::screen::Screen;
use crate::view::{project, settle};

fn game() -> Game {
    let args: Vec<String> = ["--seed", "1"].iter().map(|a| a.to_string()).collect();
    let mut g = crate::session(&crate::parse_options(&args), false);
    g.screen = Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
    g
}

/// Two pixels of the picture that a click would walk to, each for another goal.
fn floors(g: &mut Game) -> [((i32, i32), Goal); 2] {
    settle(g);
    let v = g.screen.world;
    let mut found: Vec<((i32, i32), Goal)> = Vec::new();
    for y in (v.y..v.y + v.h).step_by(24) {
        for x in (v.x..v.x + v.w).step_by(24) {
            let Some(goal) = project::pick(g, x, y).filter(|k| matches!(k, Goal::Tile(_) | Goal::Cell(..))) else { continue };
            if !g.arrived(goal) && g.plan(goal).is_some() && found.iter().all(|f| f.1 != goal) {
                found.push(((x, y), goal));
                if let [a, b] = found[..] {
                    return [a, b];
                }
            }
        }
    }
    panic!("no two places of the floor in the picture");
}

#[test]
fn a_click_before_the_picture_is_answered_by_the_first_one_and_the_newest_wins() {
    let mut g = game();
    let [(a, _), (b, goal)] = floors(&mut g);
    g.stage = None;
    g.click(a.0, a.1);
    g.click(b.0, b.1);
    g.follow_route();
    assert!(g.pointer.walking_to().is_none() && g.pointer.pending.is_some_and(|p| (p.x, p.y) == b));
    settle(&mut g);
    g.follow_route();
    assert_eq!(g.pointer.walking_to(), Some(goal));
    assert!(g.pointer.pending.is_none());
}

/// The walk is dropped with the direction it held: whoever presses a key on the way stands, and does not walk on alone.
#[test]
fn a_key_on_the_way_stops_the_walk() {
    let mut g = game();
    let [(a, _), (b, _)] = floors(&mut g);
    for at in [a, b] {
        g.click(at.0, at.1);
        g.follow_route();
        if g.pointer.walking_to().is_some() && g.held != [false; 4] {
            g.key(platform::Key::Hints, true);
            g.key(platform::Key::Hints, false);
            assert!(g.pointer.walking_to().is_none());
            assert_eq!(g.held, [false; 4]);
            return;
        }
    }
    panic!("no walk began");
}

#[test]
fn a_key_puts_a_kept_click_away() {
    let mut g = game();
    let [(a, _), _] = floors(&mut g);
    g.stage = None;
    g.click(a.0, a.1);
    g.stop_walk();
    settle(&mut g);
    g.follow_route();
    assert!(g.pointer.walking_to().is_none() && g.pointer.pending.is_none());
}
