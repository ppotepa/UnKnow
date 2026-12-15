//! Manner in the wording (packet 4L10, docs/lingua.md sections 7.2 and 8.1): how a clause is said by
//! a speaker who is hurried or rattled, never what it says. The manner is the MCL [`Manner`] of a
//! `say`. Its speech form is one of three, read from the manner alone by [`speech`]:
//! * whole: the text as before manners were written (brevity 0, not broken);
//! * short: brevity 1 to 3. The speaker drops what the listener can supply: [`short_words`];
//! * broken: a line cut off after its verb ("The bread is...") or restarted ("I - I need help.").
//!   Which of the two is a pure function of the clause: [`restarts`] is true for a statement of the
//!   speaker's own, and any other clause is cut off.
//!
//! Only the head clause (the first of the message) is clipped. Joined clauses keep their whole form,
//! except that a cut-off line with joined clauses is refused by [`super::compose::compose_in`].
//! The register of a manner is not used here: it is worded by [`super::constructions::construct_in`].
//!
//! No rule draws a number, keeps state or reads a clock.

use super::compose::{compose_in, Style};
use super::constructions::{construct_in, Gap, Piece, Who};
use super::plan::{Arg, Clause, ClauseType, Function, NounHead, Number, Person};
use super::verbgroup::verb_words;
use super::Register;
use crate::mcl::{Manner, Message};

/// The three forms of a manner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speech {
    Whole,
    Short,
    Broken,
}

/// The form a manner asks for. Broken (cut off or restarted) beats short, and short beats whole:
/// a manner that is both broken and brief is broken.
pub fn speech(m: Manner) -> Speech {
    if m.broken || m.cut_off {
        Speech::Broken
    } else if m.brevity > 0 {
        Speech::Short
    } else {
        Speech::Whole
    }
}

/// The whole manner: brevity 0, not broken, not cut off. Its register is set by the caller.
pub const WHOLE: Manner = Manner { register: crate::mcl::Register::Plain, brevity: 0, broken: false, cut_off: false };

/// Whether the clause's subject is the speaker: a first person singular pronoun.
pub fn speaker_subject(c: &Clause) -> bool {
    c.args.iter().any(|(f, a)| {
        *f == Function::Subject
            && matches!(a, Arg::Noun(n) if matches!(&n.head, NounHead::Pronoun(p) if p.person == Person::First && p.number == Number::Singular))
    })
}

/// Whether the clause has an adjective as its complement: "hungry" in "I feel hungry".
fn adjective_complement(c: &Clause) -> bool {
    c.args.iter().any(|(f, a)| *f == Function::Complement && matches!(a, Arg::Adj(_)))
}

fn is_article(w: &str) -> bool {
    matches!(w, "the" | "a" | "an")
}

fn is_be(w: &str) -> bool {
    matches!(w, "is" | "are" | "am" | "was" | "were")
}

/// The adjectives of the body and the mood: a speaker who says one of them is feeling something.
const FEELINGS: [&str; 12] =
    ["hungry", "thirsty", "tired", "afraid", "sad", "angry", "happy", "glad", "cold", "ill", "bad", "fine"];

/// Whether the words begin with the speaker's "I" (the plan writes it capital or not).
fn starts_with_i(words: &[String]) -> bool {
    words.first().is_some_and(|w| w.eq_ignore_ascii_case("i"))
}

/// Short rule 1: the speaker's subject goes before a verb of feeling or wanting. "I'm hungry." (or "I feel
/// hungry.") becomes "Hungry." (the subject and the copula or verb go, the adjective stays); "I need bread."
/// becomes "Need bread.". Only a statement whose subject is "I" is changed.
pub fn drop_speaker_before_feeling(c: &Clause, words: Vec<String>) -> Vec<String> {
    if c.kind != ClauseType::Statement || !speaker_subject(c) || !starts_with_i(&words) {
        return words;
    }
    let feeling = adjective_complement(c) && words.last().is_some_and(|w| FEELINGS.contains(&w.as_str()));
    if matches!(c.verb.lemma, "be" | "feel") && feeling && words.len() == 3 {
        return words[2..].to_vec();
    }
    if matches!(c.verb.lemma, "feel" | "need") && words.len() > 1 {
        return words[1..].to_vec();
    }
    words
}

