//! The reading limit (docs/lingua.md 22.19): a line with more content words than `MAX_WORDS` is not read in part.
//! The public entry gives no reading and marks the words past the limit as unsupported; a line within the limit reads
//! as it did before the check.

use super::graph::over_limit;
use super::{Engine, LanguageContext, LanguageEngine};

/// Distinct ordinary words, twenty-five of them: the first twenty-four fill a line of the limit.
const WORDS: [&str; 25] = [
    "bread", "water", "wheat", "salt", "grain", "flour", "coin", "cart", "field", "well", "road", "river", "stone",
    "wool", "honey", "apple", "barrel", "rope", "nail", "candle", "bridge", "market", "harbour", "lantern", "orchard",
];

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

/// The words joined by single spaces, with a full stop at the end.
fn line_of(words: &[&str]) -> String {
    format!("{}.", words.join(" "))
}

/// The byte offset where the word after the first `n` words starts, in a line made by [`line_of`].
fn start_after(words: &[&str], n: usize) -> usize {
    words[..n].iter().map(|w| w.len() + 1).sum()
}

#[test]
fn a_line_of_twenty_five_content_words_has_no_reading() {
    let text = line_of(&WORDS);
    let span = (start_after(&WORDS, 24), text.len());
    assert_eq!(over_limit(&text), Some(span));
    assert!(text[span.0..].starts_with(WORDS[24]), "{:?}", &text[span.0..]);
    let a = Engine.analyze(&text, &cx());
    assert!(a.readings.is_empty(), "{:?}", a.readings);
    assert_eq!(a.unsupported, Some(span));
}

#[test]
fn a_line_of_twenty_four_content_words_reads_as_before() {
    let text = line_of(&WORDS[..24]);
    assert_eq!(over_limit(&text), None);
}

/// The guards count every word of a line but its end, function words included, so the check counts them too:
/// the limit is the same for the guards and for the public entry.
#[test]
fn function_words_count_as_the_guards_count_them() {
    let fill = ["the", "of", "a", "and", "to", "in", "is", "it"];
    let words: Vec<&str> = (0..25).map(|i| fill[i % fill.len()]).collect();
    let text = line_of(&words);
    assert_eq!(over_limit(&line_of(&words[..24])), None);
    assert_eq!(over_limit(&text), Some((start_after(&words, 24), text.len())));
}

// One limit for every path (L01): the start of a long line that is valid by itself must not be read alone once the whole
// is refused, on the turn path, the direct path and the plain reading.

use super::turns::read_turn;
use crate::english::port::English;
use crate::mcl::Context;
use crate::plan::{Gap, LanguagePort, SearchStop};

/// Lines whose first part is valid by itself and whose total is the given number of content words. The filler is
/// `WORDS`, so the count is exact.
fn long_lines(total: usize) -> Vec<(&'static str, String)> {
    let fill = |used: usize| WORDS.iter().cycle().take(total - used).copied().collect::<Vec<_>>().join(" ");
    vec![
        ("question", format!("Do you have bread? {}.", fill(4))),
        ("quote", format!("He said \"Do you have bread?\" {}.", fill(6))),
        ("condition", format!("If you have bread, I will take two. {}.", fill(8))),
        ("two sentences", format!("Do you have bread? Do you have water? {}.", fill(8))),
    ]
}

/// On the old code the turn path read "Do you have bread?" of the first line and gave a turn although the analysis of the
/// same text was refused.
#[test]
fn the_valid_start_of_a_twenty_five_word_line_does_not_make_a_turn_alone() {
    let cx = cx();
    for (name, line) in long_lines(25) {
        let span = over_limit(&line).unwrap_or_else(|| panic!("{name}: the line is over the limit: {line:?}"));
        assert_eq!(span.1, line.len(), "{name}");
        let (read, analysis) = read_turn(&line, &cx);
        // the whole is refused, with the range the analysis gives, and nothing of it is a turn
        assert!(read.turns.is_empty(), "{name}: {:?}", read.turns);
        assert_eq!(read.gaps, vec![Gap::Unsupported(span.0..span.1)], "{name}");
        assert!(read.truncated && !read.declined, "{name}: {read:?}");
        assert_eq!(analysis.unsupported, Some(span), "{name}");
        assert!(analysis.readings.is_empty(), "{name}");
        // the other ports agree
        let english = English::without_settings();
        let direct = english.read_direct(&line, &Context::default());
        assert!(direct.candidates.is_empty(), "{name}: {direct:?}");
        assert!(direct.gaps.iter().all(|g| matches!(g, Gap::Unsupported(r) if (r.start, r.end) == span)), "{name}: {direct:?}");
    }
}

