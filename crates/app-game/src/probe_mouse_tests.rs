//! The probe's mouse commands (`hover`, `click`, `rclick`, `choose`) on a `Game` directly: the menu
//! of a person, a walk up to a choice, a shut door's dimmed row with its reason, and what the
//! pointer is over. Built only with the `probe` feature, which the probe itself needs.
#![cfg(feature = "probe")]

use crate::view::project;
use crate::game::{Game, Target};
use crate::hover;
use crate::pointer::Goal;
use crate::probe::{value, Machine};
use crate::screen::Screen;
use kernel::{PersonId, PlaceId};
use world::Pos;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

/// A new game of a seed on a 960 by 540 screen, six hours in.
fn game(seed: u64) -> Game {
    let mut g = crate::session(&crate::parse_options(&args(&["--seed", &seed.to_string()])), false);
    g.screen = Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
    g.sim.advance(6 * 3600);
    g
}

/// Somebody outdoors.
fn outdoors(g: &Game) -> PersonId {
    (0..g.player.0).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside().is_none()).expect("somebody outdoors")
}

/// Puts the player on a free tile `gap` steps from `at`, and steps once so that the view follows.
fn stand_near(g: &mut Game, at: Pos, gap: u32) {
    for dy in -(gap as i32)..=gap as i32 {
        for dx in -(gap as i32)..=gap as i32 {
            let p = Pos::new(at.x + dx, at.y + dy);
            if p.steps_to(at) != gap || !g.standable(p) {
                continue;
            }
            g.place_player(&format!("{},{}", p.x, p.y));
            if g.player_tile() == p {
                g.step();
                crate::view::settle(g);
                return;
            }
        }
    }
    panic!("no free tile {gap} steps from {},{}", at.x, at.y);
}

/// The frame pixel a little above a person's feet: on the person.
fn on_person(g: &Game, who: PersonId) -> (i32, i32) {
    project::spot_px(g, g.spot_of(who), 90).expect("the person is in the picture")
}

/// A pixel of the world with nothing to act on under it.
fn bare(g: &Game) -> (i32, i32) {
    let v = g.screen.world;
    (v.x..v.x + v.w)
        .rev()
        .step_by(8)
        .flat_map(|x| (v.y..v.y + v.h - 24).rev().step_by(8).map(move |y| (x, y)))
        .find(|&(x, y)| matches!(crate::view::project::pick(g, x, y), Some(Goal::Tile(_))))
        .expect("bare ground")
}

/// Moves the clock on until some public door is shut, and gives that place.
fn shut_door(g: &mut Game) -> PlaceId {
    for _ in 0..12 {
        if let Some(id) = g.sim.world().places.iter().find(|p| p.indoor && g.shut_words(p.id).is_some()).map(|p| p.id) {
            return id;
        }
        g.sim.advance(3 * 3600);
    }
    panic!("no door is ever shut");
}

#[test]
fn rclick_on_a_person_lists_talk_and_look() {
    let mut g = game(1);
    let who = outdoors(&g);
    let at = g.tile_of(who);
    stand_near(&mut g, at, 1);
    let (x, y) = on_person(&g, who);
    let mut m = Machine::new(0, None).unwrap();
    let lines = m.run(&mut g, &format!("rclick at={x},{y}"));
    assert!(lines[0].starts_with("menu person "), "{lines:?}");
    assert_eq!(lines[1], "row 1 Talk ok", "{lines:?}");
    assert_eq!(lines[2], "row 2 Look ok", "{lines:?}");
    assert!(lines[3..].iter().all(|l| l.starts_with("row ")), "{lines:?}");
}

#[test]
fn choose_walks_up_then_acts() {
    let mut g = game(1);
    let who = outdoors(&g);
    let at = g.tile_of(who);
    stand_near(&mut g, at, 3);
    assert!(g.plan(Goal::Person(who)).is_some(), "a way to the person");
    let (x, y) = on_person(&g, who);
    let mut m = Machine::new(0, None).unwrap();
    let menu = m.run(&mut g, &format!("rclick at={x},{y}"));
    let chat = menu.iter().find(|l| l.starts_with("row ") && l.contains(" Talk ")).expect("a Talk row");
    let n = chat.split(' ').nth(1).unwrap();
    let said = m.run(&mut g, &format!("choose {n}"));
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("walk to ") && said[0].ends_with(" then talk"), "{said:?}");
    assert!(g.pointer.route.is_some(), "the choice began a walk");
    let waited = m.run(&mut g, "wait frames=300");
    assert!(waited[0].starts_with("waited "), "{waited:?}");
    assert!(g.pointer.route.is_none(), "the walk ended");
    // The chat is open: the focus is the free line.
    let st = m.run(&mut g, "state");
    assert!(st.iter().any(|l| l == "focus part=line"), "{st:?}");
    // The choice took the menu away.
    assert_eq!(m.run(&mut g, "choose 1"), vec!["err no menu".to_string()]);
}

#[test]
fn rclick_on_a_shut_door_shows_a_dimmed_row_with_a_reason() {
    let mut g = game(1);
    let id = shut_door(&mut g);
    let why = g.shut_words(id).expect("shut");
    let entry = g.sim.world().place(id).entry;
    stand_near(&mut g, entry, 2);
    let mut m = Machine::new(0, None).unwrap();
    let lines = m.run(&mut g, &format!("rclick tile={},{}", entry.x, entry.y));
    assert!(lines[0].starts_with("menu door "), "{lines:?}");
    assert!(lines.iter().any(|l| l.starts_with("row ") && l.ends_with(&format!(" dimmed: {why}"))), "{lines:?}");
}

#[test]
fn hover_names_what_is_under_the_pointer() {
    let mut g = game(1);
    let who = outdoors(&g);
    let at = g.tile_of(who);
    stand_near(&mut g, at, 1);
    let (x, y) = on_person(&g, who);
    let label = hover::label(&g, Goal::Person(who)).expect("a label");
    let mut m = Machine::new(0, None).unwrap();
    let hovered = format!("hover person {}", value(&label));
    assert_eq!(m.run(&mut g, &format!("hover at={x},{y}")), vec![hovered.clone()]);
    assert!(m.run(&mut g, "state").contains(&hovered));
    // Bare ground says nothing.
    let (bx, by) = bare(&g);
    assert_eq!(m.run(&mut g, &format!("hover at={bx},{by}")), vec!["hover none".to_string()]);
    // A pixel off the screen is refused.
    assert_eq!(m.run(&mut g, "hover at=-5,-5"), vec!["err at=-5,-5 is not on the screen".to_string()]);
}

#[test]
fn left_click_on_a_person_chats_or_lists() {
    let mut g = game(1);
    let who = outdoors(&g);
    let at = g.tile_of(who);
    stand_near(&mut g, at, 1);
    let (x, y) = on_person(&g, who);
    // What a left click on a person does, from the game's own offers and talk mode: the list
    // when there is one, else a chat when the line is typed, else nothing.
    let want = if !g.offers(Target::Person(who)).is_empty() {
        "list"
    } else if g.typed_talk() {
        "chat"
    } else {
        "none"
    };
    let mut m = Machine::new(0, None).unwrap();
    let lines = m.run(&mut g, &format!("click at={x},{y}"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line = &lines[0];
    assert!(line == &format!("act {want}") || line.ends_with(&format!(" then {want}")), "{lines:?} want {want}");
    assert!(!line.contains(" look"), "a person is never looked at: {lines:?}");
}
