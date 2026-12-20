//! The words of the general table, group `verbs_a`: classes `motion verb` to `buying verb` in the order of [`super::CLASSES`].

use super::{Cat, Class, EConcept};

pub(super) const MOTION_VERB: Class = Class {
    name: "motion verb",
    cat: Cat::Verb,
    concept: "Go",
    reading: Some(EConcept::Go),
    plain: &[
        "stroll", "trot", "march", "dash", "sprint", "rush", "dart", "bolt",
        "scramble", "crawl", "wade", "paddle", "crouch", "tumble", "stumble", "trip",
        "limp", "hobble", "skip", "roam", "drift", "stray", "circle", "detour",
        "retreat", "advance", "descend", "ascend", "dive", "plunge", "leap", "hop",
        "vault", "hike", "trek", "commute", "tour", "cruise", "pace", "saunter",
        "amble", "tramp", "plod", "shuffle", "sneak", "tiptoe", "slink", "prowl",
        "lurk", "pounce", "scurry", "scamper", "hurtle", "zoom", "jog", "gallop",
        "canter", "trudge", "stagger", "lurch", "wobble", "sway", "bustle", "flock",
        "stream", "flow", "navigate", "steer", "escort", "accompany", "shadow", "trail",
        "tail", "pursue",
    ],
    own: &[
    ],
};

pub(super) const TRANSFER_VERB: Class = Class {
    name: "transfer verb",
    cat: Cat::Verb,
    concept: "Give",
    reading: Some(EConcept::Give),
    plain: &[
        "bestow", "present", "entrust", "issue", "distribute", "dispense", "dole", "allot",
        "allocate", "assign", "award", "endow", "provide", "furnish", "equip", "outfit",
        "gift", "bequeath", "relinquish", "surrender", "yield", "cede", "forward", "ship",
        "dispatch", "consign", "remit", "submit", "contribute",
    ],
    own: &[
    ],
};

pub(super) const TAKING_VERB: Class = Class {
    name: "taking verb",
    cat: Cat::Verb,
    concept: "Take",
    reading: Some(EConcept::Take),
    plain: &[
        "grab", "snatch", "seize", "clutch", "grasp", "pluck", "claim", "capture",
        "pinch", "nab", "snag", "gather", "acquire", "confiscate", "requisition", "commandeer",
        "appropriate", "retrieve", "recover", "reclaim", "regain", "haul", "scoop", "hook",
        "reel",
    ],
    own: &[
    ],
};

pub(super) const THEFT_VERB: Class = Class {
    name: "theft verb",
    cat: Cat::Verb,
    concept: "Steal",
    reading: Some(EConcept::Steal),
    plain: &[
        "pilfer", "filch", "nick", "swipe", "loot", "plunder", "poach", "embezzle",
        "shoplift", "smuggle", "pocket", "rustle", "burgle", "mug", "pickpocket", "hijack",
        "purloin", "snaffle", "rob",
    ],
    own: &[
        ("steal", "", &["stole", "stolen"]),
    ],
};

pub(super) const ATTACK_VERB: Class = Class {
    name: "attack verb",
    cat: Cat::Verb,
    concept: "Attack",
    reading: Some(EConcept::Do),
    plain: &[
        "attack", "punch", "slap", "stab", "slash", "wound", "injure", "bruise",
        "batter", "bash", "thump", "whack", "smack", "pummel", "lash", "raid",
        "assault", "storm", "besiege", "invade", "bombard", "cudgel", "club", "clobber",
        "thrash", "flog", "whip", "maul", "mangle", "gore", "claw", "bludgeon",
        "pelt", "ram", "sack", "overrun", "hack", "gash", "lacerate", "maim",
        "cripple", "trample", "ambush",
    ],
    own: &[
        ("hit", "", &["hit", "hit"]),
    ],
};

pub(super) const KILLING_VERB: Class = Class {
    name: "killing verb",
    cat: Cat::Verb,
    concept: "Kill",
    reading: Some(EConcept::Do),
    plain: &[
        "murder", "execute", "behead", "poison", "drown", "strangle", "suffocate", "massacre",
        "slaughter", "butcher", "assassinate", "electrocute", "decapitate", "lynch", "eliminate", "exterminate",
        "cull", "smother", "choke", "asphyxiate",
    ],
    own: &[
    ],
};

pub(super) const DAMAGE_VERB: Class = Class {
    name: "damage verb",
    cat: Cat::Verb,
    concept: "Ruin",
    reading: Some(EConcept::Do),
    plain: &[
        "damage", "wreck", "destroy", "smash", "shatter", "crush", "vandalise", "deface",
        "scratch", "scar", "dent", "sabotage", "corrupt", "mar", "blemish", "gouge",
        "chip", "crack", "snap", "splinter", "fracture", "rip", "shred", "tatter",
    ],
    own: &[
        ("betray", "BreakPromise", &[]),
        ("cheat", "Lie", &[]),
        ("deceive", "Lie", &[]),
        ("harm", "", &[]),
    ],
};

