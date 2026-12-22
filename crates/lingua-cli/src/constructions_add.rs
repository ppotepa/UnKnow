//! `lingua LANG constructions add NAME --grammar G --seq "ITEMS" --means TEXT --example "LINE" [--level L] [--formula WHY]`: appends one
//! construction block to a grammar file, then checks the package from disk. A block the package does not take is not kept.

use std::path::Path;

use lingua_compiler::schema::Level;
use lingua_compiler::Diag;

use crate::add::{self, Placed};
use crate::filters::{self, level_text, Options};
use crate::package::{self, nth_line, shown, Sources};

/// One `constructions add`, as read from the command line.
#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub name: String,
    /// The grammar by its emitted name, with or without `.txt`.
    pub grammar: String,
    pub seq: String,
    pub means: String,
    pub example: String,
    /// Why a line with no slot is a formula; the package refuses such a line without it.
    pub formula: Option<String>,
    pub level: Option<Level>,
    /// A file of the grammar; the last one of the grammar when left out.
    pub file: Option<String>,
    pub dry_run: bool,
    pub json: bool,
}

/// Reads the words after `constructions add`: the name, then the options. A text option is never empty.
pub fn parse(options: &[String]) -> Result<Request, String> {
    let Some((name, rest)) = options.split_first() else {
        return Err("constructions add needs NAME".to_string());
    };
    if name.is_empty() || name.starts_with("--") {
        return Err(format!("constructions add needs NAME, not {name:?}"));
    }
    let mut request = Request {
        name: name.clone(),
        grammar: String::new(),
        seq: String::new(),
        means: String::new(),
        example: String::new(),
        formula: None,
        level: None,
        file: None,
        dry_run: false,
        json: false,
    };
    let (mut grammar, mut seq, mut means, mut example) = (None, None, None, None);
    let mut items = Options::new(rest);
    while let Some(option) = items.next_option() {
        match option {
            "--grammar" => grammar = Some(text_value(&mut items, option)?),
            "--seq" => seq = Some(text_value(&mut items, option)?),
            "--means" => means = Some(text_value(&mut items, option)?),
            "--example" => example = Some(text_value(&mut items, option)?),
            "--formula" => request.formula = Some(text_value(&mut items, option)?),
            "--level" => request.level = Some(filters::level_value(items.value(option)?)?),
            "--file" => request.file = Some(items.value(option)?.to_string()),
            "--dry-run" => request.dry_run = true,
            "--json" => request.json = true,
            other => {
                return Err(format!(
                    "constructions add takes --grammar, --seq, --means, --example, --formula, --level, --file, --dry-run and --json; not {other}"
                ))
            }
        }
    }
    request.grammar = grammar.ok_or("constructions add needs --grammar NAME")?;
    request.seq = seq.ok_or("constructions add needs --seq \"ITEMS\"")?;
    request.means = means.ok_or("constructions add needs --means TEXT")?;
    request.example = example.ok_or("constructions add needs --example \"LINE\"")?;
    Ok(request)
}

/// The value of an option that takes a text; an empty text is an error.
fn text_value(items: &mut Options, option: &str) -> Result<String, String> {
    let value = items.value(option)?;
    if value.is_empty() {
        return Err(format!("{option} needs a text"));
    }
    Ok(value.to_string())
}

/// Adds the block and prints the answer; the exit code is 0 when the block is kept or a dry run, 1 when the package has a
/// problem, 2 for bad use.
pub fn run(dir: &Path, request: &Request) -> i32 {
    add::print(answer(dir, request))
}

/// The answer: the exit code and the text printed. `Err` is bad use (a grammar or a file the package does not hold).
pub fn answer(dir: &Path, request: &Request) -> Result<(i32, String), String> {
    let (package, _) = match package::checked(dir) {
        Ok(found) => found,
        Err(problems) => return Ok((1, package::problems_text(&problems, request.json))),
    };
    let emit = package::emit_name(&request.grammar);
    let grammar = package
        .grammars
        .iter()
        .find(|grammar| grammar.emit == emit)
        .ok_or_else(|| format!("no grammar named {}", request.grammar))?;
    if let Some(view) = package.grammars.iter().flat_map(package::views).find(|view| view.block.name == request.name) {
        let sources = Sources::of(&package);
        let line = nth_line(sources.text(view.file), &format!("name: \"{}\"", request.name), 0);
        let message = format!("construction {} is in the grammars already", request.name);
        let diag = Diag::new(shown(&package, view.file), line, message);
        return Ok((1, package::problems_text(&[diag], request.json)));
    }
    let rel = match &request.file {
        Some(file) if grammar.files.iter().any(|(rel, _)| rel == file) => file.clone(),
        Some(file) => return Err(format!("--file {file} is no file of grammar {}", request.grammar)),
        // the shared parts a grammar takes stand after its own files, and hold no construction
        None => grammar.files.iter().rfind(|(rel, _)| !package.manifest.parts.contains(rel)).map(|(rel, _)| rel.clone()).ok_or("the grammar names no file")?,
    };
    let text = add::read(dir, &rel)?;
    let (new_text, line, item) = add::insert(&text, "items: [", |indent| block(indent, request))?;
    let placed = Placed { file: shown(&package, &rel), line, item };
    add::finish(dir, &rel, &text, &new_text, &placed, request.dry_run, request.json)
}

