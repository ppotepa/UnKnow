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
    /// A kind with no determiner ("wheat", "3 wheat").
    Bare(EConcept),
    /// A kind asked for ("some wheat"); the message is the same as `Bare`.
    Some(EConcept),
    A(EConcept),
    The(EConcept),
    This(EConcept),
}

impl Np {
    fn arg(&self) -> Arg {
        let thing = |concept, det| Arg::Thing { concept, det, referent: None };
        match self {
            Np::Speaker => Arg::Speaker,
            Np::Addressee => Arg::Addressee,
            Np::Asked => Arg::Asked,
            Np::Unknown => Arg::Unknown,
            Np::They => Arg::Third(3),
            Np::Name(s) => Arg::Name(s.clone()),
            Np::Bare(c) => thing(*c, Det::Bare),
            Np::Some(c) => thing(*c, Det::Some),
            Np::A(c) => thing(*c, Det::A),
            Np::The(c) => thing(*c, Det::The),
            Np::This(c) => thing(*c, Det::This),
        }
    }
}

/// One line to say.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Say {
    act: Act,
    event: Option<EConcept>,
    certainty: Certainty,
    register: Register,
    agent: Option<Np>,
    patient: Option<Np>,
    thing: Option<Np>,
    place: Option<Np>,
    qty: Option<u32>,
    coins: Option<u32>,
    ongoing: bool,
    neg: bool,
    time: Time,
    quality: Option<Quality>,
}

impl Say {
    /// A line of this act about this event.
    pub fn new(act: Act, event: EConcept) -> Say {
        Say { act, event: Some(event), certainty: Certainty::Sure, register: Register::Plain, agent: None, patient: None, thing: None, place: None, qty: None, coins: None, ongoing: false, neg: false, time: Time::None, quality: None }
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
        let mut b = B { nodes: vec![nx()], names: Vec::new(), lost: false, asking: matches!(self.act, Act::AskWh(_)) };
        match self.event {
            None => b.nodes[0] = Node::En(Ent::Unknown),
            Some(e) => b.event(self, e, 0),
        }
        let mut act = mcl_act(self.act);
        if let Act::AskWh(wh) = self.act {
            if !b.fix_question(wh) {
                act = mcl::Act::AskIf;
                b.lost = true;
            }
        }
        let m = Message { act, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: mcl_certainty(self.certainty), source: Source::None, nodes: b.nodes, names: b.names }.canonical();
        (m, b.lost)
    }

    /// The older plan of the line, with the message in its place.
    pub fn plan(&self) -> SpeechPlan {
        let content = self.event.map(|e| {
            let mut c = Content::new(e);
            let arg = |n: &Option<Np>| n.as_ref().map_or(Arg::None, Np::arg);
            c.agent = arg(&self.agent);
            c.patient = arg(&self.patient);
            c.thing = arg(&self.thing);
            c.place = arg(&self.place);
            c.coins = self.coins;
            c.ongoing = self.ongoing;
            c.qty = self.qty;
            c.neg = self.neg;
            c.time = self.time.clone();
            c.quality = self.quality;
            if self.lossless() {
                c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None, act: None, message: Some(Box::new(self.message())) });
            }
            c
        });
        SpeechPlan { utt: Utterance { act: self.act, content, cue: None }, certainty: self.certainty, register: self.register, emoji: false }
    }
}

struct B {
    nodes: Vec<Node>,
    names: Vec<String>,
    /// A role the event does not take was dropped: the message does not say all the plan says.
    lost: bool,
    /// The line is a question word's: an `Asked` stays.
    asking: bool,
}

impl B {
    fn push(&mut self, n: Node) -> NodeId {
        self.nodes.push(n);
        NodeId((self.nodes.len() - 1) as u8)
    }

