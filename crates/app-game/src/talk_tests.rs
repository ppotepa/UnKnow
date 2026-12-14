//! The free line of the chat: typing, saying, the thread and examining a table.

use crate::focus::Holder;
use crate::game::Game;
use crate::lines::{Source, Thread};
use crate::room::Furn;
use crate::{feed, parse_options, session, Options};
use kernel::PersonId;
use platform::Key;

/// The demo town of seed 1 with the living world on, the player at `at`.
fn options(at: &str, warp: u32) -> Options {
    Options {
        seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp, mute: true, dev: false,
        keys: String::new(), board: crate::board::DEFAULT_SIZE, at: at.to_string(), record: None, log: None, no_log: false, demo: None,
        group_conversations: false, scenario: None, no_trial: false, living: Some(true), road: false,
    }
}

/// The player inside the tavern two game hours after noon, when regulars sit there, with the
/// line given the keys.
fn in_the_tavern() -> Game {
    let mut g = session(&options("tavern", 120), false);
    g.hints_on = false;
    feed(&mut g, "W:40");
    assert!(g.room_place().is_some(), "the player did not get into the tavern");
    g
}

/// What the Here thread holds, as (source, speaker, words).
fn thread(g: &Game) -> Vec<(Source, Option<PersonId>, String)> {
    g.lines.in_thread(Thread::Here).map(|l| (l.source, l.speaker, l.text.clone())).collect()
}

fn frames(g: &mut Game, n: u32) {
    for _ in 0..n {
        g.step();
    }
}

#[test]
fn a_greeting_typed_in_the_tavern_is_kept_byte_for_byte_and_answered_in_time() {
    let mut g = in_the_tavern();
    feed(&mut g, "Tab");
    assert_eq!(g.focus.holder(), Holder::Composer);
    assert!(g.typing());
    let words = "Hello 🙂";
    feed(&mut g, &format!("type:{words}"));
    assert_eq!(g.say.editor.text(), words);
    let said_at = g.sim.now();
    feed(&mut g, "Z");
    assert_eq!(g.say.editor.text(), "", "the line is empty after it is said");
    let mut answered = None;
    for _ in 0..30 {
        g.step();
        if thread(&g).iter().any(|l| l.0 == Source::Heard) {
            answered = Some(g.sim.now().since(said_at));
            break;
        }
    }
    let waited = answered.expect("nobody answered within thirty seconds");
    assert!(waited <= 12, "the reply took {waited} game seconds");
    let lines = thread(&g);
    assert_eq!(lines[0], (Source::Said, Some(g.player), words.to_string()), "the player's line, as typed");
    assert_eq!(lines[0].2.as_bytes(), words.as_bytes());
    // Every reply is by someone in the room, and nothing but words and what can be seen is in the thread.
    for (source, who, text) in &lines[1..] {
        assert!(matches!(source, Source::Heard | Source::Saw), "{source:?}");
        if *source == Source::Heard {
            assert!(g.with_player(who.unwrap()));
            assert!(!text.is_empty());
        } else {
            for bad in ["Attentive", "Responding", "Ignored", "Understood", "Heard", "reach"] {
                assert!(!text.contains(bad), "{text}");
            }
        }
    }
    // Nobody is named before the player has learnt the name.
    let names: Vec<String> = g.sim.world().people.iter().flat_map(|p| p.name.split(' ').map(str::to_string).collect::<Vec<_>>()).collect();
    for (_, _, text) in &lines {
        for n in &names {
            assert!(!text.split(|c: char| !c.is_alphabetic()).any(|w| w == n), "{text} names {n}");
        }
    }
}

#[test]
fn backspace_takes_a_whole_emoji_with_a_skin_tone_or_a_family_in_one_press() {
    let mut g = in_the_tavern();
    feed(&mut g, "Tab");
    feed(&mut g, "type:ok 👍🏽");
    g.key(Key::Backspace, true);
    g.key(Key::Backspace, false);
    assert_eq!(g.say.editor.text(), "ok ");
    let family = "👨\u{200D}👩\u{200D}👧\u{200D}👦";
    feed(&mut g, &format!("type:{family}"));
    assert_eq!(g.say.editor.text(), format!("ok {family}"));
    g.typed('\u{8}');
    assert_eq!(g.say.editor.text(), "ok ");
    // Letters that are keys of the game are typed, not obeyed.
    let at = (g.x, g.y);
    feed(&mut g, "W:20,E,T,H,C");
    assert_eq!((g.x, g.y), at, "typing walked the player");
    assert!(g.conv.is_none() && g.offer.is_none() && !g.hints_on);
    // Esc leaves the line, and the keys are the world's again.
    feed(&mut g, "X");
    assert_eq!(g.focus.holder(), Holder::World);
    assert!(!g.typing());
    feed(&mut g, "W:5");
    assert_ne!((g.x, g.y), at, "the world does not walk after leaving the line");
}

#[test]
fn a_line_said_far_from_everyone_gets_no_reply_and_the_thread_has_only_the_line() {
    let mut g = session(&options("", 120), false);
    g.hints_on = false;
    (g.x, g.y) = (-40_000, -40_000);
    g.sim.set_player(g.player_tile());
    feed(&mut g, "Tab|type:Is anyone out there?|Z");
    frames(&mut g, 90);
    let lines = thread(&g);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0], (Source::Said, Some(g.player), "Is anyone out there?".to_string()));
}

