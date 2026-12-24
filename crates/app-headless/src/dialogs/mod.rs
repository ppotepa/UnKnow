//! The dialogue lab: `uknown-headless dialogs ...` plays suites of scripted conversations with one resident
//! each, in a town of its own, and reports what the thread did (docs/dialogs.md).
//!
//! ```text
//! dialogs --suite FILE [--profile P[,P2]] [--out DIR] [--only NAME] [--verify]
//! dialogs --compare A B            two transcripts, or (with --suite) two profiles
//! dialogs --sample N --seed S [--from FILE,FILE] [--out DIR] [--key FILE]
//! dialogs --generate --intents FILE --seed S --n N [--profile P[,P2]] [--out DIR] [--sample K] [--verify]   (organic.rs)
//! dialogs --invariance --intents FILE --seed S --n N [--profile P] [--out DIR]   (organic.rs: a wrap must not change the answer)
//! ```

pub mod expect;
pub mod gen;
pub mod judge;
#[cfg(test)]
mod lived_measure;
pub mod oracle;
pub mod organic;
pub mod play;
pub mod report;
pub mod scenario;

#[cfg(test)]
mod of_tests;
#[cfg(test)]
mod g7_tests;

use crate::sample_rng::Rng;
use std::io::{Error, Result};
use std::path::{Path, PathBuf};

use crate::{Town, RunSetup};

fn err<T>(s: impl Into<String>) -> Result<T> {
    Err(Error::other(s.into()))
}

/// A town the way `uknown-headless --profile P --seed N` makes it, with the living world on (a conversation
/// needs people) and an optional edit of the generated world. A profile may name features of organic talk
/// after a plus sign (`dev-talk+overhear+episodes`): those are then the ones on, whatever the profile says,
/// so that one feature can be measured against the same profile without it (`docs/dialogs/organic.md`).
pub fn build_town(profile: &str, seed: u64, small: bool, lived: u32, edit: Option<&dyn Fn(&mut world::World)>) -> std::result::Result<Town, String> {
    let io = |e: Error| e.to_string();
    let (profile, features) = match profile.split_once('+') {
        Some((name, list)) => (name, Some(list.replace('+', ","))),
        None => (profile, None),
    };
    let mut args = town::profile::expand(&["--profile".to_string(), profile.to_string()], "dev", town::profile::Binary::Headless)?;
    let organic = match (features, crate::run_options::take_word(&mut args, "--organic").map_err(io)?) {
        (Some(list), _) | (None, Some(list)) => town::features::Organic::parse(&list)?,
        (None, None) => town::features::Organic::default(),
    };
    let leader_word = crate::run_options::take_word(&mut args, "--leader").map_err(io)?;
    let leader_kind = crate::leader_run::parse_kind(leader_word.as_deref())?;
    let memory = crate::run_options::take_word(&mut args, "--memory").map_err(io)?.as_deref() == Some("on");
    let nested = crate::run_options::on_off(crate::run_options::take_word(&mut args, "--nested").map_err(io)?.as_deref(), "--nested").map_err(io)?;
    let (will, learn) = (crate::run_options::take_word(&mut args, "--will").map_err(io)?, crate::run_options::take_word(&mut args, "--learn").map_err(io)?);
    let minds = crate::run_options::minds_config(will.as_deref(), learn.as_deref()).map_err(io)?;
    let affect = crate::run_options::affect_model_flag(crate::run_options::take_word(&mut args, "--affect").map_err(io)?.as_deref()).map_err(io)?;
    let speech = match crate::run_options::take_word(&mut args, "--speech").map_err(io)?.as_deref() {
        None => town::organic::SpeechMode::Old,
        Some(w) => town::organic::SpeechMode::parse(w).ok_or("unknown --speech")?,
    };
    let params = if small { world::Params { seed, size: 44, people: 16, ..world::Params::default() } } else { world::Params { seed, ..world::Params::default() } };
    let setup = RunSetup { days: 1, capture_choices: false, group_conversations: false, minds, middle: false, lived };
    let mut town = Town::start_edited(&params, crate::journal::Journal::off(), None, None, None, setup, edit).map_err(io)?;
    if affect {
        town.enable_affect();
    }
    town.enable_living();
    if speech == town::organic::SpeechMode::Organic {
        town.enable_organic_speech();
    }
    if memory {
        town.enable_memory();
    }
    if nested {
        town.life.set_nested(true);
    }
    town.life.set_organic(organic);
    if let Some(k) = leader_kind {
        town.enable_leader(k, None);
    }
    Ok(town)
}