    fn np(&mut self, n: &Np, qty: Option<u32>) -> NodeId {
        let asking = self.asking;
        let thing = |c: EConcept, given: bool, this: bool| match to_legend(c) {
            Some(concept) => Ent::Desc {
                concept,
                count: if this && is_day_word(c) { Some(1) } else { qty.and_then(|n| u16::try_from(n).ok()) },
                qualities: Vec::new(),
                of: None,
                given,
            },
            None => Ent::Unknown,
        };
        let ent = match n {
            Np::Speaker => Ent::Speaker,
            Np::Addressee => Ent::Addressee,
            Np::Asked => if asking { Ent::Asked } else { Ent::Unknown },
            Np::Unknown => Ent::Unknown,
            Np::They => match to_legend(EConcept::Person) {
                Some(c) => Ent::Desc { concept: c, count: Some(2), qualities: Vec::new(), of: None, given: true },
                None => Ent::Unknown,
            },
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
                    Ent::Unknown
                }
            }
            Np::Bare(c) | Np::Some(c) | Np::A(c) => thing(*c, false, false),
            Np::The(c) => thing(*c, true, false),
            Np::This(c) => thing(*c, true, true),
        };
        self.push(Node::En(ent))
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
        let Node::Ev { concept, .. } = self.nodes[0].clone() else { return false };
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
        if let Node::Ev { roles, .. } = &mut self.nodes[0] {
            roles.retain(|(r, _)| *r != role);
            roles.push((role, id));
        }
        true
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
            Time::Later => attrs.tense = Some((Tense::Future, None)),
            Time::Earlier => {
                attrs.tense = Some((Tense::Past, None));
                day(self, "Earlier");
            }
            Time::Until(_) => debug_assert!(false, "no 'until' in a native line"),
        }
    }

    fn event(&mut self, s: &Say, pred: EConcept, at: usize) {
        if matches!(pred, EConcept::Want | EConcept::Need) {
            if let Some(Np::Bare(inner) | Np::Some(inner) | Np::The(inner) | Np::This(inner)) = &s.thing {
                if inner.is_verb() {
                    return self.infinitive(s, pred, *inner, at);
                }
            }
        }
        self.clause(s, pred, at, s.thing.as_ref(), s.neg);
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
        let be = legend::name_of(concept) == "Be";
        let cost = legend::name_of(concept) == "Cost";
        if let Some(a) = &s.agent {
            let id = self.np(a, None);
            self.put(&mut roles, if be || cost { &[Role::Theme] } else { &[Role::Agent] }, &ok, id);
        }
        if let Some(p) = &s.patient {
            let id = self.np(p, None);
            self.put(&mut roles, &[Role::Recipient, Role::Patient, Role::Goal, Role::Source], &ok, id);
        }
        if let Some(t) = thing {
            let id = self.np(t, s.qty);
            let cands: &[Role] = if matches!(pred, EConcept::Happen | EConcept::Talk) { &[Role::Topic] } else { &[Role::Theme, Role::Quality] };
            self.put(&mut roles, cands, &ok, id);
        } else if let Some(n) = s.qty {
            let id = self.push(Node::Nu { n, coins: false });
            self.put(&mut roles, &[Role::Amount], &ok, id);
        }
        if let Some(p) = &s.place {
            let id = self.np(p, None);
            self.put(&mut roles, &[Role::Place], &ok, id);
        }
        if let Some(n) = s.coins {
            let id = self.push(Node::Nu { n, coins: true });
            self.put(&mut roles, &[Role::Amount], &ok, id);
        }
        if s.ongoing {
            attrs.aspect = Some(Aspect::Ongoing);
        }
        if let Some(q) = s.quality {
            if let Some(qc) = quality_concept(q).and_then(legend::concept) {
                let id = self.push(Node::En(desc(qc)));
                self.put(&mut roles, &[Role::Quality], &ok, id);
            }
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
        let inner_say = Say { thing: None, patient: None, qty: None, quality: None, neg: false, ..s.clone() };
        if pred == EConcept::Need {
            self.clause(&inner_say, inner, at, None, s.neg);
            if let Node::Ev { attrs, .. } = &mut self.nodes[at] {
                attrs.modality = Modality::Must;
            }
        } else {
            let ev = self.push(nx());
            self.clause(&inner_say, inner, ev.0 as usize, None, false);
            let holder = match &s.agent {
                Some(a) => self.np(a, None),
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
            c.frame = None;
        }
        let (m, lost) = reading_to_mcl(&Reading { utt: p.utt, confidence: 100, certainty: p.certainty });
        m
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
        v.push(Say::new(Act::Clarify, C::Look).agent(Np::Addressee).patient(Np::Speaker));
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
        v.push(Say::new(Act::Assert, C::Be).agent(Np::Unknown).place(Np::The(C::Town)).quality(Quality::Near));
        v.push(Say::bare(Act::Apologize).register(Register::Curt).certainty(Certainty::Think));
        v
    }

    #[test]
    fn the_native_message_is_the_adapters() {
        for s in shapes() {
            let plan = s.plan();
            assert_eq!(s.message(), adapters(&plan), "{s:?}");
            // what the adapter loses is what the builder drops
            let mut p = plan.clone();
            if let Some(c) = p.utt.content.as_mut() {
                c.frame = None;
            }
            let (_, lost) = reading_to_mcl(&Reading { utt: p.utt, confidence: 100, certainty: p.certainty });
            assert_eq!(lost.0.is_empty(), s.lossless(), "{s:?} {lost:?}");
            assert_eq!(s.message().validate(), Ok(()), "{s:?}");
        }
    }

    #[test]
    fn the_text_of_the_message_is_the_text_the_town_says_today() {
        use crate::english::{Engine, LanguageContext, LanguageEngine, Variation};
        let cx = LanguageContext::everything();
        for s in shapes() {
            let plan = s.plan();
            for phrase in [0, 1, 5] {
                let var = Variation { greeting: (phrase % 4) as u8, item: phrase as u8 };
                // today's town words a decision from the plan its message gives back (`Said::wording`)
                let mut back = crate::english::speech::plan_of(&adapters(&plan)).0.expect("a plan");
                back.register = plan.register;
                let want = Engine.realize_phrased(&back, &cx, var, phrase);
                let got = crate::english::speech::realize_message(&s.message(), plan.register, &cx, var, phrase).expect("a plan");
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
}
