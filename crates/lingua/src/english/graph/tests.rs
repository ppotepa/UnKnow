//! The chart reader's tests: the grammar compiles and its examples parse; the chart is pinned in
//! `languages/en/chart.tsv` (`UPDATE_GOLDEN=1` writes it); what a line reads as, what is wrong with it, and how it
//! is asked about.

use super::classes::classify;
use super::verdict::{question, Kind, SlipKind, Verdict};
use super::*;
use crate::english::{Act, Analysis, Engine, LanguageEngine};

const EXAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../languages/en/examples.tsv");
const CHART: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../languages/en/chart.tsv");

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

/// One row of `examples.tsv`.
struct Example {
    source: String,
    line: String,
    state: String,
    mcl: String,
}

fn example_rows() -> Vec<Example> {
    let file = std::fs::read_to_string(EXAMPLES).expect("languages/en/examples.tsv");
    file.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.splitn(7, '\t').collect();
            Example { source: f[0].into(), line: f[3].into(), state: f[4].into(), mcl: f.get(6).unwrap_or(&"").to_string() }
        })
        .collect()
}

/// The constructions of the grammar with their examples, in the order of the text.
fn grammar_examples() -> Vec<(String, String)> {
    let g = Grammar::compile(GRAMMAR).expect("grammar.txt compiles");
    g.constructions()
        .iter()
        .flat_map(|c| c.examples.iter().map(move |e| (c.name.clone(), e.clone())))
        .collect()
}

/// The message of a reading as the rest of the engine hears it, spelled as MCL.
fn spelled(a: &Analysis) -> Option<String> {
    a.readings.first().map(|r| speech_message(r))
}

/// Examples of the grammar the chart does not parse to their construction, as the reader stands now. Each is a gap
/// reported to the owner of the grammar or the lexicon; the test fails when another one appears or one is fixed.
/// "It might rain.": "rain" has only a noun reading in the lexicon, and an open class (here a verb) stands only for a
/// word with no reading at all (crates/grammar/src/chart.rs).
const NOT_PARSED: [&str; 1] = ["It might rain."];

/// Two shapes read first that cover one example line of the package are an ambiguity: between them the file order decides, which no
/// author meant. A line two of them cover is named here, so that one of the two rows is narrowed.
#[test]
fn no_example_is_covered_by_two_shapes_read_first() {
    let g = Grammar::compile(GRAMMAR).expect("grammar.txt compiles");
    let first = |c: usize| g.constructions()[c].fields.iter().any(|(k, v)| k == "first" && v == "yes");
    let mut twice = Vec::new();
    for c in g.constructions() {
        for line in &c.examples {
            let out = g.parse_alternatives_within(&tokens(&g, &classify(line)), &budget());
            let mut names: Vec<&str> = out.parses.iter().filter(|p| first(p.construction)).map(|p| g.constructions()[p.construction].name.as_str()).collect();
            names.sort_unstable();
            names.dedup();
            if names.len() > 1 {
                twice.push(format!("{line:?}: {names:?}"));
            }
        }
    }
    assert!(twice.is_empty(), "lines covered by two shapes read first: {twice:#?}");
}

#[test]
fn the_grammar_file_compiles_and_every_example_parses_to_its_construction() {
    let g = Grammar::compile(GRAMMAR).expect("grammar.txt compiles");
    assert!(!g.constructions().is_empty());
    let mut bad = Vec::new();
    for c in g.constructions() {
        assert!(!c.examples.is_empty(), "{} has no example", c.name);
        for line in &c.examples {
            let words = classify(line);
            let out = g.parse(&tokens(&g, &words));
            let first = out.parses.first().map(|p| g.constructions()[p.construction].name.clone());
            // A shape read first may share its words with a wider row ("Who do you trust?" is also a "Who do you like?"): it is read before
            // that row, so it need only be one of the parses of its example.
            let among = || g.parse_alternatives_within(&tokens(&g, &words), &budget()).parses.iter().any(|p| g.constructions()[p.construction].name == c.name);
            let is_first = c.fields.iter().any(|(k, v)| k == "first" && v == "yes");
            if first.as_deref() != Some(c.name.as_str()) && !(is_first && among()) {
                bad.push(line.clone());
            }
        }
    }
    assert_eq!(bad, NOT_PARSED.map(String::from).to_vec(), "the examples that do not parse to their construction");
}

