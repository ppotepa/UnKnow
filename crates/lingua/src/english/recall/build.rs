//! The build of a recall message: the builder and the message of a remembered event.

use super::*;

pub(super) fn message_of(l: &Line, c: &Clause, act: mcl::Act, rest: Rest) -> Option<(mcl::Message, Content)> {
    if c.negative && !matches!(c.verb, V::Buy | V::Give) {
        return None;
    }
    if matches!(c.verb, V::Buy | V::Give) && rest.unmodelled {
        return None;
    }
    // "to" with nothing after it is the question of a talk only
    if rest.dangling_to && !(c.verb == V::Talk && c.asked == Some(Wh::Who)) {
        return None;
    }
    let mut b = Build::new();
    let mut content = Content::new(c.verb.concept());
    content.time = Time::None;
    let both = c.subj == P::Both;
    let asked_wh = c.asked;
    let other = |p: P| match p {
        P::Speaker => P::Addressee,
        _ => P::Speaker,
    };
    // the topic: an "about" group, an object that is a thing, or what is asked
    let mut topic: Option<(Ent, Arg)> = None;
    let group_words: Vec<usize> = if !rest.about.is_empty() { rest.about.clone() } else { rest.thing.clone() };
    if !group_words.is_empty() {
        // a capitalised single word is a name
        if group_words.len() == 1 && l.orig[group_words[0]].chars().next().is_some_and(char::is_uppercase) && group_words[0] > 0 {
            let name = l.orig[group_words[0]].clone();
            if !crate::mcl::good_name(&name) {
                return None;
            }
            b.names.push(name.clone());
            topic = Some((Ent::Name(0), Arg::Name(name)));
        } else {
            topic = Some(b.group(l, &group_words)?);
        }
    }
    match c.verb {
        V::Talk => {
            // "We talked", "Did I talk to you?", "You talked to me": the talk is between the two who speak
            if both {
                if rest.object.is_some() || rest.with.is_some() {
                    return None;
                }
                b.person(P::Both, MRole::Agent, MRole::Recipient);
                content.agent = Arg::Third(4);
            } else if rest.dangling_to && asked_wh == Some(Wh::Who) {
                // "Who did you talk to today?": the one talked to is what is asked
                if rest.with.is_some() || rest.object.is_some() || topic.is_some() || rest.dangling_about {
                    return None;
                }
                b.person(c.subj, MRole::Agent, MRole::Recipient);
                b.put(MRole::Recipient, Ent::Asked);
                content.agent = arg_of(c.subj);
                content.patient = Arg::Asked;
            } else {
                let who = match (rest.with, rest.object) {
                    (Some(p), None) | (None, Some(p)) => p,
                    (None, None) => other(c.subj),
                    _ => return None,
                };
                if who != other(c.subj) {
                    return None;
                }
                b.person(c.subj, MRole::Agent, MRole::Recipient);
                b.person(who, MRole::Recipient, MRole::Recipient);
                content.agent = arg_of(c.subj);
                content.patient = arg_of(who);
            }
            match (&topic, rest.dangling_about, asked_wh) {
                _ if rest.dangling_to && asked_wh == Some(Wh::Who) => {}
                (Some((e, a)), false, None | Some(Wh::When)) => {
                    let id = b.leaf(e.clone());
                    b.roles.push((MRole::Topic, id));
                    content.thing = a.clone();
                }
                (None, true, Some(Wh::What)) => {
                    b.put(MRole::Topic, Ent::Asked);
                    content.thing = Arg::Asked;
                }
                (None, false, None | Some(Wh::When)) => {}
                _ => return None,
            }
        }
        V::Meet | V::Quarrel => {
            if both {
                if rest.object.is_some() || rest.with.is_some() {
                    return None;
                }
                b.person(P::Both, MRole::Agent, MRole::Patient);
                content.agent = Arg::Third(4);
            } else {
                let who = match (rest.object, rest.with) {
                    (Some(p), None) | (None, Some(p)) => Some(p),
                    (None, None) if asked_wh == Some(Wh::Who) => None,
                    _ => return None,
                };
                b.person(c.subj, MRole::Agent, MRole::Agent);
                content.agent = arg_of(c.subj);
                match who {
                    Some(p) if p == other(c.subj) => {
                        b.person(p, MRole::Patient, MRole::Patient);
                        content.patient = arg_of(p);
                    }
                    None => {
                        b.put(MRole::Patient, Ent::Asked);
                        content.patient = Arg::Asked;
                    }
                    _ => return None,
                }
            }
            if topic.is_some() || rest.dangling_about {
                return None;
            }
        }
        V::See => {
            if both {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            content.agent = arg_of(c.subj);
            match (rest.object, &topic, asked_wh) {
                (None, None, Some(Wh::Who | Wh::What)) if rest.name.is_none() => {
                    b.put(MRole::Theme, Ent::Asked);
                    content.thing = Arg::Asked;
                }
                (None, None, None | Some(Wh::When)) if rest.name.is_some() => {
                    let span = rest.name?;
                    let (e, name) = b.name(l, span)?;
                    b.put(MRole::Theme, e);
                    content.thing = Arg::Name(name);
                }
                (Some(p), None, None | Some(Wh::When)) if p == other(c.subj) => {
                    b.person(p, MRole::Theme, MRole::Theme);
                    content.thing = arg_of(p);
                }
                _ => return None,
            }
            if rest.dangling_about || rest.with.is_some() || rest.from.is_some() || rest.dangling_to {
                return None;
            }
        }
        V::Say => {
            // "What did you say?": what is said is the thing asked
            if both || asked_wh != Some(Wh::What) || topic.is_some() || rest.dangling_about || rest.object.is_some() || rest.with.is_some() || rest.anything {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            b.put(MRole::Topic, Ent::Asked);
            content.agent = arg_of(c.subj);
            content.thing = Arg::Asked;
        }
        V::Hear => {
            // "Did you hear about the boar?"
            let Some((e, a)) = &topic else { return None };
            // only "about": "Did you hear the news?" is the older reader's, as a question of the news
            if rest.about.is_empty() || both || asked_wh.is_some() || rest.object.is_some() || rest.with.is_some() || rest.name.is_some() || rest.anything {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            content.agent = arg_of(c.subj);
            let id = b.leaf(e.clone());
            b.roles.push((MRole::Topic, id));
            content.thing = a.clone();
        }
        V::Sell | V::Buy | V::Give | V::Pay => {
            if both || rest.dangling_about || rest.dangling_to || !rest.about.is_empty() {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            content.agent = arg_of(c.subj);
            // the other person: "to you", "Alta", "from you"
            let sell = c.verb == V::Sell;
            let buy = c.verb == V::Buy;
            let give = c.verb == V::Give;
            let mut others: Vec<(Option<P>, Option<NameSpan>)> = Vec::new();
            if sell || c.verb == V::Pay {
                others.push((rest.object, rest.name));
                others.push((rest.with, rest.with_name));
            } else if give {
                others.push((rest.object, None));
                others.push((rest.to, rest.with_name));
                if rest.with.is_some() && rest.to.is_none() {
                    return None;
                }
                if rest.name.is_some() {
                    return None;
                }
            } else if rest.object.is_some() || rest.name.is_some() || rest.with.is_some() || rest.with_name.is_some() {
                return None;
            }
            if buy {
                others.push((rest.from, rest.from_name));
            } else if rest.from.is_some() || rest.from_name.is_some() {
                return None;
            }
            let given: Vec<(Option<P>, Option<NameSpan>)> = others.into_iter().filter(|o| o.0.is_some() || o.1.is_some()).collect();
            if given.len() > 1 || (c.verb == V::Pay && given.is_empty()) || (give && given.len() != 1) {
                return None;
            }
            let role = match c.verb {
                V::Sell => MRole::Recipient,
                V::Buy => MRole::Source,
                V::Give => MRole::Recipient,
                _ => MRole::Recipient,
            };
            match given.first() {
                Some((Some(p), None)) if *p == other(c.subj) => {
                    b.person(*p, role, role);
                    content.patient = arg_of(*p);
                }
                Some((None, Some(span))) => {
                    let (e, name) = b.name(l, *span)?;
                    b.put(role, e);
                    content.patient = Arg::Name(name);
                }
                None => {}
                _ => return None,
            }
            // what is sold, bought, given or paid
            if c.verb == V::Pay {
                if topic.is_some() || rest.anything || asked_wh.is_some_and(|w| w != Wh::When) {
                    return None;
                }
            } else if give {
                if rest.anything || asked_wh.is_some() {
                    return None;
                }
                let Some((e, a)) = &topic else { return None };
                let id = b.leaf(e.clone());
                b.roles.push((MRole::Theme, id));
                content.thing = a.clone();
            } else if buy {
                if rest.bare_any && topic.is_some() {
                    return None;
                }
                match (&topic, rest.unrestricted, asked_wh) {
                    (Some((e, a)), false, None | Some(Wh::When)) if !rest.anything => {
                        let id = b.leaf(e.clone());
                        b.roles.push((MRole::Theme, id));
                        content.thing = a.clone();
                    }
                    (None, true, None | Some(Wh::When)) => {
                        let thing = b.desc("Thing", None, false)?;
                        b.put(MRole::Theme, thing);
                    }
                    (None, false, None | Some(Wh::When))
                        if rest.bare_any && (rest.from.is_some() || rest.from_name.is_some()) =>
                    {
                        let thing = b.desc("Thing", None, false)?;
                        b.put(MRole::Theme, thing);
                    }
                    (None, false, Some(Wh::What)) if !rest.anything => {
                        b.put(MRole::Theme, Ent::Asked);
                        content.thing = Arg::Asked;
                    }
                    _ => return None,
                }
            } else {
                match (&topic, rest.anything, asked_wh) {
                    (Some((e, a)), false, None | Some(Wh::When)) => {
                        let id = b.leaf(e.clone());
                        b.roles.push((MRole::Theme, id));
                        content.thing = a.clone();
                    }
                    (None, true, None | Some(Wh::When)) => b.put(MRole::Theme, Ent::Unknown),
                    (None, false, Some(Wh::What)) => {
                        b.put(MRole::Theme, Ent::Asked);
                        content.thing = Arg::Asked;
                    }
                    _ => return None,
                }
            }
        }
        V::Ask | V::Tell => {
            if both {
                return None;
            }
            // "ask you about apples", "tell you my name", "ask you", "what I told you"
            let to = match (rest.object, rest.with) {
                (Some(p), None) | (None, Some(p)) => p,
                _ => return None,
            };
            if to != other(c.subj) || rest.dangling_about {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            b.person(to, MRole::Recipient, MRole::Recipient);
            content.agent = arg_of(c.subj);
            content.patient = arg_of(to);
            match (&topic, asked_wh) {
                (Some((e, a)), None | Some(Wh::When)) => {
                    let id = b.leaf(e.clone());
                    b.roles.push((MRole::Topic, id));
                    content.thing = a.clone();
                }
                (None, Some(Wh::What)) => {
                    b.put(MRole::Topic, Ent::Asked);
                    content.thing = Arg::Asked;
                }
                _ => return None,
            }
        }
        V::Owe => {
            // "Do I owe you anything?": the speaker owes the addressee, or the other way round
            if both || asked_wh.is_some() || topic.is_some() || rest.dangling_about || rest.with.is_some() {
                return None;
            }
            let to = rest.object?;
            if to != other(c.subj) {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            b.person(to, MRole::Patient, MRole::Patient);
            content.agent = arg_of(c.subj);
            content.patient = arg_of(to);
            let m = b.finish(act, c.verb.name())?;
            // not a past: "Do I owe you anything?" is about now
            return Some((without_tense(m), content));
        }
    }
    if let Some(d) = rest.day {
        content.time = b.day(d)?;
    }
    if asked_wh == Some(Wh::When) {
        b.put(MRole::Time, Ent::Asked);
        content.time = Time::None;
    }
    let m = b.finish_with_negation(act, c.verb.name(), c.negative)?;
    Some((m, content))
}

impl Build {
    pub(super) fn new() -> Build {
        Build { nodes: vec![Node::Nx { start: 0, len: 0 }], roles: Vec::new(), names: Vec::new() }
    }

    pub(super) fn leaf(&mut self, e: Ent) -> NodeId {
        self.nodes.push(Node::En(e));
        NodeId((self.nodes.len() - 1) as u8)
    }

    pub(super) fn put(&mut self, role: MRole, e: Ent) {
        let id = self.leaf(e);
        self.roles.push((role, id));
    }

    pub(super) fn person(&mut self, p: P, role: MRole, other: MRole) {
        match p {
            P::Speaker => self.put(role, Ent::Speaker),
            P::Addressee => self.put(role, Ent::Addressee),
            P::Both => {
                self.put(role, Ent::Speaker);
                self.put(other, Ent::Addressee);
            }
        }
    }

    /// The name in word range `span`, put in the message's names as one entity.
    pub(super) fn name(&mut self, l: &Line, span: NameSpan) -> Option<(Ent, String)> {
        let name = l.orig.get(span.0..span.1)?.join(" ");
        if !crate::mcl::good_name(&name) {
            return None;
        }
        let k = match self.names.iter().position(|n| *n == name) {
            Some(k) => k,
            None => {
                self.names.push(name.clone());
                self.names.len() - 1
            }
        };
        Some((Ent::Name(k as u8), name))
    }

    pub(super) fn desc(&mut self, name: &str, count: Option<u16>, given: bool) -> Option<Ent> {
        Some(Ent::Desc { concept: legend::concept(name)?, count, qualities: Vec::new(), of: None, given })
    }

    /// A noun group of the words `idx` of the line: "my name", "the baker", "apples", or a name.
    pub(super) fn group(&mut self, l: &Line, idx: &[usize]) -> Option<(Ent, Arg)> {
        let words: Vec<&str> = idx.iter().map(|i| l.w[*i].as_str()).collect();
        let (det, quantity, noun) = match words.as_slice() {
            [n] => (Det::Bare, None, *n),
            [q, n] if quantity_word(q).is_some() => (Det::Bare, quantity_word(q), *n),
            [d, n] => (det_of(d)?, None, *n),
            [d, q, n] => (det_of(d)?, Some(quantity_word(q)?), *n),
            _ => return None,
        };
        let (concept, _) = lex::lookup(noun).noun?;
        if concept.is_verb() {
            return None;
        }
        let legend_concept = super::adapt::to_legend(concept)?;
        if legend::get(legend_concept).map(|e| e.class) == Some(legend::Class::Event) {
            return None;
        }
        // "my name", "your name": the name of the one
        let of = match det {
            Det::My => Some(self.leaf(Ent::Speaker)),
            Det::Your => Some(self.leaf(Ent::Addressee)),
            _ => None,
        };
        let given = matches!(det, Det::The | Det::My | Det::Your);
        let count = quantity.map(u16::try_from).transpose().ok()?;
        let e = Ent::Desc { concept: legend_concept, count, qualities: Vec::new(), of, given };
        Some((e, Arg::Thing { concept, det, referent: None }))
    }

    pub(super) fn day(&mut self, d: Day) -> Option<Time> {
        Some(match d {
            Day::Yesterday => {
                let e = self.desc("Yesterday", None, false)?;
                self.put(MRole::Time, e);
                Time::Yesterday
            }
            Day::Today => {
                let e = self.desc("Today", None, false)?;
                self.put(MRole::Time, e);
                Time::Today
            }
            Day::This(part) => {
                let e = self.desc(part, Some(1), true)?;
                self.put(MRole::Time, e);
                Time::Today
            }
        })
    }

    pub(super) fn finish(self, act: mcl::Act, verb: &str) -> Option<mcl::Message> {
        self.finish_with_negation(act, verb, false)
    }

    /// As [`Build::finish`], the event with no tense said: a state of now.
    pub(super) fn finish_untensed(mut self, act: mcl::Act, verb: &str) -> Option<mcl::Message> {
        let concept = legend::concept(verb)?;
        self.nodes[0] = Node::Ev { concept, roles: std::mem::take(&mut self.roles), attrs: Attrs::NONE };
        let m = mcl::Message {
            act,
            speaker: Ent::Speaker,
            addressee: Ent::Addressee,
            certainty: mcl::Certainty::Sure,
            source: mcl::Source::None,
            nodes: self.nodes,
            names: self.names,
        }
        .canonical();
        m.validate().ok().map(|_| m)
    }

    /// As [`Build::finish`], with the attributes given.
    pub(super) fn finish_with(mut self, act: mcl::Act, verb: &str, attrs: Attrs) -> Option<mcl::Message> {
        let concept = legend::concept(verb)?;
        self.nodes[0] = Node::Ev { concept, roles: std::mem::take(&mut self.roles), attrs };
        let m = mcl::Message {
            act,
            speaker: Ent::Speaker,
            addressee: Ent::Addressee,
            certainty: mcl::Certainty::Sure,
            source: mcl::Source::None,
            nodes: self.nodes,
            names: self.names,
        }
        .canonical();
        m.validate().ok().map(|_| m)
    }

    pub(super) fn finish_with_negation(mut self, act: mcl::Act, verb: &str, negative: bool) -> Option<mcl::Message> {
        let concept = legend::concept(verb)?;
        let attrs = Attrs { tense: Some((Tense::Past, None)), negative, ..Attrs::NONE };
        self.nodes[0] = Node::Ev { concept, roles: std::mem::take(&mut self.roles), attrs };
        let m = mcl::Message {
            act,
            speaker: Ent::Speaker,
            addressee: Ent::Addressee,
            certainty: mcl::Certainty::Sure,
            source: mcl::Source::None,
            nodes: self.nodes,
            names: self.names,
        }
        .canonical();
        m.validate().ok().map(|_| m)
    }
}
