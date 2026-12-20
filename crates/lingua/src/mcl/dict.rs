//! Constant dictionary of semantic relations over all 327 rows of [`CONCEPTS`](super::table::CONCEPTS) (docs/lingua.md#dictionary-of-concepts).

use super::legend::{self, Class};
use super::table::CONCEPTS;
use super::Concept;

/// Closed semantic relations between MCL legend concepts (docs/lingua.md#dictionary-of-concepts).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Rel {
    KindOf,   // taxonomic parent: Bread -> Food, Food -> Thing, Axe -> Tool, Baker -> Person, Inn -> Place
    UnitOf,   // unit/piece of mass or whole: Plank -> Wood, Flour -> Wheat, Seed -> Grain
    MadeFrom, // Bread -> Flour, Flour -> Wheat, Meal -> Meat, Plank -> Wood, Axe -> Iron
    SoldBy,   // Bread -> Baker, Meal -> Host, Meat -> Host, Axe -> Smith, Knife -> Smith, Salt -> Keeper, Wood -> Carpenter, Wheat -> Farmer
    MadeAt,   // Bread -> Workshop, Meal -> Inn, Axe -> Forge, Plank -> Workshop, Flour -> Mill
    FoundAt,  // Fish -> River, Wood -> Forest, Tree -> Forest, Water -> Well, Grain -> Farm, Wheat -> Field, NoticeBoard -> Square
    UsedFor,  // Axe -> Cut, Saw -> Cut, Hammer -> Build, Spade -> Labour, Knife -> Cut, Spear -> Hunt, Bow -> Hunt, Bed -> Sleep, Coin -> Buy, Lamp -> See, Candle -> See, Key -> Open
    Eases,    // Food -> Hunger, Bread -> Hunger, Meal -> Hunger, Water -> Hunger, Bed -> Rest, Sleep -> Rest, Inn -> Rest, Home -> Rest, Jerkin -> Safety, Coat -> Safety, Warden -> Safety, Friend -> Belonging, Family -> Belonging, News -> Curiosity, Book -> Curiosity
    Opposite, // symmetric quality opposites present in CONCEPTS (e.g. Near <-> Far, Good <-> Bad, Full <-> Empty, Hot <-> Cold)
}

const fn eq_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn cn(name: &str) -> Concept {
    let target = name.as_bytes();
    let mut i = 0;
    while i < CONCEPTS.len() {
        if eq_bytes(CONCEPTS[i].name.as_bytes(), target) {
            return Concept(i as u16);
        }
        i += 1;
    }
    panic!("unknown concept name in mcl::dict")
}

const fn less_link(a: (Rel, Concept), b: (Rel, Concept)) -> bool {
    let ar = a.0 as u8;
    let br = b.0 as u8;
    if ar != br {
        ar < br
    } else {
        a.1 .0 < b.1 .0
    }
}

const fn sorted<const N: usize>(mut xs: [(Rel, Concept); N]) -> [(Rel, Concept); N] {
    let mut i = 0;
    while i < N {
        let mut j = i + 1;
        while j < N {
            if xs[i].0 as u8 == xs[j].0 as u8 && xs[i].1 .0 == xs[j].1 .0 {
                panic!("duplicate relation in mcl::dict row");
            }
            if less_link(xs[j], xs[i]) {
                let tmp = xs[i];
                xs[i] = xs[j];
                xs[j] = tmp;
            }
            j += 1;
        }
        i += 1;
    }
    xs
}

