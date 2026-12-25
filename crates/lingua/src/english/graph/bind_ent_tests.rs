//! What the recipes of the general templates read, against what the older readers read.

use super::super::super::{by_recipe, classify, meaning, run, with_grammar};
use super::super::{native, recipe, set_native, Lowered};
use meaning::Meaning;
use crate::english::LanguageContext;

/// The constructions of the general templates of `chart-1.ron`: a statement, a question or an order with any verb.
const TEMPLATES: [&str; 17] = [
    "no-object-statement", "do-statement", "modal-statement", "perfect-statement", "progressive-statement", "passive-statement",
    "copula-statement", "do-question", "modal-question", "perfect-question", "progressive-question", "wh-copula-question",
    "copula-question", "subject-question", "subject-copula-question", "command", "negative-command",
];

/// Lines beside the examples: each is parsed by every template, and where a recipe reads it the older readers must agree.
const EXTRA: [&str; 24] = [
    "I am walking.", "I was selling bread.", "I have lost the axe.", "I haven't lost the axe.", "Have you lost the axe?",
    "Are you selling bread?", "Do you sell bread?", "Did you sell bread yesterday?", "Take the axe.", "Please take the axe.",
    "Don't take the axe.", "Who sells bread?", "Who sold bread today?", "Who is at the inn?", "Where is the baker?",
    "Is the bread not good?", "I had no bread.", "She has no bread.", "He does not sell bread.", "I do sell bread.",
    "The baker is at the market.", "Is the axe at the inn?", "He doesn't want the axe.", "Where was the baker yesterday?",
];

/// Lines whose older message is wrong for the line (a time read as a quality): the recipe says it right, and the line is
/// listed with both messages in `gates/W8-anyverb.tsv`.
const OLD_FAULTS: [&str; 3] = ["Where was the baker yesterday?", "Who was at the market yesterday?", "Bread is made here."];

/// The message spelled with the certainty of a statement: the reader hears a question's certainty from its act.
fn same_certainty(m: crate::mcl::Message) -> String {
    crate::mcl::Message { certainty: crate::mcl::Certainty::Sure, ..m }.spell().replace('\n', " | ")
}

/// For every example of the templates: the message of the older readers (the native switch off), and the message of the
/// recipe alone, or why it gave none. A recipe that reads a line must give what the older readers give, unless the
/// older reading is a known fault (listed in `gates/W8-anyverb.tsv`).
#[test]
fn a_recipe_of_a_template_reads_what_the_older_readers_read() {
    let cx = LanguageContext::everything();
    let mut rows = Vec::new();
    with_grammar(|g| {
        for c in g.constructions().iter().filter(|c| TEMPLATES.contains(&c.name.as_str())) {
            for line in c.examples.iter().map(String::as_str).chain(EXTRA) {
                let words = classify(line);
                let out = run(g, line, &words).outcome.clone();
                for p in out.parses.iter().filter(|p| g.constructions()[p.construction].name == c.name) {
                    let new = match &*recipe(c) {
                        Ok(Some(r)) => match by_recipe::message(r, &p.tree, &words, &cx) {
                            Lowered::Meaning(m) => same_certainty(m),
                            other => format!("- ({other:?})").chars().take(40).collect(),
                        },
                        _ => "- (no recipe)".to_string(),
                    };
                    set_native(false);
                    let old = match meaning::of(g, p, &words, line, &cx) {
                        Ok(Meaning::Reading(_, m)) => same_certainty(m),
                        _ => "-".to_string(),
                    };
                    set_native(true);
                    rows.push(format!("{}\t{}\t{}\t{}", c.name, line, old, new));
                }
            }
        }
    })
    .expect("the English grammar compiles");
    assert!(native());
    for row in &rows {
        eprintln!("ROW\t{row}");
    }
    let wrong: Vec<&String> = rows
        .iter()
        .filter(|r| {
            let f: Vec<&str> = r.split('\t').collect();
            !f[3].starts_with('-') && f[2] != "-" && f[2] != f[3] && !OLD_FAULTS.contains(&f[1])
        })
        .collect();
    assert!(wrong.is_empty(), "a recipe reads another message than the older readers: {wrong:#?}");
}
