//! General vocabulary (packet 5L7): about 3,000 lemmas with a part of speech, a class, the
//! nearest concept of the legend (`languages/mcl-legend.tsv`) and, for an irregular word, its forms as
//! 3L7 writes them (past and participle for a verb, plural for a noun, comparative and superlative
//! for an adjective).
//!
//! The reader looks a word up here after its own lexicon ([`super::lexicon`]), through [`after`],
//! and only for a word that lexicon does not know at all. A word known only by its class therefore
//! never breaks a reading: a noun or verb of the table takes its legend concept where the reader's
//! 115 concepts have a word for it, and otherwise the concept of its class. Adjectives and adverbs
//! are written and checked here; the reader does not take them yet (its quality path is in
//! `lexicon.rs`, outside this packet).
//!
//! The words are written class by class from the writer's own knowledge, with no outside list. A
//! lemma is written once: not in `lexicon.rs`, not among the 3L7 entries of `entry.rs`, except the
//! four harm verbs the packet names ([`EXEMPT`]), which the reader needs and 3L7 holds without a
//! reader concept.

use super::adapt::from_legend;
use super::lexicon::{self as lex, Form, Hit};
use super::morph::{self, AForm, Cat, Features, NForm, VForm};
use super::Concept as EConcept;
use crate::mcl::legend;

/// One class of words: a part of speech, the legend concept its words take by default, the
/// English concept the reader takes when a word's own legend concept has no English word, and
/// its words.
pub struct Class {
    /// The class's name for the reader of the table; the tests report it.
    #[allow(dead_code)]
    pub name: &'static str,
    pub cat: Cat,
    /// The legend concept of a word of the class with no nearer one (`languages/mcl-legend.tsv`).
    pub concept: &'static str,
    /// The concept the reader takes for a noun or verb of the class whose legend concept has no
    /// English word. `None` for adjectives and adverbs.
    pub reading: Option<EConcept>,
    /// Words that take the class's concept and whose forms follow the rules of `morph`.
    pub plain: &'static [&'static str],
    /// Words with a concept of their own (`""` for the class's) and their irregular forms: past
    /// and participle for a verb, the plurals for a noun (the lemma itself for a mass noun), the
    /// comparative and superlative for an adjective; none for a word that is regular.
    pub own: &'static [(&'static str, &'static str, &'static [&'static str])],
}

#[cfg(test)]
/// The harm verbs the packet names. 3L7 holds them in `entry.rs`, but the reader reads only
/// `lexicon.rs` and this table, so they are written here with their reader concepts.
/// Words written here and in the entries alike: the harm verbs, and `wish`, which the composer of `Op::Wishes` needs (6L1).
const EXEMPT: [&str; 5] = ["steal", "attack", "hit", "rob", "wish"];

