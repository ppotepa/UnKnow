use super::*;
use crate::chatlab::session::Session;
use crate::chatlab::scene_of;

/// The lines each scene is asked: greeting, a price, the town and a why.
const ASKED: &str = "Hello.\nDo you have any bread?\nHow much is it?\nWho runs the inn?\n/why\n/wait 30m\n";

/// The state hash and the replies of a session of `scene`.
fn played(scene: &str) -> (u64, String) {
    let mut session = Session::new(scene_of(scene).unwrap()).unwrap();
    let hash = session.town.hash();
    let mut said = String::new();
    for line in ASKED.lines() {
        said.push_str(&format!("{:?}\n", session.apply(line)));
    }
    said.push_str(&format!("{:016x}\n", session.town.hash()));
    (hash, said)
}

/// The first session of a scene builds its town (and keeps a copy of it); the second takes a copy of the kept one. A
/// test runs on a thread of its own, so nothing is kept before the first.
fn a_copy_is_the_town(scene: &str) {
    let anew = played(scene);
    let copy = played(scene);
    assert_eq!(anew, copy, "a copy for {scene:?}");
}

#[test]
fn a_copy_equals_a_town_built_anew_at_the_default_scene_and_in_a_small_town() {
    a_copy_is_the_town("");
    a_copy_is_the_town("/town small\n");
}

#[test]
fn a_copy_equals_a_town_built_anew_in_the_morning() {
    a_copy_is_the_town("/time 08:00\n");
    a_copy_is_the_town("/time 09:00\n");
}

#[test]
fn a_copy_equals_a_town_built_anew_in_the_evening() {
    a_copy_is_the_town("/time 19:00\n");
    a_copy_is_the_town("/time 21:15\n");
}

#[test]
fn a_copy_equals_a_town_built_anew_at_night() {
    a_copy_is_the_town("/time 21:30\n");
    a_copy_is_the_town("/time 23:30\n");
}

#[test]
fn a_copy_equals_a_town_built_anew_with_a_trait_edit() {
    a_copy_is_the_town("/cast host\n/trait gossip=0\n");
    a_copy_is_the_town("/cast keeper\n/trait suspicion=95\n");
}

#[test]
fn a_batch_of_three_scripts_gives_the_bytes_of_three_single_runs() {
    let dir = std::env::temp_dir().join(format!("uknown-batch-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let scripts = [("a", "/cast keeper\nHello.\nDo you have any bread?\n"), ("b", "/cast host\nIs there an inn nearby?\nWhere can I eat?\n"), ("c", "Hello.\n/xyz\n")];
    for (name, text) in scripts {
        std::fs::write(dir.join(format!("{name}.chat")), text).unwrap();
    }
    run(&dir, Options { jobs: 2, fresh: false }).unwrap();
    for (name, text) in scripts {
        let (transcript, refused) = run_script_in("", text, None);
        assert_eq!(std::fs::read_to_string(dir.join(format!("{name}.out"))).unwrap(), transcript, "{name}");
        let table = std::fs::read_to_string(dir.join("batch.tsv")).unwrap();
        assert!(table.lines().any(|l| l.starts_with(&format!("{name}\t{}\t", i32::from(refused)))), "{table}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
