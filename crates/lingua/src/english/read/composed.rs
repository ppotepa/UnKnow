//! A line of more than one part read by the constructions part by part: several sentences, a lead before a comma, two
//! clauses joined by a comma or a joining word, a question inside a wrapper, and a clause with words of talk around it.
//! Every part must be read by a construction, or be a bare courtesy; the line then has the shape the older readers give
//! it (read/parts.rs), and otherwise they read it as before.

use super::*;

type Read = Option<(Analysis, &'static str)>;

/// A part that is a courtesy and nothing more, with its act.
fn bare(piece: &str, cx: &LanguageContext) -> Option<(Analysis, Act)> {
    // a courtesy is a few words ("Thank you very much."): a longer part is not read to find that out
    if piece.split_whitespace().count() > 4 {
        return None;
    }
    // every courtesy has one of these words (complex.ron): no other part is read to find that out
    let words = crate::english::composition::listed("CourtesyWord");
    if !piece.split(|c: char| !c.is_alphabetic()).any(|w| words.iter().any(|c| w.eq_ignore_ascii_case(c))) {
        return None;
    }
    let a = analyze_plain(piece, cx);
    let [r] = a.readings.as_slice() else { return None };
    let act = r.utt.act;
    let courtesy = clean(&a) && r.utt.content.is_none() && matches!(act, Act::Greet | Act::Farewell | Act::Thank | Act::Apologize | Act::Accept | Act::Refuse);
    courtesy.then_some((a, act))
}

/// A part read as it would be read alone by a construction (a shape, the chart, a recipe, parts of its own) or by the
/// memory; a part that only an older reader reads is none. The older readers are not run to find that out
/// (the order is that of [`super::reading::read_older`] up to the constructions).
pub(super) fn row(piece: &str, cx: &LanguageContext) -> Option<Analysis> {
    // a name written another way than it is held, a follow-up and a lead-in are the older readers'
    if with_names_written(piece, cx).is_some() {
        return None;
    }
    let recalls = !super::off::off("recall");
    if recalls && (super::super::recall::analysis_in(piece, cx.here).is_some() || super::super::recall::open_buy_needs_recall(piece)) {
        return remembered(piece, cx);
    }
    let p = if super::super::peel::peel_enabled() { super::super::peel::peel(piece, &names_in_reach(cx)) } else { None };
    let p = p.filter(|p| !p.has(Kind::Often) && !p.has(Kind::Tag));
    if recalls && p.is_some_and(|p| super::super::recall::analysis_in(&p.core, cx.here).is_some() || super::super::recall::open_buy_needs_recall(&p.core)) {
        return remembered(piece, cx);
    }
    if super::super::reference::resolve(piece, cx).is_some() || super::super::intents::lead_rest(piece).is_some() {
        return None;
    }
    let a = super::lines::shape(piece, cx).or_else(|| super::first::constructions(piece, cx).map(|(a, _)| a))?;
    clean(&a).then_some(a)
}

/// The part the memory's reader takes: read in the whole order, which that reader opens.
fn remembered(piece: &str, cx: &LanguageContext) -> Option<Analysis> {
    let (a, name) = super::reading::read_older(piece, cx);
    (matches!(name, "shape" | "graph" | "dialogue" | "parts" | "recall") && clean(&a)).then_some(a)
}

/// The reading of a part of a line: a construction's, or that of a bare courtesy.
fn part(piece: &str, cx: &LanguageContext) -> Option<Analysis> {
    if !piece.chars().any(char::is_alphanumeric) {
        return None;
    }
    row(piece, cx).or_else(|| bare(piece, cx).map(|(a, _)| a))
}

/// Three words or more, a contraction counting for two: what a clause has at least.
fn long(piece: &str) -> bool {
    piece.split_whitespace().count() + usize::from(piece.contains('\'')) >= 3
}

/// A clause of its own on one side of a join: three words or more (a contraction counts for two), read by a construction
/// as more than a thing that is there.
fn clause(piece: &str, cx: &LanguageContext) -> Option<Analysis> {
    if !long(piece) {
        return None;
    }
    row(piece, cx)
        .filter(|a| a.readings.iter().all(|r| r.utt.content.as_ref().is_some_and(|c| c.pred != Concept::Exist)))
}

/// Whether the older reader reads the whole line as one turn with something said in it.
fn one_message(text: &str, cx: &LanguageContext) -> bool {
    let a = analyze_plain(text, cx);
    clean(&a) && a.readings.len() == 1 && a.readings[0].utt.content.is_some()
}

/// Whether the older reader says the whole line in one message that joins its clauses.
fn joined_before(text: &str, cx: &LanguageContext) -> bool {
    let a = analyze_plain(text, cx);
    clean(&a) && a.readings.first().is_some_and(|r| crate::english::adapt::reading_to_mcl(r).0.spell().contains(" Op "))
}

/// A line of several sentences, each read by itself.
pub(super) fn sentences(text: &str, cx: &LanguageContext) -> Read {
    let pieces = super::super::sequence::sentences(text);
    // a sentence that reads as two turns of its own ("Hi, I'm Kael.") is the older reader's: it is one sentence there
    if pieces.len() < 2 || !pieces.iter().all(|&(from, to)| text.get(from..to).and_then(|p| part(p, cx)).is_some_and(|a| a.readings.len() == 1)) {
        return None;
    }
    super::parts::by_sentences(text, cx).map(|a| (a, "parts"))
}

/// A line of one sentence in parts: a wrapped question, two parts, or a clause among words of talk.
pub(super) fn parts(text: &str, cx: &LanguageContext) -> Read {
    wrapped(text, cx).or_else(|| cut(text, cx)).or_else(|| talk(text, cx))
}

/// "Do you know where the well is?": the question inside the wrapper is read as the question asked directly.
fn wrapped(text: &str, cx: &LanguageContext) -> Read {
    // every asker of the grammar has one of these words: other lines are not parsed for a wrapper
    let asks = crate::english::composition::listed("Asks");
    if !text.split(|c: char| !c.is_alphabetic()).any(|w| asks.iter().any(|a| w.eq_ignore_ascii_case(a))) {
        return None;
    }
    // "I wonder whether it will rain." is a statement about the speaker; "I wonder what your name is." asks for the name
    let low = text.trim_start().to_ascii_lowercase();
    if ["i wonder whether ", "i wonder if "].iter().any(|open| low.starts_with(open)) {
        return None;
    }
    let asked = crate::english::composition::direct_questions(text)?;
    let mut read = asked.iter().map(|q| row(q, cx)).collect::<Option<Vec<_>>>()?;
    let mut a = match read.len() {
        1 => read.pop()?,
        _ => super::parts::by_sentences(&asked.join(" "), cx)?,
    };
    super::lines::stand_for(text, &mut a);
    Some((a, "parts"))
}

/// A line cut in two: after a lead that is a courtesy or a name, before thanks, or between two clauses.
fn cut(text: &str, cx: &LanguageContext) -> Read {
    // a tag makes one question of the statement before it ("..., am I right?"): the older reader says so
    if super::super::peel::peel(text, &names_in_reach(cx)).is_some_and(|p| p.has(Kind::Tag)) {
        return None;
    }
    let commas = text.match_indices(',').map(|(i, _)| (i, i + 1, false));
    let joins = text.match_indices(" and ").map(|(i, w)| (i, i + w.len(), true));
    for (end, from, joined) in commas.chain(joins) {
        let head = text[..end].trim_end_matches(',');
        let tail = &text[from..];
        let tail = tail.strip_prefix(" and ").unwrap_or(tail);
        let from = text.len() - tail.len();
        // "Hi, I'm Kael." is one sentence to the older reader: the greeting is no sentence of its own there
        if !joined && matches!(bare(head, cx), Some((_, Act::Greet))) && one_message(text, cx) {
            continue;
        }
        let called = !joined && names_in_reach(cx).iter().any(|name| name.eq_ignore_ascii_case(head.trim()));
        let courtesy = bare(head, cx);
        if !joined {
            if let Some(read) = one_act(text, head, tail, courtesy.as_ref(), cx) {
                return Some(read);
            }
        }
        let both = match courtesy {
            // "Yes, ..." and "No, ..." answer what was asked and stay with what follows them; two courtesies are one too.
            Some((lead, act)) => (!joined && !matches!(act, Act::Accept | Act::Refuse) && bare(tail, cx).is_none())
                .then(|| part(tail, cx))
                .flatten()
                .map(|rest| (lead, rest)),
            None if called => part(tail, cx).map(|rest| (Analysis::default(), rest)),
            // neither a clause nor thanks can stand after it: the head is not read for nothing ("bread and a lamp")
            None if !long(tail) && (joined || bare(tail, cx).is_none()) => None,
            None => clause(head, cx).and_then(|lead| {
                let thanks = (!joined).then(|| bare(tail, cx)).flatten().filter(|(_, act)| *act == Act::Thank);
                match thanks {
                    Some((rest, _)) => Some((lead, rest)),
                    // two clauses the older reader already joins into one message keep that message
                    None => clause(tail, cx).filter(|_| !joined_before(text, cx)).map(|rest| (lead, rest)),
                }
            }),
        };
        if let Some((lead, rest)) = both {
            let mut a = super::parts::assemble(text, from, Analysis::default(), lead, rest);
            // the span of a fact joined by "and" ends at its words, not at the mark of the line
            if let Some(m) = a.seq.messages.last_mut().filter(|_| joined) {
                m.span.1 = text[..m.span.1].trim_end_matches(['.', '!', '?']).len();
            }
            return Some((a, "parts"));
        }
    }
    None
}

/// A line that takes back what its first words said, read as what holds: "Two, sorry, three loaves." is the second
/// count, "Deal, but for four coins." the sum proposed.
pub(super) fn amended(text: &str, cx: &LanguageContext) -> Read {
    let (head, tail) = text.split_once(", ")?;
    let counts = crate::english::composition::listed("CountWord");
    let count = |w: &str| w.parse::<u32>().is_ok() || counts.iter().any(|c| w.eq_ignore_ascii_case(c));
    let line = if let Some(rest) = tail.strip_prefix("sorry, ").filter(|r| count(head) && r.split_whitespace().next().is_some_and(&count)) {
        // a count and its thing alone are an order for them
        format!("{}, please.", rest.trim_end_matches(['.', '!']))
    } else {
        let sum = tail.strip_prefix("but for ").filter(|_| matches!(bare(head, cx), Some((_, Act::Accept))))?;
        format!("How about {sum}")
    };
    let (mut a, _) = super::reading::read_older(&line, cx);
    if !clean(&a) || (line.starts_with("How about") && !a.readings.first().is_some_and(|r| r.utt.act == Act::Propose)) {
        return None;
    }
    super::lines::stand_for(text, &mut a);
    Some((a, "parts"))
}

/// A comma after a word that adds no message of its own, so the line says one thing: two courtesies ("No, thanks.",
/// "Thanks, goodbye."), a name called before a clause ("Wina, how much is the bread?"), or "yes" or "no" before the
/// statement that answers ("No, they eat bread.").
fn one_act(text: &str, head: &str, tail: &str, courtesy: Option<&(Analysis, Act)>, cx: &LanguageContext) -> Read {
    let whole = |mut a: Analysis| {
        super::lines::stand_for(text, &mut a);
        Some((a, "parts"))
    };
    let Some((lead, act)) = courtesy else {
        // a single word with a capital before a clause the older reader takes for the same message: a name called
        let name = head.trim();
        let called = !name.contains(' ') && name.starts_with(char::is_uppercase) && long(tail);
        return called.then(|| row(tail, cx)).flatten().filter(|a| same_as_older(text, a, cx)).and_then(whole);
    };
    if let Some((rest, after)) = bare(tail, cx) {
        if *act == Act::Thank {
            return whole(rest);
        }
        let added = after == Act::Thank || after == *act;
        return added.then(|| lead.clone()).and_then(whole);
    }
    if tail.trim_end_matches(['.', '!']).eq_ignore_ascii_case("please") {
        return whole(lead.clone());
    }
    if !matches!(act, Act::Accept | Act::Refuse) || !long(tail) {
        return None;
    }
    // the statement alone, where the older reader says the same of the whole line
    let a = row(tail, cx).filter(|a| a.readings.first().is_some_and(|r| matches!(r.utt.act, Act::Assert | Act::Refuse)))?;
    same_as_older(text, &a, cx).then_some(a).and_then(whole)
}

/// Whether the older reader reads the whole line as this message: the same act, over the same kind of event.
fn same_as_older(text: &str, a: &Analysis, cx: &LanguageContext) -> bool {
    let older = analyze_plain(text, cx);
    let said = |r: &Reading| (r.utt.act, r.utt.content.as_ref().map(|c| c.pred));
    clean(&older) && older.readings.first().map(said) == a.readings.first().map(said)
}

/// "Actually, what do you do?", "Where do you live, please?": the clause without its words of talk (peel.rs), when none of
/// them is a tag or a "often"; what was taken off stays in the marks, as the older reader of such lines keeps it.
fn talk(text: &str, cx: &LanguageContext) -> Read {
    if !super::super::peel::peel_enabled() {
        return None;
    }
    let p = super::super::peel::peel(text, &names_in_reach(cx))?;
    if p.has(Kind::Often) || p.has(Kind::Tag) || p.core == text {
        return None;
    }
    let mut a = row(&p.core, cx)?;
    // a line that is one set phrase as a whole keeps it ("Say that again, please." asks to hear it again)
    let older = analyze_plain(text, cx);
    if clean(&older) && older.readings.iter().any(|r| r.utt.content.is_none() && a.readings.first().is_some_and(|x| x.utt.act != r.utt.act)) {
        return None;
    }
    super::lines::stand_for(text, &mut a);
    super::reading::apply(&p, &mut a);
    Some((a, "parts"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_of_a_line_are_read_by_the_constructions_and_an_answer_stays_whole() {
        let cx = LanguageContext::everything();
        super::super::first::set_graph_first(true);
        let joined = super::super::first::constructions("How old are you and where do you work?", &cx);
        let wrapped = super::super::first::constructions("Can you tell me how old you are?", &cx);
        let answer = super::super::first::constructions("No, thank you.", &cx);
        super::super::first::set_graph_first(false);
        assert_eq!(joined.map(|(a, name)| (a.sentences.len(), name)), Some((2, "parts")));
        assert_eq!(wrapped.map(|(_, name)| name), Some("parts"));
        assert_eq!(answer.map(|(a, _)| (a.sentences.len(), a.readings[0].utt.act)), Some((1, Act::Refuse)), "an answer with its courtesy is one act");
    }
}
