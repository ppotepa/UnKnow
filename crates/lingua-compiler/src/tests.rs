//! Tests of the loader and the checks: small RON texts given to `parse`, and a miniature package written to a fresh
//! folder, broken in one place at a time.

use crate::schema::{Cat, Item, Level, Register, VerbClass, Word};
use crate::{check, inputs, load, locate, parse, Diag, Legend, Package};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

const ENABLE: &str = "// A file of the miniature package.\n#![enable(implicit_some, unwrap_variant_newtypes)]\n";

const BUY_WORD: &str = r#"(lemma: "buy", cat: Verb, concept: "Buy", past: "bought", part: "bought", class: Transfer, level: A1),"#;
const HAND_WORD: &str = r#"(lemma: "hand", cat: Verb, class: Transfer, level: A1),"#;
const HAND_OVERLAY: &str = r#"(lemma: "hand", concept: "Give"),"#;
const BUY_VALENCY: &str =
    r#"(lemma: "buy", class: Transfer, patterns: [(comps: [Np, Np], roles: [Agent, Patient], example: "I buy bread.")]),"#;
const HAND_VALENCY: &str = r#"(lemma: "hand", class: Transfer, patterns: [(comps: [Np, Np, PpTo], roles: [Agent, Theme, Recipient], example: "I hand you bread.")]),"#;
const NP_RULE: &str = r#"Rule(name: "Np", alts: ["PRON:h"]),"#;
const TEMPLATE: &str = r#"Template(name: "tpl", params: ["P"], seq: "PRON:S P END", means: "none", level: A1),"#;
const SEE: &str = r#"Construction(name: "i-see", seq: "PRON:S \"see\" Np? END", means: "none", level: A1, examples: ["I see."]),"#;
const HAVE: &str = r#"Construction(name: "i-v", template: (name: "tpl", args: ["V"]), meaning: (head: "Have"), level: A1),"#;
const HEADER: &str = r#"header: (classes: ["PRON", "V", "END"], features: ["base"], open: ["V"]),"#;

/// The files of a sound miniature package: (path, text).
fn mini() -> Vec<(&'static str, String)> {
    let file = |body: String| format!("{ENABLE}{body}");
    vec![
        (
            "manifest.ron",
            file(
                r#"Manifest(
    language: "en",
    legend: "legend.tsv",
    lexicon: [
        "lexicon/words-1.ron",
        "lexicon/words-2.ron",
    ],
    overlay: "lexicon/overlay.ron",
    valency: ["valency/verbs-1.ron"],
    function: "function/classes.ron",
    grammars: [(
        emit: "grammar.txt",
        files: [
            "constructions/chart-1.ron",
            "constructions/chart-2.ron",
        ],
        recipes: "meaning.txt",
    )],
    families: "semantics/families.ron",
    sections: [(emit: "peel.txt", file: "discourse/peel.ron")],
)
"#
                .to_string(),
            ),
        ),
        (
            "legend.tsv",
            "concept\tclass\tsignature\tjoins\tlegend version 2\nBe\tevent\ttheme quality\tenglish Be\nBuy\tevent\tagent theme\tenglish Buy\nGive\tevent\tagent theme recipient\tenglish Give\nBread\tthing\t-\tenglish Bread\n".to_string(),
        ),
        ("lexicon/words-1.ron", file(format!("Lexicon(words: [\n    {BUY_WORD}\n])\n"))),
        ("lexicon/words-2.ron", file(format!("Lexicon(words: [\n    {HAND_WORD}\n])\n"))),
        ("lexicon/overlay.ron", file(format!("Overlay(verbs: [\n    {HAND_OVERLAY}\n])\n"))),
        ("valency/verbs-1.ron", file(format!("Valency(verbs: [\n    {BUY_VALENCY}\n    {HAND_VALENCY}\n])\n"))),
        (
            "function/classes.ron",
            file("FunctionWords(rows: [\n    (word: \"the\", class: \"DET\", features: [\"def\"]),\n])\n".to_string()),
        ),
        (
            "semantics/families.ron",
            file("Families(items: [\n    Family(name: \"giving\", roles: [(name: \"agent\", kind: \"person\"), (name: \"goods\", kind: \"thing\", loose: true)]),\n])\n".to_string()),
        ),
        (
            "discourse/peel.ron",
            file("Sections(preamble: [\"a line\"], sections: [(name: \"open\", lines: [\"hello\", \"\"])])\n".to_string()),
        ),
        (
            "constructions/chart-1.ron",
            file(format!("GrammarFile(\n    {HEADER}\n    items: [\n        {NP_RULE}\n        {TEMPLATE}\n    ],\n)\n")),
        ),
        ("constructions/chart-2.ron", file(format!("GrammarFile(\n    items: [\n        {SEE}\n        {HAVE}\n    ],\n)\n"))),
    ]
}

