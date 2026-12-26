//! The builder of a spoken line.

use super::*;

impl B {
    pub(super) fn push(&mut self, n: Node) -> NodeId {
        self.nodes.push(n);
        NodeId((self.nodes.len() - 1) as u8)
    }

    /// The node of a noun group; `qty` counts it when it is a kind, `owner` is whose it is.
    pub(super) fn np(&mut self, n: &Np, qty: Option<u32>, owner: Option<NodeId>) -> NodeId {
        let asking = self.asking;
        let kind = |b: &mut B, c: EConcept, det: Det, referent: Option<u32>| -> Ent {
            let of = match (owner, det) {
                (Some(o), _) => Some(o),
                (None, Det::My) => Some(b.push(Node::En(Ent::Speaker))),
                (None, Det::Your) => Some(b.push(Node::En(Ent::Addressee))),
                (None, Det::His | Det::Her | Det::Their) => {
                    b.lost = true;
                    None
                }
                _ => None,
            };
            // Dragons, spoken of as a kind (as the reader makes them, docs/lingua.md 22.16)
            let as_kind = c == EConcept::Dragon && of.is_none() && det == Det::Bare && qty.is_none();
            match (referent, to_legend(c)) {
                (Some(id), Some(_)) if lexicon::is_person(c) => Ent::Person(id),
                (_, Some(concept)) if as_kind => Ent::Kind(concept),
                (_, Some(concept)) => Ent::Desc {
                    concept,
                    count: if det == Det::This && is_day_word(c) { Some(1) } else { qty.and_then(|n| u16::try_from(n).ok()) },
                    qualities: if of.is_none() && super::super::adapt::is_plural_group(c, det, qty) { super::super::adapt::plural_quality().into_iter().collect() } else { Vec::new() },
                    of,
                    given: matches!(det, Det::The | Det::This | Det::That | Det::My | Det::Your | Det::His | Det::Her | Det::Their),
                },
                (_, None) => {
                    b.lost = true;
                    Ent::Unknown
                }
            }
        };
        let ent = match n {
            Np::Speaker => Ent::Speaker,
            Np::Addressee => Ent::Addressee,
            Np::Asked => if asking { Ent::Asked } else { Ent::Unknown },
            Np::Unknown => Ent::Unknown,
            Np::They | Np::Third(3) => match to_legend(EConcept::Person) {
                Some(c) => Ent::Desc { concept: c, count: Some(2), qualities: Vec::new(), of: None, given: true },
                None => Ent::Unknown,
            },
            Np::Third(2) => match to_legend(EConcept::Thing) {
                Some(c) => Ent::Desc { concept: c, count: Some(1), qualities: Vec::new(), of: None, given: true },
                None => {
                    self.lost = true;
                    Ent::Unknown
                }
            },
            Np::Third(_) | Np::Dummy => {
                self.lost = true;
                Ent::Unknown
            }
            Np::Name(s) => {
                if good_name(s) && (self.names.len() < mcl::MAX_NAMES || self.names.contains(s)) {
                    let k = match self.names.iter().position(|x| x == s) {
                        Some(k) => k,
                        None => {
                            self.names.push(s.clone());
                            self.names.len() - 1
                        }
                    };
                    Ent::Name(k as u8)
                } else {
                    self.lost = true;
                    Ent::Unknown
                }
            }
            Np::Bare(c) => kind(self, *c, Det::Bare, None),
            Np::Some(c) => kind(self, *c, Det::Some, None),
            Np::A(c) => kind(self, *c, Det::A, None),
            Np::The(c) => kind(self, *c, Det::The, None),
            Np::This(c) => kind(self, *c, Det::This, None),
            Np::Det(c, d, r) => kind(self, *c, *d, *r),
            Np::It(_, id) => Ent::Thing(*id),
            Np::Site(_, id) => Ent::Place(*id),
        };
        self.push(Node::En(ent))
    }

