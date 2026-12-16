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
    let m = clause_message(c, f)?;
    message_known(&m, cx).then_some(m)
}

/// A message of an operator over the messages of clauses: the operator at the root, a holder first if
/// there is one, then each part's nodes.
fn over(op: Op, holder: Option<Node>, parts: &[&Message], like: &Message) -> Option<Message> {
    let mut nodes = vec![Node::Op { op, args: Vec::new() }];
    let mut args = Vec::new();
    if let Some(h) = holder {
        nodes.push(h);
        args.push(NodeId(1));
    }
    for p in parts {
        let at = nodes.len() as u8;
        args.push(NodeId(at));
        nodes.extend(shifted(p, at));
    }
    nodes[0] = Node::Op { op, args };
    let m = one_speaker(Message { nodes, ..like.clone() });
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
    cores.into_iter().find_map(|core| conditional(core, text, cx).or_else(|| attitude(core, text, cx)))
}

/// "If you had come, I would have stayed.": the if clause, a comma, the consequence.
pub(super) fn conditional(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    let rest = core.strip_prefix("If ").or_else(|| core.strip_prefix("if "))?;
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
            let Some((kind, tc, tm)) = plan else { continue };
            let (fc, fm) = (frame_with(cg, tc), frame_with(mg, tm));
            let fc = if cg.perfect { Frame { aspect: None, ..fc } } else { fc };
            let fm = if mg.perfect { Frame { aspect: None, ..fm } } else { fm };
            let (Some(mc_msg), Some(cc_msg)) = (part(mc, &fm, cx), part(cc, &fc, cx)) else { continue };
            let Some(m) = over(Op::If(kind), None, &[&cc_msg, &mc_msg], &mc_msg) else { continue };
            if let Some(r) = found(&m, mc, text, &fm) {
                return Some(r);
            }
        }
    }
    None
}

/// "The baker said that you would come.", "I wonder whether the shop is ready.": a holder, the verb,
/// and a clause (the clause is read as the reporting verb left it, then put back a step for a report).
pub(super) fn attitude(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    let words: Vec<&str> = core.trim_end_matches('.').split(' ').collect();
    for (i, w) in words.iter().enumerate() {
        let lw = w.to_lowercase();
        let (op, skip) = match lw.as_str() {
            "said" | "says" => (Op::Says, 1 + usize::from(words.get(i + 1).is_some_and(|n| n.eq_ignore_ascii_case("that")))),
            "wonder" | "wonders" => match words.get(i + 1).map(|n| n.to_lowercase()) {
                Some(n) if n == "whether" || n == "if" => (Op::AsksWhether, 2),
                _ => continue,
            },
            _ => continue,
        };
        if i == 0 {
            return None;
        }
        let holder_words: Vec<String> = words[..i].iter().map(|w| w.to_string()).collect();
        let holder = node_of(&holder_words)?;
        if !matches!(holder, Node::En(_)) {
            return None;
        }
        let rest = words[i + skip..].join(" ");
        for c in simple_clauses(&clauses_text(&rest)) {
            let frames = if op == Op::Says {
                unshifted(&c.group)
            } else {
                frame_of(&c.group).into_iter().collect()
            };
            for f in frames {
                let Some(inner) = part(&c, &f, cx) else { continue };
                let like = Message { act: if op == Op::Says { mcl::Act::Report } else { mcl::Act::Assert }, ..inner.clone() };
                let mut like = like;
                if op == Op::Says {
                    let who = match &holder {
                        Node::En(e @ (Ent::Person(_) | Ent::Record(_) | Ent::Unknown | Ent::Speaker | Ent::Addressee)) => e.clone(),
                        _ => Ent::Unknown,
                    };
                    like.certainty = mcl::Certainty::Heard;
                    like.source = mcl::Source::Told(who);
                }
                let Some(m) = over(op, Some(holder.clone()), &[&inner], &like) else { continue };
                if worded_as(&m, text) {
                    return found_as(m, &c, &f);
                }
            }
        }
        return None;
    }
    None
}

/// A reading of a message whose act is already chosen, kept with the clause's frame.
fn found_as(m: Message, _c: &Clause, f: &Frame) -> Option<Reading> {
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
