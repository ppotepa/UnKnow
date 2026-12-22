//! Per-conversation working context: what "it" and "he" mean, the open
//! question, and when a plan should be reconsidered (decision 35, 56).
use crate::claim::Claim;
use kernel::{Hash64, PersonId, PlaceId};
use lingua::mcl::legend::Class as MclClass;
use lingua::mcl::{self, Act as MclAct, Concept as MclConcept, Ent, Message, Node, NodeId, Role as MclRole};
mod amend;
pub use amend::{amend, Amend};
mod reasons;
pub use reasons::{Reasons, Reconsider, reconsider};
mod ranking;
use ranking::{weight_for_role, ent_category, matches_filter};

const REFERENTS: usize = 8;
const PENDING: usize = 4;
/// A referent not mentioned for this many turns is forgotten.
const FORGET_AFTER: u32 = 12;
/// A question unanswered for this many turns lapses.
const LAPSE_AFTER: u32 = 8;
const START_SALIENCE: u8 = 100;

/// Minimum integer score for coreference resolution (adapted from lexFlex; lingua.md 16.3-16.4).
pub const ACCEPT_THRESHOLD: i32 = 700;
/// Minimum score lead over the second candidate to resolve unambiguously.
pub const AMBIGUITY_MARGIN: i32 = 140;

/// Centering role weights (lingua.md 16.4).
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

/// Givenness hierarchy form licensed by the focus state (Gundel et al. 1993; lingua.md 16.4).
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
    deeds_asked: Vec<MclConcept>,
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
            deeds_asked: Vec::new(),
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

    /// Whether a question about a deed of this concept was put in this talk, answered or not.
    pub fn deed_asked(&self, deed: MclConcept) -> bool {
        self.deeds_asked.contains(&deed)
    }

    /// Notes that a question about a deed of this concept was put. Derived state of the talk: in no hash, never saved.
    pub fn note_deed_asked(&mut self, deed: MclConcept) {
        if !self.deeds_asked.contains(&deed) {
            if self.deeds_asked.len() >= 16 {
                self.deeds_asked.remove(0);
            }
            self.deeds_asked.push(deed);
        }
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
            // The roles that hold a different entity of the fragment's category: third parties first, then any. The
            // fragment replaces one only when exactly one entity is a candidate; two equal candidates ("Tom" and "Ann"
            // for "And Ben?") are never settled by the order of the roles, the question is asked instead.
            let candidates = |third_only: bool| {
                let mut found: Vec<(NodeId, &Ent)> = Vec::new();
                for (_, id) in roles {
                    let Some(Node::En(e)) = base.nodes.get(id.0 as usize) else { continue };
                    let Some((cat, is_third)) = ent_category(e) else { continue };
                    if cat == frag_cat && (is_third || !third_only) && !found.iter().any(|(_, f)| *f == e) {
                        found.push((*id, e));
                    }
                }
                found
            };
            let mut same = candidates(true);
            if same.is_empty() {
                same = candidates(false);
            }
            match same.as_slice() {
                [(id, _)] => *id,
                _ => return None,
            }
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

#[cfg(test)]
mod tests;
#[cfg(test)]
mod followup_tests;
