//! B2 constructions read by their words (packet 6L1): the if clause in front of its consequence (open,
//! unlikely, counterfactual and the mixed conditional), reported speech with its backshift
//! ("The baker said that you would come."), and an attitude that wonders ("I wonder whether ...").
//!
//! Like the rest of [`super`], a line is cut by its words, each clause is read as a simple clause, and
//! a reading stands only when the composer, saying the message read, says the line again.

use super::*;

/// The line's clause texts, each ended with a full stop, for the simple-clause reader.
fn clauses_text(part: &str) -> String {
    format!("{}.", part.trim().trim_end_matches(['.', ',']))
}

/// The frame of a clause group with its own tense put aside: no perfect or modal, the tense the
/// construction gives it. The aspect stays when the group is progressive.
fn frame_with(g: &VerbGroup, tense: Option<Tense>) -> Frame {
    let aspect = if g.progressive { Some(Aspect::Ongoing) } else { None };
    let tense = match (tense, aspect) {
        (None, Some(_)) => Some(Tense::Now),
        (t, _) => t,
    };
    Frame { tense, aspect, modality: Modality::None, act: None, message: None }
}

/// The frames a clause under a backshift may have meant: the present ("was" for "is"), the future
/// ("would"), a modal one step back ("could"), a past perfect for a past.
fn unshifted(g: &VerbGroup) -> Vec<Frame> {
    let mut out = Vec::new();
    match g.modal {
        Some(Modal::Would) if !g.perfect => out.push(frame_with(g, Some(Tense::Future))),
        Some(Modal::Could | Modal::Might) => {
            if let Some(f) = frame_of(g) {
                out.push(Frame { tense: f.tense.or(Some(Tense::Now)), ..f });
            }
        }
        Some(_) => {}
        None => {
            if g.perfect && g.tense == PTense::Past {
                out.push(Frame { aspect: Some(Aspect::Done), ..frame_with(g, Some(Tense::Past)) });
            } else if g.tense == PTense::Past && !g.perfect {
                out.push(frame_with(g, None));
                out.push(frame_with(g, Some(Tense::Past)));
            } else if g.tense == PTense::Present && !g.perfect {
                out.push(frame_with(g, None));
            }
        }
    }
    out
}

/// A clause group's message under a frame, or none.
fn part(c: &Clause, f: &Frame, cx: &LanguageContext) -> Option<Message> {
    let m = clause_message(c, f, cx)?;
    message_known(&m, cx).then_some(m)
}

/// A message of an operator over the messages of clauses: the operator at the root, a holder first if
/// there is one, then each part's nodes.
pub(in super::super) fn over(op: Op, holder: Option<Node>, parts: &[&Message], like: &Message) -> Option<Message> {
    over_in(op, holder, parts, like, true)
}

/// As [`over`], with the speaker and the addressee kept as one node each or as the clauses had them.
fn over_in(op: Op, holder: Option<Node>, parts: &[&Message], like: &Message, merge: bool) -> Option<Message> {
    over_named(op, holder, Vec::new(), parts, like, merge)
}

/// As [`over_in`], the holder's names first, then each part's, which the parts' name nodes are put behind.
fn over_named(op: Op, holder: Option<Node>, mut names: Vec<String>, parts: &[&Message], like: &Message, merge: bool) -> Option<Message> {
    let mut nodes = vec![Node::Op { op, args: Vec::new() }];
    let mut args = Vec::new();
    if let Some(h) = holder {
        nodes.push(h);
        args.push(NodeId(1));
    }
    for p in parts {
        let at = nodes.len() as u8;
        args.push(NodeId(at));
        nodes.extend(shifted_n(p, at, names.len() as u8));
        names.extend(p.names.iter().cloned());
    }
    nodes[0] = Node::Op { op, args };
    let m = Message { nodes, names, ..like.clone() };
    let m = if merge { one_speaker(m) } else { m.canonical() };
    m.validate().ok().map(|_| m)
}

