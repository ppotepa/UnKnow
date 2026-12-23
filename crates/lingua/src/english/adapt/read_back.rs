//! The reader of an MCL message back into a plan: things, times, wants and the content.

use super::*;

impl<'a> Rd<'a> {
    pub(super) fn lose(&mut self, what: &'static str) {
        self.lost.push(what);
    }

    pub(super) fn node(&self, id: NodeId) -> Option<&'a Node> {
        self.m.nodes.get(id.0 as usize)
    }

    pub(super) fn thing_arg(&mut self, id: NodeId, det_of: &mut Option<Arg>) -> Arg {
        self.count = None;
        let Some(Node::En(e)) = self.node(id) else {
            self.lose("shape");
            return Arg::Unknown;
        };
        match e {
            Ent::Unknown => Arg::Unknown,
            Ent::Speaker => Arg::Speaker,
            Ent::Addressee => Arg::Addressee,
            Ent::Asked => Arg::Asked,
            Ent::Name(k) => match self.m.names.get(*k as usize) {
                Some(n) => Arg::Name(n.clone()),
                None => Arg::Unknown,
            },
            Ent::Record(_) => {
                self.lose("record");
                Arg::Unknown
            }
            // A kind said as a kind is a bare plural to the English side; an entry of the canon has no word of its own.
            Ent::Kind(c) => match from_legend(*c) {
                Some(concept) => Arg::Thing { concept, det: Det::Bare, referent: None },
                None => {
                    self.lose("concept");
                    Arg::Unknown
                }
            },
            Ent::Canon(_) => {
                self.lose("canon");
                Arg::Unknown
            }
            // An entry of the graph of the world has no concept of the older plan.
            Ent::Entry(_) => {
                self.lose("concept");
                Arg::Unknown
            }
            Ent::Person(i) | Ent::Place(i) | Ent::Thing(i) => {
                self.lose("id kind");
                let concept = match e {
                    Ent::Person(_) => EConcept::Person,
                    Ent::Place(_) => EConcept::Place,
                    _ => EConcept::Thing,
                };
                Arg::Thing { concept, det: Det::The, referent: Some(*i) }
            }
            Ent::Desc { concept, count, qualities, of, given } => {
                let plural = plural_quality().is_some_and(|p| qualities.contains(&p)) && count.is_none();
                if qualities.iter().any(|q| Some(*q) != plural_quality()) {
                    self.lose("description");
                }
                if let Some(o) = of {
                    let mut ignore = None;
                    let owner = self.thing_arg(*o, &mut ignore);
                    *det_of = Some(owner);
                }
                self.count = *count;
                if *given && *count == Some(2) && from_legend(*concept) == Some(EConcept::Person) && of.is_none() {
                    self.count = None;
                    return Arg::Third(3);
                }
                if *given && *count == Some(1) && from_legend(*concept) == Some(EConcept::Thing) && of.is_none() {
                    self.count = None;
                    return Arg::Third(2);
                }
                match from_legend(*concept) {
                    Some(c) => {
                        // The determiner is the English side's own choice: the hearer knows it, it is
                        // counted, it is a mass ("some" asked for, else none) or one of a kind.
                        let this = *given && *count == Some(1) && is_day_word(c);
                        let det = if this {
                            self.count = None;
                            Det::This
                        } else if *given {
                            Det::The
                        } else if count.is_some() {
                            Det::Bare
                        } else if of.is_none() && qualities.is_empty() && matches!(c, EConcept::Thing | EConcept::Person) {
                            // "something", "someone": the plain description
                            Det::Open
                        } else if plural && !lexicon::entry(c).mass {
                            // a plural with no number: "apples", or "some apples" where a request needs the article
                            if matches!(self.m.act, mcl::Act::Request | mcl::Act::Order | mcl::Act::Invite) { Det::Some } else { Det::Bare }
                        } else if lexicon::entry(c).mass {
                            if matches!(self.m.act, mcl::Act::Request | mcl::Act::Order | mcl::Act::Invite) { Det::Some } else { Det::Bare }
                        } else {
                            Det::A
                        };
                        Arg::Thing { concept: c, det, referent: None }
                    }
                    None => {
                        self.lose("concept");
                        Arg::Unknown
                    }
                }
            }
        }
    }

    pub(super) fn time_role(&mut self, id: NodeId, c: &mut Content) {
        match self.node(id) {
            Some(Node::Nu { n, coins: false }) => c.time = Time::Day(*n),
            Some(Node::En(Ent::Asked)) => self.asked = Some(Wh::When),
            Some(Node::En(Ent::Unknown)) => {}
            Some(Node::En(e)) if *e == tonight() => c.time = Time::Tonight,
            Some(Node::En(Ent::Desc { concept, .. })) => match legend::name_of(*concept) {
                "Today" => c.time = Time::Today,
                "Tomorrow" => c.time = Time::Tomorrow,
                "Yesterday" => c.time = Time::Yesterday,
                "Earlier" => c.time = Time::Earlier,
                "Duration" => c.thing = Arg::Thing { concept: EConcept::Duration, det: Det::Bare, referent: None },
                _ => match from_legend(*concept).filter(|w| super::super::analyze::is_weekday(*w)) {
                    Some(w) => c.time = Time::Weekday(w),
                    None => self.lose("time"),
                },
            },
            _ => self.lose("time"),
        }
    }

    /// "I want to sleep": the holder's wish for an event, as `Want` over the event's verb.
    pub(super) fn wants(&mut self, args: &[NodeId]) -> Option<Content> {
        let [holder, ev] = args else {
            self.lose("shape");
            return None;
        };
        let mut ignore = None;
        let agent = self.thing_arg(*holder, &mut ignore);
        let inner = self.content(*ev)?;
        if !inner.pred.is_verb() || inner.neg || inner.reason.is_some() {
            self.lose("shape");
            return None;
        }
        if inner.thing != Arg::None && inner.patient != Arg::None {
            self.lose("inner patient");
        }
        let mut c = Content::new(EConcept::Want);
        if inner.agent != agent {
            c.inner_agent = inner.agent;
        }
        c.agent = agent;
        c.thing = Arg::Thing { concept: inner.pred, det: Det::Bare, referent: None };
        c.patient = if inner.thing == Arg::None { inner.patient } else { inner.thing };
        c.owner = inner.owner;
        c.qty = inner.qty;
        c.place = inner.place;
        c.time = inner.time;
        Some(c)
    }

    /// The content of an event node.
    pub(super) fn content(&mut self, id: NodeId) -> Option<Content> {
        if let Some(Node::Op { op: Op::Wants, args }) = self.node(id) {
            return self.wants(args);
        }
        let Some(Node::Ev { concept, roles, attrs }) = self.node(id) else {
            self.lose("shape");
            return None;
        };
        let name = legend::name_of(*concept);
        let Some(pred) = from_legend(*concept).or_else(|| standin(*concept)) else {
            self.lose("concept");
            return None;
        };
        if from_legend(*concept).is_none() {
            self.standin = true;
        }
        if legend::get(*concept).map(|e| e.class) != Some(Class::Event) {
            self.lose("predicate");
            return None;
        }
        let mut c = Content::new(pred);
        c.neg = attrs.negative;
        // "Who are you?" (`Be`, the theme asked, the one addressed as what they are) asks the listener's name.
        let is = |role: Role, ent: Ent| roles.iter().any(|(r, n)| *r == role && self.node(*n) == Some(&Node::En(ent.clone())));
        if name == "Be" && !attrs.negative && matches!(attrs.tense, None | Some((Tense::Now, _))) && roles.len() == 2 && is(Role::Theme, Ent::Asked) && is(Role::Quality, Ent::Addressee) {
            c.pred = EConcept::Name;
            c.owner = Arg::Addressee;
            c.thing = Arg::Asked;
            self.asked = Some(Wh::Who);
            // the plan says `Name` for it: the message goes with the plan, so that it is heard back as it was read
            self.standin = true;
            return Some(c);
        }
        // "I need to sleep" is a duty of a verb: the inner verb with `Must`, read as `Need`.
        let must = attrs.modality == Modality::Must && pred.is_verb() && pred != EConcept::Be;
        c.ongoing = attrs.aspect == Some(Aspect::Ongoing);
        if attrs.aspect.is_some_and(|a| a != Aspect::State && a != Aspect::Ongoing) || (attrs.modality != Modality::None && !must) {
            self.lose("attribute");
        }
        let mut owner: Option<Arg> = None;
        let mut have_name = false;
        // The said or asked name of "My name is Ada." and "What is your name?" (`Be` with a name description as theme).
        let mut be_name: Option<Arg> = None;
        for (role, rid) in roles {
            let mut of: Option<Arg> = None;
            match role {
                Role::Agent | Role::Theme | Role::Recipient | Role::Patient | Role::Goal | Role::Source | Role::Place | Role::Quality
                | Role::Amount => {}
                Role::Beneficiary | Role::Side => {
                    let person = self.thing_arg(*rid, &mut of);
                    c.participants.push((*role, person));
                    continue;
                }
                Role::Topic if matches!(name, "Happen" | "Talk") => {}
                Role::Time => {
                    self.time_role(*rid, &mut c);
                    continue;
                }
                Role::Until => {
                    let mut inner = Content { time: Time::None, ..c.clone() };
                    self.time_role(*rid, &mut inner);
                    if inner.time != Time::None {
                        c.time = Time::Until(Box::new(inner.time));
                    }
                    continue;
                }
                _ => {
                    self.lose("role");
                    continue;
                }
            }
            if *role == Role::Theme && matches!(name, "Borrow" | "Lend") {
                if let Some(Node::Nu { n, coins: true }) = self.node(*rid) {
                    c.coins = Some(*n);
                    continue;
                }
            }
            if *role == Role::Amount {
                match self.node(*rid) {
                    Some(Node::Nu { n, coins: true }) => c.coins = Some(*n),
                    Some(Node::Nu { n, coins: false }) => c.qty = Some(*n),
                    Some(Node::En(Ent::Asked)) => {
                        let how_much = c.pred == EConcept::Cost || roles.iter().any(|(r, n)| *r == Role::Time && matches!(self.node(*n), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Duration"));
                        self.asked = Some(if how_much { Wh::HowMuch } else { Wh::HowMany })
                    }
                    _ => self.lose("role"),
                }
                continue;
            }
            let named = *role == Role::Quality && name == "Be" && matches!(self.node(*rid), Some(Node::En(Ent::Asked | Ent::Name(_))))
                && roles.iter().any(|(r, n)| *r == Role::Theme && matches!(self.node(*n), Some(Node::En(Ent::Desc { concept, of: Some(_), .. })) if legend::name_of(*concept) == "Name"));
            if named {
                be_name = Some(self.thing_arg(*rid, &mut of));
                continue;
            }
            if *role == Role::Quality {
                match self.node(*rid) {
                    Some(Node::En(Ent::Desc { concept: q, .. })) => match quality_of(legend::name_of(*q)) {
                        Some(q) => c.quality = Some(q),
                        // "Is it winter?", "Is it evening?": a season or a part of the day said after "is" is the thing "it" is
                        None => match from_legend(*q).filter(|t| name == "Be" && (is_day_word(*t) || matches!(legend::name_of(*q), "Spring" | "Summer" | "Autumn" | "Winter"))) {
                            Some(t) => c.thing = Arg::Thing { concept: t, det: Det::The, referent: None },
                            None => self.lose("quality"),
                        },
                    },
                    // "What season is it?", "How far is the inn?": the thing asked is the quality of the season or the distance
                    Some(Node::En(Ent::Asked))
                        if roles.iter().any(|(_, n)| matches!(self.node(*n), Some(Node::En(Ent::Desc { concept, .. })) if matches!(legend::name_of(*concept), "Season" | "Distance" | "News" | "Reward" | "Weather" | "Day" | "Week" | "Year"))) =>
                    {
                        c.thing = Arg::Asked
                    }
                    // What a thing is, as a kind or an entry of the world's files: the plan has no word for it and carries the message
                    Some(Node::En(Ent::Kind(_) | Ent::Entry(_))) => self.standin = true,
                    _ => self.lose("quality"),
                }
                continue;
            }
            let arg = self.thing_arg(*rid, &mut of);
            if let (Some(n), Role::Theme) = (self.count, role) {
                c.qty = Some(u32::from(n));
            }
            if name == "Have" && *role == Role::Theme && matches!(self.node(*rid), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Name") {
                have_name = true;
                if let Some(o) = of.take() {
                    owner = Some(o);
                }
                continue;
            }
            let slot = match (name, role) {
                ("Be" | "Cost", Role::Theme) => if name == "Be" { &mut c.agent } else { &mut c.thing },
                (_, Role::Agent) => &mut c.agent,
                (_, Role::Theme) => &mut c.thing,
                ("Happen" | "Talk", Role::Topic) => &mut c.thing,
                (_, Role::Place) => &mut c.place,
                _ => &mut c.patient,
            };
            if *slot != Arg::None {
                self.lose("role");
            } else {
                *slot = arg;
            }
            if let Some(o) = of {
                if c.owner == Arg::None {
                    c.owner = o;
                } else {
                    self.lose("owner");
                }
            }
        }
        if must {
            let inner = std::mem::replace(&mut c.thing, Arg::None);
            c.patient = inner;
            c.thing = Arg::Thing { concept: pred, det: Det::Bare, referent: None };
            c.pred = EConcept::Need;
            c.qty = None;
        }
        if let Some(said) = be_name {
            // Read as the clause with the predicate Name: whose, and what.
            c.pred = EConcept::Name;
            c.thing = said;
            c.agent = Arg::None;
            self.standin = true;
        }
        if have_name {
            // "I have a name" read back as the clause with the predicate Name.
            c.pred = EConcept::Name;
            c.owner = owner.unwrap_or_else(|| c.agent.clone());
            c.agent = Arg::None;
        }
        match attrs.tense {
            None => {}
            Some((Tense::Now, _)) if c.time == Time::None => c.time = Time::Now,
            Some((Tense::Future, _)) if c.time == Time::None => c.time = Time::Later,
            Some((Tense::Now | Tense::Future, _)) => {}
            Some((Tense::Past, Some(-1))) if c.time == Time::None => c.time = Time::Yesterday,
            Some((Tense::Past, _)) if c.time == Time::Yesterday => {}
            Some(_) => self.lose("tense"),
        }
        Some(c)
    }
}
