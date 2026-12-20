//! The words of the general table, group `verbs_b`: classes `paying verb` to `happening verb` in the order of [`super::CLASSES`].

use super::{Cat, Class, EConcept};

pub(super) const PAYING_VERB: Class = Class {
    name: "paying verb",
    cat: Cat::Verb,
    concept: "Pay",
    reading: Some(EConcept::Pay),
    plain: &[
        "bill", "fine", "tip", "invoice", "refund", "reimburse", "compensate",
        "remunerate", "reward", "afford", "squander", "waste", "deposit", "tithe", "levy",
    ],
    own: &[
    ],
};

pub(super) const PRICING_VERB: Class = Class {
    name: "pricing verb",
    cat: Cat::Verb,
    concept: "Cost",
    reading: Some(EConcept::Cost),
    plain: &[
        "price", "total", "quote",
    ],
    own: &[
    ],
};

pub(super) const LENDING_VERB: Class = Class {
    name: "lending verb",
    cat: Cat::Verb,
    concept: "Lend",
    reading: Some(EConcept::Lend),
    plain: &[
        "loan", "lease", "charter",
    ],
    own: &[
    ],
};

pub(super) const POSSESSING_VERB: Class = Class {
    name: "possessing verb",
    cat: Cat::Verb,
    concept: "Have",
    reading: Some(EConcept::Have),
    plain: &[
        "possess", "include", "comprise",
    ],
    own: &[
    ],
};

pub(super) const STORING_VERB: Class = Class {
    name: "storing verb",
    cat: Cat::Verb,
    concept: "Store",
    reading: Some(EConcept::Do),
    plain: &[
        "stock", "hoard", "stash", "cache", "bury", "stow", "archive", "bank",
        "pack", "pile", "heap",
    ],
    own: &[
    ],
};

pub(super) const STAYING_VERB: Class = Class {
    name: "staying verb",
    cat: Cat::Verb,
    concept: "Stay",
    reading: Some(EConcept::Stay),
    plain: &[
        "lodge", "camp", "linger", "loiter", "tarry", "pause", "halt",
        "idle", "sojourn", "bide", "procrastinate", "dally", "delay", "postpone",
    ],
    own: &[
    ],
};

pub(super) const LIVING_VERB: Class = Class {
    name: "living verb",
    cat: Cat::Verb,
    concept: "Live",
    reading: Some(EConcept::Live),
    plain: &[
        "inhabit", "occupy", "populate", "colonise", "squat", "subsist", "survive", "endure",
        "persist", "thrive", "flourish", "prosper", "breathe",
    ],
    own: &[
    ],
};

pub(super) const MEETING_VERB: Class = Class {
    name: "meeting verb",
    cat: Cat::Verb,
    concept: "Meet",
    reading: Some(EConcept::Meet),
    plain: &[
        "convene", "congregate", "rendezvous", "mingle", "socialise", "unite", "reunite", "encounter",
        "confront", "face", "date", "interview", "host", "court",
    ],
    own: &[
    ],
};

pub(super) const LEAVING_VERB: Class = Class {
    name: "leaving verb",
    cat: Cat::Verb,
    concept: "Leave",
    reading: Some(EConcept::Go),
    plain: &[
        "exit", "vacate", "abandon", "desert", "emigrate", "retire", "evacuate", "decamp",
    ],
    own: &[
    ],
};

pub(super) const ARRIVING_VERB: Class = Class {
    name: "arriving verb",
    cat: Cat::Verb,
    concept: "Arrive",
    reading: Some(EConcept::Come),
    plain: &[
        "land", "dock", "berth", "moor", "alight", "disembark", "dismount", "reappear",
    ],
    own: &[
    ],
};

pub(super) const AIDING_VERB: Class = Class {
    name: "aiding verb",
    cat: Cat::Verb,
    concept: "Aid",
    reading: Some(EConcept::HelpV),
    plain: &[
        "aid", "relieve", "rescue", "nurse", "comfort", "soothe", "treat", "bandage",
        "succour", "abet", "console",
    ],
    own: &[
    ],
};

