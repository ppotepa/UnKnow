use std::{collections::BTreeSet, env, fmt::Write, fs, path::PathBuf};

const LEGEND: &str = "../../docs/mcl-legend.tsv";
/// The English lexicon in two parts, read in this order; each part is at most 600 lines.
const LEXICON: [&str; 2] = ["../../languages/en/lexicon-1.txt", "../../languages/en/lexicon-2.txt"];
const VALENCY: &str = "../../languages/en/valency.txt";
const VERBS: &str = "../../languages/en/verbs.txt";

fn main() {
    let mut inputs = vec![LEGEND, VALENCY, VERBS];
    inputs.extend(LEXICON);
    for path in inputs {
        println!("cargo:rerun-if-changed={path}");
    }
    let target = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));

    let text = fs::read_to_string(LEGEND).expect("read the MCL legend");
    let mut names = BTreeSet::new();
    // The concept names in row order: the position of a name is its `Concept` number.
    let mut order: Vec<&str> = Vec::new();
    // The concepts that are events: the only ones a verb of `verbs.txt` may name.
    let mut events: BTreeSet<&str> = BTreeSet::new();
    let mut entries = String::new();
    for (index, row) in text.lines().enumerate().skip(1) {
        let line = index + 1;
        let fields: Vec<&str> = row.split('\t').collect();
        let [name, class, signature, joins] = fields.as_slice() else {
            panic!("{LEGEND}:{line}: expected concept, class, signature and joins");
        };
        assert!(
            !name.is_empty() && names.insert(*name),
            "{LEGEND}:{line}: missing or duplicate concept {name}"
        );
        assert!(
            !class.is_empty() && class.bytes().all(|c| c.is_ascii_lowercase()),
            "{LEGEND}:{line}: invalid class {class}"
        );
        order.push(*name);
        if *class == "event" {
            events.insert(*name);
        }
        let mut class = class.to_string();
        class[..1].make_ascii_uppercase();
        writeln!(entries, "Entry {{ name: {name:?}, class: Class::{class}, signature: {signature:?}, joins: {joins:?} }},").unwrap();
    }
    assert!(
        names.len() <= usize::from(u16::MAX) + 1,
        "MCL concept ID overflow"
    );
    let table = format!(
        "pub const CONCEPTS: [Entry; {}] = [\n{entries}];\n",
        names.len()
    );
    fs::write(target.join("mcl_legend.rs"), table).expect("write the MCL legend");

    let valency_text = fs::read_to_string(VALENCY).expect("read the English valency");
    let (valency, lemmas) = valency_table(&valency_text);
    fs::write(target.join("valency.rs"), valency).expect("write the valency table");

    let files: Vec<(&str, String)> = LEXICON
        .iter()
        .map(|path| (*path, fs::read_to_string(*path).expect("read the English lexicon")))
        .collect();
    let verbs = fs::read_to_string(VERBS).expect("read the English verb file");
    let (lexicon, overlay) = lexicon_tables(&files, &order, &events, &lemmas, &verbs);
    fs::write(target.join("entries.rs"), format!("{lexicon}{overlay}")).expect("write the lexicon table");
}

/// A `#` line and a blank line are skipped.
fn skipped(row: &str) -> bool {
    row.trim().is_empty() || row.starts_with('#')
}

/// The Rust variant for a lower-case word of a list of words, or the build stops at the line.
fn variant(file: &str, line: usize, word: &str, known: &[&str], what: &str) -> String {
    assert!(known.contains(&word), "{file}:{line}: unknown {what} {word}");
    let mut name = word.to_string();
    name[..1].make_ascii_uppercase();
    name
}

const CATS: [&str; 4] = ["noun", "verb", "adj", "adv"];
const REGISTERS: [&str; 4] = ["neutral", "formal", "informal", "slang"];
const LEVELS: [&str; 6] = ["A1", "A2", "B1", "B2", "C1", "C2"];
const CLASSES: [&str; 14] = [
    "transfer", "motion", "communication", "cognition", "perception", "creation", "change", "possession", "emotion",
    "consumption", "contact", "labour", "social", "stative",
];
const ROLES: [&str; 17] = [
    "agent", "patient", "theme", "recipient", "source", "goal", "place", "time", "instrument", "cause", "purpose",
    "amount", "quality", "topic", "until", "beneficiary", "side",
];
const COMPS: [&str; 18] = [
    "Np", "Np2", "PpTo", "PpFor", "PpAbout", "PpFrom", "PpWith", "PpAgainst", "PpAlongside", "PpAt", "PpIn", "PpOn",
    "That", "Wh", "ToInf", "Ing", "BareInf", "Adj",
];

