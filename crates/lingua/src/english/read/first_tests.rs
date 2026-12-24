//! The graph first (docs/lingua.md 22.22, round R3). Written by reading the source; not compiled or run.

use super::{graph_fallbacks, graph_first, reset_graph_fallbacks, set_graph_first};
use crate::english::read::reader_of;
use crate::english::{graph, peel, LanguageContext};

/// Switches the graph first on for a test and back to the default (on) at its end, also when it fails.
struct First;
impl First {
    fn on() -> First {
        reset_graph_fallbacks();
        set_graph_first(true);
        First
    }
}
impl Drop for First {
    fn drop(&mut self) {
        set_graph_first(true);
        peel::set_peel(false);
        reset_graph_fallbacks();
    }
}

#[test]
fn the_graph_is_first_by_default() {
    assert!(graph_first());
}

#[test]
fn a_line_the_chart_reads_is_taken_by_the_chart_and_never_reaches_the_older_readers() {
    let cx = LanguageContext::everything();
    let line = "The baker is my friend.";
    assert!(graph::read(line, &cx).is_some(), "the chart reads the line itself");
    let _first = First::on();
    assert_eq!(reader_of(line, &cx), "graph");
    assert!(graph_fallbacks().is_empty(), "no older reader was used: {:?}", graph_fallbacks());
}

#[test]
fn a_line_only_an_older_reader_reads_is_a_counted_fallback_named_in_the_trace() {
    let cx = LanguageContext::everything();
    let line = "Why not?";
    peel::set_peel(true);
    set_graph_first(false);
    let older = reader_of(line, &cx);
    assert_ne!(older, "plain", "an older reader reads the line with its words of talk");
    assert!(graph::read(line, &cx).is_none(), "the chart does not read the line: the test needs a line it does not");
    let _first = First::on();
    assert_eq!(reader_of(line, &cx), format!("fallback:{older}"));
    assert_eq!(graph_fallbacks(), vec![(older, 1)]);
    // the second use of the same reader is counted again, not listed again
    let _ = reader_of(line, &cx);
    assert_eq!(graph_fallbacks(), vec![(older, 2)]);
}

#[test]
fn with_the_switch_off_the_older_order_is_kept_and_nothing_is_counted() {
    let cx = LanguageContext::everything();
    reset_graph_fallbacks();
    set_graph_first(false);
    let _ = reader_of("Where is the inn?", &cx);
    assert!(!graph_first());
    assert!(graph_fallbacks().is_empty());
    set_graph_first(true);
}

#[test]
fn a_focus_taken_off_a_line_is_a_loss_on_the_analysis_and_holds_its_reading_back() {
    let cx = LanguageContext::everything();
    peel::set_peel(true);
    crate::english::read::set_hold_back(true);
    let kept = crate::english::read::analyze("Where is the inn, friend?", &cx);
    let lost = crate::english::read::analyze("Where is the inn exactly?", &cx);
    crate::english::read::set_hold_back(false);
    let free = crate::english::read::analyze("Where is the inn exactly?", &cx);
    peel::set_peel(false);
    assert!(free.readings.first().is_some_and(|r| r.confidence >= 50), "with the switch off the reading is as it was");
    assert!(kept.readings.first().is_some_and(|r| r.confidence >= 50), "words of address are no loss");
    assert!(lost.marks.iter().any(|m| m.sort == peel::Sort::Focus), "the focus is a mark: {:?}", lost.marks);
    assert!(lost.readings.iter().chain(&lost.sentences).all(|r| r.confidence < 50), "no deed rests on a reading that lost a focus");
}

#[test]
fn a_trailing_condition_is_the_condition() {
    let a = crate::english::read::analyze("I would buy it if it was cheaper.", &LanguageContext::everything());
    let r = a.readings.first().expect("a reading");
    let m = crate::english::adapt::reading_to_mcl(r).0;
    assert!(m.spell().contains("Op If"), "{}", m.spell());
}

#[test]
fn a_named_beast_under_a_condition_stays_in_the_message() {
    let a = crate::english::read::analyze("If I kill the boar, I will buy bread.", &LanguageContext::everything());
    let r = a.readings.first().expect("a reading");
    let m = crate::english::adapt::reading_to_mcl(r).0;
    assert!(m.spell().contains("patient:") && m.spell().contains("D Boar"), "{}", m.spell());
}
