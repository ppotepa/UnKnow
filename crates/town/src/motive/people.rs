//! Passing on without an errand: a resident who stands by another it is on terms with tells it a deed or a
//! state of a third person that the other is not known to hold, or else asks after someone close to it.

use super::*;
use super::candidates::{append, Gather};
use lingua::mcl::{legend, Act as MAct, Attrs, Certainty, Ent, Message, Node, NodeId, Role, Source};

/// Two are on terms while the liking is above this.
pub(super) const ON_TERMS: i8 = -20;

impl Life {
    pub(super) fn src_people(&mut self, g: &Gather, cx: &mut Ctx, out: &mut Vec<Candidate>) {
        let (who, now) = (g.who, cx.sim.now());
        // News in hand goes first, and an hour's tellings are bounded.
        if self.speech_mode() != crate::organic::SpeechMode::Organic {
            return;
        }
        // The cheap things first: nothing is looked up or worded while the sort is cooling.
        let (tells, asks) = (!self.telling_cools(who, now), !self.cooling(who, 0x35, 2 * GameTime::HOUR, now));
        if (!tells && !asks) || self.news_due(who, &g.near, cx).is_some() || !self.chat.tellings.may_tell(who, now) {
            return;
        }
        let listeners: Vec<PersonId> = g.near.iter().map(|&(_, o)| o).filter(|o| o.index() < self.folk && cx.soc.minds.relation(who, *o).liking > ON_TERMS).collect();
        for &to in listeners.iter().filter(|_| tells) {
            let Some(claim) = self.tellable(who, to, cx).filter(|c| self.news_sayable(who, c, cx)) else { continue };
            if let Some(c) = self.news_line(who, to, &claim, None, cx) {
                self.chat.motives_mut().passing.insert(who.0, (to, claim, None));
                append(out, c);
                return;
            }
        }
        for &to in listeners.iter().filter(|_| asks) {
            let world = cx.sim.world();
            let Some(about) = cx.soc.minds.kin_of(to).iter().copied().find(|&c| c != who && c.index() < self.folk && self.chat.nameable(c) && cx.soc.minds.relation(who, c).familiarity > 0) else { continue };
            let Some(name) = world.people.get(about.index()).map(|p| p.name.clone()) else { continue };
            let Some(plan) = ask_about(name) else { continue };
            let mut kept = std::mem::take(&mut self.news_plans);
            let followed = kept.follow((who.0, to.0, about.0), now.day(), || self.follows(who, to, &plan, cx));
            self.news_plans = kept;
            if !followed {
                continue;
            }
            append(out, Candidate { id: 0, kind: CandKind::AskMissing, target: SpeechTarget::Person(to), motive: Motive::Greeting, evidence: None, expected_cost: 5, urgency: 45, relevance: 60, plan: Some(plan), intent: Intent::Sincere, alt_of: None });
            return;
        }
    }
}

/// "What do you know about Fana Haskley?"
fn ask_about(name: String) -> Option<SpeechPlan> {
    let root = Node::Ev { concept: legend::concept("Know")?, roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2)), (Role::Topic, NodeId(3))], attrs: Attrs::NONE };
    let nodes = vec![root, Node::En(Ent::Addressee), Node::En(Ent::Asked), Node::En(Ent::Name(0))];
    let m = Message { act: MAct::AskWh, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: Certainty::Sure, source: Source::None, nodes, names: vec![name] }.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, lingua::marks::Register::Plain)
}
