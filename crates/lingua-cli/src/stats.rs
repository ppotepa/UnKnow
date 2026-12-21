//! `lingua LANG stats [--json]`: counts of the package. Words by category and with a concept; verbs with a valency and
//! their patterns; function words; family records; and per grammar its rules, templates, constructions, constructions
//! with a meaning and with a direction; per section table its sections and lines.

use std::path::Path;

use lingua_compiler::schema::{Cat, Item, Sections};
use lingua_compiler::{load, Grammar, Package};

use crate::json;
use crate::package;

/// A named group of counts: `(group, [(key, count)])`.
type Group = (String, Vec<(String, usize)>);

pub fn run(dir: &Path, as_json: bool) -> i32 {
    let package = match load(dir) {
        Ok(package) => package,
        Err(problems) => {
            package::print_problems(&problems, as_json);
            return 1;
        }
    };
    let groups = counts(&package);
    if as_json {
        println!("{}", json_text(&groups));
    } else {
        for (name, items) in &groups {
            for (key, count) in items {
                println!("{name} {key} {count}");
            }
        }
    }
    0
}

fn group(name: &str, items: &[(&str, usize)]) -> Group {
    (name.to_string(), items.iter().map(|(key, count)| (key.to_string(), *count)).collect())
}

fn counts(p: &Package) -> Vec<Group> {
    let words = || p.lexicon.iter().flat_map(|(_, part)| part.words.iter());
    let cat = |wanted: Cat| words().filter(|word| word.cat == wanted).count();
    let verbs: usize = p.valency.iter().map(|(_, part)| part.verbs.len()).sum::<usize>();
    let patterns: usize = p
        .valency
        .iter()
        .flat_map(|(_, part)| part.verbs.iter())
        .map(|verb| verb.patterns.len())
        .sum::<usize>();

    let mut groups = vec![
        group(
            "words",
            &[
                ("total", words().count()),
                ("noun", cat(Cat::Noun)),
                ("verb", cat(Cat::Verb)),
                ("adj", cat(Cat::Adj)),
                ("adv", cat(Cat::Adv)),
                ("with_concept", words().filter(|word| word.concept.is_some()).count()),
            ],
        ),
        group("valency", &[("verbs", verbs), ("patterns", patterns)]),
        group("function", &[("words", p.function.1.rows.len())]),
        group("families", &[("records", p.families.1.items.len())]),
    ];
    for grammar in &p.grammars {
        groups.push(grammar_group(grammar));
    }
    for (name, _, sections) in &p.sections {
        groups.push(sections_group(name, sections));
    }
    groups
}

fn grammar_group(grammar: &Grammar) -> Group {
    let (mut rules, mut templates, mut constructions) = (0usize, 0usize, 0usize);
    let (mut with_meaning, mut with_direction) = (0usize, 0usize);
    for (_, file) in &grammar.files {
        for item in &file.items {
            match item {
                Item::Rule(_) => rules += 1,
                Item::Template(_) => templates += 1,
                Item::Construction(block) => {
                    constructions += 1;
                    if block.means.is_some() || block.meaning.is_some() {
                        with_meaning += 1;
                    }
                    if block.meaning.as_ref().is_some_and(|recipe| recipe.direction.is_some()) {
                        with_direction += 1;
                    }
                }
            }
        }
    }
    group(
        &grammar.emit,
        &[
            ("rules", rules),
            ("templates", templates),
            ("constructions", constructions),
            ("with_meaning", with_meaning),
            ("with_direction", with_direction),
        ],
    )
}

fn sections_group(name: &str, sections: &Sections) -> Group {
    let lines = sections.preamble.len() + sections.sections.iter().map(|section| section.lines.len()).sum::<usize>();
    group(name, &[("sections", sections.sections.len()), ("lines", lines)])
}

fn json_text(groups: &[Group]) -> String {
    let fields: Vec<(&str, String)> = groups
        .iter()
        .map(|(name, items)| {
            let pairs: Vec<(&str, String)> = items.iter().map(|(key, count)| (key.as_str(), count.to_string())).collect();
            (name.as_str(), json::object(&pairs))
        })
        .collect();
    json::object(&fields)
}
