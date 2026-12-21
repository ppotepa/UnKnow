//! `lingua LANG words add LEMMA --pos P --level L [--concept C] [--plural W] [--past W] [--part W] [--mass]`: appends one
//! row to a lexicon file, then checks the package from disk. A row the package does not take is not kept.

use std::path::Path;

use lingua_compiler::schema::{Cat, Level};
use lingua_compiler::Diag;

use crate::add::{self, Placed};
use crate::filters::{self, level_text, Options};
use crate::package::{self, shown, Sources};
use crate::words::line_of;

/// One `words add`, as read from the command line.
#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub lemma: String,
    pub cat: Cat,
    pub level: Level,
    pub concept: Option<String>,
    pub plural: Option<String>,
    pub past: Option<String>,
    pub part: Option<String>,
    pub mass: bool,
    /// A lexicon file of the package; the last one when left out.
    pub file: Option<String>,
    pub dry_run: bool,
    pub json: bool,
}

/// Reads the words after `words add`: the lemma, then the options.
pub fn parse(options: &[String]) -> Result<Request, String> {
    let Some((lemma, rest)) = options.split_first() else {
        return Err("words add needs LEMMA".to_string());
    };
    if lemma.is_empty() || lemma.starts_with("--") {
        return Err(format!("words add needs LEMMA, not {lemma:?}"));
    }
    let mut cat = None;
    let mut level = None;
    let mut request = Request {
        lemma: lemma.clone(),
        cat: Cat::Noun,
        level: Level::A1,
        concept: None,
        plural: None,
        past: None,
        part: None,
        mass: false,
        file: None,
        dry_run: false,
        json: false,
    };
    let mut items = Options::new(rest);
    while let Some(option) = items.next_option() {
        match option {
            "--pos" => cat = Some(filters::cat_value(items.value(option)?)?),
            "--level" => level = Some(filters::level_value(items.value(option)?)?),
            "--concept" => request.concept = Some(items.value(option)?.to_string()),
            "--plural" => request.plural = Some(items.value(option)?.to_string()),
            "--past" => request.past = Some(items.value(option)?.to_string()),
            "--part" => request.part = Some(items.value(option)?.to_string()),
            "--file" => request.file = Some(items.value(option)?.to_string()),
            "--mass" => request.mass = true,
            "--dry-run" => request.dry_run = true,
            "--json" => request.json = true,
            other => {
                return Err(format!(
                    "words add takes --pos, --level, --concept, --plural, --past, --part, --file, --mass, --dry-run \
                     and --json; not {other}"
                ))
            }
        }
    }
    request.cat = cat.ok_or("words add needs --pos noun|verb|adj|adv")?;
    request.level = level.ok_or("words add needs --level A1..C2")?;
    Ok(request)
}

/// Adds the row and prints the answer; the exit code is 0 when the row is kept or a dry run, 1 when the package has a
/// problem, 2 for bad use.
pub fn run(dir: &Path, request: &Request) -> i32 {
    add::print(answer(dir, request))
}

/// The answer: the exit code and the text printed. `Err` is bad use (a file that is no lexicon file).
pub fn answer(dir: &Path, request: &Request) -> Result<(i32, String), String> {
    let (package, _) = match package::checked(dir) {
        Ok(found) => found,
        Err(problems) => return Ok((1, package::problems_text(&problems, request.json))),
    };
    let rel = match &request.file {
        Some(file) if package.lexicon.iter().any(|(rel, _)| rel == file) => file.clone(),
        Some(file) => return Err(format!("--file {file} is no lexicon file of the package")),
        None => package.lexicon.last().map(|(rel, _)| rel.clone()).ok_or("the package has no lexicon file")?,
    };
    let sources = Sources::of(&package);
    for (part_rel, part) in &package.lexicon {
        if let Some(index) = part.words.iter().position(|word| word.lemma == request.lemma && word.cat == request.cat) {
            let line = line_of(sources.text(part_rel), &part.words, index);
            let message = format!("{} {:?} is in the lexicon already", request.lemma, request.cat);
            let diag = Diag::new(shown(&package, part_rel), line, message);
            return Ok((1, package::problems_text(&[diag], request.json)));
        }
    }
    let text = add::read(dir, &rel)?;
    let (new_text, line, item) = add::insert(&text, "words: [", |indent| row(indent, request))?;
    let placed = Placed { file: shown(&package, &rel), line, item };
    add::finish(dir, &rel, &text, &new_text, &placed, request.dry_run, request.json)
}

