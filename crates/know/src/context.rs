//! Per-conversation working context: what "it" and "he" mean, the open
//! question, and when a plan should be reconsidered (decision 35, 56).
use crate::claim::Claim;
use kernel::{Hash64, PersonId, PlaceId};
use lingua::mcl::legend::Class as MclClass;
use lingua::mcl::{self, Act as MclAct, Concept as MclConcept, Ent, Message, Node, NodeId, Role as MclRole};

const REFERENTS: usize = 8;
const PENDING: usize = 4;
/// A referent not mentioned for this many turns is forgotten.
const FORGET_AFTER: u32 = 12;
/// A question unanswered for this many turns lapses.
const LAPSE_AFTER: u32 = 8;
const START_SALIENCE: u8 = 100;

/// Minimum integer score for coreference resolution (adapted from lexFlex; docs/lingua.md#talk-memory).
pub const ACCEPT_THRESHOLD: i32 = 700;
/// Minimum score lead over the second candidate to resolve unambiguously.
pub const AMBIGUITY_MARGIN: i32 = 140;

/// Centering role weights (docs/lingua.md).
pub mod role_weight {
    pub const AGENT_OR_TOPIC: u8 = 40;
    pub const PATIENT_OR_THEME: u8 = 30;
    pub const RECIPIENT: u8 = 20;
    pub const PLACE_OR_TIME: u8 = 10;
}

/// What can be talked about.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum RefKind {
    Person(PersonId),
    Thing(u32),
    Place(PlaceId),
    Kind(MclConcept),
}

impl RefKind {
    fn is_person(self) -> bool {
        match self {
            RefKind::Person(_) => true,
            RefKind::Kind(c) => is_person_concept(c),
            RefKind::Thing(_) | RefKind::Place(_) => false,
        }
    }
}

/// What kind of referent an anaphoric expression seeks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RefFilter {
    /// "he", "she", "him", "her", "who" -> RefKind::Person only
    Person,
    /// Specific object instance ("take it", "buy that one") -> RefKind::Thing only (excludes generic Kind, as lexFlex excludes Generic mentions)
    SpecificThing,
    /// "How much is it?", "Is it fresh?" -> RefKind::Thing or non-person/non-place RefKind::Kind
    ThingOrKind,
    /// "there", "that place" -> RefKind::Place or place-class RefKind::Kind
    Place,
    /// Any non-person referent
    NonPerson,
}

