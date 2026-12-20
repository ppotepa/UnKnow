//! What the code numbers when packs join (card W04). The build gives each trade and each recipe a
//! code by file order: the core first, then the other packs by path. So the core's codes (trades 0 to
//! 16, recipes 0 to 3) never move, but a pack that sorts before another moves the other's codes.
//! The test fixes that as it is, and shows that `DATA_ID`, the digest the tables end with, tells the
//! three sets apart, which the codes alone do not.

use worldgraph::source::Source;
use worldgraph::FILES;

/// The files of the core alone: the world's own files and `packs/core/`, whatever other packs the build holds
/// (the same choice as `load(Some(&["core"]))` in `packs.rs`).
fn core_files() -> Vec<(&'static str, &'static str)> {
    FILES.iter().copied().filter(|f| !f.0.starts_with("packs/") || f.0.starts_with("packs/core/")).collect()
}

const CONCEPTS: &str = "{n}_role\n  is: craft_role\n\n{n}_act\n  is: craft_act\n  frame: make\n    agent: baker\n    material: flour\n    place: bakery\n    result: bread\n";
const WORDS: &str = "n {n} role = {n}_role\nv {n} act = {n}_act\n";
const GAME: &str = "trade {n}_role = {n}_role\nrecipe {n}_act = flour*1>loaf*2;minutes=30\n";

/// The files of the world with the packs `names` added, each with one trade and one recipe of its own.
fn tables_with(names: &[&str]) -> String {
    let texts: Vec<[String; 3]> = names.iter().map(|n| [CONCEPTS, WORDS, GAME].map(|t| t.replace("{n}", n))).collect();
    let paths: Vec<[String; 3]> = names
        .iter()
        .map(|n| [format!("packs/{n}/concepts/a.txt"), format!("packs/{n}/en/words.txt"), format!("packs/{n}/game.txt")])
        .collect();
    let mut files: Vec<(&str, &str)> = core_files();
    for (p, t) in paths.iter().zip(&texts) {
        for k in 0..3 {
            files.push((p[k].as_str(), t[k].as_str()));
        }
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

/// The activities of the recipe rows, in order.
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
fn joining_a_pack_never_moves_the_core_but_may_move_another_pack() {
    let core = tables_with(&[]);
    let zeta = tables_with(&["zeta"]);
    let both = tables_with(&["alpha", "zeta"]);

    // the core keeps trades 0 to 16 and recipes 0 to 3 in every set
    for set in [&zeta, &both] {
        assert_eq!(names_of(set, "TRADES:")[..17], names_of(&core, "TRADES:")[..]);
        assert_eq!(activities(set)[..4], activities(&core)[..]);
    }
    assert_eq!(names_of(&core, "TRADES:").len(), 17);

    // zeta is trade 17 and recipe 4 when it is alone, and trade 18 and recipe 5 after alpha:
    // the order of the packs is by path, so a pack added later but sorting first moves the other
    let trades = names_of(&zeta, "TRADES:");
    assert_eq!((trades[17].as_str(), activities(&zeta)[4].as_str()), ("zeta_role", "zeta_act"));
    let trades = names_of(&both, "TRADES:");
    assert_eq!((trades[17].as_str(), trades[18].as_str()), ("alpha_role", "zeta_role"));
    // the trade's concept goes with it: the same positions in TRADE_CONCEPTS (W01a: a profession from a pack alone)
    let concepts = names_of(&both, "TRADE_CONCEPTS:");
    assert_eq!(concepts[..17], names_of(&core, "TRADE_CONCEPTS:")[..]);
    assert_eq!((concepts[17].as_str(), concepts[18].as_str()), ("alpha_role", "zeta_role"));
    assert_eq!((activities(&both)[4].as_str(), activities(&both)[5].as_str()), ("alpha_act", "zeta_act"));

    // the digest tells the three sets apart, and is the same when the tables are made again
    assert_ne!(data_id(&core), data_id(&zeta));
    assert_ne!(data_id(&zeta), data_id(&both));
    assert_eq!(data_id(&both), data_id(&tables_with(&["alpha", "zeta"])));
}
