//! The professions and the recipes come from the files of the world: the trade lines and the
//! workplace and home lines of `game.txt`, and the recipe lines that name an activity. The
//! generated consts keep the numbers the game had in its code, and a new profession or recipe
//! needs no change to Rust.

use worldgraph::source::Source;
use worldgraph::{COOK_ORDER, FILES, HOME_TRADES, RECIPES, TRADES, TRADE_CONCEPTS, WORKPLACES};

/// The files of the core alone: the world's own files and `packs/core/`, whatever other packs the build holds
/// (the same choice as `load(Some(&["core"]))` in `packs.rs`).
fn core_files() -> Vec<(&'static str, &'static str)> {
    FILES.iter().copied().filter(|f| !f.0.starts_with("packs/") || f.0.starts_with("packs/core/")).collect()
}

const WORKSHOP: &str = "workplace Workshop = smith/smith,carpenter/carpenter";
const WORKSHOP_WITH_ROPEMAKER: &str = "workplace Workshop = smith/smith,carpenter/carpenter,ropemaker/ropemaker";

/// A concept of a profession, modelled on `carpenter`, and an activity modelled on `bake`.
const CONCEPTS: &str = "ropemaker\n  is: craft_role\n\nbake_rolls\n  is: craft_act\n  frame: make\n    agent: baker\n    material: flour\n    place: bakery\n    result: bread\n";
/// The words of the two new concepts.
const WORDS: &str = "n ropemaker = ropemaker\nv bake rolls = bake_rolls\n";
/// The trade line of the new profession (after the core's `baker`) and the recipe line of the new activity.
const GAME: &str = "trade ropemaker = ropemaker\nrecipe bake_rolls = flour*1>loaf*2;minutes=30\n";

/// The quoted names of the list of a generated const, in order; `decl` is the start of its declaration.
fn names_of(text: &str, decl: &str) -> Vec<String> {
    let at = text.find(decl).unwrap_or_else(|| panic!("the generated text has no `{decl}`"));
    let body = &text[at..];
    let body = &body[..body.find("];").expect("the list ends with `];`")];
    body.split('"').skip(1).step_by(2).map(str::to_string).collect()
}

/// Checks recipe `i` of `RECIPES` against the numbers the game had in `ledger.rs`.
fn check_recipe(i: usize, inputs: &[(&str, u16)], tool: Option<&str>, outputs: &[(&str, u16)], minutes: u16, wear: u8, oven: bool) {
    let r = &RECIPES[i];
    assert_eq!(r.inputs, inputs, "recipe {i}: inputs");
    assert_eq!(r.tool, tool, "recipe {i}: tool");
    assert_eq!(r.outputs, outputs, "recipe {i}: outputs");
    assert_eq!((r.minutes, r.wear, r.oven), (minutes, wear, oven), "recipe {i}: minutes, wear, oven");
}

#[test]
fn the_core_trades_keep_their_codes() {
    const OLD: [&str; 16] = [
        "newcomer", "host", "cook", "keeper", "clerk", "warden", "acolyte", "smith", "carpenter", "farmer",
        "stallkeeper", "weaver", "potter", "tailor", "cooper", "basketmaker",
    ];
    // The active set may hold an add-on's trades after the core's: the prefix is exact, the rest is counted.
    assert_eq!(&TRADES[..16], &OLD[..]);
    assert_eq!(TRADES[16], "baker");
    assert!(TRADES.len() >= 17);
    assert_eq!(TRADE_CONCEPTS.len(), TRADES.len());
    // The core alone has exactly seventeen.
    let core = worldgraph::tables::generate(&Source::read(&core_files(), None).expect("the core reads"));
    assert_eq!(names_of(&core, "TRADES:").len(), 17);
    assert_eq!(names_of(&core, "TRADES:")[..], TRADES[..17]);
}

#[test]
fn every_trade_has_a_concept() {
    let g = worldgraph::load(Some(&["core"])).unwrap();
    for &id in &TRADE_CONCEPTS[..17] {
        let n = g.look(id).unwrap_or_else(|| panic!("the trade concept `{id}` is not a concept of the core pack"));
        assert_eq!(g.node(n).id, id);
    }
    // An add-on's trades name concepts of the whole set.
    let all = worldgraph::load(None).unwrap();
    for &id in TRADE_CONCEPTS {
        assert!(all.look(id).is_some(), "the trade concept `{id}` is in no pack");
    }
}

