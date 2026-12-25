//! What a resident says to a line of the speaker's own doing: a wrong they own up to, a plan of theirs, and the parts
//! told later of a wrong told before.
use lingua::acts::Act;
use lingua::marks::Quality;
use lingua::mcl::gist::Gist;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, NodeId, Role, Tense};
use lingua::say::{Np, Say};
use lingua::concepts::Concept;
use lingua::response::Response;
use lingua::speech_plan::SpeechPlan;
use world::About;

use super::heeds::{asks, guards, put, sells, taken_up};
use super::{Reaction, Told};
use crate::answers::news;
use crate::answers::people::LIKED_AT;
use crate::answers::Said as _;
use crate::basis::Basis;

/// One event of the line with its roles at hand.
struct Deed<'a> {
    m: &'a Message,
    name: &'static str,
    roles: &'a [(Role, NodeId)],
}

impl Deed<'_> {
    fn node(&self, r: Role) -> Option<&Node> {
        self.roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| self.m.nodes.get(usize::from(id.0)))
    }

    fn at(&self, r: Role) -> Option<&Ent> {
        match self.node(r)? {
            Node::En(e) => Some(e),
            _ => None,
        }
    }

    fn kind(&self, r: Role) -> Option<lingua::mcl::Concept> {
        match self.at(r)? {
            Ent::Desc { concept, .. } | Ent::Kind(concept) => Some(*concept),
            _ => None,
        }
    }

    /// Whether what the event is done to is of the legend's class of animals.
    fn on_a_beast(&self) -> bool {
        [Role::Theme, Role::Patient].into_iter().filter_map(|r| self.kind(r))
            .any(|c| legend::get(c).is_some_and(|e| e.class == legend::Class::Animal))
    }
}

