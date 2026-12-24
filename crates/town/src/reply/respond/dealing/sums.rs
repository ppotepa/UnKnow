//! Lines about a sum, a cheaper ware or one more of the ware.
use super::*;

/// Whether the message asks of a thing that is cheaper than the one of the talk.
pub(super) fn asks_cheaper(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{legend, Ent, Node, Role};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    if attrs.negative || matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))) || !matches!(legend::name_of(*concept), "Have" | "Sell") {
        return false;
    }
    let theme = roles.iter().find(|(r, _)| *r == Role::Theme).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    matches!(theme, Some(Node::En(Ent::Desc { concept, qualities, .. })) if legend::name_of(*concept) == "Thing"
        && qualities.iter().any(|q| legend::name_of(*q) == "Cheap"))
}

/// Whether the line puts a purchase on the price being lower.
pub(super) fn wants_cheaper(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{legend, Ent, Node, Op};
    matches!(m.nodes.first(), Some(Node::Op { op: Op::If(_), .. })) && m.nodes.iter().any(|n| matches!(n,
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) if legend::name_of(*concept) == "Cheap"))
}

/// The cheapest ware sold, with its price, when it costs less than the ware of the talk; else no.
pub(super) fn cheaper_asked(a: &mut Arm) -> Out {
    let talked = ware_in_talk(a);
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("prices"));
    let no = || Some((Say::bare(Act::Refuse).register(direct(reg)).plan(), None, 2 + slow));
    let answers::exchange::Wares::Goods(goods) = answers::exchange::wares(me, asker, None, g, tr) else { return no() };
    let unit = |c: Concept| crate::reply::goods::kind_of(c).and_then(|k| ask_for(k, 1, sale_stock(g, me, k), me, asker, g, tr.stock()));
    let bar = talked.and_then(unit);
    let cheapest = goods.into_iter().filter_map(|c| unit(c).map(|n| (n, c))).min_by_key(|&(n, _)| n);
    match cheapest {
        Some((n, concept)) if bar.is_none_or(|b| n < b) => {
            let mut k = Content::new(Concept::Cost);
            k.thing = Arg::Thing { concept, det: Det::The, referent: None };
            let ctx = &mut *a.ctx;
            price(me, asker, &k, ctx, g, reg, slow, tr.quote())
        }
        _ => no(),
    }
}

/// "Could you make it five coins?": a making asked with a sum, of the thing already spoken of, is a sum for its price.
pub(super) fn sum_for_it(c: &Content) -> bool {
    c.pred == Concept::Make && c.agent == Arg::Addressee && c.coins.is_some() && !c.neg && !crate::reply::reaction::in_the_past(c)
        && matches!(c.thing, Arg::None | Arg::Unknown | Arg::Third(_) | Arg::Thing { referent: Some(_), .. } | Arg::Thing { det: Det::The, .. })
}

/// Whether the last line said no (to buying a thing, say): a sum put after it has no price to counter and asks nothing.
pub(super) fn just_declined(tr: &Trade) -> bool {
    tr.open.is_empty() && tr.again.is_some_and(|p| p.utt.act == Act::Refuse || p.utt.content.as_ref().is_some_and(|c| c.neg))
}

pub(super) fn sum_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let c = c?;
    // another ware named is not the one the price was said for
    let kind_said = |q: &Quote| g.living.and_then(|l| l.things.get(q.thing)).map(|t| t.kind);
    let open = last_quote(g, tr, me, asker).filter(|q| match c.thing {
        Arg::Thing { concept, .. } => crate::reply::goods::kind_of(concept).is_none_or(|k| kind_said(q).is_none_or(|held| held == k)),
        _ => true,
    });
    let Some(q) = open else {
        let named = match c.thing {
            Arg::Thing { concept, .. } if crate::reply::goods::kind_of(concept).is_some() => Some(concept),
            _ => None,
        };
        return super::unheld_price(a, named);
    };
    resting_on(tr, crate::basis::Basis::World("prices"));
    let ctx = &mut *a.ctx;
    counter(me, asker, c.coins?, ctx, &g.with_quote(Some(q)), reg, slow, tr.stock())
}

/// "Can I have another one?" after the sale closed the price: the ware of the talk is priced again.
pub(super) fn another_asked(a: &mut Arm) -> Out {
    let ware = ware_in_talk(a)?;
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("prices"));
    let mut k = Content::new(Concept::Cost);
    k.thing = Arg::Thing { concept: ware, det: Det::The, referent: None };
    k.qty = c?.qty;
    price(me, asker, &k, ctx, g, reg, slow, tr.quote())
}
