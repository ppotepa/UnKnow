use super::*;
use crate::concepts::Concept as Eng;

#[test]
fn every_relation_points_inside_the_legend_and_is_sorted() {
    for idx in 0..CONCEPTS.len() {
        let c = Concept(idx as u16);
        let row = relations(c);
        for w in row.windows(2) {
            assert!(
                (w[0].0, w[0].1 .0) < (w[1].0, w[1].1 .0),
                "unsorted or duplicate link in {:?}: {:?}",
                CONCEPTS[idx].name,
                row
            );
        }
        for &(_, target) in row {
            assert!((target.0 as usize) < CONCEPTS.len(), "target out of legend");
        }
    }
    assert!(relations(Concept(CONCEPTS.len() as u16)).is_empty());
}

#[test]
fn kind_of_has_no_cycles_and_reaches_roots() {
    for idx in 0..CONCEPTS.len() {
        let start = Concept(idx as u16);
        let mut cur = start;
        let mut steps = 0usize;
        loop {
            let parents = related(cur, Rel::KindOf);
            if parents.is_empty() {
                break;
            }
            assert_eq!(parents.len(), 1, "{} has multiple KindOf parents", legend::name_of(cur));
            let next = parents[0];
            assert_ne!(next, start, "cycle at {}", legend::name_of(start));
            cur = next;
            steps += 1;
            assert!(steps < 8, "KindOf chain too deep at {}", legend::name_of(start));
        }
        let entry = &CONCEPTS[idx];
        match entry.class {
            Class::Person | Class::Trade => assert!(is_a(start, cn("Person"))),
            Class::Place => assert!(is_a(start, cn("Place"))),
            Class::Thing | Class::Material => assert!(is_a(start, cn("Thing"))),
            _ => {}
        }
    }
}

#[test]
fn ladder_parent_matches_the_existing_ladder_on_every_row() {
    const FOODS: [&str; 10] = ["Bread", "Meal", "Wheat", "Flour", "Meat", "Salt", "Milk", "Egg", "Fish", "Apple"];
    const TOOLS: [&str; 7] = ["Axe", "Saw", "Hammer", "Spade", "Knife", "Spear", "Bow"];
    const HOURS: [&str; 15] = [
        "Today", "Tomorrow", "Yesterday", "Morning", "Evening", "Night", "Noon", "Afternoon",
        "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday",
    ];

    fn reference_general_of(c: Concept) -> Option<Concept> {
        let name = legend::name_of(c);
        match legend::get(c)?.class {
            Class::Person | Class::Trade => (name != "Person").then(|| cn("Person")),
            Class::Place => (name != "Place").then(|| cn("Place")),
            Class::Thing | Class::Material => {
                if FOODS.contains(&name) {
                    Some(cn("Food"))
                } else if TOOLS.contains(&name) {
                    Some(cn("Tool"))
                } else if matches!(name, "Food" | "Tool" | "Thing") {
                    None
                } else {
                    Some(cn("Thing"))
                }
            }
            Class::Time => HOURS.contains(&name).then(|| cn("Day")),
            _ => None,
        }
    }

    for idx in 0..CONCEPTS.len() {
        let c = Concept(idx as u16);
        assert_eq!(
            ladder_parent(c),
            reference_general_of(c),
            "ladder_parent mismatch for row {idx} ({})",
            CONCEPTS[idx].name
        );
    }
}

#[test]
fn food_and_tool_queries_reach_items_and_sellers() {
    let food_nb = neighbors(cn("Food"), 2);
    let reached: Vec<Concept> = food_nb.iter().map(|&(c, _, _)| c).collect();
    for name in ["Bread", "Baker", "Host", "Inn"] {
        assert!(reached.contains(&cn(name)), "Food 2-hop neighbors missing {name}");
    }
    let bread_sellers = related(cn("Bread"), Rel::SoldBy);
    assert!(bread_sellers.contains(&cn("Baker")));
    assert!(bread_sellers.contains(&cn("Host")));
    assert!(related(cn("Axe"), Rel::SoldBy).contains(&cn("Smith")));
    assert!(neighbors(cn("Tool"), 1).iter().any(|&(c, h, _)| c == cn("Axe") && h == 1));
}

