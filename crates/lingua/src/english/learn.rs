//! What a person can be taught by a line of the player's (docs/lingua.md 22.16): the meaning of a new noun ("A crossbow is
//! a kind of bow.") and the meaning of a new form of question ("Fancy a drink?").
//!
//! Nothing here learns: these functions only read a line, by the words of the lexicon and the table of classes, and say what
//! the line teaches. The town keeps what was learnt (`Repertoire`) and gives it back through [`LanguageContext::coined`] and
//! [`LanguageContext::learned`]; a learnt form is an ordinary paraphrase rule (`intents::match_extra`).
//!
//! A person who needs a name for a thing it knows and no one has taught one makes it from its own facts, in ordinary words
//! ([`describe`]): the typed definition stays the way a word is taught, this is the way a resident coins one.
//!
//! A learnt form of question is bound to the structure of the line it stands for ([`bind`]): only its surface may change, and a
//! fresh message of the same shape is said in it ([`Bound::say`]) with a filler of the kind it was taught with.

mod describe;
pub use self::describe::{describe, support, Attr, Known, LocalName, Refusal, MOST_FACTS};
mod form;
pub use self::form::{bind, safe_hypotheses, Bound, Reject};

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
    /// The noun group of the line, as typed: `a drink`; the group the rule is taught with (`bind`).
    pub group: String,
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

/// Whether the lexicon of the reader (or a word taught) has the word: a function word, a noun, a verb or a quality. The table of
/// general words (`general.rs`) is a wider net than this: its words are met, but a line built on one of them may still be unread.
fn lexical(word: &str, coined: &[(String, Concept)]) -> bool {
    let own = lex::lookup(word);
    let taught = |w: &str| coined.iter().any(|(c, _)| c.as_str() == w);
    lex::is_function(word) || lex::quality_word(word).is_some() || own.noun.is_some() || own.verb.is_some() || taught(word) || word.strip_suffix('s').is_some_and(taught)
}

/// Whether a word that only the table of general words has may be said to be a kind of `parent`: when it names nothing there
/// as a noun, or a kind that `parent` is, or is a kind of ("crossbow" is a tool there, and a bow is a tool too).
fn consistent(word: &str, parent: Concept) -> bool {
    match super::general::noun_concept(word) {
        Some(c) => dict::is_a(parent.mcl(), c) || dict::is_a(c, parent.mcl()),
        None => true,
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
            if !x.chars().all(char::is_alphabetic) {
                return None;
            }
            let parent = parent_of(rest, &cx.coined)?;
            if lexical(x, &cx.coined) || !consistent(x, parent) {
                return None;
            }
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

/// "What is a crossbow?" of any word, known to the reader or not: the word asked about. The town answers it from what the
/// resident was taught (`answers/coined.rs`).
pub fn asked_noun(text: &str) -> Option<String> {
    let words = words_of(text);
    match words.as_slice() {
        [(what, _), (is, _), (a, _), (x, _)] if what == "what" && matches!(is.as_str(), "is" | "'s" | "s") && matches!(a.as_str(), "a" | "an") => {
            x.chars().all(char::is_alphabetic).then(|| x.clone())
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
    // a form already learnt is not guessed at again
    if super::intents::match_extra(text, &cx.learned).is_some() {
        return Vec::new();
    }
    let words = words_of(text);
    let Some(((head, _), rest)) = words.split_first() else { return Vec::new() };
    if lexical(head, &cx.coined) || !head.chars().all(char::is_alphabetic) || rest.is_empty() || rest.len() > 3 {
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
        out.push(Hypothesis { head: head.clone(), pattern: format!("{head} {{x}}"), canonical, line, group: group.clone() });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cx() -> LanguageContext {
        super::super::set_worldgraph(true);
        LanguageContext::everything()
    }

    #[test]
    fn a_word_of_the_general_table_may_be_taught_as_a_kind_it_fits() {
        let cx = cx();
        // "crossbow" is a tool of the table of general words, and a bow is a tool
        let d = definition("A crossbow is a kind of bow.", &cx).expect("taught");
        assert_eq!((d.word.as_str(), d.parent), ("crossbow", Concept::Bow));
        assert!(definition("A crossbow is a bow.", &cx).is_some());
        // a word the lexicon has is not taught again, nor one the table has as another kind
        assert!(definition("A loaf is a kind of bow.", &cx).is_none());
        assert!(definition("An arrow is a kind of bow.", &cx).is_none());
        assert!(definition("A zorb is a kind of zorb.", &cx).is_none());
        super::super::set_worldgraph(false);
    }

    #[test]
    fn what_is_a_word_is_asked_of_known_words_too() {
        assert_eq!(asked_noun("What is a crossbow?").as_deref(), Some("crossbow"));
        assert_eq!(asked_noun("What is a bow?").as_deref(), Some("bow"));
        assert_eq!(asked_noun("What is your name?"), None);
    }

    #[test]
    fn a_new_form_of_question_is_guessed_at_once_and_never_again_after_it_is_learnt() {
        let mut cx = cx();
        // "fancy" is a verb of the table of general words, which the reader does not read in this form
        let h = hypotheses("Fancy a drink?", &cx);
        assert_eq!(h.first().map(|h| h.line.as_str()), Some("Do you want a drink?"));
        cx.learned = vec![(h[0].pattern.clone(), h[0].canonical.clone())];
        assert!(hypotheses("Fancy an ale?", &cx).is_empty());
        super::super::set_worldgraph(false);
    }
}
