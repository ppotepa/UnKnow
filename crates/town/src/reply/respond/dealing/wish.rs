//! A wish to buy or to sell said as a statement.

use super::*;

/// What a statement of the visitor's own dealing is after: a ware to buy, or goods to sell.
pub(super) enum Wish {
    Buys(Concept),
    Sells(Option<Content>),
    /// "I would like to buy something."
    Browses,
}

/// The wish of a statement: "I will buy flour.", "I want to sell my knife.", and a ware named on its own ("Some flour."),
/// which the reader gives as talk of it and which counts when this resident has the ware to sell.
pub(super) fn wished(a: &Arm) -> Option<Wish> {
    let c = a.c?;
    // a wish that another should deal, or one only reported, is not the speaker's own
    if c.agent != Arg::Speaker || !matches!(c.inner_agent, Arg::None) || !matches!(c.source, Arg::None) {
        return None;
    }
    match (&c.pred, &c.thing) {
        (Concept::Want, Arg::Thing { concept: Concept::Buy, .. }) => match &c.patient {
            Arg::Thing { concept: Concept::Thing, .. } | Arg::None => Some(Wish::Browses),
            Arg::Thing { concept, .. } => kind_for(*concept, a.me, a.g, true).map(|_| Wish::Buys(*concept)),
            _ => None,
        },
        (Concept::Buy, Arg::Thing { concept: Concept::Thing, .. }) => Some(Wish::Browses),
        (Concept::Buy, Arg::Thing { concept, .. }) => kind_for(*concept, a.me, a.g, true).map(|_| Wish::Buys(*concept)),
        (Concept::Want, Arg::Thing { concept: Concept::Sell, .. }) => Some(Wish::Sells(answers::buying::for_bid(c))),
        (Concept::Talk, _) if matches!(c.time, Time::None | Time::Now) => {
            let concept = topic_of(a.message.as_ref()?)?;
            kind_for(concept, a.me, a.g, true).map(|_| Wish::Buys(concept))
        }
        _ => None,
    }
}

/// The kind a talking clause is of.
fn topic_of(m: &Message) -> Option<Concept> {
    use lingua::mcl::{Ent, Node, Role};
    let Node::Ev { roles, .. } = m.nodes.first()? else { return None };
    let (_, id) = roles.iter().find(|(r, _)| *r == Role::Topic)?;
    match m.nodes.get(usize::from(id.0))? {
        Node::En(Ent::Desc { concept, .. }) => lingua::concepts::from_mcl(*concept),
        _ => None,
    }
}

pub(super) fn wish_met(a: &mut Arm) -> Out {
    let wish = wished(a)?;
    let Arm { me, asker, g, now, reg, slow, tr, .. } = *a;
    let ctx = &mut *a.ctx;
    match wish {
        Wish::Buys(concept) => {
            resting_on(tr, crate::basis::Basis::World("prices"));
            let mut k = Content::new(Concept::Cost);
            k.thing = Arg::Thing { concept, det: Det::The, referent: None };
            price(me, asker, &k, ctx, g, reg, slow, tr.quote())
        }
        Wish::Browses => {
            resting_on(tr, crate::basis::Basis::World("stock"));
            Some((wares(me, asker, None, g, reg, tr), None, 3 + slow))
        }
        Wish::Sells(k) => {
            resting_on(tr, crate::basis::Basis::World("stock"));
            match k {
                Some(k) => bid_for(me, &k, g, now, reg, slow),
                // goods the town keeps no price of are not bought
                None => Some((lingua::response::Response::NotBuying.plan(reg), None, 3 + slow)),
            }
        }
    }
}

/// "When I come back, I will pay you.": a promise whose deed by the speaker hangs on its time.
pub(super) fn own_timed_deed(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{Ent, Node, Op, Role};
    let node = |id: &lingua::mcl::NodeId| m.nodes.get(usize::from(id.0));
    let Some(Node::Op { op: Op::After | Op::Before, args }) = m.nodes.first() else { return false };
    let Some(Node::Ev { roles, attrs, .. }) = args.first().and_then(node) else { return false };
    !attrs.negative && roles.iter().any(|(r, id)| *r == Role::Agent && node(id) == Some(&Node::En(Ent::Speaker)))
}
