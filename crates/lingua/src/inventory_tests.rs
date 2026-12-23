//! Tests of the one inventory (packets 3L1, 3L2, 3L5): the concepts and the acts live in the
//! core, and the English side maps its words onto them.

use crate::acts::{Act, Wh};
use crate::concepts::{from_mcl, Concept};
use crate::english::{Arg, Engine, LanguageContext, LanguageEngine, Quality};
use crate::mcl::legend;
use crate::mcl::{self, Role};

/// The identifiers of a Rust text, in order: comments, string and char literals are skipped, so a definition is found
/// whatever its spacing and a mention in a comment or a string is not one.
fn idents(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < c.len() {
        let next = c.get(i + 1).copied();
        match c[i] {
            '/' if next == Some('/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            '/' if next == Some('*') => {
                let mut depth = 0;
                while i < c.len() {
                    match (c[i], c.get(i + 1).copied()) {
                        ('/', Some('*')) => (depth, i) = (depth + 1, i + 2),
                        ('*', Some('/')) => {
                            (depth, i) = (depth - 1, i + 2);
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => i += 1,
                    }
                }
            }
            '"' => {
                i += 1;
                while i < c.len() && c[i] != '"' {
                    i += if c[i] == '\\' { 2 } else { 1 };
                }
                i += 1;
            }
            '\'' if c.get(i + 2) == Some(&'\'') => i += 3,
            '\'' if next == Some('\\') => {
                i += 3;
                while i < c.len() && c[i] != '\'' {
                    i += 1;
                }
                i += 1;
            }
            ch if ch.is_alphabetic() || ch == '_' => {
                let start = i;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
                out.push(c[start..i].iter().collect());
            }
            _ => i += 1,
        }
    }
    out
}

/// Whether a text defines the enum `name`: the identifier `enum` followed by it, at any spacing.
fn defines_enum(text: &str, name: &str) -> bool {
    idents(text).windows(2).any(|w| w[0] == "enum" && w[1] == name)
}

/// Every `.rs` file under `english/`, however deep, as (path under `english/`, text). A submodule that a split moves
/// into a folder does not escape the rules, and no list of files has to be kept up to date.
fn english_files() -> Vec<(String, String)> {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir).expect("the english folder").flatten().map(|e| e.path()).collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("english");
    let mut files = Vec::new();
    walk(&root, &mut files);
    files.iter().map(|p| (p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"), std::fs::read_to_string(p).unwrap())).collect()
}

/// What the English side may not define: the concepts and the acts. The one private `Wh` of the recall module is not
/// the shared question words and is named here on purpose.
fn english_definitions(files: &[(String, String)]) -> Vec<String> {
    let mut found = Vec::new();
    for (name, text) in files {
        if defines_enum(text, "Concept") {
            found.push(format!("english/{name} defines a concept enum"));
        }
        if defines_enum(text, "Act") {
            found.push(format!("english/{name} defines the acts"));
        }
        if name != "recall.rs" && defines_enum(text, "Wh") {
            found.push(format!("english/{name} defines the question words"));
        }
    }
    found
}

#[test]
fn no_concept_is_defined_in_english() {
    assert_eq!(english_definitions(&english_files()), Vec::<String>::new());
    // The one definition is in the core.
    assert!(defines_enum(include_str!("concepts.rs"), "Concept"));
    assert!(defines_enum(include_str!("acts.rs"), "Act") && defines_enum(include_str!("acts.rs"), "Wh"));
    // And the English names still reach it.
    let _: crate::english::Concept = Concept::Bread;
    let _: crate::english::Act = Act::Greet;
    let _: crate::english::Wh = Wh::Who;
}

/// Every file under `english/`, however deep, is read. A definition added in a nested file, spaced oddly, or a
/// mention in a comment or a string are told apart.
#[test]
fn no_english_file_at_any_depth_defines_a_concept_or_the_acts() {
    let files = english_files();
    assert!(files.len() > 50, "the walk found {} files", files.len());
    assert!(files.iter().any(|(n, _)| n == "mod.rs"));
    let mut more = files.clone();
    more.push(("deep/er/extra.rs".to_string(), "pub enum  Concept{ Bread }".to_string()));
    more.push(("deep/acts.rs".to_string(), "enum\n Act {}".to_string()));
    more.push(("recall.rs".to_string(), "enum Wh {}".to_string()));
    more.push(("quiet.rs".to_string(), "// enum Concept {}\nconst S: &str = \"enum Act \"; /* enum Wh */ enum Concepts {}".to_string()));
    assert_eq!(english_definitions(&more), vec!["english/deep/er/extra.rs defines a concept enum", "english/deep/acts.rs defines the acts"]);
}

/// The legend's name for a concept whose English word is not the legend's own.
fn legend_name(c: Concept) -> String {
    match c {
        Concept::Builder => "Carpenter".to_string(),
        Concept::Guard => "Warden".to_string(),
        Concept::Trader => "Stallkeeper".to_string(),
        Concept::WorkV => "Labour".to_string(),
        Concept::HelpV => "Aid".to_string(),
        other => format!("{other:?}"),
    }
}

#[test]
fn every_english_concept_maps_to_the_legend_and_back() {
    let every = Concept::every();
    assert_eq!(Concept::ALL.len(), 115, "the vocabulary of a villager is frozen");
    assert!(every.len() >= 115 + Concept::MORE.len());
    let mut seen = std::collections::BTreeSet::new();
    for c in &every {
        let m = c.mcl();
        assert!(legend::get(m).is_some(), "{c:?} has no row");
        assert_eq!(legend::name_of(m), legend_name(*c), "{c:?}");
        assert_eq!(from_mcl(m), Some(*c), "{c:?}");
        assert!(seen.insert(m), "{c:?} shares its row");
    }
    // A row that no English concept has maps to none.
    let hot = legend::concept("Hot").unwrap();
    assert_eq!(from_mcl(hot), None);
    // Every thing, place, trade, person, material, animal, time, feeling, relation, need and
    // skill of the legend is an English concept, except structural time adjuncts.
    // The composer handles these adjuncts directly from their legend row.
    use legend::Class as K;
    for (i, e) in legend::CONCEPTS.iter().enumerate() {
        if matches!(
            e.class,
            K::Thing | K::Place | K::Trade | K::Person | K::Material | K::Animal | K::Time | K::Feeling | K::Relation | K::Need | K::Skill
        ) && !matches!(e.name, "Often" | "Daily" | "ClockHour" | "Forever")
        {
            assert!(from_mcl(mcl::Concept(i as u16)).is_some(), "{} has no English concept", e.name);
        }
    }
    // Every quality of the legend is a variant of the reader's `Quality`, or is sayable from its row of the lexicon: the
    // adjective of that name, said in "I am X." (packet S3). Four of the lexicon are not read as a quality.
    for (i, e) in legend::CONCEPTS.iter().enumerate() {
        if e.class == K::Quality && !matches!(e.name, "Cheap" | "Dear" | "Far" | "Near" | "Plural") {
            match Quality::from_mcl(mcl::Concept(i as u16)) {
                Some(q) => assert_eq!(q.mcl(), Some(mcl::Concept(i as u16))),
                None => {
                    let line = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D {}", e.name);
                    let m = mcl::Message::parse(&line).expect("a message");
                    let said = crate::english::speech::realize_message(&m, crate::marks::Register::Plain, &crate::english::LanguageContext::everything(), crate::english::Variation::default(), 0);
                    assert_eq!(said.map(|r| r.text), Some(format!("I am {}.", e.name.to_lowercase())), "{} is neither a variant nor sayable from its row", e.name);
                }
            }
        }
    }
    // The verbs are the verbs.
    assert!(Concept::Open.is_verb() && Concept::Be.is_verb());
    assert!(!Concept::Person.is_verb() && !Concept::Spade.is_verb() && !Concept::Rest.is_verb());
}


#[test]
fn every_english_act_maps_to_mcl() {
    // Completeness: this match has no wildcard, so a new act is a compile error here.
    fn index(a: Act) -> usize {
        match a {
            Act::Greet => 0,
            Act::Farewell => 1,
            Act::Thank => 2,
            Act::Apologize => 3,
            Act::Assert => 4,
            Act::AskWh(_) => 5,
            Act::AskIf => 6,
            Act::Request => 7,
            Act::Offer => 8,
            Act::Promise => 9,
            Act::Propose => 10,
            Act::Accept => 11,
            Act::Refuse => 12,
            Act::Clarify => 13,
            Act::Exclaim => 14,
            Act::Warn => 15,
            Act::Praise => 16,
        }
    }
    let mut kinds: Vec<usize> = Act::ALL.iter().map(|a| index(*a)).collect();
    kinds.dedup();
    assert_eq!(kinds, (0..17).collect::<Vec<_>>(), "ALL lists every act in order");
    assert_eq!(Act::ALL.iter().filter(|a| matches!(a, Act::AskWh(_))).count(), Wh::ALL.len());
    // Total, and every result is an act of the legend.
    let mut by_mcl: Vec<(mcl::Act, Vec<Act>)> = Vec::new();
    for a in Act::ALL {
        let m = a.mcl();
        assert!(mcl::Act::ALL.contains(&m));
        match by_mcl.iter_mut().find(|(k, _)| *k == m) {
            Some((_, v)) => v.push(a),
            None => by_mcl.push((m, vec![a])),
        }
    }
    // Injective except where two English acts are one MCL act: the eight questions are `AskWh`.
    for (m, v) in &by_mcl {
        if *m == mcl::Act::AskWh {
            assert_eq!(v.len(), 8);
            assert!(v.iter().all(|a| matches!(a, Act::AskWh(_))));
        } else {
            assert_eq!(v.len(), 1, "{m:?} is the act of {v:?}");
        }
    }
    assert_eq!(by_mcl.len(), 17);
    assert_eq!(Act::Apologize.mcl(), mcl::Act::Apologise);
    // The roles the question words ask for.
    let roles: Vec<Role> = Wh::ALL.iter().map(|w| w.role()).collect();
    assert_eq!(
        roles,
        [Role::Agent, Role::Theme, Role::Source, Role::Place, Role::Time, Role::Cause, Role::Amount, Role::Amount]
    );
    assert_eq!(Wh::HowMuch.role(), Wh::HowMany.role());
}

/// The kind codes of docs/lingua.md section 13 (things, places, trades, parts of the day, seasons,
/// needs, feelings, and the rest of the table's codes), each as: the code's family, its legend
/// concept, its English spelling, and the English concept the reader reads the spelling as when
/// that is not the legend's own.
const KIND_CODES: &[(&str, &str, &str, Option<&str>)] = &[
    // things::Kind
    ("things", "Table", "table", None),
    ("things", "Shelf", "shelf", None),
    ("things", "Counter", "counter", None),
    ("things", "Barrel", "barrel", None),
    ("things", "Chest", "chest", None),
    ("things", "Basket", "basket", None),
    ("things", "Bowl", "bowl", None),
    ("things", "Cup", "cup", None),
    ("things", "Bread", "loaf", None),
    ("things", "Meal", "stew", None),
    ("things", "Grain", "grain", None),
    ("things", "Flour", "flour", Some("Flour")),
    ("things", "Seed", "seed", None),
    ("things", "Wood", "wood", None),
    ("things", "Plank", "plank", None),
    ("things", "Axe", "axe", None),
    ("things", "Saw", "saw", None),
    ("things", "Hammer", "hammer", None),
    ("things", "Spade", "spade", None),
    ("things", "Notebook", "notebook", None),
    ("things", "Key", "key", None),
    ("things", "Lamp", "lamp", None),
    // world::items::Item
    ("items", "Knife", "knife", None),
    ("items", "Spear", "spear", None),
    ("items", "Bow", "bow", None),
    ("items", "Jerkin", "jerkin", None),
    ("items", "Coat", "coat", None),
    ("items", "Draught", "draught", None),
    ("items", "Tonic", "tonic", None),
    ("items", "Bread", "bread", None),
    ("items", "Meat", "meat", None),
    ("items", "Hide", "hide", None),
    // Material
    ("materials", "Iron", "iron", None),
    ("materials", "Clay", "clay", None),
    ("materials", "Cloth", "cloth", None),
    ("materials", "Paper", "paper", None),
    // PlaceKind
    ("places", "Home", "home", None),
    ("places", "Farm", "farm", None),
    ("places", "Workshop", "workshop", None),
    ("places", "Shop", "store", None),
    ("places", "Inn", "tavern", None),
    ("places", "Shrine", "shrine", None),
    ("places", "Square", "square", None),
    ("places", "Well", "well", None),
    // Furn
    ("furniture", "Counter", "counter", None),
    ("furniture", "Shelf", "shelf", None),
    ("furniture", "Table", "table", None),
    ("furniture", "Bench", "bench", None),
    ("furniture", "Bed", "bed", None),
    ("furniture", "Hearth", "hearth", None),
    ("furniture", "Barrel", "barrel", None),
    ("furniture", "Altar", "altar", None),
    ("furniture", "Anvil", "anvil", None),
    // TRADES
    ("trades", "Newcomer", "newcomer", None),
    ("trades", "Host", "host", None),
    ("trades", "Cook", "cook", None),
    ("trades", "Keeper", "keeper", None),
    ("trades", "Clerk", "clerk", None),
    ("trades", "Warden", "warden", Some("Guard")),
    ("trades", "Acolyte", "acolyte", None),
    ("trades", "Smith", "smith", None),
    ("trades", "Carpenter", "carpenter", Some("Builder")),
    ("trades", "Farmer", "farmer", None),
    ("trades", "Stallkeeper", "stallkeeper", Some("Trader")),
    ("trades", "Weaver", "weaver", None),
    ("trades", "Potter", "potter", None),
    ("trades", "Tailor", "tailor", None),
    ("trades", "Cooper", "cooper", None),
    ("trades", "Basketmaker", "basketmaker", None),
    ("trades", "Baker", "baker", None),
    // Daypart
    ("dayparts", "Morning", "morning", None),
    ("dayparts", "Noon", "noon", None),
    ("dayparts", "Evening", "evening", None),
    ("dayparts", "Night", "night", None),
    // Season
    ("seasons", "Spring", "spring", None),
    ("seasons", "Summer", "summer", None),
    ("seasons", "Autumn", "autumn", None),
    ("seasons", "Winter", "winter", None),
    // Drive
    ("needs", "Safety", "safety", None),
    ("needs", "Hunger", "hunger", None),
    ("needs", "Belonging", "belonging", None),
    ("needs", "Regard", "regard", None),
    ("needs", "Curiosity", "curiosity", None),
    // Channel
    ("feelings", "Joy", "joy", None),
    ("feelings", "Relief", "relief", None),
    ("feelings", "Hope", "hope", None),
    ("feelings", "Gratitude", "gratitude", None),
    ("feelings", "Pride", "pride", None),
    ("feelings", "Fear", "fear", None),
    ("feelings", "Anxiety", "anxiety", None),
    ("feelings", "Suspicion", "suspicion", None),
    ("feelings", "Surprise", "surprise", None),
    ("feelings", "Sadness", "sadness", None),
    ("feelings", "Frustration", "frustration", None),
    ("feelings", "Anger", "anger", None),
    ("feelings", "Shame", "shame", None),
    ("feelings", "Guilt", "guilt", None),
    ("feelings", "Interest", "interest", None),
    ("feelings", "Boredom", "boredom", None),
    // world::social::Feeling
    ("relations", "Liking", "liking", None),
    ("relations", "Trust", "trust", None),
    ("relations", "Contempt", "contempt", None),
    // Skill
    ("skills", "ReadSkill", "reading", None),
    ("skills", "SpeakSkill", "speech", None),
    ("skills", "CharmSkill", "charm", None),
    ("skills", "GuileSkill", "guile", None),
    ("skills", "GritSkill", "grit", None),
    ("skills", "LoreSkill", "lore", None),
    // Beast
    ("beasts", "Boar", "boar", None),
    ("beasts", "Wolf", "wolf", None),
    ("beasts", "Deer", "deer", None),
    ("beasts", "Squirrel", "squirrel", None),
    // What the town models besides, named by this packet
    ("town", "Stores", "supply", None),
    ("town", "Shortage", "shortage", None),
    ("town", "Trouble", "trouble", None),
    ("town", "Danger", "danger", None),
    ("town", "News", "news", None),
    ("town", "Rest", "rest", None),
];

fn every_cx() -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.knows = Concept::every();
    cx.knows.sort();
    cx.says = cx.knows.clone();
    cx
}

#[test]
fn every_kind_code_has_a_word() {
    let cx = every_cx();
    for (family, name, word, reads_as) in KIND_CODES {
        let row = legend::concept(name).unwrap_or_else(|| panic!("{family}: no legend concept {name}"));
        // The lexicon has the word, with the legend's concept.
        let entry = crate::english::entry::entries_for(word)
            .find(|e| e.cat == crate::english::morph::Cat::Noun)
            .unwrap_or_else(|| panic!("{family}: no entry for {word}"));
        assert_eq!(entry.concept, Some(row), "{family} {name}: the entry {word}");
        // The reader reads the word as a thing, and knows every word of it.
        let line = format!("I see the {word}.");
        let a = Engine.analyze(&line, &cx);
        assert!(a.unknown.is_empty(), "{family} {name}: {line} has unknown words {:?}", a.unknown);
        let c = a.readings[0].utt.content.as_ref().unwrap_or_else(|| panic!("{family} {name}: no content"));
        // A person is the patient of "see", a thing its thing.
        let arg = if matches!(c.thing, Arg::Thing { .. }) { &c.thing } else { &c.patient };
        let Arg::Thing { concept, .. } = arg else { panic!("{family} {name}: {line} gave {c:?}") };
        match reads_as {
            None => assert_eq!(concept.mcl(), row, "{family} {name}: {word} reads as {concept:?}"),
            Some(other) => assert_eq!(format!("{concept:?}"), *other, "{family} {name}: {word}"),
        }
    }
    assert!(KIND_CODES.len() >= 110);
}

/// Every trade of `worldgraph::TRADES` that the legend has a concept for (the codes the description table
/// names, code 16 `Baker` included) has a row in `KIND_CODES`, so `every_kind_code_has_a_word` reaches it.
/// The rows of the family are the trades, no more. A trade that reads as another concept is named here.
#[test]
fn every_named_trade_code_is_in_the_kind_codes() {
    let cap = |t: &str| t.chars().next().map(|c| c.to_ascii_uppercase().to_string() + &t[1..]).unwrap_or_default();
    let named: Vec<String> = worldgraph::TRADES.iter().map(|t| cap(t)).take_while(|n| legend::concept(n).is_some()).collect();
    assert!(named.len() >= 17, "the core's trades are named: {named:?}");
    let rows: Vec<&str> = KIND_CODES.iter().filter(|r| r.0 == "trades").map(|r| r.1).collect();
    assert_eq!(rows, named.iter().map(String::as_str).collect::<Vec<_>>(), "KIND_CODES trades follow worldgraph::TRADES");
    for (_, name, _, reads_as) in KIND_CODES.iter().filter(|r| r.0 == "trades") {
        let wanted = match *name {
            "Warden" => Some("Guard"),
            "Carpenter" => Some("Builder"),
            "Stallkeeper" => Some("Trader"),
            _ => None,
        };
        assert_eq!(*reads_as, wanted, "trade {name}: only Warden, Carpenter and Stallkeeper read as another concept");
    }
}

/// The qualities that can stand before a noun and after "is" (the 40 of legend version 2).
const NEW_QUALITIES: &[(&str, Quality, &str)] = &[
    ("hot", Quality::Hot, "Hot"),
    ("cold", Quality::Cold, "Cold"),
    ("warm", Quality::Warm, "Warm"),
    ("cool", Quality::Cool, "Cool"),
    ("shut", Quality::Shut, "Shut"),
    ("full", Quality::Full, "Full"),
    ("empty", Quality::Empty, "Empty"),
    ("ill", Quality::Ill, "Ill"),
    ("tired", Quality::Tired, "Tired"),
    ("wet", Quality::Wet, "Wet"),
    ("dry", Quality::Dry, "Dry"),
    ("old", Quality::Old, "Old"),
    ("new", Quality::New, "New"),
    ("young", Quality::Young, "Young"),
    ("big", Quality::Big, "Big"),
    ("small", Quality::Small, "Small"),
    ("heavy", Quality::Heavy, "Heavy"),
    ("light", Quality::Light, "Light"),
    ("sharp", Quality::Sharp, "Sharp"),
    ("blunt", Quality::Blunt, "Blunt"),
    ("clean", Quality::Clean, "Clean"),
    ("dirty", Quality::Dirty, "Dirty"),
    ("fresh", Quality::Fresh, "Fresh"),
    ("stale", Quality::Stale, "Stale"),
    ("quiet", Quality::Quiet, "Quiet"),
    ("loud", Quality::Loud, "Loud"),
    ("busy", Quality::Busy, "Busy"),
    ("free", Quality::Free, "Free"),
    ("kind", Quality::Kind, "Kind"),
    ("cruel", Quality::Cruel, "Cruel"),
    ("honest", Quality::Honest, "Honest"),
    ("angry", Quality::Angry, "Angry"),
    ("sad", Quality::Sad, "Sad"),
    ("happy", Quality::Happy, "Happy"),
    ("afraid", Quality::Afraid, "Afraid"),
    ("safe", Quality::Safe, "Safe"),
    ("poor", Quality::Poor, "Poor"),
    ("rich", Quality::Rich, "Rich"),
    ("late", Quality::Late, "Late"),
    ("early", Quality::Early, "Early"),
    ("far", Quality::Far, "Far"),
    ("near", Quality::Near, "Near"),
    ("hungry", Quality::Hungry, "Hungry"),
    ("long", Quality::Long, "Long"),
    ("best", Quality::Best, "Best"),
    ("better", Quality::Better, "Better"),
    ("interesting", Quality::Interesting, "Interesting"),
    ("hard", Quality::Hard, "Hard"),
    ("high", Quality::High, "High"),
    ("red", Quality::Red, "Red"),
    ("cautious", Quality::Cautious, "Cautious"),
    ("grateful", Quality::Grateful, "Grateful"),
    ("surprised", Quality::Surprised, "Surprised"),
    ("rude", Quality::Rude, "Rude"),
    ("lost", Quality::Lost, "Lost"),
    ("hurt", Quality::Hurt, "Hurt"),
    ("cloudy", Quality::Cloudy, "Cloudy"),
    ("foggy", Quality::Foggy, "Foggy"),
    ("rainy", Quality::Rainy, "Rainy"),
    ("snowy", Quality::Snowy, "Snowy"),
    ("nearest", Quality::Nearest, "Nearest"),
];

#[test]
fn qualities_read_before_a_noun_and_after_is() {
    let cx = every_cx();
    assert_eq!(NEW_QUALITIES.len(), Quality::MORE.len());
    for (word, q, row) in NEW_QUALITIES {
        assert!(Quality::MORE.contains(q));
        // The legend row, the quality and the word agree.
        assert_eq!(q.mcl(), legend::concept(row), "{word}");
        assert_eq!(Quality::from_mcl(legend::concept(row).unwrap()), Some(*q), "{word}");
        assert_eq!(crate::english::quality_word(*q), *word, "{word}");
        // After "is".
        let line = format!("The bread is {word}.");
        let a = Engine.analyze(&line, &cx);
        assert!(a.unknown.is_empty(), "{line}: unknown {:?}", a.unknown);
        let c = a.readings.first().and_then(|r| r.utt.content.as_ref()).unwrap_or_else(|| panic!("{line}: no reading {a:?}"));
        assert_eq!(c.quality, Some(*q), "{line}");
        // Before a noun ("afraid" is not said so; "lost" is the participle of the verb Lose, a state only).
        if matches!(*q, Quality::Afraid | Quality::Lost) {
            continue;
        }
        let line = format!("I need a {word} bread.");
        let a = Engine.analyze(&line, &cx);
        assert!(a.unknown.is_empty(), "{line}: unknown {:?}", a.unknown);
        let c = a.readings.first().and_then(|r| r.utt.content.as_ref()).unwrap_or_else(|| panic!("{line}: no reading {a:?}"));
        assert_eq!(c.quality, Some(*q), "{line}");
        assert!(matches!(c.thing, Arg::Thing { concept: Concept::Bread, .. }), "{line}: {:?}", c.thing);
        // The bare group of the packet, as a question: "a X bread?".
        let line = format!("a {word} bread?");
        let a = Engine.analyze(&line, &cx);
        assert!(a.unknown.is_empty(), "{line}: unknown {:?}", a.unknown);
        let c = a.readings.first().and_then(|r| r.utt.content.as_ref()).unwrap_or_else(|| panic!("{line}: no reading"));
        assert_eq!(c.quality, Some(*q), "{line}");
    }
}

#[test]
fn legend_version_and_growth() {
    assert_eq!(mcl::VERSION, 2);
    assert_eq!(legend::CONCEPTS.len(), 525);
    // The rows of version 1 keep their places.
    assert_eq!(legend::name_of(mcl::Concept(0)), "Be");
    assert_eq!(legend::name_of(mcl::Concept(231)), "LoreSkill");
    assert_eq!(legend::name_of(mcl::Concept(232)), "Lose");
    assert_eq!(legend::name_of(mcl::Concept(233)), "Happen");
    // A version 1 byte form is refused.
    let m = mcl::Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    let mut b = m.to_bytes();
    assert_eq!(&b[..2], &2u16.to_le_bytes());
    b[..2].copy_from_slice(&1u16.to_le_bytes());
    assert!(mcl::Message::from_bytes(&b).is_err());
}
