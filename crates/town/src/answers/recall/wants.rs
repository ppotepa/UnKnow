//! Reading a question into what is wanted (`want`).

use super::*;

/// The question, read; none when it is not one the memory answers.
pub(super) fn want(who: Pair, m: &Message) -> Option<Want> {
    let assert = m.act == MAct::Assert;
    if !matches!(m.act, MAct::AskIf | MAct::AskWh | MAct::Assert) {
        return None;
    }
    let Some(Node::Ev { concept, attrs, .. }) = m.nodes.first() else { return None };
    let event = legend::name_of(*concept);
    if attrs.negative && (m.act != MAct::AskIf || !matches!(event, "Buy" | "Sell" | "Give" | "Lend" | "Pay")) {
        return None;
    }
    // Only the events two people share, said of the two, are taken as statements.
    if assert && !matches!(event, "See" | "Talk" | "Meet" | "Sell" | "Buy" | "Give" | "Pay" | "Be") {
        return None;
    }
    // "Why did you come here?" asks for a reason, which no record of a deed gives.
    if is_asked(role_node(m, Role::Cause)) || is_asked(role_node(m, Role::Purpose)) {
        return None;
    }
    let time_node = role_node(m, Role::Time);
    // A bound ("before yesterday") names no day the records could be asked for: the question is left unresolved.
    if role_node(m, Role::Until).is_some() {
        return None;
    }
    let p = |r: Role| person(who, m, role_node(m, r));
    // "What did I just ask?" reaches the older reader, which leaves out the tense and the one asked: a question of the asker
    // about what they asked ("I" asks, the topic is asked after) is the question of the past all the same.
    let asked_before = event == "Ask"
        && m.act == MAct::AskWh
        && matches!(attrs.tense, None | Some((lingua::mcl::Tense::Now | lingua::mcl::Tense::Past, _)))
        && matches!(role_node(m, Role::Agent), Some(Node::En(Ent::Speaker)))
        && matches!(role_node(m, Role::Recipient), Some(Node::En(Ent::Unknown)))
        && is_asked(role_node(m, Role::Topic));
    // "Have you seen Bran?" asks of the past in the perfect: a done deed is one too.
    let past = asked_before
        || matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _)))
        || matches!(attrs.aspect, Some(lingua::mcl::Aspect::Done | lingua::mcl::Aspect::DoneOngoing));
    match event {
        // "How often do I come here?", "Do I come here often?": the days the asker was seen at this place.
        "Come" if !assert => {
            // "When should I come?" asks for advice, not for the days one came.
            if p(Role::Agent)? != who.asker || attrs.modality != lingua::mcl::Modality::None {
                return None;
            }
            let l = match role_node(m, Role::Goal) {
                Some(Node::En(Ent::Place(l))) => Some(*l),
                Some(Node::En(Ent::Unknown)) => None,
                _ => return None,
            };
            let ok = match (m.act, time_node) {
                (MAct::AskWh, t) => is_asked(t),
                (MAct::AskIf, Some(Node::En(Ent::Desc { concept, .. }))) => legend::name_of(*concept) == "Often",
                _ => false,
            };
            return ok.then(|| plain(Shape::Often(l), "Come", Wants::Whether));
        }
        // "Do I owe you anything?"
        "Owe" if m.act == MAct::AskIf => {
            // the one owed is the patient to the recall reader and the recipient to the clause
            let owed = if role_node(m, Role::Patient).is_some() { Role::Patient } else { Role::Recipient };
            let ok = p(Role::Agent)? == who.asker && p(owed)? == who.me;
            return ok.then(|| plain(Shape::Owe, "Owe", Wants::Whether));
        }
        _ => {}
    }
    if event == "Say" && matches!(role_node(m, Role::Topic), Some(Node::Ev { .. })) {
        let first = matches!(time_node, Some(Node::En(Ent::Desc { concept, count: Some(1), .. }))
            if legend::name_of(*concept) == "Earlier");
        if m.act != MAct::AskWh || attrs.tense != Some((lingua::mcl::Tense::Past, None))
            || attrs.modality != lingua::mcl::Modality::None || (time_node.is_some() && !first)
            || p(Role::Agent)? != who.asker || p(Role::Recipient)? != who.me
            || person_entity(who, m, &m.speaker)? != who.asker || person_entity(who, m, &m.addressee)? != who.me
            || name_quality(m, role_node(m, Role::Topic)?, who.asker, lingua::mcl::Tense::Past)? != &Ent::Asked {
            return None;
        }
        let mut w = plain(Shape::QuotedName, "Say", Wants::What);
        w.mentions.push(legend::concept("Name")?);
        w.first = first;
        return Some(w);
    }
    // "What did I ask you first?": the time says which of them, not a day.
    let first = matches!(event, "Ask" | "Tell")
        && matches!(time_node, Some(Node::En(Ent::Desc { concept, count: Some(1), .. })) if legend::name_of(*concept) == "Earlier");
    let time_node = if first { None } else { time_node };
    let asked_time = is_asked(time_node);
    if assert && asked_time {
        return None;
    }
    let time = if asked_time { None } else { named_time(time_node).ok()? };
    let mut wants = if asked_time { Wants::When } else { Wants::Whether };
    let mut mentions = Vec::new();
    let mut place = None;
    let mut at = None;
    let mut by_me = true;
    let mut stated = None;
    let mut stated_coins = None;
    let shape = match event {
        "See" if past => {
            let agent = p(Role::Agent)?;
            if agent == who.asker {
                // "I saw you at the well this morning.": the holder was seen and keeps no record of it.
                if !assert || p(Role::Theme)? != who.me {
                    return None;
                }
                Shape::SeenBy
            } else if agent != who.me {
                return None;
            } else if is_asked(role_node(m, Role::Theme)) {
                // "Who did you see today?"
                if assert || time.is_none() || role_node(m, Role::Place).is_some() {
                    return None;
                }
                wants = Wants::Who;
                Shape::Crowd(Crowd::Saw)
            } else {
                let theme = p(Role::Theme)?;
                if theme == who.me {
                    return None;
                }
                match role_node(m, Role::Place) {
                    None => {}
                    Some(Node::En(Ent::Desc { concept, .. })) => place = Some(*concept),
                    Some(Node::En(Ent::Place(l))) => at = Some(*l),
                    Some(Node::En(Ent::Asked)) if !asked_time && !assert => wants = Wants::Where,
                    _ => return None,
                }
                Shape::See(theme)
            }
        }
        "Be" if past => match role_node(m, Role::Place) {
            // "Who was at the market this morning?"
            Some(Node::En(Ent::Desc { concept, .. })) if is_asked(role_node(m, Role::Theme)) => {
                if assert || time.is_none() || kind_of(*concept).is_none() {
                    return None;
                }
                place = Some(*concept);
                wants = Wants::Who;
                Shape::Crowd(Crowd::At)
            }
            // "Where was Alta this morning?"
            Some(Node::En(Ent::Asked)) if !assert && !asked_time => {
                let who_is = p(Role::Theme)?;
                if who_is == who.me {
                    return None;
                }
                wants = Wants::Where;
                Shape::See(who_is)
            }
            // "Was I here yesterday?"
            Some(Node::En(Ent::Place(l))) => {
                if p(Role::Theme)? != who.asker {
                    return None;
                }
                at = Some(*l);
                Shape::See(who.asker)
            }
            _ => return None,
        },
        "Meet" if past && m.act == MAct::AskIf && p(Role::Agent)? == who.me
            && matches!(role_node(m, Role::Patient), Some(Node::En(Ent::Name(_)))) => {
            let other = p(Role::Patient)?;
            if other == who.me || other == who.asker || asked_time || role_node(m, Role::Place).is_some() {
                return None;
            }
            Shape::Encounter(other)
        }
        "Talk" | "Meet" | "Quarrel" if past => {
            let a = p(Role::Agent)?;
            // "What did we talk about?" names no recipient: the two of the talk are meant.
            let b = if event == "Talk" && role_node(m, Role::Recipient).is_none() {
                if a == who.me { who.asker } else { who.me }
            } else {
                p(if event == "Talk" { Role::Recipient } else { Role::Patient })?
            };
            if !(a == who.me && b == who.asker || a == who.asker && b == who.me) {
                return None;
            }
            let topic = role_node(m, Role::Topic);
            if event == "Talk" && m.act == MAct::AskWh && is_asked(topic) && !asked_time {
                wants = Wants::What;
            } else {
                concepts(m, topic, &mut mentions);
                if !mentions.is_empty() && wants != Wants::Whether && wants != Wants::When {
                    return None;
                }
            }
            Shape::Together
        }
        "Ask" | "Tell" | "Say" if past => {
            if p(Role::Agent)? != who.asker {
                return None;
            }
            match role_node(m, Role::Recipient) {
                Some(Node::En(Ent::Unknown)) if asked_before => {}
                Some(_) if p(Role::Recipient)? != who.me => return None,
                None if event != "Say" => return None,
                _ => {}
            }
            let topic = role_node(m, Role::Topic);
            if matches!(topic, None | Some(Node::En(Ent::Asked | Ent::Unknown))) {
                // "What did I ask you?", "What did I just say?": the line itself is what is asked.
                if m.act != MAct::AskWh || asked_time {
                    return None;
                }
                wants = Wants::What;
            } else {
                concepts(m, topic, &mut mentions);
                if mentions.is_empty() {
                    return None;
                }
                if m.act == MAct::AskWh && is_asked(role_node(m, Role::Theme)) {
                    wants = Wants::What;
                }
            }
            Shape::Line
        }
        // "What did I promise you?"
        "Promise" if past && m.act == MAct::AskWh => {
            if p(Role::Agent)? != who.asker {
                return None;
            }
            if !(is_asked(role_node(m, Role::Topic)) || is_asked(role_node(m, Role::Theme))) {
                return None;
            }
            wants = Wants::What;
            Shape::Line
        }
        // "Who bought bread today?"
        "Buy" if past && is_asked(role_node(m, Role::Agent)) => {
            if assert || asked_time {
                return None;
            }
            if let Some(source) = role_node(m, Role::Source) {
                if person(who, m, Some(source))? != who.me { return None; }
            }
            let theme = role_node(m, Role::Theme);
            if let Some(Node::En(Ent::Desc { count, .. })) = theme { stated = *count; }
            concepts(m, theme, &mut mentions);
            if mentions.is_empty() {
                return None;
            }
            wants = Wants::Who;
            Shape::Crowd(Crowd::Bought)
        }
        // A payment asked about is past ("How much did I pay?"), never what would be or will be paid.
        "Sell" | "Give" | "Pay" | "Buy" | "Lend" if attrs.modality == lingua::mcl::Modality::None
            && !matches!(attrs.tense, Some((lingua::mcl::Tense::Future, _)))
            && (past || (event == "Pay" && !assert && matches!(role_node(m, Role::Agent), Some(Node::En(Ent::Speaker))))) => {
            let agent = p(Role::Agent)?;
            let other_node = role_node(m, if event == "Buy" { Role::Source } else { Role::Recipient });
            // "How much did I pay?", "When did I buy bread?": the other side is not said, and it is the one asked.
            let other = match other_node {
                // "I sold my horse.": told of somebody else, it is news and nothing the two shared
                None if assert => return None,
                None => {
                    if agent == who.asker {
                        who.me
                    } else {
                        who.asker
                    }
                }
                // Pay requires a recipient even in “How much did I pay?”.
                // An optional source explicitly left unknown is different.
                Some(Node::En(Ent::Unknown)) if event == "Pay" && !assert
                    && is_asked(role_node(m, Role::Amount)) && agent == who.asker => who.me,
                n => person(who, m, n)?,
            };
            if !(agent == who.me && other == who.asker || agent == who.asker && other == who.me) {
                return None;
            }
            // A sale is one thing seen from both sides: the seller keeps `did`, the buyer `got` (and one who pays, `got`).
            by_me = (agent == who.me) != matches!(event, "Buy" | "Pay");
            if let Some(Node::Nu { n, coins: true }) = role_node(m, Role::Amount) {
                stated_coins = Some(*n);
            }
            if event == "Pay" {
                if is_asked(role_node(m, Role::Amount)) {
                    if m.act != MAct::AskWh || asked_time {
                        return None;
                    }
                    wants = Wants::How;
                }
            } else if is_asked(role_node(m, Role::Theme)) {
                // "What did I buy from you?"
                if m.act != MAct::AskWh || asked_time || event == "Give" {
                    return None;
                }
                wants = Wants::What;
            } else {
                let theme = role_node(m, Role::Theme);
                // The indefinite object of "Did I buy anything?" ranges over
                // this pair's sales. An absent, unbound or named object is
                // not an invitation to erase a condition on an event.
                let any_item = event == "Buy" && !assert && matches!(theme,
                    Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false }))
                    if legend::name_of(*concept) == "Thing" && qualities.is_empty());
                if !any_item {
                    concepts(m, theme, &mut mentions);
                }
                if mentions.is_empty() && !any_item && !matches!(theme, Some(Node::En(Ent::Thing(_)))) {
                    return None;
                }
                if let Some(Node::En(Ent::Desc { count, .. })) = theme {
                    stated = *count;
                }
            }
            Shape::Trade
        }
        "Remember" if m.act == MAct::AskIf => {
            if p(Role::Agent)? != who.me {
                return None;
            }
            Shape::Remember(p(Role::Topic)?)
        }
        _ => return None,
    };
    Some(Want { shape, event: static_name(*concept), wants, time, mentions, place, at, by_me, assert, stated, stated_coins, first })
}

/// A name belongs to the speaker of this statement. A name elsewhere in the graph is not enough.
pub(super) fn name_quality<'a>(m: &'a Message, event: &'a Node, speaker: PersonId, tense: lingua::mcl::Tense) -> Option<&'a Ent> {
    let Node::Ev { concept, roles, attrs } = event else { return None };
    if legend::name_of(*concept) != "Be" || roles.len() != 2 || attrs.negative
        || attrs.tense != Some((tense, None)) || attrs.modality != lingua::mcl::Modality::None {
        return None;
    }
    let at = |r| roles.iter().find(|(role, _)| *role == r).and_then(|(_, id)| node(m, *id));
    let Node::En(Ent::Desc { concept, of: Some(owner), count: None, qualities, .. }) = at(Role::Theme)? else { return None };
    if legend::name_of(*concept) != "Name" || !qualities.is_empty() {
        return None;
    }
    match node(m, *owner)? {
        Node::En(Ent::Speaker) => {}
        Node::En(Ent::Person(id)) if *id == speaker.0 => {}
        _ => return None,
    }
    let Node::En(value) = at(Role::Quality)? else { return None };
    Some(value)
}
