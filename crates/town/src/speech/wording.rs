//! Realisation of a prepared reply. Delivery and deeds remain with the chat.

use kernel::PersonId;
use lingua::english::{Act, Engine, LanguageContext, SpeechPlan, Variation};
use lingua::plan::LanguagePort;

use super::{quote_of, Quote};

pub(super) struct Part<'a> {
    pub id: usize,
    pub plan: &'a SpeechPlan,
    /// Explicit wording, and whether its producer supplies the whole meaning.
    pub words: Option<(&'a str, bool)>,
    pub can_quote: bool,
    /// The complete MCL meaning from the answer's operation.
    pub native: Option<(&'a lingua::mcl::Message, lingua::mcl::Manner)>,
}

pub(super) struct Wording {
    pub text: String,
    pub parts: Vec<WordedPart>,
}

/// A part emitted in the reply. Its identifier is local to the utterance.
pub(super) struct WordedPart {
    pub id: usize,
    pub complete: bool,
    pub price: Option<Quote>,
}

pub(super) fn realise<'a>(
    parts: impl IntoIterator<Item = Part<'a>>,
    migrated: &dyn LanguagePort,
    compatible: &dyn LanguagePort,
    cx: &LanguageContext,
    variation: Variation,
    parties: (PersonId, PersonId),
    mut mannered: Option<String>,
) -> Wording {
    let mut reply = Wording { text: String::new(), parts: Vec::new() };
    let context = lingua::mcl::Context::default();
    for Part { id, plan, words, can_quote, native } in parts {
        let explicit = words.is_some();
        let (text, complete, may_shorten) = if let Some((words, complete)) = words {
            (words.to_owned(), complete, false)
        } else if let Some(text) = word_age(migrated, compatible, plan, native.map(|(meaning, _)| meaning), &context) {
            (text, true, false)
        } else if let Some(text) = word_in_turn(migrated, plan, native, &context) {
            (text, true, false)
        } else if let Some(text) = native.filter(|(message, _)| lingua::english::port::English::preserves_plan(message, plan))
            .and_then(|(message, manner)| complete_words(compatible, message, &context, manner)) {
            (text, true, true)
        } else {
            let realised = Engine.realize_varied(plan, cx, variation);
            (realised.text, realised.lost.is_empty(), true)
        };
        if text.trim().is_empty() {
            continue;
        }
        let price = if !explicit && complete && can_quote { quote_of(plan, parties.0, parties.1) } else { None };
        let text = if may_shorten && complete && id == 0 && price.is_none() && !matches!(plan.utt.act, Act::Greet | Act::Farewell) {
            mannered.take().unwrap_or(text)
        } else {
            text
        };
        if !text.trim().is_empty() {
            if !reply.text.is_empty() {
                reply.text.push(' ');
            }
            reply.text.push_str(&text);
            reply.parts.push(WordedPart { id, complete, price });
        }
    }
    reply
}

fn word_in_turn(
    language: &dyn LanguagePort, plan: &SpeechPlan,
    native: Option<(&lingua::mcl::Message, lingua::mcl::Manner)>, context: &lingua::mcl::Context,
) -> Option<String> {
    use lingua::english::{Arg, Concept};
    use lingua::mcl::legend::{self, Class};

    let migrated_assertion = plan.utt.act == Act::Assert && plan.utt.content.as_ref().is_some_and(|content| {
        let Arg::Thing { concept, .. } = content.thing else { return false };
        match content.pred {
            Concept::Be => content.agent == Arg::Speaker && legend::entry(concept.mcl()).class == Class::Trade,
            Concept::Have => content.agent == Arg::Speaker
                && (matches!(concept, Concept::Family | Concept::Spouse | Concept::Child)
                    || content.qty.is_some() && crate::reply::kind_of(concept).is_some()),
            Concept::Cost => content.coins.is_some() && crate::reply::kind_of(concept).is_some(),
            _ => false,
        }
    });
    let (meaning, manner) = native.filter(|(meaning, _)| migrated_assertion || matches!(meaning.act, lingua::mcl::Act::Greet | lingua::mcl::Act::Thank | lingua::mcl::Act::Farewell))?;
    let wording = language.word_in_turn(meaning, context, manner)?;
    complete_text(wording)
}

pub(super) fn contextual_words(
    language: &dyn LanguagePort, meaning: &lingua::mcl::Message, manner: lingua::mcl::Manner,
) -> Option<String> {
    complete_text(language.word_in_turn(meaning, &lingua::mcl::Context::default(), manner)?)
}

