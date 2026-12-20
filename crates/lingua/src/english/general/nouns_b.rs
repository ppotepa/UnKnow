//! The words of the general table, group `nouns_b`: classes `predator noun` to `money noun` in the order of [`super::CLASSES`].

use super::{Cat, Class, EConcept};

pub(super) const PREDATOR_NOUN: Class = Class {
    name: "predator noun",
    cat: Cat::Noun,
    concept: "Wolf",
    reading: Some(EConcept::Thing),
    plain: &[
        "fox", "lion", "tiger", "lynx", "jackal", "hyena", "wildcat", "panther",
        "leopard", "badger", "otter", "weasel", "stoat", "ferret", "mink", "polecat",
        "marten", "wolverine", "cougar", "jaguar",
    ],
    own: &[
    ],
};

pub(super) const DEER_NOUN: Class = Class {
    name: "deer noun",
    cat: Cat::Noun,
    concept: "Deer",
    reading: Some(EConcept::Thing),
    plain: &[
        "stag", "doe", "hind", "hare", "rabbit", "fawn", "buck", "reindeer",
        "antelope", "gazelle", "caribou",
    ],
    own: &[
        ("moose", "Deer", &["moose"]),
        ("elk", "Deer", &["elk"]),
    ],
};

pub(super) const FARM_STOCK_NOUN: Class = Class {
    name: "farm stock noun",
    cat: Cat::Noun,
    concept: "Boar",
    reading: Some(EConcept::Thing),
    plain: &[
        "bull", "heifer", "goat", "piglet", "sow", "donkey", "mule", "pony",
        "foal", "colt", "filly", "mare", "stallion", "ram", "ewe", "puppy",
        "kitten", "hound", "mastiff", "terrier", "collie", "spaniel",
    ],
    own: &[
        ("bison", "Boar", &["bison"]),
        ("swine", "Boar", &["swine"]),
    ],
};

pub(super) const BIRD_NOUN: Class = Class {
    name: "bird noun",
    cat: Cat::Noun,
    concept: "Thing",
    reading: Some(EConcept::Thing),
    plain: &[
        "crow", "raven", "rook", "magpie", "pigeon", "dove", "sparrow", "finch",
        "robin", "swallow", "starling", "lark", "thrush", "blackbird", "swan", "heron",
        "stork", "eagle", "hawk", "falcon", "kite", "vulture", "pheasant", "grouse",
        "partridge", "quail", "peacock", "owl", "woodpecker", "wren", "jay", "nightingale",
        "cuckoo", "plover", "gull", "tern", "cormorant", "pelican", "chick", "rooster",
        "cockerel", "turkey",
    ],
    own: &[
    ],
};

pub(super) const FISH_AND_SHELLFISH_NOUN: Class = Class {
    name: "fish and shellfish noun",
    cat: Cat::Noun,
    concept: "Thing",
    reading: Some(EConcept::Thing),
    plain: &[
        "herring", "mackerel", "carp", "perch", "minnow", "eel", "bream", "tench",
        "roach", "plaice", "haddock", "sardine", "anchovy", "crab", "lobster", "shrimp",
        "prawn", "oyster", "mussel", "clam", "scallop", "squid", "octopus", "snail",
        "slug", "jellyfish", "starfish",
    ],
    own: &[
        ("cod", "Thing", &["cod"]),
    ],
};

pub(super) const INSECT_NOUN: Class = Class {
    name: "insect noun",
    cat: Cat::Noun,
    concept: "Thing",
    reading: Some(EConcept::Thing),
    plain: &[
        "bee", "wasp", "ant", "beetle", "fly", "moth", "butterfly", "spider",
        "mosquito", "flea", "cricket", "grasshopper", "locust", "dragonfly", "ladybird", "caterpillar",
        "earwig", "worm", "maggot", "tick", "midge", "gnat", "hornet", "bumblebee",
    ],
    own: &[
    ],
};

pub(super) const REPTILE_NOUN: Class = Class {
    name: "reptile noun",
    cat: Cat::Noun,
    concept: "Thing",
    reading: Some(EConcept::Thing),
    plain: &[
        "snake", "lizard", "frog", "toad", "newt", "turtle", "tortoise", "salamander",
        "adder", "viper", "cobra", "gecko", "iguana", "crocodile", "alligator",
    ],
    own: &[
    ],
};

pub(super) const TREE_NOUN: Class = Class {
    name: "tree noun",
    cat: Cat::Noun,
    concept: "Tree",
    reading: Some(EConcept::Thing),
    plain: &[
        "oak", "elm", "birch", "pine", "willow", "beech", "maple", "poplar",
        "cedar", "holly", "yew", "hazel", "alder", "rowan", "aspen", "larch",
        "spruce", "fir", "sycamore", "cypress", "juniper", "hawthorn", "sapling", "stump",
        "branch", "bough", "twig", "root",
    ],
    own: &[
    ],
};

