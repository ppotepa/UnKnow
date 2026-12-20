//! The native way to say a line (packet 6S1): a site of the town states what is said in a few
//! words (act, event, who does it, what, how many, no, when) and the builder gives both the MCL
//! message of the line, made here and not by an adapter, and the older plan the realizer and the
//! town's decisions still read, with the message placed in it. Until the older plan is gone
//! (6L5) one description makes both, so a site is one expression and the two cannot differ:
//! `tests::the_native_message_is_the_adapters` proves it for each shape a site uses.
//!
//! `Say::new(act, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Wheat)).qty(3).plan()`
//! is "I have 3 wheat.". `.message()` is the message alone.
use super::adapt::{desc, is_day_word, mcl_act, mcl_certainty, nx, quality_concept, to_legend};
use super::lexicon;
use super::{Wh, Act, Arg, Certainty, Concept as EConcept, Content, Det, Frame, Quality, Register, SpeechPlan, Time, Utterance};
use crate::mcl::legend::{self, Class};
use crate::mcl::{self, good_name, Attrs, Aspect, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense};

/// Someone or something named in a line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Np {
    Speaker,
    Addressee,
    /// What is asked: in a line that asks nothing it says nothing (the message has an unknown there).
    Asked,
    /// Someone or something left unsaid.
    Unknown,
    /// "they": the people, two or more, whom the hearer knows.
    They,
    Name(String),
    /// A known location whose public label cannot be an MCL proper name.
    Site(String, u32),
    /// A kind with no determiner ("wheat", "3 wheat").
    Bare(EConcept),
    /// A kind asked for ("some wheat"); the message is the same as `Bare`.
    Some(EConcept),
    A(EConcept),
    The(EConcept),
    This(EConcept),
    /// Any determiner, and the number of the thing when the town knows it (a person's id): "my bread", "your farm".
    Det(EConcept, Det, Option<u32>),
    /// "it" for a specific thing already in focus: keeps its concept and referent id in the plan and `Ent::Thing(id)` in MCL.
    It(EConcept, u32),
    /// A person by pronoun: 3 is "they"; any other is not in MCL and the line keeps the adapter's way.
    Third(u8),
    /// An idiom's empty slot ("I see.", "I am glad."): the plan keeps `Third(2)`, the message has no form
    /// for it (a thing said as "it" would be worded "I see it."), so the line is worded from the plan.
    Dummy,
}

impl Np {
    pub fn site(label: String, id: u32) -> Self {
        if good_name(&label) { Self::Name(label) } else { Self::Site(label, id) }
    }

    /// The noun group of a plan's argument; none for an argument that is not there.
    fn of_arg(a: &Arg) -> Option<Np> {
        Some(match a {
            Arg::None => return None,
            Arg::Unknown => Np::Unknown,
            Arg::Speaker => Np::Speaker,
            Arg::Addressee => Np::Addressee,
            Arg::Asked => Np::Asked,
            Arg::Third(3) => Np::They,
            Arg::Third(n) => Np::Third(*n),
            Arg::Name(s) => Np::Name(s.clone()),
            Arg::Thing { concept, det, referent } => Np::Det(*concept, *det, *referent),
        })
    }

    fn arg(&self) -> Arg {
        let thing = |concept, det| Arg::Thing { concept, det, referent: None };
        match self {
            Np::Speaker => Arg::Speaker,
            Np::Addressee => Arg::Addressee,
            Np::Asked => Arg::Asked,
            Np::Unknown => Arg::Unknown,
            Np::They => Arg::Third(3),
            Np::Third(n) => Arg::Third(*n),
            Np::Dummy => Arg::Third(2),
            Np::Det(c, d, r) => Arg::Thing { concept: *c, det: *d, referent: *r },
            Np::It(c, id) => Arg::Thing { concept: *c, det: Det::The, referent: Some(*id) },
            Np::Name(s) | Np::Site(s, _) => Arg::Name(s.clone()),
            Np::Bare(c) => thing(*c, Det::Bare),
            Np::Some(c) => thing(*c, Det::Some),
            Np::A(c) => thing(*c, Det::A),
            Np::The(c) => thing(*c, Det::The),
            Np::This(c) => thing(*c, Det::This),
        }
    }
}

