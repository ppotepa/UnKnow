//! The reading of one line into a plan.

use super::*;

/// The older readers of a line in their order, and which of them read it ([`super::first::read_line`] puts the chart before them
/// when the graph is first).
pub(super) fn read_older(text: &str, cx: &LanguageContext) -> (Analysis, &'static str) {
    // A name the listener knows (the speaker's or the addressee's) is the name however it is typed: "hello wina".
    // The line is read with the name written as it is held; the length of every word stays, so the places stay.
    if let Some(fixed) = with_names_written(text, cx) {
        return (analyze(&fixed, cx), "names");
    }
    // With the constructions first, the reader of recall questions keeps only the lines no row says as much of.
    if super::first::graph_first() {
        if let Some(read) = over_recall(text, cx) {
            return read;
        }
    }
    // A question or a statement about a talk, a sight or a debt (packet L1, decision 59) is read whole, by its words.
    if let Some(mut a) = super::recall::analysis_in(text, cx.here) {
        a.seq = super::sequence::read(text, &a, cx);
        return (a, "recall");
    }
    if super::recall::open_buy_needs_recall(text) {
        return (Analysis { unsupported: Some((0, text.len())), ..Analysis::default() }, "recall");
    }
    // The line without its words of talk (peel.rs, docs/lingua.md 22.18), with the switch on. The same reader of recall
    // questions reads its core first: "So what did I ask?" is the question "What did I ask?".
    let peeled = if super::peel::peel_enabled() { super::peel::peel(text, &names_in_reach(cx)) } else { None };
    if let Some(p) = peeled.as_ref().filter(|p| !p.has(Kind::Often) && !p.has(Kind::Tag)) {
        if let Some(mut a) = super::recall::analysis_in(&p.core, cx.here) {
            a.seq = super::sequence::read(&p.core, &a, cx);
            if clean(&a) && a.class_only.is_empty() {
                stand_for(text, &mut a);
                apply(p, &mut a);
                return (a, "recall");
            }
        }
        if super::recall::open_buy_needs_recall(&p.core) {
            return (Analysis { unsupported: Some((0, text.len())), marks: p.marks.clone(), ..Analysis::default() }, "recall");
        }
    }
    // A follow-up that points back (packet 5L5) is read against the records first, then the rest.
    if let Some(a) = super::reference::resolve(text, cx) {
        return (a, "reference");
    }
    // A lead-in that repeats what was said ("As I said, ...") is dropped; the rest is read, and its places moved back.
    if let Some(rest) = super::intents::lead_rest(text) {
        let skip = text.len() - rest.len();
        let mut a = analyze(&rest, cx);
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
        return (a, "lead");
    }
    // A narrow shape of the package (`first yes`) reads a line it covers whole before the older readers do.
    // a line that opens with a slip read as a name is left to the respelling ("Wher is the forge?")
    let fits = |a: &Analysis| super::yields::within(a, cx) && !super::respell::opens_with_slip(text, a, cx);
    if let Some(a) = shape(text, cx).filter(&fits) {
        return (a, "shape");
    }
    if let Some(read) = super::first::constructions(text, cx).filter(|(a, _)| fits(a)) {
        return read;
    }
    let direct = analyze_plain(text, cx);
    // The same with its casual spellings written out ("wat do u do"): the shape has the words in full, once. A line that reads
    // whole as typed keeps its reading here ("Wher is the forge?": the slip is found and noted below).
    if !clean(&direct) {
        if let Some(mut a) = super::intents::respelled(text).and_then(|line| shape(&line, cx)) {
            stand_for(text, &mut a);
            return (a, "shape");
        }
    }
    // The paraphrase classes (`languages/en/paraphrase/intents-*.ron`): a line of a class is read as the class's own line,
    // and the line as typed stays the one that is quoted. A line of no class reads as it did, except
    // that a line the reader could not read is tried once more with its casual spellings written out.
    let class = super::intents::canonical(text);
    if let Some(m) = &class {
        // A soft class (a stock or a buying line) reads round a word it does not need: a slip of the hand in that word is
        // mended first, or "I want to buy braed." is read with the word unknown.
        if m.soft && !clean(&direct) {
            if let Some(a) = super::respell::slip(text, &direct, cx) {
                return (a, "slip");
            }
        }
        if !m.soft || !clean(&direct) {
            if let Some(a) = analyze_canonical(text, &m.line, cx) {
                // a courtesy the reader already reads as the same courtesy keeps its own reading
                // ("Good morning." is a greeting with its time of day)
                let act = |a: &Analysis| a.readings.first().map(|r| r.utt.act);
                let courtesy = matches!(act(&a), Some(Act::Greet | Act::Farewell | Act::Thank | Act::Apologize));
                if !(courtesy && clean(&direct) && act(&direct) == act(&a)) {
                    return (a, "class");
                }
            }
        }
    }
    // The line of no class: its core, by the class of the core or as it stands.
    if class.is_none() {
        // a line of several sentences is peeled one by one
        let each = if peeled.is_none() && super::peel::peel_enabled() { super::peel::peel_each(text, &names_in_reach(cx)) } else { None };
        if let Some(a) = peeled.as_ref().or(each.as_ref()).and_then(|p| read_core(text, p, &direct, cx)) {
            return (a, "peel");
        }
        if !clean(&direct) {
            if let Some(line) = super::intents::respelled(text) {
                if let Some(a) = analyze_canonical(text, &line, cx) {
                    return (a, "respelled");
                }
            }
        }
        // A word nobody knows, one slip of the hand from a known form, is read as that form (decision 374).
        if let Some(a) = super::respell::slip(text, &direct, cx) {
            return (a, "slip");
        }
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
    // The speaker's own kill or age with a role it could not fill ("I killed boar", "I am 42 years old.", unknown_role.rs): the facts
    // about oneself, then the chart with the sentence end supplied, read it first; when neither does, the direct reading stands and
    // the readers below run exactly as before.
    let unknown_role = super::unknown_role::holds_unknown_role(&direct, text);
    if unknown_role {
        if let Some(facts) = super::about_me::read_text(text) {
            return (from_facts(facts), "about");
        }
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
            super::reference::fill(&mut a, cx);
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
    // again with its capital ("my name is anna" as "my name is Anna"); the forms of `about_me` give their first reading.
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
        if let Some(facts) = super::about_me::read_text(text) {
            return (from_facts(facts), "about");
        }
    }
    // The graph of the world's concepts (worldread.rs) reads last, and only with its switch on: a line no reader read at all.
    if direct.readings.is_empty() {
        if let Some((mut a, asked)) = super::worldread::whole_line(text) {
            if !asked {
                a.seq = super::sequence::read(text, &a, cx);
            }
            return (a, "worldread");
        }
    }
    (direct, "plain")
}

/// The constructions' reading of a line the reader of recall questions would take (whole or without its words of talk), when
/// theirs says no less ([`super::yields::says_as_much`]).
fn over_recall(text: &str, cx: &LanguageContext) -> Option<(Analysis, &'static str)> {
    let core = if super::peel::peel_enabled() { super::peel::peel(text, &names_in_reach(cx)).map(|p| p.core) } else { None };
    let mut old = super::recall::analysis_in(text, cx.here).or_else(|| super::recall::analysis_in(core.as_deref()?, cx.here))?;
    old.seq = super::sequence::read(text, &old, cx);
    let says = |read: &(Analysis, &'static str)| clean(&read.0) && super::yields::says_as_much(&read.0, &old);
    let as_typed = shape(text, cx).map(|a| (a, "shape")).or_else(|| super::first::constructions(text, cx)).filter(says);
    // "What did I just ask you?": the words of a moment ago say nothing to the reader of recall questions
    let (new, name) = as_typed.or_else(|| {
        let bare = [" just now", " a moment ago", " a minute ago", " just"].iter().fold(text.to_string(), |t, w| t.replacen(w, "", 1));
        let mut read = (bare != text).then(|| shape(&bare, cx).map(|a| (a, "shape")).or_else(|| super::first::constructions(&bare, cx))).flatten()?;
        stand_for(text, &mut read.0);
        Some(read).filter(says)
    })?;
    Some((new, name))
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

/// The analysis of the facts a line says about its speaker ([`super::about_me::read_text`]): one fact is its one reading; a line that
/// joins several has every one of them in the order said, each as a message with the span of its own words, so that the turn path
/// keeps one move for each and drops none ("I work as a baker and I was born in Varn").
fn from_facts(facts: Vec<(Reading, (usize, usize))>) -> Analysis {
    if let [(only, _)] = facts.as_slice() {
        return Analysis::from_reading(only.clone());
    }
    let readings: Vec<Reading> = facts.iter().map(|(reading, _)| reading.clone()).collect();
    let messages = facts
        .into_iter()
        .map(|(reading, span)| super::sequence::Message { span, reading: Some(reading), unknown: Vec::new(), unsupported: false })
        .collect();
    Analysis { readings: readings.clone(), sentences: readings, seq: super::sequence::Sequence { messages, choices: Vec::new() }, ..Analysis::default() }
}

/// The line read as its core ([`super::peel`]), or none when the reading it has stands: a line read whole keeps its reading,
/// unless the core is of a class that replaces readings (`always`) or of a shape read first, or the line asks how often and the reading lost it,
/// or it is a tag ("..., right?") and the reading is a statement.
pub(super) fn read_core(text: &str, p: &Peeled, direct: &Analysis, cx: &LanguageContext) -> Option<Analysis> {
    let class = super::intents::canonical(&p.core);
    let first = direct.readings.first().map(|r| r.utt.act);
    let asks = matches!(first, Some(Act::AskIf | Act::AskWh(_)));
    let lost_habit = p.has(Kind::Often) && asks && !is_habit(direct);
    let lost_tag = p.has(Kind::Tag) && first == Some(Act::Assert);
    let by_class = class.as_ref().is_some_and(|m| !m.soft) || shape(&p.core, cx).is_some();
    let wrapped_question = p.core.trim_end().ends_with('?') && !p.has(Kind::Often);
    if clean(direct) && !by_class && !lost_habit && !lost_tag && !wrapped_question {
        return None;
    }
    let mut lines: Vec<String> = class.map(|m| m.line).into_iter().collect();
    lines.push(p.core.clone());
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

#[cfg(test)]
mod tmp_probe {
    #[test]
    fn tmp_probe_paths() {
        let cx = crate::english::LanguageContext::everything();
        let line = "Have you got bread?";
        let show = |a: &crate::english::Analysis| a.readings.iter().map(|r| format!("{:?}", r.utt)).collect::<Vec<_>>();
        let piece = super::super::lines::analyze_piece(line, &cx);
        eprintln!("PROBE piece {:?}", show(&piece));
        let base = super::super::lines::analyze_lines(line, &cx);
        eprintln!("PROBE lines {:?} unk {:?} unsup {:?}", show(&base), base.unknown, base.unsupported);
        eprintln!("PROBE class {:?}", crate::english::intents::canonical(line).map(|m| (m.line, m.soft)));
        let mut a = base.clone();
        crate::english::frame::improve(line, &mut a, &cx);
        eprintln!("PROBE improved {:?}", show(&a));
    }
}
