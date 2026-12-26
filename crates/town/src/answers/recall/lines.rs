//! The answer lines: counting, single facts, reasons, and `answer`.

use super::*;

/// The person a role of a record's message is.
pub(super) fn person_of(m: &Message, r: Role) -> Option<PersonId> {
    match role_node(m, r) {
        Some(Node::En(Ent::Person(p))) => Some(PersonId(*p)),
        _ => None,
    }
}

/// The one person a name of the line is: the whole name, else the first word of it, when only one person bears it.
pub(super) fn resolve_name(world: &world::World, name: &str) -> Option<PersonId> {
    let name = name.trim();
    let one = |found: Vec<PersonId>| (found.len() == 1).then(|| found[0]);
    one(world.people.iter().filter(|p| p.name.eq_ignore_ascii_case(name)).map(|p| p.id).collect()).or_else(|| {
        one(world.people.iter().filter(|p| p.name.split_whitespace().next().is_some_and(|f| f.eq_ignore_ascii_case(name))).map(|p| p.id).collect())
    })
}

/// What the asker owes the one asked, in coins: the town keeps no debt (a sale is paid whole on the spot, and the
/// ledger holds no credit), so nothing is.
pub(super) fn owed(_a: &Ask) -> u32 {
    0
}

/// "Do I owe you anything?": from what is owed, said by these lines (the composer has no word for owing).
pub(super) fn owe_said(coins: u32) -> String {
    if coins == 0 { "No, you don't owe me anything.".to_string() } else { format!("Yes, {}.", coins_said(coins)) }
}

#[derive(Clone, Debug)]
pub struct Line {
    pub text: String,
    /// The specific question remembered by "What did I ask you?".
    pub question: Option<u64>,
    /// What the line rests on, when the answer says (`Unset`: the turn gives it).
    pub basis: crate::basis::Basis,
}

/// The days of the last seven the asker was seen at a place, the current day counted only for a sight that began
/// before the talk now going on.
pub(super) fn days_seen(a: &Ask, l: u32) -> u32 {
    let today = a.now.day() as u32;
    let cue = Cue { kinds: vec![Kind::Sight], other: Some(a.asker), places: vec![PlaceId(l)], days: Some((today.saturating_sub(7), today)), ..Cue::default() };
    let since = a.since.map(when_of);
    let days: BTreeSet<u32> = a
        .memory
        .matching(a.me, &cue)
        .into_iter()
        .filter(|r| r.day < today || since.is_some_and(|s| (r.day, r.first) < (s.day, s.minute)))
        .map(|r| r.day)
        .collect();
    (days.len() as u32).min(7)
}

/// The days a habit of the asker's coming to a place stands for: the count of the summary that folded their sights there
/// (`Memory::consolidate`), up to the seven days asked about, while it is not stale; 0 when there is none.
pub(super) fn habit_days(a: &Ask, l: u32) -> u32 {
    let today = a.now.day() as u32;
    let cue = Cue { kinds: vec![Kind::Summary], other: Some(a.asker), places: vec![PlaceId(l)], ..Cue::default() };
    let days = a.memory.matching(a.me, &cue).into_iter()
        .filter(|r| r.ev == memory::Ev::Saw && today.saturating_sub(r.day) <= 14)
        .map(|r| u32::from(r.n))
        .max();
    days.unwrap_or(0).min(7)
}

