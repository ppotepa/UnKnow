//! `lingua LANG words list|show|search`: the words of the lexicon with their filters, one lemma with its rows and its
//! valency, and a search through the lemmas and the irregular forms.
//!
//! The concept of a verb that the lexicon does not name is the one the overlay gives it.

use lingua_compiler::schema::{Cat, Level, Register, VerbValency, Word};
use lingua_compiler::Package;

use crate::filters::{self, comps_of, dash, joined, level_text, lower, pattern_json, roles_of, row, Options};
use crate::json;
use crate::package::{nth_line, shown, Sources};

/// What `words list` keeps: every filter given must hold.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct WordFilter {
    pub pos: Option<Cat>,
    pub level: Option<Level>,
    pub register: Option<Register>,
    pub concept: Option<String>,
    pub irregular: bool,
}

/// One `words` question, as read from the command line.
#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    List { filter: WordFilter, json: bool },
    Show { lemma: String, json: bool },
    Search { text: String, json: bool },
}

impl Request {
    pub fn json(&self) -> bool {
        match self {
            Request::List { json, .. } | Request::Show { json, .. } | Request::Search { json, .. } => *json,
        }
    }
}

/// Reads the words after `words`: `list`, `show LEMMA` or `search TEXT`, each with `--json` or without.
pub fn parse(options: &[String]) -> Result<Request, String> {
    let Some((sub, rest)) = options.split_first() else {
        return Err("words needs list, show LEMMA or search TEXT".to_string());
    };
    match sub.as_str() {
        "list" => {
            let (filter, json) = list_options(rest)?;
            Ok(Request::List { filter, json })
        }
        "show" => {
            let (lemma, json) = one_word(rest, "words show", "LEMMA")?;
            Ok(Request::Show { lemma, json })
        }
        "search" => {
            let (text, json) = one_word(rest, "words search", "TEXT")?;
            Ok(Request::Search { text, json })
        }
        other => Err(format!("words takes list, show or search, not {other}")),
    }
}

fn list_options(rest: &[String]) -> Result<(WordFilter, bool), String> {
    let mut filter = WordFilter::default();
    let mut json = false;
    let mut options = Options::new(rest);
    while let Some(option) = options.next_option() {
        match option {
            "--pos" => filter.pos = Some(filters::cat_value(options.value(option)?)?),
            "--level" => filter.level = Some(filters::level_value(options.value(option)?)?),
            "--register" => filter.register = Some(filters::register_value(options.value(option)?)?),
            "--concept" => filter.concept = Some(options.value(option)?.to_string()),
            "--irregular" => filter.irregular = true,
            "--json" => json = true,
            other => {
                return Err(format!(
                    "words list takes --pos, --level, --register, --concept, --irregular and --json; not {other}"
                ))
            }
        }
    }
    Ok((filter, json))
}

/// The one argument of `show` or `search`, then `--json`.
fn one_word(rest: &[String], command: &str, what: &str) -> Result<(String, bool), String> {
    let Some((word, options)) = rest.split_first() else {
        return Err(format!("{command} needs {what}"));
    };
    if word.is_empty() || word.starts_with("--") {
        return Err(format!("{command} needs {what}, not {word:?}"));
    }
    let json = filters::json_only(options, command)?;
    Ok((word.clone(), json))
}

/// The answer to a question, or `Err` with the name the package does not hold.
pub fn answer(package: &Package, request: &Request) -> Result<String, String> {
    match request {
        Request::List { filter, json } => Ok(list(package, filter, *json)),
        Request::Show { lemma, json } => show(package, lemma, *json),
        Request::Search { text, json } => Ok(search(package, text, *json)),
    }
}

/// The concept a word names: its own, or for a verb the one the overlay gives it.
fn concept_of(package: &Package, word: &Word) -> Option<String> {
    word.concept.clone().or_else(|| {
        if word.cat != Cat::Verb {
            return None;
        }
        package.overlay.1.verbs.iter().find(|verb| verb.lemma == word.lemma).map(|verb| verb.concept.clone())
    })
}