/// Up to the limit the line is still read part by part, as before.
#[test]
fn a_line_of_twenty_four_words_with_a_valid_start_is_still_read_in_parts() {
    let cx = cx();
    for (name, line) in long_lines(24).into_iter().filter(|(name, _)| matches!(*name, "question" | "two sentences")) {
        assert_eq!(over_limit(&line), None, "{name}");
        let (read, _) = read_turn(&line, &cx);
        assert!(!read.turns.is_empty(), "{name}: {read:?}");
    }
}

// The cost and the label of the gate (L02): the words are counted as tokens, with no lexical classes, and the lab names no
// reader for a line that no reader reads.

use super::graph::classes::{classify, has};
use super::read::reader_of;

/// The count the gate made before it counted tokens: the words of `classify` that are not the end of the line.
fn by_classes(text: &str) -> Option<(usize, usize)> {
    let words = classify(text);
    let past = words.iter().filter(|w| !has(w, "END")).nth(super::graph::MAX_WORDS)?;
    Some((past.span.0, text.len()))
}

#[test]
fn counting_tokens_gives_the_span_the_classes_gave() {
    let many = |n: usize, tail: &str| format!("{} {tail}", WORDS.iter().cycle().take(n).copied().collect::<Vec<_>>().join(" "));
    let samples = [
        line_of(&WORDS),
        line_of(&WORDS[..24]),
        many(22, "I'm here. I can't go, it's 7 o'clock!"),
        many(23, "I'm here."),
        many(24, "don't"),
        many(20, "Café żółć 12 3.5 e-mail, you'll go? Yes! :) fine"),
        many(30, "\u{1F600} done"),
        "Alta, Nora Hill and Sam Brook went to Old Mill Road. ".repeat(4),
        String::new(),
    ];
    for text in &samples {
        assert_eq!(over_limit(text), by_classes(text), "{text:?}");
    }
}

#[test]
fn a_contraction_counts_as_its_words_and_the_span_is_the_contraction() {
    // twenty-two words and "I'm" make twenty-four tokens; one more word is the twenty-fifth
    let head = WORDS.iter().cycle().take(22).copied().collect::<Vec<_>>().join(" ");
    assert_eq!(over_limit(&format!("{head} I'm.")), None);
    let text = format!("{head} I'm here.");
    let span = over_limit(&text).expect("twenty-five tokens");
    assert_eq!(span.0, head.len() + 1 + "I'm".len() + 1, "the twenty-fifth token is the word after the contraction");
    // a contraction on the edge: the second word of "I'm" is the twenty-fifth token and the span starts at the contraction
    let head = WORDS.iter().cycle().take(23).copied().collect::<Vec<_>>().join(" ");
    let text = format!("{head} I'm.");
    assert_eq!(over_limit(&text), Some((head.len() + 1, text.len())));
}

#[test]
fn multibyte_words_are_counted_once_and_the_span_is_on_a_boundary() {
    let words: Vec<&str> = ["żółć", "café", "naïve", "日本語", "Ünal"].iter().cycle().take(25).copied().collect();
    let text = line_of(&words);
    let span = over_limit(&text).expect("twenty-five words");
    assert!(text.is_char_boundary(span.0));
    assert!(text[span.0..].starts_with(words[24]), "{:?}", &text[span.0..]);
    assert_eq!(over_limit(&line_of(&words[..24])), None);
}

#[test]
fn the_lab_names_no_reader_for_a_line_over_the_limit() {
    let cx = cx();
    let over = line_of(&WORDS);
    assert_eq!(reader_of(&over, &cx), "limit");
    // the label matches the real analysis: no reading, the span unsupported
    let a = Engine.analyze(&over, &cx);
    assert!(a.readings.is_empty() && a.unsupported.is_some());
    // a line within the limit keeps the name of the reader that reads it
    assert_ne!(reader_of(&line_of(&WORDS[..24]), &cx), "limit");
}

