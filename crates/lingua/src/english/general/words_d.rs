//! The words of the general table, group `words_d`: classes `irregular verb` to `danger adjective` in the order of [`super::CLASSES`].

use super::{Cat, Class, EConcept};

pub(super) const IRREGULAR_VERB: Class = Class {
    name: "irregular verb",
    cat: Cat::Verb,
    concept: "Do",
    reading: Some(EConcept::Do),
    plain: &[
    ],
    own: &[
        ("forgo", "Avoid", &["forwent", "forgone"]),
        ("smite", "Attack", &["smote", "smitten"]),
        ("spill", "Ruin", &["spilt", "spilt"]),
        ("lean", "Stay", &["leant", "leant"]),
        ("beseech", "Ask", &["besought", "besought"]),
        ("bereave", "Ruin", &["bereft", "bereft"]),
        ("sling", "Give", &["slung", "slung"]),
        ("forbear", "Avoid", &["forbore", "forborne"]),
        ("forswear", "Promise", &["forswore", "forsworn"]),
        ("overhang", "Stay", &["overhung", "overhung"]),
        ("rewind", "Make", &["rewound", "rewound"]),
        ("unbind", "Make", &["unbound", "unbound"]),
        ("bestride", "Go", &["bestrode", "bestridden"]),
    ],
};

pub(super) const SIZE_ADJECTIVE: Class = Class {
    name: "size adjective",
    cat: Cat::Adj,
    concept: "Big",
    reading: None,
    plain: &[
        "vast", "immense", "enormous", "massive", "giant", "gigantic", "colossal", "bulky",
        "hefty", "stout", "sturdy", "chunky", "broad", "spacious", "roomy",
    ],
    own: &[
        ("minute", "Small", &[]),
        ("microscopic", "Small", &[]),
        ("petite", "Small", &[]),
        ("slight", "Small", &[]),
        ("slender", "Small", &[]),
        ("scrawny", "Small", &[]),
        ("meagre", "Small", &[]),
        ("compact", "Small", &[]),
        ("dainty", "Small", &[]),
    ],
};

pub(super) const SHAPE_ADJECTIVE: Class = Class {
    name: "shape adjective",
    cat: Cat::Adj,
    concept: "Thing",
    reading: None,
    plain: &[
        "curved", "bent", "crooked", "twisted", "straight", "level", "angular", "oval",
        "circular", "rounded",
    ],
    own: &[
    ],
};

pub(super) const COLOUR_ADJECTIVE: Class = Class {
    name: "colour adjective",
    cat: Cat::Adj,
    concept: "Fine",
    reading: None,
    plain: &[
        "pale", "vivid", "dim", "golden", "silver", "brown", "grey", "gray",
        "pink", "purple", "orange", "yellow", "violet", "scarlet", "crimson", "navy",
        "amber", "ochre", "tan",
    ],
    own: &[
    ],
};

pub(super) const TASTE_ADJECTIVE: Class = Class {
    name: "taste adjective",
    cat: Cat::Adj,
    concept: "Good",
    reading: None,
    plain: &[
        "spicy", "tangy", "bland", "mild", "savoury", "tart", "juicy", "stodgy",
        "sugary",
    ],
    own: &[
    ],
};

pub(super) const TEMPERATURE_ADJECTIVE: Class = Class {
    name: "temperature adjective",
    cat: Cat::Adj,
    concept: "Hot",
    reading: None,
    plain: &[
        "boiling", "scalding", "sultry", "steaming", "baking",
    ],
    own: &[
        ("freezing", "Cold", &[]),
        ("icy", "Cold", &[]),
        ("chilly", "Cold", &[]),
        ("frozen", "Cold", &[]),
        ("lukewarm", "Warm", &[]),
        ("tepid", "Warm", &[]),
    ],
};

pub(super) const SOUND_ADJECTIVE: Class = Class {
    name: "sound adjective",
    cat: Cat::Adj,
    concept: "Loud",
    reading: None,
    plain: &[
        "booming", "ringing", "deafening",
    ],
    own: &[
        ("silent", "Quiet", &[]),
        ("hushed", "Quiet", &[]),
        ("muffled", "Quiet", &[]),
        ("faint", "Quiet", &[]),
        ("shrill", "Loud", &[]),
        ("harsh", "Loud", &[]),
    ],
};