pub(super) const SHRUB_NOUN: Class = Class {
    name: "shrub noun",
    cat: Cat::Noun,
    concept: "Bush",
    reading: Some(EConcept::Thing),
    plain: &[
        "shrub", "bramble", "thorn", "gorse", "heather", "briar", "brier", "nettle",
        "fern", "ivy", "vine", "reed", "creeper",
    ],
    own: &[
    ],
};

pub(super) const FLOWER_NOUN: Class = Class {
    name: "flower noun",
    cat: Cat::Noun,
    concept: "Flower",
    reading: Some(EConcept::Thing),
    plain: &[
        "daisy", "tulip", "lily", "poppy", "violet", "bluebell", "primrose", "buttercup",
        "clover", "dandelion", "crocus", "iris", "orchid", "lavender", "marigold", "foxglove",
        "thistle",
    ],
    own: &[
    ],
};

pub(super) const GRASS_AND_GRAIN_NOUN: Class = Class {
    name: "grass and grain noun",
    cat: Cat::Noun,
    concept: "Grain",
    reading: Some(EConcept::Food),
    plain: &[
        "barley", "rye", "corn", "maize", "millet", "spelt", "straw", "bran",
        "chaff", "husk",
    ],
    own: &[
        ("grass", "Field", &[]),
        ("moss", "Field", &[]),
        ("sedge", "Field", &[]),
    ],
};

pub(super) const WOOD_NOUN: Class = Class {
    name: "wood noun",
    cat: Cat::Noun,
    concept: "Wood",
    reading: Some(EConcept::Thing),
    plain: &[
        "bark", "log", "post", "pole", "stick", "stake", "sawdust",
    ],
    own: &[
    ],
};

pub(super) const WEATHER_NOUN: Class = Class {
    name: "weather noun",
    cat: Cat::Noun,
    concept: "Weather",
    reading: Some(EConcept::Weather),
    plain: &[
        "fog", "mist", "frost", "breeze", "gale", "drought", "dew", "humidity",
        "lightning", "sunshine", "heatwave", "snowfall", "rainbow", "climate", "haze", "thaw",
    ],
    own: &[
    ],
};

pub(super) const RAIN_NOUN: Class = Class {
    name: "rain noun",
    cat: Cat::Noun,
    concept: "Rain",
    reading: Some(EConcept::Weather),
    plain: &[
        "hail", "sleet", "drizzle", "downpour", "shower", "rainfall", "snowflake",
    ],
    own: &[
    ],
};

pub(super) const WATER_NOUN: Class = Class {
    name: "water noun",
    cat: Cat::Noun,
    concept: "Water",
    reading: Some(EConcept::Water),
    plain: &[
        "puddle", "pond", "tide", "wave", "ocean", "bay", "cove", "inlet",
        "surf", "spray", "foam", "current",
    ],
    own: &[
    ],
};

pub(super) const RIVER_NOUN: Class = Class {
    name: "river noun",
    cat: Cat::Noun,
    concept: "River",
    reading: Some(EConcept::Place),
    plain: &[
        "stream", "creek", "brook", "waterfall", "rapids", "torrent", "channel", "canal",
        "ditch", "moat", "shore", "bank", "riverbank", "estuary",
    ],
    own: &[
    ],
};

pub(super) const MONTH_NOUN: Class = Class {
    name: "month noun",
    cat: Cat::Noun,
    concept: "Week",
    reading: Some(EConcept::Day),
    plain: &[
        "january", "february", "march", "april", "june", "july", "august", "september",
        "october", "november", "december",
    ],
    own: &[
    ],
};

pub(super) const PART_OF_THE_DAY_NOUN: Class = Class {
    name: "part of the day noun",
    cat: Cat::Noun,
    concept: "Day",
    reading: Some(EConcept::Day),
    plain: &[
        "moment", "instant", "second", "era", "epoch", "festival", "holiday", "celebration",
        "birthday", "anniversary", "afternoon",
    ],
    own: &[
        ("sunrise", "Morning", &[]),
        ("dusk", "Evening", &[]),
        ("twilight", "Evening", &[]),
        ("sunset", "Evening", &[]),
        ("midnight", "Night", &[]),
        ("midday", "Noon", &[]),
        ("fortnight", "Week", &[]),
        ("decade", "Week", &[]),
        ("century", "Week", &[]),
        ("term", "Week", &[]),
        ("spell", "Week", &[]),
    ],
};

