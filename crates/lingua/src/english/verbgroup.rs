//! The verb group of an English clause (docs/lingua.md section 8.1): the words of a verb from its
//! operators, for a statement, a question or a command, and the refusal of the combinations English
//! does not allow.
//!
//! The first word of a finite group is its operator: a modal, "will", or the auxiliary "have" or
//! "be". Where a simple present or past is questioned or negated, "do" is the operator. "not"
//! follows the operator. Contractions are not made here.

use super::entry::ENTRIES;
use super::frames::{valency, Comp, VerbClass};
use super::morph::{verb_form, Cat, VForm};
use super::plan::{ClauseType, Modal, Number, Person, Tense, VerbGroup};

/// Why a verb group is not written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    /// A progressive of a stative verb: "is knowing".
    ProgressiveStative,
    /// A passive of a verb with no object pattern: "is gone" from "go".
    PassiveIntransitive,
    /// A future with a modal: "will can go".
    ModalFuture,
    /// Two modals in one group. A `VerbGroup` holds one modal, so this is never produced.
    DoubleModal,
    /// A lemma that is not a verb of the lexicon.
    UnknownVerb,
}

/// The words of a verb group in order.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Words {
    pub words: Vec<String>,
    /// For a question, the subject goes after `words[subject_after - 1]` (the operator); for a
    /// statement or a command it is 0.
    pub subject_after: usize,
}

/// Verbs that are progressive only as states of perception, refused in the progressive.
const STATE_PERCEPTION: [&str; 2] = word_list!(VERBGROUP_STATE_PERCEPTION);

/// The words of a verb group for a subject of this person and number, in a statement, a question or a command.
///
/// A yes-no or wh question has its operator first and the subject after it (`subject_after` 1); a
/// wh-question's question word goes before `words`, and the caller writes it. A command takes base
/// forms and no subject. A past modal takes its past form where English has one ("can" gives
/// "could", "may" gives "might"); "must" stays "must".
pub fn verb_words(v: &VerbGroup, person: Person, number: Number, kind: &ClauseType) -> Result<Words, Refused> {
    allowed(v)?;
    let command = *kind == ClauseType::Command;
    let question = matches!(kind, ClauseType::YesNo | ClauseType::Wh(_));
    let past = v.tense == Tense::Past;
    let parts = chain(v);
    let op = operator(v);
    let mut out: Vec<String> = Vec::new();
    if let Some(op) = op {
        out.push(op.to_string());
    }
    if op.is_some() || command {
        out.extend(parts.iter().map(|(l, f)| verb_form(l, *f)));
    } else if parts.len() > 1 {
        out.push(finite(parts[0].0, past, &person, &number));
        out.extend(parts[1..].iter().map(|(l, f)| verb_form(l, *f)));
    } else if v.lemma == "be" {
        out.push(finite("be", past, &person, &number));
    } else if question || v.negative {
        out.push(finite("do", past, &person, &number));
        out.push(v.lemma.to_string());
    } else {
        out.push(finite(v.lemma, past, &person, &number));
    }
    if v.negative {
        if command && op.is_none() {
            out.insert(0, "do".to_string());
            out.insert(1, "not".to_string());
        } else {
            let at = out.len().min(1);
            // English writes "can" and "not" as one word in a statement; a question keeps them
            // apart, the subject between them: "can she not go".
            if !question && out.first().is_some_and(|w| w == "can") {
                out[0] = "cannot".to_string();
            } else {
                out.insert(at, "not".to_string());
            }
        }
    }
    Ok(Words { words: out, subject_after: usize::from(question) })
}

