//! `lingua en test --swap`: the substitution test of the constructions (docs/lingua.md 22.24). In each example one word at a time
//! is exchanged for another word of the lexicon of the same class (a thing for a thing, a place for a place, a quality for a
//! quality) or a number for a number, and the sentence is read again. A construction with exchangeable parts gives the same
//! message with that one part changed; a sentence learnt by heart does not.
//!
//! One line a substitution: `FILE<TAB>CONSTRUCTION<TAB>VERDICT<TAB>SENTENCE<TAB>MESSAGE`. The verdict is `same`; `other` when
//! more than the part changed; `none` when the new sentence is not read; and `lost` when the message of the example does not
//! hold the word at all, so that no exchange could be seen. Then the counts. `--failing` drops the `same` lines.

use lingua::english::morph::{analyse, noun_form, Cat, Features, NForm};
use lingua::mcl::legend::{self, Class};
use lingua_compiler::schema::{Cat as Pos, Word};
use lingua_compiler::Package;

use crate::examples::Example;
use crate::parse::read_sentence;

/// The classes whose words are exchanged. An event keeps its verb: another verb takes other roles.
const CLASSES: [Class; 7] = [Class::Thing, Class::Place, Class::Quality, Class::Trade, Class::Animal, Class::Feeling, Class::Material];

const VERDICTS: [&str; 4] = ["same", "other", "none", "lost"];

/// A word of a sentence and what stands in its place: the spelling, and the token of the message that must change with it.
#[derive(Debug, PartialEq, Eq)]
struct Exchange {
    at: usize,
    word: String,
    from: String,
    to: String,
}

/// The word without the marks around it, lower case.
fn bare(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}

/// The class of a concept, when its words are exchanged.
fn class_of(concept: &str) -> Option<Class> {
    let class = legend::get(legend::concept(concept)?)?.class;
    CLASSES.contains(&class).then_some(class)
}

/// The row of the lexicon a word is a form of, and whether it is a plural. A capital inside a line is a name and has none.
fn row_of<'a>(words: &[&'a Word], word: &str) -> Option<(&'a Word, bool)> {
    analyse(word).into_iter().find_map(|a| {
        let (pos, plural) = match (a.cat, a.features) {
            (Cat::Noun, Features::Noun(form)) => (Pos::Noun, form == NForm::Plural),
            (Cat::Adj, _) if a.lemma == word => (Pos::Adj, false),
            _ => return None,
        };
        let row = words.iter().find(|w| w.lemma == a.lemma && w.cat == pos)?;
        Some((*row, plural))
    })
}

/// The word that takes the place of the row: the simplest one of the same class, part of speech and countability that stands
/// for another concept.
fn other_of<'a>(words: &[&'a Word], row: &Word, class: Class) -> Option<&'a Word> {
    words
        .iter()
        .filter(|w| w.cat == row.cat && w.mass == row.mass && !w.forms_only && w.lemma.chars().all(|c| c.is_ascii_lowercase()))
        .filter(|w| w.concept != row.concept && w.concept.as_deref().and_then(class_of) == Some(class))
        .min_by_key(|w| w.level as u8)
        .copied()
}

/// Every exchange of one word a sentence allows.
fn exchanges(words: &[&Word], sentence: &str) -> Vec<Exchange> {
    let mut out = Vec::new();
    for (at, said) in sentence.split_whitespace().enumerate() {
        if at > 0 && said.starts_with(|c: char| c.is_uppercase()) {
            continue;
        }
        let word = bare(said);
        if let Some(n) = (2..=12).find(|n| lingua::english::say_number(*n) == word) {
            let new = if n == 4 { 5 } else { 4 };
            out.push(Exchange { at, word: lingua::english::say_number(new), from: n.to_string(), to: new.to_string() });
            continue;
        }
        let Some((row, plural)) = row_of(words, &word) else { continue };
        let Some(from) = row.concept.clone() else { continue };
        let Some(other) = class_of(&from).and_then(|class| other_of(words, row, class)) else { continue };
        let Some(to) = other.concept.clone() else { continue };
        let form = if plural { noun_form(&other.lemma, NForm::Plural) } else { other.lemma.clone() };
        out.push(Exchange { at, word: form, from, to });
    }
    out
}