#[test]
fn the_chart_is_pinned() {
    let rows = example_rows();
    let mut text = String::from("construction\tline\tverdict\tagainst\tmcl\n");
    let (mut same, mut differs, mut new, mut unread) = (0, 0, 0, 0);
    for (name, line) in grammar_examples() {
        let v = view(&line, &cx());
        let verdict = match &v.verdict {
            Verdict::Correct => "correct",
            Verdict::Slip(_) => "slip",
            Verdict::Broken(_) => "broken",
            Verdict::Unread => "unread",
        };
        // `against`: the row of examples.tsv for this line (the grammar's own source) and what the chart reads.
        let against = match &v.message {
            None => {
                unread += 1;
                "unread"
            }
            Some(m) => match rows_for(&rows, &line) {
                Some(r) if r.state == "read" && r.mcl == *m => {
                    same += 1;
                    "same"
                }
                Some(r) if r.state == "read" => {
                    differs += 1;
                    "differs"
                }
                _ => {
                    new += 1;
                    "new"
                }
            },
        };
        let mcl = v.message.unwrap_or_default();
        text += &format!("{name}\t{line}\t{verdict}\t{against}\t{mcl}\n");
    }
    println!("chart.tsv: same {same}, differs {differs}, new {new}, unread {unread}");
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(CHART, &text).expect("write languages/en/chart.tsv");
        return;
    }
    let file = std::fs::read_to_string(CHART).expect("languages/en/chart.tsv (UPDATE_GOLDEN=1 writes it)");
    let file = file.replace("\r\n", "\n");
    if file != text {
        let n = file.lines().zip(text.lines()).position(|(a, b)| a != b).unwrap_or(file.lines().count().min(text.lines().count()));
        panic!("chart.tsv differs from the chart at line {}: file {:?}, chart {:?}", n + 1, file.lines().nth(n), text.lines().nth(n));
    }
}

/// The row of `examples.tsv` of the grammar for a line.
fn rows_for<'a>(rows: &'a [Example], line: &str) -> Option<&'a Example> {
    rows.iter().find(|r| r.source == "grammar" && r.line == line)
}

#[test]
fn a_line_no_reader_reads_is_read_as_its_canonical_line() {
    let cx = cx();
    // "Bread, please." is read by the recipe of its construction: the message is the canonical line's, and the utterance is
    // made from that message. "Two loaves, please." has no recipe match (a count), so it is read as the canonical line itself.
    for (line, canon, as_the_line) in [("Bread, please.", "Can I have bread?", false), ("Two loaves, please.", "Can I have two loaves?", true)] {
        assert!(read(line, &cx).is_some(), "{line}: the chart reads it");
        let got = Engine.analyze(line, &cx);
        let want = Engine.analyze(canon, &cx);
        assert_eq!(spelled(&got), spelled(&want), "{line}");
        assert_eq!(got.readings.first().map(|r| r.utt.act), want.readings.first().map(|r| r.utt.act), "{line}");
        if as_the_line {
            assert_eq!(got.readings.first().map(|r| &r.utt), want.readings.first().map(|r| &r.utt), "{line}");
        }
    }
}

#[test]
fn with_the_switch_off_the_line_is_read_as_before() {
    let cx = cx();
    set_enabled(false);
    assert!(!enabled());
    assert!(read("Bread, please.", &cx).is_none());
    let off = Engine.analyze("Bread, please.", &cx);
    let off_plain = Engine.analyze("Hello.", &cx);
    set_enabled(true);
    assert!(enabled());
    let on = Engine.analyze("Bread, please.", &cx);
    assert!(off.readings.is_empty(), "as before the chart, no reader reads it");
    assert!(!on.readings.is_empty());
    assert_eq!(off_plain, Engine.analyze("Hello.", &cx), "a line the chart does not read is read the same");
}

