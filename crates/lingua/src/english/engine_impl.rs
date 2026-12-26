//! The engine and the repair of a line.

use super::*;

pub(super) fn names_arg(c: &Content, f: impl Fn(&Arg) -> bool) -> bool {
    [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].into_iter().any(f)
}

/// Whether the line asks to be told the last thing again ("Repeat that.", "Say that again."): "that" is the listener's own
/// last line, which the talk holds, and no referent to ask about.
fn says_again(act: Act, c: &Content) -> bool {
    act == Act::Request && c.pred == Concept::Tell && c.agent == Arg::Addressee && c.patient == Arg::Speaker && c.thing == Arg::Third(2)
}

/// "Why?": the question is about what was said last, whose own "it" was settled when it was said ([`super::moves::why_said`]).
fn asks_grounds(c: &Content) -> bool {
    c.frame.as_ref().and_then(|f| f.message.as_ref()).is_some_and(|m| {
        matches!(m.nodes.first(), Some(crate::mcl::Node::Ev { concept, .. }) if crate::mcl::legend::name_of(*concept) == "Refuse") && m.act == crate::mcl::Act::AskWh
    })
}

/// Whether the line is a verdict on "it" or "that" ("That is great.", "It is not your fault."): it remarks on what was just
/// said or done, so there is nothing to ask "Which one?" about.
fn a_verdict(act: Act, c: &Content) -> bool {
    // "That is wrong.": the word of the judgement may stand in the message alone
    let judged = || c.frame.as_ref().and_then(|f| f.message.as_ref()).is_some_and(|m| {
        matches!(m.nodes.first(), Some(crate::mcl::Node::Ev { roles, .. }) if roles.iter().any(|(r, _)| *r == crate::mcl::Role::Quality))
    });
    act == Act::Assert && c.pred == Concept::Be && c.agent == Arg::Third(2) && (c.quality.is_some() || c.neg || judged())
}

/// What must be repaired before the best reading can be used; none when it is
/// clear. Nothing is invented: an unknown word or an unresolved pronoun is
/// reported, never replaced by a guess. A bare "yes" or "OK, deal" with two or
/// more `offers` open is `WhichOffer`, never an acceptance of one.
pub fn repair(a: &Analysis, offers: &[OpenOffer]) -> Option<Repair> {
    // A refused analysis has no reading, only the hints of what the reader could not take: the unknown word or the word known
    // only by its class is asked about (the refusal itself stays; the question is worded from the hints).
    let Some(best) = a.readings.first() else {
        return a.unknown.first().map(|span| Repair::UnknownWord(*span)).or_else(|| a.class_only.first().map(|span| Repair::ClassWord(*span)));
    };
    let c = best.utt.content.as_ref();
    if best.utt.act == Act::Accept && c.is_none() && offers.len() > 1 {
        return Some(Repair::WhichOffer(offers.iter().map(|o| o.id).collect()));
    }
    if let Some(ch) = a.seq.tie() {
        return Some(Repair::Ambiguous(ch.question.clone()));
    }
    if let (Some(span), Some(c)) = (a.unknown.first(), c) {
        if names_arg(c, |x| *x == Arg::Unknown) {
            return Some(Repair::UnknownWord(*span));
        }
    }
    if let Some(c) = c {
        // The empty "it" of an exclamation ("Never mind.", "No harm done.") refers to nothing: it is no referent to ask about.
        if names_arg(c, |x| matches!(x, Arg::Third(2))) && !read::expletive_it(best.utt.act, c) && !super::reference::impersonal(c) && best.utt.act != Act::Exclaim && !says_again(best.utt.act, c) && !a_verdict(best.utt.act, c) && !asks_grounds(c) {
            return Some(Repair::UnresolvedReferent);
        }
    }
    // A word known only by its class has a concept in the general table and is read as it: the reading stands, with what
    // confidence it has, and the word is not asked about. A line with no reading still reports it, above.
    a.ambiguous_ref.then_some(Repair::AmbiguousReferent)
}

pub use crate::acts::rests_on_class;

/// The offer a bare acceptance takes: only when exactly one is open.
pub fn accepted_offer(a: &Analysis, offers: &[OpenOffer]) -> Option<u32> {
    let best = a.readings.first()?;
    match offers {
        [one] if best.utt.act == Act::Accept && best.utt.content.is_none() => Some(one.id),
        _ => None,
    }
}

/// A word that can be asked about as "What is a ...?": one whole word, a noun-like
/// shape. Adjectives, adverbs, verb forms and short words are not repeated, and
/// the word is never altered unless a long plural can be made singular.
pub(super) fn askable(w: &str) -> bool {
    const ADVERBS: [&str; 10] = word_list!(ENGINE_IMPL_ADVERBS);
    !ADVERBS.contains(&w)
        && w.chars().count() >= 6
        && w.chars().all(|c| c.is_alphabetic())
        && !["ly", "ful", "ous", "ive", "ing", "ed", "ish", "able", "less"].iter().any(|x| w.ends_with(x))
}