/// The line of the `index`th word of a part of the lexicon. The rows of the same lemma before it are counted, so that
/// a noun and a verb of one lemma are two lines.
fn line_of(text: &str, words: &[Word], index: usize) -> u32 {
    let lemma = words[index].lemma.as_str();
    let before = words[..index].iter().filter(|word| word.lemma == lemma).count();
    nth_line(text, &format!("lemma: \"{lemma}\""), before)
}

fn keeps(word: &Word, concept: Option<&str>, filter: &WordFilter) -> bool {
    (filter.pos.is_none() || filter.pos == Some(word.cat))
        && (filter.level.is_none() || filter.level == Some(word.level))
        && (filter.register.is_none() || filter.register == Some(word.register))
        && (filter.concept.is_none() || filter.concept.as_deref() == concept)
        && (!filter.irregular || !word.irregular.is_empty())
}

/// `words list`: one row a word: lemma, category, level, register, concept, class and forms.
fn list(package: &Package, filter: &WordFilter, as_json: bool) -> String {
    let rows: Vec<(&Word, Option<String>)> = package
        .lexicon
        .iter()
        .flat_map(|(_, part)| part.words.iter())
        .map(|word| (word, concept_of(package, word)))
        .filter(|(word, concept)| keeps(word, concept.as_deref(), filter))
        .collect();
    if as_json {
        let items: Vec<String> = rows.iter().map(|(word, concept)| word_json(word, concept.as_deref())).collect();
        let count = rows.len().to_string();
        return format!("{}\n", json::object(&[("count", count), ("rows", json::array(&items))]));
    }
    rows.iter().map(|(word, concept)| row(&word_fields(word, concept.as_deref()))).collect()
}

fn word_fields(word: &Word, concept: Option<&str>) -> Vec<String> {
    vec![
        word.lemma.clone(),
        lower(&word.cat),
        level_text(word.level),
        lower(&word.register),
        dash(concept),
        dash(word.class.map(|class| lower(&class)).as_deref()),
        joined(&word.irregular, ","),
    ]
}

fn word_json(word: &Word, concept: Option<&str>) -> String {
    json::object(&[
        ("lemma", json::string(&word.lemma)),
        ("cat", json::string(&lower(&word.cat))),
        ("level", json::string(&level_text(word.level))),
        ("register", json::string(&lower(&word.register))),
        ("concept", json::optional(concept)),
        ("class", json::optional(word.class.map(|class| lower(&class)).as_deref())),
        ("forms", json::strings(&word.irregular)),
    ])
}

/// A row of the lexicon that `words show` finds: its concept, and the file and line it is written at.
struct Found<'a> {
    word: &'a Word,
    concept: Option<String>,
    file: String,
    line: u32,
}