/// The block of a construction as the grammar writes it, one field to a line, at the indent of the list.
fn block(indent: &str, request: &Request) -> String {
    let inner = format!("{indent}    ");
    let mut lines = vec![
        format!("{indent}Construction("),
        format!("{inner}name: {},", add::ron_string(&request.name)),
        format!("{inner}seq: {},", add::ron_string(&request.seq)),
        format!("{inner}means: {},", add::ron_string(&request.means)),
    ];
    if let Some(why) = &request.formula {
        lines.push(format!("{inner}formula: {},", add::ron_string(why)));
    }
    if let Some(level) = request.level {
        lines.push(format!("{inner}level: {},", level_text(level)));
    }
    lines.push(format!("{inner}examples: [{}],", add::ron_string(&request.example)));
    lines.push(format!("{indent}),"));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture::{self, check_object};
    use std::fs;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    fn grammar_text(dir: &Path) -> String {
        fs::read_to_string(dir.join("constructions/one.ron")).expect("the fixture grammar is read")
    }

    #[test]
    fn constructions_add_appends_a_block_that_compiles() {
        let dir = fixture::write("ca-one");
        let before = grammar_text(&dir);
        let request = parse(&argv(&[
            "say-hi",
            "--grammar",
            "grammar",
            "--seq",
            "\"hi\" END",
            "--means",
            "none",
            "--formula",
            "a word of greeting",
            "--example",
            "Hi.",
            "--level",
            "a1",
        ]))
        .unwrap();
        let (code, text) = answer(&dir, &request).unwrap();
        assert_eq!(code, 0, "{text}");
        let after = grammar_text(&dir);
        // The block has eight lines: its head, five fields (formula and level included), the examples and its close.
        assert_eq!(after.lines().count(), before.lines().count() + 8, "{after}");
        assert!(after.contains("\n        Construction(\n            name: \"say-hi\",\n            seq: \"\\\"hi\\\" END\","), "{after}");
        assert!(after.contains("            level: A1,\n            examples: [\"Hi.\"],\n        ),\n    ],"), "{after}");
        let package = lingua_compiler::load(&dir).expect("the package loads");
        let constructions: Vec<&str> = package.grammars[0].files[0]
            .1
            .items
            .iter()
            .filter_map(|item| match item {
                lingua_compiler::schema::Item::Construction(block) => Some(block.name.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(constructions.last(), Some(&"say-hi"));
    }

    #[test]
    fn constructions_add_refuses_a_name_already_there() {
        let dir = fixture::write("ca-dup");
        let before = grammar_text(&dir);
        let request = parse(&argv(&["greet", "--grammar", "grammar", "--seq", "\"hi\" END", "--means", "none", "--formula", "a word of greeting", "--example", "Hi."])).unwrap();
        let (code, text) = answer(&dir, &request).unwrap();
        assert_eq!(code, 1);
        assert!(text.contains("construction greet is in the grammars already"), "{text}");
        assert_eq!(grammar_text(&dir), before);
    }

    #[test]
    fn constructions_add_takes_back_a_block_the_package_refuses() {
        let dir = fixture::write("ca-break");
        let before = grammar_text(&dir);
        let request = parse(&argv(&["bad", "--grammar", "grammar", "--seq", "NoSuchClass END", "--means", "none", "--example", "No."])).unwrap();
        let (code, text) = answer(&dir, &request).unwrap();
        assert_eq!(code, 1);
        assert!(text.contains("NoSuchClass is no class and no rule"), "{text}");
        assert_eq!(grammar_text(&dir), before);
    }

    #[test]
    fn constructions_add_dry_run_writes_nothing_and_answers_in_json() {
        let dir = fixture::write("ca-dry");
        let before = grammar_text(&dir);
        let request = parse(&argv(&["say-hi", "--grammar", "grammar.txt", "--seq", "\"hi\" END", "--means", "none", "--formula", "a word of greeting", "--example", "Hi.", "--dry-run", "--json"])).unwrap();
        let (code, text) = answer(&dir, &request).unwrap();
        assert_eq!(code, 0);
        check_object(&text, &["ok", "dry_run", "file", "line", "row"]);
        assert_eq!(grammar_text(&dir), before);
        let refused = parse(&argv(&["greet", "--grammar", "grammar", "--seq", "\"hi\" END", "--means", "none", "--formula", "a word of greeting", "--example", "Hi.", "--json"])).unwrap();
        let (code, text) = answer(&dir, &refused).unwrap();
        assert_eq!(code, 1);
        check_object(&text, &["ok", "problems"]);
    }

    #[test]
    fn an_unknown_grammar_or_file_is_bad_use() {
        let dir = fixture::write("ca-bad");
        let unknown = parse(&argv(&["x", "--grammar", "nosuch", "--seq", "\"hi\" END", "--means", "none", "--formula", "a word of greeting", "--example", "Hi."])).unwrap();
        assert!(answer(&dir, &unknown).is_err());
        let wrong_file = parse(&argv(&["x", "--grammar", "grammar", "--seq", "\"hi\" END", "--means", "none", "--formula", "a word of greeting", "--example", "Hi.", "--file", "lexicon/words-1.ron"])).unwrap();
        assert!(answer(&dir, &wrong_file).is_err());
    }

    #[test]
    fn bad_use_is_an_error() {
        assert!(parse(&argv(&["x", "--grammar", "g", "--seq", "", "--means", "m", "--example", "e"])).is_err());
        assert!(parse(&argv(&["x", "--grammar", "g", "--seq", "s", "--means", "m"])).is_err());
        assert!(parse(&argv(&["x", "--grammar", "g", "--seq", "s", "--means", "m", "--example", "e", "--level", "Z9"])).is_err());
        assert!(parse(&argv(&["--grammar", "g"])).is_err());
    }
}
