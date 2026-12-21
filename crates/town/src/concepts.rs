//! Authoritative bidirectional mapping between `world` types and MCL / English concepts.
//!
//! Replaces scattered per-module tables in `town` with one zero-allocation bridge backed by
//! compile-time indices into `lingua::mcl::legend::CONCEPTS`.

use lingua::concepts::Concept as EngConcept;
use lingua::mcl;
use world::items::Item;
use world::things::Kind as ThingKind;
use world::{Kin, Liking, PlaceKind};

/// Exact MCL legend concept for each of the 22 physical `world::things::Kind`s.
pub fn mcl_of_thing(k: ThingKind) -> mcl::Concept {
    mcl::Concept(match k {
        ThingKind::Loaf => 87,     // Bread
        ThingKind::Stew => 88,     // Meal
        ThingKind::Flour => 91,    // Flour
        ThingKind::Seed => 92,     // Seed
        ThingKind::Wood => 93,     // Wood
        ThingKind::Plank => 94,    // Plank
        ThingKind::Axe => 95,      // Axe
        ThingKind::Saw => 96,      // Saw
        ThingKind::Hammer => 97,   // Hammer
        ThingKind::Spade => 98,    // Spade
        ThingKind::Notebook => 109,// Notebook
        ThingKind::Key => 112,     // Key
        ThingKind::Lamp => 113,    // Lamp
        ThingKind::Table => 115,   // Table
        ThingKind::Shelf => 116,   // Shelf
        ThingKind::Counter => 117, // Counter
        ThingKind::Barrel => 118,  // Barrel
        ThingKind::Chest => 119,   // Chest
        ThingKind::Basket => 120,  // Basket
        ThingKind::Bowl => 121,    // Bowl
        ThingKind::Cup => 122,     // Cup
        ThingKind::Grain => 158,   // Grain
    })
}

/// English concept for a `world::things::Kind`.
pub fn eng_of_thing(k: ThingKind) -> EngConcept {
    match k {
        ThingKind::Table => EngConcept::Table,
        ThingKind::Shelf => EngConcept::Shelf,
        ThingKind::Counter => EngConcept::Counter,
        ThingKind::Barrel => EngConcept::Barrel,
        ThingKind::Chest => EngConcept::Chest,
        ThingKind::Basket => EngConcept::Basket,
        ThingKind::Bowl => EngConcept::Bowl,
        ThingKind::Cup => EngConcept::Cup,
        ThingKind::Loaf => EngConcept::Bread,
        ThingKind::Stew => EngConcept::Meal,
        ThingKind::Grain => EngConcept::Grain,
        ThingKind::Flour => EngConcept::Flour,
        ThingKind::Seed => EngConcept::Seed,
        ThingKind::Wood => EngConcept::Wood,
        ThingKind::Plank => EngConcept::Plank,
        ThingKind::Axe => EngConcept::Axe,
        ThingKind::Saw => EngConcept::Saw,
        ThingKind::Hammer => EngConcept::Hammer,
        ThingKind::Spade => EngConcept::Spade,
        ThingKind::Notebook => EngConcept::Notebook,
        ThingKind::Key => EngConcept::Key,
        ThingKind::Lamp => EngConcept::Lamp,
    }
}

