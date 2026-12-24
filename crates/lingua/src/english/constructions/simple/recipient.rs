//! The function of the recipient of a verb, and what a standing liking or trade is of.

use super::*;
use super::clauses::RECIPIENT_AFTER_TO;

/// "I like fish.", "She sells apples.": the thing of a standing liking or trade is its kind, not one of it.
pub(super) fn of_the_kind(got: Got) -> Got {
    match got {
        Got::Arg(Arg::Noun(mut group)) if group.det == Det::A && group.quantity.is_none() => {
            group.det = Det::None;
            group.number = Number::Plural;
            Got::Arg(Arg::Noun(group))
        }
        other => other,
    }
}

/// "She sells an axe.": one ware for sale is said with its article, not counted.
pub(super) fn one_of_them(got: Got) -> Got {
    match got {
        Got::Arg(Arg::Noun(mut group)) if group.quantity == Some(1) => {
            group.quantity = None;
            group.det = Det::A;
            Got::Arg(Arg::Noun(group))
        }
        other => other,
    }
}

impl<'a> B<'a> {
    /// The function of the recipient: by the pattern of the verb in the lexicon.
    pub(super) fn recipient_function(&self, lemma: &str, has_other_noun: bool, other_is_pronoun: bool, asked: bool) -> Function {
        if asked {
            return Function::Prep(Prep::To);
        }
        let patterns = valency(lemma).map(|v| v.patterns).unwrap_or(&[]);
        if patterns.iter().any(|p| p.comps == [Comp::Np] && p.roles == [Role::Recipient]) {
            return Function::Object;
        }
        // "trade with the farmer": a recipient the valency has only after a preposition other than "to"
        if let Some(p) = role_prep(lemma, Role::Recipient).filter(|p| *p != Prep::To) {
            return Function::Prep(p);
        }
        let double = patterns.iter().any(|p| p.comps == [Comp::Np, Comp::Np2] && p.roles.first() == Some(&Role::Recipient));
        if double && RECIPIENT_AFTER_TO.with(std::cell::Cell::get) {
            Function::Prep(Prep::To)
        } else if double && !has_other_noun {
            Function::Object
        } else if double && !other_is_pronoun {
            Function::SecondObject
        } else {
            Function::Prep(Prep::To)
        }
    }
}
