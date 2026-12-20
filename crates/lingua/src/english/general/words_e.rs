//! The words of the general table, group `words_e`: classes `jewel noun` to `manner adverb` in the order of [`super::CLASSES`].

use super::{Cat, Class, EConcept};

pub(super) const JEWEL_NOUN: Class = Class {
    name: "jewel noun",
    cat: Cat::Noun,
    concept: "Thing",
    reading: Some(EConcept::Thing),
    plain: &[
        "gem", "jewel", "ring", "necklace", "bracelet", "brooch", "pendant", "beads",
        "pearl", "ruby", "emerald", "sapphire", "diamond", "sceptre",
    ],
    own: &[
    ],
};

pub(super) const FREQUENCY_ADVERB: Class = Class {
    name: "frequency adverb",
    cat: Cat::Adv,
    concept: "Often",
    reading: None,
    plain: &[
        "rarely", "seldom", "frequently", "sometimes", "occasionally", "normally", "typically",
    ],
    own: &[
    ],
};

pub(super) const TIME_ADVERB: Class = Class {
    name: "time adverb",
    cat: Cat::Adv,
    concept: "Day",
    reading: None,
    plain: &[
        "daily", "weekly", "yearly", "nightly", "hourly", "lately", "recently", "previously", "currently",
        "presently", "shortly", "later", "tonight", "earlier", "afterwards", "beforehand", "meanwhile",
        "subsequently",
    ],
    own: &[
    ],
};

pub(super) const DEGREE_ADVERB: Class = Class {
    name: "degree adverb",
    cat: Cat::Adv,
    concept: "Good",
    reading: None,
    plain: &[
        "barely", "hardly", "nearly", "fully", "partly", "entirely", "mostly", "mainly",
        "chiefly", "completely", "utterly", "somewhat", "extremely", "highly", "terribly", "awfully",
        "vastly", "hugely", "greatly",
    ],
    own: &[
    ],
};

pub(super) const LINKING_ADVERB: Class = Class {
    name: "linking adverb",
    cat: Cat::Adv,
    concept: "Fine",
    reading: None,
    plain: &[
        "however", "therefore", "thus", "hence", "nevertheless", "nonetheless", "otherwise", "moreover",
        "furthermore", "indeed", "actually", "anyway", "besides",
    ],
    own: &[
    ],
};

pub(super) const PLACE_ADVERB: Class = Class {
    name: "place adverb",
    cat: Cat::Adv,
    concept: "Place",
    reading: None,
    plain: &[
        "abroad", "ahead", "apart", "aside", "across", "around", "along", "underneath",
        "above", "below", "beneath", "beyond", "within", "without", "uphill", "downhill",
        "indoors", "outdoors", "westward", "eastward", "northward", "southward", "homeward", "backwards",
        "forwards", "sideways",
    ],
    own: &[
    ],
};

pub(super) const MANNER_ADVERB: Class = Class {
    name: "manner adverb",
    cat: Cat::Adv,
    concept: "Good",
    reading: None,
    plain: &[
        "loudly", "quietly", "softly", "gently", "roughly", "warmly", "coldly", "kindly",
        "fairly", "clearly", "plainly", "boldly", "bravely", "proudly", "happily", "sadly",
        "angrily", "calmly", "madly", "wildly", "greedily", "eagerly", "firmly", "lightly",
        "heavily", "closely", "tightly", "loosely", "sharply", "slightly", "nicely", "neatly",
    ],
    own: &[
    ],
};
