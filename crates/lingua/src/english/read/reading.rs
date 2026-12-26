//! The reading of one line into a plan.

use super::off::off;
use super::*;

/// A chart can take a stance adverb without giving its focus a role. Keep
/// the same loss the peeled reading would have recorded, once per span.
fn keep_focus(peeled: Option<&Peeled>, a: &mut Analysis) {
    use crate::english::graph::classes::{classify, marked};
    let Some(p) = peeled else { return };
    if off("peel") { return; }
    let mut lost = false;
    for m in &p.marks {
        if m.sort != super::peel::Sort::Focus || !matches!(m.kind, Kind::Middle | Kind::Tail) { continue; }
        if !classify(&m.text).first().is_some_and(|w| marked(w, "ADV", "stance")) { continue; }
        if !a.marks.iter().any(|old| old.span == m.span && old.sort == m.sort) {
            a.marks.push(m.clone());
        }
        lost = true;
    }
    if lost {
        a.marks.sort_by_key(|m| m.span);
        hold_back(a);
    }
}

/// The older readers of a line in their order, and which of them read it ([`super::first::read_line`] puts the chart before them
/// when the graph is first).
pub(super) fn read_older(text: &str, cx: &LanguageContext) -> (Analysis, &'static str) {
    // A name the listener knows (the speaker's or the addressee's) is the name however it is typed: "hello wina".
    // The line is read with the name written as it is held; the length of every word stays, so the places stay.
    if let Some(fixed) = with_names_written(text, cx) {
        return (analyze(&fixed, cx), "names");
    }
    if let Some(read) = (!off("topic")).then(|| after_topic(text, cx)).flatten() {
        return (read, "topic");
    }
    // The line without its words of talk (peel.rs, docs/lingua.md 22.18), with the switch on.
    let peeled = if super::peel::peel_enabled() { super::peel::peel(text, &names_in_reach(cx)) } else { None };
    // A follow-up that points back (packet 5L5) is read against the records first, then the rest.
    if let Some(a) = (!off("reference")).then(|| super::reference::resolve(text, cx)).flatten() {
        return (a, "reference");
    }
    // A lead-in that repeats what was said ("As I said, ...") is dropped; the rest is read, and its places moved back.
    if let Some(rest) = (!off("lead")).then(|| super::intents::lead_rest(text)).flatten() {
        let mut a = analyze(&rest, cx);
        moved(&mut a, text.len() - rest.len());
        return (a, "lead");
    }
    // A narrow shape of the package (`first yes`) reads a line it covers whole before the older readers do.
    // a line that opens with a slip read as a name is left to the respelling ("Wher is the forge?")
    let fits = |a: &Analysis| super::yields::within(a, cx) && !super::respell::opens_with_slip(text, a, cx);
    if let Some(mut a) = shape(text, cx).filter(&fits) {
        keep_focus(peeled.as_ref(), &mut a);
        return (a, "shape");
    }
    if let Some((mut a, name)) = super::first::constructions(text, cx).filter(|(a, _)| fits(a)) {
        if name == "graph" { keep_focus(peeled.as_ref(), &mut a); }
        return (a, name);
    }
    let direct = if off("plain") { super::off::unread(analyze_plain(text, cx), text) } else { analyze_plain(text, cx) };
    // where it says nothing of a thing the line names, it is a part of the line, and a construction that reads the whole goes before it
    let direct = super::first::told_whole(text, direct);
    // The same with its casual spellings written out ("wat do u do"): the shape has the words in full, once. A line that reads
    // whole as typed keeps its reading here ("Wher is the forge?": the slip is found and noted below).
    if !clean(&direct) {
        let read = super::intents::respelled(text).and_then(|line| shape(&line, cx).map(|a| (a, "shape")).or_else(|| super::first::constructions(&line, cx)));
        if let Some((mut a, name)) = read.filter(|(a, _)| fits(a)) {
            stand_for(text, &mut a);
            return (a, name);
        }
    }
    // The core of the line: a line of several sentences is peeled one by one.
    let each = if peeled.is_none() && super::peel::peel_enabled() { super::peel::peel_each(text, &names_in_reach(cx)) } else { None };
    if let Some(a) = peeled.as_ref().or(each.as_ref()).filter(|_| !off("peel")).and_then(|p| read_core(text, p, &direct, cx)) {
        return (a, "peel");
    }
    // A word nobody knows, one slip of the hand from a known form, is read as that form (decision 374).
    if let Some(a) = super::respell::slip(text, &direct, cx) {
        return (a, "slip");
    }
    // The rules this person has learnt come after the file's own: the line is read as the canonical line of the first that fits.
    // A word the reader knows only by its class is not read for what the rule says it means: the rule is the nearer reading.
    if !cx.learned.is_empty() && (!clean(&direct) || !direct.class_only.is_empty()) {
        if let Some(line) = super::intents::match_extra(text, &cx.learned) {
            if let Some(a) = analyze_canonical(text, &line, cx) {
                return (a, "learned");
            }
        }
    }
    // The chart reader (docs/lingua.md 20.7) is the last reader: a line none of the others reads whole.
    // The speaker's own kill or age with a role it could not fill ("I killed boar", "I am 42 years old.", unknown_role.rs): the
    // chart with the sentence end supplied reads it first; when it does not, the direct reading stands and the readers below run.
    let unknown_role = super::unknown_role::holds_unknown_role(&direct);
    if unknown_role {
        let ended = super::unknown_role::sentence_end(text);
        let whole = |a: &Analysis| clean(a) && a.readings.first().is_some_and(|r| r.confidence >= 50);
        if let Some(mut a) = ended.as_deref().and_then(|t| super::graph::read_with_gaps(t, cx, &[])).filter(whole) {
            a.seq = super::sequence::read(ended.as_deref().unwrap_or(text), &a, cx);
            return (a, "graph");
        }
    }
    let usable = clean(&direct) && direct.readings.first().is_some_and(|r| r.confidence >= 50);
    // A reading that loses a part of what was said ("What do you know about Yora?" without Yora) gives way to a construction
    // that reads the line whole.
    if usable && !tells_all(&direct) {
        let whole = |a: &Analysis| clean(a) && tells_all(a) && sound(a) && says_no_less(a, &direct) && a.readings.iter().all(|r| r.confidence >= 50);
        if let Some(mut a) = super::graph::read_with_gaps(text, cx, &[]).filter(whole) {
            if let Some(old) = direct.readings.first() {
                a.readings.iter_mut().for_each(|r| (r.utt.cue, r.certainty) = (r.utt.cue.or(old.utt.cue), old.certainty));
            }
            let open = super::bound::before(&a);
            super::reference::fill(&mut a, cx);
            super::bound::carry(&open, &mut a);
            a.seq = super::sequence::read(text, &a, cx);
            return (a, "graph");
        }
    }
    // A construction that reads the line whole has its phrase of place or time in the role it names.
    if !usable && direct.unknown.is_empty() && direct.class_only.is_empty() && direct.missing.is_empty() {
        let whole = |a: &Analysis| clean(a) && tells_all(a) && sound(a) && a.readings.iter().all(|r| r.confidence >= 50);
        if let Some(mut a) = super::graph::read_with_gaps(text, cx, &[]).filter(whole) {
            a.seq = super::sequence::read(text, &a, cx);
            return (a, "graph");
        }
    }
    // A phrase of place or time at the edge of a line no reader read whole is cut, read alone and bound (edge.rs, decision 375).
    if let Some(a) = (!usable).then(|| super::edge::cut(text, cx)).flatten() { return (a, "edge"); }
    // Only an entry interpreted by its full relation can fill a lexical gap.
    // A genuinely unknown word remains available for repair.
    if !usable {
        if let Some(mut a) = super::graph::read_with_gaps(text, cx, &direct.unknown) {
            a.seq = super::sequence::read(text, &a, cx);
            return (a, "graph");
        }
    }
    // Lines about oneself the other readers do not take (lingua.md 22.20, decision 307): a name typed in lower case is read
    // again with its capital ("my name is anna" as "my name is Anna").
    if direct.readings.is_empty() {
        let words: Vec<&str> = text.split_whitespace().collect();
        if let Some(name) = super::about_me::name_after_intro(&words) {
            let typed = name.to_lowercase();
            if let Some(w) = words.iter().find(|w| w.trim_matches(|c: char| !c.is_alphabetic()).eq_ignore_ascii_case(&typed) && !w.starts_with(char::is_uppercase)) {
                let again = text.replacen(*w, &w.replacen(&typed, &name, 1), 1);
                if again != text {
                    return read_line(&again, cx);
                }
            }
        }
    }
    // The graph of the world's concepts (worldread.rs) reads last, and only with its switch on: a line no reader read at all.
    if direct.readings.is_empty() {
        if let Some((mut a, asked)) = (!off("worldread")).then(|| super::worldread::whole_line(text)).flatten() {
            if !asked {
                a.seq = super::sequence::read(text, &a, cx);
            }
            return (a, "worldread");
        }
    }
    // The last: what is understood of a clause when a phrase beside the deed is left out (graph/bind_loose.rs).
    if !usable {
        let read = super::graph::bind::loose::loosely(|| super::graph::read_with_gaps(text, cx, &[]));
        if let Some(mut a) = read.filter(|a| clean(&Analysis { unsupported: None, ..a.clone() }) && sound(a) && !super::graph::passed_over(text, a)) {
            // An incomplete "Do you ...?" can still be a question. A looser
            // parse that drops its predicate cannot turn it into an order.
            if !super::graph::bind::loose::loose() && a.unsupported.is_some()
                && a.readings.first().is_some_and(|r| r.utt.act == Act::Request)
                && direct.readings.first().is_some_and(|r| matches!(r.utt.act, Act::AskIf | Act::AskWh(_)))
            {
                return (direct, "plain");
            }
            a.readings.iter_mut().for_each(|r| r.confidence = r.confidence.min(60));
            a.seq = super::sequence::read(text, &a, cx);
            return (a, "loose");
        }
    }
    (direct, "plain")
}

