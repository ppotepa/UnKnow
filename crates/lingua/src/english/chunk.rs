//! The groups read back from the composer's own tables (docs/lingua.md section 8.1, packet 5L1):
//! the verb group of [`super::verbgroup`] (packet 4L3) and the noun group of [`super::noungroup`]
//! (packet 4L4), read from their words.
//!
//! The reader is the composer run backwards, with no second grammar. For the words of a verb group
//! it takes the lemmas the words can come from ([`super::morph::analyse`]), runs
//! [`super::verbgroup::verb_words`] over the whole parameter space of 4L3 for each lemma (tense,
//! perfect, progressive, passive, modal, negation, every agreement, statement, question and
//! command), and keeps the parameter sets whose words are exactly the input. A noun group is read
//! the same way over the determiners, quantities, pronouns and adjectives that
//! [`super::noungroup::noun_words`] writes. Every reading is composed again before it is returned,
//! so a reading is never made up.
//!
//! Where two parameter sets compose the same words, the reader returns both, except where the
//! composer writes nothing of a parameter: then the reading is the canonical one given by [`canon`]
//! (a number a quantity makes irrelevant, a determiner a pronoun or a name never takes, the case
//! of a possessive determiner, "a" and "some" before an uncountable or plural noun, and the
//! person and number of a command).
//!
//! Not wired into the reader yet: packet 5L4 (`english/read.rs`, the constructions) is what calls
//! these functions. Until then nothing in the game reads a group back.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use super::entry::ENTRIES;
use super::irregular::UNCOUNTABLE;
use super::morph::{analyse, Cat};
use super::noungroup::{noun_words, pronoun_word};
use super::plan::{Case, ClauseType, Det, Modal, NounGroup, NounHead, Number, Person, Pronoun, Tense, VerbGroup};
use super::verbgroup::verb_words;

/// The form of the clause a verb group is in. The words differ between them, so it is part of a
/// reading.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    /// "She goes": the subject comes before the group.
    Statement,
    /// "Does she go": the operator comes first. A yes-no and a wh-question write the same words
    /// for the group, so the reader reports the question once.
    Question,
    /// "Go": base forms and no subject.
    Command,
}

/// One reading of a verb group: the parameters the composer takes to write its words.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct VerbReading {
    pub group: VerbGroup,
    pub person: Person,
    pub number: Number,
    pub form: Form,
}

/// Every subject the composer's verb rules take.
const AGREEMENTS: [(Person, Number); 6] = [
    (Person::First, Number::Singular),
    (Person::First, Number::Plural),
    (Person::Second, Number::Singular),
    (Person::Second, Number::Plural),
    (Person::Third, Number::Singular),
    (Person::Third, Number::Plural),
];

/// No modal, then the seven modals of 4L3.
const MODALS: [Option<Modal>; 8] = [
    None,
    Some(Modal::Can),
    Some(Modal::Could),
    Some(Modal::May),
    Some(Modal::Might),
    Some(Modal::Must),
    Some(Modal::Should),
    Some(Modal::Would),
];

/// The canonical reading of a verb group, where the composer writes the same words for two tenses.
/// A command writes no tense unless it has an operator (a modal, or "will" for a future), so a
/// past command with no modal is the present one. The modals could, might, must, should and would
/// have one word in both tenses (only "can" and "may" change: "could", "might" are the past of
/// those), so their past is read as the present. Other readings are returned unchanged.
pub fn canon_verb(mut r: VerbReading) -> VerbReading {
    let past = r.group.tense == Tense::Past;
    let one_word_modal = matches!(
        r.group.modal,
        Some(Modal::Could | Modal::Might | Modal::Must | Modal::Should | Modal::Would)
    );
    let bare_command = r.form == Form::Command && r.group.modal.is_none();
    if past && (one_word_modal || bare_command) {
        r.group.tense = Tense::Present;
    }
    r
}

/// The composer's words for `words` of a verb group, or none where the composer refuses the group.
fn compose_verb(r: &VerbReading) -> Option<Vec<String>> {
    let kind = match r.form {
        Form::Statement => ClauseType::Statement,
        Form::Question => ClauseType::YesNo,
        Form::Command => ClauseType::Command,
    };
    verb_words(&r.group, r.person.clone(), r.number.clone(), &kind).ok().map(|w| w.words)
}

/// The parameter space of 4L3 for one lemma. A command takes no subject, so it is listed once,
/// with the second person singular as its canonical agreement.
fn verb_space(lemma: &'static str) -> Vec<VerbReading> {
    let mut out = Vec::new();
    for tense in [Tense::Present, Tense::Past, Tense::Future] {
        for perfect in [false, true] {
            for progressive in [false, true] {
                for passive in [false, true] {
                    for modal in &MODALS {
                        for negative in [false, true] {
                            let group = VerbGroup {
                                lemma,
                                tense: tense.clone(),
                                perfect,
                                progressive,
                                passive,
                                modal: modal.clone(),
                                negative,
                            };
                            for (person, number) in &AGREEMENTS {
                                for form in [Form::Statement, Form::Question] {
                                    out.push(VerbReading {
                                        group: group.clone(),
                                        person: person.clone(),
                                        number: number.clone(),
                                        form,
                                    });
                                }
                            }
                            out.push(VerbReading {
                                group: group.clone(),
                                person: Person::Second,
                                number: Number::Singular,
                                form: Form::Command,
                            });
                        }
                    }
                }
            }
        }
    }
    out
}