/// The speaker and the addressee are one node each, however many clauses name them (a message that
/// says "I" twice has one speaker), so that two readings of the same words are the same message.
pub(super) fn one_speaker(mut m: Message) -> Message {
    let mut first: [Option<u8>; 2] = [None, None];
    let mut to: Vec<u8> = (0..m.nodes.len() as u8).collect();
    for (i, n) in m.nodes.iter().enumerate() {
        let k = match n {
            Node::En(Ent::Speaker) => 0,
            Node::En(Ent::Addressee) => 1,
            _ => continue,
        };
        match first[k] {
            None => first[k] = Some(i as u8),
            Some(f) => to[i] = f,
        }
    }
    let at = |id: NodeId| NodeId(to[id.0 as usize]);
    for n in &mut m.nodes {
        match n {
            Node::Ev { roles, .. } => roles.iter_mut().for_each(|(_, id)| *id = at(*id)),
            Node::Op { args, .. } => args.iter_mut().for_each(|id| *id = at(*id)),
            Node::En(Ent::Desc { of: Some(id), .. }) => *id = at(*id),
            _ => {}
        }
    }
    m.canonical()
}

/// The reading of a line as one of these constructions, or none.
pub(super) fn direct(text: &str, cx: &LanguageContext) -> Option<Reading> {
    let mut cores: Vec<&str> = vec![text];
    for o in OPENERS {
        if let Some(rest) = text.strip_prefix(o) {
            cores.push(rest);
        }
    }
    cores.into_iter().find_map(|core| {
        conditional(core, text, cx)
            .or_else(|| attitude(core, text, cx))
            .or_else(|| indirect(core, text, cx))
            .or_else(|| concession(core, text, cx))
            .or_else(|| trailing(core, text, cx))
            .or_else(|| tagged(core, text, cx))
            .or_else(|| causative(core, text, cx))
    })
}

/// "If you had come, I would have stayed.": the if clause, a comma, the consequence.
pub(super) fn conditional(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    // "Unless it rains, we will start tomorrow." (row "unless"): an open if with its condition negated.
    let (rest, unless) = match core.strip_prefix("Unless ").or_else(|| core.strip_prefix("unless ")) {
        Some(r) => (r, true),
        None => (core.strip_prefix("If ").or_else(|| core.strip_prefix("if "))?, false),
    };
    let (cond, main) = rest.split_once(", ")?;
    // In an if clause "'d" is "had": "If you'd come" is "If you had come".
    let cond = cond.replace("'d ", " had ");
    let cond = cond.as_str();
    let cond_cs = simple_clauses(&clauses_text(cond));
    let main_cs = simple_clauses(&clauses_text(main));
    for mc in &main_cs {
        for cc in &cond_cs {
            let (cg, mg) = (&cc.group, &mc.group);
            // The kind, the tense of each clause: by the verb groups, as the composer sets them.
            let plan: Option<(IfKind, Option<Tense>, Option<Tense>)> = match (cg.modal.as_ref(), mg.modal.as_ref()) {
                (None, Some(Modal::Would)) if cg.perfect && mg.perfect => Some((IfKind::Counter, Some(Tense::Past), Some(Tense::Past))),
                (None, Some(Modal::Would)) if cg.perfect => Some((IfKind::Counter, Some(Tense::Past), None)),
                (None, Some(Modal::Would)) if cg.tense == PTense::Past && !mg.perfect => Some((IfKind::Unlikely, Some(Tense::Past), Some(Tense::Future))),
                (None, None) if !cg.perfect && cg.tense == PTense::Present && mg.tense == PTense::Future => Some((IfKind::Open, None, Some(Tense::Future))),
                _ => None,
            };
            let plan = if unless { plan.filter(|p| p.0 == IfKind::Open) } else { plan };
            let Some((kind, tc, tm)) = plan else { continue };
            let (fc, fm) = (frame_with(cg, tc), frame_with(mg, tm));
            let fc = if cg.perfect { Frame { aspect: None, ..fc } } else { fc };
            let fm = if mg.perfect { Frame { aspect: None, ..fm } } else { fm };
            let (Some(mc_msg), Some(cc_msg)) = (part(mc, &fm, cx), part(cc, &fc, cx)) else { continue };
            let cc_msg = if unless { match negated(cc_msg) { Some(m) => m, None => continue } } else { cc_msg };
            let Some(m) = over(Op::If(kind), None, &[&cc_msg, &mc_msg], &mc_msg) else { continue };
            if let Some(r) = found(&m, mc, text, &fm) {
                return Some(r);
            }
        }
    }
    None
}