#[test]
fn a_line_cut_short_is_asked_about_by_its_slot() {
    let cx = cx();
    // (line, question, whether the trouble is certain)
    let cases: [(&str, &str, bool); 9] = [
        ("Where is", "Where is what?", true),
        ("Did you", "Did I what?", true),
        ("The bread is", "The bread is what?", true),
        ("Where is the", "The what?", true),
        ("I went to", "To where?", true),
        ("I want to", "To do what?", false),
        ("I want", "Want what?", false),
        ("Give me", "Give what?", false),
        ("Can I buy", "Buy what?", true),
    ];
    for (line, want, certain) in cases {
        let heard = Engine.analyze(line, &cx);
        let t = trouble(line, &heard).unwrap_or_else(|| panic!("{line}: no trouble"));
        assert_eq!(question(&t, line).as_deref(), Some(want), "{line}: {:?}", t.kind);
        if certain {
            assert!(t.certain, "{line}: {:?}", t.kind);
        }
    }
}

#[test]
fn a_whole_line_is_never_certain_trouble() {
    let cx = cx();
    let mut lines: Vec<String> = example_rows().into_iter().filter(|r| r.state == "read").map(|r| r.line).collect();
    lines.extend(
        [
            "How are you?",
            "Thank you.",
            "I see.",
            "Good morning.",
            "Where are you from?",
            "Yes, I do.",
            "It is.",
            "I can't.",
            "Why?",
            "Hello.",
            "What time is it?",
            "How much is the bread?",
            "I know.",
            "What do you mean?",
            "We met.",
            "I see",
            "Can I borrow an axe?",
        ]
        .map(String::from),
    );
    let mut bad = Vec::new();
    for line in &lines {
        let heard = Engine.analyze(line, &cx);
        if trouble(line, &heard).is_some_and(|t| t.certain) && !bad.contains(line) {
            bad.push(line.clone());
        }
    }
    assert!(bad.is_empty(), "whole lines with certain trouble: {bad:?}");
}

const NEW_SHAPES: &[&str] = &[
    "I want to buy bread.",
    "I'd like to buy a loaf.",
    "I promise to bring you wood.",
    "I'll pay you to cut wood.",
    "Do you want to buy my wood?",
    "How much is the bread?",
    "How many lamps do you have?",
    "How much do you want?",
    "What time is it?",
    "What day is it?",
    "What season is it?",
    "There are wolves nearby.",
    "Is there a room for the night?",
    "Let's build a road to the farm.",
    "Tomorrow I'll bring the wood.",
    "How about one coin?",
    "Which way to the market?",
    "Too expensive.",
    "One loaf, how much?",
    "How old are you?",
];

#[test]
fn a_good_sentence_is_not_called_broken() {
    let cx = cx();
    for line in NEW_SHAPES {
        assert_eq!(view(line, &cx).verdict, Verdict::Correct, "{line}");
    }
}

#[test]
fn a_fragment_with_how_much_is_read_as_the_question_of_the_price() {
    let cx = cx();
    let got = Engine.analyze("One loaf, how much?", &cx);
    let want = Engine.analyze("How much is one loaf?", &cx);
    let got = &got.readings.first().expect("fragment reading").utt;
    let want = &want.readings.first().expect("canonical reading").utt;
    assert_eq!(got.act, want.act);
    assert_eq!(got.content.as_ref().unwrap().pred, want.content.as_ref().unwrap().pred);
    assert!(read("One loaf, how many?", &cx).is_none());
}

#[test]
fn the_new_shapes_do_not_make_cut_lines_whole() {
    a_line_cut_short_is_asked_about_by_its_slot();
    let cx = cx();
    for line in ["How much is", "I want to"] {
        assert!(trouble(line, &Engine.analyze(line, &cx)).is_some(), "{line}");
    }
}

