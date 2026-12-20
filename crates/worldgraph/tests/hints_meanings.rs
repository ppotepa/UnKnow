//! Cards F301 to F304 (R5.1, S4.4): the hints and meanings of the core pack, each in two parts
//! (`hints-1/2.txt`, `meanings-1/2.txt`). The checks of `Source::check` already refuse an unknown concept and a
//! concept told twice; these tests hold the real files to them in one place and show that nothing the files say is
//! dropped on the way to the graph. Written by reading the source; not compiled or run.

use std::collections::BTreeSet;
use worldgraph::source::{Meaning, Source};
use worldgraph::FILES;

const CONCEPTS: &str = "tilemaker\n  is: craft_role\n\ntile\n  is: household\n  made_of: clay\n";
const WORDS: &str = "n tilemaker = tilemaker\nn tile = tile\n";
const TILE_MEANING: &str = "tile = a flat piece of fired clay\n";

fn show(errs: &[worldgraph::source::Problem]) -> String {
    errs.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n")
}

fn text_of(path: &str) -> &'static str {
    FILES.iter().find(|f| f.0 == path).unwrap_or_else(|| panic!("the build holds no {path}")).1
}

/// The `concept = text` lines of a told file, in order.
fn told(path: &str) -> Vec<(&'static str, &'static str)> {
    text_of(path)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| l.split_once('=').map(|(a, b)| (a.trim(), b.trim())).unwrap_or_else(|| panic!("{path}: `{l}` is no `concept = text` line")))
        .collect()
}

fn concepts_of(path: &str) -> BTreeSet<&'static str> {
    told(path).into_iter().map(|t| t.0).collect()
}

fn core() -> Source {
    let files: Vec<(&str, &str)> = FILES.iter().copied().filter(|f| !f.0.starts_with("packs/") || f.0.starts_with("packs/core/")).collect();
    Source::read(&files, None).unwrap_or_else(|e| panic!("{}", show(&e)))
}

const HINTS: [&str; 2] = ["packs/core/en/hints-1.txt", "packs/core/en/hints-2.txt"];
const MEANINGS: [&str; 2] = ["packs/core/en/meanings-1.txt", "packs/core/en/meanings-2.txt"];

#[test]
fn both_parts_of_the_hints_and_of_the_meanings_are_read_and_nothing_they_say_is_dropped() {
    let src = core();
    let en = |l: &[Meaning]| l.iter().filter(|m| m.lang == "en").count();
    for (parts, read) in [(HINTS, en(&src.hints)), (MEANINGS, en(&src.meanings))] {
        let counts: Vec<usize> = parts.iter().map(|p| told(p).len()).collect();
        assert!(counts.iter().all(|&n| n > 0), "a part is empty: {parts:?} {counts:?}");
        assert_eq!(read, counts.iter().sum::<usize>(), "the reader holds every line of {parts:?}");
    }
}

#[test]
fn no_concept_has_hints_or_a_meaning_in_both_parts_of_its_file() {
    for parts in [HINTS, MEANINGS] {
        let (a, b) = (concepts_of(parts[0]), concepts_of(parts[1]));
        assert!(!a.is_empty() && !b.is_empty());
        let both: Vec<&&str> = a.intersection(&b).collect();
        assert!(both.is_empty(), "told in both {parts:?}: {both:?}");
        for p in parts {
            let lines = told(p);
            assert_eq!(lines.len(), concepts_of(p).len(), "{p}: a concept is told twice in one part");
        }
    }
}

#[test]
fn every_told_concept_is_named_by_its_full_id_and_by_one_concept_only() {
    let src = core();
    for path in HINTS.iter().chain(MEANINGS.iter()) {
        let lines = told(path);
        assert!(!lines.is_empty());
        for (name, _) in lines {
            let exact = src.concepts.iter().filter(|c| c.id == name).count();
            assert_eq!(exact, 1, "{path}: `{name}` is no concept id, or is more than one");
        }
    }
}