pub(super) const SUPPORTING_VERB: Class = Class {
    name: "supporting verb",
    cat: Cat::Verb,
    concept: "Support",
    reading: Some(EConcept::Do),
    plain: &[
        "shelter", "protect", "defend", "shield", "champion", "sustain", "maintain",
        "endorse", "second", "encourage", "reassure",
    ],
    own: &[
    ],
};

pub(super) const HEATING_VERB: Class = Class {
    name: "heating verb",
    cat: Cat::Verb,
    concept: "Make",
    reading: Some(EConcept::Make),
    plain: &[
        "warm", "heat", "cool", "chill", "thaw", "singe", "scorch", "char",
        "smoulder", "reheat", "parch", "sear",
    ],
    own: &[
    ],
};

pub(super) const CLEANING_VERB: Class = Class {
    name: "cleaning verb",
    cat: Cat::Verb,
    concept: "Make",
    reading: Some(EConcept::Make),
    plain: &[
        "scrub", "scour", "rinse", "dust", "mop", "hose", "brush", "launder",
        "sluice", "flush", "sponge", "bleach", "disinfect", "sanitise",
    ],
    own: &[
    ],
};

pub(super) const CLOTHING_VERB: Class = Class {
    name: "clothing verb",
    cat: Cat::Verb,
    concept: "Make",
    reading: Some(EConcept::Make),
    plain: &[
        "dress", "undress", "button", "unbutton", "zip", "hem", "stitch", "knit",
        "darn", "embroider", "don", "doff", "lace", "buckle", "wrap",
    ],
    own: &[
    ],
};

pub(super) const WRITING_VERB: Class = Class {
    name: "writing verb",
    cat: Cat::Verb,
    concept: "Say",
    reading: Some(EConcept::Say),
    plain: &[
        "scribble", "jot", "sign", "copy", "type", "transcribe", "inscribe", "scrawl",
        "draft", "publish", "translate", "summarise", "underline",
    ],
    own: &[
    ],
};

pub(super) const HONOURING_VERB: Class = Class {
    name: "honouring verb",
    cat: Cat::Verb,
    concept: "Do",
    reading: Some(EConcept::Do),
    plain: &[
        "honour", "revere", "celebrate", "applaud", "bow", "curtsy", "salute", "bless",
        "worship",
    ],
    own: &[
    ],
};

pub(super) const PROMISING_VERB: Class = Class {
    name: "promising verb",
    cat: Cat::Verb,
    concept: "Promise",
    reading: Some(EConcept::Promise),
    plain: &[
        "pledge", "vow", "guarantee", "commit", "consent", "accede", "concur", "dedicate",
        "assure", "warrant",
    ],
    own: &[
    ],
};

pub(super) const REFUSING_VERB: Class = Class {
    name: "refusing verb",
    cat: Cat::Verb,
    concept: "Avoid",
    reading: Some(EConcept::Do),
    plain: &[
        "deny", "reject", "decline", "dismiss", "veto", "block", "oppose", "object",
        "protest", "resist", "refute", "rebuff", "spurn", "snub",
    ],
    own: &[
    ],
};

pub(super) const CONCEALING_VERB: Class = Class {
    name: "concealing verb",
    cat: Cat::Verb,
    concept: "Store",
    reading: Some(EConcept::Do),
    plain: &[
        "conceal", "camouflage", "mask", "disguise", "shroud", "cloak", "veil", "obscure",
    ],
    own: &[
    ],
};

pub(super) const SEARCHING_VERB: Class = Class {
    name: "searching verb",
    cat: Cat::Verb,
    concept: "Look",
    reading: Some(EConcept::Look),
    plain: &[
        "search", "rummage", "comb", "explore", "browse", "pry", "grope",
    ],
    own: &[
    ],
};

pub(super) const EXAMINING_VERB: Class = Class {
    name: "examining verb",
    cat: Cat::Verb,
    concept: "Examine",
    reading: Some(EConcept::Look),
    plain: &[
        "inspect", "investigate", "analyse", "assess", "test", "check", "verify", "review",
        "evaluate", "audit", "monitor", "scrutinise", "appraise", "vet", "probe",
    ],
    own: &[
    ],
};