/// The message with its event negated, or none when the root is not a plain positive event.
fn negated(mut m: Message) -> Option<Message> {
    match m.nodes.first_mut() {
        Some(Node::Ev { attrs, .. }) if !attrs.negative => attrs.negative = true,
        _ => return None,
    }
    Some(m)
}

/// "The baker said that you would come.", "I wonder whether the shop is ready.": a holder, the verb,
/// and a clause (the clause is read as the reporting verb left it, then put back a step for a report).
pub(super) fn attitude(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    if let Some(r) = passive_told(core, text, cx) {
        return Some(r);
    }
    let words: Vec<&str> = core.trim_end_matches('.').split(' ').collect();
    for (i, w) in words.iter().enumerate() {
        let lw = w.to_lowercase();
        let (op, skip) = match lw.as_str() {
            "said" | "says" => (Op::Says, 1 + usize::from(words.get(i + 1).is_some_and(|n| n.eq_ignore_ascii_case("that")))),
            "believe" | "believes" | "believed" => (Op::Believes, 1 + usize::from(words.get(i + 1).is_some_and(|n| n.eq_ignore_ascii_case("that")))),
            "know" | "knows" | "knew" => (Op::Knows, 1 + usize::from(words.get(i + 1).is_some_and(|n| n.eq_ignore_ascii_case("that")))),
            "wonder" | "wonders" => match words.get(i + 1).map(|n| n.to_lowercase()) {
                Some(n) if n == "whether" || n == "if" => (Op::AsksWhether, 2),
                _ => continue,
            },
            // "I want to go home.": the holder wants the event of which it is the agent (6L7; `Say::infinitive`)
            // "I wish I had more coins." (row "wish with the past"): the proposition is one step back
            "wish" | "wishes" => (Op::Wishes, 1),
            "want" | "wants" if words.get(i + 1).is_some_and(|n| n.eq_ignore_ascii_case("to")) => (Op::Wants, 2),
            _ => continue,
        };
        if i == 0 {
            return None;
        }
        let holder_words: Vec<String> = words[..i].iter().map(|w| w.to_string()).collect();
        let mut hnames: Vec<String> = Vec::new();
        let holder = node_of_n(&holder_words, cx, &mut hnames)?;
        if !matches!(holder, Node::En(_)) {
            return None;
        }
        // the event wanted has the holder as its subject: "I want to go home" reads "I go home" inside
        let rest = if op == Op::Wants { format!("{} {}", holder_words.join(" "), words[i + skip..].join(" ")) } else { words[i + skip..].join(" ") };
        for c in simple_clauses(&clauses_text(&rest)) {
            let frames = if op == Op::Says || matches!(op, Op::Believes | Op::Knows | Op::Wishes) {
                let mut v = unshifted(&c.group);
                v.extend(super::joined_frames(&c.group));
                v
            } else {
                frame_of(&c.group).into_iter().collect()
            };
            for f in frames {
                let Some(inner) = part(&c, &f, cx) else { continue };
                let like = Message { act: if op == Op::Says { mcl::Act::Report } else { mcl::Act::Assert }, ..inner.clone() };
                let mut like = like;
                if op == Op::Says {
                    let who = match &holder {
                        Node::En(e @ (Ent::Person(_) | Ent::Record(_) | Ent::Unknown | Ent::Speaker | Ent::Addressee | Ent::Name(_))) => e.clone(),
                        _ => Ent::Unknown,
                    };
                    like.certainty = mcl::Certainty::Heard;
                    like.source = mcl::Source::Told(who);
                }
                if matches!(op, Op::Believes | Op::Knows | Op::Wants | Op::Wishes) {
                    // what the holder holds is said under any act: the line's opening and the act's own words decide
                    for merge in [false, true] {
                        let Some(m) = over_named(op, Some(holder.clone()), hnames.clone(), &[&inner], &like, merge) else { continue };
                        if let Some(r) = super::found(&m, &c, text, &f) {
                            return Some(r);
                        }
                    }
                    continue;
                }
                let Some(m) = over_named(op, Some(holder.clone()), hnames.clone(), &[&inner], &like, true) else { continue };
                if worded_as(&m, text) {
                    return found_as(m, &c, &f);
                }
            }
        }
        return None;
    }
    None
}

