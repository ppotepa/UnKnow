//! The plain and passive clause messages.

use super::*;

/// The message of a clause by the verb's own patterns (see [`clause_message_open`]).
pub(super) fn clause_message_plain(c: &Clause, f: &Frame, cx: &LanguageContext) -> Option<Message> {
    if let Some(m) = passive_message(c, f, cx) {
        return Some(m);
    }
    // A frequency ("often", "every day") and a "here" or "there" before a word of day are read apart from the verb's patterns.
    let (mut peeled, freq) = peel_tail(c);
    // "Can I pay later?": the deed is one to come
    let ahead = f.modality != crate::mcl::Modality::None || f.tense == Some(Tense::Future);
    let later = ahead && peeled.after.last().is_some_and(|w| lower(w) == "later");
    if later {
        peeled.after.pop();
    }
    let c = &peeled;
    let lemma = c.group.lemma;
    let feel = lemma == "be" && c.after.len() == 1 && lower(&c.after[0]) == "well";
    let concept = if feel { legend::concept("Feel")? } else { event_of(lemma).or_else(|| matches!(lemma, "be").then(|| legend::concept("Be")).flatten())? };
    let name = legend::name_of(concept);
    let be = name == "Be";
    let cost = name == "Cost";
    let sig = legend::signature(concept);
    let allowed = |r: Role| matches!(r, Role::Time | Role::Place) || sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
    let mut words: Vec<String> = c.before.clone();
    let ns = words.len();
    words.extend(c.after.iter().cloned());
    // a trailing "there" or "here" is the place of the event, outside the verb's patterns
    let there = c.after.last().is_some_and(|w| matches!(lower(w).as_str(), "there" | "here"));
    // a trailing "until tomorrow" is the time the event lasts to (6L8), outside the verb's patterns too
    let n_after = c.after.len();
    let until = (!there && n_after >= 2 && lower(&c.after[n_after - 2]) == "until" && DAY_WORDS.contains(&lower(&c.after[n_after - 1]).as_str()))
        .then(|| c.after[n_after - 1].clone());
    let feeling = name == "Feel";
    let comps = comps_of(&c.after[..n_after - usize::from(there) - 2 * usize::from(until.is_some())], ns, be || cost || feel || feeling)?;
    let mut r = Roles {
        words: words.clone(),
        cap: vec![false; words.len()],
        mark: Some('.'),
        op: None,
        lemma: Some(lemma.to_string()),
        class: None,
        group: None,
        subject: (ns > 0).then_some(0..ns),
        yes_no: false,
        asked: None,
        filled: Vec::new(),
    };
    r.class = super::super::frames::valency(lemma).map(|v| v.class);
    fill(&mut r, &comps)?;
    if there {
        r.filled.push(Filled { role: RRole::Place, span: words.len() - 1..words.len() });
    }
    let mut names: Vec<String> = Vec::new();
    let mut roles: Vec<(Role, NodeId)> = Vec::new();
    let mut leaves: Vec<Node> = Vec::new();
    let agentive = sig.needs.iter().any(|a| a.contains(&Role::Agent));
    let mut taken: Vec<Role> = Vec::new();
    let filled: Vec<Filled> = r.filled.clone();
    for Filled { role, span } in filled {
        let mut mr = match role {
            RRole::Agent if be || cost || !agentive => Role::Theme,
            RRole::Agent => Role::Agent,
            RRole::Patient => Role::Patient,
            RRole::Theme => Role::Theme,
            RRole::Recipient => Role::Recipient,
            RRole::Source => Role::Source,
            RRole::Goal => Role::Goal,
            RRole::Place => Role::Place,
            RRole::Time => Role::Time,
            RRole::Instrument => Role::Instrument,
            RRole::Cause => Role::Cause,
            RRole::Purpose => Role::Purpose,
            RRole::Amount => Role::Amount,
            RRole::Quality => Role::Quality,
            RRole::Topic => Role::Topic,
            RRole::Side => Role::Side,
            RRole::Beneficiary => Role::Beneficiary,
            RRole::Manner | RRole::Owner => return None,
        };
        let mut holder = None;
        let node = if feel && span.start >= ns { legend::concept("Good").map(|g| Node::En(Ent::Desc { concept: g, count: None, qualities: vec![], of: None, given: false })) } else { node_of_h(&words[span.clone()], cx, &mut names, &mut holder) };
        // "Is something wrong?", "Has anything happened?": of the one spoken of nothing is known; "tell me something" names a thing
        let node = if span.start < ns && span.len() == 1 && matches!(lower(&words[span.start]).as_str(), "something" | "anything" | "someone" | "somebody" | "anyone" | "anybody") { Some(Node::En(Ent::Unknown)) } else { node };
        let is_adj_comp = comps.iter().any(|k| matches!(k, Comps::Adj(s) if *s == span));
        let node = match node {
            Some(n) => n,
            None if is_adj_comp => Node::En(Ent::Desc { concept: adjective_concept(&words[span.start])?, count: None, qualities: vec![], of: None, given: false }),
            None => return None,
        };
        if (be || feel || feeling) && span.start >= ns && !(be && role == RRole::Place) {
            mr = Role::Quality;
        }
        // A word of time ("earlier", "tomorrow") is the time of the event, whatever the verb's patterns made of it.
        // A day of the week ("on Monday") is a time of the message, whatever the verb or the mood.
        let weekday = matches!(&node, Node::En(Ent::Desc { concept, .. }) if matches!(legend::name_of(*concept), "Monday" | "Tuesday" | "Wednesday" | "Thursday" | "Friday" | "Saturday" | "Sunday"));
        if weekday && span.start > 0 && lower(&words[span.start - 1]) == "on" {
            mr = Role::Time;
        } else if matches!(&node, Node::En(Ent::Desc { concept, .. }) if legend::get(*concept).is_some_and(|e| e.class == Class::Time)) && (!be || matches!(lower(&words[span.start]).as_str(), "this" | "last" | "next") || (there && DAY_WORDS.contains(&lower(&words[span.start]).as_str()))) && !c.command {
            mr = Role::Time;
        }
        // "there" is a place, a goal where the verb needs one ("arrive there")
        if span.len() == 1 && matches!(lower(&words[span.start]).as_str(), "there" | "here") && span.start >= ns {
            mr = Role::Place;
        }
        if (cost || name == "Pay") && matches!(node, Node::Nu { .. }) {
            mr = Role::Amount;
        }
        // "I like fish.", "I love this town.": what is liked and is nobody is the thing of the event
        if name == "Like" && mr == Role::Patient && matches!(&node, Node::En(Ent::Desc { concept, .. }) if legend::get(*concept).is_some_and(|e| !matches!(e.class, Class::Person | Class::Trade | Class::Animal | Class::Relation))) {
            mr = Role::Theme;
        }
        // "tomorrow morning" after "be": a second time says no quality of anyone
        if be && mr == Role::Quality && taken.contains(&Role::Time) && matches!(&node, Node::En(Ent::Desc { concept, .. }) if legend::get(*concept).is_some_and(|e| e.class == Class::Time)) {
            return None;
        }
        let open_need = |taken: &[Role]| -> Option<Role> {
            sig.needs.iter().find(|a| !a.iter().any(|r| taken.contains(r))).and_then(|a| a.first().copied())
        };
        if mr == Role::Place {
            // "arrive in the home": the place of an event that needs a goal is its goal
            if let Some(a) = sig.needs.iter().find(|a| !a.iter().any(|r| taken.contains(r)) && !a.contains(&Role::Place)) {
                if a.contains(&Role::Goal) {
                    mr = Role::Goal;
                }
            }
        }
        if !allowed(mr) || taken.contains(&mr) {
            // the role the verb's patterns did not name: that of the preposition, else the first that the event needs and has not
            // got, else one it may take; a time is said by a word of time and an amount by a number, and by nothing else
            let timed = matches!(&node, Node::En(Ent::Desc { concept, .. }) if legend::get(*concept).is_some_and(|e| e.class == Class::Time));
            let counted = matches!(node, Node::Nu { .. });
            let place = matches!(&node, Node::En(Ent::Desc { concept, .. }) if legend::get(*concept).is_some_and(|e| e.class == Class::Place));
            let fits = |r: &Role| match r {
                Role::Time | Role::Until => timed,
                Role::Amount => counted,
                Role::Quality => !timed,
                _ => true,
            };
            let free = |r: Role| allowed(r) && !taken.contains(&r);
            let before = (span.start > ns).then(|| lower(&words[span.start - 1]));
            mr = match before.as_deref() {
                Some("from") if free(Role::Source) => Role::Source,
                Some("from" | "near" | "at" | "in" | "by") if be && free(Role::Place) => Role::Place,
                // "build a road to the farm", "come over the hills": the way of an event with no such goal, or past a place
                Some("to") if place && !allowed(Role::Goal) && !allowed(Role::Recipient) && free(Role::Place) => Role::Place,
                Some("over" | "by") if place && free(Role::Place) => Role::Place,
                _ => open_need(&taken).filter(fits).or_else(|| sig.may.iter().copied().find(|x| !taken.contains(x) && fits(x)))?,
            };
        }
        taken.push(mr);
        leaves.push(node);
        roles.push((mr, NodeId(leaves.len() as u8)));
        // "my axe": the holder is a node of its own after the thing, and the thing's `of` points at it
        if let Some(h) = holder {
            let at = leaves.len() - 1;
            leaves.push(Node::En(h));
            let id = NodeId(leaves.len() as u8);
            if let Node::En(Ent::Desc { of, .. }) = &mut leaves[at] {
                *of = Some(id);
            }
        }
    }
    // "I will sell you two loaves.": of two things after the verb, the one that is a person is the one it goes to
    // "I will pay you four coins.": the amount is the coins, whatever order the two are said in
    let at_first = |r: Role| roles.iter().position(|(x, _)| *x == r);
    let coins = roles.iter().position(|(_, id)| matches!(leaves.get(usize::from(id.0).wrapping_sub(1)), Some(Node::Nu { .. })));
    if let (Some(a), Some(n)) = (at_first(Role::Amount), coins) {
        if a != n {
            (roles[a].0, roles[n].0) = (roles[n].0, roles[a].0);
        }
    }
    let kind_of = |id: NodeId| leaves.get(usize::from(id.0).wrapping_sub(1));
    let someone = |id: NodeId| matches!(kind_of(id), Some(Node::En(Ent::Speaker | Ent::Addressee | Ent::Person(_) | Ent::Name(_))));
    let something = |id: NodeId| matches!(kind_of(id), Some(Node::En(Ent::Desc { concept, .. })) if legend::get(*concept).is_some_and(|e| e.class != Class::Person));
    let at = |r: Role| roles.iter().position(|(x, _)| *x == r);
    if let (Some(t), Some(g)) = (at(Role::Theme), at(Role::Recipient).or_else(|| at(Role::Goal))) {
        if someone(roles[t].1) && something(roles[g].1) && allowed(Role::Recipient) {
            (roles[t].0, roles[g].0) = (Role::Recipient, Role::Theme);
        }
    }
    // "Do wolves exist?": a beast in the plural with no number that exists is spoken of as a kind
    if name == "Exist" {
        let plural = super::super::adapt::plural_quality();
        for (role, id) in &roles {
            let Some(leaf) = leaves.get_mut(usize::from(id.0).wrapping_sub(1)) else { continue };
            if *role != Role::Agent {
                continue;
            }
            let kind = match &*leaf {
                Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false })
                    if legend::get(*concept).map(|e| e.class) == Some(Class::Animal)
                        && !qualities.is_empty()
                        && qualities.iter().all(|q| Some(*q) == plural) => Some(*concept),
                _ => None,
            };
            if let Some(c) = kind {
                *leaf = Node::En(Ent::Kind(c));
            }
        }
    }
    // "I give a loaf every day.": to whom is not said, as an unknown recipient (the old reader leaves it open too)
    // A lone "me" ("Give me") is the one given to, the thing is what is missing: the line is cut short, not whole.
    let person_given = roles.iter().any(|(r, id)| {
        *r == Role::Theme && matches!(leaves.get(usize::from(id.0).wrapping_sub(1)), Some(Node::En(Ent::Speaker | Ent::Addressee | Ent::Name(_))))
    });
    // "Vamon gave Hera yesterday.": to whom is said, and what is not
    if name == "Give" && person_given && !c.command && !roles.iter().any(|(r, _)| *r == Role::Recipient) {
        roles.iter_mut().filter(|(r, _)| *r == Role::Theme).for_each(|(r, _)| *r = Role::Recipient);
        leaves.push(Node::En(Ent::Unknown));
        roles.push((Role::Theme, NodeId(leaves.len() as u8)));
    }
    if name == "Give" && !person_given && !roles.iter().any(|(r, _)| *r == Role::Recipient) {
        leaves.push(Node::En(Ent::Unknown));
        roles.push((Role::Recipient, NodeId(leaves.len() as u8)));
    }
    // "I carry the wood every day.": to where is not said, as an unknown goal
    if name == "Bring" && freq.is_some() && !roles.iter().any(|(r, _)| matches!(r, Role::Goal | Role::Recipient)) {
        leaves.push(Node::En(Ent::Unknown));
        roles.push((Role::Goal, NodeId(leaves.len() as u8)));
    }
    if let Some(word) = freq {
        // the frequency is the time of the habit; a line that has another time says no more than the reader holds
        if roles.iter().any(|(r, _)| *r == Role::Time) {
            return None;
        }
        leaves.push(Node::En(Ent::Desc { concept: legend::concept(word)?, count: None, qualities: vec![], of: None, given: false }));
        roles.push((Role::Time, NodeId(leaves.len() as u8)));
    }
    if let Some(day) = until {
        leaves.push(node_of_n(&[day], cx, &mut names)?);
        roles.push((Role::Until, NodeId(leaves.len() as u8)));
    }
    // "Bran stole the bread": from whom is not said, as an unknown source (the composer leaves it out)
    if name == "Steal" && !roles.iter().any(|(r, _)| *r == Role::Source) {
        leaves.push(Node::En(Ent::Unknown));
        roles.push((Role::Source, NodeId(leaves.len() as u8)));
    }
    let attrs = Attrs {
        tense: if later { Some((Tense::Future, None)) } else { f.tense.map(|t| (t, None)) },
        aspect: f.aspect,
        negative: c.group.negative,
        modality: f.modality,
    };
    let mut nodes = vec![Node::Ev { concept, roles, attrs }];
    nodes.extend(leaves);
    let asked = nodes.iter().any(|n| matches!(n, Node::En(Ent::Asked)));
    let m = Message {
        act: if asked { mcl::Act::AskWh } else { mcl::Act::Assert },
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: mcl::Certainty::Sure,
        source: mcl::Source::None,
        nodes,
        names,
    };
    Some(m)
}