    /// A clause, with its reason or its construction when it has one.
    pub(super) fn proposition(&mut self, s: &Say, at: usize) {
        let Some(pred) = s.event else {
            self.nodes[at] = Node::En(Ent::Unknown);
            return;
        };
        if let Some(link) = &s.link {
            if let (Op::Not, [inner]) = (link.op, link.others.as_slice()) {
                let id = self.push(nx());
                self.proposition(inner, usize::from(id.0));
                self.nodes[at] = Node::Op { op: Op::Not, args: vec![id] };
                return;
            }
            let base = Say { link: None, ..s.clone() };
            let me = self.push(nx());
            self.proposition(&base, me.0 as usize);
            let others: Vec<NodeId> = link
                .others
                .iter()
                .map(|o| {
                    let id = self.push(nx());
                    self.proposition(o, id.0 as usize);
                    id
                })
                .collect();
            let args = match link.op {
                Op::If(_) => others.iter().copied().chain([me]).collect(),
                Op::Believes | Op::Knows | Op::Says => {
                    let holder = match &link.holder {
                        Some(h) => self.np(h, None, None),
                        None => self.push(Node::En(Ent::Unknown)),
                    };
                    vec![holder, me]
                }
                _ => std::iter::once(me).chain(others).collect(),
            };
            self.nodes[at] = Node::Op { op: link.op, args };
            return;
        }
        match &s.reason {
            Some(r) => {
                let (effect, cause) = (self.push(nx()), self.push(nx()));
                let main = Say { reason: None, ..s.clone() };
                self.event(&main, pred, effect.0 as usize);
                let rp = r.event.unwrap_or(EConcept::Be);
                self.event(r, rp, cause.0 as usize);
                self.nodes[at] = Node::Op { op: Op::Because, args: vec![effect, cause] };
            }
            None => self.event(s, pred, at),
        }
    }

    /// The question asks exactly one thing, by the question word when the clause does not.
    pub(super) fn fix_question(&mut self, wh: Wh) -> bool {
        let found: Vec<usize> = (0..self.nodes.len()).filter(|i| matches!(self.nodes[*i], Node::En(Ent::Asked))).collect();
        for i in found.iter().skip(1) {
            self.nodes[*i] = Node::En(Ent::Unknown);
            self.lost = true;
        }
        if !found.is_empty() {
            return true;
        }
        let main = self.main.unwrap_or(0);
        let Node::Ev { concept, .. } = self.nodes[main].clone() else { return false };
        let sig = legend::signature(concept);
        let ok = |r: Role| crate::english::any_deed(r) || sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
        let role = match wh {
            Wh::When => Role::Time,
            Wh::HowMuch | Wh::HowMany => Role::Amount,
            Wh::Where => Role::Place,
            Wh::Who => Role::Agent,
            Wh::What => Role::Theme,
            Wh::Why => Role::Cause,
            Wh::Whose => return false,
        };
        // a reason may be asked of any event
        if role != Role::Cause && !ok(role) {
            return false;
        }
        let id = self.push(Node::En(Ent::Asked));
        if let Node::Ev { roles, .. } = &mut self.nodes[main] {
            roles.retain(|(r, _)| *r != role);
            roles.push((role, id));
        }
        true
    }

