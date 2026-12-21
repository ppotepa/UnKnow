//! The lines about people: who was where, who came in, kinds and the reasons given.

use super::*;
use crate::english::analyze::shape::shape;

/// The line as a clause, asking or not: "Did we talk yesterday?", "What did I ask you?", "We talked yesterday.",
/// or, after "do you remember", "when we talked".
pub(super) fn clause_of(l: &Line, start: usize, remembering: bool) -> Option<(Clause, mcl::Act, Act)> {
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let n = w.len();
    let at = |i: usize| w.get(i).copied().unwrap_or("");
    let asking = l.mark == '?';
    // an embedded question: "when we talked", "what I asked you"
    if remembering {
        let wh = wh_of(at(start))?;
        let subj = subject(at(start + 1))?;
        let verb = past_verb(at(start + 2))?;
        let c = Clause { subj, verb, from: start + 3, to: n, asked: Some(wh), negative: false };
        return Some((c, mcl::Act::AskWh, Act::AskWh(old_wh(wh))));
    }
    if !asking {
        let subj = subject(at(start))?;
        let verb = past_verb(at(start + 1))?;
        let c = Clause { subj, verb, from: start + 2, to: n, asked: None, negative: false };
        return Some((c, mcl::Act::Assert, Act::Assert));
    }
    // a question word, then the inverted clause
    if let Some(wh) = wh_of(at(start)) {
        if at(start + 1) == "did" {
            let subj = subject(at(start + 2))?;
            let mut v = start + 3;
            while matches!(at(v), "last" | "just" | "already" | "ever" | "first") {
                v += 1;
            }
            let verb = base_verb(at(v))?;
            // "just now", "a moment ago", "a minute ago", "earlier" at the end say nothing a day could hold
            let mut to = n;
            loop {
                let cut = match w[v + 1..to] {
                    [.., "just", "now"] => 2,
                    [.., "a", "moment" | "minute", "ago"] => 3,
                    [.., "earlier"] => 1,
                    _ => break,
                };
                to -= cut;
            }
            let c = Clause { subj, verb, from: v + 1, to, asked: Some(wh), negative: false };
            return Some((c, mcl::Act::AskWh, Act::AskWh(old_wh(wh))));
        }
        return None;
    }
    match at(start) {
        aux @ ("did" | "have") => {
            let (subj, verb_at, negative) = if at(start + 1) == "not" {
                (subject(at(start + 2))?, start + 3, true)
            } else {
                let subj = subject(at(start + 1))?;
                if at(start + 2) == "not" { (subj, start + 3, true) } else { (subj, start + 2, false) }
            };
            let verb = if aux == "have" { participle_verb(at(verb_at))? } else { base_verb(at(verb_at))? };
            let c = Clause { subj, verb, from: verb_at + 1, to: n, asked: None, negative };
            Some((c, mcl::Act::AskIf, Act::AskIf))
        }
        "do" => {
            let subj = subject(at(start + 1))?;
            let verb = base_verb(at(start + 2))?;
            (verb == V::Owe).then(|| (Clause { subj, verb, from: start + 3, to: n, asked: None, negative: false }, mcl::Act::AskIf, Act::AskIf))
        }
        _ => None,
    }
}

/// "Who was at the market this morning?": who was at a place in the part of the day that is now.
pub(super) fn who_was_at(l: &Line) -> Option<(mcl::Message, Content)> {
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let (det, noun, part) = match w.as_slice() {
        ["who", "was", "at" | "in", det, noun, "this", part] => (*det, *noun, *part),
        _ => return None,
    };
    if l.mark != '?' || !matches!(det, "the" | "this") {
        return None;
    }
    let part = part_of_day(part)?;
    let (concept, _) = lex::lookup(noun).noun?;
    let place = super::adapt::to_legend(concept)?;
    if legend::get(place).map(|e| e.class) != Some(legend::Class::Place) {
        return None;
    }
    let mut b = Build::new();
    b.put(MRole::Theme, Ent::Asked);
    b.put(MRole::Place, Ent::Desc { concept: place, count: None, qualities: Vec::new(), of: None, given: true });
    let day = b.desc(part, Some(1), true)?;
    b.put(MRole::Time, day);
    let m = b.finish(mcl::Act::AskWh, "Be")?;
    let mut content = Content::new(Concept::Be);
    content.agent = Arg::Asked;
    content.place = Arg::Thing { concept, det: Det::The, referent: None };
    content.time = Time::Today;
    Some((m, content))
}