/// Plays and judges every scenario of a suite on a profile.
pub fn run_suite(suite: &scenario::Suite, profile_override: Option<&str>, only: Option<&str>) -> std::result::Result<Vec<play::Played>, String> {
    let mut out = Vec::new();
    for sc in suite.scenarios.iter().filter(|s| only.is_none_or(|o| s.name.contains(o))) {
        let profile = profile_override.map(str::to_string).or_else(|| sc.profile.clone()).unwrap_or_else(|| "dev-talk".to_string());
        let mut p = play::play(sc, &profile)?;
        judge::judge(&mut p);
        out.push(p);
    }
    Ok(out)
}

fn take(args: &mut Vec<String>, flag: &str) -> Result<Option<String>> {
    crate::run_options::take_word(args, flag)
}

fn read_transcript(path: &str) -> Result<report::Parsed> {
    Ok(report::parse(&std::fs::read_to_string(path)?))
}

fn compare(a: &report::Parsed, b: &report::Parsed, na: &str, nb: &str) -> String {
    use std::fmt::Write;
    let mut o = String::new();
    let _ = writeln!(o, "compare\nA: {na} (suite {}, profile {})\nB: {nb} (suite {}, profile {})", a.suite, a.profile, b.suite, b.profile);
    let mut same = 0;
    let mut different = Vec::new();
    for ea in &a.exchanges {
        match b.exchanges.iter().find(|e| e.scenario == ea.scenario && e.turn == ea.turn) {
            Some(eb) if eb.answer == ea.answer && eb.line == ea.line => same += 1,
            Some(eb) => different.push((ea, eb)),
            None => {}
        }
    }
    let _ = writeln!(o, "\n== exchanges: {same} the same, {} differ", different.len());
    for (ea, eb) in &different {
        let _ = writeln!(o, "{} turn {}: you {}\n  A: {}\n  B: {}", ea.scenario, ea.turn, ea.line, ea.answer, eb.answer);
        if ea.flags != eb.flags {
            let _ = writeln!(o, "  flags A: {}\n  flags B: {}", ea.flags, eb.flags);
        }
    }
    let _ = writeln!(o, "\n== indicator table: cells that differ (scenario: indicator A -> B)");
    let head = ["a", "b", "c", "d", "e", "f", "g"];
    let mut n = 0;
    for (name, ra) in &a.table {
        if let Some((_, rb)) = b.table.iter().find(|(m, _)| m == name) {
            for (i, (x, y)) in ra.iter().zip(rb).enumerate() {
                if x != y {
                    n += 1;
                    let _ = writeln!(o, "{name}: {} {x} -> {y}", head.get(i).unwrap_or(&"?"));
                }
            }
        }
    }
    let _ = writeln!(o, "{n} cells differ");
    let _ = writeln!(o, "\n== cracks: A {}  B {}", a.cracks.len(), b.cracks.len());
    o
}

/// Blind sample: `n` exchanges out of the transcripts, no profile and no indicators shown; the key is returned apart.
pub fn sample(files: &[(String, report::Parsed)], n: usize, seed: u64) -> (String, String) {
    let mut all: Vec<(usize, usize)> = Vec::new();
    for (fi, (_, p)) in files.iter().enumerate() {
        for (ei, e) in p.exchanges.iter().enumerate() {
            if !e.line.is_empty() && !e.answer.is_empty() {
                all.push((fi, ei));
            }
        }
    }
    let mut rng = Rng(seed);
    for i in (1..all.len()).rev() {
        let j = rng.below(i + 1);
        all.swap(i, j);
    }
    all.truncate(n);
    let (mut show, mut key) = (String::new(), format!("sample key (seed {seed})\nnumber\tfile\tprofile\tscenario\tturn\tflags\n"));
    show.push_str("Dialog sample: grade each exchange as natural, artificial or cut off. Nothing here says where it came from.\n");
    for (k, (fi, ei)) in all.iter().enumerate() {
        let (path, p) = &files[*fi];
        let e = &p.exchanges[*ei];
        show.push_str(&format!("\n### {}\n", k + 1));
        let before: Vec<&report::Exchange> = p.exchanges[..*ei].iter().rev().filter(|x| x.scenario == e.scenario && !x.line.is_empty()).take(2).collect();
        for x in before.iter().rev() {
            show.push_str(&format!("(before) You: {}\n(before) Resident: {}\n", x.line, if x.answer.is_empty() { "(nothing)" } else { &x.answer }));
        }
        show.push_str(&format!("You: {}\nResident: {}\ngrade (natural / artificial / cut off): \n", e.line, e.answer));
        key.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\n", k + 1, path, p.profile, e.scenario, e.turn, e.flags));
    }
    (show, key)
}

fn stem(path: &str) -> String {
    Path::new(path).file_stem().map_or("suite".to_string(), |s| s.to_string_lossy().to_string())
}

fn write(dir: &Path, name: &str, text: &str) -> Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let p = dir.join(name);
    std::fs::write(&p, text)?;
    Ok(p)
}

