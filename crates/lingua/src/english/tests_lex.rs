//! Tests of the word forms, the valency and the entry type (packets 3L4, 3L6, 3L7).

use super::entry::{entries_for, Entry, ENTRIES};
use super::frames::{valency, Comp, VALENCY};
use super::irregular::{IRREGULAR_NOUNS, IRREGULAR_VERBS, VARIANT_VERBS};
use super::lexicon::LEX;
use super::morph::{adj_form, analyse, forms, noun_form, verb_form, AForm, Analysis, Cat, Features, NForm, VForm};
use crate::mcl::legend::{self, Class};
use crate::mcl::Role;

/// Verbs: base, third person, past, participle, "-ing", written by hand.
const VERBS: &[[&str; 5]] = &[
    ["walk", "walks", "walked", "walked", "walking"],
    ["stop", "stops", "stopped", "stopped", "stopping"],
    ["make", "makes", "made", "made", "making"],
    ["carry", "carries", "carried", "carried", "carrying"],
    ["lie", "lies", "lied", "lied", "lying"],
    ["play", "plays", "played", "played", "playing"],
    ["fix", "fixes", "fixed", "fixed", "fixing"],
    ["wash", "washes", "washed", "washed", "washing"],
    ["watch", "watches", "watched", "watched", "watching"],
    ["go", "goes", "went", "gone", "going"],
    ["do", "does", "did", "done", "doing"],
    ["have", "has", "had", "had", "having"],
    ["be", "is", "was", "been", "being"],
    ["see", "sees", "saw", "seen", "seeing"],
    ["agree", "agrees", "agreed", "agreed", "agreeing"],
    ["dye", "dyes", "dyed", "dyed", "dyeing"],
    ["tie", "ties", "tied", "tied", "tying"],
    ["die", "dies", "died", "died", "dying"],
    ["begin", "begins", "began", "begun", "beginning"],
    ["admit", "admits", "admitted", "admitted", "admitting"],
    ["open", "opens", "opened", "opened", "opening"],
    ["visit", "visits", "visited", "visited", "visiting"],
    ["travel", "travels", "travelled", "travelled", "travelling"],
    ["cancel", "cancels", "cancelled", "cancelled", "cancelling"],
    ["prefer", "prefers", "preferred", "preferred", "preferring"],
    ["offer", "offers", "offered", "offered", "offering"],
    ["panic", "panics", "panicked", "panicked", "panicking"],
    ["cut", "cuts", "cut", "cut", "cutting"],
    ["put", "puts", "put", "put", "putting"],
    ["run", "runs", "ran", "run", "running"],
    ["swim", "swims", "swam", "swum", "swimming"],
    ["get", "gets", "got", "got", "getting"],
    ["sit", "sits", "sat", "sat", "sitting"],
    ["quit", "quits", "quit", "quit", "quitting"],
    ["plan", "plans", "planned", "planned", "planning"],
    ["refer", "refers", "referred", "referred", "referring"],
    ["occur", "occurs", "occurred", "occurred", "occurring"],
    ["enjoy", "enjoys", "enjoyed", "enjoyed", "enjoying"],
    ["try", "tries", "tried", "tried", "trying"],
    ["cry", "cries", "cried", "cried", "crying"],
    ["study", "studies", "studied", "studied", "studying"],
    ["copy", "copies", "copied", "copied", "copying"],
    ["bury", "buries", "buried", "buried", "burying"],
    ["love", "loves", "loved", "loved", "loving"],
    ["hope", "hopes", "hoped", "hoped", "hoping"],
    ["like", "likes", "liked", "liked", "liking"],
    ["use", "uses", "used", "used", "using"],
    ["live", "lives", "lived", "lived", "living"],
    ["move", "moves", "moved", "moved", "moving"],
    ["rain", "rains", "rained", "rained", "raining"],
    ["wait", "waits", "waited", "waited", "waiting"],
    ["need", "needs", "needed", "needed", "needing"],
    ["fill", "fills", "filled", "filled", "filling"],
    ["kiss", "kisses", "kissed", "kissed", "kissing"],
    ["pass", "passes", "passed", "passed", "passing"],
    ["buzz", "buzzes", "buzzed", "buzzed", "buzzing"],
    ["mix", "mixes", "mixed", "mixed", "mixing"],
    ["reach", "reaches", "reached", "reached", "reaching"],
    ["push", "pushes", "pushed", "pushed", "pushing"],
    ["cost", "costs", "cost", "cost", "costing"],
    ["buy", "buys", "bought", "bought", "buying"],
    ["bring", "brings", "brought", "brought", "bringing"],
    ["think", "thinks", "thought", "thought", "thinking"],
    ["teach", "teaches", "taught", "taught", "teaching"],
    ["catch", "catches", "caught", "caught", "catching"],
    ["write", "writes", "wrote", "written", "writing"],
    ["take", "takes", "took", "taken", "taking"],
    ["give", "gives", "gave", "given", "giving"],
    ["eat", "eats", "ate", "eaten", "eating"],
    ["drink", "drinks", "drank", "drunk", "drinking"],
    ["speak", "speaks", "spoke", "spoken", "speaking"],
    ["break", "breaks", "broke", "broken", "breaking"],
    ["choose", "chooses", "chose", "chosen", "choosing"],
    ["forget", "forgets", "forgot", "forgotten", "forgetting"],
    ["forgive", "forgives", "forgave", "forgiven", "forgiving"],
    ["freeze", "freezes", "froze", "frozen", "freezing"],
    ["know", "knows", "knew", "known", "knowing"],
    ["grow", "grows", "grew", "grown", "growing"],
    ["throw", "throws", "threw", "thrown", "throwing"],
    ["fly", "flies", "flew", "flown", "flying"],
    ["draw", "draws", "drew", "drawn", "drawing"],
    ["wear", "wears", "wore", "worn", "wearing"],
    ["sing", "sings", "sang", "sung", "singing"],
    ["ring", "rings", "rang", "rung", "ringing"],
    ["leave", "leaves", "left", "left", "leaving"],
    ["feel", "feels", "felt", "felt", "feeling"],
    ["keep", "keeps", "kept", "kept", "keeping"],
    ["sleep", "sleeps", "slept", "slept", "sleeping"],
    ["sweep", "sweeps", "swept", "swept", "sweeping"],
    ["meet", "meets", "met", "met", "meeting"],
    ["lead", "leads", "led", "led", "leading"],
    ["read", "reads", "read", "read", "reading"],
    ["say", "says", "said", "said", "saying"],
    ["pay", "pays", "paid", "paid", "paying"],
    ["lay", "lays", "laid", "laid", "laying"],
    ["lend", "lends", "lent", "lent", "lending"],
    ["send", "sends", "sent", "sent", "sending"],
    ["spend", "spends", "spent", "spent", "spending"],
    ["build", "builds", "built", "built", "building"],
    ["tell", "tells", "told", "told", "telling"],
    ["sell", "sells", "sold", "sold", "selling"],
    ["hold", "holds", "held", "held", "holding"],
    ["find", "finds", "found", "found", "finding"],
    ["win", "wins", "won", "won", "winning"],
    ["hit", "hits", "hit", "hit", "hitting"],
    ["set", "sets", "set", "set", "setting"],
    ["let", "lets", "let", "let", "letting"],
    ["shut", "shuts", "shut", "shut", "shutting"],
    ["spread", "spreads", "spread", "spread", "spreading"],
    ["stand", "stands", "stood", "stood", "standing"],
    ["understand", "understands", "understood", "understood", "understanding"],
    ["undo", "undoes", "undid", "undone", "undoing"],
    ["overtake", "overtakes", "overtook", "overtaken", "overtaking"],
    ["rise", "rises", "rose", "risen", "rising"],
    ["ride", "rides", "rode", "ridden", "riding"],
    ["drive", "drives", "drove", "driven", "driving"],
    ["hide", "hides", "hid", "hidden", "hiding"],
    ["bite", "bites", "bit", "bitten", "biting"],
    ["shine", "shines", "shone", "shone", "shining"],
    ["fall", "falls", "fell", "fallen", "falling"],
    ["steal", "steals", "stole", "stolen", "stealing"],
    ["swear", "swears", "swore", "sworn", "swearing"],
    ["tear", "tears", "tore", "torn", "tearing"],
    ["wake", "wakes", "woke", "woken", "waking"],
    ["weave", "weaves", "wove", "woven", "weaving"],
    ["saw", "saws", "sawed", "sawn", "sawing"],
    ["show", "shows", "showed", "shown", "showing"],
    ["sew", "sews", "sewed", "sewn", "sewing"],
    ["dig", "digs", "dug", "dug", "digging"],
    ["hang", "hangs", "hung", "hung", "hanging"],
    ["bind", "binds", "bound", "bound", "binding"],
    ["wind", "winds", "wound", "wound", "winding"],
    ["fight", "fights", "fought", "fought", "fighting"],
    ["seek", "seeks", "sought", "sought", "seeking"],
    ["strike", "strikes", "struck", "struck", "striking"],
    ["stick", "sticks", "stuck", "stuck", "sticking"],
    ["swing", "swings", "swung", "swung", "swinging"],
    ["spin", "spins", "spun", "spun", "spinning"],
    ["shoot", "shoots", "shot", "shot", "shooting"],
    ["lose", "loses", "lost", "lost", "losing"],
    ["mean", "means", "meant", "meant", "meaning"],
    ["bleed", "bleeds", "bled", "bled", "bleeding"],
    ["feed", "feeds", "fed", "fed", "feeding"],
    ["flee", "flees", "fled", "fled", "fleeing"],
    ["bend", "bends", "bent", "bent", "bending"],
    ["beat", "beats", "beat", "beaten", "beating"],
    ["become", "becomes", "became", "become", "becoming"],
    ["come", "comes", "came", "come", "coming"],
    ["bear", "bears", "bore", "borne", "bearing"],
    ["blow", "blows", "blew", "blown", "blowing"],
    ["burn", "burns", "burned", "burned", "burning"],
    ["hear", "hears", "heard", "heard", "hearing"],
    ["hurt", "hurts", "hurt", "hurt", "hurting"],
    ["chop", "chops", "chopped", "chopped", "chopping"],
    ["help", "helps", "helped", "helped", "helping"],
    ["promise", "promises", "promised", "promised", "promising"],
    ["borrow", "borrows", "borrowed", "borrowed", "borrowing"],
    ["own", "owns", "owned", "owned", "owning"],
    ["want", "wants", "wanted", "wanted", "wanting"],
    ["ask", "asks", "asked", "asked", "asking"],
    ["stay", "stays", "stayed", "stayed", "staying"],
    ["marry", "marries", "married", "married", "marrying"],
    ["enter", "enters", "entered", "entered", "entering"],
    ["listen", "listens", "listened", "listened", "listening"],
    ["answer", "answers", "answered", "answered", "answering"],
    ["control", "controls", "controlled", "controlled", "controlling"],
    ["equip", "equips", "equipped", "equipped", "equipping"],
    ["rob", "robs", "robbed", "robbed", "robbing"],
    ["jog", "jogs", "jogged", "jogged", "jogging"],
    ["hug", "hugs", "hugged", "hugged", "hugging"],
    ["clap", "claps", "clapped", "clapped", "clapping"],
    ["snow", "snows", "snowed", "snowed", "snowing"],
    ["box", "boxes", "boxed", "boxed", "boxing"],
    ["fail", "fails", "failed", "failed", "failing"],
    ["destroy", "destroys", "destroyed", "destroyed", "destroying"],
    ["worry", "worries", "worried", "worried", "worrying"],
    ["echo", "echoes", "echoed", "echoed", "echoing"],
];

