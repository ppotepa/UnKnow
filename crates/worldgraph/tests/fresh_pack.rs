//! A temporary pack with a fresh profession and a fresh good (packet B03B, O07.03 and O07.04), held in memory like the
//! add-on of `addon_pack.rs`: the core alone, and the core with the pack mounted as `packs/fresh/`. The pack is
//! written after `world/packs/demo/concepts/glass-and-ferry.txt` and `world/packs/demo/en/words.txt` and keeps to
//! their schema: concepts and words, and nothing else. It gives no event, no stock, no price and no employment: the
//! profession is a craft role and the good is a household thing made of clay, so every number it has is the one its
//! kind already had. Written by reading the source; not compiled or run.

use worldgraph::source::{key, Pos, Problem, Source};
use worldgraph::FILES;

const CONCEPTS: &str = "tilemaker\n  is: craft_role\n\ntile\n  is: household\n  made_of: clay\n";
const WORDS: &str = "n tilemaker = tilemaker\nn tile = tile\n";

/// The files of the core alone, whatever other packs the build holds.
fn core_files() -> Vec<(&'static str, &'static str)> {
    FILES.iter().copied().filter(|f| !f.0.starts_with("packs/") || f.0.starts_with("packs/core/")).collect()
}

/// The world as the files say it, with the pack when `fresh`.
fn read(fresh: bool) -> Result<Source, Vec<Problem>> {
    let mut files = core_files();
    if fresh {
        files.push(("packs/fresh/concepts/a.txt", CONCEPTS));
        files.push(("packs/fresh/en/words.txt", WORDS));
    }
    Source::read(&files, None)
}

fn show(errs: &[Problem]) -> String {
    errs.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n")
}

#[test]
fn a_fresh_profession_and_good_stand_when_the_pack_is_enabled_and_are_absent_when_it_is_not() {
    let absent = read(false).unwrap_or_else(|e| panic!("{}", show(&e)));
    let with = read(true).unwrap_or_else(|e| panic!("{}", show(&e)));
    for id in ["tilemaker", "tile"] {
        assert!(!absent.concepts.iter().any(|c| c.id == id), "{id} is in the core alone");
        assert!(with.concepts.iter().any(|c| c.id == id), "{id} is not in the world with the pack");
    }
    assert_eq!(with.concepts.len(), absent.concepts.len() + 2, "the pack adds the two concepts and no other");
    let kind_of = |id: &str| with.concepts.iter().find(|c| c.id == id).and_then(|c| c.parent.as_ref()).map(|(p, _)| p.as_str());
    assert_eq!(kind_of("tilemaker"), Some("craft_role"));
    assert_eq!(kind_of("tile"), Some("household"));
    for (lemma, concept) in [("tilemaker", "tilemaker"), ("tile", "tile")] {
        let word = with.words.iter().find(|w| w.lemma == lemma).unwrap_or_else(|| panic!("no word {lemma}"));
        assert_eq!((word.pos, word.concept.as_str()), (Pos::Noun, concept));
        assert!(!absent.words.iter().any(|w| w.lemma == lemma), "the word {lemma} is in the core alone");
    }
}

#[test]
fn the_pack_invents_no_event_stock_price_or_employment() {
    let absent = read(false).unwrap_or_else(|e| panic!("{}", show(&e)));
    let with = read(true).unwrap_or_else(|e| panic!("{}", show(&e)));
    // no game line: no trade, no home, no recipe, no legend name
    assert_eq!(with.game.len(), absent.game.len());
    assert_eq!(with.frames.len(), absent.frames.len());
    for id in ["tilemaker", "tile"] {
        let c = with.concepts.iter().find(|c| c.id == id).expect("the concept is there");
        assert!(c.numbers.is_empty(), "{id} has a number of its own (a price or a stock)");
        assert!(c.frame.is_none(), "{id} is an event");
        assert!(c.roles.is_empty(), "{id} fills a role");
    }
    let tile = with.concepts.iter().find(|c| c.id == "tile").expect("the good is there");
    assert!(!tile.links.is_empty() && tile.links.iter().all(|l| l.rel == "made_of" && l.to == "clay"), "{:?}", tile.links);
}

#[test]
fn the_fresh_names_take_no_number_a_core_name_has() {
    let absent = read(false).unwrap_or_else(|e| panic!("{}", show(&e)));
    assert!(!absent.concepts.is_empty());
    for fresh in ["tilemaker", "tile"] {
        assert!(absent.concepts.iter().all(|c| key(&c.id) != key(fresh)), "{fresh} shares its number with a core concept");
    }
    assert_ne!(key("tilemaker"), key("tile"));
}