pub(super) const TOUCH_AND_SMELL_ADJECTIVE: Class = Class {
    name: "touch and smell adjective",
    cat: Cat::Adj,
    concept: "Dirty",
    reading: None,
    plain: &[
        "stinky", "smelly", "musty", "rancid", "slippery", "sticky", "greasy", "oily",
        "damp", "moist", "soggy", "sodden", "slimy", "prickly", "fluffy", "furry",
        "woolly", "silky", "velvety", "bumpy", "lumpy", "mouldy",
    ],
    own: &[
    ],
};

pub(super) const AGE_ADJECTIVE: Class = Class {
    name: "age adjective",
    cat: Cat::Adj,
    concept: "Old",
    reading: None,
    plain: &[
        "ancient", "antique", "aged", "elderly", "mature", "juvenile", "weathered", "worn",
        "shabby", "tattered", "threadbare", "faded",
    ],
    own: &[
        ("modern", "New", &[]),
        ("recent", "New", &[]),
        ("adult", "Young", &[]),
    ],
};

pub(super) const SPEED_ADJECTIVE: Class = Class {
    name: "speed adjective",
    cat: Cat::Adj,
    concept: "Busy",
    reading: None,
    plain: &[
        "swift", "rapid", "quick", "brisk", "speedy", "hasty",
    ],
    own: &[
        ("sluggish", "Quiet", &[]),
        ("leisurely", "Quiet", &[]),
        ("instant", "Early", &[]),
        ("prompt", "Early", &[]),
        ("punctual", "Early", &[]),
        ("tardy", "Late", &[]),
        ("belated", "Late", &[]),
    ],
};

pub(super) const STRENGTH_ADJECTIVE: Class = Class {
    name: "strength adjective",
    cat: Cat::Adj,
    concept: "Fine",
    reading: None,
    plain: &[
        "mighty", "powerful", "tough", "robust", "solid",
    ],
    own: &[
        ("frail", "Bad", &[]),
        ("feeble", "Bad", &[]),
        ("fragile", "Broken", &[]),
        ("delicate", "Broken", &[]),
        ("brittle", "Broken", &[]),
    ],
};

pub(super) const KIND_CHARACTER_ADJECTIVE: Class = Class {
    name: "kind character adjective",
    cat: Cat::Adj,
    concept: "Kind",
    reading: None,
    plain: &[
        "generous", "cheerful", "patient", "loyal", "faithful", "trustworthy",
    ],
    own: &[
    ],
};

pub(super) const HARD_CHARACTER_ADJECTIVE: Class = Class {
    name: "hard character adjective",
    cat: Cat::Adj,
    concept: "Bad",
    reading: None,
    plain: &[
        "stingy", "greedy", "wicked", "evil", "vile", "cheeky", "impolite", "jealous",
        "envious", "vain", "cunning", "crafty", "grumpy", "gloomy",
    ],
    own: &[
        ("diligent", "Good", &[]),
        ("eager", "Good", &[]),
        ("keen", "Good", &[]),
        ("reluctant", "Afraid", &[]),
        ("impatient", "Afraid", &[]),
        ("anxious", "Afraid", &[]),
        ("bold", "Afraid", &[]),
        ("timid", "Afraid", &[]),
        ("cowardly", "Afraid", &[]),
        ("modest", "Quiet", &[]),
        ("gallant", "Honest", &[]),
        ("noble", "Honest", &[]),
        ("shrewd", "Fine", &[]),
    ],
};

pub(super) const MOOD_ADJECTIVE: Class = Class {
    name: "mood adjective",
    cat: Cat::Adj,
    concept: "Happy",
    reading: None,
    plain: &[
        "joyful", "delighted", "thrilled", "pleased", "content",
    ],
    own: &[
        ("miserable", "Sad", &[]),
        ("upset", "Sad", &[]),
        ("worried", "Afraid", &[]),
        ("scared", "Afraid", &[]),
        ("terrified", "Afraid", &[]),
        ("alarmed", "Afraid", &[]),
        ("nervous", "Afraid", &[]),
        ("annoyed", "Angry", &[]),
        ("furious", "Angry", &[]),
        ("irritated", "Angry", &[]),
        ("bored", "Tired", &[]),
    ],
};

