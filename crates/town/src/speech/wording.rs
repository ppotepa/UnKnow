//! Realisation of a prepared reply. Delivery and deeds remain with the chat.

use kernel::PersonId;
use lingua::acts::Act;
use lingua::speech_plan::{LanguageContext, SpeechPlan};
use lingua::bridge::Tongue;
use lingua::voice::Variation;
use lingua::plan::{LanguagePort, Link, TurnPart};

use super::{quote_of, Quote};
use std::cell::Cell;

thread_local! {
    static SAID_WORDS: Cell<bool> = const { Cell::new(false) };
}

/// Switches on this thread the wording of a multi-part turn through `LanguagePort::word_turn_said`: what is remembered and
/// heard is the graph the words really said, and a deal whose price, count or term was lost opens no quote and carries no
/// deed. Off (the default): `word_turn`, and the plan of the part is what is remembered.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn set_said_words(on: bool) {
    SAID_WORDS.with(|s| s.set(on));
}

/// Whether [`set_said_words`] is on.
pub(crate) fn said_words() -> bool {
    SAID_WORDS.with(Cell::get)
}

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
    /// The part as the words really said it (`word_turn_said`), when the turn was worded so.
    pub said: Option<lingua::plan::Said>,
}

impl WordedPart {
    /// The part as a move of the turn the listener hears, with what the wording dropped marked on it, so that a deal that
    /// lost a term cannot lead to a deed (`Said::as_move`). None when the part was not worded by `word_turn_said`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) fn heard_move(&self, source: std::ops::Range<usize>) -> Option<lingua::plan::turn::Move> {
        self.said.as_ref().map(|said| said.as_move(source))
    }
}

pub(super) fn realise<'a>(
    parts: impl IntoIterator<Item = Part<'a>>,
    migrated: &dyn Tongue,
    compatible: &dyn Tongue,
    cx: &LanguageContext,
    variation: Variation,
    parties: (PersonId, PersonId),
    mannered: Option<(usize, String)>,
) -> Wording {
    realise_again(parts, migrated, compatible, cx, variation, parties, mannered, 0)
}

/// [`realise`] for a reply said over again when `phrase` is not 0: a part with no fixed words is said in another phrasing,
/// the first from `phrase` on that differs from the plain one.
#[allow(clippy::too_many_arguments)]
pub(super) fn realise_again<'a>(
    parts: impl IntoIterator<Item = Part<'a>>,
    migrated: &dyn Tongue,
    compatible: &dyn Tongue,
    cx: &LanguageContext,
    variation: Variation,
    parties: (PersonId, PersonId),
    mut mannered: Option<(usize, String)>,
    phrase: u32,
) -> Wording {
    let mut reply = Wording { text: String::new(), parts: Vec::new() };
    let context = lingua::mcl::Context::default();
    let parts: Vec<Part> = parts.into_iter().collect();
    // the words of each part delivered: two parts may come to one sentence, which is said once
    let mut sentences: Vec<String> = Vec::new();
    let mut said_together = if said_words() && phrase == 0 { word_together_said(compatible, &parts, &context).unwrap_or_default() } else { Vec::new() }.into_iter();
    let mut together = if said_words() || phrase != 0 { Vec::new() } else { word_together(compatible, &parts, &context).unwrap_or_default() }.into_iter();
    for Part { id, plan, words, can_quote, native, link } in parts {
        let explicit = words.is_some();
        let joined_said = said_together.next().filter(|said| !said.wording.text.trim().is_empty());
        let joined = match &joined_said {
            Some(said) => Some(said.wording.text.clone()),
            None => together.next(),
        };
        let (text, complete, may_shorten) = if let Some(text) = joined {
            (text, true, false)
        } else if let Some((words, complete)) = words {
            (words.to_owned(), complete, false)
        } else if let Some(text) = another(compatible, plan, cx, variation, phrase) {
            (text, true, false)
        } else if let Some(text) = word_age(migrated, compatible, plan, native.map(|(meaning, _)| meaning), &context) {
            (text, true, false)
        } else if let Some(text) = word_in_turn(migrated, plan, native, &context) {
            (text, true, false)
        } else if let Some(text) = native.filter(|(message, _)| compatible.preserves_plan(message, plan))
            .and_then(|(message, manner)| complete_words(compatible, message, &context, manner)) {
            (text, true, true)
        } else {
            let realised = compatible.realize_varied(plan, cx, variation);
            (realised.text, realised.lost.is_empty(), true)
        };
        if text.trim().is_empty() {
            continue;
        }
        // A part whose words lost a term of a deal (its price or count) opens no quote.
        let whole = joined_said.as_ref().is_none_or(|said| said.deed && said.wording.lost.is_empty());
        let price = if !explicit && complete && can_quote && whole { quote_of(plan, parties.0, parties.1) } else { None };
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
            migrated.led(&text, link, &native.map_or_else(|| migrated.said(plan).0.names, |(message, _)| message.names.clone()))
        };
        if !text.trim().is_empty() {
            // said already: the part is delivered by the sentence before
            if !sentences.contains(&text) {
                if !reply.text.is_empty() {
                    reply.text.push(' ');
                }
                reply.text.push_str(&text);
                sentences.push(text);
            }
            reply.parts.push(WordedPart { id, complete, price, said: joined_said });
        }
    }
    reply
}

