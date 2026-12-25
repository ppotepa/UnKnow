//! The direct clause: what a clause takes up, and its fronted and joined forms.

use super::*;
use std::collections::BTreeSet;

/// Every field of a message: two that are equal here are worded alike.
type Parts = (mcl::Act, Ent, Ent, mcl::Certainty, mcl::Source, Vec<Node>, Vec<String>);
use crate::english::analyze::shape::shape;

/// The act a statement of the speaker's own deed is said under (docs/lingua.md 22.14): "I will kill the boar." (the simple
/// future, the speaker the agent of the event) promises it and "I can kill the boar." offers it. A question, a negation, a
/// condition, a report and a quotation (their first node is no event, or the event is negated) are no such act.
pub(in super::super) fn takes_up(m: &Message) -> Option<mcl::Act> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    // Only a deed a posted request or a trade can hold: a perception, a state or a movement ("I can see it.", "I will go
    // home.", "I can help you.") stays a statement. A deed with a price ("I can do it for 15 coins.") is a trade as well.
    let held = matches!(legend::name_of(*concept), "Kill" | "Hunt" | "Cut" | "Bring" | "Build" | "Sell" | "Buy" | "Give" | "Lend" | "Pay" | "Labour")
        || roles.iter().any(|(r, _)| *r == Role::Amount);
    if !held || m.act != mcl::Act::Assert || attrs.negative || attrs.aspect.is_some() {
        return None;
    }
    let agent = roles.iter().find(|(r, _)| *r == Role::Agent)?.1;
    if !matches!(m.nodes.get(usize::from(agent.0)), Some(Node::En(Ent::Speaker))) {
        return None;
    }
    if attrs.modality == Modality::Can && attrs.tense.is_none_or(|t| t.0 == Tense::Now) {
        Some(mcl::Act::Offer)
    } else if attrs.modality == Modality::None && attrs.tense.is_some_and(|t| t.0 == Tense::Future)
        && legend::name_of(*concept) != "Buy" {
        Some(mcl::Act::Promise)
    } else {
        None
    }
}

/// The lines that say the same as `text` with the verb of the clause spelt as the composer spells the event's own verb: a verb
/// of the table that has the event of another by data ("hand" is the event of "give", `languages/en/lexicon/overlay.ron`) is said back
/// with that verb, so "I handed flour to Hera." is the line "I gave flour to Hera." under the same form of the verb.
fn own_verb_lines(m: &Message, c: &Clause, text: &str) -> Vec<String> {
    let Some(Node::Ev { concept, .. }) = m.nodes.first() else { return Vec::new() };
    let Some(own) = super::super::entry::ENTRIES.iter().find(|e| e.cat == Cat::Verb && e.concept == Some(*concept)).map(|e| e.lemma) else { return Vec::new() };
    if own == c.group.lemma {
        return Vec::new();
    }
    let words: Vec<&str> = text.split(' ').collect();
    let mut out: Vec<String> = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let bare = word.trim_matches(|ch: char| !ch.is_alphanumeric());
        for a in analyse(&lower(bare)).into_iter().filter(|a| a.cat == Cat::Verb && a.lemma == c.group.lemma) {
            let Features::Verb(form) = a.features else { continue };
            let plain = verb_form(own, form);
            let mut letters = plain.chars();
            let spelt: String = match letters.next() {
                Some(first) if bare.starts_with(char::is_uppercase) => first.to_uppercase().chain(letters).collect(),
                _ => plain.clone(),
            };
            let mut said = words.clone();
            let line = word.replacen(bare, &spelt, 1);
            said[i] = &line;
            let said = said.join(" ");
            if !out.contains(&said) {
                out.push(said);
            }
        }
    }
    out
}

