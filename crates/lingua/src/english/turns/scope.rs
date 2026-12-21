//! Under what clause a move was said. A clause that hangs under a condition ("if", "unless"), the clause a condition hangs
//! on (what would follow), and a relative clause are not said for themselves: their moves get a `Scope` other than
//! `Direct`, so that none of them can ever authorise a deed (docs/lingua.md section 22), whether or not the clause that
//! stands beside them was read as a move of its own. Quotes and reported speech are read by `quotes.rs`, which gives
//! `Quoted`, `Reported` and `Asked`.
//!
//! The clauses are those of `segment` (its most likely cut); a move belongs to the innermost clause that holds its first
//! word. Nothing is matched by words here: the link of a clause is the typed `segment::Link`, and the bond it says is
//! the one table of connectives of `turns.rs`.

use super::*;
use super::super::segment::{segment_checked, Link, Segmentation};
use super::super::token::{tokenize, TK};

thread_local! {
    /// Whether this thread makes the moves of conditional and relative clauses `Supposed` (default on).
    static PASS: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// The switch of the scope pass for this thread (on by default; the bench and the tests switch it off to see the older reading).
#[allow(dead_code)] // switched by the lab and the tests
pub fn set_scope_pass(on: bool) {
    PASS.with(|p| p.set(on));
}

/// Whether the scope pass is on.
pub fn scope_pass() -> bool {
    PASS.with(std::cell::Cell::get)
}

/// Whether a clause is a condition: "if" and "unless" clauses, except a polite softener of the line beside it ("if you
/// don't mind"), which `soft` marks (one flag per clause).
fn conditional(cut: &Segmentation, soft: &[bool], i: usize) -> bool {
    matches!(cut.segments[i].link, Link::Subordinate(word) if bond_in(word).is_some_and(supposes)) && !soft[i]
}

/// Whether a clause says what it says for itself: not when it hangs under a condition or a relative word, nor when a
/// condition hangs on it.
fn said_for_itself(cut: &Segmentation, soft: &[bool], clause: usize) -> bool {
    let mut at = Some(clause);
    while let Some(i) = at {
        let s = &cut.segments[i];
        if conditional(cut, soft, i) || matches!(s.link, Link::Relative(_)) {
            return false;
        }
        at = s.parent;
    }
    // what would follow from a condition is supposed with it
    !condition_hangs_on(cut, soft, clause)
}

/// Whether a condition hangs on the clause, directly or on a clause run into it with no connective ("pay you | ten coins if
/// ...": the cut may hang the condition on the fragment, which belongs to the clause it was cut from).
fn condition_hangs_on(cut: &Segmentation, soft: &[bool], clause: usize) -> bool {
    cut.segments.iter().enumerate().any(|(i, s)| {
        s.parent == Some(clause)
            && match s.link {
                Link::Subordinate(_) => conditional(cut, soft, i),
                Link::Juxtaposed => condition_hangs_on(cut, soft, i),
                _ => false,
            }
    })
}

/// Makes the moves of the messages of one sentence `Supposed` where their clause is not said for itself.
pub(super) fn scope_by_clause(text: &str, span: (usize, usize), indices: &[usize], messages: &[sequence::Message], places: &[Option<usize>], part: &mut Part) {
    if !scope_pass() {
        return;
    }
    let Some(slice) = text.get(span.0..span.1) else { return };
    // The segmenter reads the commas and marks too: a comma before a clause with a subject of its own joins two main
    // clauses, where no comma makes the clause a relative one ("the bread I bought").
    let all = tokenize(slice);
    let toks: Vec<_> = all.iter().filter(|t| matches!(t.k, TK::Word | TK::Num(_))).collect();
    let words: Vec<&str> = all.iter().map(|t| if t.cap { t.orig.as_str() } else { t.t.as_str() }).collect();
    let (cuts, _) = segment_checked(&words);
    let Some(cut) = cuts.first().filter(|cut| cut.words.len() == toks.len()) else { return };
    // the clauses that only soften the line beside them, read from the table of softeners
    let soft: Vec<bool> = cut.segments.iter().map(|s| {
        let (Some(first), Some(last)) = (toks.get(s.span.start), toks.get(s.span.end.wrapping_sub(1))) else { return false };
        matches!(s.link, Link::Subordinate("if")) && slice.get(first.s..last.e).is_some_and(crate::english::constructions::read::softens)
    }).collect();
    for (k, &i) in indices.iter().enumerate() {
        let Some(Some(place)) = places.get(k) else { continue };
        let at = messages[i].span.0.saturating_sub(span.0);
        let Some(word) = toks.iter().position(|t| t.e > at) else { continue };
        let Some(clause) = cut.segments.iter().rposition(|s| s.span.contains(&word)) else { continue };
        if !said_for_itself(cut, &soft, clause) {
            if let Some(mv) = part.moves.get_mut(*place) {
                mv.scope = stricter(mv.scope, Scope::Supposed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut_of(line: &str) -> Segmentation {
        let words: Vec<String> = tokenize(line).into_iter().map(|t| if t.cap { t.orig } else { t.t }).collect();
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        segment_checked(&refs).0.into_iter().next().expect("a cut")
    }

    fn moves_of_line(line: &str) -> Vec<Move> {
        set_scope_pass(true);
        let (read, _) = read_turn(line, &LanguageContext::everything());
        read.turns.into_iter().flat_map(|turn| turn.moves).collect()
    }

    fn all_direct(line: &str) -> bool {
        let moves = moves_of_line_with(line, true);
        set_scope_pass(true);
        !moves.is_empty() && moves.iter().all(|mv| mv.scope == Scope::Direct)
    }

    #[test]
    fn a_comma_that_joins_two_main_clauses_keeps_both_direct() {
        for line in ["My name is Anna, I am a baker.", "Hello, I'm Mira, I'm new here.", "I'm a carpenter, my name is Brann.",
                     "I am Anna, I come from Varn and I bake bread.", "I'll bring it back tomorrow, I promise."] {
            assert!(all_direct(line), "{line}");
        }
    }

    #[test]
    fn a_polite_softener_and_a_modal_question_are_no_condition() {
        for line in ["If you don't mind, how old are you?", "Should I be afraid?"] {
            assert!(all_direct(line), "{line}");
        }
    }

    #[test]
    fn the_scope_pass_is_on_by_default_and_switching_it_off_leaves_the_older_scope() {
        assert!(scope_pass());
        // The older scope already holds the two clauses a condition links; the third, said after them, is direct until the pass runs.
        let line = "I will pay you ten coins if you bring flour and I will give you bread.";
        let off: Vec<Scope> = moves_of_line_with(line, false).iter().map(|mv| mv.scope).collect();
        let on: Vec<Scope> = moves_of_line_with(line, true).iter().map(|mv| mv.scope).collect();
        assert_eq!(off, [Scope::Supposed, Scope::Supposed, Scope::Direct], "off: the pass makes nothing supposed: {off:?}");
        assert!(on.iter().all(|scope| *scope == Scope::Supposed), "the pass makes the clauses of a condition supposed: {on:?}");
        set_scope_pass(true);
    }

    fn moves_of_line_with(line: &str, pass: bool) -> Vec<Move> {
        set_scope_pass(pass);
        let (read, _) = read_turn(line, &LanguageContext::everything());
        read.turns.into_iter().flat_map(|turn| turn.moves).collect()
    }

    #[test]
    fn a_clause_under_if_and_the_clause_it_hangs_on_are_not_said_for_themselves() {
        let cut = cut_of("I will pay you ten coins if you bring flour.");
        let under = cut.segments.iter().position(|s| matches!(s.link, Link::Subordinate("if"))).expect("the if clause");
        let main = cut.segments.iter().position(|s| s.parent.is_none()).expect("the main clause");
        let soft = vec![false; cut.segments.len()];
        assert!(!said_for_itself(&cut, &soft, under));
        assert!(!said_for_itself(&cut, &soft, main), "what would follow from the condition is supposed with it");
    }

    #[test]
    fn a_relative_clause_is_not_said_for_itself_and_its_main_clause_is() {
        let cut = cut_of("I want the bread that you baked.");
        let relative = cut.segments.iter().position(|s| matches!(s.link, Link::Relative(_))).expect("the relative clause");
        let main = cut.segments.iter().position(|s| s.parent.is_none()).expect("the main clause");
        let soft = vec![false; cut.segments.len()];
        assert!(!said_for_itself(&cut, &soft, relative));
        assert!(said_for_itself(&cut, &soft, main));
    }

    #[test]
    fn a_promise_under_a_condition_nobody_read_is_no_deed() {
        let line = "If the weather turns foul tomorrow, I will pay you ten coins.";
        let moves = moves_of_line(line);
        assert!(moves.iter().all(|mv| !mv.can_act()), "{moves:?}");
        assert!(moves.iter().all(|mv| mv.scope != Scope::Direct || !mv.proposes()), "{moves:?}");
    }

    #[test]
    fn a_request_inside_a_quote_is_no_deed() {
        let moves = moves_of_line("She said, \"Give me ten coins.\"");
        assert!(!moves.is_empty(), "the line is read");
        assert!(moves.iter().all(|mv| mv.scope != Scope::Direct && !mv.can_act()), "{moves:?}");
    }

    #[test]
    fn a_question_under_a_condition_is_no_deed() {
        let moves = moves_of_line("If I bought flour, would you deliver it?");
        assert!(!moves.is_empty(), "the line is read");
        assert!(moves.iter().all(|mv| mv.scope != Scope::Direct && !mv.can_act()), "{moves:?}");
    }
}