#[test]
fn relation_nouns_keep_their_parsed_event_roles() {
    let cx = cx();
    let cases = [
        (
            "Are you the owner of this inn?",
            "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Own agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Inn given",
        ),
        (
            "Who is the owner of this inn?",
            "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Own agent:n1 theme:n2 t:now a:state | n1 En asked | n2 En D Inn given",
        ),
    ];
    for (line, expected) in cases {
        let got = view(line, &cx).message.unwrap_or_else(|| panic!("{line}: no MCL reading"));
        assert_eq!(got, expected, "{line}");
        let a = Engine.analyze(line, &cx);
        assert!(a.unknown.is_empty() && a.class_only.is_empty(), "{line}");
        let m = crate::english::speech::heard(&a.readings[0]).0;
        assert_eq!(m.spell(), expected, "engine: {line}");
    }
}

#[test]
fn owner_relation_needs_its_of_complement_and_does_not_mean_keeper() {
    let cx = cx();
    let named = view("Are you the owner of Jorl Forge?", &cx).message.unwrap_or_default();
    assert!(named.contains("Ev Own") && named.contains("Jorl Forge"), "{named}");
    for line in ["Who is the owner of the Briar Ford Inn?", "Are you the owner of Briar Ford Inn?"] {
        let named = view(line, &cx).message.unwrap_or_default();
        assert!(named.contains("Ev Own") && named.contains("names Briar Ford Inn"), "{line}: {named}");
    }
    for line in [
        "Who is the owner of Briar Ford Stone?",
        "Are you the former owner of this inn?",
        "Are you the owner of the zorb?",
        "Who is the owner of this inn for?",
        "Are you the keeper of this inn?",
        "Are you the owner for this inn?",
        "Are you the owner of this inn today?",
    ] {
        let got = view(line, &cx).message.unwrap_or_default();
        assert!(!got.contains("Ev Own"), "{line}: {got}");
    }
}

/// Lines of ordinary talk that the chart must leave to the reply as it was: no slot and no word is asked about.
#[test]
fn a_line_of_ordinary_talk_is_not_asked_about() {
    for line in [
        "How much?",
        "It costs too much.",
        "Do you have any brothers or sisters?",
        "Which do you prefer, bread or cheese?",
        "Go on.",
        "Hold on.",
        "Let me in.",
        "Can I buy some?",
        "Asdf qwerty zxcv.",
        "blah blah",
    ]
    .into_iter()
    .chain(NEW_SHAPES.iter().copied())
    {
        let heard = Engine.analyze(line, &cx());
        let asked = trouble(line, &heard).and_then(|t| question(&t, line));
        assert_eq!(asked, None, "{line}");
    }
    // "How is X?" asks the quality of the thing (`how-is-thing` of chart-0.ron).
    let how = read("How is the harvest?", &cx()).expect("how is the harvest is read");
    let m = crate::english::speech::heard(&how.readings[0]).0;
    assert!(matches!(m.nodes.first(), Some(crate::mcl::Node::Ev { concept, .. }) if crate::mcl::legend::name_of(*concept) == "Be"), "{}", m.spell());
    assert_eq!(m.act, crate::mcl::Act::AskWh);
}

#[test]
fn an_unknown_word_takes_the_class_of_its_slot() {
    let cx = cx();
    let cases = [("Where is the zorb?", "N", "What is a zorb?"), ("I zorbed the bread.", "V", "What do you mean, zorbed?")];
    for (line, class, want) in cases {
        let heard = Engine.analyze(line, &cx);
        let t = trouble(line, &heard).unwrap_or_else(|| panic!("{line}: no trouble"));
        match &t.kind {
            Kind::Unknown { class: got, .. } => assert_eq!(got, class, "{line}"),
            other => panic!("{line}: {other:?}"),
        }
        assert!(!t.certain, "{line}");
        assert_eq!(question(&t, line).as_deref(), Some(want), "{line}");
    }
}

#[test]
fn nice_to_meet_you_is_a_greeting_not_a_broken_line() {
    let cx = cx();
    let v = view("Nice to meet you.", &cx);
    assert!(!matches!(v.verdict, Verdict::Broken(_)), "{:?}", v.verdict);
    let a = Engine.analyze("Nice to meet you.", &cx);
    assert_eq!(a.readings.first().map(|r| r.utt.act), Some(Act::Greet), "{:?}", a.readings.first());
}

