//! Adapters between a present English reading and MCL (packet 2L9).
//!
//! * [`reading_to_mcl`] turns a reading into a valid message and lists what it could not carry.
//! * [`mcl_to_plan`] turns a message into the speech plan the present realizer can say, and lists
//!   what the plan leaves out. No plan comes back for an act, a shape or an event the English
//!   side has no word for.
//!
//! Each loss is one of a few short names (the same name is listed once for each time it
//! happens): `pronoun` (he, she, they, we, it with no referent), `name`, `concept`,
//! `predicate` (a noun used as a verb), `role` (no role of the event's signature takes it),
//! `qty`, `coins`, `owner`, `quality`, `possessive`, `until`, `cue`, `question word`, `asked`,
//! `not convertible` (the reading gave no valid message); and, the other way, `act`, `operator`,
//! `shape`, `record`, `id kind`, `tense`, `attribute`, `time`, `source`, `description`.

use super::lexicon;
use super::{
    Act, Arg, Certainty, Concept as EConcept, Content, Det, Quality, Reading, Register, SpeechPlan, Time, Utterance,
    Wh,
};
use crate::mcl::legend::{self, Class};
use crate::mcl::{
    self, Attrs, Aspect, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense,
};

/// What a conversion left out, one short name for each loss.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Lost(pub Vec<&'static str>);

fn legend_name(c: EConcept) -> String {
    match c {
        EConcept::Builder => "Carpenter".to_string(),
        EConcept::Guard => "Warden".to_string(),
        EConcept::Trader => "Stallkeeper".to_string(),
        EConcept::WorkV => "Labour".to_string(),
        EConcept::HelpV => "Aid".to_string(),
        other => format!("{other:?}"),
    }
}

pub(crate) fn to_legend(c: EConcept) -> Option<Concept> {
    legend::concept(&legend_name(c))
}

pub(crate) fn from_legend(c: Concept) -> Option<EConcept> {
    let name = legend::name_of(c);
    // the concepts of the questions villagers ask (5L3b) and of the news and the board (5L3c) read back too; the rest of `MORE` do not
    const ASKED: [EConcept; 41] = [
        EConcept::Flour,
        EConcept::Grain,
        EConcept::Season,
        EConcept::Family,
        EConcept::Like,
        EConcept::Distance,
        EConcept::Duration,
        EConcept::Happen,
        EConcept::Talk,
        EConcept::NoticeBoard,
        EConcept::News,
        EConcept::Year,
        // the words of the requests and of the week (docs/lingua.md 22.15)
        EConcept::Post,
        EConcept::Notice,
        EConcept::Reward,
        EConcept::Monday,
        EConcept::Tuesday,
        EConcept::Wednesday,
        EConcept::Thursday,
        EConcept::Friday,
        EConcept::Saturday,
        EConcept::Sunday,
        // the words of the legends and of the canon (docs/lingua.md 22.16)
        EConcept::Dragon,
        EConcept::King,
        EConcept::Sea,
        EConcept::Capital,
        EConcept::Mountains,
        EConcept::Legend,
        EConcept::Exist,
        EConcept::Grandfather,
        EConcept::Grandmother,
        EConcept::Refuse,
        // a beast killed for a price ("I will kill the boar for 13 coins.")
        EConcept::Kill,
        EConcept::Meat,
        // the four beasts, kinds of Animal
        EConcept::Boar,
        EConcept::Wolf,
        EConcept::Deer,
        EConcept::Squirrel,
        EConcept::East,
        EConcept::South,
        EConcept::West,
    ];
    EConcept::ALL.into_iter().chain(ASKED).find(|e| legend_name(*e) == name)
}

use crate::mcl::good_name;

pub(super) fn quality_concept(q: Quality) -> Option<&'static str> {
    q.mcl().map(legend::name_of)
}

fn quality_of(name: &str) -> Option<Quality> {
    Quality::from_mcl(legend::concept(name)?)
}

pub(super) fn mcl_certainty(c: Certainty) -> mcl::Certainty {
    match c {
        Certainty::Sure => mcl::Certainty::Sure,
        Certainty::Think => mcl::Certainty::Think,
        Certainty::Heard => mcl::Certainty::Heard,
        Certainty::Guess => mcl::Certainty::Guess,
        Certainty::DontKnow => mcl::Certainty::DontKnow,
    }
}