/// "Do you remember me?": the one who is remembered is the topic.
pub(super) fn remember_person(l: &Line) -> Option<(mcl::Message, Content)> {
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    if l.mark != '?' || w.len() < 4 || w[..2] != ["do", "you"] || !matches!(w[2], "remember" | "recall" | "know") {
        return None;
    }
    // "Do you know who I am?" is the same question as "Do you remember me?", of the verb "know"
    let verb = if w[2] == "know" { "Know" } else { "Remember" };
    let mut b = Build::new();
    b.put(MRole::Agent, Ent::Addressee);
    let mut content = Content::new(if verb == "Know" { Concept::Know } else { Concept::Remember });
    content.agent = Arg::Addressee;
    match &w[3..] {
        ["who", "i", "am"] if verb == "Know" => {
            b.put(MRole::Topic, Ent::Speaker);
            content.thing = Arg::Speaker;
        }
        _ if verb == "Know" => return None,
        ["me"] => {
            b.put(MRole::Topic, Ent::Speaker);
            content.thing = Arg::Speaker;
        }
        [one] if l.orig[3].chars().next().is_some_and(char::is_uppercase) => {
            b.names.push(l.orig[3].clone());
            if !crate::mcl::good_name(&l.orig[3]) {
                return None;
            }
            b.put(MRole::Topic, Ent::Name(0));
            content.thing = Arg::Name(one.to_string());
        }
        _ => return None,
    }
    let concept = legend::concept(verb)?;
    b.nodes[0] = Node::Ev { concept, roles: std::mem::take(&mut b.roles), attrs: Attrs::NONE };
    let m = mcl::Message {
        act: mcl::Act::AskIf,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: mcl::Certainty::Sure,
        source: mcl::Source::None,
        nodes: b.nodes,
        names: b.names,
    }
    .canonical();
    m.validate().ok().map(|_| (m, content))
}

/// Whether the line adds nothing to a day beyond the words these lines take as no meaning.
pub(super) fn only_day(r: &Rest) -> bool {
    r.object.is_none()
        && r.with.is_none()
        && r.with_name.is_none()
        && r.from.is_none()
        && r.from_name.is_none()
        && r.name.is_none()
        && r.about.is_empty()
        && r.thing.is_empty()
        && !r.anything
        && !r.dangling_about
        && !r.dangling_to
}

pub(super) fn is_anyone(w: &str) -> bool {
    matches!(w, "anyone" | "someone" | "anybody" | "somebody")
}

/// "Did anyone come in today?" and "Who came in this morning?": a coming to the place of the talk (`here`), by one
/// whom the speaker does not name: a person described as no more than a person (`D Person`), or the one asked.
pub(super) fn come_in(l: &Line, here: Option<u32>) -> Option<(mcl::Message, Content)> {
    if l.mark != '?' {
        return None;
    }
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let (act, asked, from) = match w.as_slice() {
        ["did", who, "come", "in" | "here", ..] if is_anyone(who) => (mcl::Act::AskIf, false, 4),
        ["who", "came", "in" | "here", ..] => (mcl::Act::AskWh, true, 3),
        _ => return None,
    };
    let rest = rest_of(l, from, w.len(), false, false)?;
    if !only_day(&rest) {
        return None;
    }
    let mut b = Build::new();
    let mut content = Content::new(Concept::Come);
    if asked {
        b.put(MRole::Agent, Ent::Asked);
        content.agent = Arg::Asked;
    } else {
        let person = b.desc("Person", None, false)?;
        b.put(MRole::Agent, person);
        content.agent = Arg::Unknown;
    }
    b.put(MRole::Goal, here.map_or(Ent::Unknown, Ent::Place));
    if let Some(d) = rest.day {
        content.time = b.day(d)?;
    }
    let m = b.finish(act, "Come")?;
    Some((m, content))
}

