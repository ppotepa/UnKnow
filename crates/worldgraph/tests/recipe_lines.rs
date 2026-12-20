//! The `recipe`, `trade` lines of `game.txt` are checked at the boundary of the format, before the
//! tables are generated: a recipe takes at least one item (nothing is made from nothing, and the
//! ledger gives a product the owner and the spot of its first input), a list has at most 255 items,
//! a game at most 256 recipes and 256 trades (a save names them by one byte). A mistake is named with
//! its file and line. Cards W02 and W03.
//!
//! The tests read a small world in memory (`packs/t`), as `diagnostics.rs` does, and look only at the
//! problems of its `game.txt`.

use worldgraph::source::{Problem, Source};

const SCHEMA: &str = "list thing trade\n";
const FRAMES: &str = "";
const GAME_FILE: &str = "packs/t/game.txt";
/// Five kinds of thing on lines 1 to 5 of the game file; the lines under test follow.
const THINGS: &str = "thing Wood = wood\nthing Plank = plank\nthing Saw = saw\nthing Flour = flour\nthing Loaf = bread\n";
const FIRST_FREE_LINE: u32 = 6;
const BASE: &str = "thing\n  reality: sim\n\nperson\n  is: thing\n\nactivity\n  is: thing\n\nbake\n  is: activity\n\nwood\n  is: thing\n\nplank\n  is: thing\n\nsaw\n  is: thing\n\nflour\n  is: thing\n\nbread\n  is: thing\n";

/// The problems of the game file `THINGS` + `lines`, with the extra concepts `extra`.
fn problems(lines: &str, extra: &str) -> Vec<Problem> {
    let concepts = format!("{BASE}{extra}");
    let game = format!("{THINGS}{lines}");
    let files = [("schema.txt", SCHEMA), ("packs/t/frames.txt", FRAMES), ("packs/t/concepts/a.txt", concepts.as_str()), (GAME_FILE, game.as_str())];
    match Source::read(&files, None) {
        Ok(_) => vec![],
        Err(all) => all.into_iter().filter(|p| p.file == GAME_FILE).collect(),
    }
}

/// The problems of one recipe line for the activity `bake`, which stands on `FIRST_FREE_LINE`.
fn recipe(value: &str) -> Vec<Problem> {
    problems(&format!("recipe bake = {value}\n"), "")
}

#[test]
fn good_recipes_of_the_core_shape_are_read() {
    for value in [
        "flour*1,wood*1>loaf*3;minutes=45;oven",
        "wood*2>plank*3;tool=saw;minutes=60;wear=2",
        "flour*1>loaf*2",
        "flour*1>loaf*2;wear=255;minutes=65535",
        "wood*65535>plank*65535",
    ] {
        assert_eq!(recipe(value), vec![], "{value}");
    }
}

#[test]
fn a_recipe_with_no_item_in_is_refused_and_so_is_every_stray_comma() {
    // The decision of W03 and S01: at least one item goes in (FORMAT.md said "may be none").
    for (value, key) in [
        (">loaf*1", "takes something"),
        ("flour*1>", "makes something"),
        (">", "takes something"),
        ("wood*1,,wood*1>plank*1", "empty place"),
        (",wood*1>plank*1", "empty place"),
        ("wood*1,>plank*1", "empty place"),
        ("wood*1>plank*1,", "empty place"),
        ("wood*1>,plank*1", "empty place"),
    ] {
        let found = recipe(value);
        assert_eq!(found.len(), 1, "{value}: {found:?}");
        assert_eq!((found[0].line, found[0].file.as_str()), (FIRST_FREE_LINE, GAME_FILE), "{value}");
        assert!(found[0].text.contains(key), "{value}: {}", found[0].text);
    }
}

