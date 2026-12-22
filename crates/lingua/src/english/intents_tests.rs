//! Tests of the paraphrase classes (`languages/en/paraphrase/intents-*.ron`).
use super::*;

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

fn first(line: &str) -> Option<Utterance> {
    read::analyze(line, &cx()).readings.into_iter().next().map(|r| r.utt)
}

fn clean(line: &str) -> bool {
    let a = read::analyze(line, &cx());
    !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none()
}

fn kind(u: &Utterance) -> String {
    format!("{:?} {}", u.act, u.content.as_ref().map(|c| format!("{:?}", c.pred)).unwrap_or("-".into()))
}

/// A throwaway: `PROBE='line one|line two' cargo test -p lingua intent_probe -- --ignored --nocapture`.
#[test]
#[ignore]
fn intent_probe() {
    let v = std::env::var("PROBE").unwrap_or_default();
    for l in v.split('|') {
        let m = intents::canonical(l);
        println!("{l:<48} {:?} {:?}", m.as_ref().map(|m| m.name.clone()), m.as_ref().map(|m| m.line.clone()));
        println!("    {}", first(l).map(|u| format!("{} thing={:?}", kind(&u), u.content.map(|c| c.thing))).unwrap_or("none".into()));
    }
}

/// Every class says what its canonical line reads as, and lists at least two examples.
#[test]
fn every_class_has_examples_that_read_as_its_canonical_line() {
    let mut bad: Vec<String> = Vec::new();
    for name in intents::names() {
        let (reads, examples) = intents::spec(name).unwrap();
        if reads.is_empty() || examples.len() < 2 {
            bad.push(format!("class {name}: needs `reads:` and two examples"));
        }
        for e in examples {
            let Some(m) = intents::canonical(e) else {
                bad.push(format!("class {name}: example `{e}` matches no class"));
                continue;
            };
            if m.name != name {
                bad.push(format!("class {name}: example `{e}` went to class {}", m.name));
                continue;
            }
            let (Some(want), true) = (first(&m.line), clean(&m.line)) else {
                bad.push(format!("class {name}: `{}` (for `{e}`) does not read clean", m.line));
                continue;
            };
            if kind(&want) != reads {
                bad.push(format!("class {name}: `{}` reads as {}, not {reads}", m.line, kind(&want)));
            }
            if first(e).as_ref() != Some(&want) {
                bad.push(format!("class {name}: `{e}` does not read as `{}`", m.line));
            }
        }
    }
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}

/// A line of no class, and with no spelling to write out, reads exactly as the older reader read it.
#[test]
fn a_line_of_no_class_reads_as_before() {
    let mut seen = 0;
    // The chart reader is off: this is about the paraphrase layer.
    super::graph::set_enabled(false);
    let extra = ["I like turtles.", "Can I stay here tonight?", "The baker said the bread is ready."];
    for l in super::b2c1::DEV.iter().map(|l| l.text).chain(extra) {
        // a line read whole by the recall of talk ("Why?" asks for the reason of the last refusal) is of a class as well
        if intents::canonical(l).is_some() || intents::respelled(l).is_some() || super::recall::why_reading(l).is_some() {
            continue;
        }
        // a line that no reader reads whole, read once more without a phrase at its edge, is no line of this test (decision 375)
        let analysis = read::analyze(l, &cx());
        if analysis.marks.iter().any(|m| m.kind == super::peel::Kind::Edge) {
            continue;
        }
        seen += 1;
        assert_eq!(analysis, read::analyze_plain(l, &cx()), "{l}");
    }
    super::graph::set_enabled(true);
    assert!(seen > 100, "only {seen} lines checked");
}

fn same(typed: &str, plain: &str) {
    let a = first(typed).unwrap_or_else(|| panic!("`{typed}` has no reading"));
    let b = first(plain).unwrap_or_else(|| panic!("`{plain}` has no reading"));
    assert_eq!(a, b, "`{typed}` does not read as `{plain}`");
    assert!(clean(typed), "`{typed}` leaves words unread");
}

