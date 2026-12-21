//! A test-only English fixture behind the neutral port (O02.03, packet B02D), and the refusal and delegation cases of
//! O02.02 read through it.
//!
//! [`Fixture`] is a deterministic `LanguagePort` double: twenty intents, each with a fixture graph written here and five
//! English surface lines, and no lexicon, grammar, runtime language choice or translated game content of its own.
//! It stands in for an adapter so that the contract can be asked what no ordinary adapter would be forced to say: the
//! same question answered, refused by a gap, cut short, passed on or left tied. Only English lines are used; nothing here
//! claims cross-language coverage.

use super::turn::{Move, Scope, Turn, TurnReadings};
use super::{Candidate, Gap, LanguagePort, ListenerFacts, ListenerReading, Readings, Standing, Wording};
use crate::concepts::Concept;
use crate::english::{compat, port::English, Analysis, Engine, LanguageContext, LanguageEngine};
use crate::mcl::{Context, Manner, Message};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

/// One thing a speaker means, its graph, and five ways of saying it.
struct Intent {
    message: Message,
    lines: Vec<String>,
}

fn cap(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

const SELL: &str = "n0 Ev Sell agent:n1 theme:n2 recipient:n3 | n1 En {A} | n2 En D {C} | n3 En {B}";
const HAVE: &str = "n0 Ev Have agent:n1 theme:n2 | n1 En {A} | n2 En D {C}";
const BUY: &str = "n0 Ev Buy agent:n1 theme:n2 | n1 En {A} | n2 En D {C}";
const BARE: &str = "n0 En unknown";

/// The goods of the fixture: how English says them, and their row of the legend.
const GOODS: [(&str, &str); 3] = [("bread", "Bread"), ("flour", "Flour"), ("axes", "Axe")];

/// One class of intents: an act, the shape of its event, who does it to whom, five lines, and which goods it is about.
struct Class {
    act: &'static str,
    body: &'static str,
    agent: &'static str,
    other: &'static str,
    lines: [&'static str; 5],
    goods: &'static [usize],
}

const CLASSES: [Class; 10] = [
    Class { act: "Offer", body: SELL, agent: "speaker", other: "addressee", lines: ["I sell {n}.", "I can sell you {n}.", "{N} for sale.", "I have {n} to sell you.", "Want to buy {n} from me?"], goods: &[0, 1, 2] },
    Class { act: "Request", body: SELL, agent: "addressee", other: "speaker", lines: ["Sell me {n}.", "Please sell me {n}.", "Could you sell me {n}?", "I would like to buy {n} from you.", "Let me have {n} for coin."], goods: &[0, 1, 2] },
    Class { act: "AskIf", body: SELL, agent: "addressee", other: "speaker", lines: ["Do you sell {n}?", "Are you selling {n}?", "Is {n} for sale here?", "Can I buy {n} here?", "Have you {n} to sell?"], goods: &[0, 2] },
    Class { act: "AskIf", body: HAVE, agent: "addressee", other: "", lines: ["Do you have {n}?", "Have you got {n}?", "Got any {n}?", "Is there {n} with you?", "Might you have {n}?"], goods: &[0, 1, 2] },
    Class { act: "Assert", body: HAVE, agent: "speaker", other: "", lines: ["I have {n}.", "I've got {n}.", "I own {n}.", "{N} is with me.", "I am holding {n}."], goods: &[0, 2] },
    Class { act: "Assert", body: BUY, agent: "speaker", other: "", lines: ["I buy {n}.", "I am buying {n}.", "I will take {n}.", "I want to buy {n}.", "I purchase {n}."], goods: &[0, 2] },
    Class { act: "Promise", body: BUY, agent: "speaker", other: "", lines: ["I will buy {n}.", "I promise to buy {n}.", "I shall buy {n}.", "I'll buy {n}.", "You have my word I buy {n}."], goods: &[1] },
    Class { act: "Assert", body: SELL, agent: "speaker", other: "addressee", lines: ["I always sell {n}.", "Selling {n} is my trade.", "{N} is what I sell.", "I deal in {n}.", "My stall sells {n}."], goods: &[0, 2] },
    Class { act: "Greet", body: BARE, agent: "", other: "", lines: ["Hello.", "Hi there.", "Good day.", "Greetings.", "Well met."], goods: &[0] },
    Class { act: "Deny", body: BARE, agent: "", other: "", lines: ["No.", "Not so.", "That is not true.", "I deny it.", "Never."], goods: &[0] },
];

/// The twenty intents, in a fixed order.
fn intents() -> Vec<Intent> {
    let mut all = Vec::new();
    for class in &CLASSES {
        for &g in class.goods {
            let (goods, concept) = GOODS[g];
            let body = class.body.replace("{A}", class.agent).replace("{B}", class.other).replace("{C}", concept);
            let text = format!("mcl1 {} sp:speaker ad:addressee c:Sure s:None | {body}", class.act);
            let message = Message::parse(&text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
            let lines = class.lines.iter().map(|l| l.replace("{n}", goods).replace("{N}", &cap(goods))).collect();
            all.push(Intent { message, lines });
        }
    }
    all
}

/// The double: it knows the lines of its intents and nothing else, and it writes down every text it is asked to read.
struct Fixture {
    intents: Vec<Intent>,
    log: RefCell<Vec<String>>,
}

impl Fixture {
    fn new() -> Self {
        Self { intents: intents(), log: RefCell::new(Vec::new()) }
    }

    fn reads(&self) -> usize {
        self.log.borrow().len()
    }
}

impl LanguagePort for Fixture {
    fn read(&self, text: &str, _: &Context) -> Readings {
        self.log.borrow_mut().push(text.to_string());
        let found = self.intents.iter().find(|i| i.lines.iter().any(|l| l == text));
        Readings {
            candidates: found.map(|i| Candidate { source: 0..text.len(), meaning: i.message.clone(), confidence: 100 }).into_iter().collect(),
            gaps: Vec::new(),
        }
    }

    fn word(&self, message: &Message, _: &Context, _: Manner) -> Option<Wording> {
        let said = self.intents.iter().find(|i| &i.message == message)?;
        Some(Wording { text: said.lines[0].clone(), lost: Vec::new() })
    }
}

/// A listener who knows and says everything, and one who has learnt nothing.
fn listeners() -> [ListenerFacts; 2] {
    let every = Concept::every();
    [ListenerFacts { knows: every.clone(), says: every, ..ListenerFacts::default() }, ListenerFacts::default()]
}

#[test]
fn the_fixture_has_twenty_intents_of_five_distinct_lines_and_twenty_distinct_meanings() {
    let all = intents();
    assert_eq!(all.len(), 20);
    assert!(all.iter().all(|i| i.lines.len() == 5));
    let lines: BTreeSet<&str> = all.iter().flat_map(|i| i.lines.iter().map(String::as_str)).collect();
    assert_eq!(lines.len(), 100, "no line is said for two intents");
    let meanings: BTreeSet<String> = all.iter().map(|i| i.message.spell()).collect();
    assert_eq!(meanings.len(), 20);
}

#[test]
fn every_surface_variant_of_an_intent_reads_to_the_fixture_graph_of_that_intent() {
    let fixture = Fixture::new();
    let [facts, _] = listeners();
    let mut read = 0;
    for intent in &fixture.intents {
        for line in &intent.lines {
            let before = fixture.reads();
            let reading = fixture.read_for_listener(line, &Context::default(), &facts.view());
            assert_eq!(fixture.reads(), before + 1, "one read of the adapter for {line:?}");
            assert_eq!(reading.standing(), Standing::Read, "{line:?}");
            let turn = reading.turns.only().unwrap_or_else(|| panic!("{line:?} reads as one complete turn"));
            assert_eq!(turn.validate_in(line), Ok(()));
            let [only] = turn.moves.as_slice() else { panic!("{line:?}: one move") };
            assert_eq!((only.source.clone(), only.scope), (0..line.len(), Scope::Direct), "{line:?}");
            // an adapter's message is read with what it implies written in (`mcl::implied`)
            assert_eq!(only.meaning, crate::mcl::implied::fill_in_place(intent.message.clone()), "{line:?} is said for the same meaning as the others of its intent");
            assert!(reading.hints.is_empty() && reading.attached.is_empty());
            read += 1;
        }
    }
    assert_eq!(read, 100);
}

#[test]
fn the_fixture_words_each_meaning_and_reads_its_own_wording_back() {
    let fixture = Fixture::new();
    let [facts, _] = listeners();
    let (context, manner) = (Context::default(), crate::english::manner::WHOLE);
    for intent in &fixture.intents {
        let said = fixture.word(&intent.message, &context, manner).expect("every intent has a wording");
        assert!(said.lost.is_empty());
        assert_eq!(said.text, intent.lines[0]);
        let back = fixture.read_for_listener(&said.text, &context, &facts.view());
        assert_eq!(back.turns.only().map(|t| &t.moves[0].meaning), Some(&crate::mcl::implied::fill_in_place(intent.message.clone())));
    }
    // a meaning it was not given is not wordable, and a line it does not know is passed on
    let other = Message::parse("mcl1 Thank sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    assert!(fixture.word(&other, &context, manner).is_none());
    assert_eq!(fixture.read_for_listener("Nothing like it.", &context, &facts.view()).standing(), Standing::PassedOn);
}

/// The ordinary English adapter and the fixture side by side, with no world to edit: reading changes nothing in
/// either, and where English reads a line as the fixture does the two agree.
#[test]
fn the_ordinary_english_read_and_the_fixture_read_of_the_same_lines_are_pure_and_agree_where_both_say_a_greeting() {
    let (fixture, english) = (Fixture::new(), English::without_settings());
    let [facts, _] = listeners();
    let context = Context::default();
    let mut compared = 0;
    for intent in &fixture.intents {
        for line in &intent.lines {
            let (ours, theirs) = (fixture.read_for_listener(line, &context, &facts.view()), english.read_for_listener(line, &context, &facts.view()));
            // nothing is kept between reads: the same line read again gives the same reading, from either adapter
            assert_eq!(ours, fixture.read_for_listener(line, &context, &facts.view()));
            assert_eq!(theirs, english.read_for_listener(line, &context, &facts.view()), "{line:?}");
            // whatever English makes of the line has the shape of a turn for this very line
            assert!(theirs.turns.turns.iter().all(|t| t.validate_in(line).is_ok()), "{line:?}");
            compared += 1;
        }
    }
    assert_eq!(compared, 100);
    // The two lines whose English readings the adapter tests already pin: a greeting, and a question about goods held.
    let hello = fixture.read_for_listener("Hello.", &context, &facts.view());
    let ours = hello.turns.only().expect("the fixture reads the greeting as one turn");
    let theirs = english.read("Hello.", &context).candidates;
    assert_eq!(theirs.len(), 1);
    assert_eq!(ours.moves[0].meaning, theirs[0].meaning);
    assert_eq!(ours.moves[0].source, theirs[0].source);
    let ask = fixture.read_for_listener(QUESTION, &context, &facts.view());
    let ours = ask.turns.only().expect("the fixture reads the question as one turn");
    let theirs = english.read_direct(QUESTION, &context).candidates;
    assert_eq!(theirs.len(), 1);
    assert_eq!((ours.moves[0].meaning.act, ours.moves[0].source.clone()), (theirs[0].meaning.act, theirs[0].source.clone()));
    assert_eq!(ours.moves[0].meaning.act.name(), "AskIf");
}

#[test]
fn one_listeners_vocabulary_and_the_order_of_listeners_change_nothing_the_fixture_says() {
    let fixture = Fixture::new();
    let [knowing, ignorant] = listeners();
    let context = Context::default();
    let lines: Vec<&String> = fixture.intents.iter().flat_map(|i| i.lines.iter()).collect();
    let ask = |facts: &ListenerFacts, line: &str| fixture.read_for_listener(line, &context, &facts.view());
    let forward: Vec<(ListenerReading, ListenerReading)> = lines.iter().map(|l| (ask(&knowing, l), ask(&ignorant, l))).collect();
    let backward: Vec<(ListenerReading, ListenerReading)> = lines.iter().rev().map(|l| { let b = ask(&ignorant, l); (ask(&knowing, l), b) }).collect();
    assert_eq!(forward.len(), 100);
    for (i, (first, second)) in forward.iter().enumerate() {
        assert_eq!(first, second, "{:?}: the fixture asks nothing of the vocabulary", lines[i]);
        assert_eq!((first, second), (&backward[99 - i].0, &backward[99 - i].1), "{:?}: the order of listeners is no matter", lines[i]);
    }
    assert_eq!(fixture.reads(), 400);
}

// ---- the same question in every standing (O02.02, B02D) ----

const QUESTION: &str = "Do you have bread?";

#[derive(Clone, Copy, Debug)]
enum Answer {
    /// The adapter answers the question.
    Read,
    /// An explicit gap: no turn.
    Gap,
    /// A search cut short: no turn.
    Cut,
    /// The line is not its kind of line at all.
    Pass,
    /// Two readings of equal confidence that differ.
    Tied,
    /// An answer with a gap beside it.
    ReadWithGap,
    /// An answer from a search cut short.
    ReadCut,
}

/// An adapter that answers `QUESTION` as scripted, may attach a plausible English analysis of it (the temptation of a
/// refusal), and counts its reads.
struct Scripted {
    answer: Answer,
    attach: bool,
    reads: Cell<usize>,
}

fn question_turn(concept: &str, confidence: u8) -> Turn {
    let text = format!("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D {concept}");
    let meaning = Message::parse(&text).unwrap();
    Turn { moves: vec![Move { source: 0..QUESTION.len(), scope: Scope::Direct, meaning, slots: Vec::new(), marks: Default::default() }], links: Vec::new(), confidence }
}

impl LanguagePort for Scripted {
    fn read(&self, _: &str, _: &Context) -> Readings {
        Readings::default()
    }

    fn word(&self, _: &Message, _: &Context, _: Manner) -> Option<Wording> {
        None
    }

    fn read_turn(&self, _: &str, _: &Context) -> TurnReadings {
        self.reads.set(self.reads.get() + 1);
        let all = 0..QUESTION.len();
        let base = TurnReadings::default();
        match self.answer {
            Answer::Read => TurnReadings { turns: vec![question_turn("Bread", 90)], ..base },
            Answer::Gap => TurnReadings { gaps: vec![Gap::Unsupported(all)], ..base },
            Answer::Cut => TurnReadings { truncated: true, ..base },
            Answer::Pass => TurnReadings::declined(),
            Answer::Tied => TurnReadings { turns: vec![question_turn("Bread", 70), question_turn("Flour", 70)], ..base },
            Answer::ReadWithGap => TurnReadings { turns: vec![question_turn("Bread", 90)], gaps: vec![Gap::Unknown(12..17)], ..base },
            Answer::ReadCut => TurnReadings { turns: vec![question_turn("Bread", 90)], truncated: true, ..base },
        }
    }

    fn read_for_listener(&self, text: &str, context: &Context, _: &super::ListenerView<'_>) -> ListenerReading {
        let attached = if self.attach { compat::attach(Engine.analyze(text, &LanguageContext::everything())) } else { Default::default() };
        ListenerReading { turns: self.read_turn(text, context), hints: Default::default(), attached }.checked(text)
    }
}

#[test]
fn the_same_question_is_read_refused_passed_on_or_left_open_and_nothing_revives_a_refusal() {
    let everything = LanguageContext::everything();
    let fresh = Engine.analyze(QUESTION, &everything);
    assert!(!fresh.readings.is_empty(), "English has a plausible reading of the question to offer");
    // (answer, standing, one complete turn)
    let table = [
        (Answer::Read, Standing::Read, true),
        (Answer::Gap, Standing::Refused, false),
        (Answer::Cut, Standing::Refused, false),
        (Answer::Pass, Standing::PassedOn, false),
        (Answer::Tied, Standing::Read, false),
        (Answer::ReadWithGap, Standing::Read, false),
        (Answer::ReadCut, Standing::Read, false),
    ];
    let [facts, _] = listeners();
    for (answer, standing, complete) in table {
        for attach in [true, false] {
            let port = Scripted { answer, attach, reads: Cell::new(0) };
            let reading = port.read_for_listener(QUESTION, &Context::default(), &facts.view());
            assert_eq!(port.reads.get(), 1, "{answer:?}: one primary read");
            assert_eq!(reading.standing(), standing, "{answer:?}");
            assert_eq!(reading.turns.only().is_some(), complete, "{answer:?}");
            assert!(!complete || reading.turns.protects_deeds(), "{answer:?}: a question never acts");
            let given = compat::analysis_for(&reading, QUESTION, &everything);
            // a consumer's analysis never asks the port again, and a refusal gives it no reading at all
            assert_eq!(port.reads.get(), 1, "{answer:?}: no second read");
            match (standing, attach) {
                (Standing::Refused, _) => assert!(given.readings.is_empty() && given.sentences.is_empty(), "{answer:?} attach={attach}: {given:?}"),
                // an attached analysis is the adapter's own; with none, a line passed on is read by English once
                (Standing::PassedOn, false) => assert_eq!(given, fresh, "{answer:?}"),
                (Standing::Read, false) => assert_eq!(given, Analysis::default(), "{answer:?}"),
                (_, true) => assert_eq!(given, fresh, "{answer:?}"),
            }
        }
    }
}

#[test]
fn a_tie_a_gap_and_a_cut_search_beside_an_answer_keep_every_deed_from_it() {
    let [facts, _] = listeners();
    for answer in [Answer::Tied, Answer::ReadWithGap, Answer::ReadCut] {
        let port = Scripted { answer, attach: false, reads: Cell::new(0) };
        let reading = port.read_for_listener(QUESTION, &Context::default(), &facts.view());
        assert_eq!(reading.standing(), Standing::Read, "{answer:?}: the graph is read");
        assert!(reading.turns.only().is_none() && reading.turns.protects_deeds(), "{answer:?}");
    }
}

#[test]
fn the_answer_for_one_listener_is_the_same_whichever_listener_is_asked_first() {
    let [knowing, ignorant] = listeners();
    for answer in [Answer::Read, Answer::Gap, Answer::Cut, Answer::Pass, Answer::Tied] {
        let port = Scripted { answer, attach: true, reads: Cell::new(0) };
        let ask = |facts: &ListenerFacts| port.read_for_listener(QUESTION, &Context::default(), &facts.view());
        let (a1, b1) = (ask(&knowing), ask(&ignorant));
        let (b2, a2) = (ask(&ignorant), ask(&knowing));
        assert_eq!((&a1, &b1), (&a2, &b2), "{answer:?}");
        assert_eq!(port.reads.get(), 4, "{answer:?}: one read for each delivery to each listener");
    }
}