/// Whether the first reading is a whole message: nothing of it is lost on the way, and the message is valid. A pronoun whose
/// thing is not known ("Do you have it?") is no loss of the reader: it is asked for, and a construction knows no more of it.
pub(super) fn tells_all(a: &Analysis) -> bool {
    a.readings.first().is_some_and(|r| {
        let (message, lost) = super::adapt::reading_to_mcl(r);
        lost.0.iter().all(|l| *l == "pronoun") && message.validate().is_ok()
    })
}

/// Whether the parts of the message are of the kind their roles take: a construction with open phrases may put a price in the place
/// or a name in the time ("I am a baker from Varn."), and such a reading is no better than one that loses the phrase.
pub(super) fn sound(a: &Analysis) -> bool {
    use crate::mcl::{legend::{self, Class}, Ent, Node, Role};
    a.readings.iter().all(|r| {
        let (m, _) = super::adapt::reading_to_mcl(r);
        m.nodes.iter().all(|n| {
            let Node::Ev { roles, .. } = n else { return true };
            roles.iter().all(|(role, id)| match (role, m.nodes.get(usize::from(id.0))) {
                // a name is no quality: a name called after the clause is not what the thing is like
                (Role::Quality, Some(Node::En(Ent::Name(_)))) => false,
                (Role::Time, Some(Node::En(e))) => !matches!(e, Ent::Name(_) | Ent::Speaker | Ent::Addressee),
                (Role::Place, Some(Node::En(Ent::Speaker | Ent::Addressee))) => false,
                (Role::Amount, Some(Node::En(e))) => matches!(e, Ent::Asked | Ent::Unknown | Ent::Desc { .. }),
                (Role::Agent | Role::Recipient | Role::Place, Some(Node::Nu { .. })) => false,
                (Role::Agent | Role::Recipient | Role::Place, Some(Node::En(Ent::Desc { concept, .. }))) => {
                    legend::entry(*concept).class != Class::Material && !(matches!(role, Role::Recipient) && legend::entry(*concept).class == Class::Thing) && legend::name_of(*concept) != "Coin"
                }
                _ => true,
            })
        })
    })
}

