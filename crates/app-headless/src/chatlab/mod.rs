//! The engine of the chat lab (`talk`, docs/lingua.md section 17): one line of text becomes a command,
//! and a session is the list of lines that changed the town.

pub mod batch;
pub mod command;
pub mod files;
pub mod inspect;
pub mod protocol;
pub mod session;

use std::io::Write;

use command::{parse, Class};
use session::{Event, Scene, Session};

const USAGE: &str = "usage: uknown-headless chat [--scene FILE] [--memdir DIR] --script FILE\n       uknown-headless chat --serve [--scene FILE] [--memdir DIR]\n       uknown-headless chat --batch DIR [--jobs N] [--fresh]";

/// `uknown-headless chat [--scene FILE] --script FILE`, or `chat --serve [--scene FILE]` for the screen.
pub fn main(mut args: Vec<String>) -> std::io::Result<()> {
    if let Some(dir) = take(&mut args, "--batch") {
        let jobs = take(&mut args, "--jobs").and_then(|j| j.parse().ok()).unwrap_or(1);
        let fresh = args.iter().any(|a| a == "--fresh");
        args.retain(|a| a != "--fresh");
        if !args.is_empty() {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
        return batch::run(std::path::Path::new(&dir), batch::Options { jobs, fresh });
    }
    let serve = args.iter().any(|a| a == "--serve");
    args.retain(|a| a != "--serve");
    let memdir = take(&mut args, "--memdir");
    if serve {
        let scene_path = take(&mut args, "--scene");
        if !args.is_empty() {
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
        return serve_main(scene_path, memdir);
    }
    let scene_path = take(&mut args, "--scene");
    let script_path = take(&mut args, "--script");
    let Some(script_path) = script_path.filter(|_| args.is_empty()) else {
        eprintln!("{USAGE}");
        std::process::exit(2);
    };
    let scene_text = match scene_path {
        Some(path) => std::fs::read_to_string(path)?,
        None => String::new(),
    };
    let script_text = std::fs::read_to_string(script_path)?;
    let (transcript, refused) = run_script_in(&scene_text, &script_text, memdir.as_deref());
    print!("{transcript}");
    std::io::Write::flush(&mut std::io::stdout())?;
    if refused {
        std::process::exit(1);
    }
    Ok(())
}

/// Serves the screen's protocol on standard input and output. A session that cannot be built is answered with
/// `err` and `done`, and the exit code is 1.
fn serve_main(scene_path: Option<String>, memdir: Option<String>) -> std::io::Result<()> {
    let built = match scene_path {
        Some(path) => std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}")).and_then(|text| scene_of(&text)),
        None => Ok(Scene::default()),
    }
    .and_then(Session::new);
    match built {
        Ok(mut session) => {
            session.memdir = memdir.map(std::path::PathBuf::from);
            protocol::serve(&mut session, std::io::stdin().lock(), std::io::stdout().lock())
        }
        Err(reason) => {
            let mut out = std::io::stdout().lock();
            writeln!(out, "{}", protocol::line(&Event::Err(reason)))?;
            writeln!(out, "done")?;
            out.flush()?;
            std::process::exit(1);
        }
    }
}

/// The scene a scene file makes: only scene lines, folded in order.
fn scene_of(text: &str) -> Result<Scene, String> {
    let mut scene = Scene::default();
    for (n, raw) in text.lines().enumerate() {
        fold_scene(&mut scene, raw).map_err(|e| format!("scene line {}: {e}", n + 1))?;
    }
    Ok(scene)
}

/// Runs the lines of a script on a scene's lines; returns the transcript and whether any line was refused.
#[cfg(test)]
pub fn run_script(scene_text: &str, script_text: &str) -> (String, bool) {
    run_script_in(scene_text, script_text, None)
}

/// The same, writing a memory file per person into `memdir` after every applied line.
pub fn run_script_in(scene_text: &str, script_text: &str, memdir: Option<&str>) -> (String, bool) {
    let mut out = String::new();
    let mut scene = Scene::default();
    for (n, raw) in scene_text.lines().enumerate() {
        if let Err(e) = fold_scene(&mut scene, raw) {
            out.push_str(&format!("error: scene line {}: {e}\n", n + 1));
            return (out, true);
        }
    }
    let mut session: Option<Session> = None;
    let mut refused = false;
    for raw in script_text.lines() {
        let line = raw.trim();
        let command = match parse(line) {
            Ok(None) => continue,
            Ok(Some(c)) => c,
            Err(e) => {
                out.push_str(&format!("> {line}\nerror: {e}\n"));
                refused = true;
                continue;
            }
        };
        out.push_str(&format!("> {line}\n"));
        if session.is_none() && command.class() == Class::Scene {
            if let Err(e) = scene.change(&command) {
                out.push_str(&format!("error: {e}\n"));
                refused = true;
            }
            continue;
        }
        if session.is_none() {
            match Session::new(scene.clone()) {
                Ok(mut s) => {
                    s.memdir = memdir.map(std::path::PathBuf::from);
                    session = Some(s);
                }
                Err(e) => {
                    out.push_str(&format!("error: {e}\n"));
                    return (out, true);
                }
            }
        }
        let events = session.as_mut().map(|s| s.apply(line)).unwrap_or_default();
        for event in &events {
            refused |= matches!(event, Event::Err(_));
            out.push_str(&show(event));
        }
    }
    (out, refused)
}

/// Folds one line of a scene file; only scene lines are allowed there.
fn fold_scene(scene: &mut Scene, raw: &str) -> Result<(), String> {
    match parse(raw.trim())? {
        None => Ok(()),
        Some(c) if c.class() == Class::Scene => scene.change(&c),
        Some(_) => Err(format!("not a scene line: {}", raw.trim())),
    }
}

/// One event as the transcript shows it.
fn show(event: &Event) -> String {
    match event {
        Event::Say { who, text } => format!("{who}: {text}\n"),
        Event::Info(text) => format!("  (info) {text}\n"),
        Event::Err(text) => format!("error: {text}\n"),
        Event::Why { key, value } | Event::Status { key, value } => format!("  {key}: {value}\n"),
        Event::Cmd { name, args, help } => format!("  {name} {args}: {help}\n"),
        Event::Opt { key, value, choices } => format!("  {key}: {value} [{}]\n", choices.join(",")),
        Event::Choice { value, label } => format!("  {value}: {label}\n"),
    }
}

/// Removes a flag and its value from the arguments; None when the flag is not there or has no value.
fn take(args: &mut Vec<String>, flag: &str) -> Option<String> {
    let at = args.iter().position(|a| a == flag)?;
    args.remove(at);
    (at < args.len()).then(|| args.remove(at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_says_hello_and_no_line_is_refused() {
        crate::kept_tests::on_kept(|| {
        let (transcript, refused) = run_script("# a scene\n/seed 1\n", "# a comment\nHello.\n");
        assert!(transcript.contains("> Hello."), "{transcript}");
        assert!(!refused, "{transcript}");
        })
    }

    #[test]
    fn a_meal_at_the_inn_keeps_the_food_and_location_in_the_question() {
        crate::kept_tests::on_kept(|| {
        let (words, refused) = run_script("/seed 42\n/cast host\n",
            "Is there an inn nearby?\nWhere can I sleep?\nA bed tonight?\nWhere can I eat?\nFood at the inn?\n/why\nThanks for your time.\n/why\n");
        assert!(!refused && !words.contains("(info) no reply"), "{words}");
        let after = words.split_once("> Food at the inn?").unwrap().1;
        assert!(after.contains("Ev Eat agent:n1 theme:n2 place:n3") && after.contains("D Food") && after.contains("D Inn given"), "{after}");
        assert!(words.contains("The Quiet Hound tonight.") && after.contains("a meal at The Quiet Hound."), "{words}");
        // The thanks is answered by its meaning (the speaker aided the addressee), whichever words the wording gives it.
        assert!(after.contains("reply: mcl1 Exclaim sp:speaker ad:addressee c:Sure s:None | n0 Ev Aid agent:n1 recipient:n2"), "{after}");
        assert_eq!(after.matches("change: none").count(), 2, "{after}");
        })
    }

    #[test]
    fn coworkers_need_a_current_site_even_when_the_forge_is_near() {
        crate::kept_tests::on_kept(|| {
        let script = "What do you do?\nWho works here?\nAnyone else working?\n/why\n";
        let (inside, refused) = run_script("/seed 2\n/time 09:55\n/cast smith\n", script);
        assert!(!refused && inside.contains("Paric Venner is working here too."), "{inside}");
        let (outside, refused) = run_script("/seed 2\n/time 10:05\n/cast smith\n", script);
        assert!(!refused && outside.contains("Which place do you mean?") && outside.contains("reply: mcl1 Clarify"), "{outside}");
        })
    }

    #[test]
    fn named_owner_and_manager_questions_bind_the_same_site_for_hours() {
        crate::kept_tests::on_kept(|| {
        let (words, refused) = run_script("/seed 1\n/cast keeper\n",
            "Who runs Sarner Goods?\nWho owns Sarner Goods?\nWhen does it open?\nWho runs The Ember Plow?\n/why\n");
        // The one asked keeps the shop; the clerks who work in it do not own it.
        assert!(!refused && words.matches("I own Sarner Goods.").count() == 2, "{words}");
        assert!(words.contains("Sarner Goods opens at 7:00.") && !words.contains("Brantham owns"), "{words}");
        // The keeper does not know the host of the inn, and does not name the cook in the host's place.
        assert!(words.contains("don't know who owns") && words.contains("names The Ember Plow"), "{words}");
        })
    }

    #[test]
    fn named_hours_a_supervisor_and_meeting_a_person_keep_their_own_meanings() {
        crate::kept_tests::on_kept(|| {
        let (words, refused) = run_script("/seed 1\n/cast keeper\n",
            "Who runs this shop?\nWho is your boss?\nWhat time does Sarner Goods open?\nIs it open tonight?\n/why\n");
        assert!(!refused && words.contains("shopkeeper at Sarner Goods") && words.contains("who my boss is"), "{words}");
        assert!(words.contains("Sarner Goods opens at 7:00.") && words.contains("Sarner Goods is shut at night"), "{words}");
        let (words, refused) = run_script("/seed 1\n/cast smith\n",
            "Who is Wina?\nHave you met Wina Drayley?\nDid you meet Wina yesterday?\n/why\n");
        assert!(!refused && words.contains("know Wina Drayley.") && words.contains("I don't remember that."), "{words}");
        assert!(words.contains("change: none"), "{words}");
        })
    }

    #[test]
    fn an_unknown_command_is_refused_in_the_transcript() {
        crate::kept_tests::on_kept(|| {
        let (transcript, refused) = run_script("", "/xyz\n");
        assert!(refused);
        assert!(transcript.contains("error: unknown command /xyz"), "{transcript}");
        })
    }
    #[test]
    fn a_memdir_gets_a_file_per_person_whose_records_parse_back_and_mem_lists_a_talk_and_a_move() {
        crate::kept_tests::on_kept(|| {
        let dir = std::env::temp_dir().join(format!("uknown-memdir-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (transcript, refused) = run_script_in("", "Hello.\nHow much is the bread?\n/mem\n", dir.to_str());
        assert!(!refused, "{transcript}");
        let mem: Vec<&str> = transcript.lines().filter(|l| l.starts_with("  (info) ")).map(|l| &l[9..]).collect();
        assert!(mem.iter().any(|l| l.starts_with("talk ") && l.contains(" did ")), "{transcript}");
        assert!(mem.iter().any(|l| l.starts_with("move ") && l.contains(" heard ")), "{transcript}");
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "mem")).collect();
        files.sort();
        assert!(!files.is_empty(), "no file in {dir:?}");
        let mut records = 0;
        for path in &files {
            let text = std::fs::read_to_string(path).unwrap();
            assert!(text.starts_with("UK-MEMFILE-1|"), "{path:?}: {text}");
            let mut loaded = town::memory::Memory::new();
            let who = loaded.load(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"));
            assert_eq!(loaded.of(who).len(), text.lines().count() - 1);
            assert_eq!(loaded.file(who, text.lines().next().unwrap().split('|').nth(2).unwrap(), text.lines().next().unwrap().split('|').nth(3).unwrap().parse().unwrap()), text);
            records += loaded.of(who).len();
        }
        assert!(records >= 3, "{records}");
        let _ = std::fs::remove_dir_all(&dir);
        })
    }

    #[test]
    fn after_a_line_that_draws_a_question_no_prompt_comes_before_the_next_line() {
        crate::kept_tests::on_kept(|| {
        let (transcript, _) = run_script("", "Hello.\nDo you like it?\n/wait 20m\n");
        let (before, after) = transcript.split_once("> /wait 20m").unwrap();
        assert!(before.contains("Wina: Which one?"), "{transcript}");
        assert!(!before.contains("Well?"), "{transcript}");
        assert!(after.contains("Well?") && after.contains("Never mind."), "/wait lets them come: {transcript}");
        })
    }
}