/// The sentence with the exchange made: the marks and the capital of the old word stay, and "a" agrees with the new one.
fn exchanged(sentence: &str, exchange: &Exchange) -> String {
    let mut words: Vec<String> = sentence.split_whitespace().map(str::to_string).collect();
    let old = words[exchange.at].clone();
    let core = old.trim_matches(|c: char| !c.is_alphanumeric());
    let new = if core.starts_with(|c: char| c.is_uppercase()) {
        let mut chars = exchange.word.chars();
        chars.next().map_or_else(String::new, |f| f.to_uppercase().chain(chars).collect())
    } else {
        exchange.word.clone()
    };
    words[exchange.at] = old.replacen(core, &new, 1);
    if exchange.at > 0 && matches!(words[exchange.at - 1].to_lowercase().as_str(), "a" | "an") {
        let capital = words[exchange.at - 1].starts_with('A');
        let vowel = exchange.word.starts_with(['a', 'e', 'i', 'o', 'u']);
        words[exchange.at - 1] = format!("{}{}", if capital { "A" } else { "a" }, if vowel { "n" } else { "" });
    }
    words.join(" ")
}

/// The parts of a message's spelling, apart from its order: what an exchange may change is one of them.
fn parts(message: &str) -> Vec<String> {
    let mut out: Vec<String> = message.split(|c: char| c.is_whitespace() || matches!(c, '|' | ':' | ',' | '=' | '(' | ')')).filter(|p| !p.is_empty() && !is_node(p)).map(str::to_string).collect();
    out.sort();
    out
}

/// Whether the token is the number of a node: the canonical form counts the nodes again when a part changes.
fn is_node(token: &str) -> bool {
    token.strip_prefix('n').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// What the message of the new sentence is beside that of the example.
fn verdict(example: &str, swapped: Option<&str>, exchange: &Exchange) -> &'static str {
    let mut wanted = parts(example);
    if !wanted.contains(&exchange.from) {
        return "lost";
    }
    let Some(got) = swapped.map(parts) else { return "none" };
    for part in wanted.iter_mut().filter(|p| **p == exchange.from) {
        part.clone_from(&exchange.to);
    }
    wanted.sort();
    if wanted == got { "same" } else { "other" }
}

/// The lines of the test for the chosen examples, and the counts.
pub fn answer<'a>(package: &Package, chosen: impl Iterator<Item = &'a Example>, failing: bool) -> String {
    let words: Vec<&Word> = package.lexicon.iter().flat_map(|(_, file)| file.words.iter()).collect();
    let best = |sentence: &str| read_sentence(sentence).messages.first().map(|m| m.text.clone());
    let mut counts = [0usize; VERDICTS.len()];
    let mut out = String::new();
    for example in chosen {
        // a sentence that is not read is the finding of the plain test
        let Some(message) = best(&example.sentence) else { continue };
        for exchange in exchanges(&words, &example.sentence) {
            let sentence = exchanged(&example.sentence, &exchange);
            let got = best(&sentence);
            let verdict = verdict(&message, got.as_deref(), &exchange);
            if let Some(i) = VERDICTS.iter().position(|v| *v == verdict) {
                counts[i] += 1;
            }
            if !(failing && verdict == "same") {
                out.push_str(&format!("{}\t{}\t{verdict}\t{sentence}\t{}\n", example.file, example.construction, got.as_deref().unwrap_or("-")));
            }
        }
    }
    for (verdict, n) in VERDICTS.iter().zip(counts) {
        out.push_str(&format!("count\t{verdict}\t{n}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exchange(at: usize, word: &str, from: &str, to: &str) -> Exchange {
        Exchange { at, word: word.to_string(), from: from.to_string(), to: to.to_string() }
    }

    #[test]
    fn the_marks_the_capital_and_the_article_follow_the_new_word() {
        assert_eq!(exchanged("I want a knife.", &exchange(3, "axe", "Knife", "Axe")), "I want an axe.");
        assert_eq!(exchanged("Bread, please.", &exchange(0, "milk", "Bread", "Milk")), "Milk, please.");
    }

    #[test]
    fn only_the_exchanged_part_may_change() {
        let one = "mcl1 Ask | n0 Ev Buy theme:n1 | n1 En D Knife";
        let swap = exchange(3, "axe", "Knife", "Axe");
        assert_eq!(verdict(one, Some("mcl1 Ask | n0 Ev Buy theme:n1 | n1 En D Axe"), &swap), "same");
        assert_eq!(verdict(one, Some("mcl1 Ask | n0 Ev Sell theme:n1 | n1 En D Axe"), &swap), "other");
        assert_eq!(verdict(one, None, &swap), "none");
        assert_eq!(verdict("mcl1 Greet | n0 En unknown", None, &swap), "lost");
    }
}
