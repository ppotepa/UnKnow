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

/// English concept for a `world::things::Kind` (for `Say` / legacy callers: `Flour -> Wheat` where
/// `lingua::concepts::Concept` lacks `Flour`).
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
        ThingKind::Flour => EngConcept::Wheat,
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
        90 => &[ThingKind::Grain, ThingKind::Flour], // Wheat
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

/// Exact MCL legend concept for each of the 10 `world::Item`s (`Knife..Hide`).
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

/// Canonical MCL trade concept for a lowercase world trade string.
pub fn mcl_of_trade(trade: &str) -> Option<mcl::Concept> {
    Some(mcl::Concept(match trade {
        "newcomer" => 70,
        "host" => 71,
        "cook" => 72,
        "keeper" => 73,
        "clerk" => 74,
        "warden" => 75,
        "acolyte" => 76,
        "smith" => 77,
        "carpenter" => 78,
        "farmer" => 79,
        "stallkeeper" => 80,
        "weaver" => 81,
        "potter" => 82,
        "tailor" => 83,
        "cooper" => 84,
        "basketmaker" => 85,
        "baker" => 86,
        _ => return None,
    }))
}

/// English concept for a lowercase world trade string.
pub fn eng_of_trade(trade: &str) -> Option<EngConcept> {
    Some(match trade {
        "newcomer" => EngConcept::Newcomer,
        "host" => EngConcept::Host,
        "cook" => EngConcept::Cook,
        "keeper" => EngConcept::Keeper,
        "clerk" => EngConcept::Clerk,
        "warden" => EngConcept::Guard,
        "acolyte" => EngConcept::Acolyte,
        "smith" => EngConcept::Smith,
        "carpenter" => EngConcept::Builder,
        "farmer" => EngConcept::Farmer,
        "stallkeeper" => EngConcept::Trader,
        "weaver" => EngConcept::Weaver,
        "potter" => EngConcept::Potter,
        "tailor" => EngConcept::Tailor,
        "cooper" => EngConcept::Cooper,
        "basketmaker" => EngConcept::Basketmaker,
        "baker" => EngConcept::Baker,
        _ => return None,
    })
}

/// Lowercase world trade strings matching an MCL trade concept.
pub fn trades_of_mcl(c: mcl::Concept) -> &'static [&'static str] {
    match c.0 {
        70 => &["newcomer"],
        71 => &["host"],
        72 => &["cook"],
        73 => &["keeper"],
        74 => &["clerk"],
        75 => &["warden"],
        76 => &["acolyte"],
        77 => &["smith"],
        78 => &["carpenter"],
        79 => &["farmer"],
        80 => &["stallkeeper"],
        81 => &["weaver"],
        82 => &["potter"],
        83 => &["tailor"],
        84 => &["cooper"],
        85 => &["basketmaker"],
        86 => &["baker"],
        _ => &[],
    }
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
        (ThingKind::Flour, "Flour", EngConcept::Wheat),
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
            if k == ThingKind::Flour {
                assert_eq!(expected_eng, EngConcept::Wheat);
            } else {
                assert_eq!(expected_eng.mcl(), c, "{k:?}");
            }
            assert_eq!(things_of_mcl(c), &[k], "{k:?}");
        }
        assert_eq!(things_of_mcl(cn("Wheat")), &[ThingKind::Grain, ThingKind::Flour]);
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
        for &trade in world::social::TRADES.iter().chain(["baker"].iter()) {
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
}