/// All `world::things::Kind`s that match an MCL concept directly (including `Wheat`, `Food`, `Tool`).
pub fn things_of_mcl(c: mcl::Concept) -> &'static [ThingKind] {
    match c.0 {
        87 => &[ThingKind::Loaf],     // Bread
        88 => &[ThingKind::Stew],     // Meal
        89 => &[ThingKind::Loaf, ThingKind::Stew, ThingKind::Grain, ThingKind::Flour], // Food
        90 => &[ThingKind::Grain], // Wheat, the crop before milling
        91 => &[ThingKind::Flour],    // Flour
        92 => &[ThingKind::Seed],     // Seed
        93 => &[ThingKind::Wood],     // Wood
        94 => &[ThingKind::Plank],    // Plank
        95 => &[ThingKind::Axe],      // Axe
        96 => &[ThingKind::Saw],      // Saw
        97 => &[ThingKind::Hammer],   // Hammer
        98 => &[ThingKind::Spade],    // Spade
        99 => &[ThingKind::Axe, ThingKind::Saw, ThingKind::Hammer, ThingKind::Spade], // Tool
        109 => &[ThingKind::Notebook],// Notebook
        112 => &[ThingKind::Key],     // Key
        113 => &[ThingKind::Lamp],    // Lamp
        115 => &[ThingKind::Table],   // Table
        116 => &[ThingKind::Shelf],   // Shelf
        117 => &[ThingKind::Counter], // Counter
        118 => &[ThingKind::Barrel],  // Barrel
        119 => &[ThingKind::Chest],   // Chest
        120 => &[ThingKind::Basket],  // Basket
        121 => &[ThingKind::Bowl],    // Bowl
        122 => &[ThingKind::Cup],     // Cup
        158 => &[ThingKind::Grain],   // Grain
        _ => &[],
    }
}

/// Exact MCL legend concept for each of the 12 `world::Item`s (`Knife..Herbs`).
pub fn mcl_of_item(item: Item) -> mcl::Concept {
    mcl::Concept(match item {
        Item::Bread => 87,    // Bread
        Item::Knife => 100,   // Knife
        Item::Spear => 101,   // Spear
        Item::Bow => 102,     // Bow
        Item::Jerkin => 103,  // Jerkin
        Item::Coat => 104,    // Coat
        Item::Draught => 105, // Draught
        Item::Tonic => 106,   // Tonic
        Item::Meat => 107,    // Meat
        Item::Hide => 108,    // Hide
        Item::Wood => 93,     // Wood
        Item::Herbs => 357,   // Herb
    })
}

/// The `world::Item` matching an MCL legend concept, if any.
pub fn item_of_mcl(c: mcl::Concept) -> Option<Item> {
    Some(match c.0 {
        87 => Item::Bread,
        100 => Item::Knife,
        101 => Item::Spear,
        102 => Item::Bow,
        103 => Item::Jerkin,
        104 => Item::Coat,
        105 => Item::Draught,
        106 => Item::Tonic,
        107 => Item::Meat,
        108 => Item::Hide,
        93 => Item::Wood,
        357 => Item::Herbs,
        _ => return None,
    })
}

/// Exact MCL legend concept for each of the 8 `world::PlaceKind`s.
pub fn mcl_of_place_kind(pk: PlaceKind) -> mcl::Concept {
    mcl::Concept(match pk {
        PlaceKind::Home => 159,     // Home
        PlaceKind::Farm => 160,     // Farm
        PlaceKind::Workshop => 161, // Workshop
        PlaceKind::Store => 162,    // Shop
        PlaceKind::Tavern => 163,   // Inn
        PlaceKind::Shrine => 164,   // Shrine
        PlaceKind::Square => 165,   // Square
        PlaceKind::Well => 166,     // Well
    })
}

/// The English word concept of each of the 8 `world::PlaceKind`s.
pub fn eng_of_place_kind(pk: PlaceKind) -> EngConcept {
    match pk {
        PlaceKind::Home => EngConcept::Home,
        PlaceKind::Farm => EngConcept::Farm,
        PlaceKind::Workshop => EngConcept::Workshop,
        PlaceKind::Store => EngConcept::Shop,
        PlaceKind::Tavern => EngConcept::Inn,
        PlaceKind::Shrine => EngConcept::Shrine,
        PlaceKind::Square => EngConcept::Square,
        PlaceKind::Well => EngConcept::Well,
    }
}

