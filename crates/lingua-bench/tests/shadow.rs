//! The shadow tool: the same table twice, and a switch that is restored leaves the next read unchanged.

use lingua_bench::shadow::{tables, Line, Switch, NAMES};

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
    let first = tables(&lines(), &[Switch::GraphFirst]);
    let _ = tables(&lines(), &[Switch::GraphFirst, Switch::GraphChildren, Switch::Message, Switch::FromGrammar]);
    let third = tables(&lines(), &[Switch::GraphFirst]);
    assert_eq!(first, third);
    assert!(!lingua::english::read::graph_first());
    assert!(!lingua::english::composition::graph_children());
    assert!(!lingua::english::dialogue::message_on());
}