/// Nouns: singular, plural.
const NOUNS: &[[&str; 2]] = &[
    ["box", "boxes"],
    ["bus", "buses"],
    ["church", "churches"],
    ["dish", "dishes"],
    ["quiz", "quizzes"],
    ["city", "cities"],
    ["baby", "babies"],
    ["day", "days"],
    ["key", "keys"],
    ["boy", "boys"],
    ["toy", "toys"],
    ["hero", "heroes"],
    ["potato", "potatoes"],
    ["tomato", "tomatoes"],
    ["piano", "pianos"],
    ["photo", "photos"],
    ["radio", "radios"],
    ["roof", "roofs"],
    ["cliff", "cliffs"],
    ["belief", "beliefs"],
    ["chief", "chiefs"],
    ["man", "men"],
    ["woman", "women"],
    ["child", "children"],
    ["person", "people"],
    ["foot", "feet"],
    ["tooth", "teeth"],
    ["goose", "geese"],
    ["mouse", "mice"],
    ["ox", "oxen"],
    ["sheep", "sheep"],
    ["fish", "fish"],
    ["deer", "deer"],
    ["series", "series"],
    ["species", "species"],
    ["knife", "knives"],
    ["wife", "wives"],
    ["life", "lives"],
    ["leaf", "leaves"],
    ["loaf", "loaves"],
    ["wolf", "wolves"],
    ["calf", "calves"],
    ["half", "halves"],
    ["shelf", "shelves"],
    ["thief", "thieves"],
    ["scarf", "scarves"],
    ["crisis", "crises"],
    ["analysis", "analyses"],
    ["phenomenon", "phenomena"],
    ["cactus", "cacti"],
    ["datum", "data"],
    ["bread", "bread"],
    ["water", "water"],
    ["chairman", "chairmen"],
    ["human", "humans"],
    ["glass", "glasses"],
    ["class", "classes"],
    ["wish", "wishes"],
    ["bridge", "bridges"],
    ["house", "houses"],
    ["axe", "axes"],
    ["tax", "taxes"],
    ["boss", "bosses"],
    ["story", "stories"],
    ["party", "parties"],
    ["lady", "ladies"],
    ["monkey", "monkeys"],
    ["valley", "valleys"],
    ["wall", "walls"],
    ["coin", "coins"],
    ["aircraft", "aircraft"],
    ["stone", "stones"],
    ["table", "tables"],
    ["neighbour", "neighbours"],
    ["village", "villages"],
    ["bush", "bushes"],
    ["fox", "foxes"],
    ["match", "matches"],
    ["country", "countries"],
    ["journey", "journeys"],
];