/// Whether a construction's reading keeps what the older reading `old` does say: the act ("I won't build it for you." refuses), as
/// many parts ("Can you open the shop for me?" has the one it is opened for), and the pronoun it holds ("him"), which a construction
/// that does not know the person has only as an unknown.
fn says_no_less(a: &Analysis, old: &Analysis) -> bool {
    let (Some(new), Some(old)) = (a.readings.first(), old.readings.first()) else { return false };
    let unknown = |m: &crate::mcl::Message| m.nodes.iter().filter(|n| matches!(n, crate::mcl::Node::En(crate::mcl::Ent::Unknown))).count();
    let (held, lost) = super::adapt::reading_to_mcl(old);
    let pronouns = lost.0.iter().filter(|l| **l == "pronoun").count();
    let parts = |r: &Reading| r.utt.content.as_ref().map_or(0, |c| {
        [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].into_iter().filter(|a| !matches!(a, super::Arg::None | super::Arg::Unknown)).count()
            + usize::from(c.qty.is_some()) + usize::from(c.coins.is_some()) + usize::from(c.quality.is_some()) + usize::from(c.time != super::Time::None)
    });
    new.utt.act == old.utt.act && parts(new) >= parts(old) && unknown(&super::adapt::reading_to_mcl(new).0) <= unknown(&held).saturating_sub(pronouns)
}