/// "Have I been here before?", "Was I here before?", "When was I last here?": the speaker (or the addressee) was at the
/// place of the talk. Read only where the context says the place (`here`).
pub(super) fn been_here(l: &Line, here: Option<u32>) -> Option<(mcl::Message, Content)> {
    let id = here?;
    if l.mark != '?' {
        return None;
    }
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let who = |s: &str, be: &str| match (s, be) {
        ("i", "was" | "been") => Some(P::Speaker),
        ("you", "were" | "been") => Some(P::Addressee),
        _ => None,
    };
    let (p, when, from) = match w.as_slice() {
        ["have", s, "been", "here", ..] => (who(s, "been")?, false, 4),
        ["was" | "were", s, "here", ..] => (who(s, w[0])?, false, 3),
        ["when", be @ ("was" | "were"), s, "here"] | ["when", be @ ("was" | "were"), s, "last", "here"] => (who(s, be)?, true, w.len()),
        _ => return None,
    };
    let rest = rest_of(l, from, w.len(), false, false)?;
    if !only_day(&rest) || (when && rest.day.is_some()) {
        return None;
    }
    let mut b = Build::new();
    let mut content = Content::new(Concept::Be);
    b.person(p, MRole::Theme, MRole::Theme);
    content.agent = arg_of(p);
    b.put(MRole::Place, Ent::Place(id));
    if let Some(d) = rest.day {
        content.time = b.day(d)?;
    }
    if when {
        b.put(MRole::Time, Ent::Asked);
    }
    let m = b.finish(if when { mcl::Act::AskWh } else { mcl::Act::AskIf }, "Be")?;
    Some((m, content))
}

/// The lines about dragons and the sea (docs/lingua.md 22.16), read whole by their words: "Have you heard of dragons?",
/// "Have you ever seen a dragon?", "I have never seen a dragon." (a kind, as the reader says it of the beasts of the
/// legends only) and "The sea is east of here." / "The sea lies to the east." (the sea is in a direction).
pub(super) fn kind_line(l: &Line) -> Option<(mcl::Message, Content, Act)> {
    let noun = |word: &str| lex::lookup(word).noun;
    let dragons = |word: &str| noun(word) == Some((Concept::Dragon, true));
    let dragon = |word: &str| noun(word) == Some((Concept::Dragon, false));
    // "ever" says nothing more here
    let w: Vec<&str> = l.w.iter().map(String::as_str).filter(|x| *x != "ever").collect();
    let kind = legend::concept("Dragon")?;
    // (the act, the verb, the role of the kind, who is the agent, whether the line denies, whether the kind is one of them)
    let (act, old, verb, role, agent, negative, one) = match (l.mark, w.as_slice()) {
        ('?', ["have", "you", "heard", "of", n] | ["did", "you", "hear", "of", n]) if dragons(*n) => {
            (mcl::Act::AskIf, Act::AskIf, "Hear", MRole::Topic, P::Addressee, false, false)
        }
        ('?', ["have", "you", "seen", "a" | "an", n] | ["did", "you", "see", "a" | "an", n]) if dragon(*n) => {
            (mcl::Act::AskIf, Act::AskIf, "See", MRole::Theme, P::Addressee, false, true)
        }
        ('.', ["i", "have", "never" | "not", "seen", "a" | "an", n] | ["i", "never", "saw", "a" | "an", n] | ["i", "did", "not", "see", "a" | "an", n])
            if dragon(*n) =>
        {
            (mcl::Act::Assert, Act::Assert, "See", MRole::Theme, P::Speaker, true, true)
        }
        ('.', ["the", "sea", "is" | "lies", rest @ ..]) => return sea_line(rest),
        _ => return None,
    };
    let mut b = Build::new();
    b.person(agent, MRole::Agent, MRole::Agent);
    b.put(role, Ent::Kind(kind));
    let mut content = Content::new(if verb == "Hear" { Concept::Hear } else { Concept::See });
    content.agent = arg_of(agent);
    content.neg = negative;
    content.thing = Arg::Thing { concept: Concept::Dragon, det: if one { Det::A } else { Det::Bare }, referent: None };
    let m = b.finish_with_negation(act, verb, negative)?;
    Some((m, content, old))
}