/// What joins a line to others ("if", "and", "before", "he thinks that").
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LinkSay {
    op: Op,
    others: Vec<Say>,
    holder: Option<Np>,
}

/// One line to say.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Say {
    act: Act,
    event: Option<EConcept>,
    certainty: Certainty,
    register: Register,
    agent: Option<Np>,
    inner_agent: Option<Np>,
    patient: Option<Np>,
    thing: Option<Np>,
    place: Option<Np>,
    owner: Option<Np>,
    reason: Option<Box<Say>>,
    source: Option<Np>,
    link: Option<Box<LinkSay>>,
    frame: Option<(Option<Tense>, Option<Aspect>, Modality)>,
    qty: Option<u32>,
    coins: Option<u32>,
    ongoing: bool,
    neg: bool,
    command: bool,
    time: Time,
    quality: Option<Quality>,
}

impl Say {
    /// A line of this act about this event.
    pub fn new(act: Act, event: EConcept) -> Say {
        Say { act, event: Some(event), certainty: Certainty::Sure, register: Register::Plain, agent: None, inner_agent: None, patient: None, thing: None, place: None, owner: None, reason: None, source: None, link: None, frame: None, qty: None, coins: None, ongoing: false, neg: false, command: false, time: Time::None, quality: None }
    }

    /// A line of this act that says a clause the town holds as `Content` (a clause it copied from a reading or
    /// from its memory): the same description, so the line has a message of its own and not the adapter's.
    pub fn of_content(act: Act, c: &Content) -> Say {
        let np = |a: &Arg| Np::of_arg(a);
        let mut s = Say::new(act, c.pred);
        s.agent = np(&c.agent);
        s.inner_agent = np(&c.inner_agent);
        s.patient = np(&c.patient);
        s.thing = np(&c.thing);
        s.place = np(&c.place);
        s.owner = np(&c.owner);
        s.source = np(&c.source);
        s.reason = c.reason.as_ref().map(|r| Box::new(Say::of_content(act, r)));
        s.link = c.link.as_ref().map(|l| Box::new(LinkSay { op: l.op, others: l.others.iter().map(|o| Say::of_content(act, o)).collect(), holder: np(&l.holder) }));
        s.frame = c.frame.as_ref().map(|f| (f.tense, f.aspect, f.modality));
        s.qty = c.qty;
        s.coins = c.coins;
        s.ongoing = c.ongoing;
        s.neg = c.neg;
        s.time = c.time.clone();
        s.quality = c.quality;
        s
    }

    /// A line of this act that says the clause, if there is one: `of_content` or `bare`.
    pub fn of_clause(act: Act, c: Option<&Content>) -> Say {
        match c {
            Some(c) => Say::of_content(act, c),
            None => Say::bare(act),
        }
    }

    /// A line of an act that says no event: a greeting, thanks, an apology.
    pub fn bare(act: Act) -> Say {
        Say { event: None, ..Say::new(act, EConcept::Be) }
    }

    pub fn agent(mut self, n: Np) -> Say {
        self.agent = Some(n);
        self
    }

    pub fn patient(mut self, n: Np) -> Say {
        self.patient = Some(n);
        self
    }

    pub fn thing(mut self, n: Np) -> Say {
        self.thing = Some(n);
        self
    }

    pub fn place(mut self, n: Np) -> Say {
        self.place = Some(n);
        self
    }

    /// Whose the thing is ("the baker's bread").
    pub fn owner(mut self, n: Np) -> Say {
        self.owner = Some(n);
        self
    }

    /// "... because ...": the cause, a clause of its own.
    pub fn because(mut self, cause: Say) -> Say {
        self.reason = Some(Box::new(cause));
        self
    }

    /// Reported speech: "the baker said that ..." (the act `Assert` becomes `Report`).
    pub fn said_by(mut self, who: Np) -> Say {
        self.source = Some(who);
        self
    }