/// The line read as its core ([`super::peel`]), or none when the reading it has stands: a line read whole keeps its reading,
/// unless the core is of a shape read first, or the line asks how often and the reading lost it,
/// or it is a tag ("..., right?") and the reading is a statement.
pub(super) fn read_core(text: &str, p: &Peeled, direct: &Analysis, cx: &LanguageContext) -> Option<Analysis> {
    let first = direct.readings.first().map(|r| r.utt.act);
    let asks = matches!(first, Some(Act::AskIf | Act::AskWh(_)));
    let lost_habit = p.has(Kind::Often) && asks && !is_habit(direct);
    let lost_tag = p.has(Kind::Tag) && first == Some(Act::Assert);
    let by_shape = shape(&p.core, cx).is_some();
    let wrapped_question = p.core.trim_end().ends_with('?') && !p.has(Kind::Often);
    if clean(direct) && !by_shape && !lost_habit && !lost_tag && !wrapped_question {
        return None;
    }
    let mut lines: Vec<String> = vec![p.core.clone()];
    lines.extend(super::intents::respelled(&p.core));
    // A greeting said before the rest is a sentence of its own, first; it is left out where the two do not read together.
    if let Some(m) = p.marks.iter().find(|m| m.kind == Kind::Greet) {
        let said = if m.text.to_lowercase().starts_with("good ") { m.text.as_str() } else { "Hello" };
        let greeted: Vec<String> = lines.iter().map(|l| format!("{said}. {l}")).collect();
        lines = greeted.into_iter().zip(lines).flat_map(|(a, b)| [a, b]).collect();
    }
    let mut a = lines.iter().find_map(|l| analyze_canonical(text, l, cx))?;
    apply(p, &mut a);
    Some(a)
}

/// Whether the best reading tells of a habit: its aspect, or the time "often" or "every day" (frame.rs).
pub fn is_habit(a: &Analysis) -> bool {
    let Some(r) = a.readings.first() else { return false };
    let m = super::speech::heard(r).0;
    m.nodes.iter().any(|n| match n {
        MNode::Ev { attrs, .. } => attrs.aspect == Some(Aspect::Habit),
        MNode::En(Ent::Desc { concept, .. }) => matches!(legend::name_of(*concept), "Often" | "Daily"),
        _ => false,
    })
}

/// Puts what the words of talk say on the readings of the core: "usually" makes the event a habit, and a tag makes a
/// statement a question. The greeting is in the line already, and "again" is for the one who answers (`Analysis::marks`).
pub(super) fn apply(p: &Peeled, a: &mut Analysis) {
    let (habit, tag) = (p.has(Kind::Often), p.has(Kind::Tag));
    if habit || tag {
        let listed = a.readings.iter_mut().chain(a.sentences.iter_mut()).chain(a.alternatives.iter_mut());
        for r in listed.chain(a.seq.messages.iter_mut().filter_map(|m| m.reading.as_mut())) {
            let Some(c) = r.utt.content.as_mut() else { continue };
            if habit && !matches!(r.utt.act, Act::Greet | Act::Farewell) {
                let f = c.frame.get_or_insert(Frame { tense: None, aspect: None, modality: crate::mcl::Modality::None, act: None, message: None });
                f.aspect = Some(Aspect::Habit);
                let event = f.message.as_mut().and_then(|m| m.nodes.iter_mut().find_map(|n| match n {
                    MNode::Ev { attrs, .. } => Some(attrs),
                    _ => None,
                }));
                if let Some(attrs) = event {
                    attrs.aspect = Some(Aspect::Habit);
                }
            }
            if tag && r.utt.act == Act::Assert {
                r.utt.act = Act::AskIf;
                if let Some(f) = c.frame.as_mut() {
                    f.act = f.act.map(|_| crate::mcl::Act::AskIf);
                    if let Some(m) = f.message.as_mut() {
                        m.act = crate::mcl::Act::AskIf;
                    }
                }
            }
        }
    }
    a.marks = p.marks.clone();
    // A focus, a time or a place taken off the line is a loss the reading carries (the marks above say which): what the
    // line said with it is not what was read, so the reading is held below a confidence that a deed rests on. How often
    // and a tag are not lost: they are put on the reading above.
    if p.losses().iter().any(|m| !matches!(m.kind, Kind::Often | Kind::Tag)) {
        hold_back(a);
    }
}

/// The places of an analysis of the end of a line, moved to the places of the whole line, `skip` bytes on.
fn moved(a: &mut Analysis, skip: usize) {
    let shift = |s: &mut (usize, usize)| *s = (s.0 + skip, s.1 + skip);
    a.unknown.iter_mut().for_each(shift);
    a.class_only.iter_mut().for_each(shift);
    a.unsupported.iter_mut().for_each(shift);
    a.marks.iter_mut().for_each(|m| shift(&mut m.span));
    for m in &mut a.seq.messages {
        shift(&mut m.span);
        m.unknown.iter_mut().for_each(shift);
    }
    a.seq.choices.retain(|c| c.alternatives.iter().all(|x| matches!(x.feature, super::sequence::Feature::Force(_))));
}

/// The rest of a line read with the topic its opener names as the newest record; none when the opener names nothing known or
/// the rest is not read.
fn after_topic(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let (thing, at) = super::peel::topic_opener(text)?;
    let mut told = cx.clone();
    super::reference::note_sentence(&mut told, thing, &[]);
    if told.mentions == cx.mentions {
        return None;
    }
    let mut a = analyze(text.get(at..)?, &told);
    if a.sentences.is_empty() {
        return None;
    }
    moved(&mut a, at);
    Some(a)
}
