//! A self-repair inside one line: "I want two loaves, sorry, three." The speaker takes back one part of the clause just said and
//! gives what replaces it. The reading is the clause as it stands, with the one slot mended, before any effect can follow from it.
//!
//! The construction is a comma, a word of taking back ([`MARKERS`], language data), and a short fragment that ends the line. The
//! fragment is read for what it is (a number, a number of a thing, a thing, a name) and goes to the slot of the same class in the
//! clause before it, which is read by itself, as typed, so every span in the result is a byte span of the whole line. Nothing is
//! tried by words of the fragment: a fragment that reads as none of these is no repair and the line is read as it was.
//!
//! When the repair is meant but the slot is not unique (two numbers in the clause, two things of one class, a joined clause, a
//! reading whole by its words) nothing is mended: the disputed slots are emptied and named as missing, the repair is the one span
//! of the line that is not supported, and the clause stays understood without them, so the listener asks which was meant and no
//! effect follows from a slot nobody chose. A fragment with no slot of its kind to mend is left to the ordinary reader.

use super::super::{lexicon, read, token::{self, Tok, TK}, Analysis, Arg, Concept, Content, Det, LanguageContext, Reading, Role};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Ent, Message, Node};

/// Words that take back what was just said, in front of the replacement; the longest first. A construction of the language, read
/// only after a comma.
const MARKERS: [&[&str]; 9] = [
    &["or", "rather"],
    &["i", "mean"],
    &["no", "wait"],
    &["make", "that"],
    &["scratch", "that"],
    &["sorry"],
    &["rather"],
    &["wait"],
    &["no"],
];

/// The most words a replacement has: "three loaves", "the red flour".
const MAX_FRAGMENT: usize = 3;

/// The repair found in a line: where the clause before it ends, the whole repair span, and the tokens of the replacement.
struct Found<'a> {
    head_end: usize,
    span: (usize, usize),
    fragment: &'a [Tok],
}

/// What the replacement is, typed.
enum Fix {
    /// A number alone: the amount said before.
    Qty(u32),
    /// A number of a thing: the amount, when the clause names that thing.
    Counted(u32, Concept),
    /// A thing or a name: the slot of its class.
    Arg(Arg),
}

/// What mending one reading came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mend {
    Done,
    /// The reading has no slot of that kind: nothing to mend in it.
    Unfit,
    /// The reading has more than one place the replacement could go, or cannot be mended slot by slot.
    Blocked,
}

fn number(t: &Tok) -> Option<u32> {
    match t.k {
        TK::Num(n) => Some(n),
        TK::Word => lexicon::number_word(&t.t),
        _ => None,
    }
}

fn starts(rest: &[Tok], marker: &[&str]) -> bool {
    rest.len() >= marker.len() && rest.iter().zip(marker).all(|(t, w)| t.k == TK::Word && t.t == *w)
}

/// The last comma that opens a marker and a short replacement ending the line.
fn find(toks: &[Tok]) -> Option<Found<'_>> {
    for at in (1..toks.len()).rev() {
        if toks[at].k != TK::Punct(',') {
            continue;
        }
        let rest = &toks[at + 1..];
        let Some(marker) = MARKERS.iter().find(|m| starts(rest, m)) else { continue };
        let mut tail = &rest[marker.len()..];
        let comma = tail.first().is_some_and(|t| t.k == TK::Punct(','));
        if comma {
            tail = &tail[1..];
        }
        // "flour, no bread" is a refusal of bread, not a mending of flour: a bare "no" takes back only before a pause
        if !comma && marker.len() == 1 && marker[0] == "no" {
            continue;
        }
        while tail.last().is_some_and(|t| matches!(t.k, TK::Punct('.' | '!' | '?'))) {
            tail = &tail[..tail.len() - 1];
        }
        if tail.is_empty() || tail.len() > MAX_FRAGMENT || !tail.iter().all(|t| matches!(t.k, TK::Word | TK::Num(_))) {
            continue;
        }
        let last = tail.last()?;
        return Some(Found { head_end: toks[at].s, span: (toks[at].s, last.e), fragment: tail });
    }
    None
}

/// The class a slot's content has, so that a name mends a person and a thing mends a thing.
fn class_of(a: &Arg) -> Option<Class> {
    match a {
        Arg::Name(_) => Some(Class::Person),
        Arg::Thing { concept, .. } => legend::get(concept.mcl()).map(|e| if e.class == Class::Trade { Class::Person } else { e.class }),
        _ => None,
    }
}