pub(super) const FEELING_NOUN: Class = Class {
    name: "feeling noun",
    cat: Cat::Noun,
    concept: "Joy",
    reading: Some(EConcept::Joy),
    plain: &[
    ],
    own: &[
        ("envy", "Frustration", &[]),
        ("jealousy", "Suspicion", &[]),
        ("loneliness", "Sadness", &[]),
        ("grief", "Sadness", &[]),
        ("sorrow", "Sadness", &[]),
        ("despair", "Sadness", &[]),
        ("dread", "Fear", &[]),
        ("terror", "Fear", &[]),
        ("panic", "Fear", &[]),
        ("horror", "Fear", &[]),
        ("delight", "Joy", &[]),
        ("bliss", "Joy", &[]),
        ("happiness", "Joy", &[]),
        ("pleasure", "Joy", &[]),
        ("amusement", "Joy", &[]),
        ("embarrassment", "Shame", &[]),
        ("humiliation", "Shame", &[]),
        ("disgust", "Contempt", &[]),
        ("scorn", "Contempt", &[]),
        ("resentment", "Anger", &[]),
        ("rage", "Anger", &[]),
        ("fury", "Anger", &[]),
        ("irritation", "Frustration", &[]),
        ("annoyance", "Frustration", &[]),
        ("impatience", "Frustration", &[]),
        ("disappointment", "Frustration", &[]),
        ("regret", "Guilt", &[]),
        ("remorse", "Guilt", &[]),
        ("blame", "Guilt", &[]),
        ("doubt", "Suspicion", &[]),
        ("distrust", "Suspicion", &[]),
        ("unease", "Anxiety", &[]),
        ("worry", "Anxiety", &[]),
        ("nerves", "Anxiety", &[]),
        ("stress", "Anxiety", &[]),
        ("agitation", "Anxiety", &[]),
        ("enthusiasm", "Interest", &[]),
        ("excitement", "Interest", &[]),
        ("attention", "Interest", &[]),
        ("wonder", "Curiosity", &[]),
        ("longing", "Hope", &[]),
        ("faith", "Trust", &[]),
        ("confidence", "Trust", &[]),
        ("loyalty", "Trust", &[]),
        ("admiration", "Regard", &[]),
        ("respect", "Regard", &[]),
        ("devotion", "Liking", &[]),
        ("sympathy", "Liking", &[]),
        ("kindness", "Liking", &[]),
        ("tenderness", "Liking", &[]),
        ("affection", "Liking", &[]),
        ("fondness", "Liking", &[]),
        ("gratefulness", "Gratitude", &[]),
        ("shelter", "Safety", &[]),
        ("security", "Safety", &[]),
        ("protection", "Safety", &[]),
        ("thirst", "Hunger", &[]),
        ("appetite", "Hunger", &[]),
        ("company", "Belonging", &[]),
        ("friendship", "Belonging", &[]),
        ("repose", "Rest", &[]),
        ("sleep", "Rest", &[]),
    ],
};

pub(super) const BODY_NOUN: Class = Class {
    name: "body noun",
    cat: Cat::Noun,
    concept: "Thing",
    reading: Some(EConcept::Thing),
    plain: &[
        "ankle", "wrist", "elbow", "shoulder", "neck", "knee", "thigh", "hip",
        "spine", "rib", "skull", "jaw", "lip", "nose", "ear", "cheek",
        "chin", "brow", "forehead", "throat", "stomach", "belly", "navel", "gut",
        "lung", "liver", "kidney", "blood", "bone", "skin", "thumb", "finger",
        "knuckle", "heel", "toe", "hair", "beard", "moustache", "tongue", "muscle",
        "vein", "nerve", "brain", "eyelid", "eyebrow", "lash", "pulse", "breath",
        "sweat", "tear", "spit", "saliva", "sinew", "shin", "sole", "scalp",
        "waist", "groin", "buttock", "bottom",
    ],
    own: &[
    ],
};

pub(super) const ILLNESS_NOUN: Class = Class {
    name: "illness noun",
    cat: Cat::Noun,
    concept: "Illness",
    reading: Some(EConcept::Illness),
    plain: &[
        "fever", "cough", "flu", "rash", "sprain", "ache", "pain", "itch",
        "sore", "plague", "disease", "infection", "ailment", "malady", "cramp", "spasm",
        "dizziness", "nausea", "tumour", "measles", "pox", "gout", "asthma", "ulcer",
        "toothache", "headache", "chill", "boil", "blister",
    ],
    own: &[
    ],
};