    /// A construction over this clause and others: `Op::If(..)` (this is the consequence, `others` the
    /// condition), `And`, `Or`, `Before`, `After`, `While`, `SoThat`; `Believes`, `Knows`, `Says` with a holder.
    pub fn link(mut self, op: Op, others: Vec<Say>, holder: Option<Np>) -> Say {
        self.link = Some(Box::new(LinkSay { op, others, holder }));
        self
    }

    /// The tense, aspect and modality of the verb group, as the reader's frame has them.
    pub fn verb_group(mut self, tense: Option<Tense>, aspect: Option<Aspect>, modality: Modality) -> Say {
        self.frame = Some((tense, aspect, modality));
        self
    }

    pub fn coins(mut self, n: u32) -> Say {
        self.coins = Some(n);
        self
    }

    /// The progressive: "What are you doing?".
    pub fn ongoing(mut self) -> Say {
        self.ongoing = true;
        self
    }

    pub fn qty(mut self, n: u32) -> Say {
        self.qty = Some(n);
        self
    }

    /// Only when `n` is some.
    pub fn qty_if(mut self, n: Option<u32>) -> Say {
        self.qty = n;
        self
    }

    /// A request said as a command to the addressee: "Ask the smith." (the plan keeps the act `Request`).
    pub fn command(mut self) -> Say {
        self.command = true;
        self
    }

    pub fn no(mut self) -> Say {
        self.neg = true;
        self
    }

    pub fn negated(mut self, yes: bool) -> Say {
        self.neg = yes;
        self
    }

    pub fn time(mut self, t: Time) -> Say {
        self.time = t;
        self
    }

    pub fn quality(mut self, q: Quality) -> Say {
        self.quality = Some(q);
        self
    }

    pub fn certainty(mut self, c: Certainty) -> Say {
        self.certainty = c;
        self
    }

    pub fn register(mut self, r: Register) -> Say {
        self.register = r;
        self
    }

    /// The message of the line.
    pub fn message(&self) -> Message {
        self.build().0
    }

    /// Whether the message says all the plan says. A line that loses a role (the event does not take
    /// it) keeps no message in its plan: the plan goes the adapter's way, as it always did.
    pub fn lossless(&self) -> bool {
        !self.build().1
    }

    fn build(&self) -> (Message, bool) {
        let mut b = B { nodes: vec![nx()], names: Vec::new(), lost: false, asking: matches!(self.act, Act::AskWh(_)), main: None };
        let mut act = if self.command && self.act == Act::Request { mcl::Act::Order } else { mcl_act(self.act) };
        let mut source = Source::None;
        match (self.event, &self.source) {
            (None, _) => b.nodes[0] = Node::En(Ent::Unknown),
            (Some(_), Some(who)) => {
                let holder = b.np(who, None, None);
                let inner = b.push(nx());
                let plain = Say { source: None, ..self.clone() };
                b.proposition(&plain, inner.0 as usize);
                b.nodes[0] = Node::Op { op: Op::Says, args: vec![holder, inner] };
                if act == mcl::Act::Assert {
                    act = mcl::Act::Report;
                }
                source = match &b.nodes[holder.0 as usize] {
                    Node::En(e @ (Ent::Person(_) | Ent::Record(_) | Ent::Unknown | Ent::Speaker | Ent::Addressee)) => Source::Told(e.clone()),
                    _ => Source::Told(Ent::Unknown),
                };
            }
            (Some(_), None) => b.proposition(self, 0),
        }
        if let Act::AskWh(wh) = self.act {
            if !b.fix_question(wh) {
                act = mcl::Act::AskIf;
                b.lost = true;
            }
        }
        let m = Message { act, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: mcl_certainty(self.certainty), source, nodes: b.nodes, names: b.names }.canonical();
        (m, b.lost)
    }

