//! `compat::analysis_for` on what the English adapter really answers (cards F052, F067, F103; R5.1 S1.2).
//!
//! The law under test, for every line and every listener: the standing of the reading decides first. Refused: only what
//! is unclear stays (no reading, sentence, alternative or sequence that could authorize a deed); anything else: the
//! analysis the adapter kept, exactly. The adapter is asked once for each line and nothing here asks it again (the
//! signature of `analysis_for` holds no port). The four classes of input of the S1 to S2 matrix are read here:
//! "See you later!", a true unknown, a clipped actionable order and a refused line with an analysis attached.

use super::port::English;
use super::{compat, graph, listener_facts, repair, Act, Analysis, Engine, LanguageContext, LanguageEngine, Repair};
use crate::mcl::Context;
use crate::plan::{LanguagePort, ListenerReading, Standing};

fn read(line: &str, cx: &LanguageContext) -> ListenerReading {
    English::without_settings().read_for_listener(line, &Context::default(), &listener_facts(cx).view())
}

fn knows_nothing() -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.knows.clear();
    cx
}

/// What `analysis_for` gives for an English reading, checked against the standing, and the analysis it was made from.
fn law(reading: &ListenerReading, line: &str, cx: &LanguageContext) -> (Standing, Analysis, Analysis) {
    let kept = compat::analysis_in(reading).expect("the English adapter keeps its analysis beside every reading").clone();
    let given = compat::analysis_for(reading, line, cx);
    let standing = reading.standing();
    assert_eq!(compat::refused(reading), standing == Standing::Refused, "{line}");
    // (what was caught of an unread line is no part of an analysis)
    let unclear = crate::plan::ListenerHints { partial: None, ..reading.hints.clone() };
    assert_eq!(unclear, compat::hints_of(&kept), "{line}: the hints are the unclear things of the kept analysis");
    if standing == Standing::Refused {
        assert!(given.readings.is_empty() && given.sentences.is_empty() && given.alternatives.is_empty(), "{line}: {given:?}");
        assert!(given.seq == Analysis::default().seq && given.marks.is_empty(), "{line}");
        assert_eq!(compat::hints_of(&given), unclear, "{line}: what is unclear stays for the repair question");
        assert_eq!((given.unsupported, given.ambiguous_ref), (kept.unsupported, kept.ambiguous_ref), "{line}");
        assert!(reading.turns.protects_deeds(), "{line}: a refusal authorizes no deed");
    } else {
        assert_eq!(given, kept, "{line}: read or passed on, the adapter's own analysis and no other");
    }
    (standing, given, kept)
}

/// A line of `n` content words that begins with an order: "Sell me two loaves of bread please bread bread ...".
fn order_of(n: usize) -> String {
    let head = ["Sell", "me", "two", "loaves", "of", "bread", "please"];
    let words: Vec<&str> = head.iter().copied().chain(std::iter::repeat("bread")).take(n).collect();
    format!("{}.", words.join(" "))
}

/// Before 15370dc7 the line was refused whenever the adapter held a reading it could not state as a meaning, so the
/// older reading was stripped and the listener asked "Say that again?" for a plain farewell.
#[test]
fn see_you_later_keeps_the_farewell_of_the_older_reading_whether_the_adapter_read_or_passed_it_on() {
    let everything = LanguageContext::everything();
    let line = "See you later!";
    let reading = read(line, &everything);
    let (standing, given, _) = law(&reading, line, &everything);
    assert_ne!(standing, Standing::Refused, "a conversion gap alone is no refusal: {:?}", reading.turns);
    assert!(given.readings.iter().any(|r| r.utt.act == Act::Farewell), "the kept analysis still holds the farewell: {given:?}");
    // no deed may follow from a farewell, whatever the standing
    assert!(reading.turns.protects_deeds());
}

#[test]
fn a_true_unknown_word_is_asked_about_from_the_hints_and_is_never_read_as_the_line_it_resembles() {
    let line = "Do you have zorbleberries?";
    let everything = LanguageContext::everything();
    let reading = read(line, &everything);
    let (standing, given, kept) = law(&reading, line, &everything);
    assert!(!reading.hints.unknown.is_empty() || !reading.hints.class_only.is_empty(), "{reading:?}");
    assert!(!kept.unknown.is_empty() || !kept.class_only.is_empty());
    if standing == Standing::Refused {
        // only the hints are left, and they are enough to ask about the word
        assert!(matches!(repair(&given, &[]), Some(Repair::UnknownWord(_) | Repair::ClassWord(_))), "{given:?}");
    }
    // two listeners, in either order, each get the answer made from itself alone
    let ignorant = knows_nothing();
    let (first, second) = (read(line, &ignorant), read(line, &everything));
    let (again, last) = (read(line, &everything), read(line, &ignorant));
    assert_eq!((&first, &second), (&last, &again));
    law(&first, line, &ignorant);
    // and the vocabulary of a listener matters to what is unclear
    let bread = "Do you have bread?";
    assert_ne!(read(bread, &ignorant).hints, read(bread, &everything).hints);
}