/// "What do people say about me?" and "What have you heard about me?": what is said or heard of the speaker (docs/lingua.md 22.16).
pub(super) fn people_line(l: &Line) -> Option<(mcl::Message, Content, Act)> {
    if l.mark != '?' {
        return None;
    }
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let says = match w.as_slice() {
        ["what", "do", "people", "say", "about", "me"] => true,
        ["what", "have", "you", "heard", "about", "me"] => false,
        _ => return None,
    };
    let mut b = Build::new();
    let mut content;
    if says {
        let people = b.desc("Person", None, false)?;
        b.put(MRole::Agent, people);
        content = Content::new(Concept::Say);
    } else {
        b.put(MRole::Agent, Ent::Addressee);
        content = Content::new(Concept::Hear);
        content.agent = Arg::Addressee;
    }
    b.put(MRole::Topic, Ent::Speaker);
    content.thing = Arg::Speaker;
    let tense = if says { Tense::Now } else { Tense::Past };
    let m = b.finish_with(mcl::Act::AskWh, if says { "Say" } else { "Hear" }, Attrs { tense: Some((tense, None)), ..Attrs::NONE })?;
    Some((m, content, Act::AskWh(super::super::Wh::What)))
}

/// "Why?", "Why not?", "Why did you refuse?", "Why did you say that?" and "Why won't you tell me?" (read as a refusal of the speaker; docs/lingua.md 22.16): the
/// reason of the listener's last decision toward the speaker, as `AskWh` of the cause of a `Refuse`, a `Say` or a `Tell` with
/// the listener as the agent. The reading, and whether the line is a bare "Why?" (the caller keeps the reading such a line
/// already has and only adds the message to it).
pub(in super::super) fn why_reading(text: &str) -> Option<(Reading, bool)> {
    let l = line_of(text)?;
    if l.mark != '?' {
        return None;
    }
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    // (the verb, whether it is a bare question, whether the deed is refused for the future)
    let (verb, bare, wont) = match w.as_slice() {
        ["why"] | ["why", "not"] => ("Refuse", true, false),
        ["why", "did", "you", "refuse"] => ("Refuse", false, false),
        ["why", "did", "you", "say", "that"] => ("Say", false, false),
        ["why", "will", "not", "you", "tell", "me"] | ["why", "will", "you", "not", "tell", "me"] => ("Refuse", false, true),
        _ => return None,
    };
    let mut b = Build::new();
    b.put(MRole::Agent, Ent::Addressee);
    if wont {
        b.put(MRole::Recipient, Ent::Speaker);
    }
    b.put(MRole::Cause, Ent::Asked);
    let attrs = if wont {
        Attrs { tense: Some((Tense::Future, None)), negative: true, ..Attrs::NONE }
    } else {
        Attrs { tense: Some((Tense::Past, None)), ..Attrs::NONE }
    };
    let m = b.finish_with(mcl::Act::AskWh, verb, attrs)?;
    let mut content = Content::new(match verb {
        "Say" => Concept::Say,
        _ => Concept::Refuse,
    });
    content.agent = Arg::Addressee;
    if wont {
        content.patient = Arg::Speaker;
    }
    content.neg = wont;
    Some((reading(m, content, Act::AskWh(super::super::Wh::Why)), bare))
}

/// What follows "The sea is" or "The sea lies": a direction of the map, "east of here" or "to the east".
pub(super) fn sea_line(rest: &[&str]) -> Option<(mcl::Message, Content, Act)> {
    let direction = match rest {
        [d] | [d, "of", "here"] | ["to", "the", d] | ["to", "the", d, "of", "here"] => *d,
        _ => return None,
    };
    let (concept, false) = lex::lookup(direction).noun? else { return None };
    if !matches!(concept, Concept::North | Concept::East | Concept::South | Concept::West) {
        return None;
    }
    let mut b = Build::new();
    let sea = b.desc("Sea", None, true)?;
    b.put(MRole::Theme, sea);
    let place = b.desc(legend::name_of(super::adapt::to_legend(concept)?), None, false)?;
    b.put(MRole::Place, place);
    let m = b.finish_untensed(mcl::Act::Assert, "Be")?;
    let mut content = Content::new(Concept::Be);
    content.agent = Arg::Thing { concept: Concept::Sea, det: Det::The, referent: None };
    content.place = Arg::Thing { concept, det: Det::Bare, referent: None };
    Some((m, content, Act::Assert))
}

/// As [`read_in`], with no place of the talk known.
#[cfg(test)]
pub fn read(text: &str) -> Option<Reading> {
    read_in(text, None)
}

