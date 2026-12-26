//! Tests of manner (packet 4L10): the four speech forms of the five messages, the whole form against
//! the bench's report, the read-back of the short, restarted and cut-off forms, and that no example
//! panics in any manner.

use super::compose::Style;
use super::constructions::{Gap, Who};
use super::manner::{is_content, say_manner, WHOLE};
use crate::english::adapt::reading_to_mcl;
use crate::english::{Engine, LanguageContext, LanguageEngine};
use crate::mcl::{Ent, Manner, Message};

const ON: Style = Style { contract: true };
const COMPOSE_EXAMPLES: &str = include_str!("../../../../docs/bench/compose-examples.txt");
const EXAMPLES: &str = include_str!("../../../../docs/mcl-examples.txt");

const SHORT: Manner = Manner { brevity: 2, ..WHOLE };
const BROKEN: Manner = Manner { broken: true, ..WHOLE };
const CUT_OFF: Manner = Manner { cut_off: true, ..WHOLE };

/// The sex of the people of the tests, as the bench has it: odd ids are men, even ids women.
fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

/// The English of a message in a manner, through the bench's own speaker, addressee and style.
fn said(text: &str, m: Manner) -> Result<String, Gap> {
    let msg = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    let tomas = |e: &Ent| (*e == Ent::Speaker).then(|| "Tomas".to_string());
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &tomas };
    say_manner(&msg, &who, ON, m)
}

/// The reader's first reading of a text, spelled; "none" when the reader has no reading.
fn read_back(text: &str) -> String {
    let cx = LanguageContext::everything();
    let analysis = Engine.analyze(text, &cx);
    analysis.readings.first().map_or_else(|| "none".to_string(), |r| crate::mcl::implied::fill(reading_to_mcl(r).0).spell())
}

// The five messages: a feeling, a want (the lexicon has no "want", so a need), a statement of quality,
// a wh-question and a yes-no question.
const FEELING: &str = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Feel agent:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Hunger";
const WANT: &str = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Need agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Bread";
const QUALITY: &str = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready";
const WH: &str = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Baker given | n2 En asked";
const YES_NO: &str = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Baker given | n2 En D Ready";

#[test]
fn whole_short_broken() {
    // Each row: the message, then its whole, short, restarted and cut-off text, as a speaker says them.
    let rows = [
        (FEELING, "I'm hungry.", "Hungry.", "I - I'm hungry.", "I'm hungry..."),
        (WANT, "I need bread.", "I need bread.", "I - I need bread.", "I need..."),
        (QUALITY, "The bread is ready.", "Bread ready.", "The - the bread is ready.", "The bread is..."),
        (WH, "Where is the baker?", "Where's the baker?", "Where - where is the baker?", "Where is the baker..."),
        (YES_NO, "Is the baker ready?", "Baker ready?", "Is - is the baker ready?", "Is the baker..."),
    ];
    for (text, whole, short, restart, cut) in rows {
        assert_eq!(said(text, WHOLE).unwrap(), whole, "whole of {text}");
        assert_eq!(said(text, SHORT).unwrap(), short, "short of {text}");
        assert_eq!(said(text, BROKEN).unwrap(), restart, "restart of {text}");
        assert_eq!(said(text, CUT_OFF).unwrap(), cut, "cut off of {text}");
    }
}

#[test]
fn whole_is_today() {
    // Whole gives exactly the text the composer gave before manners, over the bench's report. A line
    // of the report is "ID | message | text | en: ..."; a gap is written "gap: ..." and is skipped.
    let mut compared = 0;
    for line in COMPOSE_EXAMPLES.lines() {
        let Some((left, _en)) = line.rsplit_once(" | en: ") else { continue };
        let Some((id, rest)) = left.split_once(" | ") else { continue };
        let Some((msg, said_text)) = rest.rsplit_once(" | ") else { continue };
        if said_text.starts_with("gap:") {
            continue;
        }
        let got = said(msg, WHOLE).unwrap_or_else(|g| panic!("{msg}: {g:?}"));
        // the manners' path says a list that differs in one thing as one clause
        let said_text = if id == "E20" { "I need a bed and a good meal." } else { said_text };
        assert_eq!(got, said_text, "whole differs from the report for {msg}");
        compared += 1;
    }
    assert!(compared >= 40, "only {compared} lines compared");
}

/// The short lines that do not read back as their whole lines, with the reason for each. The test
/// asserts that exactly these fail, in this order; a line that starts to read back must leave the table.
const GAPS: [(&str, &str); 3] = [
    (
        "Hungry.",
        "the whole line 'I'm hungry.' reads as Be with its quality unknown (the reader has no reading of the \
         feeling adjective: its gap), and a bare adjective has no reading at all",
    ),
    ("Bread ready.", "a clause without its copula has no reading"),
    ("Baker ready?", "a yes-no question without its copula has no reading, and the whole question has none either"),
];

