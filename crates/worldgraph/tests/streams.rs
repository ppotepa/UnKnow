//! The data files that were split for the line limit (600) still make, one after the other in the order the loader reads
//! them, the stream of the single file they were. For each set: the parts sort next to each other and in order by
//! `source::order` (the order the build script and `Source::parse` read files in); the parts are within 600 lines; and the
//! bytes, the lines and a hash (FNV-1a, 64 bits) of the joined text are those recorded from the single file before the
//! split. The golden tables are read in the same way by `tests/golden.rs`.

use std::path::PathBuf;

use worldgraph::source;

fn fnv(text: &[u8]) -> u64 {
    text.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

fn read(dir: &PathBuf, name: &str) -> Vec<u8> {
    std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn stream(dir: &PathBuf, parts: &[&str]) -> Vec<u8> {
    let mut all = Vec::new();
    for (i, name) in parts.iter().enumerate() {
        let part = read(dir, name);
        assert!(part.iter().filter(|&&b| b == b'\n').count() <= 600, "{name} is over the line limit");
        assert!(part.ends_with(b"\n") || i == parts.len() - 1, "{name} must end at a line break");
        all.extend(part);
    }
    all
}

fn check(dir: &PathBuf, parts: &[&str], bytes: usize, lines: usize, hash: u64) {
    let all = stream(dir, parts);
    let n = all.iter().filter(|&&b| b == b'\n').count();
    assert_eq!((all.len(), n, fnv(&all)), (bytes, lines, hash), "{parts:?}: the stream is not the one of the single file");
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn the_split_concept_files_make_the_stream_of_the_single_files() {
    let dir = root().join("../../world/packs/core/concepts");
    check(&dir, &["20-people.txt", "21-people-kin.txt"], 10617, 718, 0xcd2f_f13b_afc7_f29c);
    check(&dir, &["30-items.txt", "31-items-home.txt", "32-items-goods.txt"], 16645, 1163, 0x96fa_45a2_e08f_d549);
    check(&dir, &["80-activities.txt", "81-activities-social.txt"], 13274, 971, 0x68c3_7284_3066_65d2);
}

#[test]
fn the_parts_of_a_concept_file_are_read_next_to_each_other_in_order() {
    let dir = root().join("../../world/packs/core/concepts");
    let mut found: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| format!("packs/core/concepts/{}", e.unwrap().file_name().to_string_lossy())).filter(|p| p.ends_with(".txt")).collect();
    // The order of the build script (`build.rs`) and of `Source::parse`: the same function.
    found.sort_by(|a, b| source::order(a, b));
    let names: Vec<&str> = found.iter().map(|p| p.rsplit('/').next().unwrap()).collect();
    let expect = [
        "00-top.txt", "10-creatures.txt", "20-people.txt", "21-people-kin.txt", "30-items.txt", "31-items-home.txt", "32-items-goods.txt",
        "40-materials.txt", "50-food.txt", "60-plants.txt", "70-places.txt", "80-activities.txt", "81-activities-social.txt",
        "90-events.txt", "91-states.txt", "92-ideas.txt", "93-time.txt",
    ];
    assert_eq!(names, expect);
    // A plain sort of the names gives the same order, so no reader that sorts differently can move a part.
    let mut plain = names.clone();
    plain.sort();
    assert_eq!(plain, names);
    // The graph built from them has what the single files gave (`tests/golden.rs::counts` pins the same numbers).
    let g = worldgraph::load(Some(&["core"])).unwrap();
    assert_eq!((g.nodes.len(), g.frames.len(), g.acts.len()), (1130, 40, 139));
}

#[test]
fn the_split_meanings_and_hints_make_the_stream_of_the_single_files() {
    let dir = root().join("../../world/packs/core/en");
    check(&dir, &["meanings-1.txt", "meanings-2.txt"], 52458, 1054, 0x09d6_d280_2902_34a4);
    check(&dir, &["hints-1.txt", "hints-2.txt"], 88573, 994, 0xbfee_2f62_2a66_3021);
    // The reader takes the parts in this order, next to each other, and nothing else of the folder between them.
    let mut found: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| format!("packs/core/en/{}", e.unwrap().file_name().to_string_lossy())).filter(|p| source::kind(p).is_some()).collect();
    found.sort_by(|a, b| source::order(a, b));
    let names: Vec<&str> = found.iter().map(|p| p.rsplit('/').next().unwrap()).collect();
    assert_eq!(names, ["hints-1.txt", "hints-2.txt", "meanings-1.txt", "meanings-2.txt", "words-1.txt", "words-2.txt", "words-3.txt"]);
    let kinds: Vec<_> = found.iter().map(|p| source::kind(p).unwrap().0).collect();
    use source::Kind::{Hints, Meanings, Words};
    assert_eq!(kinds, [Hints, Hints, Meanings, Meanings, Words, Words, Words]);
    // A single file is still read; a part with no number, two digits or another name is not.
    for (name, read) in [("meanings.txt", true), ("hints.txt", true), ("meanings-9.txt", true), ("meanings-10.txt", false), ("meanings-.txt", false), ("meanings-0.txt", false), ("meaningsx.txt", false), ("hints-a.txt", false)] {
        assert_eq!(source::kind(&format!("packs/core/en/{name}")).is_some(), read, "{name}");
    }
    // The compiled files read as the single files did: the same meanings and hints, and the same graph of them.
    let joined = |stem: &str| -> String {
        let parts: Vec<&(&str, &str)> = worldgraph::FILES.iter().filter(|(p, _)| p.starts_with(&format!("packs/core/en/{stem}-"))).collect();
        assert_eq!(parts.len(), 2, "{stem}: the parts compiled in");
        parts.iter().map(|(_, t)| *t).collect()
    };
    let (m, h) = (joined("meanings"), joined("hints"));
    let mut single: Vec<(&str, &str)> = worldgraph::FILES.iter().copied().filter(|(p, _)| !p.starts_with("packs/core/en/meanings-") && !p.starts_with("packs/core/en/hints-")).collect();
    single.push(("packs/core/en/meanings.txt", &m));
    single.push(("packs/core/en/hints.txt", &h));
    let told = |s: &source::Source| -> (Vec<(String, String)>, Vec<(String, String)>) {
        let pairs = |l: &[source::Meaning]| l.iter().map(|x| (x.concept.clone(), x.text.clone())).collect();
        (pairs(&s.meanings), pairs(&s.hints))
    };
    let split = source::Source::read(worldgraph::FILES, None).unwrap();
    let whole = source::Source::read(&single, None).unwrap();
    assert_eq!(told(&split), told(&whole));
    assert!(!split.meanings.is_empty() && !split.hints.is_empty());
    let (a, b) = (worldgraph::Graph::from_source(&split, &worldgraph::SOURCES).unwrap(), worldgraph::Graph::from_source(&whole, &worldgraph::SOURCES).unwrap());
    assert_eq!((a.meanings, a.meaning_stems, a.meant, a.denied, a.hinted), (b.meanings, b.meaning_stems, b.meant, b.denied, b.hinted));
}

#[test]
fn the_split_golden_tables_make_the_stream_of_the_single_files() {
    let dir = root().join("tests/golden");
    check(&dir, &["describe.tsv", "describe-2.tsv"], 143539, 1017, 0x46f7_26ca_7a80_97f4);
    check(&dir, &["roundtrip.tsv", "roundtrip-2.tsv"], 39863, 640, 0xdc52_4461_8a86_c5b5);
}
