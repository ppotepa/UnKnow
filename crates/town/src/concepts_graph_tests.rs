//! The hand tables of `concepts.rs` held to the files of the world (docs/lingua.md, step C2 of CONCEPTS/docs/WIRING.md).
//!
//! `world/packs/core/game.txt` says which entry of the graph each name of the game's code means. Every table here
//! (`mcl_of_thing`, `things_of_mcl`, `mcl_of_item`, `mcl_of_place_kind`, `TRADE_CONCEPTS` by way of `mcl_of_trade`,
//! `trades_of_mcl` and `mcl_of_kin`) must say the same. The test goes through the game's own lists, so a name added to
//! the code without a line in `game.txt` fails, and a list of the files with a name the code has no more fails too.
//! The differences that are meant are listed here and nowhere else; each is asserted, so that one that goes away
//! or a new one shows. Nothing is rewritten yet: the tables are still the code's own.

use lingua::mcl::{legend, Concept};
use world::items::Item;
use world::things::{Kind as ThingKind, Material};
use world::{Activity, Kin, Liking, PlaceKind};
use worldgraph::{graph, Named, NodeId};

use crate::concepts::{mcl_of_item, mcl_of_kin, mcl_of_liking, mcl_of_place_kind, mcl_of_thing, mcl_of_trade, things_of_mcl, trades_of_mcl};

/// The entry a name of a list stands for; a name with no line, or one that is a word of grammar, fails.
fn entry(list: &str, name: &str) -> NodeId {
    match graph().named(list, name) {
        Some(Named::Concept(n)) => n,
        other => panic!("world/packs/core/game.txt: `{list} {name}` is {other:?}, not an entry"),
    }
}

/// The entry of a name of the legend of messages.
fn legend_entry(c: Concept) -> NodeId {
    entry("legend", legend::name_of(c))
}

/// Every kind of thing; a new kind stops this compiling until it has a place here.
const THINGS: [ThingKind; 22] = {
    use ThingKind::*;
    [Table, Shelf, Counter, Barrel, Chest, Basket, Bowl, Cup, Loaf, Stew, Grain, Flour, Seed, Wood, Plank, Axe, Saw, Hammer, Spade, Notebook, Key, Lamp]
};

/// Every kind of place, with the name `game.txt` gives it; a new kind stops this compiling until it is named.
fn place_name(p: PlaceKind) -> &'static str {
    match p {
        PlaceKind::Home => "Home",
        PlaceKind::Farm => "Farm",
        PlaceKind::Workshop => "Workshop",
        PlaceKind::Store => "Store",
        PlaceKind::Tavern => "Tavern",
        PlaceKind::Shrine => "Shrine",
        PlaceKind::Square => "Square",
        PlaceKind::Well => "Well",
    }
}
const PLACES: [PlaceKind; 8] = [PlaceKind::Home, PlaceKind::Farm, PlaceKind::Workshop, PlaceKind::Store, PlaceKind::Tavern, PlaceKind::Shrine, PlaceKind::Square, PlaceKind::Well];

fn kin_name(k: Kin) -> &'static str {
    match k {
        Kin::Spouse => "Spouse",
        Kin::Child => "Child",
        Kin::Parent => "Parent",
        Kin::Sibling => "Sibling",
    }
}
const KINS: [Kin; 4] = [Kin::Spouse, Kin::Child, Kin::Parent, Kin::Sibling];

fn material_name(m: Material) -> &'static str {
    match m {
        Material::Wood => "Wood",
        Material::Iron => "Iron",
        Material::Clay => "Clay",
        Material::Cloth => "Cloth",
        Material::Paper => "Paper",
        Material::Food => "Food",
        Material::Grain => "Grain",
    }
}
const MATERIALS: [Material; 7] = [Material::Wood, Material::Iron, Material::Clay, Material::Cloth, Material::Paper, Material::Food, Material::Grain];

fn activity_name(a: Activity) -> &'static str {
    match a {
        Activity::Sleep => "Sleep",
        Activity::Home => "Home",
        Activity::Work => "Work",
        Activity::Meal => "Meal",
        Activity::Social => "Social",
        Activity::Errand => "Errand",
        Activity::Worship => "Worship",
    }
}
const ACTIVITIES: [Activity; 7] = [Activity::Sleep, Activity::Home, Activity::Work, Activity::Meal, Activity::Social, Activity::Errand, Activity::Worship];

/// A thing whose entry is not the legend's entry of the same name, as meant (the first two differences of step C2):
/// the thing, the legend name the code gives it, and why.
const THING_DIFFERS: [(&str, &str, &str); 2] = [
    ("Grain", "Grain", "a heap of grain is `wheat`; `grain` is its kind"),
    ("Stew", "Meal", "`stew` is an entry of its own; `Meal` is `dish`, its kind"),
];