#[test]
fn short_reads_back() {
    let rows = [(FEELING, "Hungry."), (WANT, "I need bread."), (QUALITY, "Bread ready."), (WH, "Where's the baker?"), (YES_NO, "Baker ready?")];
    let mut failing = Vec::new();
    for (text, short) in rows {
        let whole = read_back(&said(text, WHOLE).unwrap());
        let got = said(text, SHORT).unwrap();
        assert_eq!(got, short, "short of {text}");
        let back = read_back(&got);
        if whole == "none" || back != whole {
            failing.push(short);
        }
    }
    let expected: Vec<&str> = GAPS.iter().map(|(text, _)| *text).collect();
    assert_eq!(failing, expected, "the gaps that fail are not the table of gaps");
    for (text, reason) in GAPS {
        assert!(!reason.is_empty(), "{text} has no reason");
    }
}

#[test]
fn a_restart_reads_as_the_plain_line_or_not_at_all() {
    // A restarted line says its first word again: it is read through as the line itself, never as another.
    for text in [FEELING, WANT, QUALITY, WH, YES_NO] {
        let whole = read_back(&said(text, WHOLE).unwrap());
        let restarted = said(text, BROKEN).unwrap();
        let back = read_back(&restarted);
        assert!(back == "none" || back == whole, "{restarted} is read as {back}");
    }
}

#[test]
fn cut_off_lines_mark_the_missing_role() {
    // A cut-off line reads with the part it lacks marked unknown, in that part's role: the object of
    // "need" (theme), the quality of "be" (quality). "Where is the baker..." lacks nothing, so it reads
    // as its whole line does. The reader's gap for "hungry" is named on the feeling row.
    let rows: [(&str, Option<&str>); 5] = [
        (WANT, Some("theme:n2")),
        (QUALITY, Some("quality:n2")),
        (WH, None),
        (YES_NO, Some("quality:n2")),
        // "hungry" is a quality the reader knows, so the cut line reads as it does whole
        (FEELING, None),
    ];
    for (text, role) in rows {
        let cut = said(text, CUT_OFF).unwrap();
        let back = read_back(&cut);
        match role {
            Some(role) => {
                assert!(back.contains(role), "{cut} does not mark {role} unknown: {back}");
                assert!(back.contains("n2 En unknown"), "{cut} marks no part unknown: {back}");
            }
            None => assert_eq!(back, read_back(&said(text, WHOLE).unwrap()), "{cut} reads differently from its whole line"),
        }
    }
}

#[test]
fn cut_off_lines_keep_a_content_word() {
    // A cut-off line always keeps a content word: "Is the baker...", never "Is...".
    for text in [FEELING, WANT, QUALITY, WH, YES_NO] {
        let cut = said(text, CUT_OFF).unwrap();
        let kept = cut.trim_end_matches("...");
        assert!(kept.split_whitespace().any(|w| is_content(w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\''))), "{cut} keeps no content word");
    }
}

#[test]
fn every_manner_composes_or_gaps() {
    // No example panics in any manner; a line that cannot be clipped is a gap, not a panic.
    let mut count = 0;
    for line in EXAMPLES.lines() {
        let text = if let Some(t) = line.strip_prefix("mcl: ") {
            t
        } else if let Some((_, t)) = line.trim_start().strip_prefix("say to:").and_then(|r| r.split_once("msg: ")) {
            t
        } else {
            continue;
        };
        let Ok(msg) = Message::parse(text) else { continue };
        let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
        for m in [WHOLE, SHORT, BROKEN, CUT_OFF] {
            let _ = say_manner(&msg, &who, ON, m);
        }
        count += 1;
    }
    assert!(count >= 40, "only {count} messages tried");
}

#[test]
fn bare_adjective_after_feel() {
    // A verb of feeling takes any adjective, not only the copula's feelings: "I feel calm." becomes "Calm.".
    use super::plan::{Arg, Clause, ClauseType, Det, Function, NounGroup, NounHead, Number, Person, Pronoun, Tense, VerbGroup};
    let speaker = Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Pronoun(Pronoun { person: Person::First, number: Number::Singular, case: super::plan::Case::Subject, sex: None }),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    });
    let calm = Clause {
        kind: ClauseType::Statement,
        verb: VerbGroup { lemma: "feel", tense: Tense::Present, perfect: false, progressive: false, passive: false, modal: None, negative: false },
        args: vec![(Function::Subject, speaker), (Function::Complement, Arg::Adj("calm"))],
        adjuncts: Vec::new(),
        joined: Vec::new(),
    };
    let style = ON;
    assert_eq!(super::compose::compose_in(&calm, style, WHOLE).unwrap(), "I feel calm.");
    assert_eq!(super::compose::compose_in(&calm, style, SHORT).unwrap(), "Calm.");
}

#[test]
fn a_mannered_list_is_merged() {
    let line = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op And n1 n4 n6 | n1 Ev Sell agent:n2 theme:n3 | n2 En speaker | n3 En D Basket q:Plural | n4 Ev Sell agent:n2 theme:n5 | n5 En D Candle q:Plural | n6 Ev Sell agent:n2 theme:n7 | n7 En D Cup q:Plural";
    assert_eq!(said(line, WHOLE).unwrap(), "I sell baskets, candles and cups.");
}