pub(super) const TROUBLE_NOUN: Class = Class {
    name: "trouble noun",
    cat: Cat::Noun,
    concept: "Trouble",
    reading: Some(EConcept::Trouble),
    plain: &[
        "difficulty", "crime", "theft", "robbery", "murder", "violence", "feud",
        "dispute", "argument", "hardship", "misfortune", "disaster", "catastrophe", "calamity", "wound",
        "injury", "bruise", "scar", "burn", "wreck", "ruin", "defeat", "loss",
        "punishment", "sentence",
    ],
    own: &[
    ],
};

pub(super) const DANGER_NOUN: Class = Class {
    name: "danger noun",
    cat: Cat::Noun,
    concept: "Danger",
    reading: Some(EConcept::Danger),
    plain: &[
        "risk", "threat", "peril", "hazard", "raid", "siege", "invasion", "attack",
        "assault", "ambush", "menace", "bomb", "warning", "alarm", "monster", "beast",
        "villain", "thug", "bandit", "robber", "pirate", "outlaw", "criminal",
    ],
    own: &[
        ("demon", "Danger", &[]),
        ("devil", "Danger", &[]),
        ("heaven", "Place", &[]),
        ("hell", "Danger", &[]),
    ],
};

pub(super) const MISTAKE_NOUN: Class = Class {
    name: "mistake noun",
    cat: Cat::Noun,
    concept: "Mistake",
    reading: Some(EConcept::Mistake),
    plain: &[
        "error", "fault", "flaw", "blunder", "accident", "failure", "slip", "oversight",
        "omission", "mishap", "miscalculation", "lapse", "gaffe", "folly",
    ],
    own: &[
    ],
};

pub(super) const NEWS_NOUN: Class = Class {
    name: "news noun",
    cat: Cat::Noun,
    concept: "News",
    reading: Some(EConcept::Thing),
    plain: &[
        "report", "announcement", "gossip", "tale", "account", "statement", "bulletin", "proclamation",
        "herald", "joke", "decree", "edict", "verdict", "hearsay", "miracle",
        "omen",
    ],
    own: &[
    ],
};

pub(super) const LETTER_NOUN: Class = Class {
    name: "letter noun",
    cat: Cat::Noun,
    concept: "Letter",
    reading: Some(EConcept::Thing),
    plain: &[
        "message", "note", "memo", "postcard", "summons", "warrant", "invitation",
        "envelope",
    ],
    own: &[
    ],
};

pub(super) const PAPER_NOUN: Class = Class {
    name: "paper noun",
    cat: Cat::Noun,
    concept: "Paper",
    reading: Some(EConcept::Thing),
    plain: &[
        "newspaper", "pamphlet", "leaflet", "map", "page", "sheet", "parchment", "scroll",
        "card", "ticket",
    ],
    own: &[
    ],
};

pub(super) const BOOK_NOUN: Class = Class {
    name: "book noun",
    cat: Cat::Noun,
    concept: "Book",
    reading: Some(EConcept::Thing),
    plain: &[
        "ledger", "journal", "volume", "novel", "tome", "manual", "textbook", "catalogue",
        "almanac",
    ],
    own: &[
    ],
};

pub(super) const WRITING_TOOL_NOUN: Class = Class {
    name: "writing tool noun",
    cat: Cat::Noun,
    concept: "Tool",
    reading: Some(EConcept::Thing),
    plain: &[
        "pen", "quill", "pencil",
    ],
    own: &[
        ("inkpot", "Cup", &[]),
        ("diary", "Notebook", &[]),
        ("pad", "Notebook", &[]),
        ("sketchbook", "Notebook", &[]),
    ],
};

pub(super) const MONEY_NOUN: Class = Class {
    name: "money noun",
    cat: Cat::Noun,
    concept: "Coin",
    reading: Some(EConcept::Coin),
    plain: &[
        "penny", "shilling", "pound", "crown", "florin", "farthing", "groat", "ducat",
        "mark", "currency", "funds", "savings", "dowry", "budget",
    ],
    own: &[
        ("cash", "Coin", &["cash"]),
        ("change", "Coin", &["change"]),
        ("wealth", "Stores", &[]),
        ("fortune", "Stores", &[]),
        ("riches", "Stores", &[]),
        ("deposit", "Stores", &[]),
        ("cost", "Price", &[]),
        ("fee", "Price", &[]),
        ("fare", "Price", &[]),
        ("toll", "Price", &[]),
        ("bill", "Price", &[]),
        ("salary", "Price", &[]),
        ("duty", "Price", &[]),
        ("tariff", "Price", &[]),
        ("ransom", "Price", &[]),
        ("credit", "Price", &[]),
        ("loan", "Price", &[]),
    ],
};
