//! The paired experiment through the two headless entry points (card B06B): a line said in a chat session (`Session::say_line`, `say_from`)
//! and the same line said in the scripted lab (`Lab::say_aimed`, through `play::play`) go to the same `Life::say` with the same `Utter` when
//! the scene is the same (seed, size, profile, resident, hour, no edits, nobody else near). So the resident must be reached in the same
//! way and answer the same words. The game's own path (`Game::send`) is not reproducible from here: it differs by the names the player has
//! learnt, the player's real purse, frame-driven waiting and the game's own clock; see `app-game` `side/say/tests.rs`.

use super::super::names::profile_text;
use super::super::{Scene, Session};
use crate::dialogs::play::{self, Kind};
use crate::dialogs::scenario::{Edits, Scenario, Sel, Step, Tag};

#[test]
fn a_line_said_in_a_session_and_in_the_scripted_lab_reaches_the_resident_and_is_answered_the_same_way() {
    crate::kept_tests::on_kept(|| {
    for line in ["Hello.", "Do you have any bread?"] {
        let scene = Scene::default();
        let mut session = Session::new(scene.clone()).unwrap();
        let who = session.who;
        let scenario = Scenario {
            name: "parity".into(),
            category: "chat".into(),
            seed: scene.seed,
            small: scene.small,
            lived: scene.lived,
            profile: None,
            sel: Sel::Id(who.0),
            place: scene.place.clone(),
            time: scene.time,
            edits: Edits::default(),
            bystanders: Vec::new(),
            steps: vec![Step::Say(line.to_string(), Tag::Plain)],
        };
        let played = play::play(&scenario, &profile_text(&scene)).unwrap();
        let turn = played.turns.iter().find(|t| matches!(t.kind, Kind::Say)).expect("the lab played the line");
        assert_eq!(played.resident_id, who.0, "{line}: the lab spoke to the resident the session did");
        let events = session.apply(line);
        let reach = session.last_heard.as_ref().and_then(|heard| heard.iter().find(|(listener, _)| *listener == who)).map(|(_, reach)| format!("{reach:?}"));
        assert_eq!(reach.as_deref(), Some(turn.reach.as_str()), "{line}: the resident is reached the same way");
        let in_session: Vec<&str> = events.iter().filter_map(|e| match e { super::Event::Say { text, .. } => Some(text.as_str()), _ => None }).collect();
        let in_lab: Vec<&str> = turn.answers.iter().map(|a| a.text.as_str()).collect();
        assert!(!in_lab.is_empty(), "{line}: the lab got a reply, or there is nothing to compare");
        assert_eq!(in_session, in_lab, "{line}: the same words come back");
    }
    })
}