/// The material of a thing in the code against what the files say it is made of, as meant or as found: the thing, the
/// material of the code, what the files say, and whether it is one of the three differences of the plan.
const MATERIAL_DIFFERS: [(&str, &str, &str, bool); 2] = [
    ("Basket", "Cloth", "reed", true),
    // Not in the plan: the code makes a bowl of clay, the files of wood. Found by this test; the owner settles it.
    ("Bowl", "Clay", "wood", false),
];

#[test]
fn every_name_of_the_legend_has_a_line_and_the_files_have_no_other() {
    let g = graph();
    for e in legend::CONCEPTS.iter() {
        assert!(g.named("legend", e.name).is_some(), "legend {}: no line in game.txt", e.name);
    }
    assert_eq!(g.names_in("legend").count(), legend::CONCEPTS.len(), "game.txt names a legend row that the code has no more, or leaves one out");
}

#[test]
fn each_thing_is_the_entry_of_its_legend_concept_but_for_the_two_meant() {
    let g = graph();
    assert_eq!(g.names_in("thing").count(), THINGS.len());
    for k in THINGS {
        let (thing, c) = (entry("thing", k.graph_name()), mcl_of_thing(k));
        let said = legend::name_of(c);
        let differs = THING_DIFFERS.iter().find(|d| d.0 == k.graph_name());
        match differs {
            None => assert_eq!(thing, legend_entry(c), "{k:?}: the thing is `{}` but the legend's {said} is `{}`", g.node(thing).id, g.node(legend_entry(c)).id),
            Some(&(_, legend_name, why)) => {
                assert_eq!(said, legend_name, "{k:?}");
                let kind = legend_entry(c);
                assert_ne!(thing, kind, "{k:?} is no more different from {said} ({why}); take it out of THING_DIFFERS");
                assert!(g.is_under(thing, kind), "{k:?}: `{}` is not a kind of `{}` ({why})", g.node(thing).id, g.node(kind).id);
            }
        }
    }
}

#[test]
fn the_things_of_a_legend_concept_are_its_own_or_kinds_of_it() {
    let g = graph();
    let mut named = 0;
    for (i, e) in legend::CONCEPTS.iter().enumerate() {
        let c = Concept(i as u16);
        for &k in things_of_mcl(c) {
            named += 1;
            let (thing, kind) = (entry("thing", k.graph_name()), entry("legend", e.name));
            assert!(g.is_under(thing, kind), "things_of_mcl({}) holds {k:?}, whose entry `{}` is not `{}` or a kind of it", e.name, g.node(thing).id, g.node(kind).id);
        }
    }
    // Every kind of thing is somewhere in the table, under the concept of its own name at least.
    assert!(named >= THINGS.len());
    for k in THINGS {
        assert!(things_of_mcl(mcl_of_thing(k)).contains(&k), "{k:?} is not among the things of its own concept");
    }
}

#[test]
fn each_item_is_the_entry_of_its_legend_concept() {
    assert_eq!(graph().names_in("item").count(), Item::ALL.len());
    for item in Item::ALL {
        assert_eq!(entry("item", item.graph_name()), legend_entry(mcl_of_item(item)), "{item:?}");
    }
}

#[test]
fn each_kind_of_place_is_the_entry_of_its_legend_concept() {
    assert_eq!(graph().names_in("place").count(), PLACES.len());
    for p in PLACES {
        assert_eq!(entry("place", place_name(p)), legend_entry(mcl_of_place_kind(p)), "{p:?}");
    }
}

#[test]
fn each_trade_is_the_entry_of_its_legend_concept_and_the_files_have_no_other() {
    // The table is read from the files (`trade` line, then the `legend` line of the same entry), so a pack's
    // trade is mapped when the legend has its line, and this test names the one that has none.
    let g = graph();
    let mut seen = 0;
    for (i, &trade) in world::social::TRADES.iter().enumerate() {
        // The core's seventeen have a legend line of the class of trades; a pack's trade may have none (decision 301),
        // and then it has no MCL concept, but if it has one that is a trade.
        let Some(c) = mcl_of_trade(trade) else {
            assert!(i >= 17, "`trade {trade}` of the core has no `legend` line of the class of trades");
            continue;
        };
        seen += 1;
        assert_eq!(legend::entry(c).class, legend::Class::Trade, "{trade}");
        assert!(trades_of_mcl(c).contains(&trade), "{trade}");
        assert_eq!(entry("trade", trade), legend_entry(c), "{trade}: the trade and the legend's {} are not one entry", legend::name_of(c));
    }
    assert!(seen >= 17);
    assert_eq!(g.names_in("trade").count(), world::social::TRADES.len(), "game.txt has a trade the code has no more");
    for (name, to) in g.names_in("trade") {
        assert!(matches!(to, Named::Concept(n) if g.node(n).dom == "person"), "trade {name}");
    }
}

