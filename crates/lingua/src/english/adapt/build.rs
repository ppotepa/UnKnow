//! The builder of an MCL message from a reading: arguments, times, events and linked propositions.

use super::*;

impl Bld {
    pub(super) fn push(&mut self, n: Node) -> NodeId {
        self.nodes.push(n);
        NodeId((self.nodes.len() - 1) as u8)
    }

    pub(super) fn lose(&mut self, what: &'static str) {
        self.lost.push(what);
    }

    /// The node of an argument; none for an argument that says nothing.
    pub(super) fn arg(&mut self, a: &Arg, qty: Option<u32>, owner: Option<NodeId>) -> Option<NodeId> {
        let ent = match a {
            Arg::None => return None,
            Arg::Unknown => Ent::Unknown,
            Arg::Speaker => Ent::Speaker,
            Arg::Addressee => Ent::Addressee,
            Arg::Asked => Ent::Asked,
            // "they" of nobody in particular: the people, two or more, whom the hearer knows.
            Arg::Third(3) => match to_legend(EConcept::Person) {
                Some(c) => Ent::Desc { concept: c, count: Some(2), qualities: Vec::new(), of: None, given: true },
                None => {
                    self.lose("pronoun");
                    Ent::Unknown
                }
            },
            Arg::Third(0) if self.free => Ent::Person(1),
            Arg::Third(1) if self.free => Ent::Person(2),
            Arg::Third(2) if self.free => match to_legend(EConcept::Thing) {
                Some(c) => Ent::Desc { concept: c, count: Some(1), qualities: Vec::new(), of: None, given: true },
                None => {
                    self.lose("pronoun");
                    Ent::Unknown
                }
            },
            Arg::Third(_) => {
                self.lose("pronoun");
                Ent::Unknown
            }
            Arg::Name(s) => {
                if (self.free || good_name(s)) && (self.names.len() < mcl::MAX_NAMES || self.names.contains(s)) {
                    let k = match self.names.iter().position(|n| n == s) {
                        Some(k) => k,
                        None => {
                            self.names.push(s.clone());
                            self.names.len() - 1
                        }
                    };
                    Ent::Name(k as u8)
                } else {
                    self.lose("name");
                    Ent::Unknown
                }
            }
            Arg::Thing { concept, det, referent } => {
                let of = match (owner, det) {
                    (Some(o), _) => Some(o),
                    (None, Det::My) => Some(self.push(Node::En(Ent::Speaker))),
                    (None, Det::Your) => Some(self.push(Node::En(Ent::Addressee))),
                    (None, Det::His | Det::Her | Det::Their) => {
                        self.lose("possessive");
                        None
                    }
                    _ => None,
                };
                // Dragons, spoken of as a kind: "Dragons live in the mountains." (docs/lingua.md 22.16). The beasts that were
                // read as a plural description before stay as they were.
                let kind = *concept == EConcept::Dragon && of.is_none() && *det == Det::Bare && qty.is_none();
                match (referent, to_legend(*concept)) {
                    (Some(id), Some(_)) if lexicon::is_person(*concept) => Ent::Person(*id),
                    (_, Some(c)) if kind => Ent::Kind(c),
                    // A thing or a place the town knows by number is told by its kind (and how many):
                    // the number is not said, and the composer cannot say a kind from a number.
                    (_, Some(c)) => Ent::Desc {
                        concept: c,
                        // "this morning": the one morning that is now.
                        count: if *det == Det::This && (is_day_word(*concept) || *concept == crate::english::Concept::Place) { Some(1) } else { qty.and_then(|n| u16::try_from(n).ok()) },
                        qualities: if of.is_none() && !is_open_pronoun(*concept, *det, qty) && is_plural_group(*concept, *det, qty) { plural_quality().into_iter().collect() } else { Vec::new() },
                        of,
                        given: matches!(det, Det::The | Det::This | Det::That | Det::My | Det::Your | Det::His | Det::Her | Det::Their),
                    },
                    (_, None) => {
                        self.lose("concept");
                        Ent::Unknown
                    }
                }
            }
        };
        Some(self.push(Node::En(ent)))
    }