/// Two clauses read from two texts, each under its frames, joined by `op` (the second one step back when `back`): the
/// message is accepted only when the composer says it as the line.
fn joined2(op: Op, a: &str, b: &str, back: bool, text: &str, cx: &LanguageContext) -> Option<Reading> {
    for ca in simple_clauses(&clauses_text(a)) {
        for cb in simple_clauses(&clauses_text(b)) {
            let fbs = if back { unshifted(&cb.group) } else { super::joined_frames(&cb.group) };
            for fa in super::joined_frames(&ca.group) {
                for fb in &fbs {
                    let (Some(ma), Some(mb)) = (part(&ca, &fa, cx), part(&cb, fb, cx)) else { continue };
                    let Some(m) = over(op, None, &[&ma, &mb], &ma) else { continue };
                    if let Some(r) = found(&m, &ca, text, &fa) {
                        return Some(r);
                    }
                }
            }
        }
    }
    None
}

/// "Even though it is late, I will work." (row "although"): the fact, a comma, the fact set against it.
fn concession(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    let rest = core.strip_prefix("Even though ").or_else(|| core.strip_prefix("even though "))?;
    let (fact, against) = rest.split_once(", ")?;
    joined2(Op::Although, fact, against, false, text, cx)
}

/// "Take a rope in case the road is wet.", "He talks as if he knew the mayor.", "The road was so wet that we turned back.":
/// a main clause and what follows its joining words (rows "in case", "as if", "so ... that").
fn trailing(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    if let Some((a, b)) = core.split_once(" in case ") {
        if let Some(r) = joined2(Op::InCase, a, b, false, text, cx) {
            return Some(r);
        }
    }
    if let Some((a, b)) = core.split_once(" as if ") {
        if let Some(r) = joined2(Op::AsIf, a, b, true, text, cx) {
            return Some(r);
        }
    }
    if let Some((a, b)) = core.split_once(" that ") {
        if let Some(at) = a.rfind(" so ") {
            let cause = format!("{}{}", &a[..at], &a[at + 3..]);
            if let Some(r) = joined2(Op::Result, &cause, b, false, text, cx) {
                return Some(r);
            }
        }
    }
    None
}

/// "I was told that the inn serves hot meals." (row "passive reporting with told"): the told reading with an
/// unknown teller, as for "X told me that ...".
fn passive_told(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    let rest = ["I was told that ", "I was told ", "We were told that ", "We were told "].iter().find_map(|p| core.strip_prefix(p))?;
    for c in simple_clauses(&clauses_text(rest)) {
        let mut frames = unshifted(&c.group);
        frames.extend(super::joined_frames(&c.group));
        frames.extend(frame_of(&c.group));
        for f in frames {
            let Some(inner) = part(&c, &f, cx) else { continue };
            let m = Message { act: mcl::Act::Report, certainty: mcl::Certainty::Heard, source: mcl::Source::Told(Ent::Unknown), ..inner };
            if m.validate().is_ok() && worded_as(&m, text) {
                return found_as(m, &c, &f);
            }
        }
    }
    None
}

