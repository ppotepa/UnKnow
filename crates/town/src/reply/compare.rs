//! "Which is cheaper, a cup or a candle?", "Which is closer, the well or the inn?": two things the resident knows,
//! compared by their prices or their distance.
use super::*;
use crate::answers::Said as _;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, NodeId, Role};

pub(in crate::reply) fn compared(me: PersonId, asker: PersonId, m: &Message, g: &Ground, reg: Register, tr: &Trade) -> Option<SpeechPlan> {
    if !matches!(m.act, MAct::AskWh | MAct::AskIf) {
        return None;
    }
    let node = |id: &NodeId| m.nodes.get(usize::from(id.0));
    let Some(Node::Op { op: lingua::mcl::Op::Or, args }) = m.nodes.first() else { return None };
    let [x, y] = args.as_slice() else { return None };
    // only "which is <quality>, this or that": two present, plain statements of being with a theme and a quality
    let side = |id: &NodeId| {
        let Some(Node::Ev { concept, roles, attrs }) = node(id) else { return None };
        let past = matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _)));
        if legend::name_of(*concept) != "Be" || attrs.negative || past || crate::answers::extra::core(m, roles) != 2 {
            return None;
        }
        let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| match node(id) {
            Some(Node::En(Ent::Desc { concept, .. })) => Some(*concept),
            _ => None,
        });
        Some((lingua::concepts::from_mcl(at(Role::Theme)?)?, at(Role::Quality)?))
    };
    let ((one, q), (two, other)) = (side(x)?, side(y)?);
    if q != other {
        return None;
    }
    match legend::name_of(q) {
        "Cheap" | "Dear" => {
            let price = |c: Concept| {
                let kind = kind_for(c, me, g, true)?;
                ask_for(kind, 1, sale_stock(g, me, kind), me, asker, g, tr.stock())
            };
            let line = |c: Concept, coins: u32| Say::new(Act::Assert, Concept::Cost).thing(Np::The(c)).coins(coins);
            Some(line(one, price(one)?).link(lingua::mcl::Op::And, vec![line(two, price(two)?)], None).register(reg).said())
        }
        "Near" | "Far" => {
            let ask = answers::place::Ask { me, asker, now: g.sim.now(), reg, g };
            let here = g.stands.iter().find(|s| s.who == me)?.tile();
            let away = |c: Concept| {
                let id = answers::place::meant(&ask, &Arg::Thing { concept: c, det: Det::The, referent: None })?;
                Some(answers::place::dist(here, g.sim.world().place(id).entry))
            };
            let (first, second) = (away(one)?, away(two)?);
            let far = legend::name_of(q) == "Far";
            let picked = if (first <= second) != far { one } else { two };
            let said = if far { lingua::marks::Quality::Far } else { lingua::marks::Quality::Near };
            Some(Say::new(Act::Assert, Concept::Be).agent(Np::The(picked)).quality(said).register(reg).said())
        }
        _ => None,
    }
}
