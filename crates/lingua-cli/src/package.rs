//! Where a package is, how it is read, how its problems and answers are printed, and the texts that the answers point
//! into (the file and the line where a row is written).

use std::fs;
use std::path::{Path, PathBuf};

use lingua_compiler::schema::{Block, Direction, Item, Level, Recipe};
use lingua_compiler::{check, load, Diag, Grammar, Legend, Package};

use crate::json;

/// The package folder `ROOT/languages/LANG`. ROOT is `--root`, or else the nearest folder at or above the current
/// one that has a `languages` folder. A folder without a `manifest.ron` is an unreadable package.
pub fn folder(root: Option<&Path>, lang: &str) -> Result<PathBuf, String> {
    let root = match root {
        Some(root) => root.to_path_buf(),
        None => discover()?,
    };
    let dir = root.join("languages").join(lang);
    let manifest = dir.join("manifest.ron");
    if !manifest.is_file() {
        return Err(format!("cannot read {}", manifest.display()));
    }
    Ok(dir)
}

fn discover() -> Result<PathBuf, String> {
    let here = std::env::current_dir().map_err(|e| format!("cannot read the current folder: {e}"))?;
    here.ancestors()
        .find(|dir| dir.join("languages").is_dir())
        .map(Path::to_path_buf)
        .ok_or_else(|| "no languages folder at or above the current folder; give --root DIR".to_string())
}

/// The package read, its legend read, and checked: what `compile` and `validate` work on.
pub fn checked(dir: &Path) -> Result<(Package, Legend), Vec<Diag>> {
    let package = load(dir)?;
    let legend = Legend::read(&package.root.join(&package.manifest.legend))?;
    let problems = check(&package, &legend);
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok((package, legend))
}

/// Prints the problems, as `problems_text` gives them.
pub fn print_problems(problems: &[Diag], as_json: bool) {
    print!("{}", problems_text(problems, as_json));
}

/// The problems as text: one line each, or with `as_json` one object `{"ok":..,"problems":[..]}`. Without problems a
/// plain run gives `ok`.
pub fn problems_text(problems: &[Diag], as_json: bool) -> String {
    if as_json {
        let items: Vec<String> = problems
            .iter()
            .map(|problem| {
                json::object(&[
                    ("file", json::string(&problem.file)),
                    ("line", problem.line.to_string()),
                    ("message", json::string(&problem.message)),
                ])
            })
            .collect();
        let ok = problems.is_empty().to_string();
        format!("{}\n", json::object(&[("ok", ok), ("problems", json::array(&items))]))
    } else if problems.is_empty() {
        "ok\n".to_string()
    } else {
        problems.iter().map(|problem| format!("{problem}\n")).collect()
    }
}

/// A construction as the questions see it: its grammar and file, and the template it is made from, if any. `seq`,
/// `means`, `meaning` and `level` give the field the construction has, or else the template's; the flag says `true`
/// for the template's.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub grammar: &'a str,
    pub file: &'a str,
    pub block: &'a Block,
    pub template: Option<&'a Block>,
}

impl<'a> View<'a> {
    pub fn seq(self) -> Option<(&'a str, bool)> {
        own_or(self.block.seq.as_deref(), self.template.and_then(|t| t.seq.as_deref()))
    }

    pub fn means(self) -> Option<(&'a str, bool)> {
        own_or(self.block.means.as_deref(), self.template.and_then(|t| t.means.as_deref()))
    }

    pub fn meaning(self) -> Option<(&'a Recipe, bool)> {
        own_or(self.block.meaning.as_ref(), self.template.and_then(|t| t.meaning.as_ref()))
    }

    pub fn level(self) -> Option<(Level, bool)> {
        own_or(self.block.level, self.template.and_then(|t| t.level))
    }

    /// What the construction means: the head of its meaning.
    pub fn head(self) -> Option<&'a str> {
        self.meaning().and_then(|(recipe, _)| recipe.head.as_deref())
    }

    pub fn direction(self) -> Option<&'a Direction> {
        self.meaning().and_then(|(recipe, _)| recipe.direction.as_ref())
    }
}

fn own_or<T>(own: Option<T>, template: Option<T>) -> Option<(T, bool)> {
    match (own, template) {
        (Some(value), _) => Some((value, false)),
        (None, Some(value)) => Some((value, true)),
        (None, None) => None,
    }
}