/// Packet 5: casual spellings, contractions, missing and repeated punctuation, case.
#[test]
fn casual_spellings_read_as_the_words_they_stand_for() {
    same("whats ur name", "What is your name?");
    same("wat do u do", "What do you do?");
    same("whats ur job", "What do you do?");
    same("wher is teh inn", "Where is the inn?");
    same("whers the inn", "Where is the inn?");
    same("wheres the well", "Where is the well?");
    same("hw r u", "How are you?");
    same("how r u", "How are you?");
    same("do u have bred", "Do you have bread?");
    same("how mush is the bread", "How much is the bread?");
    same("thank u", "Thank you.");
    same("thx", "Thank you.");
    same("pls tell me the time", "What time is it?");
    same("goodbey", "Goodbye.");
    same("gotta go", "Goodbye.");
    same("heeello", "Hello.");
    same("hellooo", "Hello.");
}

#[test]
fn punctuation_and_case_do_not_change_the_reading() {
    same("WHERE IS THE INN", "Where is the inn?");
    same("where is the inn", "Where is the inn?");
    same("Where is the inn???", "Where is the inn?");
    same("where is the inn!!!", "Where is the inn?");
    same("What time is it .. ", "What time is it?");
    same("WHAT   IS   YOUR   NAME", "What is your name?");
    same("hello!!!", "Hello.");
    same("how are you??", "How are you?");
}

/// Softeners: politeness wrappers are stripped, an indirect question is read as the direct one.
#[test]
fn politeness_wrappers_and_indirect_questions_read_as_the_direct_question() {
    same("Could you please tell me where the inn is?", "Where is the inn?");
    same("Do you happen to know where the well is?", "Where is the well?");
    same("I was wondering where the store is.", "Where is the store?");
    same("Excuse me, where is the inn?", "Where is the inn?");
    same("Where is the inn, please?", "Where is the inn?");
    same("Pardon me, could you tell me the way to the well?", "Where is the well?");
    same("Sorry to bother you, but what is your name?", "What is your name?");
    same("Would you be so kind as to tell me the time?", "What time is it?");
    same("Do you know the time?", "What time is it?");
    same("Any idea where the well is?", "Where is the well?");
    same("Can you tell me how to get to the inn?", "Where is the inn?");
}

/// The original text is what the line is: spans of a matched line are those of the typed text.
#[test]
fn a_matched_line_keeps_the_spans_of_the_typed_text() {
    for line in ["whats ur name", "Could you please tell me where the inn is?", "Which way to the inn?"] {
        let a = read::analyze(line, &cx());
        assert!(!a.seq.messages.is_empty());
        for m in &a.seq.messages {
            assert!(m.span.1 <= line.len(), "{line}: span {:?} outside the typed text", m.span);
        }
        assert!(a.unknown.is_empty() && a.unsupported.is_none());
    }
}

/// The file is read once and gives the same answer every time; names are unique.
#[test]
fn the_catalogue_is_deterministic_and_its_names_are_unique() {
    let names = intents::names();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), names.len());
    for l in ["What is your job?", "whats ur name", "I like turtles.", "Where is the inn?", "Could you please tell me where the inn is?"] {
        assert_eq!(intents::canonical(l), intents::canonical(l));
        assert_eq!(intents::respelled(l), intents::respelled(l));
    }
}

/// A class only fires on a whole line, so a longer line that holds a wording is not taken for the class.
#[test]
fn a_wording_inside_a_longer_line_is_not_a_class() {
    assert!(intents::canonical("I think you should say what is your job to the baker").is_none());
    assert!(intents::canonical("Tell me about the weather in spring").is_none());
    assert!(intents::canonical("I like turtles.").is_none());
    assert!(intents::canonical("I am looking for a job.").is_some_and(|m| m.name == "work"));
    assert!(intents::canonical("I am looking for bread.").is_none());
}

/// A throwaway: which of the lines (`PROBE`) leave the plain reader with no clean reading.
#[test]
#[ignore]
fn intent_unclean() {
    let v = std::env::var("PROBE").unwrap_or_default();
    for l in v.split('|') {
        let a = read::analyze_plain(l, &cx());
        let ok = !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none();
        println!("{} {l}", if ok { "clean  " } else { "UNCLEAN" });
    }
}

