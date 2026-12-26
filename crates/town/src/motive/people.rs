//! Passing on without an errand: a resident who stands by another it is on terms with tells it a deed or a
//! state of a third person that the other is not known to hold, or else asks after someone close to it.

use super::*;
use super::candidates::{append, Gather};
use lingua::mcl::{legend, Act as MAct, Attrs, Certainty, Ent, Message, Node, NodeId, Role, Source};

/// Two are on terms while the liking is above this.
pub(super) const ON_TERMS: i8 = -20;

impl Life {
    pub(super) fn src_people(&mut self, g: &Gather, cx: &mut Ctx, out: &mut Vec<Candidate>) {
        use initiative::People;
        let (who, now) = (g.who, cx.sim.now());
        let stop = |life: &mut Life, why| {
            if let Some(l) = life.chat.motives_mut().observing(who) {
                l.people = Some(why);
            }
        };
        // News in hand goes first, and an hour's tellings are bounded.
        if self.speech_mode() != crate::organic::SpeechMode::Organic {
            return stop(self, People::NotOrganic);
        }
        // The cheap things first: nothing is looked up or worded while the sort is cooling.
        let (tells, asks) = (!self.telling_cools(who, now), !self.cooling(who, 0x35, 2 * GameTime::HOUR, now));
        if !tells && !asks {
            return stop(self, People::Cooling);
        }
        if self.news_due(who, &g.near, cx).is_some() {
            return stop(self, People::NewsDue);
        }
        if !self.chat.tellings.may_tell(who, now) {
            return stop(self, People::Quota);
        }
        let listeners: Vec<PersonId> = g.near.iter().map(|&(_, o)| o).filter(|o| o.index() < self.folk && cx.soc.minds.relation(who, *o).liking > ON_TERMS).collect();
        for &to in listeners.iter().filter(|_| tells) {
            let Some(claim) = self.tellable(who, to, cx).filter(|c| self.news_sayable(who, c, cx)) else { continue };
            if let Some(c) = self.news_line(who, to, &claim, None, cx) {
                self.chat.motives_mut().passing.insert(who.0, (to, claim, None));
                append(out, c);
                return stop(self, People::Tell);
            }
        }
        for &to in listeners.iter().filter(|_| asks) {
            let world = cx.sim.world();
            let Some(about) = cx.soc.minds.kin_of(to).iter().copied().find(|&c| c != who && c.index() < self.folk && self.chat.nameable(c) && cx.soc.minds.relation(who, c).familiarity > 0) else { continue };
            let Some(name) = world.people.get(about.index()).map(|p| p.name.clone()) else { continue };
            let mut kept = std::mem::take(&mut self.news_plans);
            let plan = kept.follow((who.0, to.0, about.0), now.day(), || ask_about(name).filter(|plan| self.follows(who, to, plan, cx)));
            self.news_plans = kept;
            let Some(plan) = plan else { continue };
            append(out, Candidate { id: 0, kind: CandKind::AskMissing, target: SpeechTarget::Person(to), motive: Motive::Greeting, evidence: None, expected_cost: 5, urgency: 45, relevance: 60, plan: Some(plan), intent: Intent::Sincere, alt_of: None });
            return stop(self, People::AskAfter);
        }
        stop(self, if listeners.is_empty() { People::NoListener } else { People::NoPlan });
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
