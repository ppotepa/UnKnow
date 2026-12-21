use std::{collections::BTreeSet, env, fmt::Write, fs, path::PathBuf};

const LEGEND: &str = "../../docs/mcl-legend.tsv";
const LEXICON: &str = "../../languages/en/lexicon.txt";
const VALENCY: &str = "../../languages/en/valency.txt";

fn main() {
    for path in [LEGEND, LEXICON, VALENCY] {
        println!("cargo:rerun-if-changed={path}");
    }
    let target = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));

    let text = fs::read_to_string(LEGEND).expect("read the MCL legend");
    let mut names = BTreeSet::new();
    // The concept names in row order: the position of a name is its `Concept` number.
    let mut order = Vec::new();
    let mut entries = String::new();
    for (index, row) in text.lines().enumerate().skip(1) {
        let line = index + 1;
        let fields: Vec<_> = row.split('\t').collect();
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

    let lexicon = fs::read_to_string(LEXICON).expect("read the English lexicon");
    fs::write(target.join("entries.rs"), lexicon_table(&lexicon, &order)).expect("write the lexicon table");

    let valency = fs::read_to_string(VALENCY).expect("read the English valency");
    fs::write(target.join("valency.rs"), valency_table(&valency)).expect("write the valency table");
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

/// The rows of `languages/en/lexicon.txt` as the rows of `ENTRIES`, with the `Entry` expression of each.
fn lexicon_table(text: &str, legend: &[&str]) -> String {
    let mut seen = BTreeSet::new();
    let mut rows = String::new();
    let mut count = 0usize;
    for (index, row) in text.lines().enumerate() {
        let line = index + 1;
        if skipped(row) {
            continue;
        }
        let fields: Vec<&str> = row.split('\t').collect();
        let [lemma, cat, concept, irregular, class, register, level] = fields.as_slice() else {
            panic!("{LEXICON}:{line}: expected 7 tab-separated fields, found {}", fields.len());
        };
        assert!(
            !lemma.is_empty() && lemma.bytes().all(|b| b.is_ascii_lowercase() || b == b' ' || b == b'-' || b == b'\''),
            "{LEXICON}:{line}: invalid lemma {lemma:?}"
        );
        let cat = variant(LEXICON, line, cat, &CATS, "category");
        assert!(seen.insert((*lemma, cat.clone())), "{LEXICON}:{line}: {lemma} {cat} given twice");
        let concept = if *concept == "-" {
            "None".to_string()
        } else {
            let at = legend
                .iter()
                .position(|name| name == concept)
                .unwrap_or_else(|| panic!("{LEXICON}:{line}: unknown concept {concept}"));
            format!("Some(Concept({at}))")
        };
        let irregular = if *irregular == "-" {
            "None".to_string()
        } else {
            let forms: Vec<String> = irregular
                .split(',')
                .map(|form| {
                    assert!(!form.is_empty() && !form.contains(' '), "{LEXICON}:{line}: invalid form {form:?}");
                    format!("{form:?}")
                })
                .collect();
            format!("Some(&[{}])", forms.join(", "))
        };
        let class = if *class == "-" {
            "None".to_string()
        } else {
            format!("Some(VerbClass::{})", variant(LEXICON, line, class, &CLASSES, "verb class"))
        };
        let register = variant(LEXICON, line, register, &REGISTERS, "register");
        let level = variant(LEXICON, line, level, &LEVELS, "level");
        writeln!(
            rows,
            "    Entry {{ lemma: {lemma:?}, cat: Cat::{cat}, concept: {concept}, irregular: {irregular}, class: {class}, register: Register::{register}, level: Level::{level} }},"
        )
        .unwrap();
        count += 1;
    }
    format!(
        "/// Every entry: the present lexicon, every verb of the valency, every irregular word, the nouns of\n/// the legend and common adjectives and adverbs.\n#[allow(clippy::large_const_arrays)]\npub const ENTRIES: [Entry; {count}] = [\n{rows}];\n"
    )
}

/// The rows of `languages/en/valency.txt` as the rows of `VALENCY`.
fn valency_table(text: &str) -> String {
    let mut seen = BTreeSet::new();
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
        assert!(seen.insert(*lemma), "{VALENCY}:{line}: {lemma} given twice");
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
    format!(
        "/// The verbs that have a valency.\npub const VALENCY: [Valency; {count}] = [\n{rows}];\n"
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
