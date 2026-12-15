//! What contradicts what: the frame's own rule, the game's three rival rules beside it, and
//! what concerns a person (FOUNDATION 7.1).

use super::*;

/// Two frames that cannot both be so: what `Frame::contradicts` finds, and the
/// game's own rules beside it. Of one exact victim on one day, two exact doers
/// or two exact places of the same deed; two feelings of one person toward
/// another, one pleasant and one not; two different incidents at one place on
/// one day.
pub fn contradicts(a: &Frame, b: &Frame) -> bool {
    if a.contradicts(b) {
        return true;
    }
    if a.mode != Mode::Fact || b.mode != Mode::Fact {
        return false;
    }
    rival_deeds(a, b) || rival_feelings(a, b) || rival_incidents(a, b)
}

fn rival_deeds(a: &Frame, b: &Frame) -> bool {
    let victim = a.patient.is_exact() || a.patient == Ref::Town;
    let same = a.verb == b.verb && a.is_deed() && b.is_deed() && a.patient == b.patient && victim;
    let day = a.day().is_some() && a.day() == b.day();
    let doers = matches!((a.agent, b.agent), (Ref::Person(x), Ref::Person(y)) if x != y);
    let places = matches!((a.place, b.place), (Where::At(x), Where::At(y)) if x != y);
    same && day && (doers || places)
}

/// Two feelings of one person toward another are rivals only when one is
/// pleasant (liking, trust) and the other is not (contempt, fear). Two
/// pleasant feelings, or two unpleasant ones, can both be so.
fn rival_feelings(a: &Frame, b: &Frame) -> bool {
    a.is_feeling() && b.is_feeling() && a.agent == b.agent && a.patient == b.patient && a.agent.is_exact() && a.patient.is_exact() && pleasant(a.feeling()) != pleasant(b.feeling())
}

fn pleasant(f: Option<world::Feeling>) -> bool {
    matches!(f, Some(world::Feeling::Liking | world::Feeling::Trust))
}

/// An incident names no person: a fright, a quarrel, a theft or a ruin by a beast.
fn incident_like(f: &Frame) -> bool {
    matches!(f.verb, Verb::Fright | Verb::Quarrel | Verb::Steal | Verb::Ruin) && f.doer().is_none() && f.done_to().is_none()
}

fn rival_incidents(a: &Frame, b: &Frame) -> bool {
    let here = matches!(a.place, Where::At(_)) && a.place == b.place && a.day().is_some() && a.day() == b.day();
    incident_like(a) && incident_like(b) && here && (a.verb != b.verb || a.agent != b.agent)
}


impl Minds {
    /// True when a frame names the person or one of their own as doer or done to.
    pub fn concerns(&self, who: PersonId, f: &Frame) -> bool {
        f.involves(who) || self.kin_of(who).iter().any(|&k| f.involves(k))
    }
}
