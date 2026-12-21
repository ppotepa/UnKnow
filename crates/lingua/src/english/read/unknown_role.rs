//! A direct reading that holds a role it could not fill (`Arg::Unknown`) is not a reading the chart reader may be skipped for
//! (RAPORT A1a, A4): "I killed boar" (no final dot) reads `Kill patient:unknown`, "I am 42 years old." reads
//! `Be place:unknown quality:Year`. With the switch on (the default) such a statement lets the exact readers run first: the
//! facts a person says about themselves (`about_me`), then the chart reader, with the sentence end supplied when it is missing.
//! A reading with an unknown role the chart cannot better stays the reading it was, so a line is never lost by this.
//! Only a statement is looked at: a question holds `Arg::Asked`, and "someone" is a plain unknown that other lines use.

use super::*;
use std::cell::Cell;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(true) };
}

/// The switch of this thread: with it off the direct reading with an unknown role counts as clean, as before.
pub fn set_unknown_role_unclean(on: bool) {
    ON.with(|f| f.set(on));
}

/// Whether a direct reading with an unknown role is held unclean (it is, by default).
pub fn unknown_role_unclean() -> bool {
    ON.with(|f| f.get())
}

/// Whether the best reading is a plain statement with a role it could not fill, in any clause shape: the exact forms of what a
/// person says about themselves (`about_me`) are tried for it ("I am 42 years old.").
pub(super) fn holds_any_unknown(a: &Analysis) -> bool {
    if !unknown_role_unclean() {
        return false;
    }
    let Some(r) = a.readings.first().filter(|r| r.utt.act == Act::Assert) else { return false };
    r.utt.content.as_ref().is_some_and(|c| !c.neg && [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown))
}

/// Whether the best reading is a statement of a deed (an unfilled patient) or of an age (an unfilled place with a number of years).
pub(super) fn holds_unknown_role(a: &Analysis) -> bool {
    if !unknown_role_unclean() {
        return false;
    }
    let Some(r) = a.readings.first() else { return false };
    if r.utt.act != Act::Assert {
        return false;
    }
    let Some(c) = r.utt.content.as_ref() else { return false };
    if c.neg {
        return false;
    }
    match c.pred {
        Concept::Be => c.place == Arg::Unknown && c.qty.is_some(),
        Concept::Have => false,
        _ => c.patient == Arg::Unknown && c.agent == Arg::Speaker,
    }
}

/// The text with a full stop when it ends in no mark: "I killed boar" is read as the sentence it is.
pub(super) fn sentence_end(text: &str) -> Option<String> {
    let t = text.trim_end();
    (!t.is_empty() && !t.ends_with(['.', '!', '?'])).then(|| format!("{t}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kill_unknown() -> Analysis {
        let c = Content { agent: Arg::Speaker, patient: Arg::Unknown, ..Content::new(Concept::Kill) };
        let r = Reading { utt: Utterance { act: Act::Assert, content: Some(c), cue: None }, confidence: 80, certainty: Certainty::Sure };
        Analysis { readings: vec![r], ..Analysis::default() }
    }

    #[test]
    fn a_deed_with_an_unknown_patient_is_not_clean_enough() {
        assert!(holds_unknown_role(&kill_unknown()));
    }

    #[test]
    fn the_switch_off_keeps_the_old_order() {
        set_unknown_role_unclean(false);
        let held = holds_unknown_role(&kill_unknown());
        set_unknown_role_unclean(true);
        assert!(!held);
    }

    #[test]
    fn i_am_42_years_old_reaches_the_age_reader() {
        // before: the older reader's `Be place:unknown` stood and the age was never kept
        let cx = LanguageContext::everything();
        assert_eq!(super::super::reader_of("I am 42 years old.", &cx), "about");
    }

    #[test]
    fn a_deed_without_the_final_dot_reads_as_with_it() {
        let cx = LanguageContext::everything();
        let dotted = super::super::analyze("I killed the boar.", &cx);
        for line in ["I killed the boar", "I killed boar"] {
            let a = super::super::analyze(line, &cx);
            let patient = |a: &Analysis| a.readings.first().and_then(|r| r.utt.content.as_ref()).map(|c| c.patient.clone());
            assert_ne!(patient(&a), Some(Arg::Unknown), "{line}");
            assert_eq!(patient(&a).is_some(), patient(&dotted).is_some(), "{line}");
        }
    }

    #[test]
    fn a_line_with_no_mark_gets_a_full_stop() {
        assert_eq!(sentence_end("I killed boar").as_deref(), Some("I killed boar."));
        assert_eq!(sentence_end("I killed boar."), None);
        assert_eq!(sentence_end("Is it a boar?"), None);
    }
}