/// The constructions of a grammar, in the order of its files, each with the template it is made from.
pub fn views(grammar: &Grammar) -> Vec<View<'_>> {
    let templates: Vec<&Block> = grammar
        .files
        .iter()
        .flat_map(|(_, file)| file.items.iter())
        .filter_map(|item| match item {
            Item::Template(block) => Some(block),
            _ => None,
        })
        .collect();
    let mut found = Vec::new();
    for (rel, file) in &grammar.files {
        for item in &file.items {
            if let Item::Construction(block) = item {
                let template = block
                    .template
                    .as_ref()
                    .and_then(|used| templates.iter().copied().find(|t| t.name == used.name));
                found.push(View { grammar: grammar.emit.as_str(), file: rel.as_str(), block, template });
            }
        }
    }
    found
}

/// The name of a grammar as a user gives it: `turns` and `turns.txt` name the same text.
pub fn emit_name(name: &str) -> String {
    if name.ends_with(".txt") {
        name.to_string()
    } else {
        format!("{name}.txt")
    }
}

/// Loads the package and answers one question about it. An answer is printed. A question the package has no answer for
/// (a name it does not hold) is one line on stderr and exit 1. A package that does not load prints its problems, as
/// `validate` does, and exits 1.
pub fn run_on(dir: &Path, as_json: bool, question: impl FnOnce(&Package) -> Result<String, String>) -> i32 {
    let package = match load(dir) {
        Ok(package) => package,
        Err(problems) => {
            print_problems(&problems, as_json);
            return 1;
        }
    };
    match question(&package) {
        Ok(text) => {
            print!("{text}");
            0
        }
        Err(message) => {
            eprintln!("lingua: {message}");
            1
        }
    }
}

/// The path a report names a file of the package by: the folder, then the relative path, with `/`.
pub fn shown(package: &Package, rel: &str) -> String {
    let root = package.root.to_string_lossy().replace('\\', "/");
    format!("{}/{}", root.trim_end_matches('/'), rel)
}

/// The texts of the files that answers point into, by path relative to the package folder.
pub struct Sources {
    files: Vec<(String, String)>,
}

impl Sources {
    /// Reads the lexicon, the overlay, the valency and the grammars. A file that cannot be read is empty, and a row in
    /// it then reports line 0.
    pub fn of(package: &Package) -> Sources {
        let mut rels: Vec<&str> = package.lexicon.iter().map(|(rel, _)| rel.as_str()).collect();
        rels.push(package.overlay.0.as_str());
        rels.extend(package.valency.iter().map(|(rel, _)| rel.as_str()));
        for grammar in &package.grammars {
            rels.extend(grammar.files.iter().map(|(rel, _)| rel.as_str()));
        }
        let files = rels
            .into_iter()
            .map(|rel| (rel.to_string(), fs::read_to_string(package.root.join(rel)).unwrap_or_default()))
            .collect();
        Sources { files }
    }

    /// The text of a file, or `""` when it was not read.
    pub fn text(&self, rel: &str) -> &str {
        self.files.iter().find(|(name, _)| name == rel).map_or("", |(_, text)| text.as_str())
    }
}

/// The line (1-based) of the `nth` line, counted from 0, of `text` that holds `needle`, outside comment lines. 0 when
/// there is no such line.
pub fn nth_line(text: &str, needle: &str, nth: usize) -> u32 {
    text.lines()
        .enumerate()
        .filter(|(_, line)| {
            let start = line.trim_start();
            !start.starts_with("//") && !start.starts_with('#') && line.contains(needle)
        })
        .nth(nth)
        .map_or(0, |(index, _)| index as u32 + 1)
}

/// A small package for the tests: it is written into a folder of its own under the temp folder.
#[cfg(test)]
pub mod fixture {
    use std::fs;
    use std::path::PathBuf;

    use lingua_compiler::Package;

    const FILES: &[(&str, &str)] = &[
        ("manifest.ron", MANIFEST),
        ("lexicon/words-1.ron", LEXICON),
        ("lexicon/overlay.ron", OVERLAY),
        ("valency/verbs-1.ron", VALENCY),
        ("function/classes.ron", FUNCTION),
        ("semantics/families.ron", FAMILIES),
        ("constructions/one.ron", GRAMMAR),
        ("catalogue/a1.ron", CATALOGUE_A1),
        ("catalogue/a2.ron", CATALOGUE_A2),
        ("examples.tsv", PINS),
        ("legend.tsv", LEGEND),
    ];

