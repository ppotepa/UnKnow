//! The scene commands: folding into the scene, rebuilding, undo and reset.

use kernel::Unit;

use super::*;
use crate::chatlab::command::{Command, Leader};
use crate::chatlab::session::names::genesis_world;
use crate::chatlab::session::{Scene, Session};

#[test]
fn scene_commands_fold_into_the_scene_and_the_rest_is_refused() {
    crate::kept_tests::on_kept(|| {
    let mut s = Scene::default();
    s.change(&Command::Seed(7)).unwrap();
    s.change(&Command::Profile("dev-talk".into())).unwrap();
    s.change(&Command::Time(9 * 3600)).unwrap();
    s.change(&Command::Place(Some("tavern".into()))).unwrap();
    s.change(&Command::Place(None)).unwrap();
    s.change(&Command::Cast("smith".into())).unwrap();
    assert_eq!((s.seed, s.profile.as_str(), s.time, s.place.clone(), s.cast.as_str()), (7, "dev-talk", 9 * 3600, None, "smith"));
    s.change(&Command::Add { sel: "cook".into(), at: 2 }).unwrap();
    s.change(&Command::Add { sel: "miller".into(), at: 1 }).unwrap();
    assert!(s.change(&Command::Add { sel: "tailor".into(), at: 1 }).is_err());
    s.change(&Command::Remove("COOK".into())).unwrap();
    assert!(s.change(&Command::Remove("nobody".into())).is_err());
    s.change(&Command::Trait(vec![("warmth".into(), 90)])).unwrap();
    s.change(&Command::Trait(vec![("warmth".into(), 20), ("openness".into(), 5)])).unwrap();
    assert_eq!(s.traits, vec![("warmth".to_string(), 20), ("openness".to_string(), 5)]);
    s.change(&Command::Leader(Leader::Off)).unwrap();
    assert_eq!(s.leader, Some(Leader::Off));
    s.change(&Command::Switch { name: "overhear".into(), on: true }).unwrap();
    s.change(&Command::Switch { name: "overhear".into(), on: false }).unwrap();
    assert_eq!(s.switches, vec![("overhear".to_string(), false)]);
    assert!(s.change(&Command::Who).is_err());
    assert!(s.change(&Command::Hunger(5)).is_err());
    })
}

#[test]
fn a_cast_by_first_name_and_by_id_reach_the_same_person() {
    crate::kept_tests::on_kept(|| {
    let world = genesis_world(1, false).expect("a world");
    let (id, first) = first_person_with_unique_first_name(&world);
    let by_id = Session::new(Scene { cast: id.to_string(), ..Scene::default() }).unwrap();
    let by_name = Session::new(Scene { cast: first, ..Scene::default() }).unwrap();
    assert_eq!(by_id.status(), by_name.status());
    })
}

#[test]
fn a_trait_undone_leaves_the_session_as_it_was() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("Hello.");
    let status = s.status();
    let reply = s.apply("How are you today?");
    let mut t = Session::new(Scene::default()).unwrap();
    t.apply("Hello.");
    t.apply("/trait warmth=95");
    t.apply("/undo");
    assert_eq!(t.status(), status);
    assert_eq!(t.apply("How are you today?"), reply);
    })
}

#[test]
fn a_refused_scene_line_changes_nothing_and_the_next_line_is_answered() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    let status = s.status();
    let log_len = s.log.len();
    let events = s.apply("/cast nobody_like_this");
    assert!(events.iter().any(is_err), "{events:?}");
    assert_eq!(s.status(), status);
    assert_eq!(s.log.len(), log_len);
    let reply = s.apply("Hello.");
    assert!(reply.iter().any(|e| matches!(e, Event::Say { .. })), "{reply:?}");
    })
}

#[test]
fn a_seed_line_rebuilds_the_town_and_says_how_many_replies_changed() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("Hello.");
    let events = s.apply("/seed 2");
    assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.starts_with("rebuilt; "))), "{events:?}");
    assert!(s.status().contains(&Event::Status { key: "seed".into(), value: "2".into() }));
    })
}

#[test]
fn a_mood_is_set_on_the_person_spoken_with_and_survives_a_rebuild() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    assert!(s.apply("/mood irritability=100").contains(&Event::Info("mood set".into())));
    assert_eq!(s.town.sim.tension(s.who).irritability, Unit::from_percent(100));
    s.apply("/trait warmth=50");
    assert_eq!(s.town.sim.tension(s.who).irritability, Unit::from_percent(100));
    })
}

#[test]
fn a_replay_skips_a_line_to_someone_removed_and_says_so() {
    crate::kept_tests::on_kept(|| {
    let world = genesis_world(1, false).expect("a world");
    let smith = world.people.iter().find(|p| p.trade == "smith").unwrap();
    let first = first_name(&smith.name);
    let mut s = Session::new(Scene::default()).unwrap();
    assert!(!s.apply("/add smith").iter().any(is_err));
    s.apply(&format!("/to {first} Hello."));
    let events = s.apply("/remove smith");
    assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.starts_with("replay: /to "))), "{events:?}");
    assert!(!events.iter().any(is_err), "{events:?}");
    })
}

#[test]
fn undo_on_an_empty_log_is_an_error_and_reset_gives_a_new_session_status() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    assert!(s.apply("/undo").contains(&Event::Err("nothing to undo".into())));
    let fresh = Session::new(Scene::default()).unwrap().status();
    s.apply("Hello.");
    assert!(s.apply("/reset").contains(&Event::Info("reset".into())));
    assert_eq!(s.status(), fresh);
    })
}