#[test]
fn the_graph_keeps_each_meaning_on_its_own_concept_exactly_as_written() {
    let g = worldgraph::load(Some(&["core"])).unwrap_or_else(|e| panic!("{e}"));
    let mut seen = 0;
    for path in MEANINGS {
        for (name, text) in told(path) {
            let n = g.look(name).unwrap_or_else(|| panic!("no node for {name}"));
            assert_eq!(g.node(n).id, name, "{name} resolved to another concept");
            assert_eq!(g.meanings[n as usize].as_deref(), Some(text), "the meaning of {name}");
            seen += 1;
        }
    }
    assert!(seen > 0);
    assert_eq!(g.meanings.iter().filter(|m| m.is_some()).count(), seen, "a meaning sits on a concept no line names");
}

#[test]
fn every_concept_with_hints_is_a_node_the_hinted_words_lead_to() {
    let g = worldgraph::load(Some(&["core"])).unwrap_or_else(|e| panic!("{e}"));
    let told_nodes: BTreeSet<u32> = HINTS.iter().flat_map(|p| told(p)).map(|(c, _)| g.look(c).unwrap_or_else(|| panic!("no node for {c}"))).collect();
    assert!(!told_nodes.is_empty());
    let hinted: BTreeSet<u32> = g.hinted.values().flatten().copied().collect();
    assert!(hinted.is_subset(&told_nodes), "a word leads to a concept no line of hints names");
}

/// The disabled-pack control: a line of a core file that names a concept only an add-on pack makes is an error with
/// the pack off and a meaning with it on; and a meaning file inside the pack is left out with the pack.
#[test]
fn a_meaning_of_a_concept_of_a_pack_stands_only_while_the_pack_is_mounted() {
    let mut files: Vec<(&str, &str)> = FILES.iter().copied().filter(|f| !f.0.starts_with("packs/") || f.0.starts_with("packs/core/")).collect();
    files.push(("packs/fresh/concepts/a.txt", CONCEPTS));
    files.push(("packs/fresh/en/words.txt", WORDS));
    files.push(("packs/fresh/en/meanings.txt", TILE_MEANING));
    let base = core().meanings.len();
    let off = Source::read(&files, Some(&["core"])).unwrap_or_else(|e| panic!("{}", show(&e)));
    assert_eq!(off.meanings.len(), base, "the pack's meaning leaked in with the pack off");
    let on = Source::read(&files, Some(&["core", "fresh"])).unwrap_or_else(|e| panic!("{}", show(&e)));
    assert_eq!(on.meanings.len(), base + 1);
    assert_eq!(on.meanings.iter().filter(|m| m.concept == "tile").count(), 1);
    // the same line in a core part
    files.retain(|f| f.0 != "packs/fresh/en/meanings.txt");
    files.push(("packs/core/en/meanings-9.txt", TILE_MEANING));
    let err = Source::read(&files, Some(&["core"])).expect_err("a core line naming a concept of an unmounted pack");
    assert!(show(&err).contains("packs/core/en/meanings-9.txt:1: there is no concept `tile`"), "{}", show(&err));
    Source::read(&files, Some(&["core", "fresh"])).unwrap_or_else(|e| panic!("{}", show(&e)));
}

#[test]
fn a_second_sense_in_the_other_part_is_refused_by_name_and_line() {
    let mut files: Vec<(&str, &str)> = FILES.iter().copied().filter(|f| !f.0.starts_with("packs/") || f.0.starts_with("packs/core/")).collect();
    let (name, _) = told(MEANINGS[0])[0];
    let again = format!("{name} = something else\n");
    files.push(("packs/core/en/meanings-9.txt", &again));
    let err = Source::read(&files, None).expect_err("a concept with two meanings");
    assert!(show(&err).contains(&format!("packs/core/en/meanings-9.txt:1: `{name}` has two meanings")), "{}", show(&err));
}
