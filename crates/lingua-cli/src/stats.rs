//! `lingua LANG stats [--json]`: counts of the package. Words by category and with a concept; verbs with a valency and
//! their patterns; function words; family records; and per grammar its rules, templates, constructions, constructions
//! with a meaning (a head, its own or its template's), with a means (its own or its template's) and with a direction
//! of their own; per section table its sections and lines; the catalogue's rows and its `yes` marks.

use std::path::Path;

use lingua_compiler::schema::{Cat, Item, Sections};
use lingua_compiler::{load, Grammar, Package};

use crate::catalogue;
use crate::json;
use crate::package::{self, views};
use crate::words::has_forms;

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
                ("irregular", words().filter(|word| has_forms(word)).count()),
                ("mass", words().filter(|word| word.mass).count()),
                ("forms_only", words().filter(|word| word.forms_only).count()),
            ],
        ),
        group("valency", &[("verbs", verbs), ("patterns", patterns)]),
        group("function", &[("words", p.function.1.rows.len())]),
        group("families", &[("records", p.families.1.items.len())]),
        group(
            "catalogue",
            &[
                ("rows", catalogue::all_rows(p).count()),
                ("read_yes", catalogue::all_rows(p).filter(|row| row.read.as_deref() == Some("yes")).count()),
                ("written_yes", catalogue::all_rows(p).filter(|row| row.written.as_deref() == Some("yes")).count()),
                ("composed_yes", catalogue::all_rows(p).filter(|row| row.composed.as_deref() == Some("yes")).count()),
            ],
        ),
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
    let (mut rules, mut templates, mut with_direction) = (0usize, 0usize, 0usize);
    for (_, file) in &grammar.files {
        for item in &file.items {
            match item {
                Item::Rule(_) | Item::Part(_) => rules += 1,
                Item::Template(_) => templates += 1,
                Item::Construction(block) => {
                    if block.meaning.as_ref().is_some_and(|recipe| recipe.direction.is_some()) {
                        with_direction += 1;
                    }
                }
            }
        }
    }
    // A construction made from a template has the template's head and means where it has none of its own.
    let found = views(grammar);
    let with_meaning = found.iter().filter(|view| view.head().is_some()).count();
    let with_means = found.iter().filter(|view| view.means().is_some()).count();
    group(
        &grammar.emit,
        &[
            ("rules", rules),
            ("templates", templates),
            ("constructions", found.len()),
            ("with_meaning", with_meaning),
            ("with_means", with_means),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture;

    #[test]
    fn words_count_their_forms_mass_and_forms_only() {
        let groups = counts(&fixture::package("stats-words"));
        let (_, words) = groups.iter().find(|(name, _)| name.as_str() == "words").expect("the words group");
        let value = |key: &str| words.iter().find(|(name, _)| name.as_str() == key).expect("the count").1;
        assert_eq!(value("irregular"), 2);
        assert_eq!(value("mass"), 1);
        assert_eq!(value("forms_only"), 1);
    }

    #[test]
    fn meaning_and_means_count_a_template_instance_through_its_template() {
        let package = fixture::package("stats");
        let groups = counts(&package);
        let (_, grammar) = groups.iter().find(|(name, _)| name.as_str() == "grammar.txt").expect("the grammar group");
        let value = |key: &str| grammar.iter().find(|(name, _)| name.as_str() == key).expect("the count").1;
        assert_eq!(value("constructions"), 4);
        assert_eq!(value("with_meaning"), 1);
        assert_eq!(value("with_means"), 3);
    }

    #[test]
    fn the_catalogue_counts_its_rows_and_its_yes_marks() {
        let groups = counts(&fixture::package("stats-catalogue"));
        let (_, rows) = groups.iter().find(|(name, _)| name.as_str() == "catalogue").expect("the catalogue group");
        let value = |key: &str| rows.iter().find(|(name, _)| name.as_str() == key).expect("the count").1;
        assert_eq!(value("rows"), 7);
        assert_eq!(value("read_yes"), 5);
        assert_eq!(value("written_yes"), 3);
        assert_eq!(value("composed_yes"), 1);
    }
}