fn same_words(words: &[String], tokens: &[&str]) -> bool {
    words.len() == tokens.len() && words.iter().zip(tokens).all(|(w, t)| w == t)
}

/// The composed words of one lemma's parameter space, with the reading that writes them.
type VerbTable = Vec<(Vec<String>, VerbReading)>;

/// The composed table of each lemma read so far. It is a cache of a pure function: the same
/// lemma always gives the same table, so the readings do not depend on what was read before.
static VERB_MEMO: Mutex<BTreeMap<&'static str, Arc<VerbTable>>> = Mutex::new(BTreeMap::new());

/// The table of one lemma: every parameter set of 4L3 that the composer writes, with its words.
fn verb_table(lemma: &'static str) -> Arc<VerbTable> {
    let mut memo = match VERB_MEMO.lock() {
        Ok(m) => m,
        Err(poisoned) => poisoned.into_inner(),
    };
    memo.entry(lemma)
        .or_insert_with(|| {
            Arc::new(
                verb_space(lemma)
                    .into_iter()
                    .filter(|r| canon_verb(r.clone()) == *r)
                    .filter_map(|r| compose_verb(&r).map(|w| (w, r)))
                    .collect(),
            )
        })
        .clone()
}

/// The readings of the words of a verb group (the group alone, without its subject). Empty when
/// no parameter set of 4L3 composes these words. Each reading was composed to these words when
/// its table was built, so none is made up.
pub fn read_verb_group(tokens: &[&str]) -> Vec<VerbReading> {
    let mut lemmas: Vec<&'static str> = Vec::new();
    for t in tokens {
        for a in analyse(t) {
            if a.cat == Cat::Verb && !lemmas.contains(&a.lemma) {
                lemmas.push(a.lemma);
            }
        }
    }
    let mut out = Vec::new();
    for lemma in lemmas {
        for (words, r) in verb_table(lemma).iter() {
            if same_words(words, tokens) {
                out.push(r.clone());
            }
        }
    }
    out
}

/// The words the composer writes for a noun group.
fn compose_noun(n: &NounGroup) -> Vec<String> {
    noun_words(n)
}

/// The pronouns the composer writes: each person, number and sex the context gives, in four cases.
fn pronoun_space() -> Vec<Pronoun> {
    const HEADS: [(Person, Number, Option<bool>); 8] = [
        (Person::First, Number::Singular, None),
        (Person::First, Number::Plural, None),
        (Person::Second, Number::Singular, None),
        (Person::Second, Number::Plural, None),
        (Person::Third, Number::Singular, Some(true)),
        (Person::Third, Number::Singular, Some(false)),
        (Person::Third, Number::Singular, None),
        (Person::Third, Number::Plural, None),
    ];
    let mut out = Vec::new();
    for case in [Case::Subject, Case::Object, Case::Possessive, Case::Reflexive] {
        for (person, number, sex) in HEADS.iter() {
            out.push(Pronoun { person: person.clone(), number: number.clone(), case: case.clone(), sex: *sex });
        }
    }
    out
}

/// The determiners the composer writes: the articles and the closed list, then each possessive
/// (in its subject case; the case of a possessive determiner is not written).
fn det_space() -> Vec<Det> {
    let mut out = vec![
        Det::None,
        Det::A,
        Det::The,
        Det::This,
        Det::That,
        Det::These,
        Det::Those,
        Det::Some,
        Det::Any,
        Det::No,
        Det::Every,
        Det::Each,
    ];
    out.extend(
        pronoun_space()
            .into_iter()
            .filter(|p| p.case == Case::Subject)
            .map(Det::Possessive),
    );
    out
}

/// A quantity word or digits, as the composer writes a quantity: "two", "13".
fn quantity_of(word: &str) -> Option<u32> {
    const WORDS: [&str; 13] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    ];
    if let Ok(q) = word.parse::<u32>() {
        return Some(q);
    }
    WORDS.iter().position(|w| *w == word).and_then(|i| u32::try_from(i).ok())
}

/// The adjective the composer writes as its lemma, when the lexicon has it.
fn adjective_of(word: &str) -> Option<&'static str> {
    ENTRIES.iter().find(|e| e.lemma == word && e.cat == Cat::Adj).map(|e| e.lemma)
}

/// A capitalised word that is no word of the lexicon: a name, which the composer writes as it is.
fn is_name(word: &str) -> bool {
    word.chars().next().is_some_and(char::is_uppercase)
        && word.chars().all(char::is_alphabetic)
        && analyse(&word.to_lowercase()).is_empty()
}