/// The table, class by class.
pub const CLASSES: &[Class] = &[
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
        name: "remembering verb",
        cat: Cat::Verb,
        concept: "Remember",
        reading: Some(EConcept::Know),
        plain: &[
            "recall", "memorise", "recollect", "commemorate", "reminisce", "retain", "record",
        ],
        own: &[
        ],
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
        name: "buying verb",
        cat: Cat::Verb,
        concept: "Buy",
        reading: Some(EConcept::Buy),
        plain: &[
            "shop", "procure", "import", "invest", "subscribe",
        ],
        own: &[
        ],
    },
    Class {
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
    },
    Class {
        name: "pricing verb",
        cat: Cat::Verb,
        concept: "Cost",
        reading: Some(EConcept::Cost),
        plain: &[
            "price", "total", "quote",
        ],
        own: &[
        ],
    },
    Class {
        name: "lending verb",
        cat: Cat::Verb,
        concept: "Lend",
        reading: Some(EConcept::Lend),
        plain: &[
            "loan", "lease", "charter",
        ],
        own: &[
        ],
    },
    Class {
        name: "possessing verb",
        cat: Cat::Verb,
        concept: "Have",
        reading: Some(EConcept::Have),
        plain: &[
            "possess", "include", "comprise",
        ],
        own: &[
        ],
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
        name: "leaving verb",
        cat: Cat::Verb,
        concept: "Leave",
        reading: Some(EConcept::Go),
        plain: &[
            "exit", "vacate", "abandon", "desert", "emigrate", "retire", "evacuate", "decamp",
        ],
        own: &[
        ],
    },
    Class {
        name: "arriving verb",
        cat: Cat::Verb,
        concept: "Arrive",
        reading: Some(EConcept::Come),
        plain: &[
            "land", "dock", "berth", "moor", "alight", "disembark", "dismount", "reappear",
        ],
        own: &[
        ],
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
        name: "concealing verb",
        cat: Cat::Verb,
        concept: "Store",
        reading: Some(EConcept::Do),
        plain: &[
            "conceal", "camouflage", "mask", "disguise", "shroud", "cloak", "veil", "obscure",
        ],
        own: &[
        ],
    },
    Class {
        name: "searching verb",
        cat: Cat::Verb,
        concept: "Look",
        reading: Some(EConcept::Look),
        plain: &[
            "search", "rummage", "comb", "explore", "browse", "pry", "grope",
        ],
        own: &[
        ],
    },
    Class {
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
    },
    Class {
        name: "finding verb",
        cat: Cat::Verb,
        concept: "Find",
        reading: Some(EConcept::Find),
        plain: &[
            "locate", "discover", "uncover", "trace", "detect", "pinpoint", "unearth", "track",
        ],
        own: &[
        ],
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
        name: "weather verb",
        cat: Cat::Verb,
        concept: "Happen",
        reading: Some(EConcept::Do),
        plain: &[
            "drizzle", "thunder", "hail", "sleet", "gust", "flood", "snow", "rain",
        ],
        own: &[
        ],
    },
    Class {
        name: "happening verb",
        cat: Cat::Verb,
        concept: "Happen",
        reading: Some(EConcept::Do),
        plain: &[
            "occur", "befall", "transpire", "ensue", "emerge", "result", "chance", "unfold",
        ],
        own: &[
        ],
    },
    Class {
        name: "trade noun",
        cat: Cat::Noun,
        concept: "Keeper",
        reading: Some(EConcept::Person),
        plain: &[
            "miller", "mason", "butcher", "fisherman", "tanner", "dyer", "plumber", "hunter",
            "trapper", "herder", "gardener", "innkeeper", "brewer", "distiller", "boatman", "sailor",
            "netmaker", "ropemaker", "carter", "drover", "ferryman", "carrier", "porter", "courier",
            "messenger", "herbalist", "midwife", "barber", "surgeon", "physician", "apothecary", "healer",
        ],
        own: &[
            ("blacksmith", "Smith", &[]),
            ("goldsmith", "Smith", &[]),
            ("silversmith", "Smith", &[]),
            ("tinker", "Smith", &[]),
            ("farrier", "Smith", &[]),
            ("locksmith", "Smith", &[]),
            ("cutler", "Smith", &[]),
            ("joiner", "Carpenter", &[]),
            ("wheelwright", "Carpenter", &[]),
            ("wainwright", "Carpenter", &[]),
            ("cartwright", "Carpenter", &[]),
            ("fletcher", "Carpenter", &[]),
            ("bowyer", "Carpenter", &[]),
            ("sawyer", "Carpenter", &[]),
            ("shepherd", "Farmer", &[]),
            ("cowherd", "Farmer", &[]),
            ("farmhand", "Farmer", &[]),
            ("ploughman", "Farmer", &[]),
            ("roofer", "Carpenter", &[]),
            ("thatcher", "Carpenter", &[]),
            ("glazier", "Carpenter", &[]),
            ("bricklayer", "Carpenter", &[]),
            ("spinner", "Weaver", &[]),
            ("fuller", "Weaver", &[]),
            ("felter", "Weaver", &[]),
            ("seamstress", "Weaver", &[]),
            ("cordwainer", "Weaver", &[]),
            ("saddler", "Tailor", &[]),
            ("hatter", "Tailor", &[]),
            ("glover", "Tailor", &[]),
            ("vintner", "Stallkeeper", &[]),
            ("grocer", "Stallkeeper", &[]),
            ("fishmonger", "Stallkeeper", &[]),
            ("draper", "Stallkeeper", &[]),
            ("mercer", "Stallkeeper", &[]),
            ("chandler", "Stallkeeper", &[]),
            ("hawker", "Stallkeeper", &[]),
            ("peddler", "Stallkeeper", &[]),
            ("pedlar", "Stallkeeper", &[]),
            ("vendor", "Stallkeeper", &[]),
            ("shoemaker", "Stallkeeper", &[]),
            ("cobbler", "Stallkeeper", &[]),
            ("jailer", "Warden", &[]),
            ("gaoler", "Warden", &[]),
            ("constable", "Warden", &[]),
            ("bailiff", "Warden", &[]),
            ("sentry", "Warden", &[]),
            ("watchman", "Warden", &[]),
            ("archer", "Warden", &[]),
            ("ranger", "Warden", &[]),
            ("judge", "Mayor", &[]),
            ("magistrate", "Mayor", &[]),
            ("reeve", "Mayor", &[]),
            ("steward", "Mayor", &[]),
            ("headman", "Mayor", &[]),
            ("scribe", "Clerk", &[]),
            ("scholar", "Clerk", &[]),
            ("copyist", "Clerk", &[]),
            ("monk", "Acolyte", &[]),
            ("nun", "Acolyte", &[]),
            ("friar", "Acolyte", &[]),
            ("chef", "Cook", &[]),
        ],
    },
    Class {
        name: "family person noun",
        cat: Cat::Noun,
        concept: "Person",
        reading: Some(EConcept::Person),
        plain: &[
            "toddler", "infant", "teen", "teenager", "adult", "orphan", "widow", "widower",
            "bachelor", "spinster", "twin", "cousin", "uncle", "nephew", "niece",
            "grandson", "granddaughter", "relative", "guardian", "ancestor", "descendant",
            "stepmother", "stepfather", "partner", "lover", "bride", "groom",
        ],
        own: &[
            ("lad", "Child", &[]),
            ("lass", "Child", &[]),
            ("maiden", "Woman", &[]),
            ("lady", "Woman", &[]),
            ("gentlewoman", "Woman", &[]),
            ("gentleman", "Man", &[]),
            ("knight", "Warden", &[]),
            ("peasant", "Farmer", &[]),
            ("servant", "Keeper", &[]),
            ("master", "Keeper", &[]),
            ("lord", "Mayor", &[]),
        ],
    },
    Class {
        name: "landform noun",
        cat: Cat::Noun,
        concept: "Field",
        reading: Some(EConcept::Place),
        plain: &[
            "meadow", "pasture", "marsh", "swamp", "bog", "moor", "heath", "plain",
            "plateau", "valley", "dale", "hollow", "glade", "clearing", "dell", "dune",
            "steppe", "prairie", "grassland", "slope", "hillside", "ground", "land", "soil",
            "earth", "mud", "dirt",
        ],
        own: &[
        ],
    },
    Class {
        name: "built place noun",
        cat: Cat::Noun,
        concept: "Place",
        reading: Some(EConcept::Place),
        plain: &[
            "alley", "lane", "avenue", "court", "yard", "courtyard", "mine", "quarry",
            "pit", "harbour", "port", "dock", "office", "school", "library", "museum",
            "hospital", "infirmary", "workhouse", "courthouse", "prison", "jail", "gaol", "barracks",
            "camp", "fort", "fortress", "kitchen", "cellar", "attic", "loft", "pantry",
            "larder", "scullery", "parlour", "nursery", "bedroom", "landing", "corridor", "hallway",
            "passage", "shed", "hut", "cabin", "cottage", "lodge", "hovel", "shack",
            "tent", "palace", "manor", "mansion", "dwelling", "abode", "flat", "apartment",
        ],
        own: &[
            ("cliff", "Stone", &[]),
            ("ridge", "Stone", &[]),
            ("gorge", "Stone", &[]),
            ("cave", "Stone", &[]),
            ("crag", "Stone", &[]),
            ("boulder", "Stone", &[]),
            ("rock", "Stone", &[]),
            ("pebble", "Stone", &[]),
            ("cavern", "Stone", &[]),
            ("grove", "Forest", &[]),
            ("copse", "Forest", &[]),
            ("orchard", "Forest", &[]),
            ("jungle", "Forest", &[]),
            ("thicket", "Forest", &[]),
            ("hedge", "Forest", &[]),
            ("chapel", "Shrine", &[]),
            ("temple", "Shrine", &[]),
            ("abbey", "Shrine", &[]),
            ("monastery", "Shrine", &[]),
            ("cathedral", "Shrine", &[]),
            ("bakery", "Shop", &[]),
            ("stall", "Shop", &[]),
            ("bazaar", "Shop", &[]),
            ("smithy", "Workshop", &[]),
            ("kiln", "Workshop", &[]),
            ("tannery", "Workshop", &[]),
            ("brewery", "Workshop", &[]),
            ("dairy", "Farm", &[]),
            ("granary", "Stores", &[]),
            ("hostel", "Inn", &[]),
            ("pub", "Inn", &[]),
            ("bar", "Inn", &[]),
            ("crossroads", "Road", &[]),
            ("boulevard", "Road", &[]),
            ("highway", "Road", &[]),
            ("pier", "Bridge", &[]),
            ("quay", "Bridge", &[]),
            ("jetty", "Bridge", &[]),
            ("wharf", "Bridge", &[]),
            ("dungeon", "Room", &[]),
        ],
    },
    Class {
        name: "food noun",
        cat: Cat::Noun,
        concept: "Food",
        reading: Some(EConcept::Food),
        plain: &[
            "porridge", "pie", "pudding", "cake", "biscuit", "pastry", "bun", "crust",
            "crumb", "dough", "beans", "lentils", "onion", "garlic", "leek", "carrot",
            "turnip", "cabbage", "pumpkin", "potato", "beetroot", "lettuce", "herb", "mint",
            "thyme", "sage", "parsley", "pepper", "mustard", "vinegar", "oil", "syrup",
            "jam", "jelly", "pickle", "nut", "almond", "walnut", "acorn", "berry",
            "cherry", "plum", "pear", "grape", "peach", "lemon", "orange", "melon",
            "mushroom", "chestnut", "raisin", "fig", "olive", "curd", "crumble", "custard",
            "broth", "gravy", "sauce", "ration", "dish", "snack",
        ],
        own: &[
            ("oats", "", &["oats"]),
            ("pulses", "", &["pulses"]),
            ("fruit", "", &["fruit"]),
            ("vegetables", "", &["vegetables"]),
        ],
    },
    Class {
        name: "meat noun",
        cat: Cat::Noun,
        concept: "Meat",
        reading: Some(EConcept::Food),
        plain: &[
            "lamb", "duck", "sausage", "chop", "joint", "steak",
        ],
        own: &[
            ("beef", "Meat", &["beef"]),
            ("pork", "Meat", &["pork"]),
            ("mutton", "Meat", &["mutton"]),
            ("venison", "Meat", &["venison"]),
            ("offal", "Meat", &["offal"]),
            ("tripe", "Meat", &["tripe"]),
            ("gammon", "Meat", &["gammon"]),
            ("bacon", "Meat", &["bacon"]),
            ("ham", "Meat", &["ham"]),
            ("chicken", "Meat", &["chicken"]),
        ],
    },
    Class {
        name: "drink noun",
        cat: Cat::Noun,
        concept: "Draught",
        reading: Some(EConcept::Food),
        plain: &[
            "brew", "tot", "dram", "nip",
        ],
        own: &[
            ("ale", "Draught", &["ale"]),
            ("beer", "Draught", &["beer"]),
            ("wine", "Draught", &["wine"]),
            ("mead", "Draught", &["mead"]),
            ("cider", "Draught", &["cider"]),
            ("juice", "Draught", &["juice"]),
            ("tea", "Draught", &["tea"]),
            ("cocoa", "Draught", &["cocoa"]),
            ("whey", "Draught", &["whey"]),
            ("brine", "Draught", &["brine"]),
            ("cordial", "Draught", &["cordial"]),
            ("punch", "Draught", &["punch"]),
            ("grog", "Draught", &["grog"]),
            ("spirits", "Draught", &["spirits"]),
            ("liquor", "Tonic", &[]),
            ("elixir", "Tonic", &[]),
            ("remedy", "Tonic", &[]),
            ("medicine", "Tonic", &[]),
            ("salve", "Tonic", &[]),
            ("ointment", "Tonic", &[]),
        ],
    },
    Class {
        name: "tool noun",
        cat: Cat::Noun,
        concept: "Tool",
        reading: Some(EConcept::Thing),
        plain: &[
            "chisel", "plane", "file", "rasp", "awl", "drill", "auger", "pliers",
            "tongs", "shears", "scissors", "sickle", "scythe", "rake", "fork", "pitchfork",
            "hoe", "trowel", "mallet", "sledge", "pick", "pickaxe", "crowbar", "lever",
            "wedge", "bucket", "pail", "ladle", "spatula", "whisk", "colander", "sieve",
            "kettle", "pan", "griddle", "skillet", "cauldron", "grater", "mortar", "pestle",
            "needle", "thimble", "bodkin", "spindle", "distaff", "loom", "bellows", "lathe",
            "brush", "broom", "besom", "shovel", "scoop", "funnel", "hook",
        ],
        own: &[
            ("hatchet", "Axe", &[]),
            ("adze", "Axe", &[]),
            ("cleaver", "Axe", &[]),
        ],
    },
    Class {
        name: "weapon noun",
        cat: Cat::Noun,
        concept: "Spear",
        reading: Some(EConcept::Tool),
        plain: &[
            "sword", "dagger", "club", "mace", "pike", "lance", "halberd", "sling",
            "arrow", "quiver", "shield", "helmet", "armour", "javelin", "rapier", "sabre",
            "bayonet",
        ],
        own: &[
            ("crossbow", "Bow", &[]),
            ("blade", "Knife", &[]),
            ("cudgel", "Tool", &[]),
        ],
    },
    Class {
        name: "clothing noun",
        cat: Cat::Noun,
        concept: "Coat",
        reading: Some(EConcept::Thing),
        plain: &[
            "shirt", "blouse", "skirt", "dress", "trousers", "breeches", "stockings", "socks",
            "boots", "shoes", "sandals", "hat", "cap", "hood", "gloves", "mittens",
            "belt", "apron", "gown", "robe", "cloak", "shawl", "tunic", "smock",
            "overalls", "petticoat", "kerchief", "veil", "collar", "sleeve", "bonnet", "slippers",
            "hose",
        ],
        own: &[
            ("vest", "Jerkin", &[]),
        ],
    },
    Class {
        name: "cloth noun",
        cat: Cat::Noun,
        concept: "Cloth",
        reading: Some(EConcept::Thing),
        plain: &[
            "ribbon", "lace", "braid", "thread", "yarn", "string", "cord", "rug",
            "carpet", "curtain", "mat", "tapestry",
        ],
        own: &[
            ("wool", "Cloth", &["wool"]),
            ("linen", "Cloth", &["linen"]),
            ("cotton", "Cloth", &["cotton"]),
            ("silk", "Cloth", &["silk"]),
            ("leather", "Cloth", &["leather"]),
            ("hemp", "Cloth", &["hemp"]),
            ("flax", "Cloth", &["flax"]),
            ("velvet", "Cloth", &["velvet"]),
            ("canvas", "Cloth", &["canvas"]),
            ("muslin", "Cloth", &["muslin"]),
            ("satin", "Cloth", &["satin"]),
            ("tweed", "Cloth", &["tweed"]),
            ("fur", "Cloth", &["fur"]),
            ("twine", "Cloth", &["twine"]),
        ],
    },
    Class {
        name: "metal and mineral noun",
        cat: Cat::Noun,
        concept: "Iron",
        reading: Some(EConcept::Thing),
        plain: &[
        ],
        own: &[
            ("copper", "Iron", &["copper"]),
            ("tin", "Iron", &["tin"]),
            ("lead", "Iron", &["lead"]),
            ("bronze", "Iron", &["bronze"]),
            ("gold", "Iron", &["gold"]),
            ("silver", "Iron", &["silver"]),
            ("brass", "Iron", &["brass"]),
            ("steel", "Iron", &["steel"]),
            ("zinc", "Iron", &["zinc"]),
            ("pewter", "Iron", &["pewter"]),
            ("glass", "Stone", &["glass"]),
            ("marble", "Stone", &["marble"]),
            ("slate", "Stone", &["slate"]),
            ("gravel", "Stone", &["gravel"]),
            ("sand", "Clay", &["sand"]),
            ("chalk", "Clay", &["chalk"]),
            ("lime", "Clay", &["lime"]),
            ("charcoal", "Stores", &["charcoal"]),
            ("coal", "Stores", &["coal"]),
            ("peat", "Stores", &["peat"]),
            ("tar", "Stores", &["tar"]),
            ("pitch", "Stores", &["pitch"]),
            ("resin", "Stores", &["resin"]),
            ("wax", "Candle", &["wax"]),
            ("ink", "Paper", &["ink"]),
            ("glue", "Paper", &["glue"]),
            ("dye", "Paper", &["dye"]),
        ],
    },
    Class {
        name: "container noun",
        cat: Cat::Noun,
        concept: "Barrel",
        reading: Some(EConcept::Thing),
        plain: &[
        ],
        own: &[
            ("jar", "Bowl", &[]),
            ("jug", "Bowl", &[]),
            ("vase", "Bowl", &[]),
            ("pitcher", "Bowl", &[]),
            ("flask", "Bowl", &[]),
            ("urn", "Bowl", &[]),
            ("pot", "Bowl", &[]),
            ("tankard", "Cup", &[]),
            ("mug", "Cup", &[]),
            ("goblet", "Cup", &[]),
            ("beaker", "Cup", &[]),
            ("tub", "Barrel", &[]),
            ("trough", "Barrel", &[]),
            ("vat", "Barrel", &[]),
            ("keg", "Barrel", &[]),
            ("cask", "Barrel", &[]),
            ("pouch", "Bag", &[]),
            ("satchel", "Bag", &[]),
            ("packet", "Bag", &[]),
            ("parcel", "Bag", &[]),
            ("bundle", "Bag", &[]),
            ("box", "Crate", &[]),
            ("case", "Crate", &[]),
            ("trunk", "Chest", &[]),
            ("coffer", "Chest", &[]),
            ("drawer", "Chest", &[]),
            ("cupboard", "Shelf", &[]),
            ("cabinet", "Shelf", &[]),
            ("dresser", "Shelf", &[]),
            ("wardrobe", "Shelf", &[]),
            ("hamper", "Basket", &[]),
            ("creel", "Basket", &[]),
        ],
    },
    Class {
        name: "furniture noun",
        cat: Cat::Noun,
        concept: "Bench",
        reading: Some(EConcept::Thing),
        plain: &[
            "stool", "settle", "couch", "sofa",
        ],
        own: &[
            ("cot", "Bed", &[]),
            ("cradle", "Bed", &[]),
            ("blanket", "Bed", &[]),
            ("pillow", "Bed", &[]),
            ("cushion", "Bed", &[]),
            ("mattress", "Bed", &[]),
            ("trestle", "Table", &[]),
            ("desk", "Table", &[]),
            ("stand", "Counter", &[]),
            ("bookcase", "Shelf", &[]),
            ("rack", "Shelf", &[]),
            ("peg", "Tool", &[]),
            ("hanger", "Tool", &[]),
            ("mirror", "Thing", &[]),
            ("clock", "Thing", &[]),
        ],
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
        name: "wood noun",
        cat: Cat::Noun,
        concept: "Wood",
        reading: Some(EConcept::Thing),
        plain: &[
            "bark", "log", "post", "pole", "stick", "stake", "sawdust",
        ],
        own: &[
        ],
    },
    Class {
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
    },
    Class {
        name: "rain noun",
        cat: Cat::Noun,
        concept: "Rain",
        reading: Some(EConcept::Weather),
        plain: &[
            "hail", "sleet", "drizzle", "downpour", "shower", "rainfall", "snowflake",
        ],
        own: &[
        ],
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
        name: "law and office noun",
        cat: Cat::Noun,
        concept: "Mayor",
        reading: Some(EConcept::Mayor),
        plain: &[
            "authority", "leader", "chief", "ruler", "prince", "princess", "duke", "baron",
            "count",
        ],
        own: &[
            ("law", "Thing", &[]),
            ("rule", "Thing", &[]),
            ("vote", "Thing", &[]),
            ("council", "Thing", &[]),
            ("jury", "Thing", &[]),
            ("trial", "Thing", &[]),
            ("treaty", "Thing", &[]),
            ("oath", "Thing", &[]),
            ("pledge", "Thing", &[]),
            ("rank", "Thing", &[]),
            ("status", "Thing", &[]),
            ("title", "Thing", &[]),
            ("realm", "Town", &[]),
            ("kingdom", "Town", &[]),
            ("nation", "Town", &[]),
            ("state", "Town", &[]),
            ("province", "Town", &[]),
            ("county", "Town", &[]),
            ("district", "Town", &[]),
            ("region", "Town", &[]),
            ("parish", "Town", &[]),
            ("hamlet", "Town", &[]),
            ("settlement", "Town", &[]),
            ("borough", "Town", &[]),
            ("empire", "Town", &[]),
            ("tribe", "Belonging", &[]),
            ("clan", "Belonging", &[]),
            ("alliance", "Belonging", &[]),
            ("household", "Home", &[]),
        ],
    },
    Class {
        name: "religion noun",
        cat: Cat::Noun,
        concept: "Thing",
        reading: Some(EConcept::Thing),
        plain: &[
            "god", "goddess", "spirit", "soul", "angel", "prayer", "blessing", "ritual",
            "rite", "offering", "sacrifice", "relic", "amulet", "idol", "statue", "hymn",
            "psalm",
        ],
        own: &[
            ("ghost", "Fear", &[]),
            ("saint", "Acolyte", &[]),
            ("sin", "Mistake", &[]),
            ("curse", "Trouble", &[]),
        ],
    },
    Class {
        name: "art and toy noun",
        cat: Cat::Noun,
        concept: "Thing",
        reading: Some(EConcept::Thing),
        plain: &[
            "tune", "melody", "chant", "ballad", "drum", "flute", "fiddle", "harp",
            "pipe", "horn", "lute", "toy", "doll", "ball", "top", "hoop",
            "puzzle", "riddle", "dice", "cards", "painting", "picture", "sculpture", "poem",
            "dance", "bell",
        ],
        own: &[
        ],
    },
    Class {
        name: "transport noun",
        cat: Cat::Noun,
        concept: "Cart",
        reading: Some(EConcept::Thing),
        plain: &[
            "wagon", "carriage", "wheelbarrow", "sled", "wheel", "axle", "yoke", "reins",
            "harness", "bridle", "saddle", "stirrup", "boat", "ship", "canoe", "anchor",
            "keel", "hull", "rudder",
        ],
        own: &[
            ("ferry", "Bridge", &[]),
            ("raft", "Bridge", &[]),
            ("archway", "Bridge", &[]),
            ("oar", "Spear", &[]),
            ("sail", "Cloth", &[]),
            ("mast", "Tree", &[]),
            ("track", "Road", &[]),
            ("trail", "Road", &[]),
            ("route", "Road", &[]),
            ("junction", "Road", &[]),
            ("pavement", "Road", &[]),
            ("gateway", "Road", &[]),
            ("tunnel", "Road", &[]),
            ("culvert", "Road", &[]),
            ("viaduct", "Road", &[]),
            ("causeway", "Road", &[]),
        ],
    },
    Class {
        name: "quantity noun",
        cat: Cat::Noun,
        concept: "Stores",
        reading: Some(EConcept::Stores),
        plain: &[
            "heap", "stack", "load", "bunch", "batch",
        ],
        own: &[
            ("set", "Thing", &[]),
            ("group", "Thing", &[]),
            ("team", "Thing", &[]),
            ("party", "Thing", &[]),
            ("pair", "Thing", &[]),
            ("dozen", "Thing", &[]),
            ("score", "Thing", &[]),
            ("ton", "Thing", &[]),
            ("handful", "Thing", &[]),
            ("lump", "Thing", &[]),
            ("chunk", "Thing", &[]),
            ("portion", "Thing", &[]),
            ("bit", "Thing", &[]),
            ("scrap", "Thing", &[]),
            ("fragment", "Thing", &[]),
            ("slice", "Food", &[]),
            ("serving", "Meal", &[]),
            ("helping", "Meal", &[]),
            ("shard", "Wood", &[]),
            ("splinter", "Wood", &[]),
            ("chip", "Wood", &[]),
            ("drop", "Water", &[]),
            ("speck", "Water", &[]),
        ],
    },
    Class {
        name: "direction and part noun",
        cat: Cat::Noun,
        concept: "Thing",
        reading: Some(EConcept::Thing),
        plain: &[
            "edge", "rim", "front", "fringe", "border", "boundary", "limit", "frontier",
            "base", "peak", "summit", "crest", "exterior", "interior", "surface",
        ],
        own: &[
            ("corner", "Place", &[]),
            ("centre", "Place", &[]),
            ("middle", "Place", &[]),
            ("outskirts", "Place", &[]),
        ],
    },
    Class {
        name: "abstract noun",
        cat: Cat::Noun,
        concept: "Thing",
        reading: Some(EConcept::Thing),
        plain: &[
            "opinion", "belief", "custom", "habit", "tradition", "purpose", "aim", "goal",
            "method", "manner", "style", "fact", "detail", "chance", "luck", "skill",
            "talent", "present",
        ],
        own: &[
            ("honour", "Regard", &[]),
            ("task", "Work", &[]),
            ("chore", "Work", &[]),
            ("labour", "Work", &[]),
            ("effort", "Work", &[]),
            ("toil", "Work", &[]),
            ("craft", "Work", &[]),
            ("career", "Work", &[]),
            ("occupation", "Work", &[]),
            ("employment", "Work", &[]),
            ("service", "Help", &[]),
            ("favour", "Help", &[]),
            ("knowledge", "LoreSkill", &[]),
            ("wisdom", "LoreSkill", &[]),
            ("education", "ReadSkill", &[]),
            ("learning", "ReadSkill", &[]),
            ("literacy", "ReadSkill", &[]),
            ("schooling", "ReadSkill", &[]),
        ],
    },
    Class {
        name: "building part noun",
        cat: Cat::Noun,
        concept: "Roof",
        reading: Some(EConcept::Thing),
        plain: &[
            "ceiling", "rafter", "gable", "eaves", "shingle", "tiles",
        ],
        own: &[
            ("chimney", "Hearth", &[]),
            ("fireplace", "Hearth", &[]),
            ("stove", "Hearth", &[]),
            ("flue", "Hearth", &[]),
            ("threshold", "Door", &[]),
            ("hinge", "Door", &[]),
            ("latch", "Door", &[]),
            ("handle", "Door", &[]),
            ("shutter", "Door", &[]),
            ("porch", "Door", &[]),
            ("bolt", "Door", &[]),
            ("lock", "Key", &[]),
            ("pillar", "Wall", &[]),
            ("column", "Wall", &[]),
            ("buttress", "Wall", &[]),
            ("step", "Stone", &[]),
            ("stair", "Stone", &[]),
            ("stairs", "Stone", &[]),
            ("staircase", "Stone", &[]),
            ("foundation", "Stone", &[]),
            ("brick", "Stone", &[]),
            ("lintel", "Stone", &[]),
            ("cement", "Clay", &[]),
            ("joist", "Wood", &[]),
            ("floorboard", "Plank", &[]),
            ("ladder", "Cart", &[]),
            ("drain", "Road", &[]),
            ("sewer", "Road", &[]),
            ("gutter", "Road", &[]),
            ("drainpipe", "Road", &[]),
        ],
    },
    Class {
        name: "household noun",
        cat: Cat::Noun,
        concept: "Thing",
        reading: Some(EConcept::Thing),
        plain: &[
            "soap", "comb", "pin", "button", "buckle", "knot", "towel", "sponge",
            "fleece", "feather", "antler", "tusk", "shell",
        ],
        own: &[
            ("lantern", "Lamp", &[]),
            ("torch", "Lamp", &[]),
            ("screw", "Tool", &[]),
        ],
    },
    Class {
        name: "occupation noun",
        cat: Cat::Noun,
        concept: "Keeper",
        reading: Some(EConcept::Person),
        plain: &[
            "pickpocket", "fisher", "labourer", "worker", "miner", "digger", "customer", "seller",
            "buyer",
        ],
        own: &[
            ("accountant", "Clerk", &[]),
            ("lawyer", "Clerk", &[]),
            ("advocate", "Clerk", &[]),
            ("notary", "Clerk", &[]),
            ("tutor", "Clerk", &[]),
            ("painter", "Keeper", &[]),
            ("sculptor", "Keeper", &[]),
            ("musician", "Keeper", &[]),
            ("singer", "Keeper", &[]),
            ("minstrel", "Keeper", &[]),
            ("piper", "Keeper", &[]),
            ("actor", "Keeper", &[]),
            ("juggler", "Keeper", &[]),
            ("dancer", "Keeper", &[]),
            ("jester", "Keeper", &[]),
            ("cleaner", "Keeper", &[]),
            ("hermit", "Acolyte", &[]),
            ("beggar", "Stranger", &[]),
            ("pilgrim", "Stranger", &[]),
            ("wanderer", "Stranger", &[]),
            ("visitor", "Stranger", &[]),
            ("smuggler", "Danger", &[]),
            ("captain", "Warden", &[]),
            ("sergeant", "Warden", &[]),
            ("squire", "Warden", &[]),
            ("maid", "Woman", &[]),
            ("nurse", "Keeper", &[]),
        ],
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
        name: "kind character adjective",
        cat: Cat::Adj,
        concept: "Kind",
        reading: None,
        plain: &[
            "generous", "cheerful", "patient", "loyal", "faithful", "trustworthy",
        ],
        own: &[
        ],
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
        name: "frequency adverb",
        cat: Cat::Adv,
        concept: "Often",
        reading: None,
        plain: &[
            "rarely", "seldom", "frequently", "sometimes", "occasionally", "normally", "typically",
        ],
        own: &[
        ],
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
    Class {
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
    },
];

