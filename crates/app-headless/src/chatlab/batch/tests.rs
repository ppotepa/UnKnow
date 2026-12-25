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

/// A session on a town built anew, and one on a copy of a town that another thread has built, are the same. Each runs on
/// a thread of its own, so that nothing of the one is left for the other.
fn a_copy_is_the_town(scene: &str) {
    let on_a_new_thread = |fresh: bool| {
        let scene = scene.to_string();
        let run = move || {
            play::set_fresh(fresh);
            (played(&scene), play::counts())
        };
        std::thread::Builder::new().stack_size(16 << 20).spawn(run).unwrap()
    };
    let (anew, kept) = (on_a_new_thread(true), on_a_new_thread(false));
    let ((anew, built), (first, _)) = (anew.join().unwrap(), kept.join().unwrap());
    let (copy, copied) = on_a_new_thread(false).join().unwrap();
    assert_eq!((built.built, built.copied), (1, 0), "a fresh session of {scene:?} builds");
    assert_eq!((copied.built, copied.copied, copied.refused), (0, 1, None), "a later session of {scene:?} copies");
    assert_eq!(anew, copy, "a copy for {scene:?}");
    assert_eq!(anew, first, "the first copy for {scene:?}");
}

#[test]
fn a_copy_equals_a_town_built_anew_at_the_default_scene_and_in_a_small_town() {
    a_copy_is_the_town("");
    a_copy_is_the_town("/town small\n");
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

/// Empty grammars, so that the lines of a script are read by what is left: texts that load and change the reading.
fn empty_grammar(dir: &std::path::Path) -> std::path::PathBuf {
    let lang = dir.join("lang");
    std::fs::create_dir_all(&lang).unwrap();
    for name in ["grammar.txt", "turns.txt", "turns-meaning.txt", "questions.txt"] {
        std::fs::write(lang.join(name), "").unwrap();
    }
    lang
}

/// What a script gives run alone, on a thread of its own.
fn alone(script: String) -> String {
    std::thread::Builder::new().stack_size(16 << 20).spawn(move || run_script_in("", &script, None).0).unwrap().join().unwrap()
}

/// The script after one that loads a grammar, both behind the scene lines `town`.
fn a_loaded_grammar_is_left_behind(town: &str) {
    let dir = std::env::temp_dir().join(format!("uknown-batch-lang-{}-{}", std::process::id(), town.len()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let lang = empty_grammar(&dir);
    let asked = format!("{town}Who owns The Ember Plow?\nWhat was your answer?\nLet's trade.\nWhy not?\n");
    let loaded = format!("{town}/lang {}\n{}", lang.display(), &asked[town.len()..]);
    std::fs::write(dir.join("a.chat"), &loaded).unwrap();
    std::fs::write(dir.join("b.chat"), &asked).unwrap();
    run(&dir, Options { jobs: 1, fresh: false }).unwrap();
    let out = |name: &str| std::fs::read_to_string(dir.join(format!("{name}.out"))).unwrap();
    let plain = alone(asked.clone());
    assert_eq!(out("a"), alone(loaded.clone()), "the script that loads");
    assert_eq!(out("b"), plain, "the script after it");
    // The load is one that shows: without it the script after could not tell.
    assert!(!out("a").ends_with(&plain[plain.find("> Who owns").unwrap()..]), "{}", out("a"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Leaves out the town of the game's full size: `slow::` runs it.
#[test]
fn a_script_that_loads_a_grammar_leaves_the_next_one_as_a_run_of_its_own_in_a_small_town() {
    a_loaded_grammar_is_left_behind("/town small\n");
}

#[test]
fn a_reset_after_a_loaded_grammar_builds_under_it() {
    let dir = std::env::temp_dir().join(format!("uknown-reset-lang-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let lang = empty_grammar(&dir);
    let mut session = Session::new(scene_of("").unwrap()).unwrap();
    let first = play::counts();
    session.apply("/reset");
    let before = play::counts();
    assert_eq!((before.built - first.built, before.copied - first.copied), (0, 1), "a reset takes a copy");
    session.apply(&format!("/lang {}", lang.display()));
    session.apply("/reset");
    let loaded = play::counts();
    assert_eq!((loaded.built - before.built, loaded.copied - before.copied), (1, 0), "a reset under another grammar builds anew");
    session.apply("/reset");
    let again = play::counts();
    assert_eq!((again.built - loaded.built, again.copied - loaded.copied), (1, 0), "and again: a thread that loaded a grammar keeps no town");
    assert_eq!(again.refused, None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Long by design (decision 309): each scene is built anew to be compared with its copy.
mod slow {
    use super::*;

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
    fn a_script_that_loads_a_grammar_leaves_the_next_one_as_a_run_of_its_own() {
        a_loaded_grammar_is_left_behind("");
    }
}