/// W01c: the seventeen core trades keep the legend numbers 70 to 86, which the saves and the old table had.
#[test]
fn the_core_trades_keep_the_legend_numbers_they_had() {
    for (code, &trade) in world::social::TRADES.iter().enumerate().take(17) {
        assert_eq!(mcl_of_trade(trade), Some(Concept(70 + code as u16)), "{trade}");
        assert_eq!(trades_of_mcl(Concept(70 + code as u16)), &[trade], "{trade}");
    }
    assert_eq!(mcl_of_trade("unknown occupation"), None);
}

/// W01c: an entry with no legend line of a trade has no concept, and is never given another trade's: a `person`
/// is the legend's person, not a trade, and an entry that does not exist is nothing.
#[test]
fn an_entry_without_a_legend_trade_has_no_concept() {
    let g = graph();
    assert_eq!(crate::concepts::legend_of_entry(g, "innkeeper"), Some(Concept(71)));
    assert_eq!(crate::concepts::legend_of_entry(g, "person"), None);
    assert_eq!(crate::concepts::legend_of_entry(g, "no_such_entry"), None);
}

#[test]
fn each_kin_is_in_the_files_and_agrees_with_the_legend_but_the_child() {
    let g = graph();
    assert_eq!(g.names_in("kin").count(), KINS.len());
    for k in KINS {
        let name = kin_name(k);
        let in_kin = g.named("kin", name).unwrap_or_else(|| panic!("game.txt: no `kin {name}`"));
        assert_eq!(legend::name_of(mcl_of_kin(k)), name, "{k:?}");
        let in_legend = g.named("legend", name).unwrap_or_else(|| panic!("game.txt: no `legend {name}`"));
        if k == Kin::Child {
            // meant: the legend's Child is a young person (`child`), the kin of that name is the feature `kin:child`
            assert!(matches!(in_kin, Named::Feature(_)) && matches!(in_legend, Named::Concept(_)), "{k:?}");
        } else {
            assert_eq!(in_kin, in_legend, "{k:?}");
        }
    }
}

#[test]
fn the_likings_the_beasts_the_days_and_the_materials_have_their_lines() {
    let g = graph();
    for l in [Liking::Bread, Liking::Fish, Liking::Milk, Liking::Salt, Liking::Wheat, Liking::Rain] {
        let c = mcl_of_liking(l);
        assert!(g.named("legend", legend::name_of(c)).is_some(), "{l:?}");
    }
    for code in [world::social::beast::BOAR, world::social::beast::SQUIRREL] {
        let word = world::social::beast::word(code);
        let name: String = word.chars().next().map(|f| f.to_uppercase().chain(word.chars().skip(1)).collect()).unwrap_or_default();
        assert_eq!(entry("beast", &name), entry("legend", &name), "beast {name}");
    }
    assert_eq!(g.names_in("doing").count(), ACTIVITIES.len());
    for a in ACTIVITIES {
        assert!(g.named("doing", activity_name(a)).is_some(), "{a:?}");
    }
    assert_eq!(g.names_in("material").count(), MATERIALS.len());
    for m in MATERIALS {
        assert!(g.named("material", material_name(m)).is_some(), "{m:?}");
    }
}

#[test]
fn what_a_thing_is_made_of_in_the_code_is_what_the_files_say_or_a_listed_difference() {
    let g = graph();
    let mut checked = 0;
    for k in THINGS {
        let thing = entry("thing", k.graph_name());
        let Some(made) = g.rels.iter().find(|r| r.a == thing && r.r == "made_of").map(|r| r.b) else { continue };
        checked += 1;
        let code = material_name(k.info().material);
        let wanted = entry("material", code);
        match MATERIAL_DIFFERS.iter().find(|d| d.0 == k.graph_name()) {
            None => assert!(g.is_under(made, wanted), "{k:?} is made of {code} in the code and of `{}` in the files", g.node(made).id),
            Some(&(_, was, files, _)) => {
                assert_eq!(was, code, "{k:?}: the code has changed");
                assert_eq!(g.node(made).name, files, "{k:?}: the files have changed");
                assert!(!g.is_under(made, wanted), "{k:?} agrees now; take it out of MATERIAL_DIFFERS");
            }
        }
    }
    assert!(checked >= 10, "{checked}");
    // The basket's is the one of the plan; the bowl's is the one this test found.
    assert!(MATERIAL_DIFFERS.iter().any(|d| d.0 == "Basket" && d.3));
}
