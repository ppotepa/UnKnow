//! Words out (packet 4L6, docs/lingua.md section 8.1): a clause plan to finished English text. The
//! words of each clause come from [`super::order::clause_words`]; this module adds the capital
//! letters, the end mark, the commas that joined clauses need, and the contractions that speech
//! allows.
//!
//! Capitals. The first letter of the text is capital, and the pronoun "I" always is. A name is
//! kept as the plan gives it: the composer never lowercases a word.
//!
//! End marks. A statement and a command end in ".", a yes-no or wh question in "?". An exclamation
//! would end in "!", but its order is not written yet (packet 4L7), so it is refused by the order.
//!
//! Commas and joins. The text of a clause is its own words, then each joined clause in the order
//! the plan lists them, each with its joining word. Rule of commas, chosen here:
//! * "and" and "or" take no comma, except when the joined clause has its own subject and the words
//!   before it are more than four: "I went home, and she stayed." Two short clauses take none:
//!   "She bakes and he sells."
//! * "but" and "so" always take a comma before them.
//! * A joined clause with no subject of its own after "and", "or" or "but" shares the subject of the
//!   clause before it, and its verb agrees with that subject: "Mira baked bread and did not sell it."
//!   Its negation and its place in the order are its own.
//! * A subordinator ("because", "when", "if") takes no comma after the main clause: "I stayed
//!   because it rained." A subordinate clause put first is not written yet; then it would take a
//!   comma after it.
//!
//! Contractions. Only when the style asks for them, and never where a contraction would reach the
//! end of a clause: "Yes, I am." stays whole. The rules are those of [`contract`].
//!
//! Negation. A manner that shortens a line never drops the negation of the verb: a short line that
//! lost its "not" is refused, and a cut-off line is cut after the "not", never before it.

use super::entry::ENTRIES;
use super::manner::{cut_at, short_words, speech, Speech, WHOLE};
use super::morph::{verb_form, Cat, VForm};
use super::order::{clause_words, shared_subject_words, subject_agreement};
use super::plan::{Clause, ClauseType, Function, Join, Number, Person};
use crate::mcl::Manner;

pub use crate::voice::{Style};

/// How a speaker writes a word list: people contract, whatever the register of the moment (a stranger is spoken to
/// politely and still hears "I don't"); only a formal voice (`Idiom::formal`) says every word whole.
pub(crate) fn style_of(idiom: &crate::voice::Idiom) -> Style {
    Style { contract: !idiom.formal }
}

/// A clause plan as finished text: "Does she know the smith?", "I don't know.", "Give me the bread.",
/// "I went to the mill, but it was shut.". The plan is checked first; its words, then its joined
/// clauses, are composed as described in the module's notes.
pub fn compose(c: &Clause, style: Style) -> Result<String, &'static str> {
    compose_in(c, style, WHOLE)
}

/// A clause plan as finished text in a manner (packet 4L10, [`super::manner`]). Whole gives exactly
/// [`compose`]. Short drops what a hurried speaker drops. Broken restarts the clause on its first word
/// ("I - I need bread.", "The - the bread is ready."). Cut off stops the line after its verb and at
/// least one content word ("I need...", "The bread is..."). Only the head clause is clipped: its joined
/// clauses are composed whole, and a cut-off line with joined clauses is refused, since the cut would
/// leave them dangling.
pub fn compose_in(c: &Clause, style: Style, manner: Manner) -> Result<String, &'static str> {
    c.check()?;
    let mark = end_mark(c);
    let (head, count, end) = match speech(manner) {
        Speech::Whole => {
            let own = own_words(c, style, None)?;
            (own.join(" "), own.len(), mark)
        }
        Speech::Short => {
            let own = speak(&short_words(c, head_words(c)?), style);
            if c.verb.negative && !own.iter().any(|w| is_negation(w)) {
                return Err("a short line must keep the negation of its verb");
            }
            (own.join(" "), own.len(), mark)
        }
        Speech::Broken => {
            let own = own_words(c, style, None)?;
            // The restart repeats the clause's first word uncontracted: "I - I'm hungry.".
            let words = head_words(c)?;
            let first = words.first().ok_or("an empty clause cannot restart")?;
            let first = speak(std::slice::from_ref(first), Style { contract: false });
            (format!("{} - {}", first[0], own.join(" ")), own.len() + 2, mark)
        }
        Speech::Cut => {
            if !c.joined.is_empty() {
                return Err("a line cut off after its verb, with joined clauses, is not written yet");
            }
            let words = head_words(c)?;
            let mut at = cut_at(c, &words)?;
            // "I do not..." keeps the "not": a cut that stops before it would say the opposite.
            if c.verb.negative {
                if let Some(not) = words.iter().position(|w| is_negation(w)) {
                    at = at.max(not);
                }
            }
            let kept = speak(&words[..=at], style);
            (format!("{}...", kept.join(" ")), at + 1, "")
        }
    };
    let tail = joined_tail(c, count, style, None)?;
    Ok(capitalise(&format!("{head}{tail}{end}")))
}