    /// The concepts the fixture uses, as the legend file gives them: a header, then concept, class, signature and joins.
    const LEGEND: &str = "concept\tclass\tsignature\tjoins\tlegend version 2\n\
        Give\tevent\tagent theme recipient\tenglish Give\n\
        Bread\tthing\t\tenglish Bread\n";

    const MANIFEST: &str = r##"#![enable(implicit_some, unwrap_variant_newtypes)]
Manifest(
    language: "xx",
    legend: "legend.tsv",
    lexicon: ["lexicon/words-1.ron"],
    overlay: "lexicon/overlay.ron",
    valency: ["valency/verbs-1.ron"],
    function: "function/classes.ron",
    grammars: [
        GrammarEntry(emit: "grammar.txt", files: ["constructions/one.ron"]),
    ],
    families: "semantics/families.ron",
    sections: [],
    catalogue: ["catalogue/a1.ron", "catalogue/a2.ron"],
)
"##;

    /// Seven rows over A1 and A2. Against the recorded answers below: `greeting` agrees (read); `farewell` is the one
    /// disagreement (yes against none); `sorry` is weak, and agrees; `no-thanks` agrees (no against none); `it-cleft`
    /// agrees (read); `wh-cleft` has no recorded answer; `polite` agrees (no against none).
    const CATALOGUE_A1: &str = r##"#![enable(implicit_some, unwrap_variant_newtypes)]
Catalogue(rows: [
    (id: "a1.function.greeting", level: "A1", area: "function", name: "greeting", example: "Hello.", read: "yes", written: "yes", composed: "yes"),
    (id: "a1.function.farewell", level: "A1", area: "function", name: "farewell", example: "Goodbye.", read: "yes", written: "no"),
    (id: "a1.act.sorry", level: "A1", area: "act", name: "sorry", example: "Sorry.", read: "yes", written: "yes"),
    (id: "a1.act.no-thanks", level: "A1", area: "act", name: "no thanks", example: "No, thanks.", read: "no", written: "no", composed: "no"),
])
"##;

    const CATALOGUE_A2: &str = r##"#![enable(implicit_some, unwrap_variant_newtypes)]
Catalogue(rows: [
    (id: "a2.emphasis.it-cleft", level: "A2", area: "emphasis", name: "it-cleft", example: "It is the bread.", read: "yes", written: "yes"),
    (id: "a2.emphasis.wh-cleft", level: "A2", area: "emphasis", name: "wh-cleft", example: "What I need is bread.", read: "yes", written: "no"),
    (id: "a2.act.polite", level: "A2", area: "act", name: "polite", example: "Good day.", read: "no", written: "no"),
])
"##;

    /// The recorded answers: the tab-separated table rows, one the battery's (not the catalogue's) with the same name.
    const PINS: &str = concat!(
        "source\tid\tlevel\tline\tstate\tact\tmcl\n",
        "table\tfunction/greeting\tA1\tHello.\tread\tGreet\tmcl1 Greet\n",
        "table\tfunction/farewell\tA1\tGoodbye.\tnone\tFarewell\tmcl1 Farewell\n",
        "table\tact/sorry\tA1\tSorry.\tweak\tApologise\tmcl1 Apologise\n",
        "table\tact/no thanks\tA1\tNo, thanks.\tnone\tRefuse\tmcl1 Refuse\n",
        "table\temphasis/it-cleft\tA2\tIt is the bread.\tread\tCleft\tmcl1 Cleft\n",
        "table\tact/polite\tA2\tGood day.\tnone\tGreet\tmcl1 Greet\n",
        "battery\tfunction/greeting\tA1\tHello.\tnone\tGreet\tmcl1 Greet\n",
    );

    /// Line 3 is `give`, line 5 is `hand`.
    const LEXICON: &str = r##"#![enable(implicit_some, unwrap_variant_newtypes)]
Lexicon(words: [
    (lemma: "give", cat: Verb, concept: "Give", past: "gave", part: "given", variants: [(Past, "gived")], class: Transfer, level: A1),
    (lemma: "bread", cat: Noun, concept: "Bread", mass: true, level: A1),
    (lemma: "hand", cat: Verb, class: Transfer, level: A2),
    (lemma: "quickly", cat: Adv, register: Informal, level: B2),
    (lemma: "child", cat: Noun, plural: "children", forms_only: true, level: B1),
])
"##;