fn complete_text(wording: lingua::plan::Wording) -> Option<String> {
    (wording.lost.is_empty() && !wording.text.trim().is_empty()).then_some(wording.text)
}

fn word_age(
    language: &dyn LanguagePort, compatible: &dyn LanguagePort, plan: &SpeechPlan, native: Option<&lingua::mcl::Message>,
    context: &lingua::mcl::Context,
) -> Option<String> {
    let legacy;
    let (message, brevity) = match native {
        Some(message) => (message, lingua::english::speech::age_wording_brevity(plan)?),
        None => {
            legacy = lingua::english::speech::age_wording_request(plan)?;
            (&legacy.0, legacy.1)
        }
    };
    let manner = lingua::mcl::Manner {
        register: crate::answer::manner_register(plan.register),
        brevity,
        broken: false,
        cut_off: false,
    };
    complete_words(language, message, context, manner)
        .or_else(|| complete_words(compatible, message, context, manner))
}

fn complete_words(
    language: &dyn LanguagePort, message: &lingua::mcl::Message, context: &lingua::mcl::Context, manner: lingua::mcl::Manner,
) -> Option<String> {
    complete_text(language.word(message, context, manner)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingua::english::{say::Say, Register};

    struct Alternate;

    impl LanguagePort for Alternate {
        fn read(&self, _: &str, _: &lingua::mcl::Context) -> lingua::plan::Readings {
            lingua::plan::Readings::default()
        }

        fn word(
            &self, message: &lingua::mcl::Message, _: &lingua::mcl::Context, _: lingua::mcl::Manner,
        ) -> Option<lingua::plan::Wording> {
            (message.act == lingua::mcl::Act::Greet).then(|| lingua::plan::Wording {
                text: "Friend, hail.".into(), lost: Vec::new(),
            })
        }
    }

    #[test]
    fn a_native_part_can_be_worded_through_a_different_port() {
        let plan = Say::bare(Act::Greet).plan();
        let message = lingua::english::speech::said(&plan).0;
        let part = Part {
            id: 0, plan: &plan, words: None, can_quote: false,
            native: Some((&message, lingua::english::manner::WHOLE)),
        };
        let cx = LanguageContext::everything();
        let reply = realise([part], &Alternate, &Alternate, &cx, Variation::default(), (PersonId(1), PersonId(2)), None);
        assert_eq!(reply.text, "Friend, hail.");
        assert_eq!((reply.parts[0].id, reply.parts[0].complete), (0, true));
    }

    #[test]
    fn declining_the_native_age_uses_the_same_english_fallback() {
        let age = crate::answer::exact_age(47, true, Register::Plain);
        let meaning = lingua::english::speech::said(&age).0;
        let context = LanguageContext::everything();
        let english = lingua::english::port::English::new(&context);
        let part = || Part { id: 0, plan: &age, words: None, can_quote: false,
            native: Some((&meaning, lingua::english::manner::WHOLE)) };
        let run = |port: &dyn LanguagePort| realise(
            [part()], port, &english, &context, Variation::default(), (PersonId(1), PersonId(2)), None,
        );
        let fallback = run(&Alternate);
        assert_eq!(fallback.text, "I am 47.");
        assert_eq!(fallback.text, run(&english).text);
        assert!(fallback.parts[0].complete);
    }

    #[test]
    fn realised_parts_keep_ids_and_distinguish_opaque_words() {
        let age = lingua::english::speech::age_plan(47, true, Register::Plain);
        let fallback = Say::bare(Act::Clarify).plan();
        let greeting = Say::bare(Act::Greet).plan();
        let parts = [
            Part { id: 1, plan: &fallback, words: Some((" ", false)), can_quote: false, native: None },
            Part { id: 2, plan: &age, words: None, can_quote: true, native: None },
            Part { id: 3, plan: &greeting, words: Some(("Hello.", false)), can_quote: false, native: None },
        ];
        let context = LanguageContext::everything();
        let language = lingua::english::port::English::new(&context);
        let got = realise(parts, &language, &language, &context, Variation::default(), (PersonId(1), PersonId(2)), None);
        assert_eq!(got.text, "I am 47. Hello.");
        assert_eq!(got.parts.iter().map(|p| (p.id, p.complete)).collect::<Vec<_>>(), [(2, true), (3, false)]);
        assert!(got.parts.iter().all(|p| p.price.is_none()));
    }
}
