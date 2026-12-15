//! Per-conversation working context: what "it" and "he" mean, the open
//! question, and when a plan should be reconsidered (decision 35).
use crate::claim::Claim;
use kernel::{Hash64, PersonId, PlaceId};
use world::{Mode, Role};

const REFERENTS: usize = 8;
const PENDING: usize = 4;
/// A referent not mentioned for this many turns is forgotten.
const FORGET_AFTER: u32 = 12;
/// A question unanswered for this many turns lapses.
const LAPSE_AFTER: u32 = 8;
const START_SALIENCE: u8 = 100;

/// What can be talked about.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum RefKind {
    Person(PersonId),
    Thing(u32),
    Place(PlaceId),
}

impl RefKind {
    fn is_person(self) -> bool {
        matches!(self, RefKind::Person(_))
    }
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
}

impl Context {
    pub fn new(conv: u32) -> Context {
        Context { conv, turn: 0, owner: None, topic: None, referents: Vec::new(), pending: Vec::new() }
    }

    /// Notes something just talked about; a second mention raises it.
    pub fn mention(&mut self, r: RefKind) {
        if let Some(x) = self.referents.iter_mut().find(|x| x.kind == r) {
            x.turn = self.turn;
            x.salience = x.salience.saturating_add(20);
            return;
        }
        if self.referents.len() >= REFERENTS {
            let worst = (0..self.referents.len())
                .min_by_key(|&i| (self.referents[i].salience, self.referents[i].turn))
                .unwrap_or(0);
            self.referents.remove(worst);
        }
        self.referents.push(Referent { kind: r, turn: self.turn, salience: START_SALIENCE });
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
        self.topic = Some(q.frame.clone());
        self.pending.push(q);
    }

    /// Closes the latest open question that this claim answers.
    pub fn answer(&mut self, f: &Claim) -> Option<Question> {
        if !f.view().asserts() {
            return None;
        }
        let at = self.pending.iter().rposition(|q| answers(f, &q.frame))?;
        Some(self.pending.remove(at))
    }

    /// A new turn begins, spoken by `speaker`; what is stale is forgotten.
    pub fn next_turn(&mut self, speaker: PersonId) {
        self.turn += 1;
        self.owner = Some(speaker);
        let now = self.turn;
        self.referents.retain(|r| now - r.turn <= FORGET_AFTER);
        self.pending.retain(|q| now.saturating_sub(q.turn) <= LAPSE_AFTER);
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

/// True when `f` says what the question `q` asks for. The roles are read off the views; the
/// covering is the claims' (docs/lingua.md 13.1, step 3S1j).
fn answers(f: &Claim, q: &Claim) -> bool {
    let (fv, qv) = (f.view(), q.view());
    let asked = match qv.mode {
        Mode::Asks(role) => {
            if fv.is_absent(role) {
                return false;
            }
            Some(role)
        }
        Mode::AsksIf => None,
        _ => return false,
    };
    // The question's other roles must be met; the asked role is open.
    let mut open = *qv;
    open.mode = fv.mode;
    if let Some(role) = asked {
        match role {
            Role::Agent => open.agent = world::Ref::Unknown,
            Role::Patient => open.patient = world::Ref::Unknown,
            Role::Thing => open.thing = world::Thing::None,
            Role::Place => open.place = world::Where::Unknown,
            Role::Time => open.time = world::When::Unknown,
        }
    }
    f.covers(&Claim::from_frame(&open))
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
    let (rv, cv) = (reason.view(), corrected.view());
    let opposed = matches!((rv.mode, cv.mode), (Mode::Fact, Mode::Not) | (Mode::Not, Mode::Fact));
    if !opposed || rv.verb != cv.verb {
        return false;
    }
    let mut same = *cv;
    same.mode = rv.mode;
    let same = Claim::from_frame(&same);
    same.covers(reason) || reason.covers(&same)
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::{Frame, Ref, Thing, Verb, Where};

    fn object(n: u32) -> RefKind {
        RefKind::Thing(n)
    }

    fn claim(f: Frame) -> Claim {
        Claim::from_frame(&f)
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
    fn a_pending_question_is_answered_by_a_matching_frame() {
        let mut c = Context::new(1);
        let q = Frame::new(Verb::Attack).patient(Ref::Person(PersonId(3))).mode(Mode::Asks(Role::Agent));
        c.ask(Question { asker: PersonId(1), frame: claim(q), turn: 0 });
        let other = Frame::new(Verb::Flee).agent(Ref::Person(PersonId(9)));
        assert!(c.answer(&claim(other)).is_none());
        let wrong_patient = Frame::new(Verb::Attack).agent(Ref::Person(PersonId(9))).patient(Ref::Person(PersonId(4)));
        assert!(c.answer(&claim(wrong_patient)).is_none());
        let a = Frame::new(Verb::Attack).agent(Ref::Person(PersonId(9))).patient(Ref::Person(PersonId(3)));
        assert_eq!(c.answer(&claim(a)).map(|q| q.asker), Some(PersonId(1)));
        assert!(c.answer(&claim(a)).is_none());
    }

    fn blocked() -> Frame {
        Frame::new(Verb::Ruin).thing(Thing::Work).at(Where::At(PlaceId(4)))
    }

    #[test]
    fn a_corrected_belief_drops_only_what_rested_on_it() {
        let wolves = Frame::new(Verb::Fright).agent(Ref::SomeBeast).at(Where::Wild(2));
        let correction = blocked().mode(Mode::Not);
        let only = Reasons { frames: vec![claim(blocked())] };
        assert_eq!(reconsider(&only, &claim(correction)), Reconsider::Drop);
        let two = Reasons { frames: vec![claim(blocked()), claim(wolves)] };
        assert_eq!(reconsider(&two, &claim(correction)), Reconsider::KeepOther(1));
        assert_eq!(reconsider(&two, &claim(wolves.mode(Mode::Fact))), Reconsider::Keep);
    }

    #[test]
    fn digest_is_stable() {
        let build = || {
            let mut c = Context::new(3);
            c.next_turn(PersonId(1));
            c.mention(object(1));
            c.ask(Question { asker: PersonId(1), frame: claim(Frame::new(Verb::Flee).mode(Mode::AsksIf)), turn: 1 });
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
        let q = Frame::new(Verb::Attack)
            .agent(Ref::Person(PersonId(9)))
            .patient(Ref::Person(PersonId(3)))
            .mode(Mode::Asks(Role::Agent));
        assert!(!claim(q).exact());
        let mut c = Context::new(3);
        c.next_turn(PersonId(1));
        c.ask(Question { asker: PersonId(1), frame: claim(q), turn: 1 });
        let mut got = Hash64::new();
        c.digest(&mut got);
        // The digest written from the claim: conv, turn, owner, topic, no referents, pending.
        let mut want = Hash64::new();
        want.u32(3).u32(1);
        want.u8(1).u32(1);
        want.u8(1);
        claim(q).hash_into(&mut want);
        want.u8(1);
        want.u32(0);
        want.u32(1).u32(1).u32(1);
        claim(q).hash_into(&mut want);
        assert_eq!(got.finish(), want.finish());
    }
}