/// Whether a text is another with nothing but words put before or after it ("Well, I'm well.", "I'm well, really."): it is said no
/// other way.
fn only_adds(text: &str, plain: &str) -> bool {
    let bare = |s: &str| s.trim_end_matches(['.', '!', '?']).to_lowercase();
    bare(text).contains(&bare(plain))
}

/// The plan in a phrasing other than the plain one (`realize_phrased`, which keeps only what reads back the same), looked for from
/// `phrase` on. None when `phrase` is 0 or the language has no other.
fn another(language: &dyn Tongue, plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32) -> Option<String> {
    let start = phrase.checked_sub(1)?;
    // the last form opens with "Say,", which starts a talk and leads no answer
    let others = lingua::voice::PHRASES - 2;
    let plain = language.realize_varied(plan, cx, var).text;
    (0..others).map(|k| language.realize_phrased(plan, cx, var, 1 + (start + k) % others))
        .find(|said| said.lost.is_empty() && !said.text.is_empty() && !only_adds(&said.text, &plain))
        .map(|said| said.text)
}

/// The texts of all parts worded as one turn, when every part has its whole meaning as a message: a thing named in
/// one part is "it" in the next. None when a part is worded in another way; then each is worded by itself.
fn word_together(language: &dyn Tongue, parts: &[Part], context: &lingua::mcl::Context) -> Option<Vec<String>> {
    let (turn, manner) = turn_of(language, parts)?;
    let texts: Vec<String> = language.word_turn(&turn, context, manner)?.into_iter().filter_map(complete_text).collect();
    (texts.len() == parts.len()).then_some(texts)
}

/// `word_together` through `word_turn_said`: each part with the graph that was really said and whether it may lead to a deed.
fn word_together_said(language: &dyn Tongue, parts: &[Part], context: &lingua::mcl::Context) -> Option<Vec<lingua::plan::Said>> {
    let (turn, manner) = turn_of(language, parts)?;
    let said = language.word_turn_said(&turn, context, manner)?;
    (said.len() == parts.len()).then_some(said)
}

/// The parts as the parts of one turn, with the manner they share, when every part may be worded so.
fn turn_of<'a>(language: &dyn Tongue, parts: &'a [Part]) -> Option<(Vec<TurnPart<'a>>, lingua::mcl::Manner)> {
    if parts.len() < 2 || names_two_of_a_kind(parts) {
        return None;
    }
    let (_, manner) = parts[0].native?;
    let mut turn = Vec::with_capacity(parts.len());
    for part in parts {
        let (message, own) = part.native?;
        if part.words.is_some() || own != manner || language.age_wording_brevity(part.plan).is_some()
            || matches!(part.plan.utt.act, Act::Greet | Act::Thank | Act::Farewell)
            || !language.preserves_plan(message, part.plan) {
            return None;
        }
        // The links are said once, by `led`, whichever way the part is worded.
        turn.push(TurnPart { message, link: Link::Next });
    }
    Some((turn, manner))
}