/// All `world::PlaceKind`s matching an MCL place concept (including `Field`, `Mill`, `Market`, `Forge`).
pub fn place_kinds_of_mcl(c: mcl::Concept) -> &'static [PlaceKind] {
    match c.0 {
        159 => &[PlaceKind::Home],                       // Home
        160 | 171 => &[PlaceKind::Farm],                 // Farm | Field
        161 | 293 | 317 => &[PlaceKind::Workshop],       // Workshop | Mill | Forge
        162 => &[PlaceKind::Store],                      // Shop
        163 => &[PlaceKind::Tavern],                     // Inn
        164 => &[PlaceKind::Shrine],                     // Shrine
        165 => &[PlaceKind::Square],                     // Square
        166 => &[PlaceKind::Well],                       // Well
        294 => &[PlaceKind::Square, PlaceKind::Store],   // Market
        _ => &[],
    }
}

/// The legend concept of a graph entry that a trade targets, if the legend has a trade line for it: the
/// `legend` name the entry has in `game.txt` that is of the legend's class of trades (`legend Host = innkeeper`
/// for the trade `host = innkeeper`). `None` when the legend has none, as for a trade a pack adds with no legend
/// line; such a trade has no MCL concept here and is never read as another trade.
pub(crate) fn legend_of_entry(g: &worldgraph::Graph, entry: &str) -> Option<mcl::Concept> {
    let n = g.look(entry)?;
    g.names_of("legend", n).find_map(|name| mcl::legend::concept(name).filter(|c| mcl::legend::get(*c).is_some_and(|e| e.class == mcl::legend::Class::Trade)))
}

/// The MCL trade concept of each world trade and the trades that share it, in the order of the first trade
/// of each. It is read from the files, trade (`trade host = innkeeper`) to graph entry to legend concept
/// (`legend Host = innkeeper`), so a pack's new trade needs no line of Rust when the legend has its concept.
/// The core's seventeen map to the concepts 70 to 86 they always had; a concept may name more than one trade.
fn trade_concepts() -> &'static [(mcl::Concept, &'static [&'static str])] {
    static TABLE: std::sync::OnceLock<Vec<(mcl::Concept, &'static [&'static str])>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let g = worldgraph::graph();
        let mut rows: Vec<(mcl::Concept, Vec<&'static str>)> = Vec::new();
        for (&trade, &entry) in worldgraph::TRADES.iter().zip(worldgraph::TRADE_CONCEPTS.iter()) {
            let Some(c) = legend_of_entry(g, entry) else { continue };
            match rows.iter_mut().find(|row| row.0 == c) {
                Some(row) => row.1.push(trade),
                None => rows.push((c, vec![trade])),
            }
        }
        rows.into_iter().map(|(c, words)| (c, &*Box::leak(words.into_boxed_slice()))).collect()
    })
}

/// Canonical MCL trade concept for a lowercase world trade string; `None` for a string that is no trade of the
/// game, and for a trade the legend has no concept for.
pub fn mcl_of_trade(trade: &str) -> Option<mcl::Concept> {
    trade_concepts().iter().find(|(_, words)| words.contains(&trade)).map(|(concept, _)| *concept)
}

/// English wording concept for a lowercase world trade string.
pub fn eng_of_trade(trade: &str) -> Option<EngConcept> {
    lingua::concepts::from_mcl(mcl_of_trade(trade)?)
}

/// Lowercase world trade strings matching an MCL trade concept.
pub fn trades_of_mcl(c: mcl::Concept) -> &'static [&'static str] {
    trade_concepts().iter().find(|(concept, _)| *concept == c).map_or(&[], |(_, words)| *words)
}

/// MCL legend concept for `world::Kin`.
pub fn mcl_of_kin(k: Kin) -> mcl::Concept {
    mcl::Concept(match k {
        Kin::Child => 65,    // Child
        Kin::Spouse => 319,  // Spouse
        Kin::Parent => 320,  // Parent
        Kin::Sibling => 321, // Sibling
    })
}