/// Adjectives: plain, comparative, superlative; "-" where "more" and "most" are used.
const ADJS: &[[&str; 3]] = &[
    ["big", "bigger", "biggest"],
    ["small", "smaller", "smallest"],
    ["large", "larger", "largest"],
    ["nice", "nicer", "nicest"],
    ["hot", "hotter", "hottest"],
    ["thin", "thinner", "thinnest"],
    ["fat", "fatter", "fattest"],
    ["red", "redder", "reddest"],
    ["sad", "sadder", "saddest"],
    ["wet", "wetter", "wettest"],
    ["mad", "madder", "maddest"],
    ["fine", "finer", "finest"],
    ["wide", "wider", "widest"],
    ["late", "later", "latest"],
    ["old", "older", "oldest"],
    ["young", "younger", "youngest"],
    ["long", "longer", "longest"],
    ["strong", "stronger", "strongest"],
    ["quick", "quicker", "quickest"],
    ["happy", "happier", "happiest"],
    ["easy", "easier", "easiest"],
    ["busy", "busier", "busiest"],
    ["early", "earlier", "earliest"],
    ["dry", "drier", "driest"],
    ["lazy", "lazier", "laziest"],
    ["heavy", "heavier", "heaviest"],
    ["pretty", "prettier", "prettiest"],
    ["gentle", "gentler", "gentlest"],
    ["simple", "simpler", "simplest"],
    ["narrow", "narrower", "narrowest"],
    ["clever", "cleverer", "cleverest"],
    ["polite", "politer", "politest"],
    ["common", "commoner", "commonest"],
    ["free", "freer", "freest"],
    ["true", "truer", "truest"],
    ["sure", "surer", "surest"],
    ["low", "lower", "lowest"],
    ["raw", "rawer", "rawest"],
    ["slow", "slower", "slowest"],
    ["grim", "grimmer", "grimmest"],
    ["flat", "flatter", "flattest"],
    ["tall", "taller", "tallest"],
    ["short", "shorter", "shortest"],
    ["cheap", "cheaper", "cheapest"],
    ["dear", "dearer", "dearest"],
    ["sweet", "sweeter", "sweetest"],
    ["soft", "softer", "softest"],
    ["thick", "thicker", "thickest"],
    ["good", "better", "best"],
    ["bad", "worse", "worst"],
    ["far", "further", "furthest"],
    ["little", "less", "least"],
    ["well", "better", "best"],
    ["many", "more", "most"],
    ["much", "more", "most"],
    ["careful", "-", "-"],
    ["dangerous", "-", "-"],
    ["expensive", "-", "-"],
    ["beautiful", "-", "-"],
    ["interesting", "-", "-"],
    ["difficult", "-", "-"],
    ["important", "-", "-"],
    ["afraid", "-", "-"],
    ["famous", "-", "-"],
    ["comfortable", "-", "-"],
    ["tired", "-", "-"],
    ["pleasant", "-", "-"],
    ["broken", "-", "-"],
    ["left", "-", "-"],
    ["wooden", "-", "-"],
    ["alive", "-", "-"],
    ["honest", "-", "-"],
    ["different", "-", "-"],
];

