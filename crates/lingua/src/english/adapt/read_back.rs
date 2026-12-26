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
            Ent::Kind(c) => match self.concept(*c) {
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
                // a beast nobody has made out is written with the count 0: it is "an animal", never "zero boars"
                if *count == Some(0) && legend::get(*concept).is_some_and(|e| e.class == Class::Animal) {
                    self.count = None;
                    return Arg::Thing { concept: EConcept::Animal, det: Det::A, referent: None };
                }
                if *given && *count == Some(2) && self.concept(*concept) == Some(EConcept::Person) && of.is_none() {
                    self.count = None;
                    return Arg::Third(3);
                }
                if *given && *count == Some(1) && self.concept(*concept) == Some(EConcept::Thing) && of.is_none() {
                    self.count = None;
                    return Arg::Third(2);
                }
                // "I'll take it.": the thing in view, not named again
                if self.heard && *given && count.is_none() && qualities.is_empty() && of.is_none() && self.concept(*concept) == Some(EConcept::Thing) {
                    return Arg::Third(2);
                }
                match self.concept(*concept) {
                    Some(c) => {
                        // The determiner is the English side's own choice: the hearer knows it, it is
                        // counted, it is a mass ("some" asked for, else none) or one of a kind.
                        let this = *given && *count == Some(1) && (is_day_word(c) || matches!(c, EConcept::Place | EConcept::Town));
                        let det = if this {
                            self.count = None;
                            Det::This
                        } else if self.heard && *given && *det_of == Some(Arg::Speaker) {
                            Det::My
                        } else if self.heard && *given && *det_of == Some(Arg::Addressee) {
                            Det::Your
                        } else if *given {
                            Det::The
                        } else if count.is_some() {
                            Det::Bare
                        } else if of.is_none() && qualities.is_empty() && matches!(c, EConcept::Thing | EConcept::Person) {
                            // "something", "someone": the plain description
                            Det::Open
                        } else if plural && !lexicon::entry(c).mass {
                            // a plural with no number: "apples", or "some apples" where a request needs the article
                            if !self.heard && matches!(self.m.act, mcl::Act::Request | mcl::Act::Order | mcl::Act::Invite) { Det::Some } else { Det::Bare }
                        } else if lexicon::entry(c).mass {
                            if !self.heard && matches!(self.m.act, mcl::Act::Request | mcl::Act::Order | mcl::Act::Invite) { Det::Some } else { Det::Bare }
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
            // "tonight" as the reader of roles writes it ("D Night given"): the older reader calls it today
            Some(Node::En(Ent::Desc { concept, count: None, given: true, .. })) if legend::name_of(*concept) == "Night" => c.time = Time::Today,
            Some(Node::En(Ent::Desc { concept, count: Some(n @ 2..=7), .. })) if legend::name_of(*concept) == "Earlier" => c.time = Time::Ago(*n as u8),
            Some(Node::En(Ent::Desc { concept, .. })) => match legend::name_of(*concept) {
                "Today" => c.time = Time::Today,
                "Tomorrow" => c.time = Time::Tomorrow,
                "Yesterday" => c.time = Time::Yesterday,
                "Earlier" => c.time = Time::Earlier,
                "Duration" => c.thing = Arg::Thing { concept: EConcept::Duration, det: Det::Bare, referent: None },
                _ => match self.concept(*concept).filter(|w| super::super::analyze::is_weekday(*w)) {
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

    /// What is known, said or asked about: the one or the thing, and what is asked of it ("What do you know about iron?").
    fn about(&mut self, id: NodeId, c: &mut Content) {
        let mut ignore = None;
        if let Some(Node::Ev { roles, .. }) = self.node(id) {
            let role = |role: Role| roles.iter().find(|(r, _)| *r == role).map(|(_, n)| *n);
            if let (Some(theme), Some(asked)) = (role(Role::Theme), role(Role::Quality)) {
                if self.node(asked) == Some(&Node::En(Ent::Asked)) {
                    c.patient = self.thing_arg(theme, &mut ignore);
                    c.thing = Arg::Asked;
                    return;
                }
            }
            return self.lose("role");
        }
        // "Go on.": what was being said, not named again
        if self.heard && matches!(self.node(id), Some(Node::Nx { .. })) {
            return;
        }
        let arg = self.thing_arg(id, &mut ignore);
        if let (Some(owner), true) = (ignore, self.heard && c.owner == Arg::None) {
            c.owner = owner;
        }
        let slot = if c.thing == Arg::None { &mut c.thing } else { &mut c.patient };
        if *slot == Arg::None { *slot = arg } else { self.lose("role") }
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
        // "I do not feel well.": how a speaker feels is how they are, which the plan has a word for
        let known = self.concept(*concept).or((self.heard && name == "Feel").then_some(EConcept::Be));
        let Some(pred) = known.or_else(|| standin(*concept)) else {
            self.lose("concept");
            return None;
        };
        if known.is_none() {
            self.standin = true;
        }
        if legend::get(*concept).map(|e| e.class) != Some(Class::Event) {
            self.lose("predicate");
            return None;
        }
        let mut c = Content::new(pred);
        c.neg = attrs.negative;
        // "I have a horse.", "Sing a song.": an event or a thing the plan has no word for was understood all the same. The plan
        // names the event alone, with no role left open that the hearer would ask about, and carries the message.
        let beyond = |id: &NodeId| matches!(self.node(*id), Some(Node::En(Ent::Entry(_))));
        let asked = roles.iter().find(|(_, id)| self.node(*id) == Some(&Node::En(Ent::Asked))).map(|(r, _)| *r);
        if self.heard && ((self.standin && asked.is_none()) || name != "Tell" && roles.iter().any(|(r, id)| *r != Role::Quality && beyond(id))) {
            self.standin = true;
            self.asked = asked.and_then(|r| match r {
                Role::Place | Role::Goal | Role::Source => Some(Wh::Where),
                Role::Agent | Role::Recipient => Some(Wh::Who),
                Role::Time => Some(Wh::When),
                Role::Cause => Some(Wh::Why),
                Role::Amount => Some(Wh::HowMany),
                _ => None,
            });
            return Some(c);
        }
        // "Who are you?" (`Be`, the theme asked, the one addressed as what they are) asks the listener's name.
        let is = |role: Role, ent: Ent| roles.iter().any(|(r, n)| *r == role && self.node(*n) == Some(&Node::En(ent.clone())));
        let theme_asked = is(Role::Theme, Ent::Asked);
        let addressed = is(Role::Theme, Ent::Addressee);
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
        // "What is the reward?": the older plan asks of the thing what it is
        if self.heard && name == "Be" && roles.len() == 2 && theme_asked {
            let what = roles.iter().find(|(r, _)| *r == Role::Quality).map(|(_, id)| *id);
            let thing = |id: &NodeId| matches!(self.node(*id), Some(Node::En(Ent::Desc { concept, of: None, given: true, .. })) if legend::get(*concept).is_some_and(|e| !matches!(e.class, Class::Person | Class::Trade | Class::Relation)));
            let what = what.filter(thing);
            if let Some(id) = what {
                c.agent = self.thing_arg(id, &mut None);
                c.thing = Arg::Asked;
                return Some(c);
            }
        }
        // "Who is Ada?": a named one of whom it is asked what they are
        if self.heard && name == "Be" && !attrs.negative && matches!(attrs.tense, None | Some((Tense::Now, _))) && roles.len() == 2
            && roles.iter().any(|(r, id)| *r == Role::Quality && self.node(*id) == Some(&Node::En(Ent::Asked))) {
            let named = roles.iter().find(|(r, id)| *r == Role::Theme && matches!(self.node(*id), Some(Node::En(Ent::Name(_))))).map(|(_, id)| *id);
            if let Some(id) = named {
                c.agent = self.thing_arg(id, &mut None);
                c.thing = Arg::Asked;
                self.asked = Some(Wh::Who);
                return Some(c);
            }
            // "What's up?": how the one addressed is, the content of "How are you?"
            if addressed {
                self.asked = Some(Wh::What);
                return Some(crate::english::analyze::wellbeing());
            }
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
                    // "Will you go with me?": the one gone with stands as the thing of the older plan
                    if self.heard && name == "Go" && c.thing == Arg::None {
                        c.thing = person;
                        continue;
                    }
                    // "Make me a spear.": the one a thing is made for stands as the one the older plan does the deed to
                    if self.heard && matches!(name, "Make" | "Build" | "Repair") && *role == Role::Beneficiary && c.patient == Arg::None {
                        c.patient = person;
                        continue;
                    }
                    c.participants.push((*role, person));
                    continue;
                }
                Role::Topic if matches!(name, "Happen" | "Talk") => {}
                // "I will pay you 5 coins for the axe.": the thing paid for
                Role::Purpose if self.heard && name == "Pay" && c.thing == Arg::None => {
                    c.thing = self.thing_arg(*rid, &mut of);
                    continue;
                }
                // "I will kill the boar for 40 coins.": a sum a deed is done for is its price
                Role::Purpose if self.heard && matches!(self.node(*rid), Some(Node::Nu { coins: true, .. })) => {
                    if let Some(Node::Nu { n, .. }) = self.node(*rid) {
                        c.coins = Some(*n);
                    }
                    continue;
                }
                Role::Topic if self.heard && name == "Tell" => {}
                Role::Topic if self.heard && matches!(name, "Know" | "Say" | "Hear" | "Ask") => {
                    self.about(*rid, &mut c);
                    continue;
                }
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
                // "Why are you sad?"
                Role::Cause if self.heard && self.node(*rid) == Some(&Node::En(Ent::Asked)) => {
                    self.asked = Some(Wh::Why);
                    continue;
                }
                _ => {
                    self.lose("role");
                    continue;
                }
            }
            // "Go on.": what was being said, not named again
            if self.heard && matches!(self.node(*rid), Some(Node::Nx { .. })) {
                continue;
            }
            if *role == Role::Theme && (self.heard || matches!(name, "Borrow" | "Lend")) {
                if let Some(Node::Nu { n, coins: true }) = self.node(*rid) {
                    c.coins = Some(*n);
                    continue;
                }
            }
            if *role == Role::Amount {
                match self.node(*rid) {
                    Some(Node::Nu { n, coins: true }) => c.coins = Some(*n),
                    Some(Node::Nu { n, coins: false }) => c.qty = Some(*n),
                    // How much of a thing is built is how far the work on it has got, which the older plan asks as the one the
                    // deed is done to ("How goes the road?").
                    Some(Node::En(Ent::Asked)) if name == "Build" => {
                        c.patient = Arg::Asked;
                        if c.agent == Arg::Unknown {
                            c.agent = Arg::None;
                        }
                        self.asked = Some(Wh::What);
                    }
                    Some(Node::En(Ent::Asked)) => {
                        let how_much = matches!(c.pred, EConcept::Cost | EConcept::Pay) || roles.iter().any(|(r, n)| *r == Role::Time && matches!(self.node(*n), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Duration"));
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
                        // "I am a baker.": what one is, as the thing the older reader has beside "be"
                        None if self.heard && c.thing == Arg::None && self.concept(*q).is_some() => {
                            c.thing = self.thing_arg(*rid, &mut of);
                            // "This is my notebook."
                            if let (Some(o), Arg::None) = (of.take(), &c.owner) {
                                c.owner = o;
                            }
                        }
                        None => self.lose("quality"),
                    },
                    // "What season is it?", "How far is the inn?": the thing asked is the quality of the season or the distance
                    Some(Node::En(Ent::Asked))
                        if roles.iter().any(|(r, n)| *r != Role::Time && matches!(self.node(*n), Some(Node::En(Ent::Desc { concept, .. })) if self.heard || matches!(legend::name_of(*concept), "Season" | "Distance" | "News" | "Reward" | "Weather" | "Day" | "Week" | "Year"))) =>
                    {
                        c.thing = Arg::Asked
                    }
                    // What a thing is, as a kind or an entry of the world's files: the plan has no word for it and carries the message
                    Some(Node::En(Ent::Kind(_) | Ent::Entry(_))) => self.standin = true,
                    _ => self.lose("quality"),
                }
                continue;
            }
            // Where one is, comes from or goes to, or whom one pays, is not said ("Come here.", "I will pay tomorrow."): the older
            // reader has nothing there.
            if self.heard && matches!(role, Role::Goal | Role::Source | Role::Place | Role::Recipient) && self.node(*rid) == Some(&Node::En(Ent::Unknown)) {
                continue;
            }
            let arg = self.thing_arg(*rid, &mut of);
            if let (Some(n), Role::Theme) = (self.count, role) {
                c.qty = Some(u32::from(n));
            }
            // "I am Tom.": the clause with the predicate Name, whose and what
            if self.heard && name == "Have" && *role == Role::Theme && matches!(self.node(*rid), Some(Node::En(Ent::Name(_)))) {
                be_name = Some(self.thing_arg(*rid, &mut of));
                owner = Some(c.agent.clone());
                continue;
            }
            if name == "Have" && *role == Role::Theme && matches!(self.node(*rid), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Name") {
                have_name = true;
                if let Some(o) = of.take() {
                    owner = Some(o);
                }
                continue;
            }
            // "I need a hot bread.": a quality said of the thing is the clause's quality, as the older reader has it
            if self.heard && *role == Role::Theme && c.quality.is_none() {
                if let Some(Node::En(Ent::Desc { qualities, .. })) = self.node(*rid) {
                    c.quality = qualities.iter().filter(|q| Some(**q) != plural_quality()).find_map(|q| quality_of(legend::name_of(*q)));
                }
            }
            let person = super::super::analyze::is_person_arg(&arg);
            let slot = match (name, role) {
                // "I come from Oakfield.", "Go to the inn.": a place; "Come with me.": the one gone with
                ("Come" | "Go" | "Leave" | "Arrive" | "Travel" | "Follow", Role::Goal | Role::Source) if self.heard => {
                    // "from the farm": the typed end beside the flat place, as the older reader gives it
                    if *role == Role::Source && matches!(arg, Arg::Thing { .. }) {
                        c.participants.push((Role::Source, arg.clone()));
                    }
                    if matches!(arg, Arg::Speaker | Arg::Addressee) { &mut c.thing } else { &mut c.place }
                }
                (_, Role::Patient) if self.heard && !person && c.thing == Arg::None => &mut c.thing,
                ("Be" | "Cost", Role::Theme) => if name == "Be" { &mut c.agent } else { &mut c.thing },
                (_, Role::Agent) => &mut c.agent,
                (_, Role::Theme) => &mut c.thing,
                ("Happen" | "Talk" | "Tell", Role::Topic) => &mut c.thing,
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
            if let Some(whose) = owner.take() {
                c.owner = whose;
            }
        }
        if have_name {
            // "I have a name" read back as the clause with the predicate Name.
            c.pred = EConcept::Name;
            c.owner = owner.unwrap_or_else(|| c.agent.clone());
            c.agent = Arg::None;
        }
        // The older reader has a person who is no doer as the patient ("I see the keeper.", "Do you have a family?").
        if self.heard && !matches!(name, "Be" | "Cost" | "Come" | "Go" | "Leave") && c.pred != EConcept::Name && c.patient == Arg::None && super::super::analyze::is_person_arg(&c.thing) {
            c.patient = std::mem::replace(&mut c.thing, Arg::None);
        }
        match attrs.tense {
            None => {}
            // The older reader writes a time only where the line says one ("now", "yesterday"); the tense of the verb is none, and
            // stands in the frame of a heard line.
            Some((Tense::Now | Tense::Past, _)) if self.heard => {}
            Some((Tense::Future, _)) if self.heard && self.m.act != mcl::Act::Assert => {}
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