/// "The bridge was built last year, wasn't it?" (row "tag question"): the statement read as it is, with the act asked and the
/// certainty `Guess`; accepted when the composer says that message as the line.
fn tagged(_core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    let body = text.strip_suffix('?')?;
    let (stmt, tag) = body.rsplit_once(", ")?;
    let tw: Vec<&str> = tag.split(' ').collect();
    let pron = |w: &str| matches!(w.to_lowercase().as_str(), "i" | "you" | "he" | "she" | "it" | "we" | "they");
    if !(tw.len() == 2 && pron(tw[1]) || tw.len() == 3 && pron(tw[1]) && tw[2] == "not") {
        return None;
    }
    let r = super::direct(&format!("{stmt}."), cx)?;
    let frame = r.utt.content.as_ref()?.frame.clone()?;
    let mut m = *frame.message.clone()?;
    if m.act != mcl::Act::Assert {
        return None;
    }
    m.act = mcl::Act::AskIf;
    m.certainty = mcl::Certainty::Guess;
    if m.validate().is_ok() && worded_as(&m, text) {
        return found_frame(m, &frame);
    }
    None
}

/// "I had the roof repaired." (row "causative have"): read as the passive "The roof was repaired." under `Causes` of the
/// holder.
fn causative(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    let words: Vec<&str> = core.trim_end_matches('.').split(' ').collect();
    if words.len() < 4 {
        return None;
    }
    let aux = match words[1] {
        "had" => "was",
        "have" | "has" => "is",
        _ => return None,
    };
    let holder_words = vec![words[0].to_string()];
    let mut hnames: Vec<String> = Vec::new();
    let holder = node_of_n(&holder_words, cx, &mut hnames)?;
    if !matches!(holder, Node::En(_)) {
        return None;
    }
    let (np, last) = (words[2..words.len() - 1].join(" "), words[words.len() - 1]);
    let mut chars = np.chars();
    let np: String = chars.next()?.to_uppercase().chain(chars).collect();
    let r = super::direct(&format!("{np} {aux} {last}."), cx)?;
    let frame = r.utt.content.as_ref()?.frame.clone()?;
    let inner = *frame.message.clone()?;
    for merge in [false, true] {
        let Some(m) = over_named(Op::Causes, Some(holder.clone()), hnames.clone(), &[&inner], &inner, merge) else { continue };
        if worded_as(&m, text) {
            return found_frame(m, &frame);
        }
    }
    None
}

/// A reading of a message whose act is already chosen, kept with the clause's frame.
fn found_as(m: Message, _c: &Clause, f: &Frame) -> Option<Reading> {
    found_frame(m, f)
}

/// As [`found_as`], with no clause.
fn found_frame(m: Message, f: &Frame) -> Option<Reading> {
    let act = m.act;
    let event = m.nodes.iter().find_map(|n| match n {
        Node::Ev { concept, .. } => super::super::adapt::from_legend(*concept),
        _ => None,
    });
    let mut content = Content::new(event.unwrap_or(super::super::Concept::Do));
    content.frame = Some(Frame { message: Some(Box::new(m)), ..f.clone() });
    Some(Reading {
        utt: super::super::Utterance { act: old_act(act), content: Some(content), cue: None },
        confidence: 70,
        certainty: super::super::Certainty::Sure,
    })
}

// ----------------------------------------------------------------------- indirect questions

/// What asks softly before an embedded question ("Could you tell me where the inn is?").
const ASKERS: [&str; 6] = ["could you tell me", "can you tell me", "would you tell me", "do you know", "do you remember", "do you happen to know"];

/// The role a question word asks for.
fn asked_role(wh: &str) -> Option<Role> {
    Some(match wh {
        "who" => Role::Agent,
        "what" => Role::Theme,
        "where" => Role::Place,
        "when" => Role::Time,
        _ => return None,
    })
}