#[test]
fn the_free_line_is_off_without_the_living_world_and_the_menu_talk_stays() {
    let mut o = options("", 0);
    o.living = None;
    let mut g = session(&o, false);
    assert!(!g.say.on);
    g.key(Key::Menu, true);
    g.key(Key::Menu, false);
    assert_eq!(g.focus.holder(), Holder::Book, "Tab goes to the book as before");
    feed(&mut g, "type:ignored");
    assert_eq!(g.say.editor.text(), "");
    // With the line on, T still opens the menu composer next to a person.
    let mut g = in_the_tavern();
    let who = g.nearest().or_else(|| {
        let id = (0..g.player.0).map(PersonId).find(|&p| g.with_player(p))?;
        (g.x, g.y) = g.feet(id);
        g.nearest()
    });
    assert!(who.is_some());
    g.key(Key::Talk, true);
    g.key(Key::Talk, false);
    assert!(g.conv.is_some(), "T does not open the menu composer");
    assert!(crate::side::composer::talking(&g));
}

#[test]
fn the_options_choose_the_world_and_the_line() {
    let args = |s: &str| s.split_whitespace().map(str::to_string).collect::<Vec<_>>();
    let o = parse_options(&args("--living on --scenario road"));
    assert_eq!((o.living, o.road, o.scenario.clone()), (Some(true), true, None));
    let o = parse_options(&args("--scenario town --living off"));
    assert_eq!((o.living, o.road), (Some(false), false));
    let o = parse_options(&args(""));
    assert_eq!((o.living, o.road), (None, false));
    let o = parse_options(&args("--demo evening --scenario choose:Bread"));
    assert_eq!(o.scenario.as_deref(), Some("choose:Bread"));
}

#[test]
fn examining_the_tavern_table_lists_what_is_on_it_and_never_the_notebooks_owner() {
    let mut g = in_the_tavern();
    let room = g.room.clone().unwrap();
    let tables: Vec<_> = room.things.iter().filter(|t| t.0 == Furn::Table).map(|t| t.1).collect();
    assert!(!tables.is_empty());
    let said: Vec<String> = tables.iter().filter_map(|&p| crate::side::say::look_at(&g, Furn::Table, p)).collect();
    assert!(said.iter().any(|s| s.contains("notebook")), "{said:?}");
    assert!(said.iter().any(|s| s.contains("bowl")), "{said:?}");
    // The things of a table are not asked for by a name.
    let owners: Vec<String> = g.sim.world().people.iter().flat_map(|p| p.name.split(' ').map(str::to_string).collect::<Vec<_>>()).collect();
    for s in &said {
        assert!(s.starts_with("On the table:") || s.starts_with("Nothing"), "{s}");
        for n in &owners {
            assert!(!s.contains(n.as_str()), "{s} names {n}");
        }
        assert!(!s.contains("owner") && !s.contains("belongs"), "{s}");
    }
    // E at a table, and a click on it, both put the list in the notices.
    let mut stood = None;
    for &at in &tables {
        for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let p = world::Pos::new(at.x + dx, at.y + dy);
            if !room.walkable(p) || p == room.door_tile() {
                continue;
            }
            g.x = p.x * g.tile + g.tile / 2;
            g.y = p.y * g.tile + g.tile / 2;
            if g.target().is_none() && stood.is_none() {
                stood = Some(at);
            }
        }
    }
    let at = stood.expect("a place by a table with nobody in reach");
    for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
        let p = world::Pos::new(at.x + dx, at.y + dy);
        g.x = p.x * g.tile + g.tile / 2;
        g.y = p.y * g.tile + g.tile / 2;
        if room.walkable(p) && g.target().is_none() {
            break;
        }
    }
    assert!(g.target().is_none());
    g.toast = None;
    feed(&mut g, "E");
    let (text, _) = g.toast.clone().expect("E at a table says what is on it");
    assert!(text.starts_with("On the table:") || text.starts_with("Nothing"), "{text}");
    g.toast = None;
    let v = g.screen.world;
    let (cx, cy) = g.camera();
    let (px, py) = (at.x * g.tile + g.tile / 2 - cx, at.y * g.tile + g.tile / 2 - cy);
    assert!(v.contains(px, py), "the table is out of the world part at {px},{py}");
    g.click(px, py);
    let (text, _) = g.toast.clone().expect("a click on a table says what is on it");
    assert!(text.starts_with("On the table:") || text.starts_with("Nothing"), "{text}");
    // The same words are in the thread as a seen line.
    assert!(g.lines.in_thread(Thread::Here).any(|l| l.source == Source::Saw && l.text.starts_with("On the table")));
}

#[test]
fn what_is_typed_is_perception_and_changes_no_terrain() {
    let run = |typed: bool| {
        let mut g = in_the_tavern();
        if typed {
            feed(&mut g, "Tab|type:build a road to the east|Z");
        }
        frames(&mut g, 60);
        g.life.living().unwrap().terrain.rev()
    };
    assert_eq!(run(true), run(false), "a typed line changed the terrain");
}