/// The spellings of a word with their features. An irregular form is one of the word's own list;
/// the rest follow the rules of [`morph`].
fn spellings(cat: Cat, lemma: &str, irr: &[&str]) -> Vec<(String, Features)> {
    let mut out = vec![(lemma.to_string(), Features::Other)];
    match cat {
        Cat::Verb => {
            out[0].1 = Features::Verb(VForm::Base);
            out.push((morph::verb_form(lemma, VForm::Third), Features::Verb(VForm::Third)));
            let past = irr.first().map_or_else(|| morph::verb_form(lemma, VForm::Past), |s| s.to_string());
            let part = irr.get(1).or(irr.first()).map_or_else(|| morph::verb_form(lemma, VForm::Participle), |s| s.to_string());
            out.push((past, Features::Verb(VForm::Past)));
            out.push((part, Features::Verb(VForm::Participle)));
            out.push((morph::verb_form(lemma, VForm::Ing), Features::Verb(VForm::Ing)));
            for v in irr.iter().skip(2) {
                out.push((v.to_string(), Features::Verb(VForm::Past)));
            }
        }
        Cat::Noun => {
            out[0].1 = Features::Noun(NForm::Singular);
            if irr.is_empty() {
                out.push((morph::noun_form(lemma, NForm::Plural), Features::Noun(NForm::Plural)));
            }
            for p in irr {
                out.push((p.to_string(), Features::Noun(NForm::Plural)));
            }
        }
        Cat::Adj => {
            out[0].1 = Features::Adj(AForm::Plain);
            if irr.is_empty() {
                for f in [AForm::Comparative, AForm::Superlative] {
                    if let Some(s) = morph::adj_form(lemma, f) {
                        out.push((s, Features::Adj(f)));
                    }
                }
            }
            for (i, s) in irr.iter().enumerate() {
                let f = if i == 0 { AForm::Comparative } else { AForm::Superlative };
                out.push((s.to_string(), Features::Adj(f)));
            }
        }
        Cat::Adv => {}
    }
    out
}

