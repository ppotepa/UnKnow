//! Every construction of the chart (the grammar `grammar.txt`) is to yield a message for each of its examples, and for
//! the example with one word exchanged for another of the same class (a thing for a thing, a place for a place): a row
//! that reads only the sentence written in it is a sentence learnt by heart. A report, run by name; what fails is listed:
//!
//!     cargo test -p lingua-compiler --test chart_messages -- --ignored --nocapture
//!
//! One line a failure: `FILE<TAB>CONSTRUCTION<TAB>KIND<TAB>SENTENCE`, where KIND is `example` or `exchanged`.

use std::path::Path;

use lingua::english::morph::{analyse, noun_form, Cat, Features, NForm};
use lingua::english::{Engine, LanguageContext, LanguageEngine};
use lingua::mcl::legend::{self, Class};
use lingua_compiler::schema::grammar::Item;
use lingua_compiler::schema::{Cat as Pos, Word};

/// The classes whose words are exchanged. An event keeps its verb: another verb takes other roles.
const CLASSES: [Class; 7] = [Class::Thing, Class::Place, Class::Quality, Class::Trade, Class::Animal, Class::Feeling, Class::Material];

/// A message: a reading, with no word left unknown and no syntax left out.
fn yields(sentence: &str) -> bool {
    let read = Engine.analyze(sentence, &LanguageContext::everything());
    !read.readings.is_empty() && read.unknown.is_empty() && read.unsupported.is_none()
}

fn class_of(concept: &str) -> Option<Class> {
    let class = legend::get(legend::concept(concept)?)?.class;
    CLASSES.contains(&class).then_some(class)
}

/// The sentence with its first word that has another of its class exchanged for it; `None` when it holds no such word.
/// A capital inside the line is a name and is left; "a" and "an" follow the new word.
fn exchanged(words: &[&Word], sentence: &str) -> Option<String> {
    let mut said: Vec<String> = sentence.split_whitespace().map(str::to_string).collect();
    for at in 0..said.len() {
        let old = said[at].clone();
        let core = old.trim_matches(|c: char| !c.is_alphanumeric());
        let capital = core.starts_with(|c: char| c.is_uppercase());
        if at > 0 && capital {
            continue;
        }
        let word = core.to_lowercase();
        let readings = analyse(&word);
        // A word that is also a verb ("help") keeps its place: another noun there is another sentence.
        if readings.iter().any(|a| a.cat == Cat::Verb) {
            continue;
        }
        let found = readings.into_iter().find_map(|a| {
            let (pos, plural) = match (a.cat, a.features) {
                (Cat::Noun, Features::Noun(form)) => (Pos::Noun, form == NForm::Plural),
                (Cat::Adj, _) if a.lemma == word => (Pos::Adj, false),
                _ => return None,
            };
            words.iter().find(|w| w.lemma == a.lemma && w.cat == pos).map(|row| (*row, plural))
        });
        let Some((row, plural)) = found else { continue };
        let Some(class) = row.concept.as_deref().and_then(class_of) else { continue };
        let other = words.iter()
            .filter(|w| w.cat == row.cat && w.mass == row.mass && !w.forms_only && w.lemma.chars().all(|c| c.is_ascii_lowercase()))
            .filter(|w| w.concept != row.concept && w.concept.as_deref().and_then(class_of) == Some(class))
            .min_by_key(|w| w.level as u8);
        let Some(other) = other else { continue };
        let mut new = if plural { noun_form(&other.lemma, NForm::Plural) } else { other.lemma.clone() };
        if at > 0 && matches!(said[at - 1].to_lowercase().as_str(), "a" | "an") {
            let first = if said[at - 1].starts_with('A') { "A" } else { "a" };
            said[at - 1] = format!("{first}{}", if new.starts_with(['a', 'e', 'i', 'o', 'u']) { "n" } else { "" });
        }
        if capital {
            let mut chars = new.chars();
            new = chars.next().map_or_else(String::new, |f| f.to_uppercase().chain(chars).collect());
        }
        said[at] = old.replacen(core, &new, 1);
        return Some(said.join(" "));
    }
    None
}

#[test]
#[ignore = "a report over the whole chart, run by name; it fails on nothing"]
fn every_chart_construction_yields_a_message_for_its_examples_and_one_exchanged_word() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../languages/en");
    let package = lingua_compiler::load(&dir).unwrap_or_else(|problems| panic!("{} problems in the package", problems.len()));
    let words: Vec<&Word> = package.lexicon.iter().flat_map(|(_, file)| file.words.iter()).collect();
    let chart = package.grammars.iter().find(|g| g.emit == "grammar.txt").expect("the chart is grammar.txt");
    // of constructions, of those with no example; of examples read and failed; of exchanges made and failed
    let [mut constructions, mut bare, mut examples, mut unread, mut swaps, mut lost] = [0usize; 6];
    for (file, grammar) in &chart.files {
        for item in &grammar.items {
            let Item::Construction(block) = item else { continue };
            if !block.params.is_empty() {
                continue;
            }
            constructions += 1;
            if block.examples.is_empty() {
                bare += 1;
                println!("{file}\t{}\tno-example\t-", block.name);
            }
            for sentence in &block.examples {
                examples += 1;
                if !yields(sentence) {
                    unread += 1;
                    println!("{file}\t{}\texample\t{sentence}", block.name);
                    continue;
                }
                let Some(other) = exchanged(&words, sentence) else { continue };
                swaps += 1;
                if !yields(&other) {
                    lost += 1;
                    println!("{file}\t{}\texchanged\t{other}", block.name);
                }
            }
        }
    }
    println!("count\tconstructions\t{constructions}\ncount\tno-example\t{bare}");
    println!("count\texamples\t{examples}\ncount\texample-failed\t{unread}");
    println!("count\texchanges\t{swaps}\ncount\texchange-failed\t{lost}");
    assert!(constructions > 0, "the chart holds no construction");
}