    /// The older plan of the line, with the message in its place.
    pub fn plan(&self) -> SpeechPlan {
        let mut content = self.content();
        if let (Some(c), true) = (content.as_mut(), self.lossless()) {
            let (tense, aspect, modality) = self.frame.unwrap_or((None, None, Modality::None));
            c.frame = Some(Frame { tense, aspect, modality, act: None, message: Some(Box::new(self.message())) });
        }
        SpeechPlan { utt: Utterance { act: self.act, content, cue: None }, certainty: self.certainty, register: self.register, emoji: false }
    }

    /// The clause as the older plan has it (without the message).
    fn content(&self) -> Option<Content> {
        let e = self.event?;
        let mut c = Content::new(e);
        let arg = |n: &Option<Np>| n.as_ref().map_or(Arg::None, Np::arg);
        c.agent = arg(&self.agent);
        c.inner_agent = arg(&self.inner_agent);
        c.patient = arg(&self.patient);
        c.thing = arg(&self.thing);
        c.owner = arg(&self.owner);
        c.place = arg(&self.place);
        c.source = arg(&self.source);
        c.coins = self.coins;
        c.ongoing = self.ongoing;
        c.qty = self.qty;
        c.neg = self.neg;
        c.time = self.time.clone();
        c.quality = self.quality;
        c.reason = self.reason.as_ref().and_then(|r| r.content()).map(Box::new);
        c.link = self.link.as_ref().map(|l| {
            Box::new(super::Link { op: l.op, others: l.others.iter().filter_map(Say::content).collect(), holder: arg(&l.holder) })
        });
        if let Some((tense, aspect, modality)) = self.frame {
            c.frame = Some(Frame { tense, aspect, modality, act: None, message: None });
        }
        Some(c)
    }
}

struct B {
    nodes: Vec<Node>,
    names: Vec<String>,
    /// A role the event does not take was dropped: the message does not say all the plan says.
    lost: bool,
    /// The line is a question word's: an `Asked` stays.
    asking: bool,
    /// The first event built: the clause a question word asks about.
    main: Option<usize>,
}

impl B {
    fn push(&mut self, n: Node) -> NodeId {
        self.nodes.push(n);
        NodeId((self.nodes.len() - 1) as u8)
    }