/// Every word of a class: the plain ones with the class's concept, then the others.
fn words(c: &Class) -> impl Iterator<Item = (&'static str, &'static str, &'static [&'static str])> + '_ {
    c.plain.iter().map(|w| (*w, "", &[][..])).chain(c.own.iter().copied())
}

/// The legend name a word stands for: its own, else its class's.
fn legend_name(c: &Class, own: &'static str) -> &'static str {
    if own.is_empty() {
        c.concept
    } else {
        own
    }
}

/// Keep the specific dictionary concept when checking a proposed noun definition.
pub(super) fn noun_concept(word: &str) -> Option<crate::mcl::Concept> {
    CLASSES.iter().filter(|c| c.cat == Cat::Noun).find_map(|c| {
        let (_, own, _) = words(c).find(|(lemma, _, _)| *lemma == word)?;
        legend::concept(legend_name(c, own))
    })
}

/// The reader's concept of a noun or verb: the English concept of its legend concept, else the
/// class's reading.
fn reading(c: &Class, own: &'static str) -> Option<EConcept> {
    legend::concept(legend_name(c, own)).and_then(from_legend).or(c.reading)
}

/// Whether a spelling can be a form of a word, by the same cheap test `morph::analyse` uses: the
/// start of a rule form is the start of the lemma, and an irregular form is listed.
fn could_be(lemma: &str, irr: &[&str], word: &str) -> bool {
    let keep = lemma.len().saturating_sub(2);
    word.get(..keep) == lemma.get(..keep) || irr.contains(&word)
}

/// The reader's own reading of a spelling in this table: the noun or verb it can be.
fn table_hit(word: &str) -> Hit {
    let mut out = Hit::default();
    for c in CLASSES.iter().filter(|c| matches!(c.cat, Cat::Noun | Cat::Verb)) {
        for (lemma, own, irr) in words(c) {
            if !could_be(lemma, irr, word) {
                continue;
            }
            let Some(r) = reading(c, own) else { continue };
            for (form, f) in spellings(c.cat, lemma, irr) {
                if form != word {
                    continue;
                }
                match f {
                    Features::Noun(n) if out.noun.is_none() => out.noun = Some((r, n == NForm::Plural)),
                    // A participle that is not also a past form ("stolen") is not offered to the reader:
                    // the reader's clause for "was" + participle fails on it, where an unknown word read.
                    Features::Verb(v) if v != VForm::Participle && out.verb.is_none() => {
                        let f = match v {
                            VForm::Base => Form::Base,
                            VForm::Third => Form::Third,
                            VForm::Past | VForm::Participle => Form::Past,
                            VForm::Ing => Form::Ing,
                        };
                        out.verb = Some((r, f));
                    }
                    _ => {}
                }
            }
        }
    }
    out
}

/// The reader's lookup: its own lexicon first; this table only for a word the lexicon does not
/// know at all (a word it knows as one part of speech is not given a second one here, which would
/// change how the reader parses it: "cost" is a verb of the lexicon, not a noun as well).
pub(super) fn after(hit: Hit, word: &str) -> Hit {
    // A quality of the lexicon is read as a quality (an unknown word placed where a quality goes),
    // so the table never takes it: "cool" stays a quality, as before.
    if hit.noun.is_some() || hit.verb.is_some() || lex::quality_word(word).is_some() {
        return hit;
    }
    table_hit(word)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::entry::entries_for;
    use crate::english::lexicon as lex;
    use crate::english::{Engine, LanguageContext, LanguageEngine};

    /// Every (word, class) of the table with its lemma.
    fn all() -> Vec<(&'static str, &'static Class, &'static str, &'static [&'static str])> {
        CLASSES.iter().flat_map(|c| words(c).map(move |(l, own, irr)| (l, c, own, irr))).collect()
    }

    /// The table's words that a spelling can be, with the features of each.
    fn matches(word: &str) -> Vec<(&'static str, Features)> {
        let mut out = Vec::new();
        for (lemma, c, _, irr) in all() {
            if could_be(lemma, irr, word) {
                for (form, f) in spellings(c.cat, lemma, irr) {
                    if form == word {
                        out.push((lemma, f));
                    }
                }
            }
        }
        out
    }

    #[test]
    fn every_concept_is_in_the_legend() {
        for c in CLASSES {
            assert!(legend::concept(c.concept).is_some(), "class {} has no legend concept {}", c.name, c.concept);
            if matches!(c.cat, Cat::Noun | Cat::Verb) {
                assert!(c.reading.is_some(), "class {} has no reading", c.name);
            }
        }
        for (lemma, c, own, _) in all() {
            if !own.is_empty() {
                assert!(legend::concept(own).is_some(), "{lemma} has no legend concept {own}");
            }
            assert!(legend::concept(legend_name(c, own)).is_some(), "{lemma}");
        }
    }

    #[test]
    fn no_word_is_written_twice_or_repeats_the_lexicon() {
        let mut seen: Vec<(&str, Cat)> = Vec::new();
        for (lemma, c, _, _) in all() {
            assert!(!seen.contains(&(lemma, c.cat)), "{lemma} is written twice");
            seen.push((lemma, c.cat));
            let hit = lex::lookup(lemma);
            let in_reader = match c.cat {
                Cat::Noun => hit.noun.is_some(),
                Cat::Verb => hit.verb.is_some(),
                _ => false,
            };
            // the harm verbs are written here and in the lexicon alike (4S6 gave the lexicon `attack`)
            assert!(!in_reader || EXEMPT.contains(&lemma), "{lemma} is in lexicon.rs");
            if !EXEMPT.contains(&lemma) {
                assert!(!entries_for(lemma).any(|e| e.cat == c.cat), "{lemma} is a 3L7 entry");
            }
        }
    }

    #[test]
    fn every_form_reads_back_to_its_word() {
        for (lemma, c, own, irr) in all() {
            for (form, f) in spellings(c.cat, lemma, irr) {
                let back = matches(&form);
                assert!(back.contains(&(lemma, f)), "{form} does not read back to {lemma} as {f:?} ({own})");
            }
        }
    }

    #[test]
    fn irregular_forms_are_listed_as_written() {
        for (lemma, c, _, irr) in all() {
            if irr.is_empty() {
                continue;
            }
            for form in irr {
                assert!(spellings(c.cat, lemma, irr).iter().any(|(s, _)| s == form), "{lemma}: {form}");
            }
        }
    }

    #[test]
    fn the_harm_verbs_have_their_concepts() {
        let concept = |w: &str| table_hit(w).verb.map(|(c, _)| c);
        assert!(all().iter().any(|(l, _, _, _)| *l == "steal"));
        assert!(matches("stole").contains(&("steal", Features::Verb(VForm::Past))));
        assert!(matches("attacked").contains(&("attack", Features::Verb(VForm::Past))));
        assert!(concept("steal").is_some());
        assert!(concept("attacked").is_some());
        assert!(concept("hit").is_some());
        assert!(concept("rob").is_some());
    }

    #[test]
    fn the_table_is_about_three_thousand_words() {
        let n = all().len();
        assert!(n >= 2500, "only {n} words");
    }

    #[test]
    fn a_word_known_by_class_reads() {
        // "tanner" is in the table only (a trade noun, no word of the reader's lexicon).
        let r = Engine.analyze("Mara met the tanner.", &LanguageContext::everything());
        let first = r.readings.first().expect("a reading");
        assert_eq!(first.utt.content.as_ref().expect("a clause").pred, EConcept::Meet);
        assert!(r.unknown.is_empty());
    }

    fn pred_of(line: &str) -> (EConcept, bool) {
        let r = Engine.analyze(line, &LanguageContext::everything());
        let first = r.readings.first().unwrap_or_else(|| panic!("no reading of {line}"));
        let c = first.utt.content.as_ref().unwrap_or_else(|| panic!("no clause in {line}"));
        (c.pred, c.neg)
    }

    #[test]
    fn mara_stole_the_bread_reads_as_stealing_and_taking_is_only_its_view() {
        // The content is the theft; it is not read as a plain taking.
        assert_eq!(pred_of("Mara stole the bread.").0, EConcept::Steal);
        // The Take view is separate: the lexicon's general concept of a theft, and the legend's `KindOf`.
        assert_eq!(lex::general(EConcept::Steal), Some(EConcept::Take));
        assert!(crate::mcl::dict::is_a(EConcept::Steal.mcl(), EConcept::Take.mcl()));
        // The view does not go back: a taking is not a theft.
        assert_eq!(pred_of("Mara took the bread.").0, EConcept::Take);
        assert_ne!(pred_of("Mara took the bread.").0, EConcept::Steal);
    }

    #[test]
    fn he_took_it_but_did_not_steal_it_keeps_the_two_apart() {
        // Two lines of one story: a taking is asserted, and a theft is denied. Neither becomes the other.
        let took = pred_of("Mara took the bread.");
        let denied = pred_of("Mara did not steal the bread.");
        assert_eq!(took, (EConcept::Take, false));
        assert_eq!(denied, (EConcept::Steal, true));
    }

    #[test]
    fn the_other_theft_verbs_read_as_stealing_too() {
        assert_eq!(pred_of("Mara pilfered the bread.").0, EConcept::Steal);
    }
}
