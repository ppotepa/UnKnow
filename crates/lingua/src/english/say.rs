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

mod builder;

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
    /// The roles a clause carries beside its flat slots (a goal, a source, a beneficiary), in the order read.
    participants: Vec<(Role, Np)>,
    /// The clause names a role it could not place (`Content::open_participant`): the message cannot say it whole.
    open_participant: bool,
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
        Say { act, event: Some(event), certainty: Certainty::Sure, register: Register::Plain, agent: None, inner_agent: None, patient: None, thing: None, place: None, participants: Vec::new(), open_participant: false, owner: None, reason: None, source: None, link: None, frame: None, qty: None, coins: None, ongoing: false, neg: false, command: false, time: Time::None, quality: None }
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
        s.participants = c.participants.iter().filter_map(|(role, arg)| np(arg).map(|n| (*role, n))).collect();
        s.open_participant = c.open_participant;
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
        c.participants = self.participants.iter().map(|(role, n)| (*role, n.arg())).collect();
        c.open_participant = self.open_participant;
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

#[cfg(test)]
mod open_tests;
#[cfg(test)]
mod tests;
