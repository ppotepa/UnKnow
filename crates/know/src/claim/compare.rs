//! How claims meet: whether one answers, belies or rivals another, narrow and wide.

use super::*;

impl Claim {
    /// True when this one, seen, shows the claimed kill `said` false.
    pub fn belies(&self, said: &Claim) -> bool {
        self.view.belies(&said.view)
    }

    /// The lie told by `liar` to `listener`, on `day`, at the claim's place when it has one.
    pub fn lie_told(&self, liar: PersonId, listener: PersonId, day: u32) -> Claim {
        let place = self.view.spot().map_or(Site::Unknown, Site::At);
        Claim::from_gist(&Gist::new("Lie").agent(Who::Person(liar)).patient(Who::Person(listener)).at(place).on(Moment::Day(day)))
    }

    /// Two claims are rivals of the game's own kind (not the frame's rule): of one exact victim on
    /// one day, two exact doers or two places of the same deed (not of a deed one can meet from several on one day, as a lie or
    /// a help is, and not two hunters of one beast); a pleasant and an unpleasant
    /// feeling of one person toward another; two different incidents at one place on one day.
    pub fn rivals(&self, o: &Claim) -> bool {
        let (a, b) = (&self.view, &o.view);
        if a.mode != Stance::Fact || b.mode != Stance::Fact {
            return false;
        }
        rival_deeds(a, b) || rival_feelings(a, b) || rival_incidents(a, b)
    }

    /// True when a question `self` is answered by `f`: the asked role is stated by `f` and the
    /// rest of the question is covered (docs/lingua.md 13.1, step 3S1j).
    pub fn answered_by(&self, f: &Claim) -> bool {
        if self.is_wide() || f.is_wide() {
            return wide_answered_by(&self.msg, f);
        }
        let (fv, qv) = (&f.view, &self.view);
        let asked = match qv.mode {
            Stance::Asks(role) => {
                if fv.is_absent(role) {
                    return false;
                }
                Some(role)
            }
            Stance::AsksIf => None,
            _ => return false,
        };
        // The question's other roles must be met; the asked role is open.
        let mut open = *qv;
        open.mode = fv.mode;
        if let Some(role) = asked {
            match role {
                Facet::Agent => open.agent = Who::Unknown,
                Facet::Patient => open.patient = Who::Unknown,
                Facet::Thing => open.thing = Stuff::None,
                Facet::Place => open.place = Site::Unknown,
                Facet::Time => open.time = Moment::Unknown,
            }
        }
        f.covers(&Claim::from_gist(&open))
    }

    /// True when `o` denies this one in other words: one holds, the other denies, and one covers
    /// the other once their modes are made alike.
    pub fn denied_in_other_words_by(&self, o: &Claim) -> bool {
        let (rv, cv) = (&self.view, &o.view);
        let opposed = matches!((rv.mode, cv.mode), (Stance::Fact, Stance::Not) | (Stance::Not, Stance::Fact));
        if !opposed || rv.verb != cv.verb {
            return false;
        }
        if self.is_wide() || o.is_wide() {
            return self.msg.contradicts(&o.msg);
        }
        let same = o.as_if_stated_like(self);
        same.covers(self) || self.covers(&same)
    }

    /// True when every kind one names is the kind of the person the other names in that role.
    pub fn kinds_agree_by(&self, o: &Claim, kind_of: &dyn Fn(PersonId) -> u8) -> bool {
        let (a, b) = (&self.view, &o.view);
        let agree = |x: Who, y: Who| match (x, y) {
            (Who::Person(p), Who::Kind(k)) | (Who::Kind(k), Who::Person(p)) => kind_of(p) == k,
            _ => true,
        };
        agree(a.agent, b.agent) && agree(a.patient, b.patient)
    }
}

pub(super) fn beyond_message(m: &Message) -> bool {
    use lingua::mcl::{Ent, Node, Source};
    m.source == Source::Legend || m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Kind(_) | Ent::Canon(_))))
}