// Bounded search, ties and the limit at every entry (B03D). A search that ran out of budget is incomplete with its cause
// and is no input overflow; readings at one cost are not erased before the listener; the word limit is the same for
// every entry.

use super::graph::verdict::Verdict;
use super::graph::{self, Alt, Exhausted, Note, SearchBudget, Touch};
use crate::mcl::Message;
use crate::plan::turn::Turn;
use crate::plan::{Attachment, ListenerReading, ListenerView, Standing, TurnReadings};

/// The default budgets with one counter set to `n`.
fn with(cause: Exhausted, n: u64) -> SearchBudget {
    let d = SearchBudget::DEFAULT;
    match cause {
        Exhausted::Insertions => SearchBudget { insertions: n, ..d },
        Exhausted::EdgeVisits => SearchBudget { edge_visits: n, ..d },
        Exhausted::Derivations => SearchBudget { derivations: n, ..d },
        Exhausted::PeakItems => SearchBudget { peak_items: n, ..d },
        other => panic!("{other:?} is an old cap, not a budget"),
    }
}

/// Lines of the grammar's own examples that the chart reads, checked and not assumed (at most six): the chart gives a
/// reading of each at the default budget, and the lines of the public reader that the chart itself reads come first.
/// The old selection kept only the lines `examples.tsv` does not list as read and whose public reader is named `graph`;
/// in the test run of 2026-12-20 that selection was empty and three tests failed on "the grammar's examples have lines
/// that only the chart reads" before they tried any budget. No budget of these tests needs the public reader to be the
/// chart: they call the chart reader itself.
fn chart_only_lines(cx: &LanguageContext) -> Vec<String> {
    let file = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../languages/en/examples.tsv")).expect("languages/en/examples.tsv");
    let rows = file.lines().skip(1).filter_map(|l| {
        let f: Vec<&str> = l.splitn(7, '\t').collect();
        (f.len() >= 5 && f[0] == "grammar").then(|| f[3].to_string())
    });
    let mut lines: Vec<String> = rows
        .filter(|l| !l.is_empty() && l.trim() == l && over_limit(l).is_none() && graph::read(l, cx).is_some())
        .collect();
    // `dedup` drops only neighbours, so the list is put in order first
    lines.sort();
    lines.dedup();
    // false sorts before true: the lines the public reader leaves to the chart come first, the order inside each group stays
    lines.sort_by_key(|l| reader_of(l, cx) != "graph");
    lines.truncate(6);
    lines
}

/// The notes that say a search was cut short, by their cause.
fn causes(notes: &[Note]) -> Vec<Exhausted> {
    notes.iter().filter_map(|n| if let Note::Incomplete { cause, .. } = n { Some(*cause) } else { None }).collect()
}

#[test]
fn a_budget_one_below_the_work_cuts_the_chart_with_its_cause_and_the_work_itself_does_not() {
    let cx = cx();
    let lines = chart_only_lines(&cx);
    assert!(!lines.is_empty(), "the grammar's examples have lines that only the chart reads");
    let line = &lines[0];
    let (first, alternatives) = graph::measure(line).expect("a line within the limit");
    let reads = |b: SearchBudget| {
        let watch = graph::Watching::open();
        let got = graph::with_budget(b, || graph::read(line, &cx));
        (got, watch.notes())
    };
    let (full, _) = reads(SearchBudget::DEFAULT);
    assert!(full.is_some(), "{line}: the chart reads it at the default budget");
    for (cause, n) in [(Exhausted::Insertions, first.insertions), (Exhausted::EdgeVisits, first.edge_visits), (Exhausted::PeakItems, first.peak_items)] {
        assert!(n > 0, "{cause:?}: a chart that read a line did some work: {first:?}");
        let (got, notes) = reads(with(cause, n - 1));
        assert!(got.is_none(), "{cause:?}: a cut chart names no winner");
        assert_eq!(causes(&notes), vec![cause], "{cause:?}: {notes:?}");
        for allowed in [n, n + 1] {
            assert_eq!(reads(with(cause, allowed)).0, full, "{cause:?} at {allowed}: the very same reading");
        }
    }
    // the enumeration of the alternatives has its own counter
    let n = alternatives.derivations;
    assert!(n > 0, "{alternatives:?}");
    let all = graph::child_search(line, &cx);
    assert_eq!(all.incomplete, None);
    let cut = graph::with_budget(with(Exhausted::Derivations, n - 1), || graph::child_search(line, &cx));
    assert_eq!(cut.incomplete.map(|c| c.0), Some(Exhausted::Derivations));
    assert!(cut.readings.is_empty(), "a cut enumeration gives no winner");
    assert_eq!(graph::with_budget(with(Exhausted::Derivations, n - 1), || graph::child_readings(line, &cx)), None);
    for allowed in [n, n + 1] {
        let again = graph::with_budget(with(Exhausted::Derivations, allowed), || graph::child_search(line, &cx));
        assert_eq!((again.incomplete, again.readings), (None, all.readings.clone()), "derivations at {allowed}");
    }
}

