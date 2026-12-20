//! Mistakes a data file is refused for, each named with its file and line. The six broken packs of
//! the audit (D1 to D6) are rebuilt here as small files in memory; a word that names two concepts
//! is reported by `Source::notes` (not by `Source::read`) until the owner decides it is an error.

use worldgraph::source::{Problem, Source};

// The base world of `packs.rs`: a schema, the frames, the entries and the words of one pack `t`.
const SCHEMA: &str = "scale size: small big\nfeature made used\nflag magic\nrelation works_at: person -> place\n";
const FRAMES: &str = "frame make make | made\n  role agent person\n  role result thing\nframe repair repair | repaired\n  role agent person\n  role theme thing\n  role instrument thing\n";
const ENTRIES: &str = "thing\n  reality: sim\n\nperson\n  is: thing\n\nplace\n  is: thing\n\nactivity\n  is: thing\n\nbaker\n  is: person\n  has: size:big, magic\n  works_at: bakery\n\nbakery\n  is: place\n\nbake\n  is: activity\n  frame: make\n    agent: baker\n";
const WORDS: &str = "n baker = baker\nn bakery = bakery\nv bake = bake\n";
const CONCEPTS: &str = "packs/t/concepts/a.txt";
const WORDS_FILE: &str = "packs/t/en/words.txt";

/// The base world with `extra` added to its entries and `words` to its word lines.
fn world(extra: &str, words: &str) -> (String, String) {
    (format!("{ENTRIES}{extra}"), format!("{WORDS}{words}"))
}

/// Reads the base world with the additions; the result as `Source::read` gives it.
fn read(extra: &str, words: &str) -> Result<Source, Vec<Problem>> {
    let (e, w) = world(extra, words);
    let files = [("schema.txt", SCHEMA), ("packs/t/frames.txt", FRAMES), (CONCEPTS, e.as_str()), (WORDS_FILE, w.as_str())];
    Source::read(&files, None)
}

/// The number (from 1) of the first line of `text` that contains `needle`.
fn line_of(text: &str, needle: &str) -> u32 {
    text.lines().position(|l| l.contains(needle)).expect("the needle is in the text") as u32 + 1
}

/// Asserts that the reading with `extra` is refused, with a problem at the line of `needle` in the
/// concept file whose text has `key`.
fn refused_at(extra: &str, needle: &str, key: &str) {
    let (e, _) = world(extra, "");
    let line = line_of(&e, needle);
    let errs = read(extra, "").err().expect("the reading is refused");
    assert!(
        errs.iter().any(|p| p.file == CONCEPTS && p.line == line && p.text.contains(key)),
        "no problem at line {line} ({needle}) with `{key}`: {errs:?}"
    );
}

/// The problems `Source::notes` gives for the base world with `bread` and `rope` as things and `words`
/// added to the word lines.
fn notes_of(words: &str) -> Vec<Problem> {
    let (e, w) = world("\nbread\n  is: thing\n\nrope\n  is: thing\n", words);
    let files = [("schema.txt", SCHEMA), ("packs/t/frames.txt", FRAMES), (CONCEPTS, e.as_str()), (WORDS_FILE, w.as_str())];
    let (s, _) = Source::parse(&files, None);
    s.notes()
}

#[test]
fn five_broken_packs_are_refused_with_their_line_and_a_clashing_word_is_noted() {
    // D1: a role the frame does not have
    refused_at("\nbadrole\n  is: activity\n  frame: make\n    frobnicator: baker\n", "frobnicator: baker", "frobnicator");
    // D2: a filler of a kind the role does not take
    refused_at("\nbread\n  is: thing\n\nbadtype\n  is: activity\n  frame: make\n    agent: bread\n", "agent: bread", "wants for `agent`");
    // D4: a kind that is a kind of itself, through another; the loop is named at the first of its lines
    refused_at("\nloopa\n  is: loopb\n\nloopb\n  is: loopa\n", "is: loopb", "a kind of itself");
    // D5: an unknown method, which the frame has no role for
    refused_at("\nbadmethod\n  is: activity\n  frame: make\n    method: teleport\n", "method: teleport", "has no role `method`");
    // D6: a role the frame of the activity does not have, lost in its projection
    refused_at("\nbread\n  is: thing\n\nbadproj\n  is: activity\n  frame: repair\n    result: bread\n", "result: bread", "has no role `result`");
    // D3: a word that names two concepts. The shipped packs contain such pairs, so this is a note
    // (`Source::notes`) and not an error of `Source::read`; see the report of the repair wave.
    let (_, w) = world("", "n bread = bread\nn rope = rope\nn bread = rope\n");
    let line = line_of(&w, "n bread = rope");
    let first = line_of(&w, "n bread = bread");
    let want = format!("the word `bread` already names `bread` at {WORDS_FILE}:{first}; a word names one concept of its kind, or mark one of them `local`");
    let notes = notes_of("n bread = bread\nn rope = rope\nn bread = rope\n");
    assert!(
        notes.iter().any(|p| p.file == WORDS_FILE && p.line == line && p.text == want),
        "no note at line {line} with the clash: {notes:?}"
    );
}

