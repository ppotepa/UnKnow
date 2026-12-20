//! A name for a known thing, from what the namer personally knows of it (docs/lingua.md 22.16, B07A): when a resident needs to
//! speak of one thing among several of its kind and the typed definition ("A crossbow is a kind of bow.") has given no word,
//! a bounded description in ordinary words becomes the local name: "the red lamp", "Hera's axe", "Hera's red axe".
//!
//! Nothing here learns or stores: the town keeps the name (`Repertoire`) and says where each fact came from. The description is
//! made of the namer's own facts (the [`Attr`]s of [`Known`]) and nothing else, at most two of them, chosen in a fixed order, and
//! is worded by the word planner (`plan::NounGroup`, `noungroup::noun_words`), so it reads as the English a listener already has.
//! It is refused when the thing needs no name, when its kind is not one this person can say, when no two facts tell it from the
//! others, when the words are a name already taken, and (for a claim made by someone else) when a fact is not the namer's.

use super::super::lexicon as lex;
use super::super::noungroup::noun_words;
use super::super::plan::{Det, NounGroup, NounHead, Number};
use super::super::{quality_word, LanguageContext, Quality};
use super::kindly;
use crate::concepts::Concept;

/// One thing the namer knows of a thing.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Attr {
    /// A quality it has in itself and is said before its noun: "red", "old".
    Quality(Quality),
    /// Whose it is, as the namer knows the owner: a name.
    Owner(String),
}

impl Attr {
    fn same(&self, other: &Attr) -> bool {
        match (self, other) {
            (Attr::Owner(a), Attr::Owner(b)) => a.eq_ignore_ascii_case(b),
            (a, b) => a == b,
        }
    }
}

/// A thing as its namer knows it: its kind and the facts the namer has of it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Known {
    pub kind: Concept,
    pub attrs: Vec<Attr>,
}

impl Known {
    fn has(&self, attr: &Attr) -> bool {
        self.attrs.iter().any(|a| a.same(attr))
    }
}

/// A name made of ordinary words: the phrase, the kind of thing it names (its parent in the entry the town keeps) and the facts it
/// says of it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LocalName {
    pub phrase: String,
    pub kind: Concept,
    pub told: Vec<Attr>,
}

/// Why no name is made.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// No other thing of its kind is at hand: the kind word is enough, and a coined name would only shadow it.
    Unneeded,
    /// The kind is not one a new name hangs on, or not one this person can say.
    UnsupportedKind(Concept),
    /// No one fact and no two facts the namer has tell it from the others.
    Ambiguous,
    /// The words are a name taken already: a person, a place or a local name. Carries the phrase.
    Collides(String),
    /// A fact claimed of the thing is not one the namer has.
    Invented(Attr),
}

/// The most facts a name says: a longer description is no name.
pub const MOST_FACTS: usize = 2;

/// Whether a quality is one a thing has in itself and one says before the noun ("the red lamp"), not a state of the moment or a
/// predicate ("ready", "tired") or a comparison ("best").
fn tells_apart(q: Quality) -> bool {
    use Quality::*;
    matches!(
        q,
        Good | Fine | Bad | Dangerous | Broken | Hot | Cold | Warm | Cool | Full | Empty | Wet | Dry | Old | New | Young | Big | Small | Heavy
            | Light | Sharp | Blunt | Clean | Dirty | Fresh | Stale | Quiet | Loud | Poor | Rich | Long | Hard | High | Red
    )
}

/// Whether the namer can name a thing of this kind: a kind of thing a word hangs on (as a definition's parent does) that it can say.
fn supported(kind: Concept, cx: &LanguageContext) -> bool {
    !kind.is_verb() && kindly(kind) && cx.says.contains(&kind)
}

/// The facts a name may say, in the order they are tried: the qualities in the order known, then the first owner.
fn candidates(subject: &Known) -> Vec<Attr> {
    let mut out: Vec<Attr> = Vec::new();
    for attr in &subject.attrs {
        let fit = match attr {
            Attr::Quality(q) => tells_apart(*q) && !quality_word(*q).is_empty(),
            Attr::Owner(name) => !name.is_empty() && !out.iter().any(|a| matches!(a, Attr::Owner(_))),
        };
        if fit && !out.iter().any(|a| a.same(attr)) {
            out.push(attr.clone());
        }
    }
    // the owner last, so that "the red lamp" is tried before "Hera's lamp"
    out.sort_by_key(|a| matches!(a, Attr::Owner(_)));
    out
}

/// The words of the description of a kind with some facts, by the word planner.
fn words(kind: Concept, facts: &[Attr]) -> String {
    let owner = facts.iter().find_map(|a| if let Attr::Owner(name) = a { Some(name.clone()) } else { None });
    let adjectives: Vec<&'static str> = facts.iter().filter_map(|a| if let Attr::Quality(q) = a { Some(quality_word(*q)) } else { None }).collect();
    let group = NounGroup {
        det: owner.map_or(Det::The, Det::Genitive),
        adjectives,
        head: NounHead::Noun(lex::entry(kind).w[0]),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    };
    noun_words(&group).join(" ")
}

/// A local name for `subject` among the things of its kind at `nearby` (the others at hand, never the subject itself): the first of the facts the namer has (then the first pair)
/// that none of the others is known to share. `taken` is every name that may not be said for something else (people, places,
/// names already coined); words of the person's own coined table (`cx.coined`) count too.
pub fn describe(subject: &Known, nearby: &[Known], cx: &LanguageContext, taken: &[&str]) -> Result<LocalName, Refusal> {
    if !supported(subject.kind, cx) {
        return Err(Refusal::UnsupportedKind(subject.kind));
    }
    let rivals: Vec<&Known> = nearby.iter().filter(|o| o.kind == subject.kind).collect();
    if rivals.is_empty() {
        return Err(Refusal::Unneeded);
    }
    let facts = candidates(subject);
    let tells = |set: &[Attr]| rivals.iter().all(|r| !set.iter().all(|a| r.has(a)));
    let mut chosen: Option<Vec<Attr>> = None;
    'size: for size in 1..=MOST_FACTS.min(facts.len()) {
        if size == 1 {
            for a in &facts {
                if tells(std::slice::from_ref(a)) {
                    chosen = Some(vec![a.clone()]);
                    break 'size;
                }
            }
        } else {
            for (i, a) in facts.iter().enumerate() {
                for b in &facts[i + 1..] {
                    let set = [a.clone(), b.clone()];
                    if tells(&set) {
                        chosen = Some(set.to_vec());
                        break 'size;
                    }
                }
            }
        }
    }
    let told = chosen.ok_or(Refusal::Ambiguous)?;
    let phrase = words(subject.kind, &told);
    let coined = cx.coined.iter().any(|(w, _)| w.eq_ignore_ascii_case(&phrase));
    if coined || taken.iter().any(|t| t.eq_ignore_ascii_case(&phrase)) {
        return Err(Refusal::Collides(phrase));
    }
    Ok(LocalName { phrase, kind: subject.kind, told })
}

/// Whether every fact claimed of a thing is one the namer has of it: the first that is not is an invented fact.
pub fn support(known: &Known, claim: &[Attr]) -> Result<(), Refusal> {
    match claim.iter().find(|a| !known.has(a)) {
        Some(a) => Err(Refusal::Invented(a.clone())),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests;