/// Whether the parts name two different things of one kind (two lots of bread, by the ids of the things): a pronoun for the
/// second ("it") would not say which, so the parts are not worded as one turn and each names its own noun. A thing named
/// once in general and once by id is one thing (the stock, then its price).
fn names_two_of_a_kind(parts: &[Part]) -> bool {
    use lingua::concepts::Concept;
    use lingua::say::Arg;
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
    use lingua::concepts::Concept;
    use lingua::say::Arg;
    use lingua::mcl::legend::{self, Class};

    let migrated_assertion = plan.utt.act == Act::Assert && plan.utt.content.as_ref().is_some_and(|content| {
        let Arg::Thing { concept, .. } = content.thing else { return false };
        match content.pred {
            Concept::Be => content.agent == Arg::Speaker && legend::entry(concept.mcl()).class == Class::Trade,
            Concept::Have => content.agent == Arg::Speaker
                && (matches!(concept, Concept::Family | Concept::Spouse | Concept::Child | Concept::Husband | Concept::Wife | Concept::Son | Concept::Daughter)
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
    language: &dyn Tongue, compatible: &dyn Tongue, plan: &SpeechPlan, native: Option<&lingua::mcl::Message>,
    context: &lingua::mcl::Context,
) -> Option<String> {
    let legacy;
    let (message, brevity) = match native {
        Some(message) => (message, language.age_wording_brevity(plan)?),
        None => {
            legacy = language.age_wording_request(plan)?;
            (&legacy.0, legacy.1)
        }
    };
    let manner = lingua::mcl::Manner {
        register: plan.register,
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
    use lingua::bridge::PortSettings;
    use lingua::marks::Register;
    use lingua::say::Say;

    /// English with the listener's context, as the town builds it for one call.
    fn english_with(cx: &LanguageContext) -> Box<dyn Tongue + '_> {
        crate::test_tongue::tongue().with(PortSettings { cx, var: Variation::default(), told_days: 0 })
    }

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
        let message = crate::test_tongue::tongue().said(&plan).0;
        let part = Part {
            id: 0, plan: &plan, words: None, can_quote: false,
            native: Some((&message, lingua::voice::WHOLE)),
            link: Link::First,
        };
        let cx = LanguageContext::everything();
        let alternate = crate::test_tongue::over(Alternate);
        let reply = realise([part], &*alternate, &*alternate, &cx, Variation::default(), (PersonId(1), PersonId(2)), None);
        assert_eq!(reply.text, "Friend, hail.");
        assert_eq!((reply.parts[0].id, reply.parts[0].complete), (0, true));
    }

    #[test]
    fn a_sentence_is_said_once_in_a_reply() {
        let greeting = Say::bare(Act::Greet).plan();
        let part = |id| Part { id, plan: &greeting, words: Some(("Hello.", true)), can_quote: false, native: None, link: Link::First };
        let context = LanguageContext::everything();
        let language = english_with(&context);
        let got = realise([part(0), part(1)], &*language, &*language, &context, Variation::default(), (PersonId(1), PersonId(2)), None);
        assert_eq!(got.text, "Hello.");
        assert_eq!(got.parts.len(), 2);
    }

    #[test]
    fn a_reply_said_again_takes_another_phrasing() {
        let need = Say::new(Act::Assert, lingua::concepts::Concept::Need).agent(lingua::say::Np::Speaker)
            .thing(lingua::say::Np::Bare(lingua::concepts::Concept::Bread)).plan();
        let context = LanguageContext::everything();
        let language = english_with(&context);
        let said = |phrase| {
            let part = Part { id: 0, plan: &need, words: None, can_quote: false, native: None, link: Link::First };
            realise_again([part], &*language, &*language, &context, Variation::default(), (PersonId(1), PersonId(2)), None, phrase).text
        };
        assert_ne!(said(0), said(1));
    }

    #[test]
    fn an_answer_said_again_is_never_led_with_say() {
        let unknown = Say::new(Act::Assert, lingua::concepts::Concept::Know).agent(lingua::say::Np::Speaker).no()
            .certainty(lingua::marks::Certainty::DontKnow).plan();
        let context = LanguageContext::everything();
        let language = english_with(&context);
        for phrase in 1..lingua::voice::PHRASES {
            let part = Part { id: 0, plan: &unknown, words: None, can_quote: false, native: None, link: Link::First };
            let said = realise_again([part], &*language, &*language, &context, Variation::default(), (PersonId(1), PersonId(2)), None, phrase).text;
            assert!(!said.starts_with("Say, "), "{said}");
        }
    }

    #[test]
    fn declining_the_native_age_uses_the_same_english_fallback() {
        let age = crate::answer::exact_age(47, true, Register::Plain);
        let meaning = crate::test_tongue::tongue().said(&age).0;
        let context = LanguageContext::everything();
        let english = english_with(&context);
        let part = || Part { id: 0, plan: &age, words: None, can_quote: false,
            native: Some((&meaning, lingua::voice::WHOLE)), link: Link::First };
        let run = |port: &dyn Tongue| realise(
            [part()], port, &*english, &context, Variation::default(), (PersonId(1), PersonId(2)), None,
        );
        let fallback = run(&*crate::test_tongue::over(Alternate));
        assert_eq!(fallback.text, "I am 47.");
        assert_eq!(fallback.text, run(&*english).text);
        assert!(fallback.parts[0].complete);
    }

    #[test]
    fn realised_parts_keep_ids_and_distinguish_opaque_words() {
        let age = crate::test_tongue::tongue().age_plan(47, true, Register::Plain);
        let fallback = Say::bare(Act::Clarify).plan();
        let greeting = Say::bare(Act::Greet).plan();
        let parts = [
            Part { id: 1, plan: &fallback, words: Some((" ", false)), can_quote: false, native: None, link: Link::First },
            Part { id: 2, plan: &age, words: None, can_quote: true, native: None, link: Link::First },
            Part { id: 3, plan: &greeting, words: Some(("Hello.", false)), can_quote: false, native: None, link: Link::First },
        ];
        let context = LanguageContext::everything();
        let language = english_with(&context);
        let got = realise(parts, &*language, &*language, &context, Variation::default(), (PersonId(1), PersonId(2)), None);
        assert_eq!(got.text, "I am 47. Hello.");
        assert_eq!(got.parts.iter().map(|p| (p.id, p.complete)).collect::<Vec<_>>(), [(2, true), (3, false)]);
        assert!(got.parts.iter().all(|p| p.price.is_none()));
    }

    fn priced(lot: u32, coins: u32) -> SpeechPlan {
        use lingua::concepts::Concept;
        use lingua::say::Np;
        Say::new(Act::Assert, Concept::Cost).thing(Np::It(Concept::Bread, lot)).coins(coins).plan()
    }

    fn stock_of(general: bool) -> SpeechPlan {
        use lingua::concepts::Concept;
        use lingua::say::Np;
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
        let language = english_with(&context);
        let run = |parts: Vec<Part>| realise(parts, &*language, &*language, &context, Variation::default(), (PersonId(1), PersonId(2)), None);
        let one = run(vec![bare_part(0, &first)]);
        let two = run(vec![bare_part(0, &first), bare_part(1, &second)]);
        let quotes = |wording: &Wording| wording.parts.iter().map(|part| part.price.map(|q| (q.thing.0, q.coins))).collect::<Vec<_>>();
        assert_eq!(quotes(&one), [Some((1, 3))], "{}", one.text);
        assert_eq!(quotes(&two), [Some((1, 3)), Some((2, 5))], "{}", two.text);
        assert!(two.parts.iter().all(|part| part.complete));
    }

    #[test]
    fn a_negated_part_is_worded_as_a_negation_and_not_as_its_affirmative() {
        use lingua::concepts::Concept;
        use lingua::say::Np;
        let have = |no: bool| Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Bread)).negated(no).plan();
        let (yes, no) = (have(false), have(true));
        assert!(!crate::line::negated(&yes) && crate::line::negated(&no), "the plans differ by the negation alone");
        let context = LanguageContext::everything();
        let language = english_with(&context);
        let run = |plan: &SpeechPlan| realise([bare_part(0, plan)], &*language, &*language, &context, Variation::default(), (PersonId(1), PersonId(2)), None);
        let (said_yes, said_no) = (run(&yes), run(&no));
        assert!(said_yes.parts[0].complete && said_no.parts[0].complete, "{} / {}", said_yes.text, said_no.text);
        assert_ne!(said_yes.text, said_no.text);
        assert!(["n't", " not ", " no "].iter().any(|mark| said_no.text.contains(mark)), "{}", said_no.text);
        assert!(!["n't", " not ", " no "].iter().any(|mark| said_yes.text.contains(mark)), "{}", said_yes.text);
    }

    /// An adapter whose turn wording drops the amount of every part.
    struct Lossy(&'static dyn Tongue);

    impl LanguagePort for Lossy {
        fn read(&self, _: &str, _: &lingua::mcl::Context) -> lingua::plan::Readings {
            lingua::plan::Readings::default()
        }

        fn word(&self, m: &lingua::mcl::Message, c: &lingua::mcl::Context, manner: lingua::mcl::Manner) -> Option<lingua::plan::Wording> {
            self.0.word(m, c, manner)
        }

        fn word_turn(&self, parts: &[TurnPart<'_>], c: &lingua::mcl::Context, manner: lingua::mcl::Manner) -> Option<Vec<lingua::plan::Wording>> {
            self.0.word_turn(parts, c, manner)
        }

        fn word_turn_said(&self, parts: &[TurnPart<'_>], _: &lingua::mcl::Context, _: lingua::mcl::Manner) -> Option<Vec<lingua::plan::Said>> {
            parts.iter().map(|part| Some(lingua::plan::Said {
                wording: lingua::plan::Wording { text: "It costs something.".into(), lost: vec![lingua::mcl::Role::Amount] },
                said: part.message.clone(),
                deed: false,
            })).collect()
        }
    }

    /// A turn worded through `word_turn_said` remembers the graph that was said, and a price the words lost opens no quote;
    /// with the switch off the same turn is worded by `word_turn` and its price stands.
    #[test]
    fn a_price_the_words_lost_opens_no_quote_when_the_turn_is_worded_as_said() {
        let (first, second) = (priced(1, 3), priced(1, 3));
        let meaning = |plan: &SpeechPlan| crate::test_tongue::tongue().said(plan).0;
        let (m1, m2) = (meaning(&first), meaning(&second));
        let whole = lingua::voice::WHOLE;
        let parts = || vec![
            Part { id: 0, plan: &first, words: None, can_quote: true, native: Some((&m1, whole)), link: Link::First },
            Part { id: 1, plan: &second, words: None, can_quote: true, native: Some((&m2, whole)), link: Link::First },
        ];
        let context = LanguageContext::everything();
        let language = crate::test_tongue::over(Lossy(crate::test_tongue::tongue()));
        let run = || realise(parts(), &*language, &*language, &context, Variation::default(), (PersonId(1), PersonId(2)), None);
        let off = run();
        set_said_words(true);
        let on = run();
        set_said_words(false);
        assert!(off.parts.iter().all(|part| part.said.is_none()), "off: the plan's graph, no said graph");
        assert!(on.parts.iter().all(|part| part.said.is_some() && part.price.is_none()), "on: said graph kept, no quote: {}", on.text);
        let move_of = on.parts[0].heard_move(0..on.text.len()).expect("a heard move");
        assert_eq!(move_of.marks.lost, vec![lingua::mcl::Role::Amount]);
        assert_eq!(move_of.meaning, m1);
    }
}
