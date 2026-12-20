//! Realisation of a prepared reply. Delivery and deeds remain with the chat.

use kernel::PersonId;
use lingua::english::{Act, Engine, LanguageContext, SpeechPlan, Variation};
use lingua::plan::{LanguagePort, Link, TurnPart};

use super::{quote_of, Quote};

pub(super) struct Part<'a> {
    pub id: usize,
    pub plan: &'a SpeechPlan,
    /// Explicit wording, and whether its producer supplies the whole meaning.
    pub words: Option<(&'a str, bool)>,
    pub can_quote: bool,
    /// The complete MCL meaning from the answer's operation.
    pub native: Option<(&'a lingua::mcl::Message, lingua::mcl::Manner)>,
    /// What the part is to the one before it.
    pub link: Link,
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
    mut mannered: Option<(usize, String)>,
) -> Wording {
    let mut reply = Wording { text: String::new(), parts: Vec::new() };
    let context = lingua::mcl::Context::default();
    let parts: Vec<Part> = parts.into_iter().collect();
    let mut together = word_together(compatible, &parts, &context).unwrap_or_default().into_iter();
    for Part { id, plan, words, can_quote, native, link } in parts {
        let explicit = words.is_some();
        let joined = together.next();
        let (text, complete, may_shorten) = if let Some(text) = joined {
            (text, true, false)
        } else if let Some((words, complete)) = words {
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
        // The words of the main part, in the manner of the speaker, when it is worded by itself and states no price.
        let text = if may_shorten && complete && price.is_none() && !matches!(plan.utt.act, Act::Greet | Act::Farewell)
            && mannered.as_ref().is_some_and(|(at, _)| *at == id) {
            mannered.take().map_or(text, |(_, shorter)| shorter)
        } else {
            text
        };
        // What was worded by itself is led by what it is to the part before.
        let text = if matches!(link, Link::First | Link::Next) || text.trim().is_empty() {
            text
        } else {
            migrated.led(&text, link, &native.map_or_else(|| lingua::english::speech::said(plan).0.names, |(message, _)| message.names.clone()))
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

/// The texts of all parts worded as one turn, when every part has its whole meaning as a message: a thing named in
/// one part is "it" in the next. None when a part is worded in another way; then each is worded by itself.
fn word_together(language: &dyn LanguagePort, parts: &[Part], context: &lingua::mcl::Context) -> Option<Vec<String>> {
    if parts.len() < 2 || names_two_of_a_kind(parts) {
        return None;
    }
    let (_, manner) = parts[0].native?;
    let mut turn = Vec::with_capacity(parts.len());
    for part in parts {
        let (message, own) = part.native?;
        if part.words.is_some() || own != manner || lingua::english::speech::age_wording_brevity(part.plan).is_some()
            || matches!(part.plan.utt.act, Act::Greet | Act::Thank | Act::Farewell)
            || !lingua::english::port::English::preserves_plan(message, part.plan) {
            return None;
        }
        // The links are said once, by `led`, whichever way the part is worded.
        turn.push(TurnPart { message, link: Link::Next });
    }
    let texts: Vec<String> = language.word_turn(&turn, context, manner)?.into_iter().filter_map(complete_text).collect();
    (texts.len() == parts.len()).then_some(texts)
}

/// Whether the parts name two different things of one kind (two lots of bread, by the ids of the things): a pronoun for the
/// second ("it") would not say which, so the parts are not worded as one turn and each names its own noun. A thing named
/// once in general and once by id is one thing (the stock, then its price).
fn names_two_of_a_kind(parts: &[Part]) -> bool {
    use lingua::english::{Arg, Concept};
    let mut named: Vec<(Concept, u32)> = Vec::new();
    for part in parts {
        let Some(content) = part.plan.utt.content.as_ref() else { continue };
        for arg in [&content.agent, &content.patient, &content.thing, &content.owner, &content.place] {
            if let Arg::Thing { concept, referent: Some(id), .. } = arg {
                if named.iter().any(|&(c, other)| c == *concept && other != *id) {
                    return true;
                }
                named.push((*concept, *id));
            }
        }
    }
    false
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
            link: Link::First,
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
            native: Some((&meaning, lingua::english::manner::WHOLE)), link: Link::First };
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
            Part { id: 1, plan: &fallback, words: Some((" ", false)), can_quote: false, native: None, link: Link::First },
            Part { id: 2, plan: &age, words: None, can_quote: true, native: None, link: Link::First },
            Part { id: 3, plan: &greeting, words: Some(("Hello.", false)), can_quote: false, native: None, link: Link::First },
        ];
        let context = LanguageContext::everything();
        let language = lingua::english::port::English::new(&context);
        let got = realise(parts, &language, &language, &context, Variation::default(), (PersonId(1), PersonId(2)), None);
        assert_eq!(got.text, "I am 47. Hello.");
        assert_eq!(got.parts.iter().map(|p| (p.id, p.complete)).collect::<Vec<_>>(), [(2, true), (3, false)]);
        assert!(got.parts.iter().all(|p| p.price.is_none()));
    }

    fn priced(lot: u32, coins: u32) -> SpeechPlan {
        use lingua::english::{say::Np, Concept};
        Say::new(Act::Assert, Concept::Cost).thing(Np::It(Concept::Bread, lot)).coins(coins).plan()
    }

    fn stock_of(general: bool) -> SpeechPlan {
        use lingua::english::{say::Np, Concept};
        let thing = if general { Np::Bare(Concept::Bread) } else { Np::It(Concept::Bread, 1) };
        Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(thing).qty(3).plan()
    }

    fn bare_part<'a>(id: usize, plan: &'a SpeechPlan) -> Part<'a> {
        Part { id, plan, words: None, can_quote: true, native: None, link: Link::First }
    }

    #[test]
    fn two_lots_of_one_kind_are_not_worded_as_one_turn_but_a_stock_and_its_price_are() {
        let (first, second, general, same_lot) = (priced(1, 3), priced(2, 5), stock_of(true), priced(1, 3));
        // Two referents of one kind: no pronoun may stand for the second.
        assert!(names_two_of_a_kind(&[bare_part(0, &first), bare_part(1, &second)]));
        // The stock said in general and the price of one lot: one thing, the pronoun is safe.
        assert!(!names_two_of_a_kind(&[bare_part(0, &general), bare_part(1, &first)]));
        // The same lot twice, or lots of two kinds, are no ambiguity.
        assert!(!names_two_of_a_kind(&[bare_part(0, &first), bare_part(1, &same_lot)]));
        assert!(!names_two_of_a_kind(&[bare_part(0, &stock_of(false)), bare_part(1, &first)]));
    }

    #[test]
    fn an_exact_price_survives_the_wording_of_one_part_or_of_two_lots() {
        let (first, second) = (priced(1, 3), priced(2, 5));
        let context = LanguageContext::everything();
        let language = lingua::english::port::English::new(&context);
        let run = |parts: Vec<Part>| realise(parts, &language, &language, &context, Variation::default(), (PersonId(1), PersonId(2)), None);
        let one = run(vec![bare_part(0, &first)]);
        let two = run(vec![bare_part(0, &first), bare_part(1, &second)]);
        let quotes = |wording: &Wording| wording.parts.iter().map(|part| part.price.map(|q| (q.thing.0, q.coins))).collect::<Vec<_>>();
        assert_eq!(quotes(&one), [Some((1, 3))], "{}", one.text);
        assert_eq!(quotes(&two), [Some((1, 3)), Some((2, 5))], "{}", two.text);
        assert!(two.parts.iter().all(|part| part.complete));
    }

    #[test]
    fn a_negated_part_is_worded_as_a_negation_and_not_as_its_affirmative() {
        use lingua::english::{say::Np, Concept};
        let have = |no: bool| Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Bread)).negated(no).plan();
        let (yes, no) = (have(false), have(true));
        assert!(!crate::line::negated(&yes) && crate::line::negated(&no), "the plans differ by the negation alone");
        let context = LanguageContext::everything();
        let language = lingua::english::port::English::new(&context);
        let run = |plan: &SpeechPlan| realise([bare_part(0, plan)], &language, &language, &context, Variation::default(), (PersonId(1), PersonId(2)), None);
        let (said_yes, said_no) = (run(&yes), run(&no));
        assert!(said_yes.parts[0].complete && said_no.parts[0].complete, "{} / {}", said_yes.text, said_no.text);
        assert_ne!(said_yes.text, said_no.text);
        assert!(["n't", " not ", " no "].iter().any(|mark| said_no.text.contains(mark)), "{}", said_no.text);
        assert!(!["n't", " not ", " no "].iter().any(|mark| said_yes.text.contains(mark)), "{}", said_yes.text);
    }
}
