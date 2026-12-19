//! What a person can be taught by a line of the player's (docs/lingua.md 22.16): the meaning of a new noun ("A crossbow is
//! a kind of bow.") and the meaning of a new form of question ("Fancy a drink?").
//!
//! Nothing here learns: these functions only read a line, by the words of the lexicon and the table of classes, and say what
//! the line teaches. The town keeps what was learnt (`Repertoire`) and gives it back through [`LanguageContext::coined`] and
//! [`LanguageContext::learned`]; a learnt form is an ordinary paraphrase rule (`intents::match_extra`).

use super::lexicon as lex;
use super::token::{tokenize, TK};
use super::LanguageContext;
use crate::concepts::Concept;
use crate::mcl::{dict, legend};

/// A word taught as a kind of a known thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definition {
    /// The new word, in lower case.
    pub word: String,
    /// The kind it was said to be.
    pub parent: Concept,
}

/// A guess at what a new form of question means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hypothesis {
    /// The new word, in lower case.
    pub head: String,
    /// The form, as a rule of `intents::match_extra` takes it: `fancy {x}`.
    pub pattern: String,
    /// The line it is read as: `Do you want {x}?`.
    pub canonical: String,
    /// The canonical line with the noun group of the line put in: `Do you want a drink?`.
    pub line: String,
}

/// The words of a line, each as (lower case, as typed); numbers, marks and cues are not words.
fn words_of(text: &str) -> Vec<(String, String)> {
    tokenize(text).into_iter().filter(|t| matches!(t.k, TK::Word)).map(|t| (t.t, t.orig)).collect()
}

/// The concept a word names as a noun in the singular, by the lexicon, the table of classes or the words taught to this person.
fn noun_of(word: &str, coined: &[(String, Concept)]) -> Option<(Concept, bool)> {
    let own = lex::lookup(word);
    let hit = super::general::after(own, word);
    if hit.noun.is_some() {
        return hit.noun;
    }
    let find = |w: &str| coined.iter().find(|(c, _)| c.as_str() == w).map(|(_, p)| *p);
    find(word).map(|c| (c, false)).or_else(|| word.strip_suffix('s').and_then(find).map(|c| (c, true)))
}

/// Whether the reader has the word in any way: a function word, a noun, a verb or a quality, or a word taught.
fn known(word: &str, coined: &[(String, Concept)]) -> bool {
    if lex::is_function(word) || lex::quality_word(word).is_some() || noun_of(word, coined).is_some() {
        return true;
    }
    let hit = super::general::after(lex::lookup(word), word);
    hit.verb.is_some()
}

/// Whether the concept is one a new kind of thing may be said to be a kind of: a thing, an animal, a person, a place or a material.
fn kindly(c: Concept) -> bool {
    use legend::Class;
    matches!(legend::get(c.mcl()).map(|e| e.class), Some(Class::Thing | Class::Animal | Class::Person | Class::Place | Class::Material))
}

/// The kind a fragment names: `bow` or `kind of bow` (also `sort of`, `type of`), and nothing more.
fn parent_of(words: &[(String, String)], coined: &[(String, Concept)]) -> Option<Concept> {
    let rest = match words {
        [(k, _), (o, _), rest @ ..] if matches!(k.as_str(), "kind" | "sort" | "type") && o == "of" => rest,
        _ => words,
    };
    match rest {
        [(w, _)] => noun_of(w, coined).filter(|(c, plural)| !plural && kindly(*c)).map(|(c, _)| c),
        _ => None,
    }
}

/// "A crossbow is a kind of bow." and "A crossbow is a bow.": a word of no kind the reader has, said to be a kind of one it has.
pub fn definition(text: &str, cx: &LanguageContext) -> Option<Definition> {
    if text.trim_end().ends_with('?') {
        return None;
    }
    let words = words_of(text);
    match words.as_slice() {
        [(a, _), (x, _), (is, _), (b, _), rest @ ..] if matches!(a.as_str(), "a" | "an") && is == "is" && matches!(b.as_str(), "a" | "an") && !rest.is_empty() => {
            if known(x, &cx.coined) || !x.chars().all(char::is_alphabetic) {
                return None;
            }
            let parent = parent_of(rest, &cx.coined)?;
            Some(Definition { word: x.clone(), parent })
        }
        _ => None,
    }
}