pub(super) const FINDING_VERB: Class = Class {
    name: "finding verb",
    cat: Cat::Verb,
    concept: "Find",
    reading: Some(EConcept::Find),
    plain: &[
        "locate", "discover", "uncover", "trace", "detect", "pinpoint", "unearth", "track",
    ],
    own: &[
    ],
};

pub(super) const HUNTING_VERB: Class = Class {
    name: "hunting verb",
    cat: Cat::Verb,
    concept: "Hunt",
    reading: Some(EConcept::Do),
    plain: &[
        "stalk", "trap", "snare", "net", "bait", "decoy", "spear", "harpoon",
        "lure", "corner", "corral",
    ],
    own: &[
    ],
};

pub(super) const PLAYING_VERB: Class = Class {
    name: "playing verb",
    cat: Cat::Verb,
    concept: "Do",
    reading: Some(EConcept::Do),
    plain: &[
        "play", "dance", "juggle", "gamble", "wrestle", "box", "fence", "joke",
        "romp", "frolic", "gambol", "cavort", "prank",
    ],
    own: &[
    ],
};

pub(super) const VEHICLE_VERB: Class = Class {
    name: "vehicle verb",
    cat: Cat::Verb,
    concept: "Go",
    reading: Some(EConcept::Go),
    plain: &[
        "cycle", "pedal", "skate", "ski", "toboggan", "punt", "raft", "glide",
        "taxi", "ferry", "shuttle",
    ],
    own: &[
    ],
};

pub(super) const CHANGING_VERB: Class = Class {
    name: "changing verb",
    cat: Cat::Verb,
    concept: "Make",
    reading: Some(EConcept::Make),
    plain: &[
        "alter", "adjust", "modify", "adapt", "transform", "convert", "reform", "reshape",
        "tweak", "upgrade", "update", "enlarge", "expand", "widen", "narrow", "lengthen",
        "shorten", "deepen", "toughen", "soften", "harden", "thicken", "thin", "straighten",
        "flatten", "smooth", "roughen", "tighten", "loosen", "weaken", "strengthen", "brighten",
        "darken", "dim", "correct", "edit",
    ],
    own: &[
    ],
};

pub(super) const BODY_VERB: Class = Class {
    name: "body verb",
    cat: Cat::Verb,
    concept: "Do",
    reading: Some(EConcept::Do),
    plain: &[
        "cough", "sneeze", "blink", "nod", "shrug", "wink", "wave", "frown",
        "grin", "chuckle", "giggle", "snore", "shiver", "shudder", "tremble", "blush",
        "faint", "stretch", "yawn", "pant", "wheeze", "sweat", "tickle", "wince",
        "grimace", "smirk", "hiccup", "burp", "belch", "sniff", "snort", "twitch",
        "flinch",
    ],
    own: &[
    ],
};

pub(super) const HAND_VERB: Class = Class {
    name: "hand verb",
    cat: Cat::Verb,
    concept: "Do",
    reading: Some(EConcept::Do),
    plain: &[
        "grip", "squeeze", "clasp", "tap", "pat", "stroke", "knock", "rap",
        "nudge", "poke", "prod", "shove", "elbow", "jab", "tug", "yank",
        "jerk", "wrench", "twist", "hurl", "toss", "lob", "chuck", "flick",
    ],
    own: &[
    ],
};

pub(super) const WEATHER_VERB: Class = Class {
    name: "weather verb",
    cat: Cat::Verb,
    concept: "Happen",
    reading: Some(EConcept::Do),
    plain: &[
        "drizzle", "thunder", "hail", "sleet", "gust", "flood", "snow", "rain",
    ],
    own: &[
    ],
};

pub(super) const HAPPENING_VERB: Class = Class {
    name: "happening verb",
    cat: Cat::Verb,
    concept: "Happen",
    reading: Some(EConcept::Do),
    plain: &[
        "occur", "befall", "transpire", "ensue", "emerge", "result", "chance", "unfold",
    ],
    own: &[
    ],
};
