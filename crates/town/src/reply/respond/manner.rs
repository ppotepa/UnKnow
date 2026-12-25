//! Greetings, thanks, the talk about the talk, decided requests and how the speaker is.

use super::*;

pub(super) fn manner_group(a: &mut Arm) -> Option<Out> {
    let Arm { me, asker, g, now, reg, tr, c, utt, .. } = *a;
    match utt.act {
        Act::Greet => Some(greeted(a)),
        Act::Farewell => Some(farewell_said(a)),
        // "Let's talk about something else.": a change of subject is agreed to.
        _ if tr.organic && a.message.as_ref().is_some_and(proposes_talk) => Some(subject_changed(a)),
        // Organic: thanks is met with "You're welcome", an apology with "No harm done", and "How are you?"
        // is answered from the person's needs and mood.
        Act::Thank if tr.organic => Some(thanked(a)),
        Act::Apologize if tr.organic => Some(apologised(a)),
        _ if tr.organic && a.message.as_ref().is_some_and(|m| crate::slight::classify(m, asker, me) == Some(crate::slight::Kind::Apology)) => Some(apologised(a)),
        // A wish or praise (a class of the language's data, `paraphrase/intents-3.ron`) is thanked, never met with silence.
        Act::Praise if tr.organic => Some(thanked_for_goodwill(a)),
        // "No problem." and "My pleasure." answer the resident's own thanks: nothing more is needed. Said to a resident
        // who has not thanked, they are taken in with a nod (the arm of last resort).
        Act::Accept if tr.organic && tr.again.is_some_and(|p| p.utt.act == Act::Thank) => Some(None),
        Act::AskIf if tr.organic && tr.claimed && a.message.as_ref().is_some_and(answers::talk::asks_truth) => Some(truth_weighed(a)),
        _ if tr.organic && a.message.as_ref().is_some_and(answers::talk::asks_meaning) => Some(meaning_asked(a)),
        Act::Request if tr.organic && a.message.as_ref().is_some_and(answers::requests::asks_silence) => Some(silence_promised(a)),
        Act::AskIf if tr.organic && answers::talk::asks_attention(utt.act, c) => Some(attention_asked(a)),
        Act::AskIf if tr.organic && a.message.as_ref().is_some_and(answers::talk::asks_understood) => Some(understood_asked(a)),
        // Organic: the talk about the talk, "Repeat that.", "Are you sure?": from the last line said (answers/talk.rs).
        _ if tr.organic && answers::talk::asks(utt.act, c) && answers::talk::reply_with(&answers::talk::Ask { me, asker, now, reg, g, again: tr.again }, utt.act, c, tr.ladder).is_some() => Some(talk_about_talk(a)),
        // Organic: requests and commands decided from the state of the one asked, with a reason (answers/requests.rs).
        Act::Request if tr.organic && answers::requests::asks(utt.act, c) => Some(request_decided(a)),
        Act::AskWh(Wh::What)
            if tr.organic && c.is_some_and(|c| c.pred == Concept::Be && c.agent == Arg::Addressee && c.quality.is_some() && c.thing == Arg::None) => Some(how_are_you(a)),
        _ => None,
    }
}

pub(super) fn greeted(a: &mut Arm) -> Out {
    let Arm { me, asker, now, reg, slow, w, utt, tr, player, .. } = *a;
    if w < 25 && !player {
        return None;
    }
    // A visitor's greeting is never met with silence: one unwilling answers it curtly.
    let reg = if w < 25 { Register::Curt } else { reg };
    // A plain greeting is "hello" or "good day", by a draw from who, whom and when.
    let draw = (u64::from(me.0) * 31 + u64::from(asker.0) * 17 + now.0 / 3600) % 2;
    let greet_reg = if reg == Register::Plain && draw == 1 { Register::Polite } else { reg };
    let mut p = plan(Act::Greet, None, Certainty::Sure, greet_reg);
    p.emoji = utt.cue.is_some() && reg == Register::Warm;
    // "How are you?" is for a first meeting; an acquaintance is greeted in one part.
    if !tr.episodes.is_some_and(|e| e.talked_before(me, asker)) {
        asks_after(a, greet_reg);
    }
    Some((p, None, 1 + slow))
}

