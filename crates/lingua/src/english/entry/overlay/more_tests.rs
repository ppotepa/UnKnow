//! More checks of the verb overlay (R5.1 cards F068-F071): the order of the rows does not matter, the first failing row
//! is the one named, a row keeps everything of the table's entry but its concept, no lemma is served twice, and the roles
//! of the valency are roles the event of the row can have. Written by reading the source; not compiled or run.

use super::*;
use crate::english::entry::entries_for;
use crate::mcl::Role;

/// The first `n` lemmas of verbs the table gives no concept and the valencies have, in the order of the table.
fn open_verbs(n: usize) -> Vec<&'static str> {
    ENTRIES.iter().filter(|e| e.cat == Cat::Verb && e.concept.is_none() && frames::valency(e.lemma).is_some()).map(|e| e.lemma).take(n).collect()
}

fn text_of(order: &[&str]) -> String {
    order.iter().map(|l| format!("verb {l} concept Give\n")).collect()
}

/// The entries of the rows, sorted by lemma.
fn sorted(order: &[&str]) -> Vec<Entry> {
    let mut entries = parse(&text_of(order)).unwrap_or_else(|e| panic!("{e}"));
    entries.sort_by_key(|e| e.lemma);
    entries
}

#[test]
fn rows_in_any_order_give_the_same_entries_and_each_keeps_everything_but_its_concept() {
    let lemmas = open_verbs(4);
    assert_eq!(lemmas.len(), 4, "the table has verbs with a valency and no concept");
    let give = legend::concept("Give").expect("Give is an event of the legend");
    let want = sorted(&lemmas);
    let backward: Vec<&str> = lemmas.iter().rev().copied().collect();
    let shuffled = [lemmas[2], lemmas[0], lemmas[3], lemmas[1]];
    assert_eq!(sorted(&backward), want, "reversed rows");
    assert_eq!(sorted(&shuffled), want, "shuffled rows");
    for e in &want {
        let base = ENTRIES.iter().find(|b| b.lemma == e.lemma && b.cat == Cat::Verb).expect("a verb of the table");
        assert_eq!(*e, Entry { concept: Some(give), ..*base }, "{}: only the concept changes", e.lemma);
    }
}

#[test]
fn the_first_row_that_fails_is_the_one_named_whatever_follows_it() {
    let two = open_verbs(2);
    assert_eq!(two.len(), 2);
    let (good, other) = (two[0], two[1]);
    let e = parse(&format!("verb zorbify concept Give\nverb {good} concept Give\nverb {other} concept Zorb\n")).expect_err("a bad first row");
    assert_eq!((e.line, e.what.as_str()), (1, "`zorbify` is no verb of the table of entries"));
    let e = parse(&format!("verb {good} concept Give\nverb {other} concept Zorb\nverb zorbify concept Give\n")).expect_err("a bad second row");
    assert_eq!((e.line, e.what.as_str()), (2, "`Zorb` is no concept of the legend"));
    assert!(e.to_string().starts_with("languages/en/verbs.txt:2: "), "{e}");
    // the same lemma twice names the second row, however far apart the two are
    let e = parse(&format!("verb {good} concept Give\nverb {other} concept Give\n\n# note\nverb {good} concept Give\n")).expect_err("twice");
    assert_eq!((e.line, e.what), (5, format!("`{good}` is given twice")));
}

#[test]
fn tabs_comments_blank_lines_and_windows_line_ends_are_the_same_row() {
    let plain = parse("verb hand concept Give\n").unwrap_or_else(|e| panic!("{e}"));
    let loose = parse("# a note\r\n\r\nverb\thand\tconcept\tGive   # the same row\r\n").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(plain.len(), 1);
    assert_eq!(plain, loose);
    // malformed rows: a missing word, a word too many, the keyword in another case
    for (i, row) in ["verb hand concept", "verb hand concept Give now", "Verb hand concept Give", "verb hand kind Give"].iter().enumerate() {
        let e = parse(&format!("\n{row}\n")).expect_err(row);
        assert_eq!(e.line, 2, "{row}");
        assert!(e.what.starts_with("a row is"), "{i}: {}", e.what);
    }
}

#[test]
fn a_verb_with_no_valency_cannot_be_given_an_event_by_data() {
    let none: Vec<&str> =
        ENTRIES.iter().filter(|e| e.cat == Cat::Verb && e.concept.is_none() && frames::valency(e.lemma).is_none()).map(|e| e.lemma).take(1).collect();
    assert_eq!(none.len(), 1, "the table has a verb with no valency and no concept");
    let e = parse(&format!("verb {} concept Give", none[0])).expect_err("no valency");
    assert_eq!(e.what, format!("`{}` has no valency", none[0]));
    // a noun spelt like a verb of the file is not the verb: the table has no such verb
    assert_eq!(parse("verb bread concept Give").expect_err("a noun").what, "`bread` is no verb of the table of entries");
}

#[test]
fn the_shipped_rows_serve_each_lemma_once_and_the_roles_of_its_valency_are_roles_of_its_event() {
    // no lemma has two entries of one category in the table (so no two role sets for one lemma)
    for (i, e) in ENTRIES.iter().enumerate() {
        assert!(!ENTRIES[..i].iter().any(|o| o.lemma == e.lemma && o.cat == e.cat), "{} is in the table twice", e.lemma);
    }
    let rows = parse(DATA).unwrap_or_else(|e| panic!("{e}"));
    assert!(!rows.is_empty(), "the shipped file has a row");
    for r in &rows {
        let table: Vec<&Entry> = ENTRIES.iter().filter(|e| e.lemma == r.lemma).collect();
        let served: Vec<&Entry> = entries_for(r.lemma).collect();
        assert_eq!(served.len(), table.len(), "{}: an entry is added or shadowed", r.lemma);
        for (s, t) in served.iter().zip(table.iter()) {
            let want = if t.cat == Cat::Verb { Entry { concept: r.concept, ..**t } } else { **t };
            assert_eq!(**s, want, "{}: the entry of {:?}", r.lemma, t.cat);
        }
        let sig = legend::signature(r.concept.expect("a row names a concept"));
        let valency = frames::valency(r.lemma).expect("a row has a valency");
        for pattern in valency.patterns {
            for role in pattern.roles {
                let allowed = matches!(role, Role::Place | Role::Time) || sig.may.contains(role) || sig.needs.iter().any(|alt| alt.contains(role));
                assert!(allowed, "{}: the valency has {role:?}, which the event of the row cannot take", r.lemma);
            }
        }
    }
}

#[test]
fn zz_debug_xl2() {
    use crate::english::{Engine, LanguageContext, LanguageEngine};
    for l in ["I make a cup from clay.", "I make a bowl from stone.", "I make bread from flour.", "I make a bowl from sand.", "I come from clay.", "I buy a bowl from clay.", "I make a bowl from iron."] {
        let cx = LanguageContext::everything();
        let a = Engine.analyze(l, &cx);
        let g = crate::english::graph::read(l, &cx);
        let old = crate::english::read::analyze_plain(l, &cx);
        for r in &old.readings { eprintln!("DBG old {l}: {} unk {:?}", crate::english::adapt::reading_to_mcl(r).0.spell(), old.unknown); }
        for (nm, an) in [("eng", Some(a)), ("graph", g)] {
            match an { Some(an) => for r in &an.readings { eprintln!("DBG {nm} {l}: {}", crate::english::adapt::reading_to_mcl(r).0.spell()); }, None => eprintln!("DBG {nm} {l}: none") }
        }
    }
}