/// The row of a word as the lexicon writes it: its fields in one line, with the indent of the list.
fn row(indent: &str, request: &Request) -> String {
    let mut fields = vec![format!("lemma: {}", add::ron_string(&request.lemma)), format!("cat: {:?}", request.cat)];
    if let Some(concept) = &request.concept {
        fields.push(format!("concept: {}", add::ron_string(concept)));
    }
    if let Some(plural) = &request.plural {
        fields.push(format!("plural: {}", add::ron_string(plural)));
    }
    if let Some(past) = &request.past {
        fields.push(format!("past: {}", add::ron_string(past)));
    }
    if let Some(part) = &request.part {
        fields.push(format!("part: {}", add::ron_string(part)));
    }
    if request.mass {
        fields.push("mass: true".to_string());
    }
    fields.push(format!("level: {}", level_text(request.level)));
    format!("{indent}({}),", fields.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture::{self, check_object};
    use std::fs;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    /// The lexicon file of the fixture, as it is on disk.
    fn lexicon_text(dir: &Path) -> String {
        fs::read_to_string(dir.join("lexicon/words-1.ron")).expect("the fixture lexicon is read")
    }

    #[test]
    fn words_add_appends_one_row_that_loads() {
        let dir = fixture::write("wa-one");
        let before = lexicon_text(&dir);
        let request = parse(&argv(&["dog", "--pos", "noun", "--level", "A1", "--plural", "dogs"])).unwrap();
        let (code, text) = answer(&dir, &request).unwrap();
        assert_eq!(code, 0, "{text}");
        assert!(text.starts_with("added\t"), "{text}");
        let after = lexicon_text(&dir);
        assert_eq!(after.lines().count(), before.lines().count() + 1);
        let mut lines: Vec<&str> = after.lines().collect();
        let at = lines.iter().position(|line| line.contains("lemma: \"dog\"")).expect("the row is in the file");
        assert_eq!(lines[at], "    (lemma: \"dog\", cat: Noun, plural: \"dogs\", level: A1),");
        lines.remove(at);
        assert_eq!(format!("{}\n", lines.join("\n")), before);
        let package = lingua_compiler::load(&dir).expect("the package loads");
        assert!(package.lexicon[0].1.words.iter().any(|word| word.lemma == "dog" && word.plural.as_deref() == Some("dogs")));
    }

    #[test]
    fn words_add_refuses_a_lemma_already_there() {
        let dir = fixture::write("wa-dup");
        let before = lexicon_text(&dir);
        let request = parse(&argv(&["give", "--pos", "verb", "--level", "A1"])).unwrap();
        let (code, text) = answer(&dir, &request).unwrap();
        assert_eq!(code, 1);
        assert!(text.contains("give Verb is in the lexicon already"), "{text}");
        assert!(text.contains("lexicon/words-1.ron:3"), "{text}");
        assert_eq!(lexicon_text(&dir), before);
    }

    #[test]
    fn a_row_that_breaks_the_package_is_taken_back() {
        let dir = fixture::write("wa-break");
        let before = lexicon_text(&dir);
        let request = parse(&argv(&["zorb", "--pos", "noun", "--level", "A1", "--concept", "NoSuchConcept"])).unwrap();
        let (code, text) = answer(&dir, &request).unwrap();
        assert_eq!(code, 1);
        assert!(text.contains("unknown concept NoSuchConcept"), "{text}");
        assert_eq!(lexicon_text(&dir), before);
    }

    #[test]
    fn dry_run_writes_nothing() {
        let dir = fixture::write("wa-dry");
        let before = lexicon_text(&dir);
        let request = parse(&argv(&["dog", "--pos", "noun", "--level", "A1", "--dry-run"])).unwrap();
        let (code, text) = answer(&dir, &request).unwrap();
        assert_eq!(code, 0);
        assert!(text.starts_with("dry run\t"), "{text}");
        assert!(text.contains("(lemma: \"dog\", cat: Noun, level: A1),"), "{text}");
        assert_eq!(lexicon_text(&dir), before);
    }

    #[test]
    fn words_add_answers_in_json() {
        let dir = fixture::write("wa-json");
        let request = parse(&argv(&["dog", "--pos", "noun", "--level", "A1", "--json", "--dry-run"])).unwrap();
        let (code, text) = answer(&dir, &request).unwrap();
        assert_eq!(code, 0);
        check_object(&text, &["ok", "dry_run", "file", "line", "row"]);
        let refused = parse(&argv(&["give", "--pos", "verb", "--level", "A1", "--json"])).unwrap();
        let (code, text) = answer(&dir, &refused).unwrap();
        assert_eq!(code, 1);
        check_object(&text, &["ok", "problems"]);
    }

    #[test]
    fn a_file_that_is_no_lexicon_file_is_bad_use() {
        let dir = fixture::write("wa-file");
        let request = parse(&argv(&["dog", "--pos", "noun", "--level", "A1", "--file", "constructions/one.ron"])).unwrap();
        assert!(answer(&dir, &request).is_err());
    }

    #[test]
    fn bad_use_is_an_error_before_anything_is_read() {
        assert!(parse(&argv(&[])).is_err());
        assert!(parse(&argv(&["dog", "--level", "A1"])).is_err());
        assert!(parse(&argv(&["dog", "--pos", "noun"])).is_err());
        assert!(parse(&argv(&["dog", "--pos", "adjective", "--level", "A1"])).is_err());
        assert!(parse(&argv(&["dog", "--pos", "noun", "--level", "A1", "--frob"])).is_err());
    }
}