fn has(ws: &[Analysis], lemma: &str, cat: Cat, features: Features) -> bool {
    ws.iter().any(|a| a.lemma == lemma && a.cat == cat && a.features == features)
}

#[test]
fn forms_are_right_on_the_lexicon() {
    let mut total = 0usize;
    let mut wrong: Vec<String> = Vec::new();
    let mut check = |what: String, got: String, want: &str| {
        total += 1;
        if got != want {
            wrong.push(format!("{what}: got {got:?}, want {want:?}"));
        }
    };
    for v in VERBS {
        for (f, name) in [
            (VForm::Base, "base"),
            (VForm::Third, "third"),
            (VForm::Past, "past"),
            (VForm::Participle, "participle"),
            (VForm::Ing, "ing"),
        ] {
            let i = f as usize;
            check(format!("verb {} {name}", v[0]), verb_form(v[0], f), v[i]);
        }
    }
    for n in NOUNS {
        check(format!("noun {} singular", n[0]), noun_form(n[0], NForm::Singular), n[0]);
        check(format!("noun {} plural", n[0]), noun_form(n[0], NForm::Plural), n[1]);
    }
    for a in ADJS {
        check(format!("adj {} plain", a[0]), adj_form(a[0], AForm::Plain).unwrap_or_default(), a[0]);
        let none = |x: Option<String>| x.unwrap_or_else(|| "-".to_string());
        check(format!("adj {} comparative", a[0]), none(adj_form(a[0], AForm::Comparative)), a[1]);
        check(format!("adj {} superlative", a[0]), none(adj_form(a[0], AForm::Superlative)), a[2]);
    }
    for w in &wrong {
        println!("WRONG {w}");
    }
    println!("{} triples, {} wrong", total, wrong.len());
    assert!(total >= 400, "only {total} triples");
    assert!((total - wrong.len()) * 1000 >= total * 995, "{} of {total} wrong", wrong.len());

    // The irregular tables are right in every row, and the hand table agrees with them.
    for (b, p, pp) in IRREGULAR_VERBS.iter() {
        assert_eq!(verb_form(b, VForm::Base), *b);
        assert_eq!(verb_form(b, VForm::Past), *p, "past of {b}");
        assert_eq!(verb_form(b, VForm::Participle), *pp, "participle of {b}");
    }
    for (s, p) in IRREGULAR_NOUNS.iter() {
        assert_eq!(noun_form(s, NForm::Singular), *s);
        assert_eq!(noun_form(s, NForm::Plural), *p, "plural of {s}");
    }
    for v in VERBS {
        if let Some(t) = IRREGULAR_VERBS.iter().find(|t| t.0 == v[0]) {
            assert_eq!((t.1, t.2), (v[2], v[3]), "the table and the hand table differ on {}", v[0]);
        }
    }
    for n in NOUNS {
        if let Some(t) = IRREGULAR_NOUNS.iter().find(|t| t.0 == n[0]) {
            assert_eq!(t.1, n[1]);
        }
    }
    assert!(IRREGULAR_VERBS.len() >= 170 && IRREGULAR_VERBS.len() <= 200, "{}", IRREGULAR_VERBS.len());
    assert!(IRREGULAR_NOUNS.len() >= 35 && IRREGULAR_NOUNS.len() <= 50, "{}", IRREGULAR_NOUNS.len());
}

