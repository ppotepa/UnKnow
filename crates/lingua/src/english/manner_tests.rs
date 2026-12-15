//! Tests of manner (packet 4L10): the three speech forms of five messages, the whole form against the
//! bench's report, the read-back of the short and broken forms, and that no example panics in any manner.

use super::compose::Style;
use super::constructions::{Gap, Who};
use super::manner::{say_manner, WHOLE};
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
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity };
    say_manner(&msg, &who, ON, m)
}

/// The reader's first reading of a text, spelled; "none" when the reader has no reading.
fn read_back(text: &str) -> String {
    let cx = LanguageContext::everything();
    let analysis = Engine.analyze(text, &cx);
    analysis.readings.first().map_or_else(|| "none".to_string(), |r| reading_to_mcl(r).0.spell())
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
    // Each row: the message, then its whole, short and broken text, as a speaker says them.
    let rows = [
        (FEELING, "I'm hungry.", "Hungry.", "I - I'm hungry."),
        (WANT, "I need bread.", "Need bread.", "I - I need bread."),
        (QUALITY, "The bread is ready.", "Bread ready.", "The bread is..."),
        (WH, "Where is the baker?", "Where's the baker?", "Where is..."),
        (YES_NO, "Is the baker ready?", "Baker ready?", "Is..."),
    ];
    for (text, whole, short, broken) in rows {
        assert_eq!(said(text, WHOLE).unwrap(), whole, "whole of {text}");
        assert_eq!(said(text, SHORT).unwrap(), short, "short of {text}");
        assert_eq!(said(text, BROKEN).unwrap(), broken, "broken of {text}");
        assert_eq!(said(text, CUT_OFF).unwrap(), broken, "cut off of {text}");
    }
}

#[test]
fn whole_is_today() {
    // Whole gives exactly the text the composer gave before manners, over the bench's report. A line
    // of the report is "ID | message | text | en: ..."; a gap is written "gap: ..." and is skipped.
    let mut compared = 0;
    for line in COMPOSE_EXAMPLES.lines() {
        let Some((left, _en)) = line.rsplit_once(" | en: ") else { continue };
        let Some((_id, rest)) = left.split_once(" | ") else { continue };
        let Some((msg, said_text)) = rest.rsplit_once(" | ") else { continue };
        if said_text.starts_with("gap:") {
            continue;
        }
        let got = said(msg, WHOLE).unwrap_or_else(|g| panic!("{msg}: {g:?}"));
        assert_eq!(got, said_text, "whole differs from the report for {msg}");
        compared += 1;
    }
    assert!(compared >= 40, "only {compared} lines compared");
}

/// What the reader makes of a short line, against the reader's reading of its whole line.
enum Status {
    /// The reader reads the short line as it reads the whole line, and the whole line has a reading.
    Reads,
    /// The reader reads the short line as something else; the reason names it.
    Differs(&'static str),
    /// The reader has no reading of the short line; the reason names what is missing.
    NoReading(&'static str),
}

#[test]
fn short_reads_back() {
    let rows = [
        (FEELING, Status::NoReading("a bare adjective has no reading: the reader needs a subject and a verb")),
        (WANT, Status::Differs("a bare verb with its object is read as a request to the addressee, not an assertion")),
        (QUALITY, Status::NoReading("a clause without its copula has no reading")),
        (WH, Status::Reads),
        (YES_NO, Status::NoReading("the reader has no reading of the whole question either, so the short one cannot be read")),
    ];
    for (text, status) in rows {
        let whole = read_back(&said(text, WHOLE).unwrap());
        let short_text = said(text, SHORT).unwrap();
        let short = read_back(&short_text);
        match status {
            Status::Reads => {
                assert_ne!(whole, "none", "the whole of {text} has no reading");
                assert_eq!(short, whole, "{short_text} does not read back as the whole line");
            }
            Status::Differs(reason) => {
                assert_ne!(short, whole, "{short_text} now reads as the whole line: drop the gap ({reason})");
                assert!(short.contains("Request"), "{short_text} reads as {short}, not a request: {reason}");
            }
            Status::NoReading(reason) => {
                assert_eq!(short, "none", "{short_text} now has a reading: drop the gap ({reason})");
            }
        }
    }
}

#[test]
fn broken_forms_read_back_as_gaps() {
    // A restart has no reading. A line cut off after its verb reads with its missing part marked
    // "unknown" (a part not understood), or has no reading. The test names each one.
    let rows = [
        (FEELING, "I - I'm hungry."),
        (WANT, "I - I need bread."),
        (QUALITY, "The bread is..."),
        (WH, "Where is..."),
        (YES_NO, "Is..."),
    ];
    for (text, broken) in rows {
        let back = read_back(&said(text, BROKEN).unwrap());
        assert_eq!(said(text, BROKEN).unwrap(), broken);
        assert!(back == "none" || back.contains("unknown"), "{broken} reads as {back} with nothing unknown");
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
        let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity };
        for m in [WHOLE, SHORT, BROKEN, CUT_OFF] {
            let _ = say_manner(&msg, &who, ON, m);
        }
        count += 1;
    }
    assert!(count >= 40, "only {count} messages tried");
}