/// The reading of a message that the composer says as the line, under the first act that does.
pub(super) fn found(m: &Message, c: &Clause, text: &str, f: &Frame) -> Option<Reading> {
    let asks = text.ends_with('?');
    let mut lines: Vec<String> = std::iter::once(text.to_string()).chain(own_verb_lines(m, c, text)).collect();
    // The question as the cut composed it ("Don't you want ..." is "Do you not want ..."), with the line's own end mark.
    if c.question && c.line != text && c.line.ends_with('?') && text.ends_with('?') {
        lines.push(c.line.clone());
    }
    for wordings in lines.iter().map(|l| super::super::worldread::entry_wordings(l)).collect::<Vec<_>>() {
        lines.extend(wordings.iter().cloned());
    }
    // A subject pronoun the message holds as an unknown party is what the composer says as "Someone": the same wording of it.
    let unknown_agent = matches!(m.nodes.first(), Some(Node::Ev { roles, .. })
        if roles.iter().find(|(r, _)| *r == Role::Agent).is_some_and(|(_, id)| matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Unknown)))));
    if unknown_agent {
        let spelt: Vec<String> = lines.iter().filter_map(|l| l.strip_prefix("He ").or_else(|| l.strip_prefix("She ")).map(|rest| format!("Someone {rest}"))).collect();
        lines.extend(spelt);
    }
    for act in takes_up(m).into_iter().chain(ACTS) {
        if asks != matches!(act, mcl::Act::AskIf | mcl::Act::AskWh | mcl::Act::Request | mcl::Act::Clarify) || !act_fits(act, &c.group, c.command, text) {
            continue;
        }
        let cand = Message { act, ..m.clone() };
        // MCL has no "any": a line that says it ("Do you have any bread?") is the message that says the line without it.
        let says = |text: &str| worded_as(&cand, text) || super::super::constructions::with_recipient_after_to(|| worded_as(&cand, text)) || (without_any(text).is_some_and(|t| worded_as(&cand, &t))) || without_no(text).is_some_and(|t| worded_as(&cand, &t));
        if lines.iter().any(|t| says(t)) {
            let event = cand.nodes.iter().find_map(|n| match n {
                Node::Ev { concept, .. } => super::super::adapt::from_legend(*concept),
                _ => None,
            });
            let mut content = Content::new(event.unwrap_or(super::super::Concept::Do));
            content.frame = Some(Frame { message: Some(Box::new(cand)), ..f.clone() });
            let mut old = old_act(act);
            if act == mcl::Act::AskWh {
                // the question word of the line (a message has only the asked role)
                let core = OPENERS.iter().find_map(|o| text.strip_prefix(o)).unwrap_or(text);
                old = super::super::Act::AskWh(match core.split(' ').next().map(lower).as_deref() {
                    Some("who" | "whom") => super::super::Wh::Who,
                    Some("whose") => super::super::Wh::Whose,
                    Some("where") => super::super::Wh::Where,
                    Some("when") => super::super::Wh::When,
                    Some("why") => super::super::Wh::Why,
                    _ => super::super::Wh::What,
                });
            }
            return Some(Reading { utt: super::super::Utterance { act: old, content: Some(content), cue: None }, confidence: 70, certainty: super::super::Certainty::Sure });
        }
    }
    None
}

/// The reading of the line by its words alone, when the composer says it back with them.
pub(super) fn direct(text: &str, cx: &LanguageContext) -> Option<Reading> {
    // "here" is the place of the talk (`cx.here`, docs/lingua.md 19.6). The composer words a place it holds only by an id
    // as "there", so the line is read with "there" for "here" and that place the one last spoken of.
    if let Some(id) = cx.here {
        let lc = lower(text);
        if lc.split(|c: char| !c.is_alphabetic()).any(|w| w == "here") {
            let mut there = String::with_capacity(text.len() + 1);
            let mut word = String::new();
            let flush = |word: &mut String, out: &mut String| {
                out.push_str(&if word.eq_ignore_ascii_case("here") { word.replace("here", "there").replace("Here", "There") } else { std::mem::take(word) });
                word.clear();
            };
            for ch in text.chars() {
                if ch.is_alphabetic() {
                    word.push(ch);
                } else {
                    flush(&mut word, &mut there);
                    there.push(ch);
                }
            }
            flush(&mut word, &mut there);
            let mut at = cx.clone();
            at.here = None;
            // "here" is said of this place, whatever other one was spoken of
            at.mentions.retain(|m| m.kind != super::super::reference::Kind::Place);
            at.mentions.insert(0, super::super::reference::Mention { kind: super::super::reference::Kind::Place, concept: crate::concepts::Concept::Place, name: None, id: Some(id), coins: None, plural: false, said: None, quality: None, ago: 0 });
            return direct_text(&there, &at);
        }
    }
    direct_text(text, cx)
}

pub(super) fn direct_text(text: &str, cx: &LanguageContext) -> Option<Reading> {
    // "I have no bread." is read as "I don't have bread." and said back either way (`found`)
    let negated = without_no(text);
    let mut cores: Vec<&str> = vec![text];
    if let Some(n) = negated.as_deref() {
        cores.push(n);
    }
    for o in OPENERS {
        if let Some(rest) = text.strip_prefix(o) {
            cores.push(rest);
        }
    }
    for core in cores {
        for c in simple_clauses(core) {
            for f in frames_of(&c.group) {
                let Some(m) = clause_message(&c, &f, cx) else { continue };
                if !message_known(&m, cx) {
                    continue;
                }
                if let Some(r) = shape!("frame/direct_clause", found(&m, &c, text, &f)) {
                    return Some(r);
                }
            }
        }
        if let Some(r) = shape!("frame/wh_fronted", wh_fronted(core, text, cx)) {
            return Some(r);
        }
        if let Some(r) = shape!("frame/direct_joined", direct_joined(core, text, cx)) {
            return Some(r);
        }
    }
    None
}