pub(super) const FRIGHTENING_VERB: Class = Class {
    name: "frightening verb",
    cat: Cat::Verb,
    concept: "Frighten",
    reading: Some(EConcept::Do),
    plain: &[
        "terrify", "scare", "alarm", "startle", "unsettle", "threaten", "intimidate", "bully",
        "menace", "shock", "horrify", "petrify", "daunt", "unnerve", "spook", "dismay",
        "appal", "disturb", "haunt", "torment", "panic",
    ],
    own: &[
    ],
};

pub(super) const INSULTING_VERB: Class = Class {
    name: "insulting verb",
    cat: Cat::Verb,
    concept: "Insult",
    reading: Some(EConcept::Do),
    plain: &[
        "mock", "taunt", "tease", "jeer", "sneer", "scold", "curse", "abuse",
        "humiliate", "belittle", "slander", "libel", "lampoon", "ridicule", "deride", "scoff",
        "heckle", "goad", "rebuke", "reprimand", "chide", "berate", "upbraid", "admonish",
    ],
    own: &[
    ],
};

pub(super) const QUARRELLING_VERB: Class = Class {
    name: "quarrelling verb",
    cat: Cat::Verb,
    concept: "Quarrel",
    reading: Some(EConcept::Do),
    plain: &[
        "bicker", "squabble", "feud", "row", "clash", "dispute", "brawl", "wrangle",
        "scuffle", "spar", "contend", "disagree", "tussle", "scrap", "skirmish", "grapple",
        "quibble",
    ],
    own: &[
    ],
};

pub(super) const SPEAKING_VERB: Class = Class {
    name: "speaking verb",
    cat: Cat::Verb,
    concept: "Say",
    reading: Some(EConcept::Say),
    plain: &[
        "mumble", "murmur", "mutter", "sigh", "grumble", "chant", "gasp", "hiss",
        "growl", "roar", "bellow", "yell", "scream", "shriek", "howl", "bark",
        "sob", "babble", "stammer", "stutter", "drawl", "recite", "declare", "state",
        "remark", "comment", "add", "respond", "retort", "exclaim", "groan",
        "whine", "moan", "warble", "chirp", "croon", "chat", "converse", "prattle",
        "boast", "brag", "jest", "quip",
    ],
    own: &[
    ],
};

pub(super) const TELLING_VERB: Class = Class {
    name: "telling verb",
    cat: Cat::Verb,
    concept: "Tell",
    reading: Some(EConcept::Tell),
    plain: &[
        "inform", "notify", "brief", "advise", "instruct", "confide", "relate", "recount",
        "narrate", "disclose", "confess", "admit", "reveal", "proclaim", "divulge", "impart",
        "communicate", "convey",
    ],
    own: &[
    ],
};

pub(super) const ASKING_VERB: Class = Class {
    name: "asking verb",
    cat: Cat::Verb,
    concept: "Ask",
    reading: Some(EConcept::Ask),
    plain: &[
        "question", "quiz", "query", "interrogate", "request", "petition", "implore", "demand",
        "plead", "consult", "enquire", "solicit", "appeal", "entreat", "summon", "pray",
    ],
    own: &[
    ],
};

pub(super) const PERCEPTION_VERB: Class = Class {
    name: "perception verb",
    cat: Cat::Verb,
    concept: "See",
    reading: Some(EConcept::See),
    plain: &[
        "glance", "gaze", "stare", "peer", "peek", "glimpse", "spot", "sight",
        "view", "witness", "eye", "survey", "scan", "ogle", "squint", "leer",
        "discern", "distinguish", "descry", "spy", "espy", "observe",
    ],
    own: &[
    ],
};

pub(super) const LEARNING_VERB: Class = Class {
    name: "learning verb",
    cat: Cat::Verb,
    concept: "Learn",
    reading: Some(EConcept::Know),
    plain: &[
        "master", "practise", "absorb", "fathom", "research", "train", "drill", "rehearse",
        "revise",
    ],
    own: &[
    ],
};

pub(super) const KNOWING_VERB: Class = Class {
    name: "knowing verb",
    cat: Cat::Verb,
    concept: "Know",
    reading: Some(EConcept::Know),
    plain: &[
        "suspect", "reckon", "presume", "assume", "infer", "conclude", "deduce", "identify",
        "acknowledge", "comprehend",
    ],
    own: &[
    ],
};

pub(super) const REMEMBERING_VERB: Class = Class {
    name: "remembering verb",
    cat: Cat::Verb,
    concept: "Remember",
    reading: Some(EConcept::Know),
    plain: &[
        "recall", "memorise", "recollect", "commemorate", "reminisce", "retain", "record",
    ],
    own: &[
    ],
};