/// The replacement read for what it is, or none when it is none of the kinds that mend a slot.
fn fix_of(fragment: &[Tok], cx: &LanguageContext) -> Option<Fix> {
    match fragment {
        [one] if number(one).is_some() => number(one).map(Fix::Qty),
        [n, noun] if number(n).is_some() && number(noun).is_none() => {
            let concept = read::noun_concept(&noun.t)?;
            Some(Fix::Counted(number(n)?, concept))
        }
        _ => {
            // a word the lexicon knows is a thing even when it is capitalised; the rest of the capitals are names
            let words: Vec<String> = fragment.iter().map(|t| if t.cap && read::noun_concept(&t.t).is_some() { t.t.clone() } else { t.orig.clone() }).collect();
            let arg = read::arg_of_text(&words, cx)?;
            class_of(&arg)?;
            Some(Fix::Arg(arg))
        }
    }
}

/// The message a reading carries beside its flat clause, mended as the clause is: an amount that was said (as a count of a thing or
/// as coins) is the new one. None when the message holds no one place for it, so that the clause is disputed and not mended. A
/// replaced thing or name leaves no message (the adapter builds it again from the mended clause).
fn mend_message(m: &Message, fix: &Fix, said: &[u32]) -> Option<Option<Message>> {
    let mut out = m.clone();
    let hits = match (fix, said) {
        (Fix::Qty(n), [one]) => {
            let mut hits = 0;
            for node in &mut out.nodes {
                match node {
                    Node::En(Ent::Desc { count, .. }) if count.map(u32::from) == Some(*one) => {
                        *count = Some(*n as _);
                        hits += 1;
                    }
                    Node::Nu { n: said_n, .. } if said_n == one => {
                        *said_n = *n;
                        hits += 1;
                    }
                    _ => {}
                }
            }
            hits
        }
        (Fix::Counted(n, noun), [one]) => {
            let concept = super::super::adapt::to_legend(*noun)?;
            let mut hits = 0;
            for node in &mut out.nodes {
                if let Node::En(Ent::Desc { concept: of, count, .. }) = node {
                    if *of == concept && count.map(u32::from) == Some(*one) {
                        *count = Some(*n as _);
                        hits += 1;
                    }
                }
            }
            hits
        }
        // no thing is in the message of a bare number: it is built again from the mended clause
        (Fix::Counted(..), _) if !m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { .. }))) => return Some(None),
        (Fix::Arg(_), _) => return Some(None),
        _ => 0,
    };
    (hits == 1).then_some(Some(out))
}

/// Mends one clause in place when its one fitting slot is clear. `said` are the numbers the clause before the repair has. The
/// message the reading carries beside the clause is mended with it, or the clause is left as it was and is blocked.
fn mend(c: &mut Content, fix: &Fix, said: &[u32]) -> Mend {
    if c.link.is_some() {
        return Mend::Blocked;
    }
    let mut next = c.clone();
    let done = mend_slots(&mut next, fix, said);
    if done != Mend::Done {
        return done;
    }
    if let Some(frame) = next.frame.as_mut() {
        if let Some(held) = frame.message.take() {
            match mend_message(&held, fix, said) {
                Some(mended) => frame.message = mended.map(Box::new),
                None => return Mend::Blocked,
            }
        }
    }
    *c = next;
    Mend::Done
}

/// Mends the flat slots of a clause.
fn mend_slots(c: &mut Content, fix: &Fix, said: &[u32]) -> Mend {
    match fix {
        Fix::Qty(n) => match said {
            [] => Mend::Unfit,
            [one] if c.qty == Some(*one) => {
                c.qty = Some(*n);
                Mend::Done
            }
            [one] if c.coins == Some(*one) => {
                c.coins = Some(*n);
                Mend::Done
            }
            _ if c.qty.is_none() && c.coins.is_none() => Mend::Unfit,
            _ => Mend::Blocked,
        },
        Fix::Counted(n, noun) => {
            // A clause that is only a number ("Two, sorry, three loaves.") names no thing yet: the replacement names it.
            if matches!(said, [one] if c.qty == Some(*one)) && [&c.thing, &c.patient].into_iter().all(|a| matches!(a, Arg::None | Arg::Unknown)) {
                c.qty = Some(*n);
                c.thing = Arg::Thing { concept: *noun, det: Det::Bare, referent: None };
                return Mend::Done;
            }
            let named = [&c.thing, &c.patient].into_iter().any(|a| matches!(a, Arg::Thing { concept, .. } if concept == noun));
            match said {
                _ if c.qty.is_none() => Mend::Unfit,
                [one] if named && c.qty == Some(*one) => {
                    c.qty = Some(*n);
                    Mend::Done
                }
                _ => Mend::Blocked,
            }
        }
        Fix::Arg(new) => {
            let want = class_of(new);
            let slots = [&mut c.thing, &mut c.patient, &mut c.agent, &mut c.place, &mut c.owner];
            let hits: Vec<usize> = (0..slots.len()).filter(|&i| class_of(&*slots[i]) == want).collect();
            match hits.as_slice() {
                // A clause that names things of other kinds and none of this one has no place for the replacement: "two loaves,
                // sorry, Mira" is no taking back of the loaves (nor of an amount), so it is disputed, not read as it stands.
                [] if (0..slots.len()).any(|i| class_of(&*slots[i]).is_some()) => Mend::Blocked,
                [] => Mend::Unfit,
                [i] => {
                    let kept = match (&*slots[*i], new) {
                        (Arg::Thing { det, .. }, Arg::Thing { concept, det: Det::Bare, .. }) => Arg::Thing { concept: *concept, det: *det, referent: None },
                        _ => new.clone(),
                    };
                    *slots[*i] = kept;
                    Mend::Done
                }
                _ => Mend::Blocked,
            }
        }
    }
}