/// `words show LEMMA`: every row of the lemma, then for a verb its valency: the class, and each pattern with its roles
/// and example.
fn show(package: &Package, lemma: &str, as_json: bool) -> Result<String, String> {
    let sources = Sources::of(package);
    let mut rows: Vec<Found> = Vec::new();
    for (rel, part) in &package.lexicon {
        let text = sources.text(rel);
        for (index, word) in part.words.iter().enumerate() {
            if word.lemma == lemma {
                let concept = concept_of(package, word);
                let file = shown(package, rel);
                rows.push(Found { word, concept, file, line: line_of(text, &part.words, index) });
            }
        }
    }
    if rows.is_empty() {
        return Err(format!("no word named {lemma}"));
    }
    let mut valency: Option<(String, u32, &VerbValency)> = None;
    for (rel, part) in &package.valency {
        if let Some(verb) = part.verbs.iter().find(|verb| verb.lemma == lemma) {
            let line = nth_line(sources.text(rel), &format!("lemma: \"{lemma}\""), 0);
            valency = Some((shown(package, rel), line, verb));
        }
    }
    if as_json {
        let items: Vec<String> = rows.iter().map(found_json).collect();
        let valency_json = match &valency {
            None => "null".to_string(),
            Some((file, line, verb)) => json::object(&[
                ("class", json::string(&lower(&verb.class))),
                ("file", json::string(file)),
                ("line", line.to_string()),
                ("patterns", json::array(&verb.patterns.iter().map(pattern_json).collect::<Vec<String>>())),
            ]),
        };
        let fields = [
            ("lemma", json::string(lemma)),
            ("rows", json::array(&items)),
            ("valency", valency_json),
        ];
        return Ok(format!("{}\n", json::object(&fields)));
    }
    let mut out = String::new();
    for found in &rows {
        out.push_str(&row(&[
            lower(&found.word.cat),
            dash(found.concept.as_deref()),
            joined(&found.word.irregular, ","),
            dash(found.word.class.map(|class| lower(&class)).as_deref()),
            lower(&found.word.register),
            level_text(found.word.level),
            format!("{}:{}", found.file, found.line),
        ]));
    }
    if let Some((file, line, verb)) = &valency {
        out.push_str(&row(&["valency".to_string(), lower(&verb.class), format!("{file}:{line}")]));
        for pattern in &verb.patterns {
            out.push_str(&row(&[
                "pattern".to_string(),
                joined(&comps_of(pattern), " "),
                joined(&roles_of(pattern), " "),
                pattern.example.clone(),
            ]));
        }
    }
    Ok(out)
}

fn found_json(found: &Found) -> String {
    json::object(&[
        ("cat", json::string(&lower(&found.word.cat))),
        ("concept", json::optional(found.concept.as_deref())),
        ("forms", json::strings(&found.word.irregular)),
        ("class", json::optional(found.word.class.map(|class| lower(&class)).as_deref())),
        ("register", json::string(&lower(&found.word.register))),
        ("level", json::string(&level_text(found.word.level))),
        ("file", json::string(&found.file)),
        ("line", found.line.to_string()),
    ])
}

/// One match of `words search`: a lemma or an irregular form that holds the text.
struct Hit<'a> {
    kind: &'static str,
    word: &'a Word,
    matched: &'a str,
    file: String,
    line: u32,
}

/// `words search TEXT`: every lemma and irregular form that contains the text, in any case.
fn search(package: &Package, text: &str, as_json: bool) -> String {
    let sources = Sources::of(package);
    let wanted = text.to_ascii_lowercase();
    let mut hits: Vec<Hit<'_>> = Vec::new();
    for (rel, part) in &package.lexicon {
        let source = sources.text(rel);
        for (index, word) in part.words.iter().enumerate() {
            let forms = std::iter::once(("lemma", word.lemma.as_str()))
                .chain(word.irregular.iter().map(|form| ("form", form.as_str())));
            for (kind, matched) in forms {
                if matched.contains(wanted.as_str()) {
                    let file = shown(package, rel);
                    let line = line_of(source, &part.words, index);
                    hits.push(Hit { kind, word, matched, file, line });
                }
            }
        }
    }
    if as_json {
        let items: Vec<String> = hits.iter().map(hit_json).collect();
        let count = hits.len().to_string();
        return format!("{}\n", json::object(&[("count", count), ("matches", json::array(&items))]));
    }
    hits.iter()
        .map(|hit| {
            row(&[
                hit.kind.to_string(),
                hit.word.lemma.clone(),
                lower(&hit.word.cat),
                hit.matched.to_string(),
                level_text(hit.word.level),
                format!("{}:{}", hit.file, hit.line),
            ])
        })
        .collect()
}