/// A new folder under the temporary folder.
fn folder() -> PathBuf {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("lingua-compiler-tests-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::SeqCst)));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn write(files: &[(&str, String)]) -> PathBuf {
    let dir = folder();
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().expect("a parent folder")).expect("create the folder");
        fs::write(path, text).expect("write the file");
    }
    dir
}

/// The miniature package with `from` replaced by `to` in `file`, for each edit (file, from, to).
fn edited(edits: &[(&str, &str, &str)]) -> Vec<(&'static str, String)> {
    let mut files = mini();
    for &(file, from, to) in edits {
        let entry = files.iter_mut().find(|(name, _)| *name == file).expect("a file of the miniature package");
        assert!(entry.1.contains(from), "{file} has no {from:?}");
        entry.1 = entry.1.replacen(from, to, 1);
    }
    files
}

fn loaded(dir: &Path) -> (Package, Legend) {
    let package = load(dir).unwrap_or_else(|d| panic!("load failed: {d:?}"));
    (package, Legend::read(&dir.join("legend.tsv")).expect("the legend"))
}

/// What `check` finds in the miniature package with the edits made.
fn found(edits: &[(&str, &str, &str)]) -> Vec<Diag> {
    let dir = write(&edited(edits));
    let (package, legend) = loaded(&dir);
    let diags = check(&package, &legend);
    let _ = fs::remove_dir_all(&dir);
    diags
}

/// The `Diag` of a file (a path ending as given) whose message holds every word; it has a line above 0.
fn has<'a>(diags: &'a [Diag], file: &str, words: &[&str]) -> &'a Diag {
    let diag = diags
        .iter()
        .find(|d| d.file.ends_with(file) && words.iter().all(|w| d.message.contains(w)))
        .unwrap_or_else(|| panic!("no diag in {file} with {words:?} among {diags:#?}"));
    assert!(diag.line > 0, "no line: {diag}");
    assert!(!diag.file.contains('\\'), "a backslash in {}", diag.file);
    diag
}

#[test]
fn a_word_row_parses_and_its_register_is_neutral() {
    let text = r#"(lemma: "buy", cat: Verb, concept: "Buy", past: "bought", part: "bought", class: Transfer, level: A1)"#;
    let word: Word = parse("words.ron", text).expect("a word");
    assert_eq!(word.lemma, "buy");
    assert_eq!(word.cat, Cat::Verb);
    assert_eq!(word.concept.as_deref(), Some("Buy"));
    assert_eq!(word.past.as_deref(), Some("bought"));
    assert_eq!(word.part.as_deref(), Some("bought"));
    assert_eq!(word.class, Some(VerbClass::Transfer));
    assert_eq!(word.level, Level::A1);
    assert_eq!(word.register, Register::Neutral);
}

