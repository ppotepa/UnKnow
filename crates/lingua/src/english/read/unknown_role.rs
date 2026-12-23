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

/// Whether the best reading is the speaker's own plain statement of one of two shapes, each with a role it could not fill: a kill
/// ("I killed boar", `Kill patient:unknown`) or an age ("I am 42 years old.", `Be place:unknown` with a number). No other
/// statement, and no question, is looked at.
pub(super) fn holds_unknown_role(a: &Analysis, text: &str) -> bool {
    if !unknown_role_unclean() {
        return false;
    }
    let Some(r) = a.readings.first().filter(|r| r.utt.act == Act::Assert) else { return false };
    let Some(c) = r.utt.content.as_ref().filter(|c| !c.neg) else { return false };
    let mine = c.agent == Arg::Speaker || c.thing == Arg::Speaker;
    match c.pred {
        Concept::Kill => c.agent == Arg::Speaker && c.patient == Arg::Unknown,
        // the number may sit in the quantity or in a noun of the clause: the exact forms of `about_me` decide
        Concept::Be => mine && c.place == Arg::Unknown && (c.qty.is_some() || super::super::about_me::read_text(text).is_some()),
        _ => false,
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
        assert!(holds_unknown_role(&kill_unknown(), "I killed boar"));
    }

    #[test]
    fn the_switch_off_keeps_the_old_order() {
        set_unknown_role_unclean(false);
        let held = holds_unknown_role(&kill_unknown(), "I killed boar");
        set_unknown_role_unclean(true);
        assert!(!held);
    }

    #[test]
    fn i_am_42_years_old_tells_the_age() {
        // before: the older reader's `Be place:unknown` stood and the age was never kept; a row says it now (`mem-age-is`)
        let cx = LanguageContext::everything();
        assert_eq!(super::super::reader_of("I am 42 years old.", &cx), "shape");
        let a = super::super::analyze("I am 42 years old.", &cx);
        assert_eq!(a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(super::super::super::speech::stated_age), Some(42));
    }

    #[test]
    fn a_deed_without_the_final_dot_reads_as_with_it() {
        // only the form with the article is pinned: the bare "I killed boar." may or may not be read whole by the chart
        let cx = LanguageContext::everything();
        let patient = |a: &Analysis| a.readings.first().and_then(|r| r.utt.content.as_ref()).map(|c| c.patient.clone());
        let undotted = super::super::analyze("I killed the boar", &cx);
        assert_ne!(patient(&undotted), Some(Arg::Unknown));
        let bare = super::super::analyze("I killed boar", &cx);
        assert!(!bare.readings.is_empty(), "the line is never lost");
    }

    #[test]
    fn a_line_with_no_mark_gets_a_full_stop() {
        assert_eq!(sentence_end("I killed boar").as_deref(), Some("I killed boar."));
        assert_eq!(sentence_end("I killed boar."), None);
        assert_eq!(sentence_end("Is it a boar?"), None);
    }
}