pub(super) fn farewell_said(a: &mut Arm) -> Out {
    let Arm { reg, slow, .. } = *a;
    let sure = |act, content| plan(act, content, Certainty::Sure, reg);
    Some((sure(Act::Farewell, None), Some(Deed::Leave), 1 + slow))
}

pub(super) fn thanked(a: &mut Arm) -> Out {
    let Arm { reg, slow, .. } = *a;
    Some((welcome(reg), None, 1 + slow))
}

pub(super) fn thanked_for_goodwill(a: &mut Arm) -> Out {
    let Arm { reg, slow, .. } = *a;
    Some((plan(Act::Thank, None, Certainty::Sure, reg), None, 1 + slow))
}

pub(super) fn apologised(a: &mut Arm) -> Out {
    let Arm { reg, slow, .. } = *a;
    Some((forgive(reg), None, 1 + slow))
}

/// The speaker puts forward a talk of another thing.
fn proposes_talk(m: &Message) -> bool {
    m.act == lingua::mcl::Act::Propose && matches!(m.nodes.first(), Some(lingua::mcl::Node::Ev { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Talk")
}

pub(super) fn subject_changed(a: &mut Arm) -> Out {
    let Arm { reg, slow, tr, .. } = *a;
    let words = lingua::response::Response::Agreed;
    if let Some(out) = tr.beside {
        out.borrow_mut().get_or_insert_with(Default::default).words = Some(words.clone());
    }
    resting_on(tr, crate::basis::Basis::Formula);
    Some((words.plan(direct(reg)), None, 1 + slow))
}

/// "Is it true?" of what the visitor told: "I believe you." where the resident holds it for true, else "I doubt it.".
pub(super) fn truth_weighed(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    let words = if answers::sources::believes(me, asker, g) { lingua::response::Response::Believed } else { lingua::response::Response::Doubtful };
    let said = words.plan(direct(reg));
    if let Some(out) = tr.beside {
        out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
    }
    resting_on(tr, crate::basis::Basis::Inferred("doubt"));
    Some((said, None, 2 + slow))
}

/// "What do you mean by that?": what the last line rests on, else the line again.
pub(super) fn meaning_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, .. } = *a;
    let ask = answers::talk::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
    let said = match answers::talk::meant(&ask, tr.said_on.map(|(basis, _)| basis)) {
        Some(said) => said,
        // A greeting says nothing to explain: the news told last, else what the greeting was.
        None if tr.again.is_some_and(|p| p.utt.act == Act::Greet) => tr.news.cloned().or_else(|| answers::weighed::greeted(direct(reg))).unwrap_or_else(|| answers::talk::nothing_said(reg)),
        None => tr.again.cloned().unwrap_or_else(|| answers::talk::nothing_said(reg)),
    };
    resting_on(tr, crate::basis::Basis::Inferred("last-line"));
    Some((said, None, 2 + slow))
}

/// "Don't tell anyone.": "I won't tell." (the claim is marked where the line is heard).
pub(super) fn silence_promised(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    resting_on(tr, crate::basis::Basis::Formula);
    // promised unless the speaker is neither liked nor trusted
    let bond = g.soc.minds.relation(me, asker);
    let said = if bond.liking < 0 && bond.trust < 0 { Say::bare(Act::Refuse) } else { Say::new(Act::Refuse, Concept::Tell).agent(Np::Speaker) };
    let said = said.register(direct(reg)).plan();
    Some((said, None, 1 + slow))
}

pub(super) fn talk_about_talk(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, .. } = *a;
    let ask = answers::talk::Ask { me, asker, now, reg, g, again: tr.again };
    resting_on(tr, crate::basis::Basis::Inferred("last-line"));
    Some((answers::talk::reply_with(&ask, utt.act, c, tr.ladder)?, None, 2 + slow))
}

