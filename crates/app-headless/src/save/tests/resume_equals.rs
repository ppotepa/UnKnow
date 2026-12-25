//! Resuming from a save reaches the same world as the uninterrupted run, in every scenario and option.

use town::living::Without;

use super::*;
use crate::save::codec::Save;
use crate::save::replay::resume;
use crate::save::Session;

/// The uninterrupted run: every input in order, then on to `end`.
fn straight(p: &Params, o: &Options, inputs: &[Cmd], end: u64) -> (u64, Vec<String>) {
    let mut s = Session::new(p, o, false).unwrap();
    for c in inputs {
        s.input(c.clone());
    }
    s.advance_to(end);
    (s.town.hash(), s.events())
}

/// Runs to `when`, saves to a file, reads it back, resumes, runs the rest of the inputs and
/// on to `end`; the result is the resumed run's final hash and events, and the save's text.
fn through_a_file(p: &Params, o: &Options, inputs: &[Cmd], when: u64, end: u64, name: &str) -> (u64, Vec<String>, String) {
    let mut a = Session::new(p, o, false).unwrap();
    for c in inputs.iter().filter(|c| c.due() <= when) {
        a.input(c.clone());
    }
    a.advance_to(when);
    let text = a.save().encode();
    let dir = std::path::Path::new("D:/Temp/lw-save");
    let file = if dir.exists() { dir.join(name) } else { std::env::temp_dir().join(name) };
    let _ = std::fs::remove_file(&file);
    std::fs::write(&file, &text).unwrap();
    let read = std::fs::read_to_string(&file).unwrap();
    let _ = std::fs::remove_file(&file);
    let mut b = resume(&Save::decode(&read).unwrap(), false).unwrap();
    for c in inputs.iter().filter(|c| c.due() > when) {
        b.input(c.clone());
    }
    b.advance_to(end);
    (b.town.hash(), b.events(), text)
}

/// The straight run and the one through a file are independent, and run at once (decision 309).
fn same_as_uninterrupted(p: &Params, o: &Options, inputs: &[Cmd], when: u64, end: u64, name: &str) {
    let ((hash, events), (rhash, revents, _)) = std::thread::scope(|scope| {
        let whole = scope.spawn(|| straight(p, o, inputs, end));
        let resumed = through_a_file(p, o, inputs, when, end, name);
        (whole.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)), resumed)
    });
    assert_eq!(rhash, hash, "{name}: final hash");
    assert_eq!(revents, events, "{name}: ordered printed events");
}

#[test]
fn save_at_an_idle_boundary_resumes_to_the_same_world() {
    for (seed, o) in [(3, opts("rules", "off", false, false)), (4, opts("rules", "off", true, false))] {
        same_as_uninterrupted(&params(seed, Scenario::Town), &o, &[], at(2, 6, 0, 0), at(5, 6, 0, 0), "idle.save");
    }
    let mut o = opts("rules", "off", false, false);
    o.group = true;
    same_as_uninterrupted(&params(5, Scenario::Town), &o, &[], at(2, 6, 0, 0), at(4, 6, 0, 0), "group.save");
}

#[test]
fn save_in_the_middle_of_a_conversation_resumes_to_the_same_world() {
    let o = opts("rules", "off", false, true);
    let mut found = 0;
    for seed in 1..=12u64 {
        for (h, m) in [(7, 30), (12, 0), (19, 30)] {
            let p = params(seed, Scenario::Town);
            // Who is in the inn (where the visitor starts) at that time, to be spoken to.
            let mut look = Session::new(&p, &o, false).unwrap();
            look.advance_to(at(0, h, m, 0));
            let tavern = look.town.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id);
            let Some(who) = look.town.sim.bodies().iter().position(|b| b.inside().is_some() && b.inside() == tavern) else { continue };
            let name = look.town.sim.world().people[who].name.clone();
            let inputs = vec![
                say(at(0, h, m, 0), Some(&name), "Good day. Do you have any bread?"),
                say(at(0, h, m, 30), Some(&name), "Would you sell me a loaf?"),
                say(at(0, h + 1, m, 0), None, "Thank you, friends."),
            ];
            // One second after the first line: a reply is waiting for its deadline.
            let when = at(0, h, m, 1);
            let mut probe = Session::new(&p, &o, false).unwrap();
            probe.input(inputs[0].clone());
            probe.advance_to(when);
            if !probe.town.life.chat().waiting() {
                continue;
            }
            found += 1;
            same_as_uninterrupted(&p, &o, &inputs, when, at(1, 6, 0, 0), "talk.save");
            // The save holds the first input only; the later ones come after the resume.
            assert_eq!(probe.save().inputs.len(), 1);
        }
        if found >= 2 {
            return;
        }
    }
    panic!("no seed and moment found with a reply waiting");
}