fn eng_certainty(c: mcl::Certainty) -> Certainty {
    match c {
        mcl::Certainty::Sure => Certainty::Sure,
        mcl::Certainty::Think => Certainty::Think,
        mcl::Certainty::Heard => Certainty::Heard,
        mcl::Certainty::Guess => Certainty::Guess,
        mcl::Certainty::DontKnow => Certainty::DontKnow,
    }
}

pub(super) fn is_day_word(c: EConcept) -> bool {
    matches!(c, EConcept::Morning | EConcept::Day | EConcept::Evening | EConcept::Night)
}

/// The marker of a plural with no number (docs/lingua.md 19.6): the legend's `Plural` as a quality of a description.
pub(super) fn plural_quality() -> Option<Concept> {
    legend::concept("Plural")
}

/// Whether a noun group of a plan is a plural with no number said: a count noun of a thing, an animal, a person or a place,
/// bare or with "some" or "any", that no number counts and that nobody owns (`Det::Bare` of a count noun is plural in the plan already).
pub(super) fn is_plural_group(c: EConcept, det: Det, qty: Option<u32>) -> bool {
    qty.is_none()
        && matches!(det, Det::Bare | Det::Some)
        && !lexicon::entry(c).mass
        && !is_day_word(c)
        && to_legend(c).is_some_and(|l| matches!(legend::entry(l).class, Class::Thing | Class::Animal | Class::Person | Class::Place))
}

/// "something", "anything", "someone", "anyone" read as a count noun with "some": a thing or a person left open.
/// A plural that was said ("some things", "some people") is read as `Det::Bare`, so this is the open pronoun alone.
pub(super) fn is_open_pronoun(c: EConcept, det: Det, qty: Option<u32>) -> bool {
    det == Det::Some && qty.is_none() && matches!(c, EConcept::Thing | EConcept::Person)
}

pub(super) fn nx() -> Node {
    Node::Nx { start: 0, len: 0 }
}

pub(super) fn desc(concept: Concept) -> Ent {
    Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: false }
}

/// One given night is the current night in the time construction.
pub(super) fn tonight() -> Ent {
    Ent::Desc { concept: EConcept::Night.mcl(), count: Some(1), qualities: Vec::new(), of: None, given: true }
}

// ----------------------------------------------------------------------- reading to MCL

struct Bld {
    nodes: Vec<Node>,
    names: Vec<String>,
    lost: Vec<&'static str>,
    /// The main event and the roles asked about, for fixing the question.
    main: Option<NodeId>,
    /// For the composer only (never sent): the town's own words as names ("a short walk", "Harlley house"),
    /// and "he", "she" and "it" as the persons and the thing they stand for.
    free: bool,
}

impl Bld {
    fn push(&mut self, n: Node) -> NodeId {
        self.nodes.push(n);
        NodeId((self.nodes.len() - 1) as u8)
    }

    fn lose(&mut self, what: &'static str) {
        self.lost.push(what);
    }