/// The words as speech writes them: contracted where the style asks, and "I" a capital. The one place
/// where a word list becomes spoken words; every form of a line goes through it.
fn speak(words: &[String], style: Style) -> Vec<String> {
    let mut words = if style.contract { contract(words) } else { words.to_vec() };
    // uncontracted, "can't" is the one word "cannot"
    let mut i = 0;
    while i + 1 < words.len() {
        if words[i].eq_ignore_ascii_case("can") && words[i + 1] == "not" {
            words[i] = format!("{}not", words[i]);
            words.remove(i + 1);
        }
        i += 1;
    }
    words.into_iter().map(capital_i).collect()
}

/// The end mark of a clause: "." for a statement or a command, "?" for a question, "!" for an exclamation.
fn end_mark(c: &Clause) -> &'static str {
    match c.kind {
        ClauseType::Statement | ClauseType::Command => ".",
        ClauseType::YesNo | ClauseType::Wh(_) => "?",
        ClauseType::Exclamation => "!",
    }
}

/// The words of a clause without its joined clauses, as the plan orders them.
fn head_words(c: &Clause) -> Result<Vec<String>, &'static str> {
    head_words_sharing(c, None)
}

/// As [`head_words`]; a statement with no subject of its own takes the agreement of `shared`.
fn head_words_sharing(c: &Clause, shared: Option<&(Person, Number)>) -> Result<Vec<String>, &'static str> {
    let mut head = c.clone();
    head.joined.clear();
    match shared {
        Some((person, number)) if !has_subject(c) => shared_subject_words(&head, person, number),
        _ => clause_words(&head),
    }
}

/// Whether a word of the verb group is the negation: "not", "cannot" or a word in "n't".
fn is_negation(w: &str) -> bool {
    w == "not" || w == "cannot" || w.ends_with("n't")
}

/// The text of a clause with its joined clauses, without a capital or an end mark. `shared` is the
/// agreement of the subject of the clause before, for a clause with no subject of its own.
fn joined_text(c: &Clause, style: Style, shared: Option<(Person, Number)>) -> Result<String, &'static str> {
    let own = own_words(c, style, shared.as_ref())?;
    Ok(format!("{}{}", own.join(" "), joined_tail(c, own.len(), style, shared)?))
}

/// The agreement of the subject of a statement, which a joined clause with none of its own may share.
fn sharable(c: &Clause) -> Option<(Person, Number)> {
    if c.kind == ClauseType::Statement {
        subject_agreement(c)
    } else {
        None
    }
}

/// The joined clauses of a clause, each with its joining word and its own text, after a head of
/// `own_len` words. `inherited` is the shared subject of the clause this one itself shares.
fn joined_tail(c: &Clause, own_len: usize, style: Style, inherited: Option<(Person, Number)>) -> Result<String, &'static str> {
    let mut text = String::new();
    let mine = sharable(c).or(inherited);
    for (join, next) in &c.joined {
        let (comma, word, shares) = match join {
            Join::And => (has_subject(next) && own_len > 4, "and", true),
            Join::Or => (has_subject(next) && own_len > 4, "or", true),
            Join::But => (true, "but", true),
            Join::So => (true, "so", false),
            Join::Sub(w) => (false, *w, false),
        };
        if comma {
            text.push(',');
        }
        text.push(' ');
        text.push_str(word);
        text.push(' ');
        text.push_str(&joined_text(next, style, if shares { mine.clone() } else { None })?);
    }
    Ok(text)
}

/// The words of one clause, without its joined clauses, with contractions when the style asks.
fn own_words(c: &Clause, style: Style, shared: Option<&(Person, Number)>) -> Result<Vec<String>, &'static str> {
    Ok(speak(&head_words_sharing(c, shared)?, style))
}