pub fn main(mut args: Vec<String>) -> Result<()> {
    if args.iter().any(|a| a == "--generate") {
        args.retain(|a| a != "--generate");
        return organic::main(args);
    }
    if args.iter().any(|a| a == "--invariance") {
        args.retain(|a| a != "--invariance");
        return organic::invariance(args);
    }
    let out_dir = PathBuf::from(take(&mut args, "--out")?.unwrap_or_else(|| "dialogs-out".into()));
    let profile = take(&mut args, "--profile")?;
    let only = take(&mut args, "--only")?;
    let verify = args.iter().any(|a| a == "--verify");
    args.retain(|a| a != "--verify");
    if let Some(n) = take(&mut args, "--sample")? {
        let n: usize = n.parse().map_err(|_| Error::other("--sample needs a count"))?;
        let seed: u64 = take(&mut args, "--seed")?.map_or(Ok(1), |s| s.parse()).map_err(|_| Error::other("--seed needs a number"))?;
        let from = take(&mut args, "--from")?;
        let key_path = take(&mut args, "--key")?;
        let paths: Vec<String> = match from {
            Some(f) => f.split(',').map(str::to_string).collect(),
            None => {
                let mut v: Vec<String> = std::fs::read_dir(&out_dir)?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".transcript.txt")).map(|p| p.to_string_lossy().to_string()).collect();
                v.sort();
                v
            }
        };
        if paths.is_empty() {
            return err(format!("no transcripts in {}; run --suite first or give --from", out_dir.display()));
        }
        let files: Vec<(String, report::Parsed)> = paths.iter().map(|p| read_transcript(p).map(|t| (p.clone(), t))).collect::<Result<_>>()?;
        let (show, key) = sample(&files, n, seed);
        let kp = key_path.map(PathBuf::from).unwrap_or_else(|| out_dir.join(format!("sample-{seed}.key.txt")));
        if let Some(d) = kp.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(&kp, key)?;
        print!("{show}");
        eprintln!("key written to {}", kp.display());
        return Ok(());
    }
    if let Some(a) = take(&mut args, "--compare")? {
        let b = if args.is_empty() { return err("--compare needs two things: A B") } else { args.remove(0) };
        if Path::new(&a).is_file() && Path::new(&b).is_file() {
            print!("{}", compare(&read_transcript(&a)?, &read_transcript(&b)?, &a, &b));
            return Ok(());
        }
        let Some(suite_path) = take(&mut args, "--suite")? else { return err("--compare PROFILE_A PROFILE_B needs --suite FILE; two files compare as they are") };
        let suite = load(&suite_path)?;
        let ta = report::transcript(&suite.name, &a, &run_suite(&suite, Some(&a), only.as_deref()).map_err(Error::other)?);
        let tb = report::transcript(&suite.name, &b, &run_suite(&suite, Some(&b), only.as_deref()).map_err(Error::other)?);
        print!("{}", compare(&report::parse(&ta), &report::parse(&tb), &a, &b));
        return Ok(());
    }
    let Some(suite_path) = take(&mut args, "--suite")? else {
        return err("usage: dialogs --suite FILE [--profile P[,P2]] [--out DIR] [--only NAME] [--verify] | --compare A B | --sample N --seed S [--from FILES]");
    };
    let suite = load(&suite_path)?;
    let profiles: Vec<String> = match profile {
        Some(p) => p.split(',').map(str::to_string).collect(),
        None => vec![String::new()],
    };
    for prof in &profiles {
        let over = Some(prof.as_str()).filter(|p| !p.is_empty());
        let plays = run_suite(&suite, over, only.as_deref()).map_err(Error::other)?;
        let label = over.map(str::to_string).unwrap_or_else(|| plays.first().map_or("dev-talk".into(), |p| p.profile.clone()));
        let text = report::transcript(&suite.name, &label, &plays);
        if verify {
            let again = report::transcript(&suite.name, &label, &run_suite(&suite, over, only.as_deref()).map_err(Error::other)?);
            if again != text {
                return err(format!("not deterministic: two runs of {} on {label} differ", suite.name));
            }
            eprintln!("{} on {label}: the second run is the same text", suite.name);
        }
        let t = write(&out_dir, &format!("{}.{label}.transcript.txt", suite.name), &text)?;
        let d = write(&out_dir, &format!("{}.{label}.dialogue.txt", suite.name), &report::dialogue(&suite.name, &label, &plays))?;
        let cracks = text.lines().filter(|l| l.starts_with("crack\t")).count();
        println!("{} on {label}: {} scenarios, {} turns, {cracks} cracked cells\n  {}\n  {}", suite.name, plays.len(), plays.iter().map(|p| p.turns.len()).sum::<usize>(), t.display(), d.display());
        let expected = format!("{}.expect.txt", suite_path.strip_suffix(".txt").unwrap_or(&suite_path));
        if Path::new(&expected).is_file() {
            let mut rows = expect::parse(&std::fs::read_to_string(&expected)?).map_err(|e| Error::other(format!("{expected}: {e}")))?;
            // `--only` plays a part of the suite: the rows of the others are not asked.
            rows.retain(|r| only.is_none() || plays.iter().any(|p| p.scenario.name == r.scenario));
            let (checks, failures) = expect::check(&rows, &plays);
            println!("expectations: {} rows, checks: {checks}, failed: {}", rows.len(), failures.len());
            for failure in failures {
                println!("{failure}");
            }
        }
    }
    Ok(())
}