    /// The node of an argument; none for an argument that says nothing.
    fn arg(&mut self, a: &Arg, qty: Option<u32>, owner: Option<NodeId>) -> Option<NodeId> {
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
                        count: if *det == Det::This && is_day_word(*concept) { Some(1) } else { qty.and_then(|n| u16::try_from(n).ok()) },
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
    fn kind_of_plural(&mut self, id: NodeId) {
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
    fn put(&mut self, roles: &mut Vec<(Role, NodeId)>, cands: &[Role], ok: &dyn Fn(Role) -> bool, id: NodeId, loss: &'static str) {
        for r in cands {
            if ok(*r) && !roles.iter().any(|(k, _)| k == r) {
                roles.push((*r, id));
                return;
            }
        }
        self.lose(loss);
    }

    fn time(&mut self, t: &Time, roles: &mut Vec<(Role, NodeId)>, attrs: &mut Attrs) {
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
            // "until tomorrow" (6L8): the inner time in the until role
            Time::Until(inner) => {
                let (mut inner_roles, mut inner_attrs) = (Vec::new(), Attrs::NONE);
                self.time(inner, &mut inner_roles, &mut inner_attrs);
                roles.extend(inner_roles.into_iter().map(|(r, id)| (if r == Role::Time { Role::Until } else { r }, id)));
            }
        }
    }

    /// Builds the event of a clause at the slot `at`.
    fn event(&mut self, c: &Content, at: NodeId) {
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
        let ok = |r: Role| matches!(r, Role::Time | Role::Place) || sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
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
            } else if self.free {
                &[Role::Recipient, Role::Patient, Role::Goal, Role::Source, Role::Topic]
            } else {
                &[Role::Recipient, Role::Patient, Role::Goal, Role::Source]
            };
            self.put(&mut roles, cands, &ok, id, "role");
        }
        let long = !be && matches!(c.thing, Arg::Thing { concept: EConcept::Duration, .. });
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
                EConcept::Tell | EConcept::Ask | EConcept::Remember) { &[Role::Topic] } else { &[Role::Theme, Role::Quality] };
            let cands: &[Role] = if self.free && cands.len() > 1 { &[Role::Theme, Role::Quality, Role::Purpose] } else { cands };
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

    fn finish_event(&mut self, concept: Concept, mut roles: Vec<(Role, NodeId)>, attrs: Attrs, at: NodeId) {
        for alt in legend::signature(concept).needs {
            if !alt.iter().any(|r| roles.iter().any(|(k, _)| k == r)) {
                let r = alt[0];
                let id = if r == Role::Topic { self.push(nx()) } else { self.push(Node::En(Ent::Unknown)) };
                roles.push((r, id));
            }
        }
        self.nodes[at.0 as usize] = Node::Ev { concept, roles, attrs };
    }

    /// "What is your name?" and "My name is Ilka": the owner has the name.
    fn name_clause(&mut self, c: &Content, at: NodeId) {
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
    fn infinitive(&mut self, c: &Content, inner: EConcept, at: NodeId) {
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
    fn proposition(&mut self, c: &Content, at: NodeId) {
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
    fn linked(&mut self, c: &Content, link: &super::Link, at: NodeId) {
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
            Op::Believes | Op::Knows | Op::Says => {
                let holder = self.arg(&link.holder, None, None).unwrap_or_else(|| self.push(Node::En(Ent::Unknown)));
                vec![holder, me]
            }
            _ => std::iter::once(me).chain(others).collect(),
        };
        self.nodes[at.0 as usize] = Node::Op { op: link.op, args };
    }

    fn asked_nodes(&self) -> Vec<usize> {
        (0..self.nodes.len()).filter(|i| matches!(self.nodes[*i], Node::En(Ent::Asked))).collect()
    }
}

/// A controlled verb can take a person as its direct object, such as the recipient of Aid.
pub(super) fn infinitive_person_object(verb: EConcept, object: &Arg) -> bool {
    let person = match object {
        Arg::Speaker | Arg::Addressee | Arg::Name(_) | Arg::Third(0 | 1 | 3) => true,
        Arg::Thing { concept, .. } => super::lexicon::is_person(*concept),
        _ => false,
    };
    let Some(concept) = to_legend(verb) else { return false };
    let signature = legend::signature(concept);
    let allows = |role| signature.may.contains(&role) || signature.needs.iter().any(|roles| roles.contains(&role));
    person && !allows(Role::Theme) && (allows(Role::Recipient) || allows(Role::Patient))
}

pub(crate) fn mcl_act(a: Act) -> mcl::Act {
    match a {
        Act::Greet => mcl::Act::Greet,
        Act::Farewell => mcl::Act::Farewell,
        Act::Thank => mcl::Act::Thank,
        Act::Apologize => mcl::Act::Apologise,
        Act::Assert => mcl::Act::Assert,
        Act::AskWh(_) => mcl::Act::AskWh,
        Act::AskIf => mcl::Act::AskIf,
        Act::Request => mcl::Act::Request,
        Act::Offer => mcl::Act::Offer,
        Act::Promise => mcl::Act::Promise,
        Act::Propose => mcl::Act::Propose,
        Act::Accept => mcl::Act::Accept,
        Act::Refuse => mcl::Act::Refuse,
        Act::Clarify => mcl::Act::Clarify,
        Act::Exclaim => mcl::Act::Exclaim,
        Act::Warn => mcl::Act::Warn,
    }
}

/// Makes the question ask exactly one thing, by the question word when the clause does not.
fn fix_question(b: &mut Bld, wh: Wh) -> bool {
    let found = b.asked_nodes();
    if found.len() > 1 {
        for i in &found[1..] {
            b.nodes[*i] = Node::En(Ent::Unknown);
        }
        b.lose("asked");
    }
    if !found.is_empty() {
        return true;
    }
    let Some(main) = b.main else { return false };
    let Node::Ev { concept, .. } = b.nodes[main.0 as usize].clone() else { return false };
    let sig = legend::signature(concept);
    let long = match &b.nodes[main.0 as usize] {
        Node::Ev { roles, .. } => roles.iter().any(|(r, n)| {
            *r == Role::Time && matches!(&b.nodes[n.0 as usize], Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Duration")
        }),
        _ => false,
    };
    let ok = |r: Role| matches!(r, Role::Time | Role::Place) || (r == Role::Amount && long) || sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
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
    let id = b.push(Node::En(Ent::Asked));
    if let Node::Ev { roles, .. } = &mut b.nodes[main.0 as usize] {
        roles.retain(|(r, _)| *r != role);
        roles.push((role, id));
    }
    true
}

/// A reading as a valid message, and what it could not carry.
pub fn reading_to_mcl(r: &Reading) -> (Message, Lost) {
    to_mcl(r, false)
}

/// The message of a reading for the composer alone: free text as names, "he", "she", "it" kept.
pub(super) fn reading_to_mcl_free(r: &Reading) -> (Message, Lost) {
    to_mcl(r, true)
}

fn to_mcl(r: &Reading, free: bool) -> (Message, Lost) {
    if let Some(m) = r.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()) {
        return ((**m).clone(), Lost(Vec::new()));
    }
    let mut b = Bld { nodes: Vec::new(), names: Vec::new(), lost: Vec::new(), main: None, free };
    let root = b.push(nx());
    let mut act = mcl_act(r.utt.act);
    let mut source = Source::None;
    match &r.utt.content {
        None => b.nodes[root.0 as usize] = Node::En(Ent::Unknown),
        Some(c) if !matches!(c.source, Arg::None) => {
            // Reported speech: "the baker said the bread is ready".
            let holder = b.arg(&c.source, None, None).unwrap_or(root);
            let inner = b.push(nx());
            let mut plain = c.clone();
            plain.source = Arg::None;
            b.proposition(&plain, inner);
            b.nodes[root.0 as usize] = Node::Op { op: Op::Says, args: vec![holder, inner] };
            if act == mcl::Act::Assert {
                act = mcl::Act::Report;
            }
            source = match b.nodes.get(holder.0 as usize) {
                Some(Node::En(e @ (Ent::Person(_) | Ent::Record(_) | Ent::Unknown | Ent::Speaker | Ent::Addressee))) => Source::Told(e.clone()),
                _ => Source::Told(Ent::Unknown),
            };
        }
        Some(c) => {
            b.proposition(c, root);
            if let Some(a) = c.frame.as_ref().and_then(|f| f.act) {
                act = a;
            }
        }
    }
    if let Act::AskWh(wh) = r.utt.act {
        if !fix_question(&mut b, wh) {
            act = mcl::Act::AskIf;
            b.lose("question word");
            for i in b.asked_nodes() {
                b.nodes[i] = Node::En(Ent::Unknown);
            }
        }
    } else {
        for i in b.asked_nodes() {
            b.nodes[i] = Node::En(Ent::Unknown);
        }
    }
    if r.utt.cue.is_some() {
        b.lose("cue");
    }
    let m = Message {
        act,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: mcl_certainty(r.certainty),
        source,
        nodes: b.nodes,
        names: b.names,
    }
    .canonical();
    let mut lost = Lost(b.lost);
    if m.validate().is_ok() || (free && m.nodes.len() <= mcl::MAX_NODES) {
        return (m, lost);
    }
    // The reading gave no valid message: only its act and its certainty stay.
    lost.0.push("not convertible");
    let fallback = Message {
        act: m.act,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: m.certainty,
        source: Source::None,
        nodes: vec![if m.act == mcl::Act::AskWh { Node::En(Ent::Asked) } else { Node::En(Ent::Unknown) }],
        names: Vec::new(),
    };
    let fallback = if fallback.validate().is_ok() { fallback } else { Message { act: mcl::Act::AskIf, ..fallback } };
    (fallback, lost)
}

// ----------------------------------------------------------------------- MCL to a plan

struct Rd<'a> {
    m: &'a Message,
    lost: Vec<&'static str>,
    asked: Option<Wh>,
    /// The amount of the description `thing_arg` read last.
    count: Option<u16>,
}