/// What a "who" is answered with: the names of the people the records name, newest first.
pub(super) fn crowd(a: &Ask, w: &Want, kind: Crowd) -> (Recall, String) {
    let cue = cue_of(a, w);
    let world = a.g.sim.world();
    let (mut names, mut newest): (Vec<String>, Option<&memory::Mem>) = (Vec::new(), None);
    for r in a.memory.matching(a.me, &cue) {
        let Some(p) = person_of(&r.msg, if kind == Crowd::Bought { Role::Recipient } else { Role::Theme }) else { continue };
        if p == a.me || (p == a.asker && kind != Crowd::Bought) {
            continue;
        }
        let name = if p == a.asker { "you".to_string() } else { world.people.get(p.index()).map(|q| q.name.clone()).unwrap_or_default() };
        if name.is_empty() || names.contains(&name) {
            continue;
        }
        names.push(name);
        newest = newest.or(Some(r));
    }
    let best = a.memory.recall(a.me, &cue, when_of(a.now), &profile_of(a));
    let word = match (&best.mem, best.miss, names.is_empty()) {
        (Some(_), 0, false) => memory::recall_word(best.confidence, best.found),
        _ => Recall::No,
    };
    let now = when_of(a.now);
    let when = newest.map_or(String::new(), |r| crate::speech::default_tongue().when_said(now.day, now.minute, r.day, r.first, r.clarity).to_string());
    (word, crate::speech::default_tongue().recalled_who(word, &names, &when))
}

/// The line for the last question of this asker when the record names no thing: the question said back, else none (the
/// caller's own "I do not know.").
pub(super) fn question_line(r: &memory::Mem, word: Recall) -> Option<(Recall, String, Option<u64>)> {
    let said = question_said(&r.msg)?;
    let text = if word == Recall::Think { format!("I think {}", lower(&said)) } else { said };
    Some((word, text, Some(r.fp)))
}

/// The newest question of the asker that can be said back, when the preferred record cannot.
fn asked_other(a: &Ask, w: &Want, word: Recall) -> Option<(Recall, String, Option<u64>)> {
    let mut cue = cue_of(a, w);
    cue.preferred = None;
    let certainty = if word == Recall::Think { Certainty::Think } else { Certainty::Sure };
    a.memory.matching(a.me, &cue).into_iter()
        .find_map(|r| repeat_question(r, certainty).map(|t| (word, t, Some(r.fp))))
}