/// One checked row of the lexicon: its lemma and category, its concept as the table has it, and the rest of the `Entry`.
struct Row {
    lemma: String,
    cat: String,
    concept: String,
    tail: String,
}

/// The `Entry` expression of one row, with the concept expression given.
fn entry(lemma: &str, cat: &str, concept: &str, tail: &str) -> String {
    format!("    Entry {{ lemma: {lemma:?}, cat: Cat::{cat}, concept: {concept}, {tail} }},\n")
}

/// The rows of the lexicon files as the rows of `ENTRIES`, and the verbs of `languages/en/verbs.txt` as the rows of
/// `VERB_OVERLAY`: the table's entry of each such verb with the concept the file names (O07.02). `ENTRIES` stays as written.
/// A bad row stops the build with its file and line; the checks of the verb file are those of the former runtime overlay.
fn lexicon_tables(
    files: &[(&str, String)],
    legend: &[&str],
    events: &BTreeSet<&str>,
    valency: &BTreeSet<&str>,
    verbs: &str,
) -> (String, String) {
    let mut seen: BTreeSet<(&str, String)> = BTreeSet::new();
    let mut rows: Vec<Row> = Vec::new();
    for &(file, ref text) in files {
        for (index, row) in text.lines().enumerate() {
            let line = index + 1;
            if skipped(row) {
                continue;
            }
            let fields: Vec<&str> = row.split('\t').collect();
            let [lemma, cat, concept, irregular, class, register, level] = fields.as_slice() else {
                panic!("{file}:{line}: expected 7 tab-separated fields, found {}", fields.len());
            };
            assert!(
                !lemma.is_empty() && lemma.bytes().all(|b| b.is_ascii_lowercase() || b == b' ' || b == b'-' || b == b'\''),
                "{file}:{line}: invalid lemma {lemma:?}"
            );
            let cat = variant(file, line, cat, &CATS, "category");
            assert!(seen.insert((*lemma, cat.clone())), "{file}:{line}: {lemma} {cat} given twice");
            let concept = if *concept == "-" {
                "None".to_string()
            } else {
                let at = legend
                    .iter()
                    .position(|name| name == concept)
                    .unwrap_or_else(|| panic!("{file}:{line}: unknown concept {concept}"));
                format!("Some(Concept({at}))")
            };
            let irregular = if *irregular == "-" {
                "None".to_string()
            } else {
                let forms: Vec<String> = irregular
                    .split(',')
                    .map(|form| {
                        assert!(!form.is_empty() && !form.contains(' '), "{file}:{line}: invalid form {form:?}");
                        format!("{form:?}")
                    })
                    .collect();
                format!("Some(&[{}])", forms.join(", "))
            };
            let class = if *class == "-" {
                "None".to_string()
            } else {
                format!("Some(VerbClass::{})", variant(file, line, class, &CLASSES, "verb class"))
            };
            let register = variant(file, line, register, &REGISTERS, "register");
            let level = variant(file, line, level, &LEVELS, "level");
            rows.push(Row {
                lemma: lemma.to_string(),
                cat,
                concept,
                tail: format!("irregular: {irregular}, class: {class}, register: Register::{register}, level: Level::{level}"),
            });
        }
    }

    // The rows of `verbs.txt`: `verb LEMMA concept CONCEPT`; each names the event of a verb of the table that has none.
    let mut given: Vec<(usize, String)> = Vec::new();
    let mut named: BTreeSet<&str> = BTreeSet::new();
    for (index, raw) in verbs.lines().enumerate() {
        let line = index + 1;
        let row = raw.split('#').next().unwrap_or("").trim();
        if row.is_empty() {
            continue;
        }
        let words: Vec<&str> = row.split_whitespace().collect();
        let [verb, lemma, keyword, name] = words.as_slice() else {
            panic!("{VERBS}:{line}: a row is `verb LEMMA concept CONCEPT`, not `{row}`");
        };
        if *verb != "verb" || *keyword != "concept" {
            panic!("{VERBS}:{line}: a row is `verb LEMMA concept CONCEPT`, not `{row}`");
        }
        let Some(at) = rows.iter().position(|r| r.cat == "Verb" && r.lemma == *lemma) else {
            panic!("{VERBS}:{line}: `{lemma}` is no verb of the table of entries");
        };
        assert!(rows[at].concept == "None", "{VERBS}:{line}: `{lemma}` has a concept already");
        assert!(valency.contains(*lemma), "{VERBS}:{line}: `{lemma}` has no valency");
        let Some(event) = legend.iter().position(|n| n == name) else {
            panic!("{VERBS}:{line}: `{name}` is no concept of the legend");
        };
        assert!(events.contains(*name), "{VERBS}:{line}: `{name}` is no event");
        assert!(named.insert(*lemma), "{VERBS}:{line}: `{lemma}` is given twice");
        given.push((at, format!("Some(Concept({event}))")));
    }

    let mut table = String::new();
    for row in &rows {
        table.push_str(&entry(&row.lemma, &row.cat, &row.concept, &row.tail));
    }
    let mut overlay = String::new();
    for (at, concept) in &given {
        let row = &rows[*at];
        overlay.push_str(&entry(&row.lemma, &row.cat, concept, &row.tail));
    }
    let lexicon = format!(
        "/// Every entry: the present lexicon, every verb of the valency, every irregular word, the nouns of\n/// the legend and common adjectives and adverbs.\n#[allow(clippy::large_const_arrays)]\npub const ENTRIES: [Entry; {}] = [\n{table}];\n",
        rows.len()
    );
    let overlay = format!(
        "/// The verbs whose concept `languages/en/verbs.txt` gives: each is the table's entry with that concept. `entries_for`\n/// serves these in place of the table's entries.\npub const VERB_OVERLAY: [Entry; {}] = [\n{overlay}];\n",
        given.len()
    );
    (lexicon, overlay)
}