#[test]
fn the_same_after_a_name_and_after_hello() {
    let cx = cx();
    for line in ["Hello. Nice to meet you.", "Pawel. Nice to meet you."] {
        let v = view(line, &cx);
        assert!(!matches!(v.verdict, Verdict::Broken(_)), "{line}: {:?}", v.verdict);
    }
}

#[test]
fn a_slip_is_a_verdict_and_the_line_is_still_read() {
    let cx = cx();
    for line in ["He go home.", "Where is the apples?"] {
        let v = view(line, &cx);
        match &v.verdict {
            Verdict::Slip(slips) => assert!(slips.iter().any(|s| s.kind == SlipKind::Agreement), "{line}: {slips:?}"),
            other => panic!("{line}: {other:?}"),
        }
        assert!(v.message.is_some(), "{line}: the line is still read");
    }
    let v = view("He goes home.", &cx);
    assert!(matches!(v.verdict, Verdict::Correct), "{:?}", v.verdict);
}

#[test]
fn the_expect_list_follows_the_grammar() {
    let after_where = expect("Where");
    for class in ["COP", "DO", "MOD", "HAVE"] {
        assert!(after_where.iter().any(|e| e == class), "after Where: {after_where:?} lacks {class}");
    }
    assert_eq!(expect("Where is the"), ["ADJ", "N", "NUM", "SITESTART"].map(String::from).to_vec());
    assert!(expect("Where did you").iter().any(|e| e == "V(base)"), "after Where did you: {:?}", expect("Where did you"));
}

/// A line of a posted request taken up by speech (docs/lingua.md 22.14): the chart's message and the engine's act.
#[test]
fn a_visitor_takes_up_a_request_by_promise_or_offer() {
    let cx = cx();
    let boar = "Ev Kill agent:n1 patient:n2";
    let cases = [
        ("I will kill the boar.", "mcl1 Promise", boar, Act::Promise),
        ("i will kill the boar", "mcl1 Promise", boar, Act::Promise),
        ("I can kill the boar.", "mcl1 Offer", boar, Act::Offer),
        ("i can kill the boar", "mcl1 Offer", boar, Act::Offer),
        ("Yes, I will kill the boar.", "mcl1 Promise", boar, Act::Promise),
        ("yes i will kill the boar", "mcl1 Promise", boar, Act::Promise),
        ("ok i can kill the boar", "mcl1 Offer", boar, Act::Offer),
        ("Well, I will kill the boar.", "mcl1 Promise", boar, Act::Promise),
        ("I will kill the boar for 15 coins.", "mcl1 Promise", "amount:n3", Act::Promise),
        ("i can do it for 15 coins", "mcl1 Offer", "amount:", Act::Offer),
        ("Yes, I will kill the boar for 15 coins.", "mcl1 Promise", "Nu 15c", Act::Promise),
    ];
    for (line, act, part, old) in cases {
        let m = view(line, &cx).message.unwrap_or_else(|| panic!("{line}: not read"));
        assert!(m.starts_with(act) && m.contains(part), "{line}: {m}");
        let a = Engine.analyze(line, &cx);
        assert_eq!(a.readings.first().map(|r| r.utt.act), Some(old), "{line}");
    }
}

#[test]
fn a_price_tail_is_the_coins_of_the_same_event() {
    let m = view("I will kill the boar for 15 coins.", &cx()).message.expect("read");
    assert!(m.contains("n0 Ev Kill agent:n1 patient:n2 amount:n3 t:fut") && m.contains("n3 Nu 15c"), "{m}");
}

/// The lines that are no promise or offer of the speaker's deed stay what they were.
#[test]
fn a_question_a_denial_a_condition_a_report_is_no_promise() {
    let cx = cx();
    for line in ["If I kill the boar I will be paid.", "He said he will kill the boar.", "I will not kill the boar.", "Will I kill the boar?", "Can I kill the boar?", "You will kill the boar.", "He can kill the boar.", "I killed the boar."] {
        let m = view(line, &cx).message;
        assert!(m.as_deref().is_none_or(|m| !m.starts_with("mcl1 Promise") && !m.starts_with("mcl1 Offer")), "{line}: {m:?}");
        let a = Engine.analyze(line, &cx);
        assert!(a.readings.first().is_none_or(|r| !matches!(r.utt.act, Act::Promise | Act::Offer)), "{line}: {:?}", a.readings.first().map(|r| r.utt.act));
    }
}