#[test]
fn the_other_mistakes_of_a_recipe_are_named() {
    for (value, key) in [
        ("wood*1,wood*1>plank*1", "taken twice"),
        ("wood*1>plank*1;oven;oven", "written twice"),
        ("wood*1>plank*1;minutes=1;minutes=2", "written twice"),
        ("wood*0>plank*1", "from 1"),
        ("wood*65536>plank*1", "from 1"),
        ("wood*+1>plank*1", "from 1"),
        ("wood*1>plank*0", "from 1"),
        ("wood*1>plank*1;minutes=65536", "minutes"),
        ("wood*1>plank*1;minutes=-1", "minutes"),
        ("wood*1>plank*1;wear=256", "wear"),
        ("wood*1>plank*1;wear=+1", "wear"),
        ("wood*1>plank*1;tool=wood", "both the tool and an item"),
        ("wood*1>plank*1;tool=hammer", "item kind"),
        ("wood*1>plank*1>flour*1", "one `>`"),
        ("wood>plank*1", "no item of a recipe"),
        ("wood*1>plank*1;oven=1", "no option"),
        ("wood*1>plank*1;", "no option"),
        ("wood*1", "a recipe is written"),
    ] {
        let found = recipe(value);
        assert_eq!(found.len(), 1, "{value}: {found:?}");
        assert_eq!(found[0].line, FIRST_FREE_LINE, "{value}");
        assert!(found[0].text.contains(key), "{value}: {}", found[0].text);
    }
}

#[test]
fn a_side_of_a_recipe_holds_255_items_and_not_256() {
    // A list is saved with its length in one byte. The outputs may repeat a kind, so they can be counted.
    let side = |n: usize| vec!["plank*1"; n].join(",");
    assert_eq!(recipe(&format!("wood*1>{}", side(255))), vec![]);
    let found = recipe(&format!("wood*1>{}", side(256)));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].text.contains("at most 255 items"), "{}", found[0].text);
    assert_eq!(found[0].line, FIRST_FREE_LINE);
}

/// The concepts and the lines of `n` activities `act_0` ... `act_{n-1}`, each with a recipe.
fn many_recipes(n: usize) -> Vec<Problem> {
    let extra: String = (0..n).map(|i| format!("\nact_{i}\n  is: activity\n")).collect();
    let lines: String = (0..n).map(|i| format!("recipe act_{i} = wood*1>plank*1\n")).collect();
    problems(&lines, &extra)
}

#[test]
fn a_game_has_256_recipes_and_not_257() {
    let limit = |all: Vec<Problem>| all.into_iter().filter(|p| p.text.contains("at most 256 recipes")).collect::<Vec<_>>();
    assert_eq!(limit(many_recipes(256)), vec![]);
    let found = limit(many_recipes(257));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].line, FIRST_FREE_LINE + 256, "the problem stands at the 257th recipe line");
}

#[test]
fn a_game_has_256_trades_and_not_257() {
    let lines = |n: usize| (0..n).map(|i| format!("trade t{i} = person\n")).collect::<String>();
    let limit = |all: Vec<Problem>| all.into_iter().filter(|p| p.text.contains("at most 256 trades")).collect::<Vec<_>>();
    assert_eq!(limit(problems(&lines(256), "")), vec![]);
    let found = limit(problems(&lines(257), ""));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].line, FIRST_FREE_LINE + 256);
}

#[test]
#[should_panic(expected = "0 `trade` lines")]
fn tables_are_not_made_of_a_world_without_trades() {
    let _ = worldgraph::tables::generate(&Source::default());
}

#[test]
fn the_shipped_tables_name_a_trade_a_home_and_the_four_core_recipes() {
    assert!(!worldgraph::TRADES.is_empty() && !worldgraph::HOME_TRADES.is_empty());
    assert!(worldgraph::RECIPES.len() >= 4 && worldgraph::RECIPES.len() <= 256);
    assert!(worldgraph::RECIPES.iter().all(|r| !r.inputs.is_empty() && !r.outputs.is_empty()), "every shipped recipe takes and makes something");
}