/// The roles a fronted question word may ask for, the likeliest first.
pub(in super::super) fn fronted_roles(wh: &str) -> &'static [Role] {
    match wh {
        "where" => &[Role::Place, Role::Goal, Role::Source],
        "when" => &[Role::Time],
        "why" => &[Role::Cause],
        "what" => &[Role::Theme, Role::Patient, Role::Topic],
        "who" | "whom" => &[Role::Patient, Role::Recipient, Role::Theme],
        _ => &[],
    }
}

/// "Where can I find the smith?", "What do you want?": the question word fronted before the subject, read as the
/// clause without it with that role asked, when the composer says the question back as the line.
pub(super) fn wh_fronted(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    if !core.ends_with('?') {
        return None;
    }
    for c in simple_clauses(core) {
        if !c.question || c.before.len() < 2 {
            continue;
        }
        // "How often do I come here?": the time asked of a habit (docs/lingua.md 19.6)
        if lower(&c.before[0]) == "how" && lower(&c.before[1]) == "often" && c.before.len() > 2 {
            let inner = Clause { before: c.before[2..].to_vec(), ..c.clone() };
            for f in frames_of(&c.group) {
                let Some(open) = clause_message_open(&inner, &f, cx) else { continue };
                let Some(mut m) = b2::with_asked(&open, Role::Time) else { continue };
                if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
                    attrs.aspect = Some(Aspect::Habit);
                }
                if !message_known(&m, cx) || m.validate().is_err() {
                    continue;
                }
                if let Some(r) = found(&m, &c, text, &f) {
                    return Some(r);
                }
            }
        }
        let roles = fronted_roles(&lower(&c.before[0]));
        if roles.is_empty() {
            continue;
        }
        // "Who is the baker?": the question word is the subject and the rest its complement
        if c.group.lemma == "be" && matches!(lower(&c.before[0]).as_str(), "who" | "what") {
            let after: Vec<String> = c.before[1..].iter().chain(c.after.iter()).cloned().collect();
            let mut tries: Vec<Clause> = Vec::new();
            // "What is a hunter?": a kind named with an indefinite article is what is asked about, and what it is is the thing asked
            if lower(&c.before[0]) == "what" && c.before.len() == 3 && c.after.is_empty() && c.before.get(1).is_some_and(|w| matches!(lower(w).as_str(), "a" | "an")) {
                tries.push(Clause { before: after.clone(), after: vec![c.before[0].clone()], ..c.clone() });
            }
            tries.push(Clause { before: vec![c.before[0].clone()], after, ..c.clone() });
            for asked in &tries {
                for f in frames_of(&c.group) {
                    if let Some(m) = clause_message(asked, &f, cx).filter(|m| message_known(m, cx)) {
                        if let Some(r) = found(&m, &c, text, &f) {
                            return Some(r);
                        }
                    }
                }
            }
        }
        let inner = Clause { before: c.before[1..].to_vec(), ..c.clone() };
        for f in frames_of(&c.group) {
            let Some(open) = clause_message_open(&inner, &f, cx) else { continue };
            for role in roles {
                let Some(m) = b2::with_asked(&open, *role) else { continue };
                if !message_known(&m, cx) {
                    continue;
                }
                if let Some(r) = found(&m, &c, text, &f) {
                    return Some(r);
                }
            }
        }
    }
    None
}