/// Givenness hierarchy form licensed by the focus state (Gundel et al. 1993; docs/lingua.md).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Givenness {
    /// Highest-ranked compatible referent, mentioned in current or previous turn, clear of rivals by margin -> pronoun ("it", "they", "there").
    InFocus,
    /// Present in focus store (`referents`) -> definite ("the bread").
    Familiar,
    /// Not yet in focus store -> indefinite ("a loaf" / bare mass "bread").
    New,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Referent {
    pub kind: RefKind,
    pub turn: u32,
    pub salience: u8,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Resolve {
    One(RefKind),
    Ambiguous(Vec<RefKind>),
    None,
}

/// A question put and not yet answered.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Question {
    pub asker: PersonId,
    pub frame: Claim,
    pub turn: u32,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Context {
    pub conv: u32,
    pub turn: u32,
    pub owner: Option<PersonId>,
    pub topic: Option<Claim>,
    referents: Vec<Referent>,
    pending: Vec<Question>,
    qud_messages: Vec<(u32, Message)>,
    topic_message: Option<(u32, Message)>,
}

fn is_person_concept(c: MclConcept) -> bool {
    matches!(mcl::legend::get(c).map(|e| e.class), Some(MclClass::Person | MclClass::Trade))
}

fn is_place_concept(c: MclConcept) -> bool {
    matches!(mcl::legend::get(c).map(|e| e.class), Some(MclClass::Place))
}

fn is_thing_concept(c: MclConcept) -> bool {
    matches!(
        mcl::legend::get(c).map(|e| e.class),
        Some(
            MclClass::Thing
                | MclClass::Material
                | MclClass::Animal
                | MclClass::Need
                | MclClass::Skill
                | MclClass::Feeling
                | MclClass::Relation
        )
    )
}

fn is_ignored_meta_concept(c: MclConcept) -> bool {
    matches!(mcl::legend::name_of(c), "Person" | "Thing" | "Place" | "Time" | "Day" | "?")
}

fn matches_filter(kind: RefKind, filter: RefFilter) -> bool {
    match filter {
        RefFilter::Person => matches!(kind, RefKind::Person(_)),
        RefFilter::SpecificThing => matches!(kind, RefKind::Thing(_)),
        RefFilter::ThingOrKind => match kind {
            RefKind::Thing(_) => true,
            RefKind::Kind(c) => is_thing_concept(c),
            RefKind::Person(_) | RefKind::Place(_) => false,
        },
        RefFilter::Place => match kind {
            RefKind::Place(_) => true,
            RefKind::Kind(c) => is_place_concept(c),
            RefKind::Person(_) | RefKind::Thing(_) => false,
        },
        RefFilter::NonPerson => match kind {
            RefKind::Thing(_) | RefKind::Place(_) => true,
            RefKind::Kind(c) => is_thing_concept(c) || is_place_concept(c),
            RefKind::Person(_) => false,
        },
    }
}

fn weight_for_role(role: MclRole) -> u8 {
    match role {
        MclRole::Agent | MclRole::Topic => role_weight::AGENT_OR_TOPIC,
        MclRole::Patient | MclRole::Theme => role_weight::PATIENT_OR_THEME,
        MclRole::Recipient | MclRole::Beneficiary | MclRole::Side => role_weight::RECIPIENT,
        MclRole::Place
        | MclRole::Goal
        | MclRole::Source
        | MclRole::Time
        | MclRole::Until
        | MclRole::Instrument
        | MclRole::Cause
        | MclRole::Purpose
        | MclRole::Amount
        | MclRole::Quality => role_weight::PLACE_OR_TIME,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BroadCategory {
    Person,
    Place,
    Thing,
    Time,
    Quality,
}

fn concept_category(c: MclConcept) -> Option<BroadCategory> {
    match mcl::legend::get(c)?.class {
        MclClass::Person | MclClass::Trade => Some(BroadCategory::Person),
        MclClass::Place => Some(BroadCategory::Place),
        MclClass::Time => Some(BroadCategory::Time),
        MclClass::Quality => Some(BroadCategory::Quality),
        MclClass::Thing
        | MclClass::Material
        | MclClass::Animal
        | MclClass::Need
        | MclClass::Skill
        | MclClass::Feeling
        | MclClass::Relation => Some(BroadCategory::Thing),
        MclClass::Event => None,
    }
}

fn ent_category(e: &Ent) -> Option<(BroadCategory, bool)> {
    match e {
        Ent::Person(_) | Ent::Name(_) => Some((BroadCategory::Person, true)),
        Ent::Place(_) => Some((BroadCategory::Place, true)),
        Ent::Thing(_) => Some((BroadCategory::Thing, true)),
        Ent::Desc { concept, .. } => Some((concept_category(*concept)?, true)),
        Ent::Speaker | Ent::Addressee => Some((BroadCategory::Person, false)),
        Ent::Record(_) | Ent::Unknown | Ent::Asked | Ent::Kind(_) | Ent::Canon(_) | Ent::Entry(_) => None,
    }
}

fn root_event_index(m: &Message) -> Option<usize> {
    match m.nodes.first()? {
        Node::Ev { .. } => Some(0),
        Node::Op { args, .. } => {
            args.iter().rev().map(|id| id.0 as usize).find(|&idx| matches!(m.nodes.get(idx), Some(Node::Ev { .. })))
        }
        _ => None,
    }
}

fn message_answers_question(qm: &Message, ans: &Message) -> bool {
    let (Some(q_ev), Some(a_ev)) = (root_event_index(qm), root_event_index(ans)) else {
        return false;
    };
    let (Some(Node::Ev { concept: qc, roles: qroles, .. }), Some(Node::Ev { concept: ac, roles: aroles, .. })) =
        (qm.nodes.get(q_ev), ans.nodes.get(a_ev))
    else {
        return false;
    };
    if qc != ac {
        return false;
    }
    if qm.act == MclAct::AskWh {
        let Some((asked_role, _)) = qroles.iter().find(|(_, id)| matches!(qm.nodes.get(id.0 as usize), Some(Node::En(Ent::Asked)))) else {
            return false;
        };
        let Some((_, aid)) = aroles.iter().find(|(r, _)| r == asked_role) else {
            return false;
        };
        !matches!(ans.nodes.get(aid.0 as usize), Some(Node::En(Ent::Asked | Ent::Unknown)) | None)
    } else {
        qm.act == MclAct::AskIf
    }
}

impl Context {
    pub fn new(conv: u32) -> Context {
        Context {
            conv,
            turn: 0,
            owner: None,
            topic: None,
            referents: Vec::new(),
            pending: Vec::new(),
            qud_messages: Vec::new(),
            topic_message: None,
        }
    }

    /// Borrow current active referents.
    pub fn referents(&self) -> &[Referent] {
        &self.referents
    }

    /// Active concept cues in focus (every `RefKind::Kind(c)` currently in `referents`, ordered by score descending).
    pub fn focus_concepts(&self) -> Vec<MclConcept> {
        let mut items: Vec<(usize, &Referent, MclConcept, i32)> = self
            .referents
            .iter()
            .enumerate()
            .filter(|(_, r)| self.turn.saturating_sub(r.turn) <= FORGET_AFTER)
            .filter_map(|(i, r)| match r.kind {
                RefKind::Kind(c) => Some((i, r, c, self.score_of(r))),
                _ => None,
            })
            .collect();
        items.sort_by(|a, b| {
            b.3.cmp(&a.3)
                .then_with(|| b.1.turn.cmp(&a.1.turn))
                .then_with(|| b.0.cmp(&a.0))
        });
        items.into_iter().map(|(_, _, c, _)| c).collect()
    }

    /// Latest open question (QUD), if any.
    pub fn top_question(&self) -> Option<&Question> {
        self.pending.last()
    }

    fn push_referent(&mut self, r: RefKind, salience: u8) {
        if self.referents.len() >= REFERENTS {
            let worst = (0..self.referents.len())
                .min_by_key(|&i| (self.referents[i].salience, self.referents[i].turn))
                .unwrap_or(0);
            self.referents.remove(worst);
        }
        self.referents.push(Referent { kind: r, turn: self.turn, salience });
    }

    /// Notes something just talked about; a second mention raises it.
    pub fn mention(&mut self, r: RefKind) {
        if let Some(x) = self.referents.iter_mut().find(|x| x.kind == r) {
            x.turn = self.turn;
            x.salience = x.salience.saturating_add(20);
            return;
        }
        self.push_referent(r, START_SALIENCE);
    }

    /// Mention a referent with centering `role_weight` (`10..=40`) and `question_bonus` (`+30` when asked about).
    /// First mention starts at `60 + role_weight + question_bonus` (clamped to `u8`); repeat mention adds `20 + role_weight / 2` (saturating `u8`) and updates `turn = self.turn`.
    pub fn mention_weighted(&mut self, r: RefKind, role_weight: u8, asked_about: bool) {
        if let Some(x) = self.referents.iter_mut().find(|x| x.kind == r) {
            x.turn = self.turn;
            x.salience = x.salience.saturating_add(20u8.saturating_add(role_weight / 2));
            return;
        }
        let q_bonus = if asked_about { 30u8 } else { 0u8 };
        let initial = 60u8.saturating_add(role_weight).saturating_add(q_bonus);
        self.push_referent(r, initial);
    }

    /// Feed an MCL `Message` (either heard or spoken) into Focus and QUD:
    /// - Extracts `Ent::Person(id)`, `Ent::Thing(id)`, `Ent::Place(id)`, and `Ent::Desc { concept, .. }` (ignoring overly generic meta-concepts `"Person"`, `"Thing"`, `"Place"`, `"Time"`, `"Day"`), weighted by their event role (`Agent | Topic => 40`, `Patient | Theme => 30`, `Recipient => 20`, `Place | Goal | Source | Time => 10`).
    /// - If `speaker` is provided and message uses `Ent::Speaker` / `Ent::Addressee`, records `Person` only for third-party entities (does NOT pollute third-person `"he/they"` pronoun resolution with 1st/2nd person conversation partners).
    /// - If `m.act` is `AskWh` or `AskIf` and `Claim::try_from_message(m)` succeeds, pushes `Question { asker, frame: claim, turn: self.turn }` via `self.ask(...)`.
    /// - If `m.act` is `Assert` | `Confirm` | `Deny` and `Claim::try_from_message(m)` succeeds, calls `self.answer(&claim)`.
    pub fn ingest_message(&mut self, m: &Message, speaker: PersonId) {
        let asked_about = matches!(m.act, MclAct::AskWh | MclAct::AskIf);
        let mut weights = vec![0u8; m.nodes.len()];

        for node in &m.nodes {
            match node {
                Node::Ev { roles, .. } => {
                    for &(role, NodeId(idx)) in roles {
                        if let Some(slot) = weights.get_mut(idx as usize) {
                            *slot = (*slot).max(weight_for_role(role));
                        }
                    }
                }
                Node::Op { op, args } if op.has_holder() => {
                    if let Some(&NodeId(idx)) = args.first() {
                        if let Some(slot) = weights.get_mut(idx as usize) {
                            *slot = (*slot).max(role_weight::AGENT_OR_TOPIC);
                        }
                    }
                }
                _ => {}
            }
        }

        // Propagate role weights to possessor `of` nodes (`"the baker's bread"`, `"near the mill"`).
        for _ in 0..m.nodes.len().min(mcl::MAX_DEPTH) {
            let mut changed = false;
            for (i, node) in m.nodes.iter().enumerate() {
                if let Node::En(Ent::Desc { of: Some(NodeId(holder)), .. }) = node {
                    let w = weights[i];
                    if w > 0 {
                        if let Some(slot) = weights.get_mut(*holder as usize) {
                            if *slot < w {
                                *slot = w;
                                changed = true;
                            }
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }

        for (i, node) in m.nodes.iter().enumerate() {
            let Node::En(ent) = node else { continue };
            let w = if weights[i] > 0 { weights[i] } else { role_weight::PATIENT_OR_THEME };
            match ent {
                Ent::Person(id) => {
                    if *id != speaker.0 && m.speaker != Ent::Person(*id) && m.addressee != Ent::Person(*id) {
                        self.mention_weighted(RefKind::Person(PersonId(*id)), w, asked_about);
                    }
                }
                Ent::Thing(id) => {
                    self.mention_weighted(RefKind::Thing(*id), w, asked_about);
                }
                Ent::Place(id) => {
                    self.mention_weighted(RefKind::Place(PlaceId(*id)), w, asked_about);
                }
                Ent::Desc { concept, .. } => {
                    if !is_ignored_meta_concept(*concept) {
                        self.mention_weighted(RefKind::Kind(*concept), w, asked_about);
                    }
                }
                Ent::Speaker | Ent::Addressee | Ent::Record(_) | Ent::Unknown | Ent::Asked | Ent::Name(_) | Ent::Kind(_) | Ent::Canon(_) | Ent::Entry(_) => {}
            }
        }

        if asked_about {
            if let Ok(claim) = Claim::try_from_message(m) {
                self.ask(Question { asker: speaker, frame: claim, turn: self.turn });
            } else {
                let canon = m.canonical();
                if self.qud_messages.len() >= PENDING {
                    self.qud_messages.remove(0);
                }
                self.qud_messages.push((self.turn, canon.clone()));
                self.topic_message = Some((self.turn, canon));
            }
        } else if matches!(m.act, MclAct::Assert | MclAct::Confirm | MclAct::Deny) {
            if let Ok(claim) = Claim::try_from_message(m) {
                self.answer(&claim);
            } else if let Some(at) = self.qud_messages.iter().rposition(|(_, qm)| message_answers_question(qm, m)) {
                self.qud_messages.remove(at);
            }
        }
    }

    fn score_of(&self, r: &Referent) -> i32 {
        let turn_distance = self.turn.saturating_sub(r.turn);
        let specific_id_bonus = match r.kind {
            RefKind::Person(_) | RefKind::Thing(_) | RefKind::Place(_) => 60,
            RefKind::Kind(_) => 0,
        };
        520 + (i32::from(r.salience) * 3) - (35 * (turn_distance as i32)) + specific_id_bonus
    }

    fn ranked_candidates(&self, matches: impl Fn(RefKind) -> bool) -> Vec<(&Referent, i32)> {
        let mut ranked: Vec<(usize, &Referent, i32)> = self
            .referents
            .iter()
            .enumerate()
            .filter(|(_, r)| self.turn.saturating_sub(r.turn) <= FORGET_AFTER && matches(r.kind))
            .map(|(i, r)| (i, r, self.score_of(r)))
            .collect();
        // Highest score first; ties favour more recent turn, then later mention.
        ranked.sort_by(|a, b| {
            b.2.cmp(&a.2)
                .then_with(|| b.1.turn.cmp(&a.1.turn))
                .then_with(|| b.0.cmp(&a.0))
        });
        ranked.into_iter().map(|(_, r, s)| (r, s)).collect()
    }

    fn resolve_ranked(ranked: &[(&Referent, i32)]) -> Resolve {
        let Some(&(top, top_score)) = ranked.first() else {
            return Resolve::None;
        };
        if top_score < ACCEPT_THRESHOLD {
            return Resolve::None;
        }
        if let Some(&(_, second_score)) = ranked.get(1) {
            if top_score - second_score < AMBIGUITY_MARGIN
                && second_score >= ACCEPT_THRESHOLD - AMBIGUITY_MARGIN
            {
                let floor = ACCEPT_THRESHOLD - AMBIGUITY_MARGIN;
                let rivals = ranked
                    .iter()
                    .filter(|&&(_, s)| top_score - s < AMBIGUITY_MARGIN && s >= floor)
                    .map(|&(r, _)| r.kind)
                    .collect();
                return Resolve::Ambiguous(rivals);
            }
        }
        Resolve::One(top.kind)
    }

    /// Integer coreference resolver adapted from lexFlex (`ACCEPT_THRESHOLD = 700`, `AMBIGUITY_MARGIN = 140`):
    /// For each candidate matching `filter` within `FORGET_AFTER` (12) turns:
    ///   `score = 520 + (i32::from(r.salience) * 3) - (35 * turn_distance as i32) + specific_id_bonus`
    ///   (where `specific_id_bonus` is `+60` for `Person`/`Thing`/`Place` over `Kind`).
    /// - If top score < `ACCEPT_THRESHOLD`: `Resolve::None`.
    /// - If second candidate has `top_score - second_score < AMBIGUITY_MARGIN` AND `second_score >= ACCEPT_THRESHOLD - AMBIGUITY_MARGIN`: `Resolve::Ambiguous(rivals)`.
    /// - Else: `Resolve::One(top.kind)`.
    pub fn resolve_scored(&self, filter: RefFilter) -> Resolve {
        let ranked = self.ranked_candidates(|k| matches_filter(k, filter));
        Self::resolve_ranked(&ranked)
    }

    /// Givenness state of `r` in this conversation before speaking the current reply.
    pub fn givenness(&self, r: RefKind) -> Givenness {
        let Some(target) = self
            .referents
            .iter()
            .find(|x| x.kind == r && self.turn.saturating_sub(x.turn) <= FORGET_AFTER)
        else {
            return Givenness::New;
        };
        if self.turn.saturating_sub(target.turn) > 1 {
            return Givenness::Familiar;
        }
        let ranked = match r {
            RefKind::Person(_) => self.ranked_candidates(|k| matches!(k, RefKind::Person(_)) || matches!(k, RefKind::Kind(c) if is_person_concept(c))),
            RefKind::Place(_) => self.ranked_candidates(|k| matches_filter(k, RefFilter::Place)),
            RefKind::Thing(_) => self.ranked_candidates(|k| matches_filter(k, RefFilter::ThingOrKind)),
            RefKind::Kind(c) if is_person_concept(c) => {
                self.ranked_candidates(|k| matches!(k, RefKind::Person(_)) || matches!(k, RefKind::Kind(kc) if is_person_concept(kc)))
            }
            RefKind::Kind(c) if is_place_concept(c) => self.ranked_candidates(|k| matches_filter(k, RefFilter::Place)),
            RefKind::Kind(c) if is_thing_concept(c) => self.ranked_candidates(|k| matches_filter(k, RefFilter::ThingOrKind)),
            RefKind::Kind(_) => return Givenness::Familiar,
        };
        if Self::resolve_ranked(&ranked) == Resolve::One(r) {
            Givenness::InFocus
        } else {
            Givenness::Familiar
        }
    }

    fn qud_base_message(&self, as_followup_question: bool) -> Option<&Message> {
        let open = match (self.top_question(), self.qud_messages.last()) {
            (Some(q), Some((t, m))) => {
                if *t >= q.turn {
                    Some((*t, m))
                } else {
                    Some((q.turn, q.frame.message()))
                }
            }
            (Some(q), None) => Some((q.turn, q.frame.message())),
            (None, Some((t, m))) => Some((*t, m)),
            (None, None) => None,
        };
        let topic = self
            .topic_message
            .as_ref()
            .map(|(t, m)| (*t, m))
            .or_else(|| self.topic.as_ref().map(|c| (self.turn, c.message())));
        if !as_followup_question {
            open.map(|(_, m)| m).or_else(|| topic.map(|(_, m)| m))
        } else {
            match (open, topic) {
                (Some((ot, om)), Some((tt, tm))) => {
                    if tt >= ot {
                        Some(tm)
                    } else {
                        Some(om)
                    }
                }
                (Some((_, om)), None) => Some(om),
                (None, Some((_, tm))) => Some(tm),
                (None, None) => None,
            }
        }
    }

    /// QUD fragment completion ("And the fish?", "Tomorrow."):
    /// Given a bare entity `fragment` (`Ent`), takes `top_question()` (or `self.topic`), finds the role in its root `Node::Ev` that either holds `Ent::Asked` (for answers like `"Tomorrow."`) OR holds an `Ent::Desc` / `Ent::Thing` / `Ent::Person` / `Ent::Place` of the same broad category as `fragment` (for follow-up questions like `"And the fish?"` after `"How much is the bread?"`), and returns a cloned canonical `Message` with that role replaced by `fragment`!
    pub fn complete_fragment(&self, fragment: &Ent, as_followup_question: bool) -> Option<Message> {
        Self::complete_message(self.qud_base_message(as_followup_question)?, fragment, as_followup_question)
    }

    /// Complete a particular question, even if another, still unanswered
    /// turn has already entered the live context.
    pub fn complete_message(base: &Message, fragment: &Ent, as_followup_question: bool) -> Option<Message> {
        if matches!(fragment, Ent::Asked | Ent::Unknown) {
            return None;
        }
        let ev_idx = root_event_index(base)?;
        let Node::Ev { roles, .. } = base.nodes.get(ev_idx)? else {
            return None;
        };

        let target_node_id = if !as_followup_question {
            roles
                .iter()
                .find(|(_, id)| matches!(base.nodes.get(id.0 as usize), Some(Node::En(Ent::Asked))))
                .map(|(_, id)| *id)?
        } else {
            let (frag_cat, _) = ent_category(fragment)?;
            let third_party = roles.iter().find_map(|(_, id)| match base.nodes.get(id.0 as usize)? {
                Node::En(e) => {
                    let (cat, is_third) = ent_category(e)?;
                    (is_third && cat == frag_cat).then_some(*id)
                }
                _ => None,
            });
            third_party.or_else(|| {
                roles.iter().find_map(|(_, id)| match base.nodes.get(id.0 as usize)? {
                    Node::En(e) => {
                        let (cat, _) = ent_category(e)?;
                        (cat == frag_cat).then_some(*id)
                    }
                    _ => None,
                })
            })?
        };

        let bare_fragment = match fragment {
            Ent::Desc { concept, count, qualities, given, .. } => Ent::Desc {
                concept: *concept,
                count: *count,
                qualities: qualities.clone(),
                of: None,
                given: *given,
            },
            other => other.clone(),
        };

        let mut out = base.clone();
        *out.nodes.get_mut(target_node_id.0 as usize)? = Node::En(bare_fragment);
        if !as_followup_question {
            out.act = MclAct::Assert;
            if out.certainty == mcl::Certainty::DontKnow {
                out.certainty = mcl::Certainty::Sure;
            }
        } else if !matches!(out.act, MclAct::AskWh | MclAct::AskIf) {
            out.act = MclAct::AskIf;
        }
        Some(out.canonical())
    }

    /// What a pronoun means: a person (`Some(true)`), anything that is not a
    /// person (`Some(false)`) or either (`None`). The most recent fitting one;
    /// ambiguous when two of equal salience were both named in the last 2 turns.
    pub fn resolve(&self, want_person: Option<bool>) -> Resolve {
        let mut fit: Vec<&Referent> = self
            .referents
            .iter()
            .filter(|r| want_person.is_none_or(|p| r.kind.is_person() == p))
            .collect();
        // Most recent first, then most salient; ties put the later mention first.
        fit.reverse();
        fit.sort_by(|a, b| b.turn.cmp(&a.turn).then(b.salience.cmp(&a.salience)));
        let Some(top) = fit.first() else {
            return Resolve::None;
        };
        let near = |r: &Referent| self.turn.saturating_sub(r.turn) < 2;
        if !near(top) {
            return Resolve::One(top.kind);
        }
        let rivals: Vec<RefKind> =
            fit.iter().filter(|r| near(r) && r.salience == top.salience).map(|r| r.kind).collect();
        if rivals.len() > 1 {
            Resolve::Ambiguous(rivals)
        } else {
            Resolve::One(top.kind)
        }
    }

    /// Puts a question; the topic becomes its frame.
    pub fn ask(&mut self, q: Question) {
        if self.pending.len() >= PENDING {
            self.pending.remove(0);
        }
        let msg = q.frame.message().canonical();
        if self.qud_messages.len() >= PENDING {
            self.qud_messages.remove(0);
        }
        self.qud_messages.push((q.turn, msg.clone()));
        self.topic = Some(q.frame.clone());
        self.topic_message = Some((q.turn, msg));
        self.pending.push(q);
    }

    /// Closes the latest open question that this claim answers.
    pub fn answer(&mut self, f: &Claim) -> Option<Question> {
        if !f.asserts() {
            return None;
        }
        let at = self.pending.iter().rposition(|q| q.frame.answered_by(f))?;
        let removed = self.pending.remove(at);
        let target = removed.frame.message();
        if let Some(m_at) = self.qud_messages.iter().rposition(|(_, m)| m == target) {
            self.qud_messages.remove(m_at);
        }
        Some(removed)
    }

    /// A new turn begins, spoken by `speaker`; what is stale is forgotten.
    pub fn next_turn(&mut self, speaker: PersonId) {
        self.turn += 1;
        self.owner = Some(speaker);
        let now = self.turn;
        self.referents.retain(|r| now - r.turn <= FORGET_AFTER);
        self.pending.retain(|q| now.saturating_sub(q.turn) <= LAPSE_AFTER);
        self.qud_messages.retain(|(turn, _)| now.saturating_sub(*turn) <= LAPSE_AFTER);
    }

    pub fn digest(&self, h: &mut Hash64) {
        h.u32(self.conv).u32(self.turn);
        match self.owner {
            Some(p) => h.u8(1).u32(p.0),
            None => h.u8(0),
        };
        match &self.topic {
            Some(f) => {
                h.u8(1);
                f.hash_into(h);
                h.u8(1)
            }
            None => h.u8(0),
        };
        h.u32(self.referents.len() as u32);
        for r in &self.referents {
            match r.kind {
                RefKind::Person(p) => h.u8(0).u32(p.0),
                RefKind::Thing(t) => h.u8(1).u32(t),
                RefKind::Place(p) => h.u8(2).u32(p.0),
                RefKind::Kind(c) => h.u8(3).u16(c.0),
            };
            h.u32(r.turn).u8(r.salience);
        }
        h.u32(self.pending.len() as u32);
        for q in &self.pending {
            h.u32(q.asker.0).u32(q.turn);
            q.frame.hash_into(h);
        }
    }
}

/// Why a plan or commitment that is not yet done was made.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Reasons {
    pub frames: Vec<Claim>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reconsider {
    Keep,
    /// Some reasons fell, this many remain and still carry the plan.
    KeepOther(usize),
    Drop,
}

/// What a corrected belief does to a plan not yet done. A reason falls when
/// the correction says it is not so (or says what it denied is so). Other,
/// independent reasons keep the plan. A deed already done is not a plan and
/// is never passed here: it is not erased.
pub fn reconsider(r: &Reasons, corrected: &Claim) -> Reconsider {
    let fallen = r.frames.iter().filter(|f| falls(f, corrected)).count();
    let left = r.frames.len() - fallen;
    if fallen == 0 {
        Reconsider::Keep
    } else if left == 0 {
        Reconsider::Drop
    } else {
        Reconsider::KeepOther(left)
    }
}

fn falls(reason: &Claim, corrected: &Claim) -> bool {
    if crate::contradicts_claims(reason, corrected) {
        return true;
    }
    // A correction that denies the reason in other words: same verb, one
    // holds, the other denies, and one covers the other.
    reason.denied_in_other_words_by(corrected)
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::{Who, Facet, Stuff, Site};

    fn object(n: u32) -> RefKind {
        RefKind::Thing(n)
    }

    #[test]
    fn it_resolves_and_two_objects_are_ambiguous() {
        let mut c = Context::new(1);
        c.next_turn(PersonId(1));
        c.mention(RefKind::Person(PersonId(2)));
        c.mention(object(7));
        assert_eq!(c.resolve(Some(false)), Resolve::One(object(7)));
        assert_eq!(c.resolve(Some(true)), Resolve::One(RefKind::Person(PersonId(2))));
        c.mention(object(8));
        assert_eq!(c.resolve(Some(false)), Resolve::Ambiguous(vec![object(8), object(7)]));
        for _ in 0..3 {
            c.next_turn(PersonId(2));
        }
        assert_eq!(c.resolve(Some(false)), Resolve::One(object(8)));
        assert_eq!(Context::new(2).resolve(None), Resolve::None);
    }

    #[test]
    fn a_pending_question_is_answered_by_a_matching_claim() {
        let mut c = Context::new(1);
        let q = Claim::event("Attack").patient(Who::Person(PersonId(3))).asks(Facet::Agent);
        c.ask(Question { asker: PersonId(1), frame: q, turn: 0 });
        let other = Claim::event("Flee").agent(Who::Person(PersonId(9)));
        assert!(c.answer(&other).is_none());
        let wrong_patient = Claim::event("Attack").agent(Who::Person(PersonId(9))).patient(Who::Person(PersonId(4)));
        assert!(c.answer(&wrong_patient).is_none());
        let a = Claim::event("Attack").agent(Who::Person(PersonId(9))).patient(Who::Person(PersonId(3)));
        assert_eq!(c.answer(&a).map(|q| q.asker), Some(PersonId(1)));
        assert!(c.answer(&a).is_none());
    }

    fn blocked() -> Claim {
        Claim::event("Ruin").thing(Stuff::Work).at(Site::At(PlaceId(4)))
    }

    #[test]
    fn a_corrected_belief_drops_only_what_rested_on_it() {
        let wolves = Claim::event("Frighten").agent(Who::SomeBeast).at(Site::Wild(2));
        let correction = blocked().not();
        let only = Reasons { frames: vec![blocked()] };
        assert_eq!(reconsider(&only, &correction), Reconsider::Drop);
        let two = Reasons { frames: vec![blocked(), wolves.clone()] };
        assert_eq!(reconsider(&two, &correction), Reconsider::KeepOther(1));
        assert_eq!(reconsider(&two, &wolves.fact()), Reconsider::Keep);
    }

    #[test]
    fn digest_is_stable() {
        let build = || {
            let mut c = Context::new(3);
            c.next_turn(PersonId(1));
            c.mention(object(1));
            c.ask(Question { asker: PersonId(1), frame: Claim::event("Flee").asks_if(), turn: 1 });
            let mut h = Hash64::new();
            c.digest(&mut h);
            h.finish()
        };
        assert_eq!(build(), build());
    }

    #[test]
    fn a_question_about_a_filled_role_hashes_as_its_message() {
        // Asks who the agent is, and also names the agent: the message cannot hold that
        // (13.1, loss 3), so the claim is not exact, and its bytes are the message's (4L1a).
        let q = Claim::event("Attack")
            .agent(Who::Person(PersonId(9)))
            .patient(Who::Person(PersonId(3)))
            .asks(Facet::Agent);
        assert_eq!(q.gist().agent, Who::Unknown, "the asked role holds no value");
        let mut c = Context::new(3);
        c.next_turn(PersonId(1));
        c.ask(Question { asker: PersonId(1), frame: q.clone(), turn: 1 });
        let mut got = Hash64::new();
        c.digest(&mut got);
        // The digest written from the claim: conv, turn, owner, topic, no referents, pending.
        let mut want = Hash64::new();
        want.u32(3).u32(1);
        want.u8(1).u32(1);
        want.u8(1);
        q.hash_into(&mut want);
        want.u8(1);
        want.u32(0);
        want.u32(1).u32(1).u32(1);
        q.hash_into(&mut want);
        assert_eq!(got.finish(), want.finish());
    }

    fn cn(name: &str) -> MclConcept {
        mcl::legend::concept(name).expect("known legend concept")
    }

    #[test]
    fn scored_resolver_accepts_clear_winner_and_flags_close_rivals_ambiguous() {
        let mut c = Context::new(10);
        assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::None);

        c.next_turn(PersonId(1));
        let mara = RefKind::Person(PersonId(4));
        let tom = RefKind::Person(PersonId(5));

        // Agent mention: salience = 60 + 40 = 100 -> score = 520 + 300 + 60 = 880 >= 700.
        c.mention_weighted(mara, role_weight::AGENT_OR_TOPIC, false);
        assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::One(mara));

        // Patient mention on same turn: salience = 60 + 30 = 90 -> score = 520 + 270 + 60 = 850 (gap 30 < 140).
        c.mention_weighted(tom, role_weight::PATIENT_OR_THEME, false);
        assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::Ambiguous(vec![mara, tom]));

        // Re-mention Mara on next turn as agent: salience = 100 + 40 = 140 -> score = 1000 vs Tom 815 (gap 185 >= 140).
        c.next_turn(PersonId(2));
        c.mention_weighted(mara, role_weight::AGENT_OR_TOPIC, false);
        assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::One(mara));

        // After 9 turns without re-mention: Mara score = 1000 - 9 * 35 = 685 < 700 -> None (though still in referents).
        for _ in 0..9 {
            c.next_turn(PersonId(1));
        }
        assert!(!c.referents().is_empty());
        assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::None);
    }

    #[test]
    fn specific_thing_filter_excludes_generic_kind_while_thing_or_kind_accepts_it() {
        let mut c = Context::new(11);
        let bread = cn("Bread");
        let have_bread = Message::parse(
            "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Bread",
        )
        .unwrap();

        c.next_turn(PersonId(1));
        c.ingest_message(&have_bread, PersonId(1));
        assert_eq!(c.focus_concepts(), vec![bread]);
        // First/second-person conversation partners do not pollute third-person pronoun resolution.
        assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::None);

        // Next turn: "How much is it?" resolves generic bread via ThingOrKind, while SpecificThing rejects generic Kind.
        c.next_turn(PersonId(1));
        assert_eq!(c.resolve_scored(RefFilter::ThingOrKind), Resolve::One(RefKind::Kind(bread)));
        assert_eq!(c.resolve_scored(RefFilter::SpecificThing), Resolve::None);

        // Introducing a specific world object satisfies SpecificThing.
        c.mention_weighted(RefKind::Thing(42), role_weight::PATIENT_OR_THEME, false);
        assert_eq!(c.resolve_scored(RefFilter::SpecificThing), Resolve::One(RefKind::Thing(42)));
    }

    #[test]
    fn qud_completes_followup_fragment_and_short_answer() {
        let mut c = Context::new(12);
        let q_cost = Message::parse(
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost theme:n1 amount:n2 | n1 En D Bread | n2 En asked",
        )
        .unwrap();
        c.next_turn(PersonId(1));
        c.ingest_message(&q_cost, PersonId(1));

        // Follow-up fragment: "And the fish?" -> "How much does fish cost?"
        let fish_frag = Ent::Desc {
            concept: cn("Fish"),
            count: None,
            qualities: Vec::new(),
            of: None,
            given: false,
        };
        let followup = c.complete_fragment(&fish_frag, true).expect("completed follow-up question");
        assert_eq!(followup.validate(), Ok(()));
        assert_eq!(
            followup.spell(),
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost theme:n1 amount:n2 | n1 En D Fish | n2 En asked",
        );

        // Short answer fragment: "When will you come?" -> "Tomorrow."
        let q_when = Message::parse(
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 t:fut | n1 En addressee | n2 En L1 | n3 En asked",
        )
        .unwrap();
        c.next_turn(PersonId(1));
        c.ingest_message(&q_when, PersonId(1));
        let tomorrow_frag = Ent::Desc {
            concept: cn("Tomorrow"),
            count: None,
            qualities: Vec::new(),
            of: None,
            given: false,
        };
        let short_answer = c.complete_fragment(&tomorrow_frag, false).expect("completed short answer");
        assert_eq!(short_answer.validate(), Ok(()));
        assert_eq!(
            short_answer.spell(),
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 t:fut | n1 En addressee | n2 En L1 | n3 En D Tomorrow",
        );

        // Claim-backed QUD lifecycle: AskWh pushes top_question, short answer closes it, topic still licenses follow-up.
        let q_who = Message::parse(
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Attack agent:n1 patient:n2 | n1 En asked | n2 En P3",
        )
        .unwrap();
        c.next_turn(PersonId(1));
        c.ingest_message(&q_who, PersonId(1));
        assert!(c.top_question().is_some());
        let ans_who = c.complete_fragment(&Ent::Person(9), false).expect("completed person answer");
        assert_eq!(
            ans_who.spell(),
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Attack agent:n1 patient:n2 | n1 En P9 | n2 En P3",
        );
        c.next_turn(PersonId(2));
        c.ingest_message(&ans_who, PersonId(2));
        assert!(c.top_question().is_none());
        let after_ans = c.complete_fragment(&Ent::Person(4), true).expect("follow-up via topic");
        assert_eq!(
            after_ans.spell(),
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Attack agent:n1 patient:n2 | n1 En asked | n2 En P4",
        );
    }

    #[test]
    fn givenness_distinguishes_in_focus_familiar_and_new() {
        let mut c = Context::new(13);
        let bread = RefKind::Kind(cn("Bread"));
        let fish = RefKind::Kind(cn("Fish"));
        let loaf = RefKind::Thing(77);

        assert_eq!(c.givenness(bread), Givenness::New);
        assert_eq!(c.givenness(loaf), Givenness::New);

        // Mentioned in current turn with no rivals -> InFocus ("it").
        c.next_turn(PersonId(1));
        c.mention_weighted(bread, role_weight::PATIENT_OR_THEME, true);
        assert_eq!(c.givenness(bread), Givenness::InFocus);

        // Next turn (previous turn, distance 1) and still clear winner -> InFocus ("it").
        c.next_turn(PersonId(2));
        assert_eq!(c.givenness(bread), Givenness::InFocus);

        // Rival mentioned within AMBIGUITY_MARGIN -> demotes both to Familiar ("the bread", "the fish").
        c.mention_weighted(fish, role_weight::PATIENT_OR_THEME, true);
        assert_eq!(c.givenness(bread), Givenness::Familiar);
        assert_eq!(c.givenness(fish), Givenness::Familiar);
        assert_eq!(c.focus_concepts(), vec![cn("Fish"), cn("Bread")]);

        // Clear winner mentioned 2 turns ago (distance > 1) -> Familiar, not InFocus.
        c.mention_weighted(loaf, role_weight::AGENT_OR_TOPIC, true);
        c.mention_weighted(loaf, role_weight::AGENT_OR_TOPIC, false);
        assert_eq!(c.givenness(loaf), Givenness::InFocus);
        c.next_turn(PersonId(1));
        c.next_turn(PersonId(2));
        assert_eq!(c.givenness(loaf), Givenness::Familiar);
    }
}