#[test]
fn save_of_two_towns_names_the_scenario_and_resumes_to_the_same_world() {
    let p = params(1, Scenario::Towns);
    let o = opts("rules", "off", false, false);
    same_as_uninterrupted(&p, &o, &[], at(2, 6, 0, 0), at(4, 6, 0, 0), "towns.save");
    let mut s = Session::new(&p, &o, false).unwrap();
    s.advance_to(at(2, 6, 0, 0));
    let text = s.save().encode();
    assert!(text.contains("\nscenario=towns\n"));
    assert_eq!(Save::decode(&text).unwrap().params.scenario, Scenario::Towns);
}

#[test]
fn save_with_the_culture_on_resumes_to_the_same_world_and_records_the_option() {
    let p = params(1, Scenario::Road);
    let mut o = opts("rules", "off", false, false);
    o.culture = true;
    // At a morning (idle) and in the middle of a day.
    same_as_uninterrupted(&p, &o, &[], at(3, 6, 0, 0), at(9, 6, 0, 0), "culture-idle.save");
    same_as_uninterrupted(&p, &o, &[], at(4, 14, 20, 0), at(9, 6, 0, 0), "culture-mid.save");
    let mut s = Session::new(&p, &o, false).unwrap();
    s.advance_to(at(2, 6, 0, 0));
    let save = s.save();
    assert!(save.encode().contains("\nculture=on\n"));
    assert!(Save::decode(&save.encode()).unwrap().opts.culture);
    // The culture is part of the state: the same run with it off is another world.
    let off = straight(&p, &opts("rules", "off", false, false), &[], at(9, 6, 0, 0)).0;
    let on = straight(&p, &o, &[], at(9, 6, 0, 0)).0;
    assert_ne!(on, off);
}

#[test]
fn save_in_the_middle_of_a_project_resumes_to_the_same_world() {
    // Seed 1 of the road: find the first morning on which a project is Working (the crew
    // finishes fast now, so the day is searched for rather than assumed).
    let p = params(1, Scenario::Road);
    let o = opts("rules", "off", false, false);
    let mut day = None;
    for d in 1..=8 {
        let mut probe = Session::new(&p, &o, false).unwrap();
        probe.advance_to(at(d, 6, 0, 0));
        if probe.town.life.projects().list().iter().any(|p| format!("{:?}", p.state) == "Working") {
            day = Some(d);
            break;
        }
    }
    let day = day.expect("a road project is Working on some morning of the first eight days");
    let when = at(day, 6, 0, 0);
    same_as_uninterrupted(&p, &o, &[], when, at(day + 5, 6, 0, 0), "road.save");
    // And with a visitor in the town who speaks while the road is built.
    let v = opts("rules", "off", false, true);
    let inputs = vec![say(at(day, 12, 0, 0), None, "How goes the road?"), say(at(day + 1, 12, 0, 0), None, "Is the road finished?")];
    same_as_uninterrupted(&p, &v, &inputs, at(day, 12, 0, 2), at(day + 3, 6, 0, 0), "road-talk.save");
}

#[test]
fn save_before_and_after_learning_resumes_to_the_same_world() {
    // Plans end and are credited each day; the bandit learns from them. Saves a little
    // before the first day's credits, between days, and after several days of learning.
    let p = params(2, Scenario::Town);
    for (will, affect) in [("net", false), ("net", true), ("compare", false)] {
        let o = opts(will, "bandit", affect, false);
        for when in [at(0, 20, 0, 0), at(1, 6, 0, 0), at(3, 6, 0, 0)] {
            same_as_uninterrupted(&p, &o, &[], when, at(5, 6, 0, 0), "learn.save");
        }
    }
    // The learner is part of what is saved: bandit and off do not agree.
    let on = straight(&p, &opts("net", "bandit", false, false), &[], at(5, 6, 0, 0)).0;
    let off = straight(&p, &opts("net", "off", false, false), &[], at(5, 6, 0, 0)).0;
    assert_ne!(on, off);
}

#[test]
fn a_save_with_without_resumes_to_the_uninterrupted_run_and_old_saves_load() {
    let p = params(1, Scenario::Road);
    let o = opts("rules", "off", false, false);
    let list = [Without::Axe, Without::Spade];
    let (when, end) = (at(5, 12, 0, 0), at(9, 6, 0, 0));
    let mut whole = Session::new_without(&p, &o, &list, false).unwrap();
    whole.advance_to(end);
    let mut a = Session::new_without(&p, &o, &list, false).unwrap();
    a.advance_to(when);
    let text = a.save().encode();
    assert!(text.contains("\nwithout=axe,spade\n"));
    let mut b = resume(&Save::decode(&text).unwrap(), false).unwrap();
    assert_eq!(b.without, list);
    b.advance_to(end);
    assert_eq!(b.town.hash(), whole.town.hash());
    // A save without the line is an ordinary run.
    let plain = Session::new(&p, &o, false).unwrap().save().encode();
    assert!(!plain.contains("without="));
    assert!(Save::decode(&plain).unwrap().without.is_empty());
}

mod slow {
    use super::*;