/// Whether the group can be written at all: a known verb, no future with a modal, no progressive of
/// a stative verb, and no passive of a verb with no object.
pub fn allowed(v: &VerbGroup) -> Result<(), Refused> {
    let entry = ENTRIES
        .iter()
        .find(|e| e.lemma == v.lemma && e.cat == Cat::Verb)
        .ok_or(Refused::UnknownVerb)?;
    if v.modal.is_some() && v.tense == Tense::Future {
        return Err(Refused::ModalFuture);
    }
    if v.progressive && progressive_refused(v.lemma, entry.class) {
        return Err(Refused::ProgressiveStative);
    }
    if v.passive && !has_object(v.lemma) {
        return Err(Refused::PassiveIntransitive);
    }
    Ok(())
}

/// The operator of a group that has one: its modal, or "will" for a future.
fn operator(v: &VerbGroup) -> Option<&'static str> {
    match (&v.modal, &v.tense) {
        (Some(m), _) => Some(modal_word(m, &v.tense)),
        (None, Tense::Future) => Some("will"),
        (None, _) => None,
    }
}

/// The word of a modal for a tense: "could" for a past "can", "might" for a past "may".
fn modal_word(m: &Modal, tense: &Tense) -> &'static str {
    let past = *tense == Tense::Past;
    match m {
        Modal::Can => {
            if past {
                "could"
            } else {
                "can"
            }
        }
        Modal::Could => "could",
        Modal::May => {
            if past {
                "might"
            } else {
                "may"
            }
        }
        Modal::Might => "might",
        Modal::Must => "must",
        Modal::Should => "should",
        Modal::Would => "would",
    }
}

/// The verb forms after an operator, in order: "have" with a participle for the perfect, "be" for
/// the progressive and the passive, the main verb last. The first form is always the base form, so
/// it can follow a modal, "will" or "to" unchanged.
fn chain(v: &VerbGroup) -> Vec<(&'static str, VForm)> {
    let (g, pa, p) = (v.progressive, v.passive, v.perfect);
    let mut out: Vec<(&'static str, VForm)> = Vec::new();
    if p {
        out.push(("have", VForm::Base));
    }
    if g || pa {
        out.push(("be", if p { VForm::Participle } else { VForm::Base }));
    }
    if g && pa {
        out.push(("be", VForm::Ing));
    }
    let main = match (g, pa, p) {
        (true, false, _) => VForm::Ing,
        (false, true, _) | (true, true, _) | (false, false, true) => VForm::Participle,
        (false, false, false) => VForm::Base,
    };
    out.push((v.lemma, main));
    out
}

/// The finite form of a verb for a subject: "be" and "have" by their own rules, a past form, or the
/// third person "-s"; the base form otherwise.
fn finite(lemma: &str, past: bool, person: &Person, number: &Number) -> String {
    if lemma == "be" {
        return be_finite(past, person, number).to_string();
    }
    if past {
        return verb_form(lemma, VForm::Past);
    }
    if *person == Person::Third && *number == Number::Singular {
        verb_form(lemma, VForm::Third)
    } else {
        lemma.to_string()
    }
}

fn be_finite(past: bool, person: &Person, number: &Number) -> &'static str {
    let singular = *number == Number::Singular;
    match person {
        Person::First if singular => {
            if past {
                "was"
            } else {
                "am"
            }
        }
        Person::Third if singular => {
            if past {
                "was"
            } else {
                "is"
            }
        }
        _ => {
            if past {
                "were"
            } else {
                "are"
            }
        }
    }
}

fn progressive_refused(lemma: &str, class: Option<VerbClass>) -> bool {
    // A place is stayed at or lived at for a while: "I am staying at the inn", "I am sleeping".
    if matches!(lemma, "stay" | "sleep" | "live") {
        return false;
    }
    match class {
        Some(VerbClass::Stative | VerbClass::Cognition | VerbClass::Possession) => true,
        Some(VerbClass::Perception) => STATE_PERCEPTION.contains(&lemma),
        _ => false,
    }
}

/// Whether the verb takes a direct object in its valency.
fn has_object(lemma: &str) -> bool {
    valency(lemma).is_some_and(|v| v.patterns.iter().any(|p| p.comps.contains(&Comp::Np)))
}