#[test]
fn analyse_inverts_the_forms() {
    let mut missing = Vec::new();
    for e in ENTRIES.iter() {
        for (form, features) in forms(e) {
            let ws = analyse(&form);
            if !has(&ws, e.lemma, e.cat, features) {
                missing.push(format!("{} {:?} {form} {features:?}", e.lemma, e.cat));
            }
        }
    }
    assert!(missing.is_empty(), "not read back: {missing:?}");
    assert!(analyse("zzyzx").is_empty());
}

#[test]
fn ambiguous_forms_give_every_reading() {
    let v = Features::Verb;
    let n = Features::Noun;
    let left = analyse("left");
    assert!(has(&left, "leave", Cat::Verb, v(VForm::Past)), "{left:?}");
    assert!(has(&left, "leave", Cat::Verb, v(VForm::Participle)));
    assert!(has(&left, "left", Cat::Adj, Features::Adj(AForm::Plain)));
    let saw = analyse("saw");
    assert!(has(&saw, "see", Cat::Verb, v(VForm::Past)), "{saw:?}");
    assert!(has(&saw, "saw", Cat::Noun, n(NForm::Singular)));
    assert!(has(&saw, "saw", Cat::Verb, v(VForm::Base)));
    let found = analyse("found");
    assert!(has(&found, "find", Cat::Verb, v(VForm::Past)), "{found:?}");
    assert!(has(&found, "find", Cat::Verb, v(VForm::Participle)));
    assert!(has(&found, "found", Cat::Verb, v(VForm::Base)));
    let read = analyse("read");
    for f in [VForm::Base, VForm::Past, VForm::Participle] {
        assert!(has(&read, "read", Cat::Verb, v(f)), "{read:?}");
    }
    let lives = analyse("lives");
    assert!(has(&lives, "live", Cat::Verb, v(VForm::Third)), "{lives:?}");
    assert!(has(&lives, "life", Cat::Noun, n(NForm::Plural)));
    let rose = analyse("rose");
    assert!(has(&rose, "rise", Cat::Verb, v(VForm::Past)), "{rose:?}");
    assert!(has(&rose, "rose", Cat::Noun, n(NForm::Singular)));
    let felt = analyse("felt");
    assert!(has(&felt, "feel", Cat::Verb, v(VForm::Past)), "{felt:?}");
    assert!(has(&felt, "feel", Cat::Verb, v(VForm::Participle)));
    assert!(has(&felt, "felt", Cat::Noun, n(NForm::Singular)));
    let bear = analyse("bear");
    assert!(has(&bear, "bear", Cat::Verb, v(VForm::Base)), "{bear:?}");
    assert!(has(&bear, "bear", Cat::Noun, n(NForm::Singular)));
    // "am", "are" and "were" read as forms of "be".
    assert!(has(&analyse("were"), "be", Cat::Verb, v(VForm::Past)));
    assert!(has(&analyse("gotten"), "get", Cat::Verb, v(VForm::Participle)));
}

