//! A real add-on pack (W41): `fixtures/addon/` holds one trade (`ropemaker`, with no `legend` line, which decision
//! 301 allows), one recipe (`bake_rolls`) and the sixth home. Two configurations are built from the same files: the
//! core alone, and the core with the add-on mounted as `packs/addon/`. The core's codes (trades 0 to 16, recipes 0 to
//! 3, homes 0 to 4) are exact in both; the add-on stands at trade 17, recipe 4 and home 5. The tables the library was
//! built with (`worldgraph::TRADES` and the others) belong to whichever packs the build found, so the last test reads
//! them for either case.

use worldgraph::source::Source;
use worldgraph::{FILES, HOME_TRADES, RECIPES, TRADES};

const CONCEPTS: &str = include_str!("fixtures/addon/concepts/a.txt");
const WORDS: &str = include_str!("fixtures/addon/en/words.txt");
const GAME: &str = include_str!("fixtures/addon/game.txt");

/// The files of the core alone, whatever other packs the build holds.
fn core_files() -> Vec<(&'static str, &'static str)> {
    FILES.iter().copied().filter(|f| !f.0.starts_with("packs/") || f.0.starts_with("packs/core/")).collect()
}

/// The generated tables of the core, with the add-on when `addon`.
fn tables(addon: bool) -> String {
    let mut files = core_files();
    if addon {
        files.push(("packs/addon/concepts/a.txt", CONCEPTS));
        files.push(("packs/addon/en/words.txt", WORDS));
        files.push(("packs/addon/game.txt", GAME));
    }
    let src = Source::read(&files, None).unwrap_or_else(|e| panic!("{}", e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n")));
    worldgraph::tables::generate(&src)
}

/// The quoted names of a generated list, in order.
fn names_of(text: &str, decl: &str) -> Vec<String> {
    let at = text.find(decl).unwrap_or_else(|| panic!("no `{decl}`"));
    let body = &text[at..];
    let body = &body[..body.find("];").expect("the list ends")];
    body.split('"').skip(1).step_by(2).map(str::to_string).collect()
}

fn activities(text: &str) -> Vec<String> {
    let at = text.find("RECIPES:").expect("RECIPES");
    let end = text.find("COOK_ORDER").expect("COOK_ORDER");
    text[at..end].split("RecipeRow { activity: \"").skip(1).map(|r| r[..r.find('"').unwrap()].to_string()).collect()
}

fn data_id(text: &str) -> &str {
    let at = text.find("DATA_ID: u64 = ").expect("DATA_ID");
    text[at..].lines().next().unwrap()
}

#[test]
fn the_addon_stands_after_the_core_and_moves_nothing_before_it() {
    let (core, with) = (tables(false), tables(true));
    let (ct, wt) = (names_of(&core, "TRADES:"), names_of(&with, "TRADES:"));
    assert_eq!((ct.len(), wt.len()), (17, 18));
    assert_eq!(wt[..17], ct[..], "the trades 0 to 16 are the core's");
    assert_eq!(wt[17], "ropemaker");
    let (ca, wa) = (activities(&core), activities(&with));
    assert_eq!((ca.len(), wa.len()), (4, 5));
    assert_eq!(wa[..4], ca[..], "the recipes 0 to 3 are the core's");
    assert_eq!(wa[4], "bake_rolls");
    let (ch, wh) = (names_of(&core, "HOME_TRADES:"), names_of(&with, "HOME_TRADES:"));
    assert_eq!(ch.len(), 5);
    assert_eq!(wh[..5], ch[..]);
    assert_eq!(wh[5], "ropemaker", "home 6 is the sixth home, code 5");
    assert_ne!(data_id(&core), data_id(&with), "a save of the core is refused by the build with the add-on");
}

#[test]
fn a_trade_with_no_legend_line_is_legal_and_has_no_mcl_name() {
    // The fixture's comment says "no legend line"; only the lines that are read count.
    assert!(!GAME.lines().map(str::trim).filter(|l| !l.starts_with('#')).any(|l| l.split_whitespace().next() == Some("legend")), "the fixture gives the trade no legend line");
    assert!(Source::read(&{
        let mut files = core_files();
        files.push(("packs/addon/concepts/a.txt", CONCEPTS));
        files.push(("packs/addon/en/words.txt", WORDS));
        files.push(("packs/addon/game.txt", GAME));
        files
    }, None).is_ok());
}

/// The tables this build holds are the core's, or the core's with the add-on, and nothing in between.
#[test]
fn the_active_set_is_the_core_with_or_without_the_addon() {
    assert!(TRADES.len() >= 17 && RECIPES.len() >= 4 && HOME_TRADES.len() >= 5);
    assert_eq!(TRADES[..17], names_of(&tables(false), "TRADES:")[..]);
    if TRADES.len() > 17 && TRADES[17] == "ropemaker" {
        assert_eq!((TRADES.len(), RECIPES.len(), HOME_TRADES.len()), (18, 5, 6));
        assert_eq!((RECIPES[4].activity, HOME_TRADES[5]), ("bake_rolls", "ropemaker"));
    } else {
        assert_eq!((TRADES.len(), RECIPES.len(), HOME_TRADES.len()), (17, 4, 5));
    }
}