#[test]
fn a_bare_yes_stays_an_acceptance() {
    let a = Engine.analyze("Yes.", &cx());
    assert_eq!(a.readings.first().map(|r| r.utt.act), Some(Act::Accept));
}

/// A deed that no request or trade holds stays a statement (docs/lingua.md 22.14).
#[test]
fn a_perception_a_state_or_a_movement_stays_a_statement() {
    let cx = cx();
    for line in ["i can see it", "i can swim", "i can help you", "i will go home", "we will see", "i will be back"] {
        if let Some(m) = view(line, &cx).message {
            assert!(m.starts_with("mcl1 Assert"), "{line}: {m}");
        }
    }
    // the trade verbs are taken up
    for (line, act) in [("i will give you bread", "mcl1 Promise"), ("i can buy bread for 3 coins", "mcl1 Offer"), ("i can sell bread", "mcl1 Offer")] {
        let m = view(line, &cx).message.unwrap_or_else(|| panic!("{line}: not read"));
        assert!(m.starts_with(act), "{line}: {m}");
    }
}

// Greetings and the graph (L05): a line that is not `Broken` may still be `Unread`, so a test that only excludes `Broken`
// stays green when the greeting is lost. These tests also ask what was read (the act and its source), and keep an error
// in a separate clause from being covered by a courtesy. Written by reading the source; not compiled or run.

/// Whether a move of a turn greets: the act of the message is `Greet`.
fn greeting_moves(line: &str) -> Vec<bool> {
    let (read, _) = crate::english::turns::read_turn(line, &cx());
    read.turns.iter().map(|t| t.moves.iter().any(|m| m.meaning.act == crate::mcl::Act::Greet)).collect()
}

#[test]
fn nice_to_meet_you_is_read_as_a_greeting_by_the_table_the_reader_and_the_listener() {
    let cx = cx();
    let line = "Nice to meet you.";
    // the source of the recognition: the table of formulas lists the line (as a greeting), and the diagnostics defer to it
    let formula = crate::english::formula::formula(line).expect("the table lists the line");
    assert_eq!(formula.kind, crate::english::formula::Kind::Greeting);
    let heard = Engine.analyze(line, &cx);
    assert!(trouble(line, &heard).is_none());
    // what was read: a greeting, and the listener's graph keeps it
    assert!(heard.readings.iter().any(|r| r.utt.act == Act::Greet), "{:?}", heard.readings);
    let turns = greeting_moves(line);
    assert!(!turns.is_empty() && turns.iter().all(|&g| g), "{turns:?}");
    // and the diagnostics are not merely silent: the view says Correct or Unread, never Broken, with the reading kept above
    assert!(!matches!(view(line, &cx).verdict, Verdict::Broken(_)));
}

#[test]
fn a_greeting_after_hello_or_a_name_is_still_a_greeting_and_not_only_unbroken() {
    let cx = cx();
    for line in ["Hello. Nice to meet you.", "Pawel. Nice to meet you."] {
        // the whole line is no entry of the table: the greeting is read, not looked up
        assert!(crate::english::formula::formula(line).is_none(), "{line}");
        let heard = Engine.analyze(line, &cx);
        let v = view(line, &cx);
        assert!(!matches!(v.verdict, Verdict::Broken(_)), "{line}: {:?}", v.verdict);
        // the semantic check: the act is not lost whatever the verdict is
        let in_readings = heard.readings.iter().any(|r| r.utt.act == Act::Greet)
            || heard.seq.messages.iter().filter_map(|m| m.reading.as_ref()).any(|r| r.utt.act == Act::Greet);
        let in_graph = greeting_moves(line).iter().any(|&g| g);
        assert!(in_readings || in_graph, "{line}: no greeting in {:?} or in the graph", heard.readings);
    }
}