/// What a question about one happening is answered with: how sure, and the line.
pub(super) fn single(a: &Ask, w: &Want, fact: &mut Option<SpeechPlan>, source: &mut Option<u64>, trace: crate::trace::Cell<'_>) -> Option<(Recall, String, Option<u64>)> {
    let f = recall(a, w, trace);
    if matches!(w.shape, Shape::Encounter(_)) && f.mem.is_none() {
        // Acquaintance may still be known, but cannot date a meeting.
        w.time?;
        return Some((Recall::Nothing, crate::speech::default_tongue().recalled(Recall::Nothing, "", None), None));
    }
    let now = when_of(a.now);
    let when = f.mem.as_ref().map(|r| crate::speech::default_tongue().when_said(now.day, now.minute, r.day, r.first, r.clarity));
    let coins = f.mem.as_ref().map_or(0, |r| memory::amounts(&r.msg).1);
    let text = match (w.assert, w.wants, &f.mem) {
        (true, _, _) => crate::speech::default_tongue().confirmed(f.word).to_string(),
        (_, Wants::Whether, rec) => {
            let event = match (rec, w.shape, f.word) {
                (Some(r), Shape::Trade, Recall::Sure | Recall::Think) => {
                    if w.event == "Pay" { Some(payment_plan(w.by_me, coins)) }
                    else { remembered_event(a, &r.msg, r.day) }
                }
                _ => None,
            };
            let detail = event.as_ref().and_then(worded).or_else(|| {
                if event.is_none() || w.event != "Pay" { return None; }
                let who = if w.by_me { "You paid me" } else { "I paid you" };
                Some(format!("{who} {}.", coins_said(coins)))
            });
            if detail.is_some() { *fact = event; }
            crate::speech::default_tongue().recalled(f.word, when.unwrap_or(""), detail.as_deref())
        }
        (_, Wants::When, _) => crate::speech::default_tongue().recalled_when(f.word, when.unwrap_or("")),
        (_, Wants::Where, rec) => {
            let said = rec.as_ref().and_then(|r| memory::place_of(&r.msg)).and_then(|l| place_said(a, l));
            match said {
                Some(place) => crate::speech::default_tongue().recalled_where(f.word, &place, when.unwrap_or("")),
                None => crate::speech::default_tongue().recalled_when(f.word, when.unwrap_or("")),
            }
        }
        (_, Wants::How, _) => {
            if w.event == "Pay" && matches!(f.word, Recall::Sure | Recall::Think) {
                *fact = Some(payment_plan(w.by_me, coins));
            }
            how_much(f.word, coins)
        }
        // "What did we talk about?", "What did I just say?": the asker's own lines, said back.
        (_, Wants::What, _) if w.shape == Shape::Together && w.event == "Talk" => return lines_back(a, w, Kept::Talk, crate::reply::PARTS, source, trace),
        (_, Wants::What, _) if w.shape == Shape::Line && matches!(w.event, "Tell" | "Say" | "Promise") => {
            let kept = match w.event { "Tell" => Kept::Told, "Promise" => Kept::Promised, _ => Kept::Talk };
            let many = w.event != "Promise" && (w.time.is_some() || !w.mentions.is_empty());
            return lines_back(a, w, kept, if many { crate::reply::PARTS } else { 1 }, source, trace);
        }
        (_, Wants::What, Some(r)) if matches!(f.word, Recall::Sure | Recall::Think) => {
            let age_question = asked_about_listener_age(
                Pair { me: a.me, asker: a.asker, resolve: &|name| resolve_name(a.g.sim.world(), name) },
                &r.msg,
            );
            let (plan, said) = if age_question {
                (None, "You asked me how old I am.".to_string())
            } else {
                let plan = if w.shape == Shape::Trade {
                    match w.event {
                        "Buy" => remembered_event(a, &as_purchase(&r.msg)?, r.day)?,
                        _ => remembered_event(a, &r.msg, r.day)?,
                    }
                } else {
                    match topic_plan(r, w.event) {
                        Some(plan) => plan,
                        None if w.event == "Ask" => return question_line(r, f.word).or_else(|| asked_other(a, w, f.word)),
                        None => return None,
                    }
                };
                (Some(plan.clone()), worded(&plan)?)
            };
            *fact = plan;
            *source = Some(r.fp);
            if f.word == Recall::Think { format!("I think {}", lower(&said)) } else { said }
        }
        (_, Wants::What, None) if w.shape == Shape::Line && w.event == "Ask" => "You have not asked me anything yet.".to_string(),
        (_, Wants::What, _) => crate::speech::default_tongue().recalled_when(Recall::No, ""),
        (_, Wants::Who, _) => crate::speech::default_tongue().recalled_who(Recall::No, &[], ""),
    };
    let question = match (&f.mem, w.shape, w.event, w.wants, f.word) {
        (Some(r), Shape::Line, "Ask", Wants::What | Wants::Whether | Wants::When, Recall::Sure | Recall::Think) => Some(r.fp),
        _ => None,
    };
    Some((f.word, text, question))
}

/// Statements at one minute have no stable turn order. Never break a tie between distinct names by fingerprint.
pub(super) fn spoken_name<'a>(me: PersonId, asker: PersonId, first: bool, recs: &[&'a memory::Mem]) -> Option<(&'a memory::Mem, &'a str)> {
    let claims = recs.iter().copied().filter_map(|r| {
        let m = &r.msg;
        if r.kind != Kind::Move || r.ev != memory::Ev::Heard || m.act != MAct::Assert
            || m.speaker != Ent::Person(asker.0) || m.addressee != Ent::Person(me.0)
            || m.source != lingua::mcl::Source::None || m.certainty != lingua::mcl::Certainty::Sure {
            return None;
        }
        let Ent::Name(i) = name_quality(m, m.nodes.first()?, asker, lingua::mcl::Tense::Now)? else { return None };
        let name = m.names.get(usize::from(*i))?.trim();
        (!name.is_empty()).then_some(((r.day, if first { r.first } else { r.last }), r, name))
    });
    let (at, record, name) = if first {
        claims.clone().min_by_key(|c| c.0)?
    } else {
        claims.clone().max_by_key(|c| c.0)?
    };
    if claims.into_iter().any(|(t, _, other)| t == at && !other.eq_ignore_ascii_case(name)) {
        return None;
    }
    Some((record, name))
}