pub(super) fn request_decided(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, w, c, utt, .. } = *a;
    let ask = answers::requests::Ask { me, asker, now, reg: direct(reg), g, willing: w };
    let (mut said, deed) = answers::requests::reply(&ask, utt.act, c?)?;
    // "Anything else?" after the same thing was told, or after there was nothing more: there is nothing more.
    let nothing = lingua::response::Response::NothingMore.plan(direct(reg));
    let more = c.is_some_and(|c| matches!(c.pred, Concept::Say | Concept::Tell) && matches!(c.thing, Arg::Thing { concept: Concept::Thing, .. }));
    if more && tr.again.is_some_and(|p| p.utt == said.utt || p.utt == nothing.utt) {
        said = nothing;
        if let Some(out) = tr.beside {
            out.borrow_mut().get_or_insert_with(Default::default).words = Some(lingua::response::Response::NothingMore);
        }
    }
    resting_on(tr, crate::basis::Basis::World("request"));
    let why = answers::requests::reason_of(&ask, &said);
    say_why(a, &said, why.as_ref());
    decided_because(tr, why);
    Some((said, deed, 3 + slow))
}

pub(super) fn how_are_you(a: &mut Arm) -> Out {
    let Arm { me, g, now, reg, slow, tr, w, player, .. } = *a;
    if w < 25 && !player {
        return None;
    }
    let reg = if w < 25 { Register::Curt } else { reg };
    resting_on(tr, crate::basis::Basis::SelfModel);
    asks_after(a, direct(reg));
    Some((how_i_am(me, g, now, reg), None, 2 + slow))
}

/// "How are you?" beside the first line of a talk, from one who asks after people and follows the talk.
fn asks_after(a: &Arm, reg: Register) {
    let Arm { me, asker, g, tr, .. } = *a;
    let Some(out) = tr.beside else { return };
    if reg == Register::Curt || tr.again.is_some() || tr.listening.is_some_and(|l| l < 60)
        || !crate::idiolect::bearing_toward(me, asker, g).asks { return; }
    // A greeting's question back is direct: the polite register would ask it through "Could you tell me ...".
    let reg = if reg == Register::Polite { Register::Plain } else { reg };
    let Some(ask) = lingua::mcl::Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Feel agent:n1 quality:n2 t:now a:state | n1 En addressee | n2 En asked")
        .ok().and_then(|m| crate::speech::default_tongue().plan_of(&m, reg)) else { return };
    out.borrow_mut().get_or_insert_with(Default::default).more.push((ask, crate::basis::Basis::Formula));
}

/// The reason said with the refusal by one who explains (`idiolect::Bearing::explains`).
pub(super) fn say_why(a: &Arm, said: &SpeechPlan, why: Option<&Message>) {
    let Arm { me, asker, g, reg, tr, .. } = *a;
    if said.utt.act != Act::Refuse || said.utt.content.as_ref().is_some_and(|c| c.reason.is_some())
        || !crate::idiolect::bearing_toward(me, asker, g).explains { return; }
    let (Some(out), Some(plan)) = (tr.beside, why.and_then(|m| crate::speech::default_tongue().plan_of(m, direct(reg)))) else { return };
    out.borrow_mut().get_or_insert_with(Default::default).more.push((plan, crate::basis::Basis::SelfModel));
}

/// Yes when the line before was followed; no after one that was asked about.
pub(super) fn understood_asked(a: &mut Arm) -> Out {
    let Arm { reg, slow, tr, .. } = *a;
    let lost = tr.again.is_some_and(|p| p.utt.act == Act::Clarify);
    resting_on(tr, crate::basis::Basis::Inferred("listening"));
    let reg = if reg == Register::Curt { Register::Plain } else { reg };
    Some((plan(if lost { Act::Refuse } else { Act::Accept }, None, Certainty::Sure, reg), None, 1 + slow))
}

pub(super) fn attention_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, .. } = *a;
    let ask = answers::talk::Ask { me, asker, now, reg, g, again: tr.again };
    let (said, basis) = answers::talk::attention(&ask, tr.listening);
    resting_on(tr, basis);
    Some((said, None, 1 + slow))
}