#[test]
fn a_cut_search_leaves_no_unique_winner_on_the_turn_path_and_is_no_input_overflow() {
    let cx = cx();
    let mut lines = chart_only_lines(&cx);
    assert!(!lines.is_empty());
    // A plain question the turn grammar reads is always among them: it is asked of the chart on the turn path.
    lines.push("Do you have bread?".to_string());
    let mut cut_lines = 0;
    for line in &lines {
        let (whole, _) = read_turn(line, &cx);
        assert!(!whole.gaps.iter().any(|g| matches!(g, Gap::SearchLimit(..))), "{line}: {whole:?}");
        let (read, _) = graph::with_budget(with(Exhausted::Insertions, 0), || read_turn(line, &cx));
        assert_eq!(over_limit(line), None, "{line}: the line is within the limit");
        // A line that an older reader reads whole may never ask the chart; one that asks it is cut with its cause.
        // The plain question is named: it must ask the chart, so the cut cannot be skipped for every line.
        if !read.gaps.iter().any(|g| matches!(g, Gap::SearchLimit(..))) {
            assert_ne!(line, "Do you have bread?", "the plain question asks the chart and is cut: {read:?}");
            assert_eq!(read.turns, whole.turns, "{line}: a line the chart is not asked about reads as it does at the full budget");
            continue;
        }
        cut_lines += 1;
        assert!(read.gaps.contains(&Gap::SearchLimit(0..line.len(), SearchStop::Insertions)), "{line}: {read:?}");
        assert!(read.truncated && !read.declined, "{line}: {read:?}");
        assert!(read.only().is_none() && read.protects_deeds(), "{line}: nothing is a unique, actionable winner");
        assert_ne!(graph::standing(&read), Standing::PassedOn, "{line}: a search cut short is an answer, not an invitation");
    }
    assert!(cut_lines >= 1, "at least the plain question asks the chart: {lines:?}");
}

#[test]
fn a_watch_keeps_what_nested_reads_noted_until_the_outermost_one_closes() {
    let cx = cx();
    let line = chart_only_lines(&cx).into_iter().next().expect("a line only the chart reads");
    let cut = SearchBudget { insertions: 0, ..SearchBudget::DEFAULT };
    graph::with_budget(cut, || graph::read(&line, &cx));
    let outer = graph::Watching::open();
    assert!(outer.notes().is_empty(), "a read with no watch noted nothing");
    {
        let inner = graph::Watching::open();
        graph::with_budget(cut, || graph::read(&line, &cx));
        assert_eq!(causes(&inner.notes()), vec![Exhausted::Insertions]);
    }
    assert_eq!(causes(&outer.notes()), vec![Exhausted::Insertions], "the outer watch sees what the inner one saw");
    drop(outer);
    assert!(graph::Watching::open().notes().is_empty(), "closing the outermost clears the list");
}