pub(super) const BELIEVING_VERB: Class = Class {
    name: "believing verb",
    cat: Cat::Verb,
    concept: "Believe",
    reading: Some(EConcept::Know),
    plain: &[
        "ponder", "reflect", "muse", "contemplate", "meditate", "speculate", "deem", "judge",
        "credit", "theorise", "hypothesise",
    ],
    own: &[
    ],
};

pub(super) const FEELING_VERB: Class = Class {
    name: "feeling verb",
    cat: Cat::Verb,
    concept: "Feel",
    reading: Some(EConcept::Do),
    plain: &[
        "adore", "cherish", "dread", "despise", "loathe", "resent", "pity", "mourn",
        "grieve", "regret", "idolise", "treasure", "value", "prize", "esteem", "sympathise",
        "empathise", "relish", "savour", "detest", "abhor", "despair", "agonise", "fret",
        "brood", "sulk",
    ],
    own: &[
    ],
};

pub(super) const WANTING_VERB: Class = Class {
    name: "wanting verb",
    cat: Cat::Verb,
    concept: "Want",
    reading: Some(EConcept::Want),
    plain: &[
        "wish", "desire", "covet", "hanker", "aspire", "fancy", "itch", "yearn",
        "crave", "long", "pine",
    ],
    own: &[
    ],
};

pub(super) const EATING_VERB: Class = Class {
    name: "eating verb",
    cat: Cat::Verb,
    concept: "Eat",
    reading: Some(EConcept::Eat),
    plain: &[
        "sip", "gulp", "munch", "chew", "nibble", "devour", "feast", "dine",
        "snack", "nosh", "graze", "gorge", "lick", "slurp", "chomp", "consume",
        "sup", "quaff", "guzzle", "swig", "sample", "breakfast", "lunch",
    ],
    own: &[
    ],
};

pub(super) const SLEEPING_VERB: Class = Class {
    name: "sleeping verb",
    cat: Cat::Verb,
    concept: "Sleep",
    reading: Some(EConcept::Sleep),
    plain: &[
        "doze", "nap", "snooze", "slumber", "drowse", "lounge", "recline", "relax",
        "hibernate",
    ],
    own: &[
    ],
};

pub(super) const MAKING_VERB: Class = Class {
    name: "making verb",
    cat: Cat::Verb,
    concept: "Make",
    reading: Some(EConcept::Make),
    plain: &[
        "knead", "roast", "fry", "boil", "grill", "simmer", "toast", "mash",
        "grate", "whisk", "stir", "mix", "blend", "pour", "bottle", "pickle",
        "craft", "forge", "shape", "mould", "whittle", "polish", "sand", "varnish",
        "glaze", "glue", "weld", "solder", "smoke", "cure", "ferment", "distil",
        "churn", "ladle", "season", "sweeten", "infuse", "steep", "soak", "marinate",
        "stuff", "dye", "tan", "strain", "engrave",
    ],
    own: &[
    ],
};

pub(super) const CUTTING_VERB: Class = Class {
    name: "cutting verb",
    cat: Cat::Verb,
    concept: "Cut",
    reading: Some(EConcept::Cut),
    plain: &[
        "slice", "dice", "trim", "prune", "clip", "snip", "sever", "lop",
        "mince", "shave", "sharpen", "file", "notch",
    ],
    own: &[
    ],
};

pub(super) const BUILDING_VERB: Class = Class {
    name: "building verb",
    cat: Cat::Verb,
    concept: "Build",
    reading: Some(EConcept::Build),
    plain: &[
        "construct", "erect", "assemble", "frame", "roof", "tile", "thatch", "pave",
        "plaster", "patch", "restore", "renovate", "extend", "reinforce", "fortify", "establish",
        "install", "fit", "mount", "nail", "screw", "hinge", "rivet", "staple",
    ],
    own: &[
    ],
};

pub(super) const FARMING_VERB: Class = Class {
    name: "farming verb",
    cat: Cat::Verb,
    concept: "Labour",
    reading: Some(EConcept::WorkV),
    plain: &[
        "reap", "thresh", "glean", "hoe", "weed", "graft", "fertilise", "irrigate",
        "mulch", "rake", "plough", "till", "tend", "nurture", "milk", "husk",
        "winnow", "sift", "forage", "scythe", "bale", "stack",
    ],
    own: &[
    ],
};

pub(super) const SELLING_VERB: Class = Class {
    name: "selling verb",
    cat: Cat::Verb,
    concept: "Sell",
    reading: Some(EConcept::Sell),
    plain: &[
        "barter", "peddle", "hawk", "vend", "auction", "retail", "wholesale", "export",
        "haggle",
    ],
    own: &[
    ],
};

pub(super) const BUYING_VERB: Class = Class {
    name: "buying verb",
    cat: Cat::Verb,
    concept: "Buy",
    reading: Some(EConcept::Buy),
    plain: &[
        "shop", "procure", "import", "invest", "subscribe",
    ],
    own: &[
    ],
};