/// Which of the asker's lines are said back.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kept {
    Talk,
    Told,
    Promised,
}

/// The lines of the asker this resident keeps, said back: newest first, at most `limit`.
fn lines_back(a: &Ask, w: &Want, kept: Kept, limit: usize, source: &mut Option<u64>, trace: crate::trace::Cell<'_>) -> Option<(Recall, String, Option<u64>)> {
    let mut cue = cue_of(a, w);
    cue.kinds = vec![memory::Kind::Move];
    cue.ev = Some(memory::Ev::Heard);
    cue.other = Some(a.asker);
    cue.talk_pair = None;
    cue.verb = None;
    cue.before = None;
    cue.preferred = None;
    use crate::trace::{observe_recall as record, RecallEvent::*};
    record(trace, || cue_event(&cue, "lines-back"));
    let mut recs = if trace.is_none() {
        a.memory.matching(a.me, &cue)
    } else {
        a.memory.matching_observed(a.me, &cue, |m, why| {
            record(trace, || match why {
                Some(why) => Reason(why),
                None => candidate(a, m, None),
            });
        })
    };
    if w.shape == Shape::QuotedName {
        if let Some((r, name)) = spoken_name(a.me, a.asker, w.first, &recs) {
            let word = memory::recall_word(r.clarity, 1);
            if matches!(word, Recall::Sure | Recall::Think) {
                *source = Some(r.fp);
                record(trace, || Selected { route: "quoted-name", fp: r.fp });
                let lead = if word == Recall::Think { "I think you" } else { "You" };
                return Some((word, format!("{lead} said your name was {name}."), None));
            }
        }
        record(trace, || Reason("no-clear-quoted-name"));
        return Some((Recall::Nothing, crate::speech::default_tongue().recalled(Recall::Nothing, "", None), None));
    }
    if limit == 1 {
        let first = if kept == Kept::Talk { a.last_heard } else { a.last_told };
        if let Some(i) = first.and_then(|fp| recs.iter().position(|r| r.fp == fp)) {
            let r = recs.remove(i);
            recs.insert(0, r);
        }
    }
    let mut said: Vec<String> = Vec::new();
    for r in recs {
        if said.len() == limit {
            break;
        }
        let text = match (r.msg.act, kept) {
            (MAct::Promise, _) => promised_back(a, r).as_ref().and_then(worded),
            (MAct::Assert, Kept::Talk | Kept::Told) => told_back(a, r).as_ref().and_then(worded),
            (MAct::AskIf | MAct::AskWh | MAct::Request, Kept::Talk) => topic_plan(r, "Ask").as_ref().and_then(worded).or_else(|| repeat_question(r, Certainty::Sure)),
            _ => None,
        };
        if let Some(text) = text {
            if !said.contains(&text) {
                if said.is_empty() {
                    *source = Some(r.fp);
                }
                record(trace, || if attributed(a, r) {
                    Selected { route: "lines-back", fp: r.fp }
                } else { Reason("selected-speaker-mismatch") });
                said.push(text);
            } else {
                record(trace, || Reason("duplicate"));
            }
        } else {
            record(trace, || match (r.msg.act, kept) {
                (MAct::Promise, _) | (MAct::Assert, Kept::Talk | Kept::Told) |
                (MAct::AskIf | MAct::AskWh | MAct::Request, Kept::Talk) => Reason("unwordable"),
                _ => Reason("act"),
            });
        }
    }
    match (said.is_empty(), kept) {
        (false, _) => Some((Recall::Sure, said.join(" "), None)),
        (true, Kept::Talk) => Some((Recall::Nothing, crate::speech::default_tongue().recalled_when(Recall::No, ""), None)),
        (true, _) => None,
    }
}