/// The rows of `languages/en/valency.txt` as the rows of `VALENCY`, and the lemmas of the rows.
fn valency_table(text: &str) -> (String, BTreeSet<&str>) {
    let mut lemmas: BTreeSet<&str> = BTreeSet::new();
    let mut rows = String::new();
    let mut count = 0usize;
    for (index, row) in text.lines().enumerate() {
        let line = index + 1;
        if skipped(row) {
            continue;
        }
        let fields: Vec<&str> = row.split('\t').collect();
        let [lemma, class, patterns @ ..] = fields.as_slice() else {
            panic!("{VALENCY}:{line}: expected a lemma, a class and at least one pattern");
        };
        assert!(
            !lemma.is_empty() && lemma.bytes().all(|b| b.is_ascii_lowercase() || b == b' ' || b == b'-' || b == b'\''),
            "{VALENCY}:{line}: invalid lemma {lemma:?}"
        );
        assert!(lemmas.insert(*lemma), "{VALENCY}:{line}: {lemma} given twice");
        let class = variant(VALENCY, line, class, &CLASSES, "verb class");
        writeln!(rows, "    Valency {{ lemma: {lemma:?}, class: VerbClass::{class}, patterns: &[").unwrap();
        for pattern in patterns {
            let parts: Vec<&str> = pattern.split('|').map(str::trim).collect();
            let [comps, roles, example] = parts.as_slice() else {
                panic!("{VALENCY}:{line}: a pattern is COMPS | ROLES | EXAMPLE, found {pattern:?}");
            };
            let comps: Vec<String> = if *comps == "-" {
                Vec::new()
            } else {
                comps.split_whitespace().map(|token| comp(line, token)).collect()
            };
            let roles: Vec<String> = if *roles == "-" {
                Vec::new()
            } else {
                roles
                    .split_whitespace()
                    .map(|role| format!("Role::{}", variant(VALENCY, line, role, &ROLES, "role")))
                    .collect()
            };
            assert!(
                comps.len() == roles.len(),
                "{VALENCY}:{line}: {} complements and {} roles",
                comps.len(),
                roles.len()
            );
            assert!(
                !example.is_empty() && example.ends_with('.'),
                "{VALENCY}:{line}: an example ends in a full stop: {example:?}"
            );
            writeln!(
                rows,
                "        Pattern {{ comps: &[{}], roles: &[{}], example: {example:?} }},",
                comps.join(", "),
                roles.join(", ")
            )
            .unwrap();
        }
        rows.push_str("    ] },\n");
        count += 1;
    }
    (
        format!("/// The verbs that have a valency.\npub const VALENCY: [Valency; {count}] = [\n{rows}];\n"),
        lemmas,
    )
}

/// The `Comp` expression of one complement token: a name of `COMPS`, or `Particle:WORD`.
fn comp(line: usize, token: &str) -> String {
    if let Some(word) = token.strip_prefix("Particle:") {
        assert!(
            !word.is_empty() && word.bytes().all(|b| b.is_ascii_lowercase()),
            "{VALENCY}:{line}: invalid particle {token}"
        );
        return format!("Comp::Particle({word:?})");
    }
    assert!(COMPS.contains(&token), "{VALENCY}:{line}: unknown complement {token}");
    format!("Comp::{token}")
}
