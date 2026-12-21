//! Orders through MCL (packet 6S6): what the leader orders or hires travels as an MCL Order
//! message (built natively with `Say`, no adapter), and the receiver decides among five outcomes
//! from its willingness, trust in the leader, ability and load. Three of the answers are made by
//! `acts::reply` (accept, refuse, impossible); the other two, a counter on the wage (Offer) and a
//! later day (Promise), are built here as messages of their own, and the outcome is read back from
//! the act of the answer. All integers, no draws. Used by `chain::Chain::day`, so nothing runs
//! unless a `Chain` is made (`--leader`).

use crate::acts::{self, Row, Stance};
use crate::chain::Reply;
use lingua::english::say::{Np, Say};
use lingua::acts::Act as EAct;
use lingua::concepts::Concept;
use lingua::english::{Register, Time};
use lingua::mcl::{Act, Message, Modality, Node};
use overmind::leader::Deed;
use world::things::Kind;
use world::Person;

/// Why a receiver cannot do what was ordered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reason {
    /// Gone from the town, or the leader themself.
    Absent,
    /// Too old for the deed (carrying, watching, searching).
    TooOld,
    /// Has no eye for searching or no nerve to stand watch.
    NoNerve,
}

impl Reason {
    pub fn word(self) -> &'static str {
        match self {
            Reason::Absent => "absent",
            Reason::TooOld => "too old",
            Reason::NoNerve => "no nerve",
        }
    }
}

/// What the receiver stands on when an order reaches them.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    /// 0 to 100: willingness for this order (duty, wage pull, lean against being told).
    pub willing: i32,
    /// 0 to 100: how far the receiver trusts the leader.
    pub trust: i32,
    /// `None` when able, else why not.
    pub cannot: Option<Reason>,
    /// Tasks the receiver already holds, and whether they are hungry.
    pub load: u32,
    pub hungry: bool,
    pub paid: bool,
    pub ambition: u8,
    /// Leans hard against being told what to do (independence 70 or more).
    pub independent: bool,
    /// Waits rather than acts at once (patience 70 or more): puts an order off a couple of days.
    pub patient: bool,
}

/// The order as an MCL message: "Bring me bread." (an Order act, the receiver is the addressee).
pub fn order_message(deed: Deed, kind: Option<Kind>) -> Message {
    let thing = match kind {
        Some(Kind::Wood) => Concept::Wood,
        Some(Kind::Grain | Kind::Flour | Kind::Loaf | Kind::Stew) => Concept::Bread,
        Some(_) => Concept::Tool,
        None => Concept::Work,
    };
    let verb = match deed {
        Deed::Bring => Concept::Bring,
        Deed::Make => Concept::Make,
        Deed::Repair => Concept::Build,
        Deed::Find => Concept::Find,
        Deed::Guard => Concept::Look,
    };
    let mut m = Say::new(EAct::Assert, verb).agent(Np::Addressee).patient(Np::Speaker).thing(Np::Bare(thing)).message();
    m.act = Row::Order.act();
    m
}

/// What can a person do: nobody is asked to carry or watch past seventy.
pub fn ability(p: &Person, deed: Deed) -> Option<Reason> {
    match deed {
        Deed::Bring | Deed::Make | Deed::Repair if p.age > 70 => Some(Reason::TooOld),
        Deed::Guard if p.age > 60 => Some(Reason::TooOld),
        Deed::Guard if p.character.risk < 20 => Some(Reason::NoNerve),
        Deed::Find if p.age > 70 => Some(Reason::TooOld),
        Deed::Find if p.character.curiosity < 20 => Some(Reason::NoNerve),
        _ => None,
    }
}

/// The receiver's stand from the world: character, age, load.
pub fn stand(p: &Person, deed: Deed, paid: bool, ordered: bool, load: u32, hungry: bool) -> Stand {
    let c = &p.character;
    // Trust in the leader falls with suspicion.
    let trust = (100 - i32::from(c.suspicion)).clamp(0, 100);
    let mut willing = crate::chain::willing(c, paid, ordered);
    willing -= (i32::from(c.suspicion) - 50) / 4;
    Stand { willing: willing.clamp(0, 100), trust, cannot: ability(p, deed), load, hungry, paid, ambition: c.ambition, independent: c.independence >= 70, patient: c.patience >= 70 }
}