#[test]
fn english_lexicon_hypernyms_agree_with_is_a() {
    // `english::lexicon` is private to `crate::english`, so we mirror every noun `(c, Some(gen))` from `LEX`.
    const LEX_NOUN_HYPERNYMS: &[(Eng, Eng)] = &[
        (Eng::Man, Eng::Person), (Eng::Woman, Eng::Person), (Eng::Child, Eng::Person),
        (Eng::Friend, Eng::Person), (Eng::Neighbour, Eng::Person), (Eng::Stranger, Eng::Person),
        (Eng::Baker, Eng::Person), (Eng::Smith, Eng::Person), (Eng::Farmer, Eng::Person),
        (Eng::Builder, Eng::Person), (Eng::Guard, Eng::Person), (Eng::Trader, Eng::Person),
        (Eng::Mayor, Eng::Person), (Eng::Cook, Eng::Person),
        (Eng::Name, Eng::Thing), (Eng::Bread, Eng::Food), (Eng::Food, Eng::Thing), (Eng::Meal, Eng::Food),
        (Eng::Room, Eng::Place), (Eng::Bed, Eng::Thing),
        (Eng::Axe, Eng::Tool), (Eng::Saw, Eng::Tool), (Eng::Hammer, Eng::Tool), (Eng::Tool, Eng::Thing),
        (Eng::Wood, Eng::Thing), (Eng::Plank, Eng::Wood), (Eng::Tree, Eng::Thing),
        (Eng::Forest, Eng::Place), (Eng::Road, Eng::Place), (Eng::Notebook, Eng::Book),
        (Eng::Table, Eng::Thing), (Eng::Bowl, Eng::Thing), (Eng::Cup, Eng::Thing),
        (Eng::Coin, Eng::Thing), (Eng::Price, Eng::Thing), (Eng::Work, Eng::Thing),
        (Eng::Job, Eng::Work), (Eng::Help, Eng::Thing),
        (Eng::Town, Eng::Place), (Eng::Inn, Eng::Place), (Eng::Farm, Eng::Place),
        (Eng::Shop, Eng::Place), (Eng::Workshop, Eng::Place), (Eng::Home, Eng::Place),
        (Eng::Water, Eng::Thing), (Eng::Herb, Eng::Thing), (Eng::Door, Eng::Thing), (Eng::Stone, Eng::Thing), (Eng::Rope, Eng::Thing),
        (Eng::Field, Eng::Place), (Eng::River, Eng::Place), (Eng::Bridge, Eng::Place),
        (Eng::Place, Eng::Thing), (Eng::Key, Eng::Thing), (Eng::Bag, Eng::Thing),
        (Eng::Basket, Eng::Thing), (Eng::Book, Eng::Thing), (Eng::Letter, Eng::Thing), (Eng::Candle, Eng::Thing),
        (Eng::Knife, Eng::Tool), (Eng::Salt, Eng::Food), (Eng::Milk, Eng::Food),
        (Eng::Egg, Eng::Food), (Eng::Fish, Eng::Food), (Eng::Apple, Eng::Food), (Eng::Wheat, Eng::Food),
        (Eng::Flour, Eng::Food),
        (Eng::Cart, Eng::Thing), (Eng::Wall, Eng::Thing), (Eng::Roof, Eng::Thing), (Eng::Fire, Eng::Thing),
        (Eng::Newcomer, Eng::Person), (Eng::Host, Eng::Person), (Eng::Keeper, Eng::Person),
        (Eng::Clerk, Eng::Person), (Eng::Acolyte, Eng::Person), (Eng::Weaver, Eng::Person),
        (Eng::Potter, Eng::Person), (Eng::Tailor, Eng::Person), (Eng::Cooper, Eng::Person),
        (Eng::Basketmaker, Eng::Person),
        (Eng::Seed, Eng::Thing), (Eng::Spade, Eng::Tool), (Eng::Spear, Eng::Tool), (Eng::Bow, Eng::Tool),
        (Eng::Jerkin, Eng::Thing), (Eng::Coat, Eng::Thing),
        (Eng::Draught, Eng::Food), (Eng::Tonic, Eng::Food), (Eng::Meat, Eng::Food),
        (Eng::Hide, Eng::Thing), (Eng::Lamp, Eng::Thing), (Eng::Shelf, Eng::Thing),
        (Eng::Counter, Eng::Thing), (Eng::Barrel, Eng::Thing), (Eng::Chest, Eng::Thing),
        (Eng::Bench, Eng::Thing), (Eng::Hearth, Eng::Thing), (Eng::Altar, Eng::Thing),
        (Eng::Anvil, Eng::Thing), (Eng::Crate, Eng::Thing), (Eng::Bush, Eng::Thing),
        (Eng::Flower, Eng::Thing), (Eng::Stores, Eng::Thing),
        (Eng::Iron, Eng::Thing), (Eng::Clay, Eng::Thing), (Eng::Cloth, Eng::Thing),
        (Eng::Paper, Eng::Thing), (Eng::Grain, Eng::Thing),
        (Eng::Shrine, Eng::Place), (Eng::Square, Eng::Place), (Eng::Well, Eng::Place),
        (Eng::Boar, Eng::Animal), (Eng::Wolf, Eng::Animal), (Eng::Deer, Eng::Animal), (Eng::Squirrel, Eng::Animal),
        (Eng::Joy, Eng::Thing), (Eng::Relief, Eng::Thing), (Eng::Hope, Eng::Thing),
        (Eng::Gratitude, Eng::Thing), (Eng::Pride, Eng::Thing), (Eng::Fear, Eng::Thing),
        (Eng::Anxiety, Eng::Thing), (Eng::Suspicion, Eng::Thing), (Eng::Surprise, Eng::Thing),
        (Eng::Sadness, Eng::Thing), (Eng::Frustration, Eng::Thing), (Eng::Anger, Eng::Thing),
        (Eng::Shame, Eng::Thing), (Eng::Guilt, Eng::Thing), (Eng::Interest, Eng::Thing),
        (Eng::Boredom, Eng::Thing), (Eng::Liking, Eng::Thing), (Eng::Trust, Eng::Thing),
        (Eng::Contempt, Eng::Thing), (Eng::Safety, Eng::Thing), (Eng::Hunger, Eng::Thing),
        (Eng::Belonging, Eng::Thing), (Eng::Regard, Eng::Thing), (Eng::Curiosity, Eng::Thing),
        (Eng::Rest, Eng::Thing), (Eng::ReadSkill, Eng::Thing), (Eng::SpeakSkill, Eng::Thing),
        (Eng::CharmSkill, Eng::Thing), (Eng::GuileSkill, Eng::Thing), (Eng::GritSkill, Eng::Thing),
        (Eng::LoreSkill, Eng::Thing),
        (Eng::News, Eng::Thing), (Eng::Illness, Eng::Thing), (Eng::Mistake, Eng::Thing),
        (Eng::Rain, Eng::Thing), (Eng::Weather, Eng::Thing), (Eng::Trouble, Eng::Thing),
        (Eng::Danger, Eng::Thing), (Eng::Shortage, Eng::Thing), (Eng::Season, Eng::Thing),
        (Eng::Family, Eng::Thing), (Eng::Distance, Eng::Thing), (Eng::Duration, Eng::Thing),
        (Eng::NoticeBoard, Eng::Thing),
        (Eng::Brother, Eng::Person), (Eng::Harvest, Eng::Thing),
        (Eng::Mill, Eng::Place), (Eng::Market, Eng::Place), (Eng::Year, Eng::Thing),
        (Eng::North, Eng::Place), (Eng::Coast, Eng::Place), (Eng::Helper, Eng::Person),
        (Eng::Spouse, Eng::Person), (Eng::Parent, Eng::Person), (Eng::Sibling, Eng::Person),
        (Eng::Forge, Eng::Place), (Eng::Purse, Eng::Bag),
        (Eng::Notice, Eng::Thing), (Eng::Reward, Eng::Thing), (Eng::Animal, Eng::Thing),
        (Eng::Dragon, Eng::Animal), (Eng::King, Eng::Person), (Eng::Sea, Eng::Place), (Eng::Capital, Eng::Place),
        (Eng::Mountains, Eng::Place), (Eng::Legend, Eng::Thing), (Eng::Grandfather, Eng::Person),
        (Eng::Grandmother, Eng::Person), (Eng::East, Eng::Place), (Eng::South, Eng::Place), (Eng::West, Eng::Place),
        (Eng::City, Eng::Place), (Eng::Hill, Eng::Place), (Eng::Miller, Eng::Person), (Eng::Soldier, Eng::Person),
        (Eng::Hunter, Eng::Person), (Eng::Wife, Eng::Person), (Eng::Husband, Eng::Person), (Eng::Son, Eng::Person),
        (Eng::Daughter, Eng::Person), (Eng::Reason, Eng::Thing), (Eng::Number, Eng::Thing), (Eng::Horse, Eng::Animal),
        (Eng::Colour, Eng::Thing), (Eng::Lair, Eng::Place), (Eng::End, Eng::Thing), (Eng::Pastime, Eng::Thing),
        (Eng::Father, Eng::Parent), (Eng::Mother, Eng::Parent), (Eng::Sister, Eng::Sibling),
    ];
    const LEX_NOUN_ROOTS: &[Eng] = &[
        Eng::Person, Eng::Thing, Eng::Day, Eng::Tomorrow, Eng::Today, Eng::Yesterday,
        Eng::Morning, Eng::Night, Eng::Evening, Eng::Week, Eng::Noon, Eng::Afternoon,
        Eng::Spring, Eng::Summer, Eng::Autumn, Eng::Winter, Eng::Earlier,
        Eng::Monday, Eng::Tuesday, Eng::Wednesday, Eng::Thursday, Eng::Friday, Eng::Saturday, Eng::Sunday, Eng::Month,
    ];
    for &(child, parent) in LEX_NOUN_HYPERNYMS {
        assert!(
            is_a(child.mcl(), parent.mcl()),
            "noun {:?} ({}) does not reach hypernym {:?} ({}) via KindOf",
            child,
            legend::name_of(child.mcl()),
            parent,
            legend::name_of(parent.mcl()),
        );
    }
    // Verify we covered every non-verb concept in Concept::every().
    for c in Eng::every() {
        if !c.is_verb() {
            let listed = LEX_NOUN_HYPERNYMS.iter().any(|&(k, _)| k == c) || LEX_NOUN_ROOTS.contains(&c);
            assert!(listed, "missing non-verb concept {c:?} in LEX_NOUN_HYPERNYMS/ROOTS");
        }
    }
}

#[test]
fn opposite_is_symmetric() {
    for idx in 0..CONCEPTS.len() {
        let c = Concept(idx as u16);
        for opp in related(c, Rel::Opposite) {
            assert!(
                related(opp, Rel::Opposite).contains(&c),
                "asymmetric Opposite: {} -> {}",
                legend::name_of(c),
                legend::name_of(opp),
            );
        }
    }
}

/// The table written in `docs/mcl-dict-1.tsv` to `-3.tsv` has as many rows and links as it had when its rows stood in this file (307 rows with
/// 766 links), plus the rows of the events B2 and B3 added (data lines of the TSV).
#[test]
fn the_table_of_the_tsv_has_the_rows_it_had_and_the_new_events() {
    let rows = (0..CONCEPTS.len()).filter(|&i| !relations(Concept(i as u16)).is_empty()).count();
    let links: usize = (0..CONCEPTS.len()).map(|i| relations(Concept(i as u16)).len()).sum();
    assert_eq!((rows, links), (447, 947));
}