pub(super) fn repair_word_is_non_noun(word: &str, class_only: bool) -> bool {
    let lexical = lexicon::lookup(word);
    if lexical.noun.is_some() {
        return false;
    }
    // A form of a verb the lexicon holds ("trusts") is that verb, not an unknown noun: it is asked about as written, never as a noun of its own.
    if morph::analyse(word).iter().any(|a| a.cat == morph::Cat::Verb) {
        return true;
    }
    let mut entries = entry::entries_for(word).peekable();
    if entries.peek().is_some() {
        return !entries.any(|entry| entry.cat == morph::Cat::Noun);
    }
    class_only && general::after(lexical, word).noun.is_none()
}

/// Whether the word that starts at byte `at` of the line is the verb of a clause of its most likely cut (`segment`): a word the
/// lexicon lacks may still stand where only a verb can.
fn is_verb_of_clause(line: &str, at: usize) -> bool {
    let toks: Vec<_> = token::tokenize(line).into_iter().filter(|t| matches!(t.k, token::TK::Word)).collect();
    let Some(index) = toks.iter().position(|t| t.s == at) else { return false };
    let words: Vec<&str> = toks.iter().map(|t| t.t.as_str()).collect();
    segment::segment(&words).first().is_some_and(|cut| cut.segments.iter().any(|s| s.verb.contains(&index)))
}

/// The question that asks for a repair, in words the line itself supplied:
/// "What is a zorbleberry?" for an unknown word that is one whole noun-like word,
/// "What do you mean?" for any other unknown span (a pair of words, a short word,
/// an adjective: nothing is merged or invented), "Which one do you mean?" for a
/// reference. `line` is the text the repair was found in.
pub fn repair_question(r: &Repair, line: &str) -> String {
    match r {
        Repair::UnknownWord((s, e)) | Repair::ClassWord((s, e)) => {
            if !super::clarify::on_boundaries(line, (*s, *e)) {
                return "What do you mean?".to_string();
            }
            let w = line.get(*s..*e).unwrap_or("").trim().to_lowercase();
            // A verb known by class: "What do you mean, disagree?", never "What is a disagree?".
            let class_only = matches!(r, Repair::ClassWord(_));
            if (class_only && !w.is_empty() || askable(&w)) && repair_word_is_non_noun(&w, class_only) {
                return format!("What do you mean, {w}?");
            }
            // A word the clause takes for its verb ("the price that bothers me") is asked about as written, not as a noun.
            if askable(&w) && is_verb_of_clause(line, *s) {
                return format!("What do you mean, {w}?");
            }
            if askable(&w) { super::clarify::word_question(line, (*s, *e), &w) } else { "What do you mean?".to_string() }
        }
        Repair::Ambiguous(q) => q.clone(),
        _ => "Which one do you mean?".to_string(),
    }
}

impl Engine {
    /// Joins up to three worded plans in order into one turn ("Hello. The bread costs 2 coins.").
    /// Plans past the third are dropped. `used` and `lost` are those of all the plans.
    pub fn realize_many(&self, plans: &[SpeechPlan], cx: &LanguageContext, var: Variation) -> Realization {
        let mut out = Realization { text: String::new(), used: Vec::new(), lost: Vec::new() };
        for plan in plans.iter().take(3) {
            let r = realize::realize_with(plan, cx, var, 0);
            if r.text.is_empty() {
                out.lost.extend(r.lost);
                continue;
            }
            if !out.text.is_empty() {
                out.text.push(' ');
            }
            out.text.push_str(&r.text);
            out.used.extend(r.used);
            out.lost.extend(r.lost);
        }
        out.used.sort();
        out.used.dedup();
        out.lost.sort_by_key(|r| *r as u8);
        out.lost.dedup();
        out
    }

    /// Realizes with a cultural variation; `Variation::default()` gives exactly `realize`.
    pub fn realize_varied(&self, plan: &SpeechPlan, cx: &LanguageContext, var: Variation) -> Realization {
        realize::realize_with(plan, cx, var, 0)
    }

    /// As `realize_varied`, in one of `PHRASES` surface forms of the same meaning (packet M5);
    /// form 0, and any multiple of `PHRASES`, is exactly `realize_varied`.
    pub fn realize_phrased(&self, plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32) -> Realization {
        realize::realize_with(plan, cx, var, phrase)
    }
}

#[cfg(test)]
#[test]
fn a_class_word_with_a_concept_is_read_as_it() {
    let line = "Do you have a saddle?";
    let heard = Engine.analyze(line, &LanguageContext::everything());
    assert!(!heard.readings.is_empty() && !heard.class_only.is_empty(), "{heard:?}");
    assert_eq!(repair(&heard, &[]), None);
}