/// "The bread was stolen (by Bran) (yesterday).": the passive, read as the event with the subject as its patient
/// or theme and the doer after "by", else unknown (6L1; the composer says an unknown doer's event so).
pub(super) fn passive_message(c: &Clause, f: &Frame, cx: &LanguageContext) -> Option<Message> {
    if c.before.is_empty() {
        return None;
    }
    // The segmenter gives either the event's own verb marked passive ("was stolen" as steal), or "be" with the
    // participle after it ("was" + "stolen"; "has been" + "stolen"; "is" + "being repaired", 6L1).
    // "The price is lost.", "The shop is closed.": a participle that is also a quality is the quality after "is",
    // as the worked lines read it; with "been" or "being" it is the passive
    let quality_word = |w: &str| analyse(w).iter().any(|a| a.cat == Cat::Adj);
    let (lemma, from, being) = if c.group.passive && c.group.lemma != "be" {
        if !c.group.perfect && !c.group.progressive && quality_word(&verb_form(c.group.lemma, VForm::Participle)) {
            return None;
        }
        (c.group.lemma, 0, false)
    } else if c.group.lemma == "be" && !c.after.is_empty() {
        let being = lower(&c.after[0]) == "being";
        let at = usize::from(being);
        let part = lower(c.after.get(at)?);
        if !being && !c.group.perfect && quality_word(&part) {
            return None;
        }
        let lemma = analyse(&part).into_iter().find(|a| a.cat == Cat::Verb && matches!(a.features, Features::Verb(VForm::Participle | VForm::Past)))?.lemma;
        (lemma, at + 1, being)
    } else {
        return None;
    };
    let concept = event_of(lemma)?;
    let sig = legend::signature(concept);
    let has = |r: Role| sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
    let subject_role = if has(Role::Patient) {
        Role::Patient
    } else if has(Role::Theme) {
        Role::Theme
    } else {
        return None;
    };
    let mut names: Vec<String> = Vec::new();
    let mut leaves = vec![node_of_n(&c.before, cx, &mut names)?];
    let mut roles = vec![(subject_role, NodeId(1))];
    let rest: Vec<String> = c.after[from..].to_vec();
    let lr: Vec<String> = rest.iter().map(|w| lower(w)).collect();
    let mut k = 0;
    let mut agent = Node::En(Ent::Unknown);
    if lr.first().map(String::as_str) == Some("by") {
        let end = lr.iter().position(|w| DAY_WORDS.contains(&w.as_str())).unwrap_or(lr.len());
        agent = node_of_n(&rest[1..end], cx, &mut names)?;
        k = end;
    }
    leaves.push(agent);
    roles.push((Role::Agent, NodeId(leaves.len() as u8)));
    if k < lr.len() {
        if k + 1 != lr.len() || !DAY_WORDS.contains(&lr[k].as_str()) {
            return None;
        }
        leaves.push(node_of_n(&rest[k..], cx, &mut names)?);
        roles.push((Role::Time, NodeId(leaves.len() as u8)));
    }
    if legend::name_of(concept) == "Steal" {
        leaves.push(Node::En(Ent::Unknown));
        roles.push((Role::Source, NodeId(leaves.len() as u8)));
    }
    let aspect = if being || c.group.progressive { Some(mcl::Aspect::Ongoing) } else { f.aspect.or(c.group.perfect.then_some(mcl::Aspect::Done)) };
    let attrs = Attrs { tense: f.tense.map(|t| (t, None)), aspect, negative: c.group.negative, modality: f.modality };
    let mut nodes = vec![Node::Ev { concept, roles, attrs }];
    nodes.extend(leaves);
    Some(Message { act: mcl::Act::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: mcl::Certainty::Sure, source: mcl::Source::None, nodes, names })
}