/// The reason of a decision as the composer says it, from the point of view of the one who decided ("I do not know you.").
pub(super) fn reason_said(a: &Ask, why: &Message) -> Option<String> {
    let plan = remembered_event(a, why, a.now.day() as u32)?;
    worded(&plan)
}

/// "Because " and the reason, its first letter small unless it begins with "I" or a name.
pub(super) fn because_said(reason: &str, why: &Message) -> String {
    let keeps = reason.starts_with("I ") || reason.starts_with("I'") || why.names.iter().any(|n| reason.starts_with(n.as_str()));
    if keeps { format!("Because {reason}") } else { format!("Because {}", lower(reason)) }
}

/// "Why did you refuse?", "Why won't you tell me?", "Why did you say that?", "Why?": the reason of the last decision this
/// resident made toward the asker in this talk, said from the record; with none held, "Why what?" (docs/lingua.md 22.16).
/// A line that is not such a question gives none, and neither does a decision whose reason the composer cannot say.
pub(super) fn why_answer(a: &Ask, m: &Message) -> Option<(SpeechPlan, Line)> {
    if m.act != MAct::AskWh {
        return None;
    }
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let has = |role: Role, is: &dyn Fn(&Ent) -> bool| roles.iter().any(|(r, id)| *r == role && matches!(node(m, *id), Some(Node::En(e)) if is(e)));
    let by_me = has(Role::Agent, &|e| *e == Ent::Addressee || *e == Ent::Person(a.me.0));
    if !by_me || !has(Role::Cause, &|e| *e == Ent::Asked) || !matches!(legend::name_of(*concept), "Refuse" | "Tell" | "Say") {
        return None;
    }
    let since = a.since.map(when_of);
    let cue = Cue { kinds: vec![Kind::Decision], other: Some(a.asker), ..Cue::default() };
    let last = a.memory.matching(a.me, &cue).into_iter().find(|r| since.is_none_or(|s| (r.day, r.last) >= (s.day, s.minute)));
    let reg = a.reg;
    Some(match last {
        Some(r) => {
            let why = r.why.as_ref()?;
            let reason = reason_said(a, why)?;
            let plan = Say::bare(Act::Assert).certainty(Certainty::Sure).register(reg).said();
            (plan, Line { text: because_said(&reason, why), question: None, basis: crate::basis::Basis::Mem(r.fp) })
        }
        // The resident has just said something: it has no reason to give for it, and says so.
        None if a.said => {
            use lingua::response::Response as R;
            (R::NoReason.plan(reg), Line { text: R::NoReason.words(), question: None, basis: crate::basis::Basis::Formula })
        }
        None => {
            let plan = crate::answers::nonanswer::not_known(None, reg);
            (plan, Line { text: "Why what?".to_string(), question: None, basis: crate::basis::Basis::Inferred("nothing-held") })
        }
    })
}

/// Resolve the memory once for the act, the words and the record they refer to.
pub fn answer(a: &Ask, m: &Message) -> Option<(SpeechPlan, Line)> {
    answer_observed(a, m, None)
}