#[test]
fn a_rule_and_a_construction_parse_as_items_of_a_grammar() {
    let rule: Item = parse("g.ron", r#"Rule(name: "Np", alts: ["PRON:h"])"#).expect("a rule");
    assert!(matches!(&rule, Item::Rule(r) if r.name == "Np" && r.alts == ["PRON:h"]));
    let text = r#"Construction(name: "i-see", seq: "PRON:S \"see\" END", means: "none", level: A1, examples: ["I see."])"#;
    let Item::Construction(block) = parse::<Item>("g.ron", text).expect("a construction") else { panic!("not a construction") };
    assert_eq!(block.name, "i-see");
    assert_eq!(block.seq.as_deref(), Some("PRON:S \"see\" END"));
    assert_eq!(block.means.as_deref(), Some("none"));
    assert_eq!(block.level, Some(Level::A1));
    assert_eq!(block.examples, ["I see."]);
}

#[test]
fn a_parse_error_names_the_file_and_the_line_ron_gives() {
    let text = "(lemma: \"a\",\n cat: Verb,\n level: Nope)";
    let diag = parse::<Word>("words-9.ron", text).expect_err("a bad level");
    let ron_line = ron::Options::default().from_str::<Word>(text).expect_err("ron fails too").span.start.line;
    assert_eq!(diag.file, "words-9.ron");
    assert_eq!(diag.line as usize, ron_line);
    assert!(diag.line > 0);
    assert!(diag.to_string().starts_with(&format!("words-9.ron:{}: ", diag.line)));
}

#[test]
fn load_reports_a_bad_file_with_its_path_and_a_missing_file_at_the_manifest() {
    let dir = write(&edited(&[("lexicon/words-1.ron", "level: A1", "level: Nope")]));
    let diags = load(&dir).expect_err("a bad level");
    let _ = fs::remove_dir_all(&dir);
    has(&diags, "lexicon/words-1.ron", &[]);
    assert!(diags[0].file.starts_with(&dir.to_string_lossy().replace('\\', "/")));

    let dir = write(&mini());
    fs::remove_file(dir.join("function/classes.ron")).expect("remove");
    let diags = load(&dir).expect_err("a missing file");
    let _ = fs::remove_dir_all(&dir);
    has(&diags, "manifest.ron", &["function/classes.ron"]);
}

#[test]
fn locate_finds_the_line_of_a_quoted_key_outside_comments() {
    let text = "// \"buy\" in a comment\n(lemma: \"buy\")\n(lemma: \"set\", past: \"set\")\n";
    assert_eq!(locate(text, "buy"), 2);
    assert_eq!(locate(text, "set"), 3);
    assert_eq!(locate(text, "bu"), 0);
    assert_eq!(locate(text, "absent"), 0);
}

#[test]
fn a_diag_is_written_as_file_line_message() {
    let diag = Diag { file: "languages/en/lexicon/words-1.ron".into(), line: 12, message: "unknown concept Brad".into() };
    assert_eq!(diag.to_string(), "languages/en/lexicon/words-1.ron:12: unknown concept Brad");
}

#[test]
fn the_legend_keeps_the_row_order_and_the_events() {
    let dir = write(&mini());
    let (_, legend) = loaded(&dir);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(legend.names, ["Be", "Buy", "Give", "Bread"]);
    assert_eq!(legend.index("Give"), Some(2));
    assert_eq!(legend.index("Brad"), None);
    assert!(legend.events.contains("Buy") && !legend.events.contains("Bread"));
    let bad = Legend::from_text("legend.tsv", "h\nBe\tevent\ta\tb\nBe\tevent\ta\tb\nOdd\tEvent\ta\tb\n").expect_err("duplicate and class");
    assert_eq!(bad.iter().map(|d| d.line).collect::<Vec<_>>(), [3, 4]);
}

#[test]
fn a_sound_package_gives_no_diag_and_inputs_lists_every_file() {
    let dir = write(&mini());
    let (package, legend) = loaded(&dir);
    let diags = check(&package, &legend);
    assert!(diags.is_empty(), "{diags:#?}");
    assert_eq!(package.lexicon.len(), 2);
    assert_eq!(package.grammars[0].files.len(), 2);
    let listed = inputs(&dir);
    let _ = fs::remove_dir_all(&dir);
    let names: Vec<&str> = mini().iter().map(|(name, _)| *name).collect();
    assert_eq!(listed.len(), names.len());
    for name in names {
        assert!(listed.contains(&dir.join(name)), "{name} is not listed in {listed:?}");
    }
}

#[test]
fn check_reports_every_problem_not_the_first() {
    let diags = found(&[("lexicon/words-1.ron", "\"Buy\"", "\"Brad\""), ("valency/verbs-1.ron", "example: \"I buy bread.\"", "example: \"I buy bread\"")]);
    has(&diags, "lexicon/words-1.ron", &["unknown concept Brad"]);
    has(&diags, "valency/verbs-1.ron", &["full stop"]);
}

#[test]
fn lexicon_lemma_charset() {
    let diags = found(&[("lexicon/words-1.ron", "lemma: \"buy\"", "lemma: \"Buy!\"")]);
    has(&diags, "lexicon/words-1.ron", &["Buy!", "character"]);
}

#[test]
fn lexicon_lemma_and_category_are_given_once_over_all_parts() {
    let diags = found(&[("lexicon/words-2.ron", HAND_WORD, format!("{HAND_WORD}\n    {HAND_WORD}").as_str())]);
    let diag = has(&diags, "lexicon/words-2.ron", &["hand", "Verb", "twice"]);
    let first = locate(&edited(&[])[3].1, "hand");
    assert!(diag.line > first, "the second row is at {}, the first at {first}", diag.line);
    // The same lemma and category in another part of the lexicon.
    let diags = found(&[("lexicon/words-2.ron", HAND_WORD, format!("{BUY_WORD}\n    {HAND_WORD}").as_str())]);
    has(&diags, "lexicon/words-2.ron", &["buy", "twice"]);
    // The same lemma with another category is another row.
    let noun = r#"(lemma: "hand", cat: Noun, level: A1),"#;
    assert!(found(&[("lexicon/words-2.ron", HAND_WORD, format!("{HAND_WORD}\n    {noun}").as_str())]).is_empty());
}

#[test]
fn lexicon_concept_is_in_the_legend() {
    let diags = found(&[("lexicon/words-1.ron", "concept: \"Buy\"", "concept: \"Brad\"")]);
    has(&diags, "lexicon/words-1.ron", &["buy", "unknown concept Brad"]);
}

const BUY_FORMS: &str = "past: \"bought\", part: \"bought\"";

#[test]
fn lexicon_form_is_lower_case_without_a_space() {
    let diags = found(&[("lexicon/words-1.ron", BUY_FORMS, "past: \"bought\", part: \"has space\"")]);
    has(&diags, "lexicon/words-1.ron", &["buy", "has space"]);
    let diags = found(&[("lexicon/words-1.ron", BUY_FORMS, "past: \"bought\", part: \"\"")]);
    has(&diags, "lexicon/words-1.ron", &["buy", "invalid part"]);
    let diags = found(&[("lexicon/words-1.ron", BUY_FORMS, "past: \"Bought\", part: \"bought\"")]);
    has(&diags, "lexicon/words-1.ron", &["buy", "invalid past"]);
}

#[test]
fn lexicon_form_fits_its_category() {
    let diags = found(&[("lexicon/words-1.ron", BUY_FORMS, "plural: \"buys\"")]);
    has(&diags, "lexicon/words-1.ron", &["buy", "plural", "Verb"]);
    let diags = found(&[("lexicon/words-1.ron", BUY_FORMS, "comparative: \"a\", superlative: \"b\", mass: true")]);
    has(&diags, "lexicon/words-1.ron", &["buy", "comparative"]);
    has(&diags, "lexicon/words-1.ron", &["buy", "mass"]);
    let diags = found(&[("lexicon/words-1.ron", BUY_FORMS, "variants: [(Plural, \"buys\")]")]);
    has(&diags, "lexicon/words-1.ron", &["buy", "variant", "Plural"]);
    let noun = r#"(lemma: "cat", cat: Noun, past: "cat", part: "cat", level: A1),"#;
    let diags = found(&[("lexicon/words-2.ron", HAND_WORD, format!("{HAND_WORD}\n    {noun}").as_str())]);
    has(&diags, "lexicon/words-2.ron", &["cat", "past", "Noun"]);
}

#[test]
fn lexicon_pairs_come_together() {
    let diags = found(&[("lexicon/words-1.ron", BUY_FORMS, "past: \"bought\"")]);
    has(&diags, "lexicon/words-1.ron", &["buy", "past and part"]);
    let adj = r#"(lemma: "good", cat: Adj, comparative: "better", level: A1),"#;
    let diags = found(&[("lexicon/words-2.ron", HAND_WORD, format!("{HAND_WORD}\n    {adj}").as_str())]);
    has(&diags, "lexicon/words-2.ron", &["good", "comparative and superlative"]);
}

#[test]
fn lexicon_mass_excludes_plural() {
    let noun = r#"(lemma: "bread", cat: Noun, mass: true, plural: "breads", level: A1),"#;
    let diags = found(&[("lexicon/words-2.ron", HAND_WORD, format!("{HAND_WORD}\n    {noun}").as_str())]);
    has(&diags, "lexicon/words-2.ron", &["bread", "mass excludes plural"]);
}

#[test]
fn lexicon_forms_only_row_is_bare() {
    let row = r#"(lemma: "many", cat: Adj, comparative: "more", superlative: "most", forms_only: true, level: A1),"#;
    assert!(found(&[("lexicon/words-2.ron", HAND_WORD, format!("{HAND_WORD}\n    {row}").as_str())]).is_empty());
    let row = r#"(lemma: "many", cat: Adj, concept: "Bread", forms_only: true, register: Slang, level: A1),"#;
    let diags = found(&[("lexicon/words-2.ron", HAND_WORD, format!("{HAND_WORD}\n    {row}").as_str())]);
    has(&diags, "lexicon/words-2.ron", &["many", "no concept"]);
    has(&diags, "lexicon/words-2.ron", &["many", "neutral register"]);
    // The pair (lemma, cat) is given once over all rows, forms_only included.
    let row = r#"(lemma: "hand", cat: Verb, forms_only: true, level: A1),"#;
    let diags = found(&[("lexicon/words-2.ron", HAND_WORD, format!("{HAND_WORD}\n    {row}").as_str())]);
    has(&diags, "lexicon/words-2.ron", &["hand", "twice"]);
}

#[test]
fn overlay_lemma_is_a_verb_of_the_lexicon_with_no_concept() {
    let diags = found(&[("lexicon/overlay.ron", "lemma: \"hand\"", "lemma: \"bread\"")]);
    has(&diags, "lexicon/overlay.ron", &["bread", "no verb"]);
    let diags = found(&[("lexicon/overlay.ron", "lemma: \"hand\"", "lemma: \"buy\"")]);
    has(&diags, "lexicon/overlay.ron", &["buy", "concept"]);
}

#[test]
fn overlay_lemma_has_a_valency() {
    let walk = r#"(lemma: "walk", cat: Verb, class: Motion, level: A1),"#;
    let diags = found(&[("lexicon/words-2.ron", HAND_WORD, format!("{HAND_WORD}\n    {walk}").as_str()), ("lexicon/overlay.ron", "lemma: \"hand\"", "lemma: \"walk\"")]);
    has(&diags, "lexicon/overlay.ron", &["walk", "no valency"]);
}

#[test]
fn overlay_concept_is_an_event_of_the_legend() {
    let diags = found(&[("lexicon/overlay.ron", "concept: \"Give\"", "concept: \"Bread\"")]);
    has(&diags, "lexicon/overlay.ron", &["hand", "Bread", "no event"]);
    let diags = found(&[("lexicon/overlay.ron", "concept: \"Give\"", "concept: \"Nope\"")]);
    has(&diags, "lexicon/overlay.ron", &["hand", "Nope", "legend"]);
}

#[test]
fn overlay_gives_each_lemma_once() {
    let diags = found(&[("lexicon/overlay.ron", HAND_OVERLAY, format!("{HAND_OVERLAY}\n    {HAND_OVERLAY}").as_str())]);
    has(&diags, "lexicon/overlay.ron", &["hand", "twice"]);
}

#[test]
fn valency_lemma_charset() {
    let diags = found(&[("valency/verbs-1.ron", "lemma: \"hand\"", "lemma: \"Hand\"")]);
    has(&diags, "valency/verbs-1.ron", &["Hand", "character"]);
}

#[test]
fn valency_gives_each_lemma_once() {
    let diags = found(&[("valency/verbs-1.ron", BUY_VALENCY, format!("{BUY_VALENCY}\n    {BUY_VALENCY}").as_str())]);
    has(&diags, "valency/verbs-1.ron", &["buy", "twice"]);
}

#[test]
fn valency_has_as_many_roles_as_complements() {
    let diags = found(&[("valency/verbs-1.ron", "roles: [Agent, Patient]", "roles: [Agent]")]);
    has(&diags, "valency/verbs-1.ron", &["buy", "2 complements and 1 roles"]);
}

#[test]
fn valency_example_ends_in_a_full_stop() {
    let diags = found(&[("valency/verbs-1.ron", "\"I hand you bread.\"", "\"I hand you bread\"")]);
    has(&diags, "valency/verbs-1.ron", &["hand", "full stop"]);
}

#[test]
fn valency_particle_is_lower_case_letters() {
    let diags = found(&[("valency/verbs-1.ron", "comps: [Np, Np], roles: [Agent, Patient]", "comps: [Np, Particle(\"Away\")], roles: [Agent, Patient]")]);
    has(&diags, "valency/verbs-1.ron", &["buy", "particle", "Away"]);
    let ok = found(&[("valency/verbs-1.ron", "comps: [Np, Np], roles: [Agent, Patient]", "comps: [Np, Particle(\"away\")], roles: [Agent, Patient]")]);
    assert!(ok.is_empty(), "{ok:?}");
}

#[test]
fn grammar_header_is_in_the_first_file_and_only_there() {
    let diags = found(&[("constructions/chart-1.ron", HEADER, "")]);
    has(&diags, "constructions/chart-1.ron", &["no header"]);
    let diags = found(&[("constructions/chart-2.ron", "    items: [", "    header: (classes: [], features: []),\n    items: [")]);
    has(&diags, "constructions/chart-2.ron", &["only the first file"]);
}

#[test]
fn grammar_names_are_unique_within_a_grammar() {
    let diags = found(&[("constructions/chart-1.ron", NP_RULE, format!("{NP_RULE}\n        {NP_RULE}").as_str())]);
    has(&diags, "constructions/chart-1.ron", &["rule Np", "twice"]);
    let diags = found(&[("constructions/chart-1.ron", TEMPLATE, format!("{TEMPLATE}\n        {TEMPLATE}").as_str())]);
    has(&diags, "constructions/chart-1.ron", &["template tpl", "twice"]);
    let diags = found(&[("constructions/chart-2.ron", SEE, format!("{SEE}\n        {SEE}").as_str())]);
    has(&diags, "constructions/chart-2.ron", &["construction i-see", "twice"]);
}

#[test]
fn grammar_template_use_names_a_template_with_as_many_args_as_params() {
    let diags = found(&[("constructions/chart-2.ron", "template: (name: \"tpl\"", "template: (name: \"nope\"")]);
    has(&diags, "constructions/chart-2.ron", &["i-v", "nope"]);
    let diags = found(&[("constructions/chart-2.ron", "args: [\"V\"]", "args: [\"V\", \"V\"]")]);
    has(&diags, "constructions/chart-2.ron", &["i-v", "takes 1 arguments, not 2"]);
}

#[test]
fn grammar_construction_has_a_seq_of_its_own_or_its_templates() {
    let diags = found(&[("constructions/chart-2.ron", "template: (name: \"tpl\", args: [\"V\"]), ", "")]);
    has(&diags, "constructions/chart-2.ron", &["i-v", "no seq"]);
    // A template with no seq gives none either.
    let diags = found(&[("constructions/chart-1.ron", "seq: \"PRON:S P END\", ", "")]);
    has(&diags, "constructions/chart-2.ron", &["i-v", "no seq"]);
}

#[test]
fn grammar_symbols_are_a_class_a_rule_or_a_parameter() {
    let diags = found(&[("constructions/chart-2.ron", "Np? END", "Nq? END")]);
    has(&diags, "constructions/chart-2.ron", &["i-see", "Nq"]);
    let diags = found(&[("constructions/chart-1.ron", "alts: [\"PRON:h\"]", "alts: [\"PRON:h Zed*\"]")]);
    has(&diags, "constructions/chart-1.ron", &["Np", "Zed"]);
    let diags = found(&[("constructions/chart-1.ron", "seq: \"PRON:S P END\"", "seq: \"PRON:S Q END\"")]);
    has(&diags, "constructions/chart-1.ron", &["tpl", "Q"]);
    let diags = found(&[("constructions/chart-2.ron", "args: [\"V\"]", "args: [\"Vv\"]")]);
    has(&diags, "constructions/chart-2.ron", &["i-v", "Vv"]);
}

#[test]
fn grammar_construction_has_means_or_meaning() {
    let diags = found(&[("constructions/chart-2.ron", "means: \"none\", ", "")]);
    has(&diags, "constructions/chart-2.ron", &["i-see", "neither means nor meaning"]);
}

#[test]
fn grammar_nested_constructions_are_named_and_never_cycle() {
    let at = |seq: &str| found(&[("constructions/chart-2.ron", "Np? END", seq)]);
    let ok = at("@i-v? END");
    assert!(ok.is_empty(), "{ok:?}");
    has(&at("@nope END"), "constructions/chart-2.ron", &["i-see", "@nope", "no construction"]);
    has(&at("@i-see? END"), "constructions/chart-2.ron", &["i-see", "names itself"]);
    has(&found(&[("constructions/chart-1.ron", "alts: [\"PRON:h\"]", "alts: [\"PRON:h @i-v\"]")]), "constructions/chart-1.ron", &["Np", "seq only"]);
}

#[test]
fn grammar_agree_lines_have_paths_and_declared_features() {
    let with = |agree: &str| format!("seq: \"PRON:S \\\"see\\\" Np? END\", agree: [\"{agree}\"],");
    let edit = |agree: &str| found(&[("constructions/chart-2.ron", "seq: \"PRON:S \\\"see\\\" Np? END\",", with(agree).as_str())]);
    let ok = edit("S ~ Np : base");
    assert!(ok.is_empty(), "{ok:?}");
    has(&edit("S ~ Np : nope"), "constructions/chart-2.ron", &["i-see", "unknown feature nope"]);
    has(&edit("S Np : base"), "constructions/chart-2.ron", &["i-see", "PATH ~ PATH"]);
}

#[test]
fn a_feature_a_row_asks_of_a_class_is_declared() {
    let ask = |feature: &str| found(&[("constructions/chart-1.ron", "alts: [\"PRON:h\"]", format!("alts: [\"PRON({feature}):h\"]").as_str())]);
    assert!(ask("base").is_empty(), "{:?}", ask("base"));
    has(&ask("theme"), "constructions/chart-1.ron", &["Np", "theme is no feature"]);
}

#[test]
fn grammar_recipe_with_bind_fixed_require_or_ignore_has_a_head() {
    let diags = found(&[("constructions/chart-2.ron", "meaning: (head: \"Have\")", "meaning: (bind: [(role: \"a\", from: \"S\", read: \"Ref\")])")]);
    has(&diags, "constructions/chart-2.ron", &["i-v", "no head"]);
    let diags = found(&[("constructions/chart-2.ron", "meaning: (head: \"Have\")", "meaning: (ignore: [\"x\"])")]);
    has(&diags, "constructions/chart-2.ron", &["i-v", "no head"]);
    let ok = found(&[("constructions/chart-2.ron", "meaning: (head: \"Have\")", "meaning: (direction: Input)")]);
    assert!(ok.is_empty(), "{ok:?}");
}

#[test]
fn manifest_names_only_files_that_exist() {
    let dir = write(&mini());
    let (package, legend) = loaded(&dir);
    fs::remove_file(dir.join("function/classes.ron")).expect("remove");
    let diags = check(&package, &legend);
    let _ = fs::remove_dir_all(&dir);
    has(&diags, "manifest.ron", &["function/classes.ron", "does not exist"]);
}

#[test]
fn manifest_names_no_file_twice() {
    let diags = found(&[("manifest.ron", "\"lexicon/words-2.ron\"", "\"lexicon/words-1.ron\"")]);
    has(&diags, "manifest.ron", &["lexicon/words-1.ron", "named twice"]);
}

#[test]
fn manifest_recipes_name_is_not_an_emit_name() {
    let diags = found(&[("manifest.ron", "recipes: \"meaning.txt\"", "recipes: \"peel.txt\"")]);
    has(&diags, "manifest.ron", &["peel.txt", "emit name"]);
    let diags = found(&[("manifest.ron", "emit: \"peel.txt\"", "emit: \"grammar.txt\"")]);
    has(&diags, "manifest.ron", &["grammar.txt", "twice"]);
}