/// MCL legend concept for `world::Liking`.
pub fn mcl_of_liking(l: Liking) -> mcl::Concept {
    mcl::Concept(match l {
        Liking::Bread => 87,  // Bread
        Liking::Wheat => 90,  // Wheat
        Liking::Salt => 131,  // Salt
        Liking::Milk => 132,  // Milk
        Liking::Fish => 134,  // Fish
        Liking::Rain => 237,  // Rain
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingua::mcl::{dict, edit::Val, Ent, Node};
    use world::social::beast;
    use world::Activity;

    const ALL_THINGS: [(ThingKind, &str, EngConcept); 22] = [
        (ThingKind::Table, "Table", EngConcept::Table),
        (ThingKind::Shelf, "Shelf", EngConcept::Shelf),
        (ThingKind::Counter, "Counter", EngConcept::Counter),
        (ThingKind::Barrel, "Barrel", EngConcept::Barrel),
        (ThingKind::Chest, "Chest", EngConcept::Chest),
        (ThingKind::Basket, "Basket", EngConcept::Basket),
        (ThingKind::Bowl, "Bowl", EngConcept::Bowl),
        (ThingKind::Cup, "Cup", EngConcept::Cup),
        (ThingKind::Loaf, "Bread", EngConcept::Bread),
        (ThingKind::Stew, "Meal", EngConcept::Meal),
        (ThingKind::Grain, "Grain", EngConcept::Grain),
        (ThingKind::Flour, "Flour", EngConcept::Flour),
        (ThingKind::Seed, "Seed", EngConcept::Seed),
        (ThingKind::Wood, "Wood", EngConcept::Wood),
        (ThingKind::Plank, "Plank", EngConcept::Plank),
        (ThingKind::Axe, "Axe", EngConcept::Axe),
        (ThingKind::Saw, "Saw", EngConcept::Saw),
        (ThingKind::Hammer, "Hammer", EngConcept::Hammer),
        (ThingKind::Spade, "Spade", EngConcept::Spade),
        (ThingKind::Notebook, "Notebook", EngConcept::Notebook),
        (ThingKind::Key, "Key", EngConcept::Key),
        (ThingKind::Lamp, "Lamp", EngConcept::Lamp),
    ];

    fn cn(name: &str) -> mcl::Concept {
        mcl::legend::concept(name).unwrap_or_else(|| panic!("missing legend concept {name}"))
    }

    #[test]
    fn every_thing_kind_maps_to_valid_legend_and_roundtrips() {
        for (k, legend_name, expected_eng) in ALL_THINGS {
            let c = mcl_of_thing(k);
            assert_eq!(mcl::legend::name_of(c), legend_name, "{k:?}");
            assert_eq!(cn(legend_name), c, "{k:?}");
            assert_eq!(eng_of_thing(k), expected_eng, "{k:?}");
            assert_eq!(expected_eng.mcl(), c, "{k:?}");
            assert_eq!(things_of_mcl(c), &[k], "{k:?}");
        }
        assert_eq!(things_of_mcl(cn("Wheat")), &[ThingKind::Grain]);
        assert_eq!(
            things_of_mcl(cn("Food")),
            &[ThingKind::Loaf, ThingKind::Stew, ThingKind::Grain, ThingKind::Flour]
        );
        assert_eq!(
            things_of_mcl(cn("Tool")),
            &[ThingKind::Axe, ThingKind::Saw, ThingKind::Hammer, ThingKind::Spade]
        );
        assert!(things_of_mcl(cn("Be")).is_empty());
    }

    #[test]
    fn every_item_maps_to_valid_legend_and_roundtrips() {
        let expected = [
            (Item::Knife, "Knife"),
            (Item::Spear, "Spear"),
            (Item::Bow, "Bow"),
            (Item::Jerkin, "Jerkin"),
            (Item::Coat, "Coat"),
            (Item::Draught, "Draught"),
            (Item::Tonic, "Tonic"),
            (Item::Bread, "Bread"),
            (Item::Meat, "Meat"),
            (Item::Hide, "Hide"),
            (Item::Wood, "Wood"),
            (Item::Herbs, "Herb"),
        ];
        assert_eq!(expected.len(), Item::ALL.len());
        for ((item, legend_name), all_item) in expected.into_iter().zip(Item::ALL) {
            assert_eq!(item, all_item);
            let c = mcl_of_item(item);
            assert_eq!(mcl::legend::name_of(c), legend_name, "{item:?}");
            assert_eq!(cn(legend_name), c, "{item:?}");
            assert_eq!(item_of_mcl(c), Some(item), "{item:?}");
        }
        assert_eq!(item_of_mcl(cn("Be")), None);
        assert_eq!(item_of_mcl(cn("Table")), None);
    }

    #[test]
    fn every_place_kind_maps_to_valid_legend_and_roundtrips() {
        let places = [
            (PlaceKind::Home, "Home"),
            (PlaceKind::Farm, "Farm"),
            (PlaceKind::Workshop, "Workshop"),
            (PlaceKind::Store, "Shop"),
            (PlaceKind::Tavern, "Inn"),
            (PlaceKind::Shrine, "Shrine"),
            (PlaceKind::Square, "Square"),
            (PlaceKind::Well, "Well"),
        ];
        for (pk, legend_name) in places {
            let c = mcl_of_place_kind(pk);
            assert_eq!(mcl::legend::name_of(c), legend_name, "{pk:?}");
            assert_eq!(cn(legend_name), c, "{pk:?}");
            assert_eq!(place_kinds_of_mcl(c), &[pk], "{pk:?}");
        }
        assert_eq!(place_kinds_of_mcl(cn("Field")), &[PlaceKind::Farm]);
        assert_eq!(place_kinds_of_mcl(cn("Forge")), &[PlaceKind::Workshop]);
        assert_eq!(place_kinds_of_mcl(cn("Mill")), &[PlaceKind::Workshop]);
        assert_eq!(place_kinds_of_mcl(cn("Market")), &[PlaceKind::Square, PlaceKind::Store]);
        assert!(place_kinds_of_mcl(cn("Be")).is_empty());
    }

    #[test]
    fn all_sixteen_world_trades_and_baker_roundtrip() {
        for &trade in world::social::TRADES.iter() {
            let c = mcl_of_trade(trade).unwrap_or_else(|| panic!("missing mcl_of_trade for {trade}"));
            let name = mcl::legend::name_of(c);
            assert_ne!(name, "?", "{trade}");
            assert_eq!(cn(name), c, "{trade}");
            assert_eq!(mcl::legend::entry(c).class, mcl::legend::Class::Trade, "{trade}");
            assert_eq!(trades_of_mcl(c), &[trade], "{trade}");
            let eng = eng_of_trade(trade).unwrap_or_else(|| panic!("missing eng_of_trade for {trade}"));
            assert_eq!(eng.mcl(), c, "{trade}");
        }
        assert_eq!(mcl_of_trade("unknown"), None);
        assert_eq!(eng_of_trade("unknown"), None);
        assert!(trades_of_mcl(cn("Be")).is_empty());
    }

    #[test]
    fn kin_and_liking_map_to_expected_legend_names() {
        let kins = [
            (Kin::Spouse, "Spouse"),
            (Kin::Child, "Child"),
            (Kin::Parent, "Parent"),
            (Kin::Sibling, "Sibling"),
        ];
        for (k, legend_name) in kins {
            let c = mcl_of_kin(k);
            assert_eq!(mcl::legend::name_of(c), legend_name, "{k:?}");
            assert_eq!(cn(legend_name), c, "{k:?}");
        }
        let likings = [
            (Liking::Bread, "Bread"),
            (Liking::Fish, "Fish"),
            (Liking::Milk, "Milk"),
            (Liking::Salt, "Salt"),
            (Liking::Wheat, "Wheat"),
            (Liking::Rain, "Rain"),
        ];
        for (l, legend_name) in likings {
            let c = mcl_of_liking(l);
            assert_eq!(mcl::legend::name_of(c), legend_name, "{l:?}");
            assert_eq!(cn(legend_name), c, "{l:?}");
        }
    }

    /// Where a kind sits in a list of all of them; a new kind stops this compiling until it has a place.
    fn kind_slot(k: ThingKind) -> usize {
        match k {
            ThingKind::Table => 0,
            ThingKind::Shelf => 1,
            ThingKind::Counter => 2,
            ThingKind::Barrel => 3,
            ThingKind::Chest => 4,
            ThingKind::Basket => 5,
            ThingKind::Bowl => 6,
            ThingKind::Cup => 7,
            ThingKind::Loaf => 8,
            ThingKind::Stew => 9,
            ThingKind::Grain => 10,
            ThingKind::Flour => 11,
            ThingKind::Seed => 12,
            ThingKind::Wood => 13,
            ThingKind::Plank => 14,
            ThingKind::Axe => 15,
            ThingKind::Saw => 16,
            ThingKind::Hammer => 17,
            ThingKind::Spade => 18,
            ThingKind::Notebook => 19,
            ThingKind::Key => 20,
            ThingKind::Lamp => 21,
        }
    }

    /// Where a place kind sits in a list of all of them; a new kind stops this compiling until it has a place.
    fn place_slot(pk: PlaceKind) -> usize {
        match pk {
            PlaceKind::Home => 0,
            PlaceKind::Farm => 1,
            PlaceKind::Workshop => 2,
            PlaceKind::Store => 3,
            PlaceKind::Tavern => 4,
            PlaceKind::Shrine => 5,
            PlaceKind::Square => 6,
            PlaceKind::Well => 7,
        }
    }

    /// Where an activity sits in a list of all of them; a new one stops this compiling until it has a verb.
    fn activity_slot(a: &Activity) -> usize {
        match a {
            Activity::Sleep => 0,
            Activity::Home => 1,
            Activity::Work => 2,
            Activity::Meal => 3,
            Activity::Social => 4,
            Activity::Errand => 5,
            Activity::Worship => 6,
        }
    }

    /// The verbs a slot is told with: the one who does it is at its place, or away from it (`answers/own.rs` `doing`).
    fn verbs_of_activity(a: &Activity) -> [EngConcept; 2] {
        let at = match a {
            Activity::Sleep => EngConcept::Sleep,
            Activity::Meal => EngConcept::Eat,
            Activity::Work => EngConcept::WorkV,
            Activity::Home | Activity::Social | Activity::Worship | Activity::Errand => EngConcept::Stay,
        };
        [at, EngConcept::Go]
    }

    /// A world name as its legend name: "boar" is "Boar".
    fn titled(word: &str) -> String {
        let mut cs = word.chars();
        cs.next().map(|f| f.to_uppercase().chain(cs).collect()).unwrap_or_default()
    }

    /// A concept has a legend row, an English word, and sits under `Thing`, `Person` or `Place`.
    fn check_in_the_ontology(what: &str, c: mcl::Concept) {
        let name = mcl::legend::name_of(c);
        assert_ne!(name, "?", "{what}: no legend concept");
        assert!(lingua::concepts::from_mcl(c).is_some(), "{what} ({name}): no English word");
        let top = [cn("Thing"), cn("Person"), cn("Place")];
        assert!(top.iter().any(|t| dict::is_a(c, *t)), "{what} ({name}) does not reach Thing, Person or Place");
    }

    #[test]
    fn every_kind_of_the_world_has_a_word_and_a_place_in_the_ontology() {
        let mut seen = [false; 22];
        for (k, _, _) in ALL_THINGS {
            seen[kind_slot(k)] = true;
            check_in_the_ontology(&format!("{k:?}"), mcl_of_thing(k));
        }
        assert!(seen.iter().all(|s| *s));

        for item in Item::ALL {
            check_in_the_ontology(&format!("{item:?}"), mcl_of_item(item));
        }

        let mut seen_places = [false; 8];
        for pk in [PlaceKind::Home, PlaceKind::Farm, PlaceKind::Workshop, PlaceKind::Store,
            PlaceKind::Tavern, PlaceKind::Shrine, PlaceKind::Square, PlaceKind::Well] {
            seen_places[place_slot(pk)] = true;
            check_in_the_ontology(&format!("{pk:?}"), mcl_of_place_kind(pk));
        }
        assert!(seen_places.iter().all(|s| *s));

        // Every trade word `mcl_of_trade` knows: the trade concepts are 70 to 86.
        let mut trades = 0;
        for id in 70..=86u16 {
            let c = mcl::Concept(id);
            for &trade in trades_of_mcl(c) {
                assert_eq!(mcl_of_trade(trade), Some(c), "{trade}");
                check_in_the_ontology(trade, c);
                trades += 1;
            }
        }
        // the core's seventeen are all mapped, and an add-on's trade only when its legend line says it is one
        assert!(trades >= 17);
        for &t in &worldgraph::TRADES[..17] {
            assert!(mcl_of_trade(t).is_some(), "{t}");
        }

        // Every beast code of the world. Each beast must also sit under `Animal`, which is new.
        for code in [beast::BOAR, beast::SQUIRREL] {
            let word = titled(beast::word(code));
            let c = cn(&word);
            check_in_the_ontology(&word, c);
            assert!(dict::related(c, dict::Rel::KindOf).contains(&cn("Animal")), "{word} is not a kind of Animal");
        }

        // Every activity: each verb its slot is told with has an English word and sits under a verb root.
        let activities = [Activity::Sleep, Activity::Home, Activity::Work, Activity::Meal, Activity::Social, Activity::Errand, Activity::Worship];
        let mut seen_acts = [false; 7];
        for a in &activities {
            seen_acts[activity_slot(a)] = true;
            for verb in verbs_of_activity(a) {
                let c = verb.mcl();
                assert_ne!(mcl::legend::name_of(c), "?", "{a:?}: no legend concept for {verb:?}");
                assert!(lingua::concepts::from_mcl(c).is_some(), "{a:?}: no English word for {verb:?}");
                let roots = [cn("Do"), cn("Be"), cn("Come")];
                assert!(roots.iter().any(|r| dict::is_a(c, *r)), "{a:?}: {verb:?} is not a verb root");
            }
        }
        assert!(seen_acts.iter().all(|s| *s));
    }

    /// The world's beast codes name the same beast in the language (`lingua::mcl::edit::beast`, the codes table).
    /// The other two tables (`overmind` spell.rs, `app-game` reads.rs) are checked in their own crates.
    #[test]
    fn the_world_and_the_language_count_the_beasts_alike() {
        for code in [beast::BOAR, beast::SQUIRREL] {
            let world_word = titled(beast::word(code));
            let said = match lingua::mcl::edit::beast(code) {
                Val::Node(Node::En(Ent::Desc { concept, .. })) => mcl::legend::name_of(concept),
                other => panic!("{other:?}"),
            };
            assert_eq!(said, world_word, "beast code {code}");
        }
    }

    /// W42: the town's concept of a trade and the codec's name of its code are one: the trade at each named code
    /// maps to the legend concept the table names. A word that is only an alias of a trade needs no code.
    #[test]
    fn the_trade_concepts_agree_with_the_named_trade_codes() {
        for (i, name) in lingua::mcl::gist::Who::trade_names().iter().enumerate() {
            let trade = worldgraph::TRADES[i];
            assert_eq!(mcl_of_trade(trade), mcl::legend::concept(name), "trade {trade} (code {i})");
        }
    }
}