pub(super) const HEALTH_ADJECTIVE: Class = Class {
    name: "health adjective",
    cat: Cat::Adj,
    concept: "Fine",
    reading: None,
    plain: &[
        "healthy", "hale", "able", "skilled", "gifted", "capable",
    ],
    own: &[
        ("unwell", "Ill", &[]),
        ("poorly", "Ill", &[]),
        ("sore", "Ill", &[]),
        ("dizzy", "Ill", &[]),
        ("injured", "Broken", &[]),
        ("wounded", "Broken", &[]),
        ("bruised", "Broken", &[]),
    ],
};

pub(super) const MONEY_ADJECTIVE: Class = Class {
    name: "money adjective",
    cat: Cat::Adj,
    concept: "Rich",
    reading: None,
    plain: &[
        "wealthy", "affluent", "prosperous", "plentiful", "abundant",
    ],
    own: &[
        ("broke", "Poor", &[]),
        ("needy", "Poor", &[]),
        ("scarce", "Poor", &[]),
        ("costly", "Dear", &[]),
        ("pricey", "Dear", &[]),
        ("inexpensive", "Cheap", &[]),
        ("bargain", "Cheap", &[]),
    ],
};

pub(super) const DISTANCE_ADJECTIVE: Class = Class {
    name: "distance adjective",
    cat: Cat::Adj,
    concept: "Far",
    reading: None,
    plain: &[
        "distant", "remote", "faraway",
    ],
    own: &[
        ("close", "Near", &[]),
        ("adjacent", "Near", &[]),
        ("neighbouring", "Near", &[]),
    ],
};

pub(super) const TIME_ADJECTIVE: Class = Class {
    name: "time adjective",
    cat: Cat::Adj,
    concept: "New",
    reading: None,
    plain: &[
        "current", "future",
    ],
    own: &[
        ("former", "Old", &[]),
        ("previous", "Old", &[]),
        ("eternal", "Old", &[]),
    ],
};

pub(super) const TRUTH_ADJECTIVE: Class = Class {
    name: "truth adjective",
    cat: Cat::Adj,
    concept: "Fine",
    reading: None,
    plain: &[
        "real", "actual", "genuine", "accurate", "exact", "correct",
    ],
    own: &[
        ("wrong", "Bad", &[]),
        ("mistaken", "Bad", &[]),
        ("untrue", "Bad", &[]),
        ("doubtful", "Bad", &[]),
        ("probable", "Fine", &[]),
        ("likely", "Fine", &[]),
    ],
};

pub(super) const USEFULNESS_ADJECTIVE: Class = Class {
    name: "usefulness adjective",
    cat: Cat::Adj,
    concept: "Good",
    reading: None,
    plain: &[
        "useful", "helpful", "valuable", "necessary", "vital",
    ],
    own: &[
        ("useless", "Bad", &[]),
        ("worthless", "Bad", &[]),
        ("incompetent", "Bad", &[]),
        ("clumsy", "Bad", &[]),
        ("urgent", "Busy", &[]),
    ],
};

pub(super) const APPEARANCE_ADJECTIVE: Class = Class {
    name: "appearance adjective",
    cat: Cat::Adj,
    concept: "Clean",
    reading: None,
    plain: &[
        "shiny", "glossy", "gleaming", "tidy", "neat", "spotless",
    ],
    own: &[
        ("messy", "Dirty", &[]),
        ("untidy", "Dirty", &[]),
        ("filthy", "Dirty", &[]),
        ("grubby", "Dirty", &[]),
        ("grimy", "Dirty", &[]),
        ("muddy", "Dirty", &[]),
        ("dull", "Dirty", &[]),
        ("plain", "Bad", &[]),
    ],
};

pub(super) const STATE_ADJECTIVE: Class = Class {
    name: "state adjective",
    cat: Cat::Adj,
    concept: "Shut",
    reading: None,
    plain: &[
        "sealed", "locked",
    ],
    own: &[
        ("open", "Free", &[]),
        ("vacant", "Empty", &[]),
        ("occupied", "Full", &[]),
        ("crowded", "Full", &[]),
        ("packed", "Full", &[]),
    ],
};

pub(super) const DANGER_ADJECTIVE: Class = Class {
    name: "danger adjective",
    cat: Cat::Adj,
    concept: "Dangerous",
    reading: None,
    plain: &[
        "risky", "hazardous", "deadly", "harmful",
    ],
    own: &[
        ("secure", "Safe", &[]),
        ("protected", "Safe", &[]),
        ("sheltered", "Safe", &[]),
    ],
};