/// The event of a message with a role asked: the node of the role, or a new one, is `asked`.
pub(super) fn with_asked(m: &Message, role: Role) -> Option<Message> {
    let mut m = m.clone();
    let Some(Node::Ev { roles, .. }) = m.nodes.first().cloned() else { return None };
    match roles.iter().find(|(r, _)| *r == role) {
        Some((_, id)) => match m.nodes.get(id.0 as usize) {
            Some(Node::En(Ent::Unknown | Ent::Asked)) => m.nodes[id.0 as usize] = Node::En(Ent::Asked),
            _ => return None,
        },
        None => {
            let id = NodeId(m.nodes.len() as u8);
            m.nodes.push(Node::En(Ent::Asked));
            if let Some(Node::Ev { roles, .. }) = m.nodes.first_mut() {
                roles.push((role, id));
            }
        }
    }
    m.act = mcl::Act::AskWh;
    m.validate().ok().map(|_| m)
}

/// "Could you tell me where the inn is?": the question inside, read as the direct question it asks.
pub(super) fn indirect(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    let lower = core.to_lowercase();
    let asker = ASKERS.iter().find(|a| lower.starts_with(&format!("{a} ")))?;
    let rest = core[asker.len() + 1..].trim_end_matches('?').trim();
    let first = rest.split(' ').next()?.to_lowercase();
    let after = rest[first.len()..].trim_start();
    // The inside, as the statement it would be: the same words with the asked part left out.
    let mut candidates: Vec<(String, Option<Role>)> = Vec::new();
    if first == "whether" || first == "if" {
        candidates.push((after.to_string(), None));
    } else if let Some(role) = asked_role(&first) {
        match role {
            Role::Agent => candidates.push((format!("someone {after}"), Some(role))),
            Role::Theme => candidates.push((format!("{after} something"), Some(role))),
            _ => candidates.push((after.to_string(), Some(role))),
        }
    } else if first == "how" || first == "what" {
        return None;
    }
    for (stmt, role) in candidates {
        for c in simple_clauses(&clauses_text(&stmt)) {
            let Some(f) = frame_of(&c.group) else { continue };
            let Some(inner) = clause_message_open(&c, &f, cx).filter(|m| message_known(m, cx)) else { continue };
            let m = match role {
                Some(role) => match with_asked(&inner, role) {
                    Some(m) => m,
                    None => continue,
                },
                None if inner.validate().is_err() => continue,
                None => Message { act: mcl::Act::AskIf, ..inner },
            };
            if m.validate().is_err() {
                continue;
            }
            if worded_as_polite(&m, text) || asker != &"could you tell me" && worded_as(&m, &direct_question_of(&m)) {
                return found_as(one_speaker(m), &c, &f);
            }
        }
    }
    None
}

/// The direct question the message is.
fn direct_question_of(m: &Message) -> String {
    worded(m).unwrap_or_default()
}

/// Whether the polite register says the message as the line.
fn worded_as_polite(m: &Message, text: &str) -> bool {
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &super::super::constructions::nobody };
    [true, false].iter().any(|c| super::super::constructions::say_in(m, &who, Style { contract: *c }, super::super::Register::Polite).ok().as_deref() == Some(text))
}

// ----------------------------------------------------------------------- what a line leaves out

/// Linking words that open a sentence and change nothing of what it says.
const LINKERS: [&str; 6] = ["however", "moreover", "besides", "anyway", "instead", "otherwise"];