pub(super) fn react(t: &Told, m: &Message) -> Option<Reaction> {
    // a line that filled an open part of the wrong told is answered as that, whatever its shape
    if t.tr.filled {
        return goes_on(t, m);
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative || !matches!(m.act, MAct::Assert | MAct::Offer | MAct::Promise) {
        return None;
    }
    let d = Deed { m, name: legend::name_of(*concept), roles };
    let i = d.at(Role::Agent) == Some(&Ent::Speaker);
    if matches!(attrs.tense, Some((Tense::Past, _))) {
        let mut deed = Gist::new(d.name);
        deed.patient = world::Who::Someone;
        return (i && deed.wrong() && !d.on_a_beast()).then(|| own_wrong(t, &d)).flatten();
    }
    let ahead = matches!(attrs.tense, Some((Tense::Future, _))) || attrs.modality != Modality::None;
    if !i || !ahead {
        return None;
    }
    plan(t, &d)
}

fn said(plans: Vec<SpeechPlan>, basis: Basis) -> Reaction {
    Reaction { plans, basis, words: None }
}

/// "I stole some bread.": it is called bad; the one wronged wants to be paid, another who does not care for the speaker
/// may tell the warden.
fn own_wrong(t: &Told, d: &Deed) -> Option<Reaction> {
    let theirs = d.roles.iter().any(|(r, _)| *r != Role::Agent && d.at(*r) == Some(&Ent::Addressee))
        || d.kind(Role::Theme).is_some_and(|c| sells(t, c));
    let mut plans = vec![Say::new(Act::Assert, Concept::Be).agent(Np::Dummy).quality(Quality::Bad).register(t.reg).said()];
    let people = &t.g.sim.world().people;
    let warden = |p: &&world::Person| p.id != t.asker && p.id != t.me && guards(&p.trade);
    if theirs {
        plans.extend(put(t, "Assert", "n0 Ev Pay agent:n1 recipient:n2 t:now m:should | n1 En addressee | n2 En speaker", None));
    } else if t.g.soc.minds.relation(t.me, t.asker).liking < LIKED_AT && !people.get(t.me.index()).is_some_and(|p| guards(&p.trade)) {
        if let Some(p) = people.iter().find(warden) {
            plans.extend(put(t, "Assert", "n0 Ev Talk agent:n1 recipient:n2 t:fut m:may | n1 En speaker | n2 En name:0", Some(&p.name)));
        }
    }
    Some(said(plans, Basis::SelfModel))
}

/// A later line filled an open part of the wrong the speaker told today (`hear/fill.rs`). A witness named will be
/// asked; else the next part still open is asked for, and with all told it is taken up.
fn goes_on(t: &Told, m: &Message) -> Option<Reaction> {
    let witness = match m.nodes.first() {
        Some(Node::Ev { concept, roles, .. }) if legend::name_of(*concept) == "See" => {
            match (Deed { m, name: "See", roles }).at(Role::Agent) {
                Some(Ent::Name(k)) => m.names.get(usize::from(*k)),
                _ => None,
            }
        }
        _ => None,
    };
    let held = t.g.soc.minds.held_of(t.me).iter().rev().find(|h| h.teller == Some(t.asker) && h.acquired.day() == t.now.day()
        && h.claim.wrong() && h.claim.doer() != Some(t.asker))?;
    let next = match witness {
        Some(name) => put(t, "Promise", "n0 Ev Talk agent:n1 recipient:n2 t:fut | n1 En speaker | n2 En name:0", Some(name)),
        None if held.claim.doer().is_none() => asks(t, "n0 Ev Do agent:n1 theme:n2 t:past | n1 En asked | n2 En unknown"),
        None if held.claim.spot().is_none() => asks(t, "n0 Ev Happen place:n1 t:past | n1 En asked"),
        None if held.claim.day().is_none() => asks(t, "n0 Ev Happen time:n1 t:past | n1 En asked"),
        None => taken_up(t),
    };
    Some(said(vec![next?], Basis::Told(t.asker)))
}

/// "I could try to kill it.", "I will go to the mill.": a hunt or a fight is warned of, with what is posted of the beast;
/// a way to be gone is agreed to; any other plan of the speaker's own gets a wish of luck from one who likes them.
fn plan(t: &Told, d: &Deed) -> Option<Reaction> {
    let inner = match (d.name, d.node(Role::Topic)) {
        ("Try", Some(Node::Ev { concept, roles, .. })) => Deed { m: d.m, name: legend::name_of(*concept), roles },
        _ => Deed { m: d.m, name: d.name, roles: d.roles },
    };
    match inner.name {
        // a person aimed at is a threat, which the slights take; a promise of the hunt is the offer to do it
        "Kill" | "Hunt" | "Fight" if d.m.act != MAct::Promise
            && (inner.on_a_beast() || [Role::Theme, Role::Patient].into_iter().any(|r| inner.at(r) == Some(&Ent::Unknown))) => {
            let ask = news::Ask { me: t.me, asker: t.asker, now: t.now, reg: t.reg, g: t.g, mentioned: &[] };
            let mut plans = vec![Say::new(Act::Assert, Concept::Be).agent(Np::Dummy).quality(Quality::Dangerous).register(t.reg).said()];
            plans.extend(news::posted_boar(&ask));
            Some(said(plans, Basis::World("requests")))
        }
        "Go" if matches!(inner.at(Role::Goal), Some(Ent::Desc { .. } | Ent::Place(_))) => {
            let words = Response::Agreed;
            Some(Reaction { plans: vec![words.plan(t.reg)], basis: Basis::Formula, words: Some(words) })
        }
        _ if wishable(d, &inner) && t.g.soc.minds.relation(t.me, t.asker).liking >= LIKED_AT => {
            let words = Response::GoodLuck;
            Some(Reaction { plans: vec![words.plan(t.reg)], basis: Basis::Formula, words: Some(words) })
        }
        _ => None,
    }
}

/// Whether a plan is one to wish luck on: meant or to come, the speaker's own affair and not the listener's, no harm,
/// no deal and no mere staying or coming back.
fn wishable(d: &Deed, inner: &Deed) -> bool {
    let meant = d.name == "Try" || matches!(d.m.nodes.first(), Some(Node::Ev { attrs, .. })
        if matches!(attrs.tense, Some((Tense::Future, _))) || attrs.modality == Modality::Intend);
    let mut harm = Gist::new(inner.name);
    harm.patient = world::Who::Someone;
    meant && !harm.wrong()
        && !inner.roles.iter().any(|(r, _)| inner.at(*r) == Some(&Ent::Addressee))
        && !matches!(inner.name, "Kill" | "Hunt" | "Fight" | "Buy" | "Sell" | "Pay" | "Lend" | "Give" | "Take" | "Owe" | "Be" | "Come" | "Stay" | "Wait")
}