#[test]
fn every_workplace_pair_names_trades() {
    for (kind, pairs) in WORKPLACES {
        for &(first, later) in pairs.iter() {
            assert!(TRADES.contains(&first), "{kind}: `{first}` is no trade");
            assert!(TRADES.contains(&later), "{kind}: `{later}` is no trade");
        }
    }
    let workshop = WORKPLACES.iter().find(|e| e.0 == "Workshop").expect("a Workshop is a workplace").1;
    assert_eq!(workshop.to_vec(), vec![("smith", "smith"), ("carpenter", "carpenter")]);
    // The core's five homes come first; an add-on may add more after them.
    assert_eq!(&HOME_TRADES[..5], &["weaver", "potter", "tailor", "cooper", "basketmaker"]);
    assert!(HOME_TRADES.len() >= 5);
}

#[test]
fn the_core_recipes_keep_their_numbers() {
    // saw: wood*2 -> plank*3, with a saw, 60 minutes, wear 2
    check_recipe(0, &[("wood", 2)], Some("saw"), &[("plank", 3)], 60, 2, false);
    // mill_grain: grain*2 -> flour*1, 30 minutes
    check_recipe(1, &[("grain", 2)], None, &[("flour", 1)], 30, 0, false);
    // bake: flour*1 and wood*1 -> loaf*3, 45 minutes, in an oven
    check_recipe(2, &[("flour", 1), ("wood", 1)], None, &[("loaf", 3)], 45, 0, true);
    // stew: grain*1 and wood*1 -> stew*2, 30 minutes
    check_recipe(3, &[("grain", 1), ("wood", 1)], None, &[("stew", 2)], 30, 0, false);
    assert_eq!(COOK_ORDER[..2], ["bake", RECIPES[3].activity]);
}

#[test]
fn a_profession_and_a_recipe_come_from_data_alone() {
    // The core game.txt with the new profession on the Workshop line.
    let core_game = FILES.iter().find(|f| f.0 == "packs/core/game.txt").map(|f| f.1).expect("the core has a game.txt");
    assert!(core_game.contains(WORKSHOP), "the core game.txt has the Workshop line");
    let core_game = core_game.replacen(WORKSHOP, WORKSHOP_WITH_ROPEMAKER, 1);

    let mut files: Vec<(&str, &str)> = core_files().into_iter().filter(|f| f.0 != "packs/core/game.txt").collect();
    files.push(("packs/core/game.txt", core_game.as_str()));
    files.push(("packs/t/concepts/a.txt", CONCEPTS));
    files.push(("packs/t/en/words.txt", WORDS));
    files.push(("packs/t/game.txt", GAME));

    let src: Source = Source::read(&files, None)
        .unwrap_or_else(|e| panic!("the files are not read:\n{}", e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n")));
    let text = worldgraph::tables::generate(&src);

    // the new profession is the 18th trade, after the core's seventeen
    let trades = names_of(&text, "TRADES:");
    assert_eq!(trades.len(), 18, "the trades: {trades:?}");
    assert_eq!(trades[17], "ropemaker");

    // the new recipe is row 4 (after the four core rows) and names its activity
    let at = text.find("RECIPES:").expect("the generated text has RECIPES");
    let rows: Vec<&str> = text[at..].split("RecipeRow {").skip(1).collect();
    assert_eq!(rows.len(), 5, "the recipe rows");
    assert!(rows[4].contains("\"bake_rolls\""), "row 4 is bake_rolls: {}", rows[4]);
    assert!(rows[..4].iter().all(|r| !r.contains("\"bake_rolls\"")));
}

/// The sixth home is a trade given by data alone: `home 6 = ropemaker` after the core's five; the numbering must go on.
#[test]
fn a_sixth_home_comes_from_data_and_the_numbers_go_on_in_order() {
    let build = |game: &str| {
        let mut files = core_files();
        files.push(("packs/t/concepts/a.txt", CONCEPTS));
        files.push(("packs/t/en/words.txt", WORDS));
        files.push(("packs/t/game.txt", game));
        Source::read(&files, None).map_err(|e| e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n"))
    };
    let game = format!("{GAME}home 6 = ropemaker\n");
    let text = worldgraph::tables::generate(&build(&game).expect("home 6 reads"));
    let homes = names_of(&text, "HOME_TRADES:");
    assert_eq!(homes.len(), 6, "{homes:?}");
    assert_eq!(homes[..5], HOME_TRADES[..5]);
    assert_eq!(homes[5], "ropemaker");
    // Skipping a number, or a trade with no line, is refused with its line.
    let err = build(&format!("{GAME}home 7 = ropemaker\n")).err().expect("home 7 first");
    assert!(err.contains("numbered 1, 2, 3"), "{err}");
    let err = build(&format!("{GAME}home 6 = nobody\n")).err().expect("no such trade");
    assert!(err.contains("nobody"), "{err}");
}