    const OVERLAY: &str = r##"#![enable(implicit_some, unwrap_variant_newtypes)]
Overlay(verbs: [
    (lemma: "hand", concept: "Give"),
])
"##;

    /// Line 3 is `give`.
    const VALENCY: &str = r##"#![enable(implicit_some, unwrap_variant_newtypes)]
Valency(verbs: [
    (lemma: "give", class: Transfer, patterns: [
        (comps: [Np, PpTo], roles: [Theme, Recipient], example: "I give the bread to you."),
        (comps: [Np, Np2], roles: [Recipient, Theme], example: "I give you the bread."),
    ]),
    (lemma: "hand", class: Transfer, patterns: [
        (comps: [Np, PpTo], roles: [Theme, Recipient], example: "She hands the cup to me."),
    ]),
])
"##;

    const FUNCTION: &str = r##"#![enable(implicit_some, unwrap_variant_newtypes)]
FunctionWords(rows: [
    (word: "the", class: "DET"),
])
"##;

    const FAMILIES: &str = r##"#![enable(implicit_some, unwrap_variant_newtypes)]
Families(items: [])
"##;

    /// `i-do` takes its seq, means and level from the template `statement`; `greet` has a meaning with a head;
    /// `i-see` has only a means; `bare` has neither a level nor a meaning.
    const GRAMMAR: &str = r##"#![enable(implicit_some, unwrap_variant_newtypes)]
GrammarFile(
    header: (
        classes: ["PRON", "NP", "END", "AUX"],
        features: ["base", "past"],
        open: ["NP"],
    ),
    items: [
        Rule(name: "Np", alts: ["PRON:h", "NP"]),
        Template(
            name: "statement",
            params: ["AUX"],
            seq: "PRON:S AUX:x END",
            means: "clause tell",
            level: A2,
        ),
        Construction(
            name: "i-do",
            template: (name: "statement", args: ["do"]),
            examples: ["I do."],
        ),
        Construction(
            name: "i-see",
            seq: "PRON:S \"see\" END",
            means: "none",
            level: A1,
            examples: ["I see."],
        ),
        Construction(
            name: "greet",
            formula: "a word of greeting",
            seq: "\"hi\" END",
            meaning: (
                head: "Greet",
                bind: [(role: "agent", from: "a", read: "Ref")],
                direction: Input,
            ),
            level: A1,
            covers: ["a1.function.greeting"],
            penalty: 2,
        ),
        Construction(
            name: "bare",
            formula: "a word of assent",
            seq: "\"ok\" END",
            means: "none",
        ),
    ],
)
"##;

    /// Writes the fixture as `languages/xx` under a folder named by `tag` in the temp folder, and returns that folder.
    pub fn write(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("lingua-cli-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let dir = root.join("languages").join("xx");
        for (rel, text) in FILES {
            let path = dir.join(rel);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("the fixture folder can be made");
            fs::write(&path, text).expect("the fixture can be written");
        }
        dir
    }

    /// The fixture, written and loaded.
    pub fn package(tag: &str) -> Package {
        lingua_compiler::load(&write(tag)).expect("the fixture loads")
    }

    /// A hand check of a JSON object: it opens and closes, its braces and brackets balance outside strings, and each
    /// key is written as `"key":`.
    pub fn check_object(text: &str, keys: &[&str]) {
        let text = text.trim_end();
        assert!(text.starts_with('{') && text.ends_with('}'), "not one object: {text}");
        let (mut depth, mut in_string, mut escaped) = (0i32, false, false);
        for c in text.chars() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    in_string = false;
                }
                continue;
            }
            match c {
                '"' => in_string = true,
                '{' | '[' => depth += 1,
                '}' | ']' => depth -= 1,
                _ => {}
            }
            assert!(depth >= 0, "unbalanced brackets: {text}");
        }
        assert!(!in_string && depth == 0, "brackets or quotes do not close: {text}");
        for key in keys {
            assert!(text.contains(&format!("\"{key}\":")), "no key {key} in {text}");
        }
    }
}