/// A reading whose slot for the replacement is disputed: the slots the replacement could have gone to are emptied, and `lost` gets
/// their roles. A reading that cannot be taken slot by slot (a joined clause, a reading whole by its words) is only made less sure.
fn dispute(r: &mut Reading, fix: &Fix, said: &[u32], lost: &mut Vec<Role>) {
    let Some(c) = r.utt.content.as_mut() else { return };
    if c.link.is_some() {
        r.confidence = r.confidence.min(40);
        return;
    }
    // the message beside the clause says the disputed slot too: it is built again from the clause, which no longer does
    if let Some(frame) = c.frame.as_mut() {
        frame.message = None;
    }
    match fix {
        Fix::Qty(_) | Fix::Counted(..) => {
            if c.qty.is_some_and(|q| said.contains(&q)) {
                c.qty = None;
                lost.push(Role::Qty);
            }
            if c.coins.is_some_and(|q| said.contains(&q)) {
                c.coins = None;
            }
        }
        Fix::Arg(new) => {
            let want = class_of(new);
            for (slot, role) in [(&mut c.thing, Role::Thing), (&mut c.patient, Role::Patient), (&mut c.agent, Role::Agent), (&mut c.place, Role::Place), (&mut c.owner, Role::Owner)] {
                if class_of(&*slot) == want {
                    *slot = Arg::None;
                    lost.push(role);
                }
            }
        }
    }
}

/// Every reading of an analysis, wherever it is kept.
fn each_reading(a: &mut Analysis, mut f: impl FnMut(&mut Reading)) {
    a.readings.iter_mut().for_each(&mut f);
    a.sentences.iter_mut().for_each(&mut f);
    a.alternatives.iter_mut().for_each(&mut f);
    for m in &mut a.seq.messages {
        if let Some(r) = m.reading.as_mut() {
            f(r);
        }
    }
    for choice in &mut a.seq.choices {
        for alternative in &mut choice.alternatives {
            f(&mut alternative.reading);
        }
    }
}

/// The line read with its self-repair applied, or none when the line holds no repair that reads (the ordinary reader takes it).
///
/// The clause before the repair is read as typed; the spans of the result lie in the clause, so they are spans of `text`.
pub(crate) fn repaired_line(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let toks = token::tokenize(text);
    let found = find(&toks)?;
    let fix = fix_of(found.fragment, cx)?;
    let head = text.get(..found.head_end)?.trim_end();
    let mark = text.trim_end().chars().last().filter(|c| matches!(c, '.' | '!' | '?'));
    let clause = format!("{head}{}", mark.map(String::from).unwrap_or_default());
    let mut a = read::analyze(&clause, cx);
    if a.readings.is_empty() || !a.unknown.is_empty() || a.unsupported.is_some() {
        return None;
    }
    let said: Vec<u32> = toks.iter().take_while(|t| t.s < found.head_end).filter_map(number).collect();

    let (mut done, mut blocked) = (0usize, 0usize);
    let mut probe = a.clone();
    each_reading(&mut probe, |r| {
        if let Some(c) = r.utt.content.as_mut() {
            match mend(c, &fix, &said) {
                Mend::Done => done += 1,
                Mend::Blocked => blocked += 1,
                Mend::Unfit => {}
            }
        }
    });
    if done == 0 && blocked == 0 {
        return None;
    }
    // The spans are those of the clause, which is a start of the line: none passes the comma.
    for m in &mut a.seq.messages {
        m.span.1 = m.span.1.min(found.head_end);
    }
    if blocked > 0 {
        a.unsupported = Some(found.span);
        if let Some(m) = a.seq.messages.last_mut() {
            m.unsupported = true;
        }
        let mut lost = Vec::new();
        each_reading(&mut a, |r| dispute(r, &fix, &said, &mut lost));
        for role in lost {
            if !a.missing.contains(&role) {
                a.missing.push(role);
            }
        }
        return Some(a);
    }
    each_reading(&mut a, |r| {
        if let Some(c) = r.utt.content.as_mut() {
            mend(c, &fix, &said);
        }
    });
    Some(a)
}