    /// The node of a noun group; `qty` counts it when it is a kind, `owner` is whose it is.
    fn np(&mut self, n: &Np, qty: Option<u32>, owner: Option<NodeId>) -> NodeId {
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
            // Dragons, spoken of as a kind (as the reader makes them, docs/lingua.md#contracts-of-reading)
            let as_kind = c == EConcept::Dragon && of.is_none() && det == Det::Bare && qty.is_none();
            match (referent, to_legend(c)) {
                (Some(id), Some(_)) if lexicon::is_person(c) => Ent::Person(id),
                (_, Some(concept)) if as_kind => Ent::Kind(concept),
                (_, Some(concept)) => Ent::Desc {
                    concept,
                    count: if det == Det::This && is_day_word(c) { Some(1) } else { qty.and_then(|n| u16::try_from(n).ok()) },
                    qualities: if of.is_none() && super::adapt::is_plural_group(c, det, qty) { super::adapt::plural_quality().into_iter().collect() } else { Vec::new() },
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
    fn proposition(&mut self, s: &Say, at: usize) {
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
    fn fix_question(&mut self, wh: Wh) -> bool {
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
        let ok = |r: Role| matches!(r, Role::Time | Role::Place) || sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
        let role = match wh {
            Wh::When => Role::Time,
            Wh::HowMuch | Wh::HowMany => Role::Amount,
            Wh::Where => Role::Place,
            Wh::Who => Role::Agent,
            Wh::What => Role::Theme,
            Wh::Whose | Wh::Why => return false,
        };
        if !ok(role) {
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
    fn kind_of_plural(&mut self, id: NodeId) {
        let plural = super::adapt::plural_quality();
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

    fn put(&mut self, roles: &mut Vec<(Role, NodeId)>, cands: &[Role], ok: &dyn Fn(Role) -> bool, id: NodeId) {
        for r in cands {
            if ok(*r) && !roles.iter().any(|(k, _)| k == r) {
                roles.push((*r, id));
                return;
            }
        }
        self.lost = true;
    }

    fn time(&mut self, t: &Time, roles: &mut Vec<(Role, NodeId)>, attrs: &mut Attrs) {
        let mut day = |b: &mut B, name: &str| {
            if let Some(c) = legend::concept(name) {
                let id = b.push(Node::En(desc(c)));
                roles.push((Role::Time, id));
            }
        };
        match t {
            Time::None => {}
            Time::Now => attrs.tense = Some((Tense::Now, None)),
            Time::Tonight => roles.push((Role::Time, self.push(Node::En(super::adapt::tonight())))),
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
            // "until tomorrow": the inner time, in the until role (6L8); it sets no tense of its own
            Time::Until(inner) => {
                let (mut inner_roles, mut inner_attrs) = (Vec::new(), Attrs::NONE);
                self.time(inner, &mut inner_roles, &mut inner_attrs);
                roles.extend(inner_roles.into_iter().map(|(r, id)| (if r == Role::Time { Role::Until } else { r }, id)));
            }
        }
    }

    fn event(&mut self, s: &Say, pred: EConcept, at: usize) {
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
    fn name_clause(&mut self, s: &Say, at: usize) {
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

    fn clause(&mut self, s: &Say, pred: EConcept, at: usize, thing: Option<&Np>, neg: bool) {
        let Some(concept) = to_legend(pred) else {
            self.nodes[at] = nx();
            return;
        };
        debug_assert_eq!(legend::get(concept).map(|e| e.class), Some(Class::Event));
        let sig = legend::signature(concept);
        let ok = |r: Role| matches!(r, Role::Time | Role::Place) || sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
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

    fn finish(&mut self, concept: Concept, mut roles: Vec<(Role, NodeId)>, attrs: Attrs, at: usize) {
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
    fn infinitive(&mut self, s: &Say, pred: EConcept, inner: EConcept, at: usize) {
        let person = s.patient.as_ref().is_some_and(|object| super::adapt::infinitive_person_object(inner, &object.arg()));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::adapt::reading_to_mcl;
    use crate::english::Reading;

    /// The adapter's message of the plan with the native message taken out.
    fn adapters(plan: &SpeechPlan) -> Message {
        let mut p = plan.clone();
        if let Some(c) = p.utt.content.as_mut() {
            if let Some(f) = c.frame.as_mut() {
                f.message = None;
            }
        }
        let (m, _lost) = reading_to_mcl(&Reading { utt: p.utt, confidence: 100, certainty: p.certainty });
        m
    }

    /// Whether the line says "it" (`Third(2)`): the native message gives it a referent, the adapter does not.
    fn has_it(s: &Say) -> bool {
        format!("{s:?}").contains("Third(2)")
    }

    /// Every shape the town's self-started lines and its repair lines use.
    fn shapes() -> Vec<Say> {
        use EConcept as C;
        let mut v = vec![
            Say::bare(Act::Greet),
            Say::bare(Act::Thank),
            Say::bare(Act::Apologize).register(Register::Warm),
            Say::bare(Act::Clarify),
            Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Wheat)).qty(3),
            Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Bread)).no(),
            Say::new(Act::Exclaim, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Bread)).no(),
            Say::new(Act::Assert, C::Have).agent(Np::The(C::Farm)).thing(Np::Bare(C::Wheat)).qty(6).certainty(Certainty::Heard),
            Say::new(Act::Assert, C::Have).agent(Np::Name("Hera Jorlley".into())).thing(Np::Bare(C::Wood)).qty(2),
            Say::new(Act::AskIf, C::Have).agent(Np::The(C::Shop)).thing(Np::Bare(C::Wheat)),
            Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(C::Wheat)),
            Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(C::Fire)),
            Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(C::Sleep)),
            Say::new(Act::Assert, C::Want).agent(Np::Speaker).thing(Np::Bare(C::Sleep)),
            Say::new(Act::Assert, C::Want).agent(Np::Speaker).thing(Np::Bare(C::Eat)),
            Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(C::Food)),
            Say::new(Act::Assert, C::Bring).agent(Np::They).patient(Np::Speaker).thing(Np::Bare(C::Wheat)).no().time(Time::Now),
            Say::new(Act::Request, C::Bring).agent(Np::Addressee).patient(Np::Speaker).thing(Np::Some(C::Wheat)),
            Say::new(Act::Request, C::Bring).agent(Np::Addressee).patient(Np::Speaker).thing(Np::Bare(C::Wheat)).qty(4),
            Say::new(Act::Assert, C::Be).agent(Np::This(C::Morning)).quality(Quality::Fine),
            Say::new(Act::Assert, C::Be).agent(Np::The(C::Day)).quality(Quality::Good),
            Say::new(Act::Assert, C::Be).agent(Np::The(C::Work)).quality(Quality::Good),
            Say::new(Act::Exclaim, C::Be).agent(Np::The(C::Price)).quality(Quality::Bad),
            Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Work)),
            Say::new(Act::Assert, C::WorkV).agent(Np::Speaker).time(Time::Today),
            Say::new(Act::Assert, C::Look).agent(Np::Speaker),
        ];
        v.push(Say::new(Act::Clarify, C::Look).agent(Np::Addressee).patient(Np::Speaker).ongoing());
        v.push(Say::new(Act::Clarify, C::Be).thing(Np::Asked));
        v.push(Say::new(Act::AskWh(Wh::What), C::Have).agent(Np::Addressee).thing(Np::Asked));
        v.push(Say::new(Act::AskWh(Wh::What), C::Have).agent(Np::Addressee));
        v.push(Say::new(Act::AskWh(Wh::Where), C::Have).agent(Np::Addressee).thing(Np::Bare(C::Bread)));
        v.push(Say::new(Act::AskWh(Wh::HowMuch), C::Cost).thing(Np::The(C::Bread)));
        v.push(Say::new(Act::AskWh(Wh::When), C::Go).agent(Np::Addressee).place(Np::Name("Inn Row".into())));
        v.push(Say::new(Act::AskWh(Wh::Why), C::Go).agent(Np::Addressee));
        v.push(Say::new(Act::AskWh(Wh::Who), C::Sell).thing(Np::Bare(C::Bread)));
        v.push(Say::new(Act::AskWh(Wh::What), C::Do).agent(Np::Addressee).ongoing());
        v.push(Say::new(Act::Refuse, C::Buy).agent(Np::Speaker).thing(Np::Bare(C::Bread)).coins(5));
        v.push(Say::new(Act::Assert, C::Sell).agent(Np::Speaker).patient(Np::Addressee).thing(Np::A(C::Bread)).coins(2).qty(2));
        let walks = || Say::new(Act::Assert, C::Go).agent(Np::Speaker).place(Np::The(C::Town));
        v.push(Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(C::Wheat)).because(walks()));
        v.push(Say::new(Act::Refuse, C::Buy).agent(Np::Speaker).thing(Np::Bare(C::Bread)).because(Say::new(Act::Assert, C::Be).agent(Np::The(C::Price)).quality(Quality::Bad)));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Name("Ilse Brandt".into())).thing(Np::Bare(C::Bread)).said_by(Np::Name("Ilse Brandt".into())));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::The(C::Farm)).thing(Np::Bare(C::Wheat)).qty(4).said_by(Np::Addressee));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Wheat)).said_by(Np::The(C::Baker)));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Bread)).link(Op::And, vec![walks()], None));
        v.push(Say::new(Act::Assert, C::Go).agent(Np::Speaker).link(Op::If(crate::mcl::IfKind::Open), vec![Say::new(Act::Assert, C::Have).agent(Np::Addressee).thing(Np::Bare(C::Bread))], None));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Bread)).link(Op::Believes, vec![], Some(Np::Name("Hera Jorlley".into()))));
        v.push(Say::new(Act::Assert, C::Go).agent(Np::Speaker).link(Op::Before, vec![Say::new(Act::Assert, C::Sleep).agent(Np::Speaker)], None));
        v.push(Say::new(Act::AskIf, C::Have).agent(Np::Addressee).thing(Np::Bare(C::Bread)).owner(Np::Name("Hera Jorlley".into())));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Bread)).owner(Np::Addressee));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).owner(Np::Addressee));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Third(2)).thing(Np::Bare(C::Bread)));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Third(3)).thing(Np::Bare(C::Bread)));
        v.push(Say::new(Act::AskIf, C::Have).agent(Np::Det(C::Baker, Det::The, Some(7))).thing(Np::Bare(C::Bread)));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Det(C::Farm, Det::The, Some(7))).thing(Np::Bare(C::Bread)));
        v.push(Say::new(Act::AskIf, C::Have).agent(Np::Addressee).thing(Np::Det(C::Bread, Det::Your, None)));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Det(C::Bread, Det::My, None)).qty(2));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Det(C::Bread, Det::His, None)));
        v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Name("Hera Jorlley".into())).qty(2));
        v.push(Say::new(Act::Assert, C::Go).agent(Np::Speaker).verb_group(Some(Tense::Past), None, Modality::None));
        v.push(Say::new(Act::Assert, C::Go).agent(Np::Speaker).time(Time::Tomorrow).verb_group(Some(Tense::Future), Some(Aspect::Done), Modality::Can));
        v.push(Say::new(Act::AskIf, C::Go).agent(Np::Addressee).verb_group(None, None, Modality::Should));
        v.push(Say::new(Act::Assert, C::Be).agent(Np::Unknown).place(Np::The(C::Town)).quality(Quality::Near));
        v.push(Say::new(Act::Assert, C::Name).owner(Np::Speaker).thing(Np::Name("Ilka Brandt".into())));
        v.push(Say::new(Act::Assert, C::Name).owner(Np::Speaker).thing(Np::Name("ilka".into())));
        v.push(Say::new(Act::AskWh(Wh::What), C::Name).owner(Np::Addressee).thing(Np::Asked));
        v.push(Say::new(Act::Assert, C::Name).agent(Np::Speaker));
        v.push(Say::new(Act::Assert, C::Own).agent(Np::Speaker).thing(Np::Det(C::Farm, Det::The, Some(4))));
        v.push(Say::new(Act::Assert, C::Own).agent(Np::Name("Hera Jorlley".into())).thing(Np::Det(C::Bread, Det::The, Some(4))));
        v.push(Say::new(Act::Assert, C::Own).agent(Np::Name("hera".into())).thing(Np::The(C::Farm)));
        v.push(Say::bare(Act::Apologize).register(Register::Curt).certainty(Certainty::Think));
        v
    }

    #[test]
    fn a_coin_loan_has_the_money_itself_as_theme() {
        for pred in [EConcept::Lend, EConcept::Borrow] {
            let s = Say::new(Act::Request, pred).agent(Np::Speaker).patient(Np::Addressee).coins(7);
            let m = s.message();
            assert!(s.lossless() && m.validate().is_ok(), "{}", m.spell());
            assert_eq!(m, adapters(&s.plan()));
            let (plan, _) = crate::english::adapt::mcl_to_plan(&m);
            assert_eq!(plan.unwrap().utt.content.unwrap().coins, Some(7));
        }
    }

    #[test]
    fn the_native_message_is_the_adapters() {
        for s in shapes() {
            let plan = s.plan();
            // what the adapter loses is what the builder drops (an "it" is the one thing the adapter
            // does not form: it gives an unknown and says it lost a pronoun; the native message has the referent)
            let mut p = plan.clone();
            if let Some(c) = p.utt.content.as_mut() {
                if let Some(f) = c.frame.as_mut() {
                    f.message = None;
                }
            }
            let (_, lost) = reading_to_mcl(&Reading { utt: p.utt, confidence: 100, certainty: p.certainty });
            if has_it(&s) {
                assert!(!lost.0.is_empty() && s.lossless(), "{s:?} {lost:?}");
            } else {
                assert_eq!(s.message(), adapters(&plan), "{s:?}");
                assert_eq!(lost.0.is_empty(), s.lossless(), "{s:?} {lost:?}");
            }
            assert_eq!(s.message().validate(), Ok(()), "{s:?}");
        }
    }

    #[test]
    fn the_text_of_the_message_is_the_text_the_town_says_today() {
        use crate::english::{LanguageContext, Variation};
        let cx = LanguageContext::everything();
        for s in shapes() {
            // a message that says less than the plan (a role it has no form for) words less: not compared
            if !s.lossless() {
                continue;
            }
            let plan = s.plan();
            for phrase in [0, 1, 5] {
                let var = Variation { greeting: (phrase % 4) as u8, item: phrase as u8, ..Default::default() };
                // the message alone is worded as the plan that carries it (None: the composer has a gap for it)
                let Some(got) = crate::english::speech::realize_message(&s.message(), plan.register, &cx, var, phrase) else { continue };
                let want = crate::english::realize::realize_by(&plan, &cx, var, phrase, true);
                assert_eq!((got.text, got.lost.is_empty()), (want.text, want.lost.is_empty()), "{s:?} {phrase}");
            }
        }
    }

    #[test]
    fn the_plan_carries_the_native_message_and_equals_the_plain_plan() {
        for s in shapes() {
            let plan = s.plan();
            let (m, lost) = reading_to_mcl(&Reading { utt: plan.utt.clone(), confidence: 100, certainty: plan.certainty });
            assert_eq!(m, s.message());
            assert_eq!(lost.0.is_empty(), s.lossless());
        }
    }

    /// 6L5 step 3: a clause the town copied as `Content` is said with `Say::of_content`, whose message is the
    /// adapter's for every clause of the baseline lines and the development corpus that the adapter turns whole.
    #[test]
    fn of_content_gives_the_adapters_message() {
        use crate::english::{Engine, LanguageContext, LanguageEngine};
        let cx = LanguageContext::everything();
        let lines: Vec<&str> = include_str!("../../../../languages/en/chat-english-baseline.tsv").lines().skip(1).filter_map(|l| l.split('\t').nth(1)).collect();
        assert!(lines.len() >= 100);
        let (mut same, mut differ) = (0, Vec::new());
        for l in lines {
            let Some(r) = Engine.analyze(l, &cx).readings.into_iter().next() else { continue };
            let Some(c) = r.utt.content.clone() else { continue };
            let mut plain = r.clone();
            if let Some(c) = plain.utt.content.as_mut() {
                c.frame = c.frame.take().map(|f| Frame { message: None, ..f });
            }
            let (want, lost) = reading_to_mcl(&plain);
            let say = Say::of_content(r.utt.act, &c).certainty(r.certainty);
            if !lost.0.is_empty() || !say.lossless() {
                continue;
            }
            if say.message() == want {
                same += 1;
            } else {
                differ.push(l);
            }
        }
        assert!(same > 20, "{same}");
        assert!(differ.is_empty(), "{differ:?} {:?}", differ.first().map(|l| { let r = Engine.analyze(l, &cx).readings.into_iter().next().unwrap(); let c = r.utt.content.clone().unwrap(); format!("{c:?}") }));
    }

    #[test]
    fn np_it_is_lossless_and_composes_it_costs_while_keeping_referent() {
        use crate::english::{LanguageContext, Variation};
        let s = Say::new(Act::Assert, EConcept::Cost).thing(Np::It(EConcept::Bread, 42)).coins(2);
        assert!(s.lossless());
        let m = s.message();
        assert_eq!(m.validate(), Ok(()));
        assert!(m.nodes.contains(&Node::En(Ent::Thing(42))), "{m:?}");
        let plan = s.plan();
        let c = plan.utt.content.as_ref().expect("content");
        assert_eq!(c.thing, Arg::Thing { concept: EConcept::Bread, det: Det::The, referent: Some(42) });
        let cx = LanguageContext::everything();
        assert_eq!(crate::english::realize::realize_by(&plan, &cx, Variation::default(), 0, true).text, "It costs 2 coins.");
    }
}