    /// "Do wolves exist?": a beast in the plural with no number that exists is spoken of as a kind.
    pub(super) fn kind_of_plural(&mut self, id: NodeId) {
        let plural = super::super::adapt::plural_quality();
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

    pub(super) fn put(&mut self, roles: &mut Vec<(Role, NodeId)>, cands: &[Role], ok: &dyn Fn(Role) -> bool, id: NodeId) {
        for r in cands {
            if ok(*r) && !roles.iter().any(|(k, _)| k == r) {
                roles.push((*r, id));
                return;
            }
        }
        self.lost = true;
    }

    pub(super) fn time(&mut self, t: &Time, roles: &mut Vec<(Role, NodeId)>, attrs: &mut Attrs) {
        let mut day = |b: &mut B, name: &str| {
            if let Some(c) = legend::concept(name) {
                let id = b.push(Node::En(desc(c)));
                roles.push((Role::Time, id));
            }
        };
        match t {
            Time::None => {}
            Time::Now => attrs.tense = Some((Tense::Now, None)),
            Time::Tonight => roles.push((Role::Time, self.push(Node::En(super::super::adapt::tonight())))),
            Time::Today => {
                attrs.tense = Some((Tense::Now, None));
                day(self, "Today");
            }
            Time::Tomorrow => {
                attrs.tense = Some((Tense::Future, None));
                day(self, "Tomorrow");
            }
            Time::Yesterday => {
                attrs.tense = Some((Tense::Past, None));
                day(self, "Yesterday");
            }
            Time::Day(n) => {
                let id = self.push(Node::Nu { n: *n, coins: false });
                roles.push((Role::Time, id));
            }
            Time::Weekday(w) => {
                if let Some(l) = to_legend(*w) {
                    day(self, legend::name_of(l));
                }
            }
            Time::Later => attrs.tense = Some((Tense::Future, None)),
            Time::Earlier => {
                attrs.tense = Some((Tense::Past, None));
                day(self, "Earlier");
            }
            Time::Ago(n) => {
                attrs.tense = Some((Tense::Past, None));
                roles.push((Role::Time, self.push(Node::En(super::super::adapt::days_ago(*n)))));
            }
            // "until tomorrow": the inner time, in the until role (6L8); it sets no tense of its own
            Time::Until(inner) => {
                let (mut inner_roles, mut inner_attrs) = (Vec::new(), Attrs::NONE);
                self.time(inner, &mut inner_roles, &mut inner_attrs);
                roles.extend(inner_roles.into_iter().map(|(r, id)| (if r == Role::Time { Role::Until } else { r }, id)));
            }
        }
    }

    pub(super) fn event(&mut self, s: &Say, pred: EConcept, at: usize) {
        if self.main.is_none() {
            self.main = Some(at);
        }
        if pred == EConcept::Name {
            return self.name_clause(s, at);
        }
        if matches!(pred, EConcept::Want | EConcept::Need) {
            if let Some(Np::Bare(inner) | Np::Some(inner) | Np::A(inner) | Np::The(inner) | Np::This(inner) | Np::Det(inner, _, _)) = &s.thing {
                if inner.is_verb() {
                    return self.infinitive(s, pred, *inner, at);
                }
            }
        }
        self.clause(s, pred, at, s.thing.as_ref(), s.neg);
    }

    /// "What is your name?" and "My name is Ilka": the owner (or the agent) has the name.
    pub(super) fn name_clause(&mut self, s: &Say, at: usize) {
        let Some(have) = legend::concept("Have") else { return };
        let holder = match s.owner.as_ref().or(s.agent.as_ref()) {
            Some(h) => self.np(h, None, None),
            None => self.push(Node::En(Ent::Unknown)),
        };
        let name = legend::concept("Name").map(|n| Ent::Desc { concept: n, count: None, qualities: Vec::new(), of: Some(holder), given: false });
        let theme = match (&s.thing, name) {
            (Some(Np::Asked), _) => self.push(Node::En(Ent::Asked)),
            (Some(n @ Np::Name(_)), _) => self.np(n, None, None),
            (_, Some(d)) => self.push(Node::En(d)),
            _ => holder,
        };
        let mut attrs = Attrs { negative: s.neg, ..Attrs::NONE };
        let mut roles = vec![(Role::Agent, holder), (Role::Theme, theme)];
        self.time(&s.time, &mut roles, &mut attrs);
        self.finish(have, roles, attrs, at);
    }

    pub(super) fn clause(&mut self, s: &Say, pred: EConcept, at: usize, thing: Option<&Np>, neg: bool) {
        let Some(concept) = to_legend(pred) else {
            self.nodes[at] = nx();
            return;
        };
        debug_assert_eq!(legend::get(concept).map(|e| e.class), Some(Class::Event));
        let sig = legend::signature(concept);
        let ok = |r: Role| crate::english::any_deed(r) || sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
        let mut roles: Vec<(Role, NodeId)> = Vec::new();
        let mut attrs = Attrs { negative: neg, ..Attrs::NONE };
        let owner = s.owner.as_ref().map(|o| self.np(o, None, None));
        let be = legend::name_of(concept) == "Be";
        let cost = legend::name_of(concept) == "Cost";
        if let Some(a) = &s.agent {
            let id = self.np(a, None, None);
            if pred == EConcept::Exist {
                self.kind_of_plural(id);
            }
            self.put(&mut roles, if be || cost { &[Role::Theme] } else { &[Role::Agent] }, &ok, id);
        }
        if s.open_participant {
            self.lost = true;
        }
        for (role, participant) in &s.participants {
            let id = self.np(participant, None, None);
            self.put(&mut roles, &[*role], &ok, id);
        }
        if let Some(p) = &s.patient {
            let id = self.np(p, None, None);
            // "Are you looking for me?": whom one looks for is what the look is for
            let cands: &[Role] = if legend::name_of(concept) == "Look" { &[Role::Theme] } else { &[Role::Recipient, Role::Patient, Role::Goal, Role::Source] };
            self.put(&mut roles, cands, &ok, id);
        }
        let counts = matches!(thing, Some(Np::Bare(_) | Np::Some(_) | Np::A(_) | Np::The(_) | Np::This(_) | Np::Det(..)));
        if let Some(t) = thing {
            let id = self.np(t, if counts { s.qty } else { None }, owner);
            // what one knows is its topic ("I don't know of a road.", "Do you know the baker?"): Know has no theme
            let cands: &[Role] = if matches!(pred, EConcept::Happen | EConcept::Talk | EConcept::Know |
                EConcept::Ask | EConcept::Tell | EConcept::Remember) { &[Role::Topic] } else { &[Role::Theme, Role::Quality] };
            self.put(&mut roles, cands, &ok, id);
        } else if owner.is_some() {
            // an owner with no thing to hold
            self.lost = true;
        }
        if let Some(p) = &s.place {
            let id = self.np(p, None, None);
            self.put(&mut roles, &[Role::Place], &ok, id);
        }
        // a name with a count keeps its count in the amount role, as the adapter does (a name with digits is no name)
        if let (false, Some(n)) = (counts, s.qty) {
            let id = self.push(Node::Nu { n, coins: false });
            self.put(&mut roles, &[Role::Amount], &ok, id);
        }
        if let Some(n) = s.coins {
            // "I have two coins.": the coins counted are the thing had, when the line names no other (as the adapter reads it)
            let needs_theme = sig.needs.iter().any(|alt| alt.as_slice() == [Role::Theme]);
            let money_lent = matches!(pred, EConcept::Borrow | EConcept::Lend);
            if needs_theme && !money_lent && crate::english::graph::defaults::implied() && thing.is_none() && !roles.iter().any(|(r, _)| *r == Role::Theme) {
                if let Some(coin) = legend::concept("Coin") {
                    let id = self.push(Node::En(desc(coin)));
                    roles.push((Role::Theme, id));
                }
            }
            let id = self.push(Node::Nu { n, coins: true });
            let role = if matches!(pred, EConcept::Borrow | EConcept::Lend) && thing.is_none() {
                Role::Theme
            } else { Role::Amount };
            self.put(&mut roles, &[role], &ok, id);
        }
        if let Some(q) = s.quality {
            if let Some(qc) = quality_concept(q).and_then(legend::concept) {
                let id = self.push(Node::En(desc(qc)));
                self.put(&mut roles, &[Role::Quality], &ok, id);
            } else {
                self.lost = true;
            }
        }
        if s.ongoing {
            attrs.aspect = Some(Aspect::Ongoing);
        }
        if let Some((tense, aspect, modality)) = s.frame {
            attrs.tense = tense.map(|t| (t, None));
            attrs.aspect = aspect.or(attrs.aspect);
            attrs.modality = modality;
        }
        self.time(&s.time, &mut roles, &mut attrs);
        self.finish(concept, roles, attrs, at);
    }

    pub(super) fn finish(&mut self, concept: Concept, mut roles: Vec<(Role, NodeId)>, attrs: Attrs, at: usize) {
        for alt in legend::signature(concept).needs {
            if !alt.iter().any(|r| roles.iter().any(|(k, _)| k == r)) {
                let r = alt[0];
                let id = if r == Role::Topic { self.push(nx()) } else { self.push(Node::En(Ent::Unknown)) };
                roles.push((r, id));
            }
        }
        self.nodes[at] = Node::Ev { concept, roles, attrs };
    }

    /// "I want to sleep", "I need to go": the inner verb with the speaker's wish or duty.
    pub(super) fn infinitive(&mut self, s: &Say, pred: EConcept, inner: EConcept, at: usize) {
        let person = s.patient.as_ref().is_some_and(|object| super::super::adapt::infinitive_person_object(inner, &object.arg()));
        let inner_say = Say { agent: s.inner_agent.clone().or_else(|| s.agent.clone()),
            thing: if person { None } else { s.patient.clone() }, patient: if person { s.patient.clone() } else { None },
            quality: None, neg: false, reason: None, source: None, link: None, frame: None, coins: None, ongoing: false, ..s.clone() };
        if pred == EConcept::Need {
            self.clause(&inner_say, inner, at, inner_say.thing.as_ref(), s.neg);
            if let Node::Ev { attrs, .. } = &mut self.nodes[at] {
                attrs.modality = Modality::Must;
            }
        } else {
            let ev = self.push(nx());
            self.clause(&inner_say, inner, ev.0 as usize, inner_say.thing.as_ref(), false);
            let holder = match &s.agent {
                Some(a) => self.np(a, None, None),
                None => self.push(Node::En(Ent::Unknown)),
            };
            let wants = Node::Op { op: Op::Wants, args: vec![holder, ev] };
            if s.neg {
                let w = self.push(wants);
                self.nodes[at] = Node::Op { op: Op::Not, args: vec![w] };
            } else {
                self.nodes[at] = wants;
            }
        }
    }
}
