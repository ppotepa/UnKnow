//! Lines said to the default scene: replies, the delivered meaning, the memdir rows and determinism.

use super::*;
use crate::chatlab::session::{Scene, Session};

#[test]
fn a_small_town_posts_a_request_somebody_backs_by_the_second_morning() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("/town small");
    assert!(s.scene.small && s.scene.lines().contains(&"/town small".to_string()));
    s.apply("/wait 22h");
    let backed = s.town.life.requests().iter().any(|r| !r.backers.is_empty());
    assert!(backed, "no request is backed by 08:00 of the second day: {:?}", s.town.life.requests().len());
    let mut lab = Session::new(Scene::default()).unwrap();
    lab.apply("/wait 22h");
    assert!(lab.town.life.requests().is_empty(), "the lab's town has no boar");
    })
}

#[test]
fn hello_to_the_default_scene_gets_a_reply() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    let events = s.apply("Hello.");
    assert!(events.iter().any(|e| matches!(e, Event::Say { .. })), "{events:?}");
    })
}

#[test]
fn the_lab_reports_the_delivered_age_meaning_for_the_current_input() {
    crate::kept_tests::on_kept(|| {
    let mut session = Session::new(Scene::default()).unwrap();
    session.apply("Hello.");
    session.apply("How old are you?");
    let delivered = session.why.as_ref().unwrap().iter()
        .find(|(key, _)| key == "delivered_parts").map(|(_, value)| value).unwrap();
    assert!(delivered.contains(":0 mcl1 Assert") && delivered.contains("Year"), "{delivered}");
    })
}

#[test]
fn a_memdir_gets_a_row_for_each_line_said_and_an_undone_line_loses_its_row() {
    crate::kept_tests::on_kept(|| {
    let dir = std::env::temp_dir().join(format!("uknown-rows-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply(&format!("/memdir {}", dir.display()));
    s.apply("Hello.");
    s.apply("So, what do you do then?");
    let rows = |path: &std::path::Path| -> Vec<String> {
        std::fs::read_to_string(path).unwrap().lines().map(str::to_string).collect()
    };
    let path = dir.join("rows.tsv");
    let both = rows(&path);
    assert_eq!(both.len(), 3, "{both:?}");
    assert_eq!(both[0], crate::chatlab::inspect::ROW_HEAD.join("\t"));
    assert!(both[1].starts_with("Hello.\t") && both[2].starts_with("So, what do you do then?\t"), "{both:?}");
    assert!(both.iter().all(|r| r.split('\t').count() == 9), "{both:?}");
    s.apply("/undo");
    assert_eq!(rows(&path), both[..2].to_vec());
    assert!(s.last_row().is_some_and(|row| row[0] == "Hello."));
    std::fs::remove_dir_all(&dir).ok();
    })
}

#[test]
fn the_same_lines_on_two_new_sessions_give_equal_events() {
    crate::kept_tests::on_kept(|| {
    let lines = ["Hello.", "/wait 30m", "How is the bread today?"];
    let run = || {
        let mut s = Session::new(Scene::default()).unwrap();
        lines.iter().flat_map(|l| s.apply(l)).collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
    })
}