/// The reading of a line of the shapes of this file, when it is one of them, in a talk held at the place `here`
/// (`LanguageContext::here`).
pub fn read_in(text: &str, here: Option<u32>) -> Option<Reading> {
    let l = line_of(text)?;
    if let Some((m, c)) = shape!("recall/who_was_at", who_was_at(&l)) {
        return Some(reading(m, c, Act::AskWh(super::super::Wh::Who)));
    }
    if let Some((m, c)) = shape!("recall/remember_person", remember_person(&l)) {
        return Some(reading(m, c, Act::AskIf));
    }
    if let Some((m, c)) = shape!("recall/come_in", come_in(&l, here)) {
        let act = if m.act == mcl::Act::AskWh { Act::AskWh(super::super::Wh::Who) } else { Act::AskIf };
        return Some(reading(m, c, act));
    }
    if let Some((m, c)) = shape!("recall/been_here", been_here(&l, here)) {
        let act = if m.act == mcl::Act::AskWh { Act::AskWh(super::super::Wh::When) } else { Act::AskIf };
        return Some(reading(m, c, act));
    }
    if let Some((m, c, act)) = shape!("recall/people_line", people_line(&l)) {
        return Some(reading(m, c, act));
    }
    if let Some((m, c, act)) = shape!("recall/kind_line", kind_line(&l)) {
        return Some(reading(m, c, act));
    }
    let remembering = l.w.len() > 3 && l.w[..3] == ["do", "you", "remember"] && l.mark == '?';
    let (clause, act, old) = clause_of(&l, if remembering { 3 } else { 0 }, remembering)?;
    if clause.verb == V::Ask && clause.subj == P::Speaker && l.mark == '?' && !personal_time(&l) {
        return None;
    }
    let rest = rest_of(&l, clause.from, clause.to, clause.verb.names_persons(), false)?;
    let (m, c) = message_of(&l, &clause, act, rest)?;
    shape!("recall/clause", Some(reading(m, c, old)))
}

/// The generic reader skips these modifiers. In a check of a specific past
/// question we cannot broaden or change the search interval silently.
pub(super) fn personal_time(l: &Line) -> bool {
    !l.w.iter().any(|w| is_filler(w) && !matches!(w.as_str(), "ever" | "already"))
}

/// A past question about an Ask event with the current listener left implicit.
pub(in super::super) fn implicit_recall(text: &str) -> Option<Analysis> {
    // The word tokenizer alone cannot distinguish a quote from a question.
    let body = text.trim().strip_suffix('?')?;
    if !body.chars().all(|c| c.is_alphanumeric() || c.is_whitespace() || matches!(c, '\'' | '’' | '-')) {
        return None;
    }
    let l = line_of(text)?;
    if !personal_time(&l) {
        return None;
    }
    let (clause, act, old) = clause_of(&l, 0, false)?;
    if l.mark != '?' || clause.verb != V::Ask || clause.subj != P::Speaker
        || !matches!(clause.asked, None | Some(Wh::What | Wh::When))
    {
        return None;
    }
    let mut rest = rest_of(&l, clause.from, clause.to, false, clause.asked == Some(Wh::What))?;
    if rest.object.is_some() || rest.with.is_some() || rest.from.is_some() || rest.dangling_to
        || !rest.thing.is_empty() || rest.anything
        || (rest.dangling_about && clause.asked != Some(Wh::What))
    {
        return None;
    }
    rest.object = Some(P::Addressee);
    rest.dangling_about = false;
    let (message, content) = message_of(&l, &clause, act, rest)?;
    message.validate().ok()?;
    shape!("recall/implicit_recall", Some(Analysis::from_reading(reading(message, content, old))))
}

/// The analysis of a line of the shapes of this file, when it is one of them, in a talk held at the place `here`.
pub fn analysis_in(text: &str, here: Option<u32>) -> Option<Analysis> {
    read_in(text, here).map(Analysis::from_reading)
}

/// A past Buy with an unspecified good needs the recall reader's complete participant and time rules.
pub(in super::super) fn open_buy_needs_recall(text: &str) -> bool {
    let Some(line) = line_of(text) else { return false };
    line.mark == '?' && line.w.first().is_some_and(|word| word == "did")
        && line.w.windows(2).any(|pair| pair[0] == "buy" && matches!(pair[1].as_str(), "anything" | "something" | "any"))
}