#[test]
fn a_clipped_actionable_order_is_refused_whole_with_its_unsupported_span_and_no_deed() {
    let everything = LanguageContext::everything();
    // 24 content words are within the limit, 25 are over it, at the same entry
    let (within, over) = (order_of(24), order_of(25));
    assert_eq!(graph::over_limit(&within), None, "{within}");
    let span = graph::over_limit(&over).expect("twenty-five content words");
    let reading = read(&over, &everything);
    let (standing, given, _) = law(&reading, &over, &everything);
    assert_eq!(standing, Standing::Refused);
    assert!(reading.turns.turns.is_empty() && reading.turns.truncated && reading.turns.only().is_none());
    assert_eq!(given.unsupported, Some(span), "the words past the limit are the unsupported span");
    assert!(over[span.0..].starts_with("bread"), "{over}");
    // the same order said within the limit is another answer altogether, and obeys the same law
    law(&read(&within, &everything), &within, &everything);
    // the analysis of the line, read alone, refuses the same line
    let alone = Engine.analyze(&over, &everything);
    assert!(alone.readings.is_empty() && alone.unsupported == Some(span));
}

#[test]
fn a_refusal_that_has_an_analysis_attached_leaves_hints_and_nothing_to_authorize() {
    let everything = LanguageContext::everything();
    for listener in [&everything, &knows_nothing()] {
        let over = order_of(25);
        let reading = read(&over, listener);
        assert_eq!(reading.standing(), Standing::Refused);
        assert!(!reading.attached.is_empty(), "the adapter attached its analysis to its refusal");
        let (_, given, _) = law(&reading, &over, listener);
        assert!(given.readings.is_empty() && given.sentences.is_empty() && given.alternatives.is_empty());
        // asking again for the same refused line gives the same answer
        assert_eq!(compat::analysis_for(&reading, &over, listener), given);
    }
}

/// The compat path and the adapter read the same line under the same listener: the analysis the adapter keeps is the
/// analysis of the context as English reads it, with a list of words put in order and without doubles. The first
/// difference between the two paths is that repair, which `analysis_of` on the raw context does not make.
#[test]
fn the_kept_analysis_is_the_analysis_of_the_context_as_english_reads_it() {
    let line = "Do you have bread?";
    let mut unordered = LanguageContext::everything();
    unordered.knows.reverse();
    let mut ordered = unordered.clone();
    ordered.knows.sort();
    ordered.knows.dedup();
    assert_ne!(unordered.knows, ordered.knows, "the list is out of order");
    let reading = read(line, &unordered);
    assert_eq!(compat::analysis_in(&reading), Some(&compat::analysis_of(line, &ordered)));
    // a listener whose lists are in order reads the same by either path
    let plain = read(line, &ordered);
    assert_eq!(compat::analysis_in(&plain), Some(&compat::analysis_of(line, &ordered)));
}

/// A line over the limit is refused whole at every public entry that reads a line, with the same span, so that no entry
/// gives a reading of a valid prefix (O08.10). A line within the limit is not named "limit" by any of them.
#[test]
fn twenty_five_words_are_refused_whole_at_every_public_entry_and_twenty_four_are_not_over_the_limit() {
    use crate::plan::Gap;
    let cx = LanguageContext::everything();
    let (context, adapter) = (Context::default(), English::without_settings());
    let over = order_of(25);
    let span = graph::over_limit(&over).expect("twenty-five content words");
    assert_eq!(Engine.analyze(&over, &cx).unsupported, Some(span));
    assert_eq!(super::read::analyze(&over, &cx).readings.len(), 0);
    assert_eq!(super::read::reader_of(&over, &cx), "limit");
    assert_eq!(graph::read(&over, &cx), None);
    let recall = format!("Did I ask this morning about {}", over.to_lowercase());
    assert!(super::read::implicit_recall(&recall, &cx).is_none_or(|a| a.readings.is_empty()), "{recall}");
    for readings in [adapter.read(&over, &context), adapter.read_direct(&over, &context)] {
        assert!(readings.candidates.is_empty(), "{readings:?}");
        assert!(readings.gaps.contains(&Gap::Unsupported(span.0..span.1)), "{readings:?}");
    }
    let turns = adapter.read_turn(&over, &context);
    assert!(turns.turns.is_empty() && turns.truncated && turns.gaps.contains(&Gap::Unsupported(span.0..span.1)), "{turns:?}");
    assert_eq!(turns.standing(), Standing::Refused);
    // the same line one word shorter is no input overflow at any of them
    for fits in [23, 24] {
        let line = order_of(fits);
        assert_eq!(graph::over_limit(&line), None);
        assert_ne!(super::read::reader_of(&line, &cx), "limit", "{line}");
    }
}