/// Packet OB: what the composer says to one it remembers reads back (round trip).
#[test]
fn lead_ins_and_known_greetings_of_the_composer_read_back() {
    use super::lead::{asked_before, greeting_known, Asked, Known};
    for v in 0..12 {
        for how in [Known::Again, Known::Soon, Known::Warm] {
            let g = greeting_known(how, None, v);
            assert_eq!(first(&g).map(|u| u.act), Some(Act::Greet), "{g}");
            assert!(clean(&g), "{g}");
        }
        let g = greeting_known(Known::Warm, Some("Ada"), v);
        assert_eq!(first(&g).map(|u| u.act), Some(Act::Greet), "{g}");
    }
    for plain in ["The bread costs 2 coins.", "I have eight loaves.", "It is the morning."] {
        for how in [Asked::AsSaid, Asked::LikeSaid, Asked::Yesterday, Asked::Before] {
            for v in 0..12 {
                let said = asked_before(how, plain, v);
                assert_eq!(first(&said), first(plain), "{said}");
                let a = read::analyze(&said, &cx());
                assert!(a.unknown.is_empty() && a.unsupported.is_none(), "{said}");
            }
        }
    }
    for l in ["Like I said, the bread costs 2 coins.", "As I said, where is the inn?"] {
        assert!(clean(l), "{l}");
    }
}

/// What the speaker says of themself (packet OH2): each wording reads as the line the town's `infer` table takes.
#[test]
fn states_the_speaker_says_of_themself_read_as_the_states_infer_takes() {
    for (line, canon) in [
        ("I feel worn out.", "I am tired."),
        ("I am sleepy.", "I am tired."),
        ("I'm knackered.", "I am tired."),
        ("I'm starving.", "I am hungry."),
        ("I could eat a horse.", "I am hungry."),
        ("I'm lost in this town.", "I am lost."),
        ("I'm freezing.", "I am cold."),
        ("I'm soaked.", "I am wet."),
        ("I am broke.", "I have no coins."),
        ("I have no money.", "I have no coins."),
        ("I am new here.", "I am new."),
        ("I'm new in this town.", "I am new."),
        ("I don't know anyone here.", "I am new."),
    ] {
        same(line, canon);
    }
    // a thing said of another, or of a thing, is not a state of the speaker
    for line in ["The bread is cold.", "My friend is tired."] {
        assert!(intents::canonical(line).is_none(), "{line}");
    }
}

/// Reach (docs/lingua.md 20.8): each new wording reaches its class, and so the canonical line the reader reads.
#[test]
fn the_new_wordings_read_as_their_canonical_lines() {
    for (line, class) in [
        ("Go away.", "leave-me"),
        ("Follow me.", "escort"),
        ("What else?", "tell-more"),
        ("Please open up.", "open-up"),
        ("Would you take one coin?", "haggle-offer"),
        ("Can you lower the price?", "haggle-down"),
        ("May I use your hammer?", "borrow-use"),
        ("I'll have a loaf of bread.", "have-please"),
        ("I need help.", "help-me"),
        ("I need some money.", "spare-coin"),
        ("The town needs a road.", "road"),
        ("I need a bed for the night.", "sleep-here"),
        ("How old are you?", "age"),
        ("Are you married?", "family"),
        ("Who runs this shop?", "who-runs"),
        ("Is anyone in trouble?", "who-needs"),
        ("Any jobs?", "jobs-here"),
        ("Any news?", "news-now"),
        ("What have you got?", "stock-what"),
        ("Will you show me the way to the well?", "where"),
    ] {
        let m = intents::canonical(line).unwrap_or_else(|| panic!("`{line}` matches no class"));
        assert_eq!(m.name, class, "`{line}`");
    }
}

/// Wordings that look like a new class but are not one of its wordings keep the reading they had.
#[test]
fn lines_that_must_keep_their_own_reading() {
    for line in [
        "I need a hammer.",
        "I need some bread.",
        "Can I have your hammer?",
        "I'll take two loaves.",
        "I'll give you one coin.",
        "Do you have bread?",
        "Do you have a room?",
        "Give me bread.",
        "We need bread.",
    ] {
        assert!(intents::canonical(line).is_none(), "`{line}` must not match a class");
    }
}

/// "Is it late?" has the empty "it" of the hour: nothing to ask about, so the reader asks nothing back.
#[test]
fn is_it_late_has_no_referent_to_ask_about() {
    let a = Engine.analyze("Is it late?", &cx());
    assert!(a.readings.first().is_some(), "`Is it late?` has no reading");
    assert!(repair(&a, &[]).is_none(), "`Is it late?` is asked back: {:?}", repair(&a, &[]));
}

/// A judgement is one event however it is worded: the thing has the quality (constructions/judge-1.ron, weather-1.ron).
#[test]
fn a_judgement_reads_the_same_in_every_wording() {
    same("Nice day.", "It is a nice day.");
    same("What a nice day.", "It is a nice day.");
    same("Terrible inn!", "What a terrible inn!");
    same("Tell me about the weather.", "How is the weather?");
}
