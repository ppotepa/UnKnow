//! The composer path: its switch and counters, the composed text and the entry points that choose between it and the old realizer.

use super::*;

pub(super) static COMPOSER_STATS: std::sync::Mutex<Vec<(String, u32)>> = std::sync::Mutex::new(Vec::new());

pub(super) fn gap_kind(g: &super::constructions::Gap) -> String {
    use super::constructions::Gap;
    match g {
        Gap::NoConstruction(a) => format!("no construction for {a:?}"),
        Gap::NoWord(c) => format!("no word for {c:?}"),
        Gap::TwoPropositions => "two propositions".into(),
        Gap::Unsupported(w) => format!("unsupported: {w}"),
    }
}

pub(super) fn note_composer(kind: &str) {
    if std::env::var_os("UKNOWN_COMPOSER_STATS").is_none() {
        return;
    }
    let mut v = COMPOSER_STATS.lock().unwrap();
    match v.iter_mut().find(|(k, _)| k == kind) {
        Some((_, n)) => *n += 1,
        None => v.push((kind.to_string(), 1)),
    }
}

/// How the lines of this process were worded, by kind, when `UKNOWN_COMPOSER_STATS` is set: the
/// composer's own count and each reason a line was left to the old realizer (packet 4L11).
pub fn composer_stats() -> Vec<(String, u32)> {
    let mut v = COMPOSER_STATS.lock().unwrap().clone();
    v.sort();
    v
}