fn load(path: &str) -> Result<scenario::Suite> {
    let text = std::fs::read_to_string(path)?;
    scenario::parse_suite(&stem(path), &text).map_err(|e| Error::other(format!("{path}: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const THREE: &str = "scenario a-greet\nresident role keeper\nsay Good morning.\nsay How are you today?\n\
scenario b-thread\nresident role keeper\nsay Do you have bread?\nfollow How much is it?\n\
scenario c-memory\nresident role host\ntell My name is Ada.\nwait 15m\nsay Do you know my name?\n";

    #[test]
    fn three_scenarios_play_the_same_twice_and_each_line_waits_for_its_reply() {
        let suite = scenario::parse_suite("three", THREE).unwrap();
        let run = || report::transcript("three", "dev-talk", &run_suite(&suite, None, None).unwrap());
        let (a, b) = (run(), run());
        assert_eq!(a, b, "two runs of the same suite must give the same text");
        let parsed = report::parse(&a);
        assert_eq!(parsed.table.len(), 3);
        // Strictly sequential: every line that was said has its answer (or a logged NO REPLY) before the next line.
        assert!(a.matches("   you").count() == 6);
        assert!(a.matches("   answer: ").count() >= 6, "{a}");
        assert!(a.contains("  carries: ") && a.contains("  beliefs: "), "the header describes the resident");
        let blind = sample(&[("three".into(), parsed)], 3, 7);
        assert!(!blind.0.contains("dev-talk") && !blind.0.contains("flags") && blind.1.contains("dev-talk"));
    }

    #[test]
    fn and_you_after_how_are_you_is_not_a_crack_but_without_it_still_is() {
        let andyou = "scenario thread-andyou\nresident role keeper\nsay How are you today?\nsay I am fine, thank you.\nfollow And you?\n";
        let suite = scenario::parse_suite("andyou", andyou).unwrap();
        let plays = run_suite(&suite, None, None).unwrap();
        assert_eq!(plays[0].turns[2].cells[0], judge::Cell::Ok);
        let plain = "scenario thread-plain\nresident role keeper\nsay Hello.\nfollow And you?\n";
        let suite = scenario::parse_suite("plain", plain).unwrap();
        let plays = run_suite(&suite, None, None).unwrap();
        assert!(plays[0].turns[1].cells[0].is_crack(), "no how-are-you was asked: the rule must not hide the crack");
    }

    #[test]
    fn a_repair_question_about_an_unknown_word_is_not_an_e_crack() {
        let text = "scenario unknown-trade\nresident role host\nsay I am a smith.\nsay I am a cook.\n";
        let suite = scenario::parse_suite("unknown", text).unwrap();
        let plays = run_suite(&suite, None, None).unwrap();
        let first = &plays[0].turns[0];
        assert!(!first.cells[4].is_crack(), "the repair question is not a reader fault");
        assert_eq!(first.answers[0].text, "What do you mean?");
        assert_eq!(plays[0].turns[1].answers[0].text, "Where do you work?");
    }

    #[test]
    fn a_sleeping_resident_at_night_is_not_a_g_crack_and_the_shop_at_dusk_answers() {
        let night = "scenario night-asleep\nresident role keeper\ntime 23:30\nsay Good evening.\n";
        let suite = scenario::parse_suite("night", night).unwrap();
        let plays = run_suite(&suite, None, None).unwrap();
        assert_eq!(plays[0].turns[0].cells[6], judge::Cell::Na);
        let text = report::transcript("night", "dev-talk", &plays);
        assert!(!text.contains("crack\tnight-asleep"), "{text}");
        let shop = "scenario refuse-shop\nresident role keeper\ntime 21:30\nsay Open the shop for me.\nfollow Why not?\n";
        let suite = scenario::parse_suite("shop", shop).unwrap();
        let plays = run_suite(&suite, None, None).unwrap();
        assert_eq!(plays[0].turns[0].cells[6], judge::Cell::Ok);
        assert!(plays[0].turns[0].answers.first().is_some());
    }
}