const fn build_table(rows: &[(Concept, &'static [(Rel, Concept)])]) -> [&'static [(Rel, Concept)]; CONCEPTS.len()] {
    let mut out: [&'static [(Rel, Concept)]; CONCEPTS.len()] = [&[]; CONCEPTS.len()];
    let mut i = 0;
    while i < rows.len() {
        let idx = rows[i].0 .0 as usize;
        if !out[idx].is_empty() {
            panic!("duplicate concept row in mcl::dict");
        }
        out[idx] = rows[i].1;
        i += 1;
    }
    out
}

macro_rules! row {
    ($name:literal => [ $( $rel:ident : $target:literal ),* $(,)? ]) => {
        (cn($name), const { &sorted([ $( (Rel::$rel, cn($target)) ),* ]) })
    };
}

const TABLE: [&[(Rel, Concept)]; CONCEPTS.len()] = build_table(&[
    // Events (KindOf matches english::lexicon hypernyms; plus Eases where an act directly eases a need)
    row!("Need" => [KindOf: "Want"]),
    row!("Tell" => [KindOf: "Say"]),
    row!("Ask" => [KindOf: "Say", Eases: "Curiosity"]),
    row!("Bring" => [KindOf: "Give"]),
    row!("Borrow" => [KindOf: "Take"]),
    row!("Lend" => [KindOf: "Give"]),
    row!("Buy" => [KindOf: "Take"]),
    row!("Sell" => [KindOf: "Give"]),
    row!("Pay" => [KindOf: "Give"]),
    row!("Build" => [KindOf: "Make"]),
    row!("Cut" => [KindOf: "Do"]),
    row!("Make" => [KindOf: "Do"]),
    row!("Go" => [KindOf: "Come"]),
    row!("Live" => [KindOf: "Be"]),
    row!("Own" => [KindOf: "Have"]),
    row!("Find" => [KindOf: "Look"]),
    row!("Look" => [KindOf: "Do"]),
    row!("Eat" => [KindOf: "Do", Eases: "Hunger"]),
    row!("Sleep" => [KindOf: "Do", Eases: "Rest"]),
    row!("Labour" => [KindOf: "Do"]),
    row!("Promise" => [KindOf: "Say"]),
    row!("See" => [KindOf: "Look"]),
    row!("Aid" => [KindOf: "Do", Eases: "Safety", Eases: "Belonging"]),
    row!("Stay" => [KindOf: "Be", Eases: "Rest"]),
    row!("Meet" => [KindOf: "See", Eases: "Belonging"]),
    row!("Open" => [KindOf: "Do"]),
    row!("Fight" => [KindOf: "Do"]),
    row!("Attack" => [KindOf: "Do"]),
    row!("Flee" => [KindOf: "Go"]),
    row!("Kill" => [KindOf: "Do"]),
    row!("Hunt" => [KindOf: "Do", FoundAt: "Forest"]),
    row!("Steal" => [KindOf: "Take"]),
    row!("Insult" => [KindOf: "Say"]),
    row!("Lie" => [KindOf: "Say"]),
    row!("BreakPromise" => [KindOf: "Do"]),
    row!("Trespass" => [KindOf: "Go"]),
    row!("Quarrel" => [KindOf: "Say"]),
    row!("Frighten" => [KindOf: "Do"]),
    row!("Ruin" => [KindOf: "Do"]),
    row!("Feel" => [KindOf: "Be"]),
    row!("Owe" => [KindOf: "Have"]),
    row!("Offer" => [KindOf: "Give"]),
    row!("Store" => [KindOf: "Have"]),
    row!("Remember" => [KindOf: "Know"]),
    row!("Believe" => [KindOf: "Know"]),
    row!("Learn" => [KindOf: "Know", Eases: "Curiosity"]),
    row!("Examine" => [KindOf: "Look", Eases: "Curiosity"]),
    row!("Post" => [KindOf: "Tell"]),
    row!("Avoid" => [KindOf: "Do"]),
    row!("Arrive" => [KindOf: "Come"]),
    row!("Leave" => [KindOf: "Go"]),
    row!("Shun" => [KindOf: "Avoid"]),
    row!("Support" => [KindOf: "Aid", Eases: "Belonging", Eases: "Regard"]),
    row!("Like" => [KindOf: "Want"]),
    row!("Talk" => [KindOf: "Say", Eases: "Belonging", Eases: "Curiosity"]),
    row!("Hear" => [KindOf: "See", Eases: "Curiosity"]),
    row!("Use" => [KindOf: "Do"]),
    row!("Wash" => [KindOf: "Do"]),

    // People
    row!("Man" => [KindOf: "Person"]),
    row!("Woman" => [KindOf: "Person"]),
    row!("Child" => [KindOf: "Person", Eases: "Belonging"]),
    row!("Friend" => [KindOf: "Person", Eases: "Belonging", Eases: "Regard"]),
    row!("Neighbour" => [KindOf: "Person", Eases: "Belonging"]),
    row!("Stranger" => [KindOf: "Person"]),
    row!("Mayor" => [KindOf: "Person", FoundAt: "Square", Eases: "Regard"]),
    row!("Brother" => [KindOf: "Sibling", Eases: "Belonging"]),
    row!("Helper" => [KindOf: "Person", UsedFor: "Aid"]),
    row!("Spouse" => [KindOf: "Person", Eases: "Belonging"]),
    row!("Parent" => [KindOf: "Person", Eases: "Safety", Eases: "Belonging"]),
    row!("Sibling" => [KindOf: "Person", Eases: "Belonging"]),
    row!("King" => [KindOf: "Person"]),
    row!("Grandfather" => [KindOf: "Person"]),
    row!("Grandmother" => [KindOf: "Person"]),

    // Trades
    row!("Newcomer" => [KindOf: "Person", FoundAt: "Inn"]),
    row!("Host" => [KindOf: "Person", FoundAt: "Inn", Eases: "Hunger", Eases: "Rest"]),
    row!("Cook" => [KindOf: "Person", FoundAt: "Inn", UsedFor: "Make", Eases: "Hunger"]),
    row!("Keeper" => [KindOf: "Person", FoundAt: "Shop", UsedFor: "Sell"]),
    row!("Clerk" => [KindOf: "Person", FoundAt: "Shop", UsedFor: "Sell"]),
    row!("Warden" => [KindOf: "Person", FoundAt: "Forest", FoundAt: "Shrine", UsedFor: "Aid", Eases: "Safety"]),
    row!("Acolyte" => [KindOf: "Person", FoundAt: "Shrine", Eases: "Safety"]),
    row!("Smith" => [KindOf: "Person", FoundAt: "Forge", FoundAt: "Workshop", UsedFor: "Make"]),
    row!("Carpenter" => [KindOf: "Person", FoundAt: "Workshop", UsedFor: "Build"]),
    row!("Farmer" => [KindOf: "Person", FoundAt: "Farm", FoundAt: "Field", Eases: "Hunger"]),
    row!("Stallkeeper" => [KindOf: "Person", FoundAt: "Market", FoundAt: "Square", UsedFor: "Sell"]),
    row!("Weaver" => [KindOf: "Person", FoundAt: "Workshop", UsedFor: "Make"]),
    row!("Potter" => [KindOf: "Person", FoundAt: "Workshop", UsedFor: "Make"]),
    row!("Tailor" => [KindOf: "Person", FoundAt: "Workshop", UsedFor: "Make"]),
    row!("Cooper" => [KindOf: "Person", FoundAt: "Workshop", UsedFor: "Make"]),
    row!("Basketmaker" => [KindOf: "Person", FoundAt: "Workshop", UsedFor: "Make"]),
    row!("Baker" => [KindOf: "Person", FoundAt: "Workshop", UsedFor: "Make", Eases: "Hunger"]),

    // Food & drink (all reach Food -> Thing via KindOf)
    row!("Food" => [KindOf: "Thing", UsedFor: "Eat", Eases: "Hunger"]),
    row!("Bread" => [KindOf: "Food", MadeFrom: "Flour", SoldBy: "Baker", SoldBy: "Host", MadeAt: "Workshop", UsedFor: "Eat", Eases: "Hunger"]),
    row!("Meal" => [KindOf: "Food", MadeFrom: "Meat", SoldBy: "Host", SoldBy: "Cook", MadeAt: "Inn", UsedFor: "Eat", Eases: "Hunger"]),
    row!("Wheat" => [KindOf: "Food", UnitOf: "Grain", SoldBy: "Farmer", SoldBy: "Stallkeeper", FoundAt: "Farm", FoundAt: "Field", UsedFor: "Make", Eases: "Hunger"]),
    row!("Flour" => [KindOf: "Food", UnitOf: "Wheat", MadeFrom: "Wheat", SoldBy: "Baker", SoldBy: "Farmer", MadeAt: "Mill", UsedFor: "Make", Eases: "Hunger"]),
    row!("Draught" => [KindOf: "Food", MadeFrom: "Water", SoldBy: "Host", SoldBy: "Keeper", MadeAt: "Inn", Eases: "Hunger", Eases: "Rest"]),
    row!("Tonic" => [KindOf: "Food", MadeFrom: "Water", SoldBy: "Keeper", SoldBy: "Acolyte", MadeAt: "Shop", Eases: "Safety", Eases: "Rest"]),
    row!("Meat" => [KindOf: "Food", MadeFrom: "Boar", MadeFrom: "Deer", SoldBy: "Host", SoldBy: "Cook", UsedFor: "Eat", Eases: "Hunger"]),
    row!("Salt" => [KindOf: "Food", SoldBy: "Keeper", SoldBy: "Stallkeeper", UsedFor: "Eat", Eases: "Hunger"]),
    row!("Milk" => [KindOf: "Food", SoldBy: "Farmer", SoldBy: "Host", FoundAt: "Farm", UsedFor: "Eat", Eases: "Hunger"]),
    row!("Egg" => [KindOf: "Food", SoldBy: "Farmer", SoldBy: "Host", FoundAt: "Farm", UsedFor: "Eat", Eases: "Hunger"]),
    row!("Fish" => [KindOf: "Food", SoldBy: "Host", SoldBy: "Stallkeeper", FoundAt: "River", UsedFor: "Eat", Eases: "Hunger"]),
    row!("Apple" => [KindOf: "Food", SoldBy: "Farmer", SoldBy: "Stallkeeper", FoundAt: "Farm", FoundAt: "Forest", UsedFor: "Eat", Eases: "Hunger"]),
    row!("Grain" => [KindOf: "Food", SoldBy: "Farmer", FoundAt: "Farm", FoundAt: "Field", UsedFor: "Make", Eases: "Hunger"]),

    // Tools (all reach Tool -> Thing via KindOf)
    row!("Tool" => [KindOf: "Thing", SoldBy: "Smith", MadeAt: "Forge", UsedFor: "Do"]),
    row!("Axe" => [KindOf: "Tool", MadeFrom: "Iron", MadeFrom: "Wood", SoldBy: "Smith", MadeAt: "Forge", UsedFor: "Cut"]),
    row!("Saw" => [KindOf: "Tool", MadeFrom: "Iron", MadeFrom: "Wood", SoldBy: "Smith", SoldBy: "Carpenter", MadeAt: "Forge", UsedFor: "Cut"]),
    row!("Hammer" => [KindOf: "Tool", MadeFrom: "Iron", MadeFrom: "Wood", SoldBy: "Smith", MadeAt: "Forge", UsedFor: "Build"]),
    row!("Spade" => [KindOf: "Tool", MadeFrom: "Iron", MadeFrom: "Wood", SoldBy: "Smith", SoldBy: "Farmer", MadeAt: "Forge", UsedFor: "Labour"]),
    row!("Knife" => [KindOf: "Tool", MadeFrom: "Iron", SoldBy: "Smith", MadeAt: "Forge", UsedFor: "Cut"]),
    row!("Spear" => [KindOf: "Tool", MadeFrom: "Iron", MadeFrom: "Wood", SoldBy: "Smith", MadeAt: "Forge", UsedFor: "Hunt", Eases: "Safety"]),
    row!("Bow" => [KindOf: "Tool", MadeFrom: "Wood", SoldBy: "Smith", SoldBy: "Carpenter", MadeAt: "Workshop", UsedFor: "Hunt", Eases: "Safety"]),

    // Other Things & Materials (Thing itself is a root)
    row!("Seed" => [KindOf: "Thing", UnitOf: "Grain", SoldBy: "Farmer", FoundAt: "Farm", FoundAt: "Field", UsedFor: "Make"]),
    row!("Wood" => [KindOf: "Thing", SoldBy: "Carpenter", FoundAt: "Forest", UsedFor: "Build", UsedFor: "Make"]),
    row!("Plank" => [KindOf: "Wood", UnitOf: "Wood", MadeFrom: "Wood", SoldBy: "Carpenter", MadeAt: "Workshop", UsedFor: "Build"]),
    row!("Jerkin" => [KindOf: "Thing", MadeFrom: "Hide", MadeFrom: "Cloth", SoldBy: "Tailor", MadeAt: "Workshop", Eases: "Safety"]),
    row!("Coat" => [KindOf: "Thing", MadeFrom: "Cloth", SoldBy: "Tailor", MadeAt: "Workshop", Eases: "Safety"]),
    row!("Hide" => [KindOf: "Thing", MadeFrom: "Boar", MadeFrom: "Deer", SoldBy: "Tailor", UsedFor: "Make"]),
    row!("Notebook" => [KindOf: "Book", MadeFrom: "Paper", SoldBy: "Clerk", SoldBy: "Keeper", MadeAt: "Shop", UsedFor: "Remember", Eases: "Curiosity"]),
    row!("Book" => [KindOf: "Thing", MadeFrom: "Paper", SoldBy: "Clerk", SoldBy: "Keeper", MadeAt: "Shop", UsedFor: "Learn", Eases: "Curiosity"]),
    row!("Letter" => [KindOf: "Thing", MadeFrom: "Paper", SoldBy: "Clerk", SoldBy: "Keeper", UsedFor: "Tell", Eases: "Curiosity"]),
    row!("Key" => [KindOf: "Thing", MadeFrom: "Iron", SoldBy: "Smith", MadeAt: "Forge", UsedFor: "Open", Eases: "Safety"]),
    row!("Lamp" => [KindOf: "Thing", MadeFrom: "Iron", SoldBy: "Keeper", SoldBy: "Smith", MadeAt: "Forge", UsedFor: "See", Eases: "Safety"]),
    row!("Candle" => [KindOf: "Thing", SoldBy: "Keeper", SoldBy: "Clerk", UsedFor: "See"]),
    row!("Table" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Plank", SoldBy: "Carpenter", MadeAt: "Workshop", FoundAt: "Home", FoundAt: "Inn"]),
    row!("Shelf" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Plank", SoldBy: "Carpenter", MadeAt: "Workshop", FoundAt: "Shop", UsedFor: "Store"]),
    row!("Counter" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Plank", SoldBy: "Carpenter", MadeAt: "Workshop", FoundAt: "Shop", FoundAt: "Inn"]),
    row!("Barrel" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Plank", SoldBy: "Cooper", MadeAt: "Workshop", UsedFor: "Store"]),
    row!("Chest" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Plank", SoldBy: "Carpenter", SoldBy: "Cooper", MadeAt: "Workshop", UsedFor: "Store", Eases: "Safety"]),
    row!("Basket" => [KindOf: "Thing", MadeFrom: "Wood", SoldBy: "Keeper", SoldBy: "Basketmaker", MadeAt: "Workshop", UsedFor: "Store"]),
    row!("Bowl" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Clay", SoldBy: "Potter", MadeAt: "Workshop", UsedFor: "Eat"]),
    row!("Cup" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Clay", SoldBy: "Potter", MadeAt: "Workshop", UsedFor: "Eat"]),
    row!("Bag" => [KindOf: "Thing", MadeFrom: "Cloth", SoldBy: "Keeper", SoldBy: "Tailor", MadeAt: "Workshop", UsedFor: "Store"]),
    row!("Bed" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Cloth", SoldBy: "Carpenter", MadeAt: "Workshop", FoundAt: "Home", FoundAt: "Inn", UsedFor: "Sleep", Eases: "Rest"]),
    row!("Bench" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Plank", SoldBy: "Carpenter", MadeAt: "Workshop", FoundAt: "Inn", FoundAt: "Square", Eases: "Rest"]),
    row!("Hearth" => [KindOf: "Thing", MadeFrom: "Stone", MadeAt: "Home", FoundAt: "Home", FoundAt: "Inn", Eases: "Safety", Eases: "Rest"]),
    row!("Altar" => [KindOf: "Thing", MadeFrom: "Stone", MadeAt: "Shrine", FoundAt: "Shrine", Eases: "Safety"]),
    row!("Anvil" => [KindOf: "Thing", MadeFrom: "Iron", SoldBy: "Smith", MadeAt: "Forge", FoundAt: "Forge", UsedFor: "Make"]),
    row!("Crate" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Plank", SoldBy: "Carpenter", SoldBy: "Cooper", MadeAt: "Workshop", UsedFor: "Store"]),
    row!("Coin" => [KindOf: "Thing", MadeFrom: "Iron", SoldBy: "Keeper", UsedFor: "Buy", UsedFor: "Pay"]),
    row!("Water" => [KindOf: "Thing", FoundAt: "Well", FoundAt: "River", Eases: "Hunger"]),
    row!("Rope" => [KindOf: "Thing", MadeFrom: "Cloth", SoldBy: "Keeper", SoldBy: "Weaver", UsedFor: "Build"]),
    row!("Stone" => [KindOf: "Thing", SoldBy: "Smith", FoundAt: "Road", FoundAt: "River", UsedFor: "Build"]),
    row!("Cart" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Plank", SoldBy: "Carpenter", MadeAt: "Workshop", FoundAt: "Farm", FoundAt: "Road", UsedFor: "Bring"]),
    row!("Fire" => [KindOf: "Thing", MadeFrom: "Wood", FoundAt: "Inn", FoundAt: "Forge", Eases: "Safety", Eases: "Rest"]),
    row!("Door" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Plank", SoldBy: "Carpenter", MadeAt: "Workshop", UsedFor: "Open", Eases: "Safety"]),
    row!("Wall" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Stone", SoldBy: "Carpenter", MadeAt: "Town", UsedFor: "Build", Eases: "Safety"]),
    row!("Roof" => [KindOf: "Thing", MadeFrom: "Wood", MadeFrom: "Plank", SoldBy: "Carpenter", MadeAt: "Town", UsedFor: "Build", Eases: "Safety"]),
    row!("Tree" => [KindOf: "Thing", FoundAt: "Forest"]),
    row!("Bush" => [KindOf: "Thing", FoundAt: "Forest"]),
    row!("Flower" => [KindOf: "Thing", FoundAt: "Forest", FoundAt: "Field"]),
    row!("Name" => [KindOf: "Thing"]),
    row!("Price" => [KindOf: "Thing", SoldBy: "Keeper", UsedFor: "Buy", UsedFor: "Sell"]),
    row!("Work" => [KindOf: "Thing", UsedFor: "Labour"]),
    row!("Job" => [KindOf: "Work", UsedFor: "Labour"]),
    row!("Help" => [KindOf: "Thing", UsedFor: "Aid", Eases: "Safety", Eases: "Belonging"]),
    row!("Stores" => [KindOf: "Thing", SoldBy: "Keeper", FoundAt: "Farm", FoundAt: "Shop", UsedFor: "Store"]),
    row!("Iron" => [KindOf: "Thing", SoldBy: "Smith", FoundAt: "Forge", UsedFor: "Make"]),
    row!("Clay" => [KindOf: "Thing", SoldBy: "Potter", FoundAt: "River", UsedFor: "Make"]),
    row!("Cloth" => [KindOf: "Thing", SoldBy: "Keeper", SoldBy: "Weaver", MadeAt: "Workshop", UsedFor: "Make"]),
    row!("Paper" => [KindOf: "Thing", SoldBy: "Keeper", SoldBy: "Clerk", UsedFor: "Make"]),
    row!("News" => [KindOf: "Thing", FoundAt: "Inn", FoundAt: "Square", UsedFor: "Tell", Eases: "Curiosity"]),
    row!("Illness" => [KindOf: "Thing"]),
    row!("Mistake" => [KindOf: "Thing"]),
    row!("Rain" => [KindOf: "Weather"]),
    row!("Weather" => [KindOf: "Thing"]),
    row!("Trouble" => [KindOf: "Thing"]),
    row!("Danger" => [KindOf: "Thing"]),
    row!("Shortage" => [KindOf: "Thing"]),
    row!("Distance" => [KindOf: "Thing"]),
    row!("NoticeBoard" => [KindOf: "Thing", MadeFrom: "Wood", FoundAt: "Square", UsedFor: "Post", Eases: "Curiosity"]),
    row!("Notice" => [KindOf: "Thing", MadeFrom: "Paper", FoundAt: "NoticeBoard", UsedFor: "Tell"]),
    row!("Reward" => [KindOf: "Thing", UsedFor: "Pay"]),
    row!("Legend" => [KindOf: "Thing"]),
    row!("Harvest" => [KindOf: "Thing", FoundAt: "Farm", FoundAt: "Field", Eases: "Hunger"]),
    row!("Purse" => [KindOf: "Bag", MadeFrom: "Hide", MadeFrom: "Cloth", SoldBy: "Keeper", SoldBy: "Tailor", UsedFor: "Store"]),

    // Places
    row!("Home" => [KindOf: "Place", Eases: "Safety", Eases: "Belonging", Eases: "Rest"]),
    row!("Farm" => [KindOf: "Place", UsedFor: "Labour"]),
    row!("Workshop" => [KindOf: "Place", UsedFor: "Build", UsedFor: "Make"]),
    row!("Shop" => [KindOf: "Place", UsedFor: "Buy", UsedFor: "Sell"]),
    row!("Inn" => [KindOf: "Place", Eases: "Hunger", Eases: "Belonging", Eases: "Rest"]),
    row!("Shrine" => [KindOf: "Place", Eases: "Safety"]),
    row!("Square" => [KindOf: "Place", UsedFor: "Meet"]),
    row!("Well" => [KindOf: "Place"]),
    row!("Room" => [KindOf: "Place", Eases: "Rest"]),
    row!("Town" => [KindOf: "Place", Eases: "Safety", Eases: "Belonging"]),
    row!("Road" => [KindOf: "Place", UsedFor: "Go"]),
    row!("Forest" => [KindOf: "Place", UsedFor: "Hunt"]),
    row!("Field" => [KindOf: "Place", UsedFor: "Labour"]),
    row!("River" => [KindOf: "Place"]),
    row!("Bridge" => [KindOf: "Place", UsedFor: "Go"]),
    row!("Place" => [KindOf: "Thing"]),
    row!("Mill" => [KindOf: "Place", UsedFor: "Make"]),
    row!("Market" => [KindOf: "Place", UsedFor: "Buy", UsedFor: "Sell"]),
    row!("North" => [KindOf: "Place"]),
    row!("Coast" => [KindOf: "Place"]),
    row!("Forge" => [KindOf: "Place", UsedFor: "Make"]),
    row!("Sea" => [KindOf: "Place"]),
    row!("Capital" => [KindOf: "Place"]),
    row!("Mountains" => [KindOf: "Place"]),
    row!("East" => [KindOf: "Place"]),
    row!("South" => [KindOf: "Place"]),
    row!("West" => [KindOf: "Place"]),

    // Animals
    row!("Animal" => [KindOf: "Thing"]),
    row!("Dragon" => [KindOf: "Animal", FoundAt: "Mountains"]),
    row!("Boar" => [KindOf: "Animal", FoundAt: "Forest"]),
    row!("Wolf" => [KindOf: "Animal", FoundAt: "Forest"]),
    row!("Deer" => [KindOf: "Animal", FoundAt: "Forest"]),
    row!("Squirrel" => [KindOf: "Animal", FoundAt: "Forest"]),

    // Times
    row!("Morning" => [KindOf: "Day"]),
    row!("Evening" => [KindOf: "Day"]),
    row!("Night" => [KindOf: "Day"]),
    row!("Noon" => [KindOf: "Day"]),
    row!("Today" => [KindOf: "Day"]),
    row!("Tomorrow" => [KindOf: "Day"]),
    row!("Yesterday" => [KindOf: "Day"]),
    row!("Monday" => [KindOf: "Day"]),
    row!("Tuesday" => [KindOf: "Day"]),
    row!("Wednesday" => [KindOf: "Day"]),
    row!("Thursday" => [KindOf: "Day"]),
    row!("Friday" => [KindOf: "Day"]),
    row!("Saturday" => [KindOf: "Day"]),
    row!("Sunday" => [KindOf: "Day"]),
    row!("Spring" => [KindOf: "Season"]),
    row!("Summer" => [KindOf: "Season"]),
    row!("Autumn" => [KindOf: "Season"]),
    row!("Winter" => [KindOf: "Season"]),
    row!("Season" => [KindOf: "Thing"]),
    row!("Duration" => [KindOf: "Thing"]),
    row!("Year" => [KindOf: "Thing"]),

    // Feelings, Relations, Needs, Skills (KindOf Thing aligns with english::lexicon hypernyms)
    row!("Joy" => [KindOf: "Thing"]),
    row!("Relief" => [KindOf: "Thing"]),
    row!("Hope" => [KindOf: "Thing"]),
    row!("Gratitude" => [KindOf: "Thing"]),
    row!("Pride" => [KindOf: "Thing"]),
    row!("Fear" => [KindOf: "Thing"]),
    row!("Anxiety" => [KindOf: "Thing"]),
    row!("Suspicion" => [KindOf: "Thing"]),
    row!("Surprise" => [KindOf: "Thing"]),
    row!("Sadness" => [KindOf: "Thing"]),
    row!("Frustration" => [KindOf: "Thing"]),
    row!("Anger" => [KindOf: "Thing"]),
    row!("Shame" => [KindOf: "Thing"]),
    row!("Guilt" => [KindOf: "Thing"]),
    row!("Interest" => [KindOf: "Thing"]),
    row!("Boredom" => [KindOf: "Thing"]),
    row!("Liking" => [KindOf: "Thing"]),
    row!("Trust" => [KindOf: "Thing"]),
    row!("Contempt" => [KindOf: "Thing"]),
    row!("Family" => [KindOf: "Thing", Eases: "Belonging"]),
    row!("Safety" => [KindOf: "Thing"]),
    row!("Hunger" => [KindOf: "Thing"]),
    row!("Belonging" => [KindOf: "Thing"]),
    row!("Regard" => [KindOf: "Thing"]),
    row!("Curiosity" => [KindOf: "Thing"]),
    row!("Rest" => [KindOf: "Thing"]),
    row!("ReadSkill" => [KindOf: "Thing", UsedFor: "Learn"]),
    row!("SpeakSkill" => [KindOf: "Thing", UsedFor: "Talk"]),
    row!("CharmSkill" => [KindOf: "Thing", UsedFor: "Aid"]),
    row!("GuileSkill" => [KindOf: "Thing"]),
    row!("GritSkill" => [KindOf: "Thing", UsedFor: "Labour"]),
    row!("LoreSkill" => [KindOf: "Thing", UsedFor: "Learn"]),

    // Qualities (symmetric Opposites + degree KindOf)
    row!("Good" => [Opposite: "Bad"]),
    row!("Bad" => [Opposite: "Good"]),
    row!("Better" => [KindOf: "Good"]),
    row!("Best" => [KindOf: "Better"]),
    row!("Dangerous" => [Opposite: "Safe"]),
    row!("Safe" => [Opposite: "Dangerous"]),
    row!("Cheap" => [Opposite: "Dear"]),
    row!("Dear" => [Opposite: "Cheap"]),
    row!("Far" => [Opposite: "Near"]),
    row!("Near" => [Opposite: "Far"]),
    row!("Nearest" => [KindOf: "Near"]),
    row!("Hot" => [Opposite: "Cold"]),
    row!("Cold" => [Opposite: "Hot"]),
    row!("Warm" => [Opposite: "Cool"]),
    row!("Cool" => [Opposite: "Warm"]),
    row!("Full" => [Opposite: "Empty"]),
    row!("Empty" => [Opposite: "Full"]),
    row!("Wet" => [Opposite: "Dry"]),
    row!("Dry" => [Opposite: "Wet"]),
    row!("Old" => [Opposite: "New", Opposite: "Young"]),
    row!("New" => [Opposite: "Old"]),
    row!("Young" => [Opposite: "Old"]),
    row!("Big" => [Opposite: "Small"]),
    row!("Small" => [Opposite: "Big"]),
    row!("Heavy" => [Opposite: "Light"]),
    row!("Light" => [Opposite: "Heavy"]),
    row!("Sharp" => [Opposite: "Blunt"]),
    row!("Blunt" => [Opposite: "Sharp"]),
    row!("Clean" => [Opposite: "Dirty"]),
    row!("Dirty" => [Opposite: "Clean"]),
    row!("Fresh" => [Opposite: "Stale"]),
    row!("Stale" => [Opposite: "Fresh"]),
    row!("Quiet" => [Opposite: "Loud"]),
    row!("Loud" => [Opposite: "Quiet"]),
    row!("Busy" => [Opposite: "Free"]),
    row!("Free" => [Opposite: "Busy"]),
    row!("Kind" => [Opposite: "Cruel"]),
    row!("Cruel" => [Opposite: "Kind"]),
    row!("Sad" => [Opposite: "Happy"]),
    row!("Happy" => [Opposite: "Sad"]),
    row!("Poor" => [Opposite: "Rich"]),
    row!("Rich" => [Opposite: "Poor"]),
    row!("Late" => [Opposite: "Early"]),
    row!("Early" => [Opposite: "Late"]),
]);

const fn bitset_has(bits: &[u64; 6], idx: usize) -> bool {
    let word = idx / 64;
    word < 6 && (bits[word] & (1u64 << (idx % 64))) != 0
}

fn bitset_set(bits: &mut [u64; 6], idx: usize) {
    let word = idx / 64;
    if word < 6 {
        bits[word] |= 1u64 << (idx % 64);
    }
}

/// Direct outgoing `(Rel, target)` links for `c`, sorted by `(Rel, Concept)`. Empty outside the legend.
pub fn relations(c: Concept) -> &'static [(Rel, Concept)] {
    TABLE.get(c.0 as usize).copied().unwrap_or(&[])
}

/// Direct targets `t` where `(rel, t)` is in `relations(c)`.
pub fn related(c: Concept, rel: Rel) -> Vec<Concept> {
    relations(c)
        .iter()
        .filter_map(|(r, t)| (*r == rel).then_some(*t))
        .collect()
}

/// Direct sources `s` where `(rel, c)` is in `relations(s)` (e.g. `inverse(Food, Rel::KindOf)` gives all food concepts).
pub fn inverse(target: Concept, rel: Rel) -> Vec<Concept> {
    if target.0 as usize >= CONCEPTS.len() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (idx, row) in TABLE.iter().enumerate() {
        if row.iter().any(|(r, t)| *r == rel && *t == target) {
            out.push(Concept(idx as u16));
        }
    }
    out
}

/// True when `child == parent` or `parent` is reachable from `child` via `Rel::KindOf` (cycle-safe fixed `[u64; 6]` bitset, max 8 steps; NO HashSet).
pub fn is_a(child: Concept, parent: Concept) -> bool {
    if child == parent {
        return true;
    }
    if child.0 as usize >= CONCEPTS.len() || parent.0 as usize >= CONCEPTS.len() {
        return false;
    }
    let mut visited = [0u64; 6];
    bitset_set(&mut visited, child.0 as usize);
    let mut frontier = vec![child];
    for _step in 0..8 {
        let mut next = Vec::new();
        for cur in frontier {
            for &(rel, target) in relations(cur) {
                if rel != Rel::KindOf {
                    continue;
                }
                if target == parent {
                    return true;
                }
                let idx = target.0 as usize;
                if idx < CONCEPTS.len() && !bitset_has(&visited, idx) {
                    bitset_set(&mut visited, idx);
                    next.push(target);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        frontier = next;
    }
    false
}

const NON_LADDER_FOODS: [Concept; 3] = [cn("Grain"), cn("Draught"), cn("Tonic")];

/// Immediate taxonomic parent on MCL's specificity ladder, matching `ladder::general_of` exactly so `ladder.rs` delegates to this function with zero change in behaviour.
pub fn ladder_parent(c: Concept) -> Option<Concept> {
    let entry = legend::get(c)?;
    if c == cn("Person") || c == cn("Place") || c == cn("Food") || c == cn("Tool") || c == cn("Thing") {
        return None;
    }
    match entry.class {
        Class::Person | Class::Trade => is_a(c, cn("Person")).then(|| cn("Person")),
        Class::Place => is_a(c, cn("Place")).then(|| cn("Place")),
        Class::Thing | Class::Material => {
            if !NON_LADDER_FOODS.contains(&c) && is_a(c, cn("Food")) {
                Some(cn("Food"))
            } else if is_a(c, cn("Tool")) {
                Some(cn("Tool"))
            } else if is_a(c, cn("Thing")) {
                Some(cn("Thing"))
            } else {
                None
            }
        }
        Class::Time => {
            let day = cn("Day");
            related(c, Rel::KindOf).contains(&day).then_some(day)
        }
        _ => None,
    }
}

/// Deterministic spreading-activation neighborhood of `c` up to `max_hops` (1..=3):
/// traverses outgoing `relations(x)` AND incoming `Rel::KindOf` (`inverse(x, Rel::KindOf)`, so `Food` reaches `Bread`, `Tool` reaches `Axe`, `Place` reaches `Inn`).
/// Returns `(concept, hop_distance, first_step_rel)` sorted by `(hop_distance, concept.0)`, deduplicated (keeping shortest hop), excluding `c` itself.
pub fn neighbors(c: Concept, max_hops: u8) -> Vec<(Concept, u8, Rel)> {
    let cap = max_hops.min(3);
    if cap == 0 || c.0 as usize >= CONCEPTS.len() {
        return Vec::new();
    }
    let mut visited = [0u64; 6];
    bitset_set(&mut visited, c.0 as usize);
    let mut out = Vec::new();
    let mut frontier: Vec<(Concept, Option<Rel>)> = vec![(c, None)];
    for hop in 1..=cap {
        let mut next: Vec<(Concept, Rel)> = Vec::new();
        for &(cur, first_rel) in &frontier {
            for &(rel, target) in relations(cur) {
                let idx = target.0 as usize;
                if idx < CONCEPTS.len() && !bitset_has(&visited, idx) {
                    next.push((target, first_rel.unwrap_or(rel)));
                }
            }
            for src in inverse(cur, Rel::KindOf) {
                let idx = src.0 as usize;
                if idx < CONCEPTS.len() && !bitset_has(&visited, idx) {
                    next.push((src, first_rel.unwrap_or(Rel::KindOf)));
                }
            }
        }
        next.sort_by_key(|&(target, first_rel)| (target.0, first_rel));
        next.dedup_by_key(|(target, _)| target.0);
        let mut next_frontier = Vec::with_capacity(next.len());
        for (target, first_rel) in next {
            bitset_set(&mut visited, target.0 as usize);
            out.push((target, hop, first_rel));
            next_frontier.push((target, Some(first_rel)));
        }
        if next_frontier.is_empty() {
            break;
        }
        frontier = next_frontier;
    }
    out.sort_by_key(|&(target, hop, _)| (hop, target.0));
    out
}

#[cfg(test)]
mod tests {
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
        const HOURS: [&str; 14] = [
            "Today", "Tomorrow", "Yesterday", "Morning", "Evening", "Night", "Noon",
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
            (Eng::Water, Eng::Thing), (Eng::Door, Eng::Thing), (Eng::Stone, Eng::Thing), (Eng::Rope, Eng::Thing),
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
        ];
        const LEX_NOUN_ROOTS: &[Eng] = &[
            Eng::Person, Eng::Thing, Eng::Day, Eng::Tomorrow, Eng::Today, Eng::Yesterday,
            Eng::Morning, Eng::Night, Eng::Evening, Eng::Week, Eng::Noon,
            Eng::Spring, Eng::Summer, Eng::Autumn, Eng::Winter, Eng::Earlier,
            Eng::Monday, Eng::Tuesday, Eng::Wednesday, Eng::Thursday, Eng::Friday, Eng::Saturday, Eng::Sunday,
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
}