/// The line without what MCL does not keep (packet 6L1): a linking word at its head ("However, the
/// bread is dear.") and the stress of "do" ("I do like bread."); what stood out is not kept, the line
/// says the same thing without it, as the cleft does.
pub(super) fn plain_of(text: &str) -> Option<String> {
    let rewritten = synonyms(text);
    let text = rewritten.as_deref().unwrap_or(text);
    let mut words: Vec<String> = text.split(' ').map(str::to_string).collect();
    let mut changed = rewritten.is_some();
    if let Some(first) = words.first() {
        let bare = first.trim_end_matches(',').to_lowercase();
        if LINKERS.contains(&bare.as_str()) && first.ends_with(',') && words.len() > 1 {
            words.remove(0);
            changed = true;
        }
    }
    if !text.ends_with('?') {
        if let Some(i) = words.iter().position(|w| w.eq_ignore_ascii_case("do")) {
            let subject_ok = i > 0 && words[..i].iter().all(|w| !matches!(w.to_lowercase().as_str(), "do" | "not" | "to" | "will" | "would" | "can"));
            let verb_ok = words.get(i + 1).is_some_and(|w| !w.eq_ignore_ascii_case("not") && !w.ends_with(['.', ',']) || w.ends_with('.') && i + 2 == words.len() && false);
            let plural_subject = words[..i].last().is_some_and(|w| matches!(w.to_lowercase().as_str(), "i" | "you" | "we" | "they"));
            if subject_ok && verb_ok && plural_subject {
                words.remove(i);
                changed = true;
            }
        }
    }
    if !changed {
        return None;
    }
    if let Some(first) = words.first_mut() {
        let mut cs = first.chars();
        if let Some(c0) = cs.next() {
            *first = c0.to_uppercase().chain(cs).collect();
        }
    }
    Some(words.join(" "))
}

/// The words of the first letter's case put down where the word is one that is never a name.
fn lower_first(q: &str) -> String {
    let first = q.split(|c: char| !c.is_alphabetic() && c != '\'').next().unwrap_or("");
    let plain = matches!(first, "The" | "There" | "It" | "We" | "You" | "They" | "This" | "That" | "He" | "She" | "My" | "Your" | "Our" | "A" | "An");
    let mut cs = q.chars();
    match cs.next() {
        Some(c) if plain => c.to_lowercase().chain(cs).collect(),
        _ => q.to_string(),
    }
}

/// "Q provided that P." and "Q unless P." as "If P, q." and "Unless P, Q."
fn fronted(text: &str, word: &str, lead: &str) -> Option<String> {
    let body = text.trim_end_matches('.');
    let at = body.find(&format!(" {word} "))?;
    let (q, p) = (&body[..at], &body[at + word.len() + 2..]);
    if q.is_empty() || p.is_empty() || text.ends_with('?') {
        return None;
    }
    Some(format!("{lead} {p}, {}.", lower_first(q)))
}

/// Words that say what MCL says with a word the composer words otherwise (packet 6L1, group a): "provided that" is
/// "if", "as soon as" is "after", "had better" and "be supposed to" are "should", "would rather" is "want to",
/// and an "unless" behind its clause goes in front of it. None when the line has none of them.
fn synonyms(text: &str) -> Option<String> {
    let mut t = text.to_string();
    let mut changed = false;
    for (from, to) in [("Although ", "Even though "), (" although ", " even though "), (" as though ", " as if "), ("Provided that ", "If "), ("As soon as ", "After "), (" as soon as ", " after "), ("'d better ", " should "), (" had better ", " should "), (" am supposed to ", " should "), (" is supposed to ", " should "), (" are supposed to ", " should "), (" was supposed to ", " should "), (" were supposed to ", " should ")] {
        if t.contains(from) {
            t = t.replace(from, to);
            changed = true;
        }
    }
    // "would rather" and "'d rather": "want to", with the verb's own -s for he, she and it.
    for from in [" would rather ", "'d rather "] {
        if let Some(at) = t.find(from) {
            let subject = t[..at].rsplit(' ').next().unwrap_or("").to_lowercase();
            let to = match subject.as_str() {
                "i" | "you" | "we" | "they" => " want to ",
                "he" | "she" | "it" => " wants to ",
                _ => continue,
            };
            t = format!("{}{}{}", &t[..at], to, &t[at + from.len()..]);
            changed = true;
        }
    }
    if let Some(u) = fronted(&t, "provided that", "If").or_else(|| fronted(&t, "unless", "Unless")) {
        t = u;
        changed = true;
    }
    changed.then_some(t)
}