#[cfg(test)]
mod tests {
    use super::super::super::{Engine, LanguageEngine};
    use super::*;

    fn read_with(text: &str) -> Analysis {
        Engine.analyze(text, &LanguageContext::everything())
    }

    fn first(a: &Analysis) -> &Reading {
        a.readings.first().expect("a reading")
    }

    #[test]
    fn a_number_after_a_taking_back_replaces_the_amount_and_nothing_else() {
        let by_hand = read_with("I want three loaves.");
        let said = read_with("I want two loaves.");
        let (want, two) = (first(&by_hand), first(&said));
        assert_eq!(want.utt.content.as_ref().and_then(|c| c.qty), Some(3), "the line written whole has three");
        assert_eq!(two.utt.content.as_ref().and_then(|c| c.qty), Some(2), "and the clause alone has two");
        for line in ["I want two loaves, sorry, three.", "I want two loaves, no, three.", "I want two loaves, I mean three.", "I want two loaves, make that three."] {
            let repaired = read_with(line);
            assert_eq!(first(&repaired).utt, want.utt, "{line}");
            assert!(repaired.unsupported.is_none() && repaired.unknown.is_empty(), "{line}");
        }
    }

    #[test]
    fn the_spans_of_a_repaired_line_stay_in_the_clause_before_the_comma() {
        let line = "I want two loaves, sorry, three.";
        let a = read_with(line);
        let comma = line.find(',').unwrap();
        assert!(!a.seq.messages.is_empty(), "the clause is a message");
        assert!(a.seq.messages.iter().all(|m| m.span.1 <= comma && line.get(m.span.0..m.span.1).is_some()), "{:?}", a.seq.messages);
    }

    #[test]
    fn a_thing_after_a_taking_back_replaces_the_thing() {
        let by_hand = read_with("Do you have flour?");
        let repaired = read_with("Do you have bread, sorry, flour?");
        assert_eq!(first(&repaired).utt, first(&by_hand).utt);
        let c = first(&repaired).utt.content.as_ref().unwrap();
        assert!(matches!(c.thing, Arg::Thing { concept: Concept::Flour, .. }), "{c:?}");
    }

    #[test]
    fn two_numbers_in_the_clause_leave_the_correction_disputed_and_unmended() {
        let line = "I want two loaves for three coins, sorry, four.";
        let a = read_with(line);
        let (from, to) = a.unsupported.expect("the repair is the unsupported part");
        assert_eq!(&line[from..to], ", sorry, four");
        let c = first(&a).utt.content.as_ref().expect("the clause is still read");
        assert_eq!((c.qty, c.coins), (None, None), "no amount is chosen for the speaker");
        assert!(a.missing.contains(&Role::Qty), "{:?}", a.missing);
        assert!(a.seq.messages.last().is_some_and(|m| !m.clear()), "the clause no longer counts as read whole");
    }

    #[test]
    fn a_name_after_a_taking_back_in_a_clause_of_things_is_disputed_and_the_clause_is_kept() {
        let line = "I want two loaves, sorry, Mira.";
        let a = read_with(line);
        let (from, to) = a.unsupported.expect("the correction is the unsupported part");
        assert_eq!(&line[from..to], ", sorry, Mira");
        let c = first(&a).utt.content.as_ref().expect("the clause is still read");
        assert_eq!(c.qty, Some(2), "the amount of the clause is untouched: no target was chosen");
        assert!(matches!(c.thing, Arg::Thing { .. }), "the loaves are still the thing: {c:?}");
        assert!(a.seq.messages.last().is_some_and(|m| !m.clear()), "the clause no longer counts as read whole");
        assert!(a.seq.messages.iter().all(|m| m.span.1 <= line.find(',').unwrap()), "{:?}", a.seq.messages);
    }

    #[test]
    fn a_fragment_that_mends_no_slot_is_no_repair() {
        let cx = LanguageContext::everything();
        for line in ["I want two loaves, no thanks.", "I want bread, sorry, three.", "Hello, sorry, I am late.", "I want two loaves, sorry."] {
            assert!(repaired_line(line, &cx).is_none(), "{line}");
        }
    }
}