/// Short rule 2: the article and the copula of a statement or a yes-no question of quality go, when the
/// subject is not the speaker's pronoun. "The bread is ready." becomes "Bread ready."; "Is the baker
/// ready?" becomes "Baker ready?". A negated copula is kept, and a wh-question keeps its article.
pub fn drop_article_and_copula(c: &Clause, words: Vec<String>) -> Vec<String> {
    let of_quality = matches!(c.kind, ClauseType::Statement | ClauseType::YesNo)
        && c.verb.lemma == "be"
        && !c.verb.negative
        && !speaker_subject(c)
        && adjective_complement(c);
    if !of_quality {
        return words;
    }
    let mut out = words;
    if let Some(i) = out.iter().position(|w| is_article(w)) {
        out.remove(i);
    }
    // The copula is the word before the adjective of a statement, and the first word of a yes-no question.
    let at = if c.kind == ClauseType::YesNo { 0 } else { out.len().saturating_sub(2) };
    if at + 1 < out.len() && is_be(&out[at]) {
        out.remove(at);
    }
    out
}

/// Short rule 3: a wh-question keeps its question word, and its copula contracts to it: "Where is the
/// baker?" becomes "Where's the baker?". Only "is" contracts this way.
pub fn clip_question_copula(c: &Clause, words: Vec<String>) -> Vec<String> {
    if !matches!(c.kind, ClauseType::Wh(_)) || words.len() < 3 || words[1] != "is" {
        return words;
    }
    let mut out = words;
    let contracted = format!("{}'s", out[0]);
    out[0] = contracted;
    out.remove(1);
    out
}

/// Short rule 4: "please" and the hedges of the warm register are dropped in a hurry. A word that is
/// not "please" is kept, so no other rule is affected.
pub fn drop_please(words: Vec<String>) -> Vec<String> {
    words.into_iter().filter(|w| w.to_lowercase() != "please").collect()
}

/// The words of a short line: rules 1 to 4 in this order, from the words of the clause without its
/// joined clauses.
pub fn short_words(c: &Clause, words: Vec<String>) -> Vec<String> {
    let words = drop_speaker_before_feeling(c, words);
    let words = drop_article_and_copula(c, words);
    let words = clip_question_copula(c, words);
    drop_please(words)
}

/// Whether a broken line restarts: a statement of the speaker's own, "I - I need help.". Every other
/// clause is cut off after its verb.
pub fn restarts(c: &Clause) -> bool {
    c.kind == ClauseType::Statement && speaker_subject(c)
}

/// The subject's person and number, for the verb's form. A clause with no subject, or a clause whose
/// subject is asked, is taken as third person singular.
fn agreement(c: &Clause) -> (Person, Number) {
    for (f, a) in &c.args {
        if *f == Function::Subject {
            if let Arg::Noun(n) = a {
                return match &n.head {
                    NounHead::Pronoun(p) => (p.person.clone(), p.number.clone()),
                    _ => (Person::Third, n.number.clone()),
                };
            }
        }
    }
    (Person::Third, Number::Singular)
}

/// The index, in the clause's words, of the first word of its verb group: a cut-off line ends after it.
/// Its error names the gap.
pub fn cut_at(c: &Clause, words: &[String]) -> Result<usize, &'static str> {
    let (person, number) = agreement(c);
    let group = verb_words(&c.verb, person, number, &c.kind).map_err(|_| "a verb group that is refused cannot be cut off")?;
    let first = group.words.first().ok_or("an empty verb group cannot be cut off")?;
    words.iter().position(|w| w == first).ok_or("the verb of a cut-off line is not among its words")
}

/// The text of a message in a manner: the pieces of [`construct_in`] in the manner's register, each
/// clause composed by [`compose_in`] in the manner's speech form, the pieces joined by one space. A
/// formula and a joined text stay whole. Whole gives the text of [`super::constructions::say_in`].
pub fn say_manner(m: &Message, who: &Who, style: Style, manner: Manner) -> Result<String, Gap> {
    let mut out: Vec<String> = Vec::new();
    for p in construct_in(m, who, style, english_register(manner.register))? {
        match p {
            Piece::Formula(f) => out.push(f.to_string()),
            Piece::Clause(c) => out.push(compose_in(&c, style, manner).map_err(Gap::Unsupported)?),
            Piece::Text(t) => out.push(t),
        }
    }
    Ok(out.join(" "))
}

/// The register of an MCL manner as the English module names it.
fn english_register(r: crate::mcl::Register) -> Register {
    match r {
        crate::mcl::Register::Plain => Register::Plain,
        crate::mcl::Register::Warm => Register::Warm,
        crate::mcl::Register::Curt => Register::Curt,
        crate::mcl::Register::Polite => Register::Polite,
    }
}