fn hit_json(hit: &Hit) -> String {
    json::object(&[
        ("kind", json::string(hit.kind)),
        ("lemma", json::string(&hit.word.lemma)),
        ("cat", json::string(&lower(&hit.word.cat))),
        ("matched", json::string(hit.matched)),
        ("level", json::string(&level_text(hit.word.level))),
        ("file", json::string(&hit.file)),
        ("line", hit.line.to_string()),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture::{self, check_object};

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    /// Asks the fixture package one `words` question, written under `tag`.
    fn ask(tag: &str, words: &[&str]) -> Result<String, String> {
        let package = fixture::package(tag);
        let request = parse(&argv(words)).expect("the question parses");
        answer(&package, &request)
    }

    #[test]
    fn list_filters_alone_and_together() {
        assert_eq!(ask("w-pos", &["list", "--pos", "noun"]).unwrap(), "bread\tnoun\tA1\tneutral\tBread\t-\t-\n");
        assert_eq!(
            ask("w-irr", &["list", "--irregular"]).unwrap(),
            "give\tverb\tA1\tneutral\tGive\ttransfer\tgave,given\n"
        );
        assert_eq!(ask("w-reg", &["list", "--register", "informal"]).unwrap(), "quickly\tadv\tB2\tinformal\t-\t-\t-\n");
        let by_concept = ask("w-con", &["list", "--concept", "Give"]).unwrap();
        assert_eq!(by_concept.lines().count(), 2);
        assert!(by_concept.contains("hand\tverb\tA2\tneutral\tGive\ttransfer\t-\n"));
        assert_eq!(
            ask("w-two", &["list", "--pos", "verb", "--level", "A2"]).unwrap(),
            "hand\tverb\tA2\tneutral\tGive\ttransfer\t-\n"
        );
        assert_eq!(ask("w-none", &["list", "--pos", "noun", "--irregular"]).unwrap(), "");
    }

    #[test]
    fn show_a_verb_with_its_valency() {
        let text = ask("w-show", &["show", "give"]).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 4);
        assert!(lines[0].starts_with("verb\tGive\tgave,given\ttransfer\tneutral\tA1\t"));
        assert!(lines[0].ends_with("lexicon/words-1.ron:3"));
        assert!(lines[1].starts_with("valency\ttransfer\t"));
        assert!(lines[1].ends_with("valency/verbs-1.ron:3"));
        assert_eq!(lines[2], "pattern\tNp PpTo\ttheme recipient\tI give the bread to you.");
        assert_eq!(lines[3], "pattern\tNp Np2\trecipient theme\tI give you the bread.");
        let overlay = ask("w-hand", &["show", "hand"]).unwrap();
        assert!(overlay.starts_with("verb\tGive\t-\ttransfer\tneutral\tA2\t"));
    }

    #[test]
    fn show_and_list_answer_in_json() {
        check_object(&ask("w-js", &["show", "give", "--json"]).unwrap(), &["lemma", "rows", "valency", "patterns"]);
        check_object(&ask("w-jl", &["list", "--json"]).unwrap(), &["count", "rows"]);
        check_object(&ask("w-js2", &["search", "give", "--json"]).unwrap(), &["count", "matches"]);
    }

    #[test]
    fn search_finds_lemmas_and_forms_in_any_case() {
        let form = ask("w-form", &["search", "given"]).unwrap();
        assert_eq!(form.lines().count(), 1);
        assert!(form.starts_with("form\tgive\tverb\tgiven\tA1\t"));
        let lemma = ask("w-lemma", &["search", "BREAD"]).unwrap();
        assert!(lemma.starts_with("lemma\tbread\tnoun\tbread\tA1\t"));
    }

    #[test]
    fn unknown_names_and_bad_use() {
        assert!(ask("w-unknown", &["show", "nosuch"]).is_err());
        assert!(parse(&argv(&["list", "--pos", "adjective"])).is_err());
        assert!(parse(&argv(&["frobnicate"])).is_err());
        assert!(parse(&argv(&["show"])).is_err());
        assert!(parse(&argv(&["search", ""])).is_err());
    }
}