#[test]
fn a_local_name_may_share_a_word() {
    // the same pair as in the test above is named ...
    let plain = notes_of("n bread = bread\nn bread = rope\n");
    assert!(plain.iter().any(|p| p.text.contains("already names `bread`")), "{plain:?}");
    // ... and accepted when one of the two lines is marked `local`, whichever comes first
    let later = notes_of("n bread = bread\nn bread [local] = rope\n");
    assert!(!later.iter().any(|p| p.text.contains("already names")), "{later:?}");
    let earlier = notes_of("n bread [local] = bread\nn bread = rope\n");
    assert!(!earlier.iter().any(|p| p.text.contains("already names")), "{earlier:?}");
    // a different part of speech is no clash: `bread` as a noun and as a verb
    let verb = notes_of("n bread = bread\nv bread = rope\n");
    assert!(!verb.iter().any(|p| p.text.contains("already names")), "{verb:?}");
}

#[test]
fn the_core_packs_still_read() {
    let errs = Source::read(worldgraph::FILES, None).err().unwrap_or_default();
    assert!(errs.is_empty(), "the shipped packs read with problems: {errs:?}");
}

/// The index of the first problem whose text has `key`.
fn position(errs: &[Problem], key: &str) -> usize {
    errs.iter().position(|p| p.text.contains(key)).unwrap_or_else(|| panic!("no problem with `{key}`: {errs:?}"))
}

#[test]
fn the_checks_report_in_the_order_of_their_sections_and_a_wrong_tree_stops_the_rest() {
    // An unknown dimension in an entry (what an entry says) comes before a mark that is none (the words), as the
    // sections run: the schema, the numbers made from the names, the numbers, the tree, the entries, the frames, the
    // game's names, the words.
    let errs = read("\nbread\n  is: thing\n  has: bogusdim\n", "n bread [wrongmark] = bread\n").err().expect("refused");
    assert!(position(&errs, "bogusdim") < position(&errs, "`wrongmark` is not a mark"), "{errs:?}");
    // With the tree wrong a concept's kind is unknown: the later checks do not run, so the words are not read for a mark.
    let errs = read("\nloopa\n  is: loopb\n\nloopb\n  is: loopa\n\nbread\n  is: thing\n  has: bogusdim\n", "n bread [wrongmark] = bread\n").err().expect("refused");
    assert!(errs.iter().any(|p| p.text.contains("a kind of itself")), "{errs:?}");
    assert!(!errs.iter().any(|p| p.text.contains("bogusdim") || p.text.contains("wrongmark")), "a wrong tree stops the checks after it: {errs:?}");
}

#[test]
fn notes_do_not_reject_and_the_notes_are_the_same_as_the_ones_the_reading_keeps_apart() {
    // A word two concepts share is a note and the files still read: the verdict of `read` is not changed by the notes.
    let (e, w) = world("\nbread\n  is: thing\n\nrope\n  is: thing\n", "n bread = bread\nn rope = rope\nn bread = rope\n");
    let files = [("schema.txt", SCHEMA), ("packs/t/frames.txt", FRAMES), (CONCEPTS, e.as_str()), (WORDS_FILE, w.as_str())];
    let source = Source::read(&files, None).expect("a shared word does not refuse the files");
    assert!(source.notes().iter().any(|p| p.text.contains("already names")));
}

/// The problems about trade names (W42) of a small game file, with the legend lines and trade lines `lines`.
fn trade_names(lines: &str) -> Vec<Problem> {
    const FILE: &str = "packs/t/game.txt";
    let concepts = "thing\n  reality: sim\n\nperson\n  is: thing\n\nbaker\n  is: person\n\nsmith\n  is: person\n\nboar\n  is: thing\n";
    let files = [("schema.txt", "list thing trade legend\n"), ("packs/t/frames.txt", ""), ("packs/t/concepts/a.txt", concepts), (FILE, lines)];
    match Source::read(&files, None) {
        Ok(_) => vec![],
        Err(all) => all.into_iter().filter(|p| p.file == FILE && (p.text.contains("apart from its case") || p.text.contains("another concept"))).collect(),
    }
}

#[test]
fn a_trade_word_that_repeats_another_apart_from_its_case_is_refused_at_its_line() {
    let found = trade_names("trade smith = smith\ntrade Smith = baker\n");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].line, 2);
    assert!(found[0].text.contains("`trade Smith`") && found[0].text.contains("`trade smith`"), "{}", found[0].text);
}

#[test]
fn a_trade_word_that_is_the_legend_name_of_another_target_is_refused() {
    let found = trade_names("legend Boar = boar\ntrade boar = baker\n");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].line, 2);
    assert!(found[0].text.contains("`legend Boar`") && found[0].text.contains("line 1"), "{}", found[0].text);
}

#[test]
fn a_legend_name_of_the_same_target_and_a_word_with_no_legend_line_are_legal() {
    // `baker` is its own legend name; `bun` is an alias of the same concept with no legend line.
    assert_eq!(trade_names("legend Baker = baker\ntrade baker = baker\ntrade bun = baker\n"), vec![]);
    assert_eq!(trade_names("trade smith = smith\ntrade baker = baker\n"), vec![]);
}
