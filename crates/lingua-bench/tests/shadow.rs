//! The shadow tool: the same table twice, and a switch that is restored leaves the next read unchanged.

use lingua::mcl::Message;
use lingua_bench::shadow::{decide, summary, tables, Kind, Line, Sub, Switch, NAMES};

const FIVE: [&str; 5] = ["Hello.", "How much is the bread?", "My name is Ada.", "Where is the inn?", "If it rains I will stay home."];

fn lines() -> Vec<Line> {
    FIVE.iter().enumerate().map(|(i, t)| Line { source: format!("test:{i}"), text: (*t).to_string() }).collect()
}

fn every() -> Vec<Switch> {
    NAMES.iter().filter_map(|n| Switch::parse(n)).collect()
}

#[test]
fn the_table_is_the_same_twice() {
    let a = tables(&lines(), &every());
    let b = tables(&lines(), &every());
    assert_eq!(a, b);
    assert!(a.iter().any(|t| t.name == "all"));
    for t in &a {
        assert_eq!(t.rows.len(), FIVE.len(), "{}", t.name);
        assert_eq!(t.tsv(), b.iter().find(|u| u.name == t.name).map(|u| u.tsv()).unwrap_or_default());
    }
}

#[test]
fn a_restored_switch_leaves_the_next_read_unchanged() {
    // Off, on, off: the table of the switch alone is built from reads made in that order for each line, so a switch
    // left on would show as a difference between the first table and one built after it.
    let defaults = (
        lingua::english::read::graph_first(),
        lingua::english::composition::graph_children(),
        lingua::english::dialogue::message_on(),
    );
    let first = tables(&lines(), &[Switch::GraphFirst]);
    let _ = tables(&lines(), &[Switch::GraphFirst, Switch::GraphChildren, Switch::Message, Switch::FromGrammar]);
    let third = tables(&lines(), &[Switch::GraphFirst]);
    assert_eq!(first, third);
    assert_eq!(
        defaults,
        (
            lingua::english::read::graph_first(),
            lingua::english::composition::graph_children(),
            lingua::english::dialogue::message_on(),
        )
    );
}

fn msg(text: &str) -> Message {
    Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

const HAVE: &str = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En asked";

fn sub(other: &str) -> Kind {
    let (a, b) = (Some(msg(HAVE)), Some(msg(other)));
    lingua_bench::shadow::kind_of(&a, &b, &[], &[], true).expect("the messages differ")
}

#[test]
fn a_difference_is_named_by_the_first_thing_that_differs() {
    let be = HAVE.replace("Have agent:n1 theme:n2", "Be theme:n1 quality:n2").replace("n1 En addressee | n2 En asked", "n1 En asked | n2 En addressee");
    assert_eq!(sub(&HAVE.replace("AskWh", "AskIf")), Kind::Message(Sub::Act));
    assert_eq!(sub(&be), Kind::Message(Sub::Event));
    assert_eq!(sub(&HAVE.replace("theme:n2", "theme:n2 t:past")), Kind::Message(Sub::Marks));
    assert_eq!(sub(&HAVE.replace("n2 En asked", "n2 En unknown")), Kind::Message(Sub::Roles));
    assert_eq!(sub(&HAVE.replace("c:Sure", "c:Think")), Kind::Message(Sub::Marks));
}

#[test]
fn weights_and_order_are_told_from_messages() {
    use lingua::plan::turn::Scope;
    let (m1, m2) = (msg(HAVE), msg(&HAVE.replace("AskWh", "AskIf")));
    let t = |w: u8, m: &Message| (w, vec![(Scope::Direct, m.clone())]);
    let best = Some(m1.clone());
    let k = |a: &[(u8, Vec<(Scope, Message)>)], b: &[(u8, Vec<(Scope, Message)>)], same| lingua_bench::shadow::kind_of(&best, &best, a, b, same);
    assert_eq!(k(&[t(92, &m1)], &[t(60, &m1)], true), Some(Kind::Weight));
    assert_eq!(k(&[t(92, &m1), t(60, &m2)], &[t(60, &m2), t(92, &m1)], true), Some(Kind::Order));
    assert_eq!(k(&[t(92, &m1)], &[t(92, &m1), t(60, &m2)], true), Some(Kind::Message(Sub::List)));
    assert_eq!(k(&[t(92, &m1)], &[t(92, &m1)], false), Some(Kind::Analysis));
    assert_eq!(k(&[t(92, &m1)], &[t(92, &m1)], true), None);
}

#[test]
fn every_switch_runs_and_the_decide_table_has_a_line_for_each() {
    let all = tables(&lines(), &every());
    assert_eq!(all.len(), NAMES.len() + 1);
    let d = decide(&all);
    assert_eq!(d.lines().filter(|l| !l.starts_with('#')).count(), all.len());
    assert!(d.lines().filter(|l| !l.starts_with('#')).all(|l| l.split('\t').count() == 10));
    assert!(summary(&all, FIVE.len()).contains("== all"));
}