fn message(text: &str) -> Message {
    Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

/// A request to buy with the given roles and extra nodes, the speaker being `n1`.
fn buy(act: &str, roles: &str, nodes: &str) -> Message {
    message(&format!("mcl1 {act} sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 {roles} | n1 En speaker{nodes}"))
}

fn alt(message: Message) -> Alt {
    let reading = Engine.analyze("I buy bread.", &cx()).readings.first().cloned().expect("a reading");
    Alt { construction: "test".into(), cost: 3, span: (0, 4), reading, message }
}

/// What a tie of the two messages asks about: none when they are one reading.
fn touches(a: Message, b: Message) -> Option<Vec<Touch>> {
    graph::tie_of("line", vec![alt(a), alt(b)]).map(|tie| tie.touches)
}

#[test]
fn readings_at_one_cost_are_merged_only_when_equal_and_a_difference_that_matters_is_asked_about() {
    let (bread, flour, three) = (
        buy("Request", "theme:n2", " | n2 En D Bread x2"),
        buy("Request", "theme:n2", " | n2 En D Flour x2"),
        buy("Request", "theme:n2", " | n2 En D Bread x3"),
    );
    assert_eq!(touches(bread.clone(), bread.clone()), None, "equal messages are one reading");
    assert_eq!(touches(bread.clone(), flour), Some(vec![Touch::Target]));
    assert_eq!(touches(bread.clone(), three), Some(vec![Touch::Quantity]));
    let mine = buy("Request", "theme:n2", " | n2 En D Axe of:n1");
    let yours = buy("Request", "theme:n2", " | n2 En D Axe of:n3 | n3 En addressee");
    assert_eq!(touches(mine, yours), Some(vec![Touch::Ownership]), "whose axe");
    let from_anyone = buy("Request", "theme:n2 source:n3", " | n2 En D Bread x2 | n3 En unknown");
    let from_you = buy("Request", "theme:n2 source:n3", " | n2 En D Bread x2 | n3 En addressee");
    assert_eq!(touches(from_anyone, from_you), Some(vec![Touch::Ownership]), "from whom");
    let asked = buy("AskIf", "theme:n2", " | n2 En D Bread x2");
    assert_eq!(touches(bread.clone(), asked), Some(vec![Touch::Action]), "a request or a question");
    let at_well = buy("Request", "theme:n2 place:n3", " | n2 En D Bread x2 | n3 En D Well");
    let at_shop = buy("Request", "theme:n2 place:n3", " | n2 En D Bread x2 | n3 En D Shop");
    let tie = graph::tie_of("line", vec![alt(at_well), alt(at_shop)]).expect("two readings");
    assert!(tie.touches.is_empty() && !tie.asks(), "a difference of place alone is not asked about: {tie:?}");
    assert_eq!(tie.alts.iter().map(|a| (a.construction.as_str(), a.cost, a.span)).collect::<Vec<_>>(), vec![("test", 3, (0, 4)); 2]);
}

#[test]
fn the_standing_of_turns_alone_is_the_standing_of_the_listener_reading() {
    let cx = cx();
    let (valid, _) = read_turn("Do you have bread?", &cx);
    assert!(valid.turns.iter().any(|t| t.validate().is_ok()), "{valid:?}");
    let broken = TurnReadings { turns: vec![Turn { moves: Vec::new(), links: Vec::new(), confidence: 50 }], ..TurnReadings::default() };
    let samples = [
        (TurnReadings::default(), Standing::PassedOn),
        (TurnReadings::declined(), Standing::PassedOn),
        (TurnReadings { truncated: true, ..TurnReadings::default() }, Standing::Refused),
        (TurnReadings { gaps: vec![Gap::SearchLimit(0..3, SearchStop::Insertions)], ..TurnReadings::default() }, Standing::Refused),
        (broken, Standing::Refused),
        (valid, Standing::Read),
    ];
    for (read, want) in samples {
        let listener = ListenerReading { turns: read.clone(), ..ListenerReading::default() };
        assert_eq!(graph::standing(&read), want, "{read:?}");
        assert_eq!(listener.standing(), want, "the helper and the listener reading agree: {read:?}");
    }
}

/// The openers with the number of tokens each has: a command, a request and a question.
const OPENERS: [(&str, usize); 3] = [("Give me bread.", 3), ("Sell me two loaves.", 4), ("Do you have bread?", 4)];

fn opened(opener: &str, used: usize, total: usize) -> String {
    format!("{opener} {}.", WORDS.iter().cycle().take(total - used).copied().collect::<Vec<_>>().join(" "))
}

/// Every public entry gives no reading of a line over the limit and says so with the span of the words past it, and
/// none of them calls that a search that ran out.
fn every_entry_refuses(line: &str, span: (usize, usize)) {
    let cx = cx();
    let a = Engine.analyze(line, &cx);
    assert!(a.readings.is_empty() && a.unsupported == Some(span), "{line}: {a:?}");
    let (read, _) = read_turn(line, &cx);
    assert!(read.turns.is_empty() && read.truncated && !read.declined, "{line}: {read:?}");
    assert_eq!(read.gaps, vec![Gap::Unsupported(span.0..span.1)], "{line}: an overflow is `Unsupported`, never `SearchLimit`");
    assert_eq!(graph::standing(&read), Standing::Refused, "{line}");
    let (english, context) = (English::without_settings(), Context::default());
    assert!(english.read_direct(line, &context).candidates.is_empty(), "{line}");
    assert!(english.read(line, &context).candidates.is_empty(), "{line}");
    let turn = english.read_turn(line, &context);
    assert!(turn.turns.is_empty() && turn.truncated, "{line}: {turn:?}");
    let taught = Attachment::default();
    let listener = english.read_for_listener(line, &context, &ListenerView::bare(&taught));
    assert!(listener.turns.turns.is_empty() && listener.standing() == Standing::Refused, "{line}: {listener:?}");
    assert!(graph::read(line, &cx).is_none(), "{line}");
    assert_eq!(graph::view(line, &cx).verdict, Verdict::Unread, "{line}");
    assert!(graph::expect(line).is_empty(), "{line}");
    assert_eq!(graph::child_readings(line, &cx), Some(Vec::new()), "{line}");
    assert_eq!(graph::measure(line), None, "{line}: the chart is not asked");
}

#[test]
fn twenty_three_and_twenty_four_tokens_after_a_command_are_in_and_twenty_five_are_out_at_every_entry() {
    let cx = cx();
    let mut refused = 0;
    for (opener, used) in OPENERS {
        for total in [23usize, 24, 25] {
            let line = opened(opener, used, total);
            if total < 25 {
                assert_eq!(over_limit(&line), None, "{line}");
                assert!(graph::measure(&line).is_some(), "{line}: the chart is asked");
                if opener.starts_with("Do you") {
                    let (read, _) = read_turn(&line, &cx);
                    assert!(!read.turns.is_empty(), "{line}: {read:?}");
                }
                continue;
            }
            let span = over_limit(&line).unwrap_or_else(|| panic!("{line}: twenty-five tokens are over the limit"));
            assert_eq!(span.1, line.len(), "{line}");
            let last = WORDS[(total - used - 1) % WORDS.len()];
            assert!(line[span.0..].starts_with(last), "{line}: {:?}", &line[span.0..]);
            every_entry_refuses(&line, span);
            refused += 1;
        }
    }
    assert_eq!(refused, OPENERS.len());
}

#[test]
fn numbers_punctuation_and_adjacent_sentences_count_at_the_limit_as_the_classes_count_them() {
    let head = |n: usize| WORDS.iter().cycle().take(n).copied().collect::<Vec<_>>().join(" ");
    // (line, over the limit): the tokens are words and numbers, marks and the end of a sentence are not
    let samples = [
        (format!("{} 7.", head(23)), false),
        (format!("{} 7 8.", head(23)), true),
        (format!("{}, {}; {}!", head(8), head(8), head(8)), false),
        (format!("{}, {}; {}!", head(8), head(8), head(9)), true),
        (format!("{}. {}.", head(12), head(12)), false),
        (format!("{}. {}. {}?", head(8), head(8), head(9)), true),
        (format!("{} don't.", head(23)), true),
        (format!("{} café.", head(23)), false),
        (format!("{} café żółć.", head(23)), true),
    ];
    for (text, over) in &samples {
        assert_eq!(over_limit(text), by_classes(text), "{text:?}");
        assert_eq!(over_limit(text).is_some(), *over, "{text:?}");
    }
    assert!(samples.iter().any(|s| s.1) && samples.iter().any(|s| !s.1));
}

#[test]
fn the_work_of_the_longest_accepted_lines_is_counted_and_stays_under_the_default_budgets() {
    let natural = "Good morning, I would like to buy two loaves of bread and a bag of flour for the baker at the market in town.";
    let salad = line_of(&WORDS[..24]);
    let d = SearchBudget::DEFAULT;
    for line in [natural, salad.as_str()] {
        assert_eq!(over_limit(line), None, "{line}");
        let (first, all) = graph::measure(line).expect("within the limit");
        println!("B03D work of {line:?}: first-only {first:?}, with alternatives {all:?}");
        for work in [first, all] {
            assert!(work.insertions < d.insertions && work.edge_visits < d.edge_visits, "{line}: {work:?}");
            assert!(work.derivations < d.derivations && work.peak_items < d.peak_items, "{line}: {work:?}");
        }
        assert_eq!(graph::measure(line), Some((first, all)), "the same line, the same work");
    }
}

/// Every cause of a cut search has its own neutral stop with the same name: none is merged with another, none is lost.
#[test]
fn every_cause_of_a_cut_search_has_its_own_neutral_stop() {
    let all = [
        Exhausted::Insertions,
        Exhausted::EdgeVisits,
        Exhausted::Derivations,
        Exhausted::PeakItems,
        Exhausted::Visits,
        Exhausted::Depth,
        Exhausted::Cycle,
        Exhausted::Alternatives,
    ];
    let mut named: Vec<String> = Vec::new();
    for cause in all {
        let stop = SearchStop::from(cause);
        assert_eq!(format!("{stop:?}"), format!("{cause:?}"), "{cause:?}");
        named.push(format!("{stop:?}"));
    }
    named.sort();
    named.dedup();
    assert_eq!(named.len(), all.len(), "{named:?}");
}

/// A line of `total` tokens: an actionable start ("Give me bread"), filler, and a tail that ends in a negation.
fn taken_back(total: usize) -> String {
    let fill = WORDS.iter().cycle().take(total - 7).copied().collect::<Vec<_>>().join(" ");
    format!("Give me bread {fill} and I do not.")
}

#[test]
fn an_actionable_start_with_a_tail_that_takes_it_back_is_no_deed_at_twenty_three_twenty_four_and_twenty_five_tokens() {
    let cx = cx();
    for total in [23usize, 24] {
        let line = taken_back(total);
        assert_eq!(over_limit(&line), None, "{line}");
        let (first, _) = graph::measure(&line).expect("within the limit: the chart is asked");
        assert!(first.insertions > 0 && first.edge_visits > 0, "{first:?}");
        // the line is read whole or not at all: the actionable start alone is never the deed
        let (read, _) = read_turn(&line, &cx);
        assert!(read.protects_deeds(), "{total} tokens: {read:?}");
        // a budget of the work itself cuts nothing, one below cuts the chart with its own cause
        for (cause, work) in [(Exhausted::Insertions, first.insertions), (Exhausted::EdgeVisits, first.edge_visits)] {
            for (allowed, cut) in [(work - 1, true), (work, false), (work + 1, false)] {
                let watch = graph::Watching::open();
                let got = graph::with_budget(with(cause, allowed), || graph::read(&line, &cx));
                assert_eq!(causes(&watch.notes()).contains(&cause), cut, "{total} tokens, {cause:?} at {allowed} of {work}");
                if cut {
                    assert!(got.is_none(), "{total} tokens, {cause:?}: a cut chart names no winner");
                }
            }
        }
    }
    let line = taken_back(25);
    let span = over_limit(&line).expect("twenty-five tokens are over the limit");
    assert_eq!(&line[span.0..], "not.", "the twenty-fifth token is the negation that ends the line");
    every_entry_refuses(&line, span);
    let (read, _) = read_turn(&line, &cx);
    assert!(read.only().is_none() && read.protects_deeds(), "{read:?}");
    assert_eq!(graph::measure(&line), None, "the chart is not asked, so no budget of it applies");
    let (zero, _) = graph::with_budget(with(Exhausted::Insertions, 0), || read_turn(&line, &cx));
    assert_eq!(zero.gaps, vec![Gap::Unsupported(span.0..span.1)], "an overflow stays an overflow under any budget");
}