fn plain(act: Act, s: Say) -> Message {
    let mut m = s.message();
    m.act = act;
    m
}

/// What the receiver answers, as a message, and the outcome read back from it.
pub fn answer(order: &Message, st: &Stand, ordered: bool, deed: Deed, wage: u32) -> (Message, Reply) {
    let c = |w: i32| w.clamp(0, 100) as u8;
    // The receiver goes by willingness alone (the leader's office gives no standing over them);
    // under 45, or leaning too hard against being told, it is a refusal.
    let willing = if st.willing >= 45 && st.trust >= 25 && !(ordered && st.independent) { c(st.willing) } else { c(st.willing.min(39)) };
    let authority = false;
    let stance = Stance { willing, trust: c(st.trust), authority, able: st.cannot.is_none(), holds: acts::Holds::Unknown, name: None };
    let line = acts::reply(order, &stance, Register::Plain).expect("an order has a reply");
    let mut msg = line.message;
    // Willing and able: the receiver may still be busy (a later day) or ask more (a counter).
    if msg.act == Act::Accept {
        if st.hungry || st.load >= 1 || st.patient {
            msg = plain(Act::Promise, Say::new(EAct::Assert, verb_of(deed)).agent(Np::Speaker).time(Time::Tomorrow));
        } else if st.paid && st.ambition >= 55 && st.willing >= 35 && wage > 0 && deed != Deed::Guard {
            msg = plain(Act::Offer, Say::new(EAct::Assert, Concept::Cost).thing(Np::Bare(Concept::Work)).coins(wage + wage.div_ceil(2)));
        }
    }
    let reply = read(&msg);
    (msg, reply)
}

fn verb_of(deed: Deed) -> Concept {
    match deed {
        Deed::Bring => Concept::Bring,
        Deed::Make => Concept::Make,
        Deed::Repair => Concept::Build,
        Deed::Find => Concept::Find,
        Deed::Guard => Concept::Look,
    }
}

/// The outcome an answer message is: Accept, Refuse, Offer (a counter), Promise (a later day),
/// a Deny of "can" (it cannot be done).
pub fn read(m: &Message) -> Reply {
    match m.act {
        Act::Accept => Reply::Accept,
        Act::Offer => Reply::Bargain,
        Act::Promise => Reply::Postpone,
        Act::Deny => {
            let cannot = matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative && attrs.modality == Modality::Can);
            if cannot { Reply::Impossible } else { Reply::Refuse }
        }
        _ => Reply::Refuse,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stand_of(willing: i32) -> Stand {
        Stand { willing, trust: 60, cannot: None, load: 0, hungry: false, paid: true, ambition: 50, independent: false, patient: false }
    }

    #[test]
    fn the_five_answers_are_messages_read_back_as_the_five_outcomes() {
        let order = order_message(Deed::Bring, Some(Kind::Wood));
        assert_eq!(order.validate(), Ok(()));
        assert_eq!(order.act, Act::Order);
        let go = |st: Stand| answer(&order, &st, true, Deed::Bring, 4);
        assert_eq!(go(stand_of(70)).1, Reply::Accept);
        assert_eq!(go(stand_of(20)).1, Reply::Refuse);
        assert_eq!(go(Stand { cannot: Some(Reason::TooOld), ..stand_of(70) }).1, Reply::Impossible);
        assert_eq!(go(Stand { load: 1, ..stand_of(70) }).1, Reply::Postpone);
        assert_eq!(go(Stand { patient: true, ..stand_of(70) }).1, Reply::Postpone);
        assert_eq!(go(Stand { hungry: true, ..stand_of(70) }).1, Reply::Postpone);
        assert_eq!(go(Stand { ambition: 80, ..stand_of(70) }).1, Reply::Bargain);
        for st in [stand_of(70), stand_of(20), Stand { cannot: Some(Reason::TooOld), ..stand_of(70) }, Stand { load: 1, ..stand_of(70) }, Stand { ambition: 80, ..stand_of(70) }] {
            let (m, r) = go(st);
            assert_eq!(m.validate(), Ok(()), "{r:?}");
            assert_eq!(read(&m), r);
        }
    }
}