#[test]
fn give_has_four_patterns() {
    let g = valency("give").expect("give has a valency");
    assert_eq!(g.patterns.len(), 4);
    assert_eq!(g.patterns[0].comps, &[Comp::Np, Comp::Np2]);
    assert_eq!(g.patterns[0].roles, &[Role::Recipient, Role::Theme]);
    assert_eq!(g.patterns[1].comps, &[Comp::Np, Comp::PpTo]);
    assert_eq!(g.patterns[1].roles, &[Role::Theme, Role::Recipient]);
    assert_eq!(g.patterns[2].comps, &[Comp::Np]);
    assert_eq!(g.patterns[3].comps, &[Comp::Particle("away"), Comp::Np]);
    assert!(valency("zzyzx").is_none());
}

/// The MCL event of the same meaning as a verb, if the legend has one.
fn event_of(lemma: &str) -> Option<crate::mcl::Concept> {
    let name = match lemma {
        "work" => "Labour".to_string(),
        "help" => "Aid".to_string(),
        _ => {
            let mut c = lemma.chars();
            let first = c.next()?.to_ascii_uppercase();
            format!("{first}{}", c.as_str())
        }
    };
    let c = legend::concept(&name)?;
    (legend::entry(c).class == Class::Event).then_some(c)
}

/// Verbs whose pattern names a role that the event's signature does not list, with the reason.
/// None: every verb with an event keeps to its signature.
const ROLE_EXCEPTIONS: [(&str, Role, &str); 0] = [];