/// "A kind of bow." and "A bow.": the answer to a question about a word, naming the kind of the word.
pub fn parent_fragment(text: &str, cx: &LanguageContext) -> Option<Concept> {
    if text.trim_end().ends_with('?') {
        return None;
    }
    let words = words_of(text);
    match words.as_slice() {
        [(a, _), rest @ ..] if matches!(a.as_str(), "a" | "an") => parent_of(rest, &cx.coined),
        _ => None,
    }
}

/// "What is a crossbow?": the word asked about, when no word of the line is known to the reader except those of the question.
pub fn asked_word(text: &str) -> Option<String> {
    let words = words_of(text);
    match words.as_slice() {
        [(what, _), (is, _), (a, _), (x, _)] if what == "what" && matches!(is.as_str(), "is" | "'s" | "s") && matches!(a.as_str(), "a" | "an") => {
            (x.chars().all(char::is_alphabetic) && !known(x, &[])).then(|| x.clone())
        }
        _ => None,
    }
}

/// The guesses at what a new form of question means: "Fancy a drink?" is perhaps "Do you want a drink?". The line must end in
/// "?", have exactly one word the reader lacks and that the first, and the rest must be one noun group. The candidates are
/// tried in a fixed order (want, have, like for food and drink; have, want, like for the rest), and only a candidate the
/// reader reads cleanly is kept.
pub fn hypotheses(text: &str, cx: &LanguageContext) -> Vec<Hypothesis> {
    if !text.trim_end().ends_with('?') {
        return Vec::new();
    }
    let words = words_of(text);
    let Some(((head, _), rest)) = words.split_first() else { return Vec::new() };
    if known(head, &cx.coined) || !head.chars().all(char::is_alphabetic) || rest.is_empty() || rest.len() > 3 {
        return Vec::new();
    }
    // One noun group: a determiner or a possessive, then words of the reader, the last of them a noun.
    let Some(((last, _), front)) = rest.split_last() else { return Vec::new() };
    let noun = noun_of(last, &cx.coined).map(|(c, _)| c);
    // "drink" is a verb of the lexicon first; as a noun after a determiner it is food all the same.
    let eats = lex::lookup(last).verb.is_some_and(|(c, _)| c == Concept::Eat);
    if noun.is_none() && !(eats && !front.is_empty()) {
        return Vec::new();
    }
    let group_ok = front.iter().enumerate().all(|(i, (w, _))| {
        (i == 0 && matches!(w.as_str(), "a" | "an" | "the" | "some" | "my" | "your" | "any")) || (known(w, &cx.coined) && !lex::is_function(w))
    });
    if !group_ok {
        return Vec::new();
    }
    let drink = legend::concept("Draught");
    let is_food = eats || noun.is_some_and(|n| dict::is_a(n.mcl(), Concept::Food.mcl()) || drink.is_some_and(|d| dict::is_a(n.mcl(), d)));
    let verbs = if is_food { ["want", "have", "like"] } else { ["have", "want", "like"] };
    let group = rest.iter().map(|(_, o)| o.as_str()).collect::<Vec<_>>().join(" ");
    let mut out = Vec::new();
    for verb in verbs {
        let canonical = format!("Do you {verb} {{x}}?");
        let line = format!("Do you {verb} {group}?");
        let a = super::read::analyze(&line, cx);
        if a.readings.is_empty() || !a.unknown.is_empty() || a.unsupported.is_some() {
            continue;
        }
        out.push(Hypothesis { head: head.clone(), pattern: format!("{head} {{x}}"), canonical, line });
    }
    out
}