    /// "Do wolves exist?": a beast in the plural with no number that exists is spoken of as a kind.
    pub(super) fn kind_of_plural(&mut self, id: NodeId) {
        let plural = plural_quality();
        let kind = match &self.nodes[id.0 as usize] {
            Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false })
                if legend::get(*concept).map(|e| e.class) == Some(Class::Animal)
                    && !qualities.is_empty()
                    && qualities.iter().all(|q| Some(*q) == plural) => Some(*concept),
            _ => None,
        };
        if let Some(c) = kind {
            self.nodes[id.0 as usize] = Node::En(Ent::Kind(c));
        }
    }

    /// Puts a node in the first of these roles that the event takes and has not got.
    pub(super) fn put(&mut self, roles: &mut Vec<(Role, NodeId)>, cands: &[Role], ok: &dyn Fn(Role) -> bool, id: NodeId, loss: &'static str) {
        for r in cands {
            if ok(*r) && !roles.iter().any(|(k, _)| k == r) {
                roles.push((*r, id));
                return;
            }
        }
        self.lose(loss);
    }

    pub(super) fn time(&mut self, t: &Time, roles: &mut Vec<(Role, NodeId)>, attrs: &mut Attrs) {
        let day = |b: &mut Bld, name: &str, roles: &mut Vec<(Role, NodeId)>| {
            if let Some(c) = legend::concept(name) {
                let id = b.push(Node::En(desc(c)));
                roles.push((Role::Time, id));
            }
        };
        match t {
            Time::None => {}
            Time::Now => attrs.tense = Some((Tense::Now, None)),
            Time::Tonight => roles.push((Role::Time, self.push(Node::En(tonight())))),
            Time::Today => {
                attrs.tense = Some((Tense::Now, None));
                day(self, "Today", roles);
            }
            Time::Tomorrow => {
                attrs.tense = Some((Tense::Future, None));
                day(self, "Tomorrow", roles);
            }
            Time::Yesterday => {
                attrs.tense = Some((Tense::Past, None));
                day(self, "Yesterday", roles);
            }
            Time::Day(n) => {
                let id = self.push(Node::Nu { n: *n, coins: false });
                roles.push((Role::Time, id));
            }
            Time::Weekday(w) => {
                if let Some(l) = to_legend(*w) {
                    let id = self.push(Node::En(desc(l)));
                    roles.push((Role::Time, id));
                }
            }
            Time::Later => attrs.tense = Some((Tense::Future, None)),
            Time::Earlier => {
                attrs.tense = Some((Tense::Past, None));
                day(self, "Earlier", roles);
            }
            Time::Ago(n) => {
                attrs.tense = Some((Tense::Past, None));
                roles.push((Role::Time, self.push(Node::En(super::days_ago(*n)))));
            }
            // "until tomorrow" (6L8): the inner time in the until role
            Time::Until(inner) => {
                let (mut inner_roles, mut inner_attrs) = (Vec::new(), Attrs::NONE);
                self.time(inner, &mut inner_roles, &mut inner_attrs);
                roles.extend(inner_roles.into_iter().map(|(r, id)| (if r == Role::Time { Role::Until } else { r }, id)));
            }
        }
    }

    /// Builds the event of a clause at the slot `at`.
    pub(super) fn event(&mut self, c: &Content, at: NodeId) {
        if self.main.is_none() {
            self.main = Some(at);
        }
        if c.pred == EConcept::Name {
            return self.name_clause(c, at);
        }
        if matches!(c.pred, EConcept::Want | EConcept::Need) {
            if let Arg::Thing { concept: inner, .. } = &c.thing {
                if inner.is_verb() {
                    return self.infinitive(c, *inner, at);
                }
            }
        }
        let Some(concept) = to_legend(c.pred) else {
            self.lose("concept");
            self.nodes[at.0 as usize] = nx();
            return;
        };
        if legend::get(concept).map(|e| e.class) != Some(Class::Event) {
            self.lose("predicate");
            self.nodes[at.0 as usize] = nx();
            return;
        }
        let sig = legend::signature(concept);
        let ok = |r: Role| crate::english::any_deed(r) || sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
        let mut roles: Vec<(Role, NodeId)> = Vec::new();
        let mut attrs = Attrs { negative: c.neg, ..Attrs::NONE };
        let owner = self.arg(&c.owner, None, None);
        let be = legend::name_of(concept) == "Be";
        let cost = legend::name_of(concept) == "Cost";
        if let Some(id) = self.arg(&c.agent, None, None) {
            if c.pred == EConcept::Exist {
                self.kind_of_plural(id);
            }
            let cands: &[Role] = if be || cost { &[Role::Theme] } else { &[Role::Agent] };
            self.put(&mut roles, cands, &ok, id, "role");
        }
        if c.open_participant {
            self.lose("unresolved participant role");
        }
        for (role, participant) in &c.participants {
            if let Some(id) = self.arg(participant, None, None) {
                self.put(&mut roles, &[*role], &ok, id, "role");
            }
        }
        if let Some(id) = self.arg(&c.patient, None, None) {
            // "Do you have a family?": the family a person has is the theme of `Have`
            let kin = matches!(c.patient, Arg::Thing { concept: EConcept::Family, .. });
            let cands: &[Role] = if kin {
                &[Role::Theme]
            } else if c.pred == EConcept::Look {
                // "Are you looking for me?": whom one looks for is what the look is for
                &[Role::Theme]
            } else if c.pred == EConcept::Build && c.patient == Arg::Asked {
                // "How goes the road?": how much of it is built
                &[Role::Amount]
            } else if self.free {
                &[Role::Recipient, Role::Patient, Role::Goal, Role::Source, Role::Topic]
            } else {
                &[Role::Recipient, Role::Patient, Role::Goal, Role::Source]
            };
            self.put(&mut roles, cands, &ok, id, "role");
        }
        let long = !be && matches!(&c.thing, Arg::Thing { concept: EConcept::Duration, det, .. }
            if !ok(Role::Theme) || (*det == Det::Bare && c.qty.is_none()));
        let thing_is_desc = matches!(c.thing, Arg::Thing { .. });
        if long {
            // "How long have you lived here?": the duration is the time, and its amount is asked
            if let Some(d) = legend::concept("Duration") {
                let id = self.push(Node::En(desc(d)));
                roles.push((Role::Time, id));
            }
        } else if c.thing == Arg::Unknown && c.quality.is_some() {
            // "Is there a shop nearby?": the quality is said, so the "there" has no place of its own to fill
        } else if let Some(id) = self.arg(&c.thing, if thing_is_desc { c.qty } else { None }, owner) {
            // "What happened?", "What are people talking about?": what happens or is talked of is the topic
            // what one is told, asked, remembers or talks of is the topic, a person or a thing as well as a fact (decision 59)
            let cands: &[Role] = if matches!(c.pred, EConcept::Happen | EConcept::Talk | EConcept::Know |
                EConcept::Say | EConcept::Tell | EConcept::Ask | EConcept::Remember) { &[Role::Topic] } else { &[Role::Theme, Role::Quality] };
            let cands: &[Role] = if self.free && cands.len() > 1 { &[Role::Theme, Role::Quality, Role::Purpose] } else { cands };
            // "What did I kill?", "What did you promise me?": an event with no theme has what is asked as its patient, or as its topic
            let cands: &[Role] = if c.thing == Arg::Asked && !ok(Role::Theme) && cands[0] == Role::Theme { &[Role::Patient, Role::Topic, Role::Quality] } else { cands };
            // "If I kill the boar": a named deed with no theme takes its thing as the patient; what is said stays no topic
            let cands: &[Role] = if c.patient == Arg::None && !ok(Role::Theme) && ok(Role::Patient) && cands[0] == Role::Theme { &[Role::Patient] } else { cands };
            self.put(&mut roles, cands, &ok, id, "role");
        } else if let (Some(o), false) = (owner, matches!(c.owner, Arg::None)) {
            // An owner with no thing to hold: it is the possessor of nothing here.
            let _ = o;
            // "Where is your axe?": the owner is already the "your" of the thing the clause is about
            let said_by_det = matches!((&c.owner, &c.agent), (Arg::Addressee, Arg::Thing { det: Det::Your, .. }) | (Arg::Speaker, Arg::Thing { det: Det::My, .. }));
            if !(self.free && said_by_det) {
                self.lose("owner");
            }
        }
        if let Some(id) = self.arg(&c.place, None, None) {
            self.put(&mut roles, &[Role::Place], &ok, id, "role");
        }
        if !thing_is_desc {
            if let Some(n) = c.qty {
                let id = self.push(Node::Nu { n, coins: false });
                self.put(&mut roles, &[Role::Amount], &ok, id, "qty");
            }
        }
        if let Some(n) = c.coins {
            // "I have two coins.": the coins counted are the thing had, when the line names no other
            let needs_theme = sig.needs.iter().any(|alt| alt.as_slice() == [Role::Theme]);
            let money_lent = matches!(c.pred, EConcept::Borrow | EConcept::Lend);
            if needs_theme && !money_lent && super::super::graph::defaults::implied() && c.thing == Arg::None && !roles.iter().any(|(r, _)| *r == Role::Theme) {
                if let Some(coin) = legend::concept("Coin") {
                    let id = self.push(Node::En(desc(coin)));
                    roles.push((Role::Theme, id));
                }
            }
            let id = self.push(Node::Nu { n, coins: true });
            let role = if matches!(c.pred, EConcept::Borrow | EConcept::Lend) && c.thing == Arg::None {
                Role::Theme
            } else { Role::Amount };
            self.put(&mut roles, &[role], &ok, id, "coins");
        }
        if let Some(q) = c.quality {
            match quality_concept(q).and_then(legend::concept) {
                Some(qc) => {
                    let id = self.push(Node::En(desc(qc)));
                    self.put(&mut roles, &[Role::Quality], &ok, id, "quality");
                }
                None => self.lose("quality"),
            }
        }
        if c.ongoing {
            attrs.aspect = Some(Aspect::Ongoing);
        }
        if let Some(f) = &c.frame {
            attrs.tense = f.tense.map(|t| (t, None));
            attrs.aspect = f.aspect.or(attrs.aspect);
            attrs.modality = f.modality;
        }
        self.time(&c.time, &mut roles, &mut attrs);
        self.finish_event(concept, roles, attrs, at);
    }

    pub(super) fn finish_event(&mut self, concept: Concept, mut roles: Vec<(Role, NodeId)>, attrs: Attrs, at: NodeId) {
        // A clause with the asked thing in it ("Who asked you?") is a question: what it lacks is unknown, not an empty proposition.
        let asked = roles.iter().any(|(_, n)| matches!(self.nodes.get(n.0 as usize), Some(Node::En(Ent::Asked))));
        let sig = legend::signature(concept);
        for alt in sig.needs {
            if !alt.iter().any(|r| roles.iter().any(|(k, _)| k == r)) {
                let r = alt[0];
                let id = if sig.proposition.contains(&r) && !asked { self.push(nx()) } else { self.push(Node::En(Ent::Unknown)) };
                roles.push((r, id));
            }
        }
        self.nodes[at.0 as usize] = Node::Ev { concept, roles, attrs };
    }

    /// "What is your name?" and "My name is Ilka": the owner has the name.
    pub(super) fn name_clause(&mut self, c: &Content, at: NodeId) {
        let Some(have) = legend::concept("Have") else { return };
        let holder = self.arg(&c.owner, None, None).or_else(|| self.arg(&c.agent, None, None));
        let holder = holder.unwrap_or_else(|| self.push(Node::En(Ent::Unknown)));
        let name = legend::concept("Name").map(|n| Ent::Desc { concept: n, count: None, qualities: Vec::new(), of: Some(holder), given: false });
        let theme = match (&c.thing, name) {
            (Arg::Asked, _) => self.push(Node::En(Ent::Asked)),
            (Arg::Name(_), _) => self.arg(&c.thing, None, None).unwrap_or(holder),
            (_, Some(d)) => self.push(Node::En(d)),
            _ => holder,
        };
        let mut attrs = Attrs { negative: c.neg, ..Attrs::NONE };
        let mut roles = vec![(Role::Agent, holder), (Role::Theme, theme)];
        self.time(&c.time, &mut roles, &mut attrs);
        self.finish_event(have, roles, attrs, at);
    }

    /// "I want to buy bread", "I need to go": the inner verb with the speaker's wish or duty.
    pub(super) fn infinitive(&mut self, c: &Content, inner: EConcept, at: NodeId) {
        let mut ic = Content::new(inner);
        ic.agent = if c.inner_agent == Arg::None { c.agent.clone() } else { c.inner_agent.clone() };
        if infinitive_person_object(inner, &c.patient) {
            ic.patient = c.patient.clone();
        } else {
            ic.thing = c.patient.clone();
        }
        ic.owner = c.owner.clone();
        ic.qty = c.qty;
        ic.place = c.place.clone();
        ic.time = c.time.clone();
        let need = c.pred == EConcept::Need;
        if need {
            ic.neg = c.neg;
            self.event(&ic, at);
            if let Node::Ev { attrs, .. } = &mut self.nodes[at.0 as usize] {
                attrs.modality = Modality::Must;
            }
        } else {
            let ev = self.push(nx());
            self.event(&ic, ev);
            let holder = match self.arg(&c.agent, None, None) {
                Some(h) => h,
                None => self.push(Node::En(Ent::Unknown)),
            };
            let wants = Node::Op { op: Op::Wants, args: vec![holder, ev] };
            if c.neg {
                let w = self.push(wants);
                self.nodes[at.0 as usize] = Node::Op { op: Op::Not, args: vec![w] };
            } else {
                self.nodes[at.0 as usize] = wants;
            }
        }
    }

    /// A clause, with its reason when it has one.
    pub(super) fn proposition(&mut self, c: &Content, at: NodeId) {
        if let Some(link) = &c.link {
            return self.linked(c, link, at);
        }
        match &c.reason {
            Some(r) => {
                let (effect, cause) = (self.push(nx()), self.push(nx()));
                let mut main = c.clone();
                main.reason = None;
                self.event(&main, effect);
                self.event(r, cause);
                self.nodes[at.0 as usize] = Node::Op { op: Op::Because, args: vec![effect, cause] };
            }
            None => self.event(c, at),
        }
    }

    /// A clause with a construction over it (packet 5L4): a condition (the clause is the
    /// consequence), a joining or time clause (the clause is the first), a held belief.
    pub(super) fn linked(&mut self, c: &Content, link: &super::super::Link, at: NodeId) {
        if let (Op::Not, [inner]) = (link.op, link.others.as_slice()) {
            let id = self.push(nx());
            self.proposition(inner, id);
            self.nodes[at.0 as usize] = Node::Op { op: Op::Not, args: vec![id] };
            return;
        }
        let mut base = c.clone();
        base.link = None;
        let me = self.push(nx());
        self.proposition(&base, me);
        let others: Vec<NodeId> = link
            .others
            .iter()
            .map(|o| {
                let id = self.push(nx());
                self.proposition(o, id);
                id
            })
            .collect();
        let args = match link.op {
            Op::If(_) => others.iter().copied().chain([me]).collect(),
            Op::Believes | Op::Knows | Op::Says | Op::AsksWhether => {
                let holder = self.arg(&link.holder, None, None).unwrap_or_else(|| self.push(Node::En(Ent::Unknown)));
                vec![holder, me]
            }
            _ => std::iter::once(me).chain(others).collect(),
        };
        self.nodes[at.0 as usize] = Node::Op { op: link.op, args };
    }

    pub(super) fn asked_nodes(&self) -> Vec<usize> {
        (0..self.nodes.len()).filter(|i| matches!(self.nodes[*i], Node::En(Ent::Asked))).collect()
    }
}