/// The canonical reading of a noun group: the parameters that the composer writes, and the values
/// it does not write made the same. A quantity makes the number plural unless it is 1 (and a
/// mass noun is never plural), and a counted noun takes no article. "a" before a plural or mass
/// noun is "some". A pronoun, a name or a noun with no article takes no determiner, quantity or
/// adjective. A possessive determiner is in its subject case.
pub fn canon(mut g: NounGroup) -> NounGroup {
    g.of = g.of.take().map(|o| Box::new(canon(*o)));
    match g.head.clone() {
        NounHead::Pronoun(p) => {
            g.det = Det::None;
            g.adjectives.clear();
            g.quantity = None;
            g.number = p.number;
        }
        NounHead::Name(_) => {
            g.det = Det::None;
            g.adjectives.clear();
            g.quantity = None;
            g.number = Number::Singular;
        }
        NounHead::Noun(lemma) => {
            if let Det::Possessive(p) = &g.det {
                g.det = Det::Possessive(Pronoun { case: Case::Subject, ..p.clone() });
            }
            let mass = UNCOUNTABLE.contains(&lemma);
            let plural = !mass
                && match g.quantity {
                    Some(q) => q != 1,
                    None => g.number == Number::Plural,
                };
            g.number = if plural { Number::Plural } else { Number::Singular };
            if g.quantity.is_some() {
                if g.det == Det::A {
                    g.det = Det::None;
                }
            } else if g.det == Det::A && (plural || mass) {
                g.det = Det::Some;
            }
        }
    }
    g
}

fn push_unique(out: &mut Vec<NounGroup>, g: NounGroup) {
    if !out.contains(&g) {
        out.push(g);
    }
}

/// The readings of a noun group with no "of" in it: a pronoun, a name, or a noun with its
/// determiner, quantity and adjectives before it.
fn read_head(tokens: &[&str]) -> Vec<NounGroup> {
    let mut out: Vec<NounGroup> = Vec::new();
    let Some((last, prefix)) = tokens.split_last() else {
        return out;
    };
    let bare = |head: NounHead| NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head,
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    };
    if tokens.len() == 1 {
        for p in pronoun_space() {
            if pronoun_word(&p) == *last {
                push_unique(&mut out, canon(bare(NounHead::Pronoun(p))));
            }
        }
    }
    let mut lemmas: Vec<&'static str> = Vec::new();
    for a in analyse(last) {
        if a.cat == Cat::Noun && !lemmas.contains(&a.lemma) {
            lemmas.push(a.lemma);
        }
    }
    for lemma in lemmas {
        for det_len in 0..=1usize {
            for quantity_len in 0..=1usize {
                if det_len + quantity_len > prefix.len() {
                    continue;
                }
                let adjectives: Option<Vec<&'static str>> =
                    prefix[det_len + quantity_len..].iter().map(|w| adjective_of(w)).collect();
                let Some(adjectives) = adjectives else {
                    continue;
                };
                let quantities: Vec<Option<u32>> = if quantity_len == 1 {
                    match quantity_of(prefix[det_len]) {
                        Some(q) => vec![Some(q)],
                        None => continue,
                    }
                } else {
                    vec![None]
                };
                let dets = if det_len == 1 { det_space() } else { vec![Det::None] };
                for det in &dets {
                    for quantity in &quantities {
                        let numbers: &[Number] = if quantity.is_some() {
                            &[Number::Singular]
                        } else {
                            &[Number::Singular, Number::Plural]
                        };
                        for number in numbers {
                            let g = NounGroup {
                                det: det.clone(),
                                adjectives: adjectives.clone(),
                                head: NounHead::Noun(lemma),
                                number: number.clone(),
                                quantity: *quantity,
                                of: None,
                                relative: None,
                                and: None,
                            };
                            if same_words(&compose_noun(&g), tokens) {
                                push_unique(&mut out, canon(g));
                            }
                        }
                    }
                }
            }
        }
    }
    if out.is_empty() && tokens.len() == 1 && is_name(last) {
        push_unique(&mut out, canon(bare(NounHead::Name((*last).to_string()))));
    }
    out
}

/// The readings of the words of a noun group: a determiner, quantity, adjectives and a noun, or a
/// pronoun, or a name, with an "of" phrase after it (its own noun group). Empty when no parameter
/// set of 4L4 composes these words. Every reading is canonical ([`canon`]) and composed again to
/// the same words. A word that two readings share (a pronoun such as "you", "her" or "it") gives
/// both.
pub fn read_noun_group(tokens: &[&str]) -> Vec<NounGroup> {
    let mut out: Vec<NounGroup> = Vec::new();
    match tokens.iter().position(|t| *t == "of") {
        None => {
            for g in read_head(tokens) {
                push_unique(&mut out, g);
            }
        }
        Some(k) if k > 0 && k + 1 < tokens.len() => {
            let rest = read_noun_group(&tokens[k + 1..]);
            for head in read_head(&tokens[..k]) {
                for o in &rest {
                    let g = canon(NounGroup { of: Some(Box::new(o.clone())), ..head.clone() });
                    push_unique(&mut out, g);
                }
            }
        }
        Some(_) => {}
    }
    out
}

#[cfg(test)]
mod tests;
