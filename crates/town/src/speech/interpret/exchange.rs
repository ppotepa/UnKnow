//! The goods binding of a turn: what a short line about goods may take from the open offers. Split out of the reader (card D08).

use super::*;

/// Bind only what the construction left open. A mention can support a question,
/// but taking goods requires a unique, delivered price between these people.
#[derive(Clone, Copy)]
pub(super) struct ExchangeView<'a> {
    pub(super) current: Option<&'a Conv>,
    pub(super) cx: &'a LanguageContext,
    pub(super) listener: PersonId,
    pub(super) speaker: PersonId,
    pub(super) g: &'a Ground<'a>,
    pub(super) tongue: &'a dyn lingua::bridge::Tongue,
}

/// Whether the quote still stands between these two people: it is open, and the focus is on that very price or on the words
/// of a clarification. `Anchor::Words` is set only by a clarifying question (`Anchor::of`, `Act::Clarify`), so the quote waits
/// through it (O09.05) until something else takes the focus.
pub(super) fn quote_stands(anchor: &Anchor, open: &[Quote], q: Quote, listener: PersonId, speaker: PersonId) -> bool {
    if q.me != listener || q.asker != speaker || !open.contains(&q) { return false; }
    match *anchor {
        Anchor::Price { stack, qty, coins } => q.thing.0 == stack && u32::from(q.qty) == qty && q.coins == coins,
        Anchor::Words => true,
        _ => false,
    }
}

impl ExchangeView<'_> {
    fn offer(&self) -> Option<(Quote, Concept)> {
        let c = self.current?;
        let q = c.quote?;
        if !quote_stands(&c.anchor, &c.open, q, self.listener, self.speaker) { return None; }
        let kind = self.g.living?.things.get(q.thing)?.kind;
        Some((q, reply::concept_of(kind)?))
    }

    pub(super) fn subject(&self) -> Option<Concept> {
        if matches!(self.current?.anchor, Anchor::Place { .. } | Anchor::Work(..) | Anchor::Address(_) | Anchor::Family(_) | Anchor::AbsentKin(_)
            | Anchor::Referral(_) | Anchor::Correction(_) | Anchor::News | Anchor::NoWares | Anchor::Offering) { return None; }
        if let Some((_, item)) = self.offer() { return Some(item); }
        if let Anchor::NoStock { item, .. } | Anchor::Buyer { item, .. } = self.current?.anchor { return Some(item); }
        // A refusal is itself a mention. Its object, or that of the
        // immediately preceding question, can still be in focus.
        let first = self.cx.mentions.iter().find(|m| !matches!(m.kind, lingua::mentions::Kind::Refusal | lingua::mentions::Kind::Price))?;
        if first.kind != lingua::mentions::Kind::Thing || reply::kind_of(first.concept).is_none() { return None; }
        // Two wares of one line fit a word that names none: which is meant is asked.
        let rival = self.cx.mentions.iter().any(|m| m.kind == lingua::mentions::Kind::Thing && m.ago == first.ago && m.concept != first.concept && reply::kind_of(m.concept).is_some());
        (!rival).then_some(first.concept)
    }

    /// The thing spoken of last, whether the town trades it or not.
    pub(super) fn spoken_of(&self) -> Option<Concept> {
        self.cx.mentions.iter().find(|m| m.kind == lingua::mentions::Kind::Thing && m.concept != Concept::Thing).map(|m| m.concept)
    }

    pub(super) fn focused(&self) -> Option<(Quote, Concept)> {
        let pair = self.offer()?;
        (self.current?.open.len() == 1).then_some(pair)
    }

    pub(super) fn named(&self, item: Concept, count: Option<u32>) -> (Analysis, Dialogue) {
        let kind = reply::kind_of(item);
        let stack = |q: &Quote| q.me == self.listener && q.asker == self.speaker && kind.is_some()
            && self.g.living.and_then(|l| l.things.get(q.thing)).map(|t| t.kind) == kind;
        let mut matching = self.current.into_iter().flat_map(|c| &c.open).copied().filter(stack);
        let offer = matching.next();
        if matching.next().is_some() { return (lingua::voice::fragment(), Dialogue::WhichItem); }
        let action = Goods::Take { pair: false };
        let a = self.tongue.move_goods(action, item, count, offer.map(|q| q.thing.0));
        (a, offer.map_or(Dialogue::Unquoted, Dialogue::Select))
    }

    pub(super) fn bind(&self, action: Goods, item: Option<Concept>, count: Option<u32>) -> Option<(Analysis, Dialogue)> {
        let anchor = self.current.map_or(Anchor::None, |c| c.anchor);
        let ordinary = |item| Some((self.tongue.move_goods(action, item, count, None), Dialogue::Ordinary));
        match action {
            Goods::Take { pair } => {
                let (q, item) = self.focused()?;
                if q.qty < 2 || (pair && q.qty != 2) { return None; }
                let a = self.tongue.move_goods(action, item, Some(u32::from(q.qty)), Some(q.thing.0));
                Some((a, Dialogue::Take(q)))
            }
            Goods::CheckQuantity => {
                let (offer, offered) = self.offer()?;
                if Some(offered) != item { return None; }
                let requested = count?;
                Some((self.tongue.move_check_lot(offered, requested, offer.coins), Dialogue::QuoteSize { offer, requested }))
            }
            Goods::ReviseSum if matches!(anchor, Anchor::Loan { item: Concept::Coin, .. }) => ordinary(Concept::Coin),
            Goods::ReviseSum if matches!(anchor, Anchor::Price { .. }) =>
                Some((self.tongue.move_counter(count?), Dialogue::Take(self.focused()?.0))),
            Goods::ReviseSum => None,
            Goods::ShortLoan => {
                let Anchor::Loan { item, .. } = anchor else { return None };
                (item != Concept::Coin).then(|| ordinary(item)).flatten()
            }
            Goods::BidAmount => {
                let Anchor::Buyer { item: wanted, .. } = anchor else { return None };
                // another ware named is asked about by itself, not as the one in talk
                if item.is_some_and(|named| named != wanted) { return None; }
                ordinary(wanted)
            }
            _ => ordinary(item.or_else(|| self.subject())?),
        }
    }
}
