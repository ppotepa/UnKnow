//! Card F256 (R5.1, S4.4): the ids of the core concepts stand where the files put them. The number of a name is
//! `source::key` and a save keeps it; the position of a concept in the graph is its place in the files. These tests
//! do not pin the digest (the golden tests do, and only the coordinator re-records it); they show that the numbers
//! and places are one-to-one, so a changed file moves them visibly. Written by reading the source; not compiled or run.

use std::collections::BTreeMap;
use worldgraph::source::{key, Source};
use worldgraph::FILES;

fn core_files() -> Vec<(&'static str, &'static str)> {
    FILES.iter().copied().filter(|f| !f.0.starts_with("packs/") || f.0.starts_with("packs/core/")).collect()
}

fn core() -> Source {
    Source::read(&core_files(), None).unwrap_or_else(|e| panic!("{}", e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n")))
}

#[test]
fn no_two_names_of_the_core_share_a_number_and_each_number_leads_to_its_own_concept() {
    let src = core();
    assert!(src.concepts.len() > 100);
    let g = worldgraph::load(Some(&["core"])).unwrap_or_else(|e| panic!("{e}"));
    let mut by_key: BTreeMap<u32, &str> = BTreeMap::new();
    for (i, c) in src.concepts.iter().enumerate() {
        for name in std::iter::once(c.id.as_str()).chain(c.was.iter().map(|w| w.0.as_str())) {
            if let Some(other) = by_key.insert(key(name), name) {
                assert_eq!(other, name, "`{other}` and `{name}` share a number");
            }
            assert_eq!(g.keys.get(&key(name)).copied(), Some(i as u32), "the number of `{name}` does not lead to concept {i}");
        }
    }
}

#[test]
fn the_graph_lists_the_concepts_in_the_order_the_files_write_them_and_twice_the_same() {
    let src = core();
    let (a, b) = (worldgraph::load(Some(&["core"])).unwrap(), worldgraph::load(Some(&["core"])).unwrap());
    assert_eq!(a.nodes.len(), src.concepts.len());
    for (i, c) in src.concepts.iter().enumerate() {
        assert_eq!(a.nodes[i].id, c.id, "ordinal {i}");
        assert_eq!(b.nodes[i].id, c.id, "ordinal {i} on the second read");
    }
    assert_eq!(a.digest(), b.digest());
}

/// An intentional change of the data changes the identity: one more concept, with its word, is another digest, and
/// the concepts the core already had keep their places.
#[test]
fn another_concept_is_another_data_identity_and_moves_no_core_ordinal() {
    let base = worldgraph::Graph::from_source(&core(), &worldgraph::SOURCES).unwrap_or_else(|e| panic!("{e}"));
    let mut files = core_files();
    files.push(("packs/extra/concepts/a.txt", "gizmo\n  is: household\n"));
    files.push(("packs/extra/en/words.txt", "n gizmo = gizmo\n"));
    let more_src = Source::read(&files, None).unwrap_or_else(|e| panic!("{}", e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n")));
    let more = worldgraph::Graph::from_source(&more_src, &worldgraph::SOURCES).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(more.nodes.len(), base.nodes.len() + 1);
    assert_ne!(more.digest(), base.digest(), "a new concept left the identity as it was");
    for (i, n) in base.nodes.iter().enumerate() {
        assert_eq!(more.nodes[i].id, n.id, "ordinal {i} moved");
    }
    assert_eq!(more.nodes.last().map(|n| n.id.as_str()), Some("gizmo"));
}