/// Whether a clause has a subject of its own.
fn has_subject(c: &Clause) -> bool {
    c.args.iter().any(|(f, _)| *f == Function::Subject)
}

/// "I" is always a capital, alone or at the start of a contraction ("i'm").
pub(super) fn capital_i(w: String) -> String {
    if w == "i" {
        "I".to_string()
    } else if let Some(rest) = w.strip_prefix("i'") {
        format!("I'{rest}")
    } else {
        w
    }
}

/// The first letter of the text, made capital.
pub(super) fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Contracts a word list where English does in speech. The pairs and their rules:
/// * a negation: do not, does not, did not, is not, are not, was not, were not, have not, has not,
///   had not, will not, would not, should not, could not, must not become "don't", "doesn't",
///   "didn't", "isn't", "aren't", "wasn't", "weren't", "haven't", "hasn't", "hadn't", "won't",
///   "wouldn't", "shouldn't", "couldn't", "mustn't"; "cannot" becomes "can't".
/// * a pronoun with an auxiliary: I am gives "I'm"; you, we and they are give "'re"; he, she and it
///   is give "'s"; I, you, we and they have give "'ve" only where a past participle follows, so
///   "I have bread" stays; I, you, he, she, we and they will give "'ll"; any pronoun with would
///   gives "'d", and "had" gives "'d" only before a past participle.
/// * A pronoun with an auxiliary before "not" takes the negation instead: "she isn't here".
/// * Nothing is contracted where the contraction would reach the end of the list ("Yes, I am.",
///   "I do not."), so a question's first word is contracted only with "not": "Isn't it?", "Don't you?".
pub fn contract(words: &[String]) -> Vec<String> {
    let lower: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let n = words.len();
    let mut out: Vec<String> = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        // Two words are contracted only when a word follows them, so the contraction is not the end.
        if i + 2 < n {
            if let Some(c) = not_pair(&lower[i], &lower[i + 1]) {
                out.push(c.to_string());
                i += 2;
                continue;
            }
            // A pronoun before an auxiliary that takes "not" leaves the pair to the negation.
            let negated = not_pair(&lower[i + 1], &lower[i + 2]).is_some();
            if !negated {
                if let Some(suffix) = clitic(&lower[i], &lower[i + 1], lower.get(i + 2).map_or("", String::as_str)) {
                    out.push(format!("{}{suffix}", words[i]));
                    i += 2;
                    continue;
                }
            }
        }
        if i + 1 < n && lower[i] == "cannot" {
            out.push("can't".to_string());
            i += 1;
            continue;
        }
        out.push(words[i].clone());
        i += 1;
    }
    out
}

/// The contracted word of a negated auxiliary, when the pair is one of them.
fn not_pair(aux: &str, next: &str) -> Option<&'static str> {
    if next != "not" {
        return None;
    }
    Some(match aux {
        "do" => "don't",
        "does" => "doesn't",
        "did" => "didn't",
        "is" => "isn't",
        "are" => "aren't",
        "was" => "wasn't",
        "were" => "weren't",
        "have" => "haven't",
        "has" => "hasn't",
        "had" => "hadn't",
        "will" => "won't",
        "would" => "wouldn't",
        "should" => "shouldn't",
        "could" => "couldn't",
        "must" => "mustn't",
        _ => return None,
    })
}

/// The ending a pronoun takes before an auxiliary: "'m", "'re", "'s", "'ve", "'ll" or "'d". `next` is
/// the word after the auxiliary; it decides only for "had" and "have".
fn clitic(pronoun: &str, aux: &str, next: &str) -> Option<&'static str> {
    const PRONOUNS: [&str; 7] = word_list!(COMPOSE_PRONOUNS);
    if !PRONOUNS.contains(&pronoun) {
        return None;
    }
    Some(match (aux, pronoun) {
        ("am", "i") => "'m",
        ("are", "you" | "we" | "they") => "'re",
        ("is", "he" | "she" | "it") => "'s",
        ("have", "i" | "you" | "we" | "they") if is_participle(next) => "'ve",
        ("will", "i" | "you" | "he" | "she" | "we" | "they") => "'ll",
        ("would", _) => "'d",
        ("had", _) if is_participle(next) => "'d",
        _ => return None,
    })
}

/// Whether a word is a past participle of a verb of the lexicon.
fn is_participle(word: &str) -> bool {
    ENTRIES.iter().any(|e| e.cat == Cat::Verb && verb_form(e.lemma, VForm::Participle) == word)
}