#[test]
fn a_recognised_courtesy_does_not_hide_the_broken_clause_after_it() {
    let cx = cx();
    for line in ["Nice to meet you. I buy the"] {
        let heard = Engine.analyze(line, &cx);
        // the whole line is no formula and the early return of `trouble` is for a formula or a formula-only reading
        assert!(crate::english::formula::formula(line).is_none(), "{line}");
        let v = view(line, &cx);
        assert!(matches!(v.verdict, Verdict::Broken(_)), "{line}: the cut clause is named, not Unread: {:?} (heard {:?})", v.verdict, heard.readings.first());
        assert!(trouble(line, &heard).is_some(), "{line}");
    }
}

// Source spans of the greetings (L43): `Move::source` is a byte range of the line (`plan/turn.rs`), so a test can ask
// WHICH words a greeting covers, not only whether some greeting was read. Written by reading the source; not compiled or run.

/// The byte ranges of the moves that greet, in the order of the turns.
fn greeting_spans(line: &str) -> Vec<std::ops::Range<usize>> {
    let (read, _) = crate::english::turns::read_turn(line, &cx());
    read.turns.iter().flat_map(|t| t.moves.iter()).filter(|m| m.meaning.act == crate::mcl::Act::Greet).map(|m| m.source.clone()).collect()
}

/// Whether a span covers the words `part` of `line` (a merged move of both clauses covers them as a move of its own does).
fn covers(span: &std::ops::Range<usize>, line: &str, part: &str) -> bool {
    let at = line.find(part).unwrap_or_else(|| panic!("{part:?} is not in {line:?}"));
    span.start <= at && span.end >= at + part.len() && span.end <= line.len()
}

#[test]
fn a_greeting_after_hello_or_a_name_covers_the_second_clause() {
    for line in ["Hello. Nice to meet you.", "Pawel. Nice to meet you."] {
        let spans = greeting_spans(line);
        // A move of its own for the second clause, or one documented merge that spans both: either way some greeting covers it.
        assert!(spans.iter().any(|s| covers(s, line, "Nice to meet you")), "{line}: no greeting covers the second clause; greetings: {spans:?}");
    }
    // With "Hello" the first clause greets too; the greeting is not only the first word.
    let line = "Hello. Nice to meet you.";
    assert!(greeting_spans(line).iter().any(|s| covers(s, line, "Hello")), "{line}");
}

#[test]
fn hello_alone_is_one_greeting_over_its_word() {
    let line = "Hello.";
    let spans = greeting_spans(line);
    assert!(!spans.is_empty() && spans.iter().all(|s| covers(s, line, "Hello")), "{spans:?}");
}

/// The control: a second clause that cannot be read is not covered by a greeting, so the test above would fail on it.
#[test]
fn an_unreadable_second_clause_is_not_covered_by_the_hello_before_it() {
    let line = "Hello. Zzq xqv wlk.";
    assert!(!greeting_spans(line).iter().any(|s| covers(s, line, "Zzq xqv wlk")), "{line}: {:?}", greeting_spans(line));
}

#[test]
fn the_error_after_a_courtesy_is_placed_in_the_second_clause() {
    let (line, cx) = ("Nice to meet you. I buy the", cx());
    let Verdict::Broken(t) = view(line, &cx).verdict else { panic!("{line}: the cut clause is named") };
    let first = ["nice", "to", "meet", "you"];
    match t.kind {
        // the words the open slot stops at are those of the second clause, ending where the line does
        Kind::Open { said, .. } => {
            let said: Vec<String> = said.iter().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()).collect();
            assert!(!said.is_empty() && said.iter().all(|w| !first.contains(&w.as_str())), "{line}: the open slot is in the first clause: {said:?}");
            assert_eq!(said.last().map(String::as_str), Some("the"), "{said:?}");
        }
        // a span past the four words of the courtesy (words or bytes: both are 4 or more where the second clause starts)
        Kind::Unknown { span, .. } | Kind::Unexpected { span, .. } => assert!(span.0 >= 4, "{line}: {span:?}"),
    }
}
