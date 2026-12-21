//! What a bare "yes" is bound to: one live offer or one pending question, never a guess between two.
//!
//! The resident keeps every price it has said and not yet had taken (`Trade.open`, newest last) and the plan of its last
//! line (`Trade.again`). A bare confirmation answers that last line. It closes a sale only when the last line quoted the
//! offer, or when exactly one offer of the pair is live and the last line did not ask or greet instead. With two live
//! offers and no line that names one the resident asks which. With none it binds nothing, so no deed follows.

use super::*;
use std::cell::Cell;

thread_local! {
    static BINDING: Cell<bool> = const { Cell::new(false) };
}

/// Switches on this thread the binding of a bare "yes" to one live offer (off: the older route buys what the talk
/// quotes, `dealing::yes_said`). Tests of the new route switch it on.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn set_binding(on: bool) {
    BINDING.with(|b| b.set(on));
}

/// Whether [`set_binding`] is on.
pub(crate) fn binding() -> bool {
    BINDING.with(Cell::get)
}

/// What a bare "yes" is bound to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Yes {
    /// The one live offer it takes.
    Offer(Quote),
    /// The question the resident asked last, or a greeting: it answers that and closes nothing.
    Question,
    /// Two offers are live and the last line names neither: the resident asks which.
    Which,
    /// Nothing live to bind.
    Nothing,
}

/// The offer a resident's line quoted: "The bread costs three coins." names the thing, its count and its price.
fn quoted(plan: &SpeechPlan, me: PersonId, asker: PersonId) -> Option<Quote> {
    let c = plan.utt.content.as_ref()?;
    if plan.utt.act != Act::Assert || c.pred != Concept::Cost || c.neg {
        return None;
    }
    let Arg::Thing { referent: Some(id), .. } = c.thing else { return None };
    Some(Quote { me, asker, thing: ThingId(id), qty: c.qty.unwrap_or(1).min(u32::from(u16::MAX)) as u16, coins: c.coins? })
}

/// Whether the last line of the resident was itself a question or a greeting: a "yes" then answers it.
fn asked_or_greeted(plan: &SpeechPlan) -> bool {
    matches!(plan.utt.act, Act::AskIf | Act::AskWh(_) | Act::Clarify | Act::Greet)
}

/// The live offers of the pair: the open prices, and the one in talk if the open list does not hold it (the old mode).
fn live(open: &[Quote], quote: Option<Quote>, me: PersonId, asker: PersonId) -> Vec<Quote> {
    let mut out: Vec<Quote> = open.iter().copied().filter(|q| q.me == me && q.asker == asker).collect();
    if let Some(q) = quote.filter(|q| q.me == me && q.asker == asker) {
        if !out.iter().any(|o| o.thing == q.thing) {
            out.push(q);
        }
    }
    out
}

/// What a bare "yes" from `asker` to `me` is bound to, given the open offers, the one in talk and the resident's last line.
pub(super) fn bind_yes(open: &[Quote], quote: Option<Quote>, me: PersonId, asker: PersonId, last: Option<&SpeechPlan>) -> Yes {
    let offers = live(open, quote, me, asker);
    if let Some(last) = last {
        if let Some(said) = quoted(last, me, asker) {
            // The line that was just said names its offer: that one, when it still stands.
            return offers.iter().copied().find(|q| q.thing == said.thing && q.qty == said.qty && q.coins == said.coins).map_or(Yes::Nothing, Yes::Offer);
        }
        if asked_or_greeted(last) {
            return Yes::Question;
        }
    }
    match offers.as_slice() {
        [] => Yes::Nothing,
        [only] => Yes::Offer(*only),
        _ => Yes::Which,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: PersonId = PersonId(3);
    const VISITOR: PersonId = PersonId(40);

    fn offer(thing: u32, coins: u32) -> Quote {
        Quote { me: ME, asker: VISITOR, thing: ThingId(thing), qty: 1, coins }
    }

    fn says_price(q: Quote) -> SpeechPlan {
        cost_plan(Concept::Bread, q.thing, q.qty, q.coins, Register::Plain)
    }

    fn says(act: Act) -> SpeechPlan {
        plan(act, None, Certainty::Sure, Register::Plain)
    }

    #[test]
    fn the_binding_of_a_bare_yes_is_off_by_default_and_per_thread() {
        assert!(!binding());
        set_binding(true);
        assert!(binding());
        set_binding(false);
    }

    #[test]
    fn yes_after_an_offer_binds_that_offer() {
        let bread = offer(1, 3);
        assert_eq!(bind_yes(&[bread], Some(bread), ME, VISITOR, Some(&says_price(bread))), Yes::Offer(bread));
    }

    #[test]
    fn yes_after_a_question_binds_the_question_and_closes_no_sale() {
        let bread = offer(1, 3);
        for act in [Act::AskIf, Act::Clarify] {
            assert_eq!(bind_yes(&[bread], Some(bread), ME, VISITOR, Some(&says(act))), Yes::Question, "{act:?}");
        }
    }

    #[test]
    fn yes_after_a_greeting_binds_nothing_though_an_old_price_is_open() {
        let bread = offer(1, 3);
        assert_eq!(bind_yes(&[bread], Some(bread), ME, VISITOR, Some(&says(Act::Greet))), Yes::Question);
        assert_ne!(bind_yes(&[bread], Some(bread), ME, VISITOR, Some(&says(Act::Greet))), Yes::Offer(bread));
    }

    #[test]
    fn yes_with_two_live_offers_and_no_line_naming_one_asks_which() {
        let (bread, ale) = (offer(1, 3), offer(2, 5));
        assert_eq!(bind_yes(&[bread, ale], Some(ale), ME, VISITOR, Some(&says(Act::Assert))), Yes::Which);
        assert_eq!(bind_yes(&[bread, ale], Some(ale), ME, VISITOR, None), Yes::Which);
    }

    #[test]
    fn yes_after_a_line_quoting_one_of_two_offers_binds_that_one() {
        let (bread, ale) = (offer(1, 3), offer(2, 5));
        assert_eq!(bind_yes(&[bread, ale], Some(ale), ME, VISITOR, Some(&says_price(bread))), Yes::Offer(bread));
    }

    #[test]
    fn yes_with_no_live_offer_binds_nothing() {
        assert_eq!(bind_yes(&[], None, ME, VISITOR, None), Yes::Nothing);
        let other = Quote { asker: PersonId(41), ..offer(1, 3) };
        assert_eq!(bind_yes(&[other], Some(other), ME, VISITOR, None), Yes::Nothing, "another visitor's offer is not this one's");
    }

    #[test]
    fn yes_to_a_price_that_was_said_but_is_no_longer_live_binds_nothing() {
        let bread = offer(1, 3);
        assert_eq!(bind_yes(&[], None, ME, VISITOR, Some(&says_price(bread))), Yes::Nothing);
    }
}