    #[test]
    fn a_save_cut_before_and_after_a_promise_settles_resumes_to_the_uninterrupted_run() {
        let mut o = opts("rules", "off", false, true);
        o.speech = true;
        for seed in 1..=12u64 {
            let p = params(seed, Scenario::Town);
            let (h, m) = (12, 0);
            let mut look = Session::new(&p, &o, false).unwrap();
            look.advance_to(at(0, h, m, 0));
            let tavern = look.town.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id);
            let Some(who) = look.town.sim.bodies().iter().position(|b| b.inside().is_some() && b.inside() == tavern) else { continue };
            let name = look.town.sim.world().people[who].name.clone();
            let inputs = vec![say(at(0, h, m, 0), Some(&name), "I can bring wood tomorrow.")];
            // The promise must have been made, or the cuts below prove nothing.
            let mut probe = Session::new(&p, &o, false).unwrap();
            probe.input(inputs[0].clone());
            probe.advance_to(at(0, h, m, 30));
            if probe.town.life.chat().counters().promises == 0 {
                continue;
            }
            let end = at(4, 6, 0, 0);
            // Right after the promise, before it is due, a minute before the day turns, and after it was settled.
            let cuts = vec![(at(0, h, m, 30), "promise-open.save"), (at(1, 12, 0, 0), "promise-due.save"),
                (at(1, 23, 59, 59), "promise-eve.save"), (at(2, 6, 0, 0), "promise-settled.save")];
            let (p, o, inputs) = (&p, &o, &inputs);
            // The uninterrupted run, then for each cut a resume through a file and one in memory: nine independent runs, at most
            // six at a time (decision 309). Every assertion is made below, in the order of the cuts.
            let held_by = |s: &Session| s.town.life.chat().memory().of(kernel::PersonId(who as u32)).len();
            let jobs: Vec<Option<(u64, &str, bool)>> = std::iter::once(None).chain(cuts.iter().flat_map(|&(cut, name)| [Some((cut, name, false)), Some((cut, name, true))])).collect();
            let run = |job: Option<(u64, &str, bool)>| match job {
                None => {
                    let mut whole = Session::new(p, o, false).unwrap();
                    whole.input(inputs[0].clone());
                    whole.advance_to(end);
                    let c = whole.town.life.chat().counters();
                    (whole.town.hash(), whole.events(), held_by(&whole), (c.promises_kept, c.promises_broken))
                }
                Some((cut, name, false)) => {
                    let (hash, events, _) = through_a_file(p, o, inputs, cut, end, name);
                    (hash, events, 0, Default::default())
                }
                Some((cut, _, true)) => {
                    let mut a = Session::new(p, o, false).unwrap();
                    a.input(inputs[0].clone());
                    a.advance_to(cut);
                    let mut b = resume(&Save::decode(&a.save().encode()).unwrap(), false).unwrap();
                    b.advance_to(end);
                    let cb = b.town.life.chat().counters();
                    (b.town.hash(), Vec::new(), held_by(&b), (cb.promises_kept, cb.promises_broken))
                }
            };
            let runs: Vec<_> = jobs.chunks(6).flat_map(|group| golden::par(group.to_vec(), run)).collect();
            let (whole_hash, whole_events, held, (kept, broken)) = &runs[0];
            assert_eq!(kept + broken, 1, "the promise was settled once");
            for (&(_, name), pair) in cuts.iter().zip(runs[1..].chunks_exact(2)) {
                let ((hash, events, ..), (_, _, held_after, counted)) = (&pair[0], &pair[1]);
                assert_eq!(hash, whole_hash, "{name}: final hash");
                assert_eq!(events, whole_events, "{name}: ordered printed events");
                assert_eq!(held_after, held, "{name}: what the one promised holds");
                assert_eq!(*counted, (*kept, *broken), "{name}: counted once");
            }
            return;
        }
        panic!("no seed with a resident in the inn who took a promise");
    }

    #[test]
    fn organic_speech_is_recorded_and_old_saves_read_as_old() {
        let p = params(1, Scenario::Town);
        let mut o = opts("rules", "off", false, true);
        o.speech = true;
        let lines = o.lines(Scenario::Town, &[]);
        assert!(lines.iter().any(|l| l == "speech=organic"));
        let kv: std::collections::BTreeMap<&str, &str> = lines.iter().filter_map(|l| l.split_once('=')).collect();
        assert!(Options::from_pairs(&kv).unwrap().0.speech);
        // Without the line (every save written before) the speech is the old one.
        let old = opts("rules", "off", false, true).lines(Scenario::Town, &[]);
        assert!(!old.iter().any(|l| l.starts_with("speech=")));
        let kv: std::collections::BTreeMap<&str, &str> = old.iter().filter_map(|l| l.split_once('=')).collect();
        assert!(!Options::from_pairs(&kv).unwrap().0.speech);
        // The mode is part of the state, and a save with it resumes to the same world.
        same_as_uninterrupted(&p, &o, &[], at(2, 6, 0, 0), at(4, 6, 0, 0), "speech-organic.save");
    }
}