#[test]
fn valency_is_well_formed() {
    assert!(VALENCY.len() >= 240, "only {} verbs", VALENCY.len());
    let all = [VForm::Base, VForm::Third, VForm::Past, VForm::Participle, VForm::Ing];
    let mut with_event = 0;
    let mut problems = Vec::new();
    for v in VALENCY.iter() {
        assert!(!v.patterns.is_empty(), "{} has no pattern", v.lemma);
        let mut seen: Vec<&[Comp]> = Vec::new();
        for p in v.patterns {
            if p.comps.len() != p.roles.len() {
                problems.push(format!("{}: comps and roles differ in {:?}", v.lemma, p.example));
            }
            let words: Vec<String> = p
                .example
                .split(|c: char| !c.is_ascii_alphabetic())
                .filter(|w| !w.is_empty())
                .map(|w| w.to_ascii_lowercase())
                .collect();
            if !all.iter().any(|f| words.contains(&verb_form(v.lemma, *f))) {
                problems.push(format!("{}: no form of the verb in {:?}", v.lemma, p.example));
            }
            if seen.contains(&p.comps) && !p.comps.is_empty() {
                problems.push(format!("{}: pattern {:?} twice", v.lemma, p.comps));
            }
            seen.push(p.comps);
            if !p.example.ends_with('.') {
                problems.push(format!("{}: example {:?} does not end in a full stop", v.lemma, p.example));
            }
        }
        if let Some(c) = event_of(v.lemma) {
            with_event += 1;
            let sig = legend::signature(c);
            let mut allowed: Vec<Role> = sig.needs.iter().flatten().copied().collect();
            allowed.extend(sig.may.iter().copied());
            allowed.extend([Role::Agent, Role::Time, Role::Place]);
            for p in v.patterns {
                for r in p.roles {
                    let excused = ROLE_EXCEPTIONS.iter().any(|(l, role, _)| *l == v.lemma && role == r);
                    if !allowed.contains(r) && !excused {
                        problems.push(format!(
                            "{}: role {} is not in the signature of {} ({:?})",
                            v.lemma,
                            r.name(),
                            legend::name_of(c),
                            p.example
                        ));
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
    assert!(with_event >= 50, "only {with_event} verbs matched an event");
    // Lemmas are unique.
    for (i, v) in VALENCY.iter().enumerate() {
        assert!(!VALENCY[..i].iter().any(|w| w.lemma == v.lemma), "{} twice", v.lemma);
    }
}

fn is_lower(s: &str) -> bool {
    !s.is_empty() && !s.starts_with(' ') && !s.ends_with(' ') && s.bytes().all(|b| b.is_ascii_lowercase() || b == b' ')
}

#[test]
fn every_entry_is_valid() {
    let mut keys: Vec<(&str, u8)> = ENTRIES.iter().map(|e| (e.lemma, e.cat as u8)).collect();
    keys.sort();
    for w in keys.windows(2) {
        assert!(w[0] != w[1], "two entries share {:?}", w[0]);
    }
    for e in ENTRIES.iter() {
        assert!(is_lower(e.lemma), "lemma {:?}", e.lemma);
        let fs = forms(e);
        assert!(!fs.is_empty());
        for (f, _) in &fs {
            assert!(is_lower(f), "{}: form {f:?}", e.lemma);
        }
        if let Some(c) = e.concept {
            assert!(legend::get(c).is_some(), "{}: concept {c:?} is not in the legend", e.lemma);
        }
        match (e.cat, e.irregular) {
            (Cat::Verb, Some(sl)) => {
                if let Some(t) = IRREGULAR_VERBS.iter().find(|t| t.0 == e.lemma) {
                    assert_eq!((sl[0], sl[1]), (t.1, t.2), "{}", e.lemma);
                }
                for f in sl.iter() {
                    assert!(
                        fs.iter().any(|(g, _)| g == f),
                        "{}: irregular form {f} is not among its forms",
                        e.lemma
                    );
                }
            }
            (Cat::Noun, Some(sl)) => assert_eq!(sl[0], noun_form(e.lemma, NForm::Plural), "{}", e.lemma),
            (Cat::Adj, Some(sl)) => {
                assert_eq!(Some(sl[0].to_string()), adj_form(e.lemma, AForm::Comparative), "{}", e.lemma);
                assert_eq!(Some(sl[1].to_string()), adj_form(e.lemma, AForm::Superlative), "{}", e.lemma);
            }
            (Cat::Adv, Some(_)) => panic!("{}: an adverb has no irregular forms", e.lemma),
            (_, None) => {}
        }
        if e.class.is_some() {
            assert_eq!(e.cat, Cat::Verb, "{}", e.lemma);
            assert_eq!(valency(e.lemma).map(|v| v.class), e.class, "{}", e.lemma);
        }
    }
    // Every verb of the valency and every irregular word has an entry.
    for v in VALENCY.iter() {
        let e: Vec<&Entry> = entries_for(v.lemma).filter(|e| e.cat == Cat::Verb).collect();
        assert_eq!(e.len(), 1, "{}", v.lemma);
        assert_eq!(e[0].class, Some(v.class));
    }
    for (b, _, _) in IRREGULAR_VERBS.iter() {
        assert!(entries_for(b).any(|e| e.cat == Cat::Verb), "{b}");
    }
    for (s, _) in IRREGULAR_NOUNS.iter() {
        assert!(entries_for(s).any(|e| e.cat == Cat::Noun), "{s}");
    }
    for (l, f, _) in VARIANT_VERBS.iter() {
        let e = entries_for(l).find(|e| e.cat == Cat::Verb).expect("variant verb has an entry");
        assert!(e.irregular.is_some_and(|s| s.contains(f)), "{l} {f}");
    }
    // The concept of every word of the present lexicon is the legend's, by the legend's own join.
    for l in LEX.iter() {
        let cat = if l.verb { Cat::Verb } else { Cat::Noun };
        let e = entries_for(l.w[0]).find(|e| e.cat == cat).unwrap_or_else(|| panic!("no entry for {}", l.w[0]));
        let c = e.concept.unwrap_or_else(|| panic!("{} has no concept", l.w[0]));
        let joined = format!("english {:?}", l.c);
        let row = legend::entry(c);
        let ok = row.joins.split(';').any(|j| j.trim() == joined) || row.name == format!("{:?}", l.c);
        assert!(ok, "{} joins {} but its legend row is {}", l.w[0], joined, row.name);
    }
    // Levels: the table spans the scale.
    for lv in [super::entry::Level::A1, super::entry::Level::B2, super::entry::Level::C1] {
        assert!(ENTRIES.iter().any(|e| e.level == lv));
    }
    assert!(ENTRIES.iter().any(|e| e.register == super::entry::Register::Formal));
    assert!(ENTRIES.iter().any(|e| e.register == super::entry::Register::Informal));
}

#[test]
fn present_lexicon_is_covered() {
    let covered = |spelling: &str, cat: Cat| ENTRIES.iter().any(|e| e.cat == cat && forms(e).iter().any(|(f, _)| f == spelling));
    let mut missing = Vec::new();
    for l in LEX.iter() {
        let (cat, spellings): (Cat, Vec<&str>) = if l.verb {
            (Cat::Verb, l.w.iter().copied().chain(l.alt.iter().copied()).collect())
        } else {
            (Cat::Noun, l.w[..2].iter().copied().chain(l.alt.iter().copied()).chain(l.alt_pl.iter().copied()).collect())
        };
        for s in spellings {
            if !s.is_empty() && !covered(s, cat) {
                missing.push(s);
            }
        }
    }
    assert!(missing.is_empty(), "no entry has these forms: {missing:?}");
}

/// Packet 3L vocabulary: the sense of an existing concept that the reader reads ("needs a hand"), as the
/// concept: the spelling the composer says is "help".
#[test]
fn help_has_its_senses() {
    use super::lexicon::{lookup, noun_word};
    use crate::concepts::Concept;
    use super::{Engine, LanguageEngine};
    assert_eq!(noun_word(Concept::Help, false), "help");
    for w in ["help", "hand"] {
        assert_eq!(lookup(w).noun, Some((Concept::Help, false)), "{w}");
    }
    let cx = super::LanguageContext::everything();
    let a = Engine.analyze("Do you know anyone who needs a hand?", &cx);
    assert!(a.unknown.is_empty(), "unknown {:?}", a.unknown);
    assert!(a.class_only.is_empty(), "class-only {:?}", a.class_only);
}