impl<'a> Rd<'a> {
    fn lose(&mut self, what: &'static str) {
        self.lost.push(what);
    }

    fn node(&self, id: NodeId) -> Option<&'a Node> {
        self.m.nodes.get(id.0 as usize)
    }

    fn thing_arg(&mut self, id: NodeId, det_of: &mut Option<Arg>) -> Arg {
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

    fn time_role(&mut self, id: NodeId, c: &mut Content) {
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
                _ => match from_legend(*concept).filter(|w| super::analyze::is_weekday(*w)) {
                    Some(w) => c.time = Time::Weekday(w),
                    None => self.lose("time"),
                },
            },
            _ => self.lose("time"),
        }
    }

    /// "I want to sleep": the holder's wish for an event, as `Want` over the event's verb.
    fn wants(&mut self, args: &[NodeId]) -> Option<Content> {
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
    fn content(&mut self, id: NodeId) -> Option<Content> {
        if let Some(Node::Op { op: Op::Wants, args }) = self.node(id) {
            return self.wants(args);
        }
        let Some(Node::Ev { concept, roles, attrs }) = self.node(id) else {
            self.lose("shape");
            return None;
        };
        let name = legend::name_of(*concept);
        let Some(pred) = from_legend(*concept) else {
            self.lose("concept");
            return None;
        };
        if legend::get(*concept).map(|e| e.class) != Some(Class::Event) {
            self.lose("predicate");
            return None;
        }
        let mut c = Content::new(pred);
        c.neg = attrs.negative;
        // "I need to sleep" is a duty of a verb: the inner verb with `Must`, read as `Need`.
        let must = attrs.modality == Modality::Must && pred.is_verb() && pred != EConcept::Be;
        c.ongoing = attrs.aspect == Some(Aspect::Ongoing);
        if attrs.aspect.is_some_and(|a| a != Aspect::State && a != Aspect::Ongoing) || (attrs.modality != Modality::None && !must) {
            self.lose("attribute");
        }
        let mut owner: Option<Arg> = None;
        let mut have_name = false;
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
            if *role == Role::Quality {
                match self.node(*rid) {
                    Some(Node::En(Ent::Desc { concept: q, .. })) => match quality_of(legend::name_of(*q)) {
                        Some(q) => c.quality = Some(q),
                        None => self.lose("quality"),
                    },
                    // "What season is it?", "How far is the inn?": the thing asked is the quality of the season or the distance
                    Some(Node::En(Ent::Asked))
                        if roles.iter().any(|(_, n)| matches!(self.node(*n), Some(Node::En(Ent::Desc { concept, .. })) if matches!(legend::name_of(*concept), "Season" | "Distance" | "News"))) =>
                    {
                        c.thing = Arg::Asked
                    }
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

fn plan_act(a: mcl::Act) -> Option<Act> {
    Some(match a {
        mcl::Act::Greet => Act::Greet,
        mcl::Act::Farewell => Act::Farewell,
        mcl::Act::Thank => Act::Thank,
        mcl::Act::Apologise => Act::Apologize,
        mcl::Act::Assert | mcl::Act::Report | mcl::Act::Announce => Act::Assert,
        mcl::Act::AskIf => Act::AskIf,
        mcl::Act::Request => Act::Request,
        mcl::Act::Offer => Act::Offer,
        mcl::Act::Promise => Act::Promise,
        mcl::Act::Propose => Act::Propose,
        mcl::Act::Accept => Act::Accept,
        mcl::Act::Refuse => Act::Refuse,
        mcl::Act::Clarify => Act::Clarify,
        mcl::Act::Exclaim => Act::Exclaim,
        mcl::Act::Warn => Act::Warn,
        _ => return None,
    })
}

/// A message as the speech plan the present realizer can say, and what the plan leaves out.
/// No plan for an act the English side has none for, a root that is not an event (or a
/// negation, a report or a reason of one), an event with no English concept, or an operator.
pub fn mcl_to_plan(m: &Message) -> (Option<SpeechPlan>, Lost) {
    let mut rd = Rd { m, lost: Vec::new(), asked: None, count: None };
    let Some(act) = plan_act(m.act).or_else(|| (m.act == mcl::Act::AskWh).then_some(Act::AskWh(Wh::What))) else {
        return (None, Lost(vec!["act"]));
    };
    if m.act == mcl::Act::Announce || m.act == mcl::Act::Report {
        rd.lose("act");
    }
    if !matches!(m.source, Source::None | Source::Told(_)) {
        rd.lose("source");
    }
    let Some(root) = m.nodes.first() else { return (None, Lost(vec!["shape"])) };
    let mut certainty = eng_certainty(m.certainty);
    let content = match root {
        Node::En(Ent::Unknown) | Node::Nx { .. } => {
            if matches!(root, Node::Nx { .. }) {
                rd.lose("shape");
            }
            None
        }
        Node::En(_) => {
            rd.lose("shape");
            None
        }
        Node::Ev { .. } => match rd.content(NodeId(0)) {
            Some(c) => Some(c),
            None => return (None, Lost(rd.lost)),
        },
        Node::Op { op: Op::Wants, .. } => match rd.content(NodeId(0)) {
            Some(c) => Some(c),
            None => return (None, Lost(rd.lost)),
        },
        Node::Op { op: Op::Not, args } if args.len() == 1 => match rd.content(args[0]) {
            Some(mut c) => {
                c.neg = !c.neg;
                Some(c)
            }
            None => return (None, Lost(rd.lost)),
        },
        Node::Op { op: Op::Says, args } if args.len() == 2 => {
            let mut ignore = None;
            let holder = rd.thing_arg(args[0], &mut ignore);
            match rd.content(args[1]) {
                Some(mut c) => {
                    c.source = holder;
                    certainty = Certainty::Heard;
                    Some(c)
                }
                None => return (None, Lost(rd.lost)),
            }
        }
        Node::Op { op: Op::Because, args } if args.len() == 2 => {
            let effect = rd.content(args[0]);
            let cause = rd.content(args[1]);
            match (effect, cause) {
                (Some(mut e), Some(c)) => {
                    e.reason = Some(Box::new(c));
                    Some(e)
                }
                _ => return (None, Lost(rd.lost)),
            }
        }
        Node::Op { .. } => {
            rd.lose("operator");
            return (None, Lost(rd.lost));
        }
        Node::Nu { .. } => {
            rd.lose("shape");
            None
        }
    };
    let act = match (act, rd.asked) {
        (Act::AskWh(_), Some(w)) => Act::AskWh(w),
        (Act::AskWh(_), None) => {
            // The question's word follows the role asked; an asked role of a plain argument is read as who or what.
            let w = ask_word(m, content.as_ref());
            Act::AskWh(w)
        }
        (a, _) => a,
    };
    let plan = SpeechPlan {
        utt: Utterance { act, content, cue: None },
        certainty,
        register: Register::Plain,
        emoji: false,
    };
    (Some(plan), Lost(rd.lost))
}

/// The question word of a question whose asked part is an argument of the content.
fn ask_word(m: &Message, c: Option<&Content>) -> Wh {
    let asked_in = |a: &Arg| *a == Arg::Asked;
    match c {
        Some(c) if asked_in(&c.place) => Wh::Where,
        Some(c) if asked_in(&c.agent) => Wh::Who,
        Some(c) if asked_in(&c.patient) => Wh::Who,
        Some(c) if asked_in(&c.owner) => Wh::Whose,
        _ => {
            let _ = m;
            Wh::What
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::b2c1::{is_read, DEV};
    use super::super::{Engine, LanguageContext, LanguageEngine};
    use super::*;
    use std::collections::BTreeMap;

    const EXAMPLES: &str = include_str!("../../../../docs/mcl-examples.txt");

    /// Lowest count of corpus lines whose reading converts with nothing lost.
    const LOSSLESS_FLOOR: usize = 110;
    /// Lowest count of worked examples that give a plan.
    const PLAN_FLOOR: usize = 50;

    fn examples() -> Vec<Message> {
        let mut v = Vec::new();
        for line in EXAMPLES.lines() {
            if let Some(r) = line.strip_prefix("mcl: ") {
                v.push(r);
            } else if let Some((_, r)) = line.split_once(" msg: ") {
                v.push(r);
            }
        }
        v.into_iter().map(|t| Message::parse(t).unwrap()).collect()
    }

    fn table(title: &str, counts: &BTreeMap<&'static str, usize>) {
        println!("{title}");
        for (k, n) in counts {
            println!("  {k:<16}{n}");
        }
    }

    #[test]
    fn every_corpus_reading_converts() {
        let cx = LanguageContext::everything();
        let (mut read, mut lossless, mut fallbacks) = (0, 0, 0);
        let mut by_kind: BTreeMap<&'static str, usize> = BTreeMap::new();
        let mut back_same = 0;
        for line in DEV {
            if !is_read(line) {
                continue;
            }
            let a = Engine.analyze(line.text, &cx);
            let r = a.readings.first().unwrap();
            let (m, lost) = reading_to_mcl(r);
            read += 1;
            assert_eq!(m.validate(), Ok(()), "{}\n{}", line.text, m.spell());
            assert_eq!(Message::parse(&m.spell()).unwrap(), m, "{}", line.text);
            if lost.0.contains(&"not convertible") {
                fallbacks += 1;
                println!("NOT CONVERTIBLE {:?} {:?}", line.text, r.utt);
            }
            if lost.0.is_empty() {
                lossless += 1;
                // Lossless: the plan that comes back has the same act and event.
                if let (Some(p), _) = mcl_to_plan(&m) {
                    let same_pred = match (&p.utt.content, &r.utt.content) {
                        (Some(x), Some(y)) => x.pred == y.pred,
                        (None, None) => true,
                        _ => false,
                    };
                    back_same += usize::from(same_pred && p.utt.act == r.utt.act);
                }
            }
            for l in &lost.0 {
                *by_kind.entry(*l).or_default() += 1;
            }
        }
        table("LOSSES READING TO MCL (each time)", &by_kind);
        println!("read {read}, lossless {lossless}, not convertible {fallbacks}, back with the same act and predicate {back_same}");
        assert!(read >= 140, "{read}");
        assert!(lossless >= LOSSLESS_FLOOR, "{lossless} lines convert with nothing lost");
        assert!(fallbacks <= read / 10, "{fallbacks} readings gave no valid message");
    }

    #[test]
    fn mcl_to_plan_on_the_examples() {
        let all = examples();
        let (mut plans, mut none) = (0, 0);
        let mut by_kind: BTreeMap<&'static str, usize> = BTreeMap::new();
        let mut why_none: BTreeMap<&'static str, usize> = BTreeMap::new();
        for m in &all {
            let (plan, lost) = mcl_to_plan(m);
            match plan {
                Some(_) => plans += 1,
                None => {
                    none += 1;
                    *why_none.entry(lost.0.first().copied().unwrap_or("?")).or_default() += 1;
                }
            }
            for l in &lost.0 {
                *by_kind.entry(*l).or_default() += 1;
            }
            assert!(plan.is_some() || !lost.0.is_empty(), "no plan and no reason: {}", m.spell());
        }
        table("LOSSES MCL TO PLAN (each time)", &by_kind);
        table("NO PLAN, FIRST REASON", &why_none);
        println!("examples {}, plans {plans}, none {none}", all.len());
        assert_eq!(all.len(), 92);
        assert!(plans >= PLAN_FLOOR, "{plans} plans");
    }

    #[test]
    fn a_plan_comes_back_as_the_same_reading() {
        let cx = LanguageContext::everything();
        let a = Engine.analyze("Do you have any bread?", &cx);
        let r = a.readings.first().unwrap();
        let (m, lost) = reading_to_mcl(r);
        assert!(m.validate().is_ok(), "{}", m.spell());
        let (plan, _) = mcl_to_plan(&m);
        let plan = plan.expect("a plan");
        assert_eq!(plan.utt.act, r.utt.act, "lost {lost:?}");
        assert_eq!(plan.utt.content.as_ref().map(|c| c.pred), r.utt.content.as_ref().map(|c| c.pred));
        // A greeting is an act with nothing to say.
        let a = Engine.analyze("Hello!", &cx);
        let (m, lost) = reading_to_mcl(a.readings.first().unwrap());
        assert_eq!(m.act, mcl::Act::Greet);
        assert!(lost.0.is_empty());
        // An act the English side has no word for gives no plan, and says why.
        let praise = Message::parse("mcl1 Praise sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
        assert_eq!(mcl_to_plan(&praise), (None, Lost(vec!["act"])));
    }
}