pub(super) static COMPOSER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Turns the composer on: the text of a plan is then what [`super::constructions::say_in`] says of
/// the plan's message (packet 4L11); off, it is the old realizer's own text.
pub fn set_composer(on: bool) {
    COMPOSER.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the composer is the speaker.
pub fn composer_on() -> bool {
    COMPOSER.load(std::sync::atomic::Ordering::Relaxed)
}

thread_local! {
    static FROM_GRAMMAR: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// The switch of this thread (on by default): a message is first said from a row of the grammar whose recipe says
/// `direction both` or `direction output` and fits it (`constructions::spoken`); with it off only the table of
/// constructions speaks.
pub fn set_from_grammar(on: bool) {
    FROM_GRAMMAR.with(|f| f.set(on));
}

/// Whether the rows of the grammar speak first (they do, by default).
pub fn from_grammar() -> bool {
    FROM_GRAMMAR.with(|f| f.get())
}

/// What the composer says of a plan: the plan as a message, then the construction of it.
pub(in super::super) fn composed(plan: &SpeechPlan, cx: &LanguageContext, var: Variation) -> Result<String, super::constructions::Gap> {
    worded(plan, cx, var, None)
}

/// The sure statement of `plan` said to one who asked `question`, by its asked part alone.
pub(in super::super) fn short_answer(plan: &SpeechPlan, question: &crate::mcl::Message, cx: &LanguageContext, var: Variation) -> Option<String> {
    (plan.utt.act == Act::Assert && plan.certainty == Certainty::Sure).then(|| worded(plan, cx, var, Some(question)).ok()).flatten()
}

fn worded(plan: &SpeechPlan, cx: &LanguageContext, var: Variation, question: Option<&crate::mcl::Message>) -> Result<String, super::constructions::Gap> {
    use super::constructions::{say_set, short_set, Setting, Who};
    // The old realizer names no teller ("I heard that ..."): a plan's `source` is worded only through a message
    // of its own that says it (below).
    let mut utt = plan.utt.clone();
    if let Some(c) = utt.content.as_mut() {
        c.source = Arg::None;
    }
    // A line made with `Say` carries its own message, and that is what is worded: a name or a kind the
    // message cannot take was decided there (the line then has no message and goes the adapter's way).
    let own = plan.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_deref().cloned());
    // The idioms of the town with an empty slot ("I see.", "I am glad.", "No harm done."): a thing said as
    // "it" has no message, so the composer says them as the fixed phrases they are.
    if own.is_none() && plan.utt.act == Act::Exclaim {
        if let Some((t, end)) = plan.utt.content.as_ref().and_then(|c| if c.agent == Arg::Third(2) || c.thing == Arg::Third(2) { social_wording(Act::Exclaim, c, plan.register) } else { None }) {
            return Ok(format!("{}{end}", cap_first(&t)));
        }
    }
    // "How do you know I have a pen?" and "Who told you?" (packet OG): a fixed formula around one clause.
    if let Some(c) = plan.utt.content.as_ref().filter(|c| super::constructions::challenge::is_challenge(plan.utt.act, c)) {
        let inner = super::constructions::challenge::known_clause(c).and_then(|k| {
            let said = SpeechPlan { utt: Utterance { act: Act::Assert, content: Some(k.clone()), cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
            composed(&said, cx, Variation::default()).ok().map(|t| t.trim_end_matches('.').to_string())
        });
        if let Some((t, end)) = super::constructions::challenge::wording(c, inner.as_deref(), plan.register) {
            return Ok(format!("{}{end}", cap_first(&t)));
        }
    }
    // A question back about nothing that can be named is the bare clarification, never "Is something?". A thing the
    // message holds ("Which place do you mean?") is something.
    let nothing = |a: &Arg| matches!(a, Arg::None | Arg::Unknown | Arg::Asked);
    let empty = plan.utt.act == Act::Clarify
        && plan.utt.content.as_ref().is_some_and(|c| c.pred == crate::concepts::Concept::Be && c.quality.is_none() && nothing(&c.agent) && nothing(&c.thing) && nothing(&c.place))
        && !own.as_ref().is_some_and(|m| matches!(m.nodes.first(), Some(crate::mcl::Node::En(crate::mcl::Ent::Desc { .. }) | crate::mcl::Node::Op { .. })));
    let own = if empty { Some(crate::english::say::Say::bare(Act::Clarify).message()) } else { own };
    let message = match own {
        // A line reported from someone ("Mara told me that ...", `Say::said_by`) carries the teller in its own
        // message, under `Says`: that is worded (4S6).
        Some(m) if plan.utt.content.as_ref().is_some_and(|c| c.source == Arg::None) || matches!(m.nodes.first(), Some(crate::mcl::Node::Op { op: crate::mcl::Op::Says, .. })) => m,
        _ => {
            let reading = Reading { utt, confidence: 100, certainty: plan.certainty };
            let (message, lost) = super::adapt::reading_to_mcl_free(&reading);
            // What the message could not carry the composer cannot say (the cue is written after the text).
            if lost.0.iter().any(|l| *l != "cue") {
                if std::env::var_os("UKNOWN_COMPOSER_LOG").is_some() {
                    eprintln!("COMPLOST\t{:?}\t{:?}", lost.0, plan.utt.content.as_ref().map(|c| format!("{c:?}").replace("None", "-")));
                }
                return Err(super::constructions::Gap::Unsupported("the message lost part of the plan"));
            }
            message
        }
    };
    let sex = |e: &crate::mcl::Ent| match e {
        crate::mcl::Ent::Person(1) => Some(true),
        crate::mcl::Ent::Person(2) => Some(false),
        _ => None,
    };
    let (speaker_name, addressee_name) = (cx.speaker_name.clone(), cx.addressee_name.clone());
    // A house label is carried by the plan, while the message has its id.
    // Bind only the one explicit location, never a different place in a report.
    let named_site = plan.utt.content.as_ref().and_then(|c| {
        let Arg::Name(label) = &c.place else { return None };
        let mut places = message.nodes.iter().filter_map(|n| match n {
            crate::mcl::Node::En(crate::mcl::Ent::Place(p)) => Some(*p),
            _ => None,
        });
        let id = places.next()?;
        (places.next().is_none() && c.link.is_none()).then_some((id, label))
    });
    let names = move |e: &crate::mcl::Ent| match e {
        crate::mcl::Ent::Speaker => speaker_name.clone(),
        crate::mcl::Ent::Addressee => addressee_name.clone(),
        crate::mcl::Ent::Place(p) => named_site.filter(|(id, _)| id == p).map(|(_, label)| label.clone()),
        _ => None,
    };
    let who = Who { speaker: &crate::mcl::Ent::Speaker, addressee: &crate::mcl::Ent::Addressee, sex: &sex, name: &names };
    let set = Setting { greeting: var.greeting, item: var.item, daypart: cx.daypart, addressee: cx.addressee_name.clone(), idiom: var.idiom, profile: var.profile, here: cx.here };
    // Wordiness (6L3): a terse speaker says Polite and Warm as Plain, a wordy one says Plain as Warm; plain
    // wordiness (1, the default) changes nothing.
    let register = match (var.profile.wordiness, plan.register) {
        (0, Register::Polite | Register::Warm) => Register::Plain,
        (2, Register::Plain) => Register::Warm,
        (_, r) => r,
    };
    // The message is first simplified to the profile (a message that fits comes back whole); each result is
    // said and the texts are joined by one space.
    let mut out: Result<String, super::constructions::Gap> = Ok(String::new());
    let style = super::compose::Style { contract: plan.register != Register::Curt };
    if let Some(q) = question {
        return short_set(&message, q, &who, &set).ok_or(super::constructions::Gap::Unsupported("no short answer"));
    }
    for (i, part) in crate::mcl::profile::simplify(&message, &var.profile).iter().enumerate() {
        match super::constructions::with_merged_values(|| say_set(part, &who, style, register, &set)) {
            Ok(t) => {
                if let Ok(all) = out.as_mut() {
                    if i > 0 {
                        all.push(' ');
                    }
                    all.push_str(&t);
                }
            }
            Err(e) => {
                out = Err(e);
                break;
            }
        }
    }
    // The slips of a learner come after the composition (6L4); the full speaker makes none.
    if let Ok(text) = out.as_mut() {
        let (slipped, _) = super::constructions::errors::slip(text, &var.profile, super::constructions::errors::key_of(text));
        *text = slipped;
    }
    // A filler before a statement ("Well, the bread is ready."): the speaker's own, the meaning is the same.
    if let (Ok(text), Some(w), Act::Assert) = (out.as_mut(), var.idiom.opener_word(), plan.utt.act) {
        if plan.register != Register::Curt && !text.ends_with('?') && text.contains(' ') {
            *text = with_opener(w, text);
        }
    }
    // a line of its own begins with a capital
    if let Ok(text) = out.as_mut() {
        *text = cap_first(text);
    }
    if out.is_err() && std::env::var_os("UKNOWN_COMPOSER_LOG").is_some() {
        eprintln!("COMPMSG\t{:?}\t{:?} {:?}\t{:?}\t{:?}", out, message.act, message.certainty, message.nodes, message.names);
    }
    out
}

/// "Well, the bread is ready.": the filler, then the sentence with its first word in lower case where that
/// word is never a name ("I" and the function words); a name keeps its capital. The filler is never a sentence of
/// its own.
pub(super) fn with_opener(w: &str, text: &str) -> String {
    format!("{}, {}", cap_first(w), after_opener(text))
}

/// `text` as it goes on after an opener ("As I said, ...", "Well, ..."): only "I" and a name keep their capital.
pub(in super::super) fn after_opener(text: &str) -> String {
    let first = text.split(|c: char| !c.is_alphabetic() && c != '\'').next().unwrap_or("");
    // A word of the lexicon or a function word is a common word and loses its capital after the filler; "I" and any word the
    // lexicon does not hold (a name) keep it.
    let lower = first.to_lowercase();
    let known = super::super::lexicon::lookup(&lower);
    // A word the language gives a class in lower case is a common word. A second word with a capital that is not "I" makes the
    // start a name of several words ("The Ember Plow", "Kana Brantham"), which keeps its capital.
    let classed = crate::english::graph::classes::classify(&lower).first().is_some_and(|w| !w.text.is_empty() && !w.cls.is_empty());
    let second = text.split_whitespace().nth(1).unwrap_or("");
    let named = second.chars().next().is_some_and(char::is_uppercase) && second != "I" && !second.starts_with("I'");
    let plain = first != "I" && !first.starts_with("I'") && !named && (classed || known.noun.is_some() || known.verb.is_some() || super::super::lexicon::is_function(&lower));
    let mut chars = text.chars();
    if !plain {
        return text.to_string();
    }
    chars.next().map(|f| f.to_lowercase().chain(chars).collect()).unwrap_or_default()
}

/// The text of a turn with the speaker's hesitation before its first sentence: a statement only (not a question,
/// not a single word), and none for a speaker whose idiom has no filler.
pub(in super::super) fn hesitated(idiom: &crate::voice::Idiom, text: &str) -> String {
    match idiom.opener_word() {
        Some(w) if !text.ends_with('?') && text.contains(' ') => with_opener(w, text),
        _ => text.to_string(),
    }
}

pub(in super::super) fn realize_with(plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32) -> Realization {
    realize_by(plan, cx, var, phrase, composer_on())
}

/// As [`realize_with`], the text of the plan from the composer when `composer` is set and the
/// plan's message holds all of it. The old realizer is run only for a plan the composer has a gap
/// for.
pub(in super::super) fn realize_by(plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32, composer: bool) -> Realization {
    realize_inner(plan, cx, var, phrase, composer, true).expect("the old realizer words every plan")
}

/// The line of a plan's own message and nothing else: none where the composer has a gap for the message or the
/// speaker lacks a concept of it (the old realizer would be needed, and it words the plan, not the message).
pub(in super::super) fn realize_composed(plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32) -> Option<Realization> {
    realize_inner(plan, cx, var, phrase, true, false)
}

pub(in super::super) fn realize(plan: &SpeechPlan, cx: &LanguageContext) -> Realization {
    realize_with(plan, cx, Variation::default(), 0)
}

#[cfg(test)]
mod opener_tests {
    use super::with_opener;

    #[test]
    fn the_word_after_a_filler_keeps_its_capital_only_as_a_name_or_i() {
        assert_eq!(with_opener("er", "Bread costs three coins."), "Er, bread costs three coins.");
        assert_eq!(with_opener("er", "Wood is dear."), "Er, wood is dear.");
        assert_eq!(with_opener("er", "Kana Brantham needs help."), "Er, Kana Brantham needs help.");
        assert_eq!(with_opener("er", "I am a host."), "Er, I am a host.");
        assert_eq!(with_opener("well", "I'm well."), "Well, I'm well.");
        assert_eq!(with_opener("well", "The inn is near."), "Well, the inn is near.");
    }
}