/// The role as a frame; for what is only compared.
pub(super) fn with_role(mut f: Gist, from: &Gist, role: Facet) -> Gist {
    match role {
        Facet::Agent => f.agent = from.agent,
        Facet::Patient => f.patient = from.patient,
        Facet::Thing => f.thing = from.thing,
        Facet::Place => f.place = from.place,
        Facet::Time => f.time = from.time,
    }
    f
}

/// A deed one person can meet from several doers, or several times, on one day: what is said to them (a lie, an insult, a threat,
/// a broken promise) and what is done for them (help, a gift). Two accounts of such a deed are two deeds, never one told two ways.
fn many_a_day(verb: &str) -> bool {
    matches!(verb, "Lie" | "Insult" | "Threaten" | "BreakPromise" | "Aid" | "Give")
}

pub(crate) fn rival_deeds(a: &Gist, b: &Gist) -> bool {
    let victim = a.patient.is_exact() || a.patient == Who::Town;
    let same = a.verb == b.verb && a.is_deed() && b.is_deed() && a.patient == b.patient && victim && !many_a_day(a.verb);
    let day = a.day().is_some() && a.day() == b.day();
    // a beast falls to a party: two hunters named for one kill are no two accounts of it
    let doers = !a.is_hunt() && matches!((a.agent, b.agent), (Who::Person(x), Who::Person(y)) if x != y);
    let places = matches!((a.place, b.place), (Site::At(x), Site::At(y)) if x != y);
    same && day && (doers || places)
}

/// Two feelings of one person toward another are rivals only when one is
/// pleasant (liking, trust) and the other is not (contempt, fear). Two
/// pleasant feelings, or two unpleasant ones, can both be so.
pub(crate) fn rival_feelings(a: &Gist, b: &Gist) -> bool {
    a.is_feeling() && b.is_feeling() && a.agent == b.agent && a.patient == b.patient && a.agent.is_exact() && a.patient.is_exact() && pleasant(a.feeling()) != pleasant(b.feeling())
}

pub(super) fn pleasant(f: Option<world::Feeling>) -> bool {
    matches!(f, Some(world::Feeling::Liking | world::Feeling::Trust))
}

/// An incident names no person: a fright, a quarrel, a theft or a ruin by a beast.
pub(super) fn incident_like(f: &Gist) -> bool {
    matches!(f.verb, "Frighten" | "Quarrel" | "Steal" | "Ruin") && f.doer().is_none() && f.done_to().is_none()
}

pub(crate) fn rival_incidents(a: &Gist, b: &Gist) -> bool {
    let here = matches!(a.place, Site::At(_)) && a.place == b.place && a.day().is_some() && a.day() == b.day();
    incident_like(a) && incident_like(b) && here && (a.verb != b.verb || a.agent != b.agent)
}

pub(super) fn wide_root_ev(m: &Message) -> Option<(lingua::mcl::Concept, &[(lingua::mcl::Role, lingua::mcl::NodeId)])> {
    use lingua::mcl::Node;
    let idx = match m.nodes.first()? {
        Node::Ev { .. } => 0,
        Node::Op { args, .. } => {
            args.iter().rev().map(|id| id.0 as usize).find(|&i| matches!(m.nodes.get(i), Some(Node::Ev { .. })))?
        }
        _ => return None,
    };
    match m.nodes.get(idx)? {
        Node::Ev { concept, roles, .. } => Some((*concept, roles.as_slice())),
        _ => None,
    }
}

pub(super) fn wide_answered_by(qm: &Message, f: &Claim) -> bool {
    use lingua::mcl::{Act as MclAct, Ent, Node};
    if !f.asserts() {
        return false;
    }
    let ans = &f.msg;
    let (Some((qc, qroles)), Some((ac, aroles))) = (wide_root_ev(qm), wide_root_ev(ans)) else {
        return false;
    };
    if qc != ac {
        return false;
    }
    if qm.act == MclAct::AskWh {
        let Some((asked_role, _)) = qroles
            .iter()
            .find(|(_, id)| matches!(qm.nodes.get(id.0 as usize), Some(Node::En(Ent::Asked))))
        else {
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