pub(crate) fn answer_observed(a: &Ask, m: &Message, trace: crate::trace::Cell<'_>) -> Option<(SpeechPlan, Line)> {
    if a.basis {
        if let Some(found) = why_answer(a, m) {
            return Some(found);
        }
    }
    let world = a.g.sim.world();
    let mut w = query(world, a.me, a.asker, m)?;
    if w.shape == Shape::Trade {
        // A resolved “it” names a stack. Trade memory retains its kind,
        // never the physical stack id. A missing stack cannot match all.
        if let Some(Node::En(Ent::Thing(id))) = role_node(m, Role::Theme) {
            let kind = a.g.living?.things.get(world::things::ThingId(*id))?.kind;
            w.mentions.push(crate::reply::concept_of(kind)?.mcl());
        }
    }
    let reg = a.reg;
    let yes_no = matches!(m.act, MAct::AskIf | MAct::Assert);
    let mut fact = None;
    let mut source = None;
    let (word, text, question) = match w.shape {
        Shape::Owe => {
            let owed = owed(a);
            let plan = if owed == 0 { Say::bare(Act::Refuse).register(reg).said() } else { Say::bare(Act::Accept).certainty(Certainty::Sure).register(reg).said() };
            return Some((plan, Line { text: owe_said(owed), question: None, basis: Default::default() }));
        }
        Shape::Often(at) => {
            let l = at.or_else(|| a.g.stands.iter().find(|s| s.who == a.me).and_then(|s| s.place).map(|p| p.0))?;
            let days = days_seen(a, l).max(habit_days(a, l));
            let text = crate::speech::default_tongue().often_said(m.act == MAct::AskIf, days, 7);
            let plan = match (m.act, days) {
                (MAct::AskIf, 0 | 1) => Say::bare(Act::Refuse).register(reg).said(),
                (MAct::AskIf, _) => Say::bare(Act::Accept).certainty(Certainty::Sure).register(reg).said(),
                _ => Say::bare(Act::Assert).certainty(Certainty::Sure).register(reg).said(),
            };
            return Some((plan, Line { text, question: None, basis: Default::default() }));
        }
        Shape::Crowd(kind) => {
            let (word, text) = crowd(a, &w, kind);
            (word, text, None)
        }
        Shape::QuotedName => lines_back(a, &w, Kept::Told, 1, &mut source, trace)?,
        Shape::SeenBy => (Recall::Nothing, crate::speech::default_tongue().confirmed(Recall::Nothing).to_string(), None),
        _ => single(a, &w, &mut fact, &mut source, trace)?,
    };
    let certainty = match word {
        Recall::Sure => Certainty::Sure,
        Recall::Think => Certainty::Think,
        Recall::Unsure => Certainty::Guess,
        Recall::No => Certainty::Sure,
        Recall::Nothing => Certainty::DontKnow,
    };
    let plan = if let Some(mut remembered) = fact {
        remembered.certainty = certainty;
        remembered.register = reg;
        // A yes to a past question is still a yes. Only the fact actually
        // stated as its detail belongs to the reply. No new deed is planned.
        if w.wants == Wants::Whether {
            remembered.utt.act = Act::Accept;
        }
        if let Some(m) = remembered.utt.content.as_mut().and_then(|c| c.frame.as_mut()).and_then(|f| f.message.as_mut()) {
            if w.wants == Wants::Whether { m.act = MAct::Accept; }
            m.certainty = if word == Recall::Think { lingua::mcl::Certainty::Think } else { lingua::mcl::Certainty::Sure };
            debug_assert!(m.validate().is_ok());
        }
        remembered
    } else {
        match (yes_no, word) {
            (true, Recall::No) => Say::bare(Act::Refuse).register(reg).said(),
            (_, Recall::No | Recall::Nothing) => crate::answers::nonanswer::not_known(None, reg),
            (true, _) => Say::bare(Act::Accept).certainty(certainty).register(reg).said(),
            _ => Say::bare(Act::Assert).certainty(certainty).register(reg).said(),
        }
    };
    let negative = matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative);
    let text = if negative && word == Recall::No && w.shape == Shape::Trade {
        crate::speech::default_tongue().no_event(w.event, w.by_me, w.mentions.is_empty())
    } else { text };
    // A line said back from a record rests on that record.
    let basis = match (question, source) {
        (Some(fp), _) | (None, Some(fp)) if a.basis => crate::basis::Basis::Mem(fp),
        _ if a.basis && plan.certainty == Certainty::DontKnow => crate::basis::Basis::Inferred("nothing-held"),
        _ => Default::default(),
    };
    Some((plan, Line { text, question, basis }))
}

pub(super) fn lower(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map(|c| c.to_lowercase().chain(cs).collect()).unwrap_or_default()
}