/// The clauses a segment of a cut line may be: its own words, the link word and the dependents left out.
pub(super) fn seg_clauses(s: &super::super::segment::Segmentation, i: usize) -> Vec<Clause> {
    use super::super::segment::Link;
    let seg = &s.segments[i];
    let skip = match seg.link {
        Link::Subordinate(w) => w.split_whitespace().count().max(1),
        Link::Coordinate(_) | Link::Complement(_) => 1,
        _ => 0,
    };
    // The "and Tom" of "Mira and Tom sell bread" is not the first clause's own, and the second clause, which shares
    // its verb group, does not take the verb and the rest out of it (decision 310).
    let lent: Vec<usize> = s.segments.iter().filter(|d| d.parent == Some(i)).filter_map(|d| d.borrowed_from_parent(seg)).flatten().collect();
    let own: Vec<usize> = (seg.span.start..seg.span.end)
        .filter(|w| !s.segments.iter().enumerate().any(|(j, d)| j != i && d.parent == Some(i) && d.borrowed_from_parent(seg).is_none() && d.span.contains(w)))
        .filter(|w| !lent.contains(w))
        .filter(|w| match seg.link_at {
            Some(f) => !(*w >= f && *w < f + skip),
            None => true,
        })
        .collect();
    let mut out = Vec::new();
    for r in &seg.readings {
        if r.form != Form::Statement {
            continue;
        }
        let before: Vec<String> = own.iter().filter(|w| **w < seg.verb.start).map(|w| s.words[*w].clone()).collect();
        let after: Vec<String> = own.iter().filter(|w| **w >= seg.verb.end).map(|w| s.words[*w].clone()).collect();
        out.push(Clause { line: String::new(), group: r.group.clone(), question: false, command: false, before, after });
    }
    out
}

/// A message of a clause alone, with its nodes put behind `base` others.
pub(in super::super) fn shifted(m: &Message, base: u8) -> Vec<Node> {
    crate::mcl::graft::rebase(m, base, 0)
}

/// As [`shifted`], the names put behind `noff` others.
#[allow(dead_code)] // `frame.rs` still imports it; `mcl::graft::rebase` is the one implementation
pub(super) fn shifted_n(m: &Message, base: u8, noff: u8) -> Vec<Node> {
    crate::mcl::graft::rebase(m, base, noff)
}

/// A line of two clauses joined by and, or, because, so that, before, after or while.
pub(super) fn direct_joined(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    use super::super::segment::Link;
    let toks = tokenize(core);
    let words: Vec<String> = toks.iter().map(|t| if t.cap { t.orig.clone() } else { t.t.clone() }).collect();
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    for s in segment(&refs) {
        if s.segments.len() != 2 || s.segments.iter().any(|g| g.span.start != 0 && g.span.end != s.words.len() && g.parent.is_none()) {
            continue;
        }
        let Some(r) = s.segments.iter().position(|g| g.parent.is_none() && g.link == Link::Root) else { continue };
        let c = 1 - r;
        if s.segments[c].parent != Some(r) {
            continue;
        }
        let op = match s.segments[c].link {
            Link::Coordinate("and") => Op::And,
            Link::Coordinate("or") => Op::Or,
            Link::Subordinate("because") => Op::Because,
            Link::Subordinate("so that") => Op::SoThat,
            Link::Subordinate("before") => Op::Before,
            Link::Subordinate("after") => Op::After,
            Link::Subordinate("while") => Op::While,
            _ => continue,
        };
        for main in seg_clauses(&s, r) {
            // The joins no wording of which is the line. Whether one is depends on the message and the main clause, not on
            // the frame it was made with, and many frames and orders give the same message.
            let mut refused: BTreeSet<Parts> = BTreeSet::new();
            for fm in joined_frames(&main.group) {
                let Some(mm) = clause_message(&main, &fm, cx).filter(|m| m.names.is_empty()) else { continue };
                for sub in seg_clauses(&s, c) {
                    for fs in joined_frames(&sub.group) {
                        let Some(ms) = clause_message(&sub, &fs, cx).filter(|m| m.names.is_empty()) else { continue };
                        // the composer puts the clauses in its own order (a negated one after the others): both orders
                        for swap in [false, true] {
                            let (first, second) = if swap { (&ms, &mm) } else { (&mm, &ms) };
                            // the entities of the clauses as they are (each its own node: "you ... from you"), then
                            // the speaker and the addressee as one node each: the one checked join of `mcl::graft`
                            for share in [false, true] {
                                let spec = crate::mcl::graft::Graft { op, holder: None, holder_names: Vec::new(), parts: &[first, second],
                                    header: crate::mcl::graft::Header::Like(&mm), intern: false, one_speaker: share };
                                let Ok(m) = crate::mcl::graft::graft(&spec) else { continue };
                                if !message_known(&m, cx) {
                                    continue;
                                }
                                let parts = (m.act, m.speaker.clone(), m.addressee.clone(), m.certainty, m.source.clone(), m.nodes.clone(), m.names.clone());
                                if refused.contains(&parts) {
                                    continue;
                                }
                                if let Some(r) = found(&m, &main, text, &fm) {
                                    return Some(r);
                                }
                                refused.insert(parts);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}
