//! One line of three questions, answered part by part (card B05C): how each sentence is accounted for and delivered.

use super::*;

/// The three questions of one line, "How much bread is left, what does it cost and who told you?", as sentences.
const HOW_MUCH_LEFT_WHAT_COST_WHO_TOLD: [&str; 3] = ["How much bread is left?", "What does the bread cost?", "Who told you?"];

/// What the host answers, as one turn, to those questions asked in the order given (`order` indexes the sentences above),
/// with the id of every part of the answer.
fn three_questions_answered(order: [usize; 3]) -> (crate::reply::Turn, Vec<crate::reply::PartId>) {
    use lingua::speech_plan::{Analysis, LanguageContext};
    use crate::test_tongue::tongue;
    let f = at_the_counter(1);
    let (host, visitor) = (f.host, f.visitor);
    let cx = LanguageContext::everything();
    // The sentences are read one by one, so that what is tested is the account of the answers and not how the reader cuts a
    // line of three clauses; `sentences` is what the reader gives for a line of several sentences.
    let readings: Vec<_> = order.iter().map(|&i| {
        let line = HOW_MUCH_LEFT_WHAT_COST_WHO_TOLD[i];
        tongue().analyze(line, &cx).readings.into_iter().next().unwrap_or_else(|| panic!("the reader gives no reading of {line:?}"))
    }).collect();
    let heard = Analysis { readings: readings.clone(), sentences: readings, ..Analysis::default() };
    let g = Ground { sim: &f.sim, soc: &f.soc, needs: f.life.needs.as_ref(), living: f.life.living.as_ref(), projects: f.life.projects(), stands: vec![f.host_stand(), f.visitor_stand()], quote: None, requests: &[] };
    let tr = crate::reply::Trade { organic: true, intent: true, ladder: true, repair: true, wide_memory: true, focus_on: true, basis: true, canon: true, peel: true, ..crate::reply::Trade::OLD };
    let mut ctx = know::context::Context::new(1);
    ctx.owner = Some(visitor);
    let turn = crate::reply::respond(host, &heard, &mut ctx, &g, f.sim.now(), 0, &tr).expect("an answer");
    let ids = turn.parts.iter().map(|part| part.id).collect();
    (turn, ids)
}

#[test]
fn how_much_bread_is_left_what_does_it_cost_and_who_told_you_is_answered_part_by_part_and_nothing_is_lost() {
    use crate::reply::{arrival, Disposition, Settled};
    for order in [[0, 1, 2], [2, 1, 0]] {
        let (turn, ids) = three_questions_answered(order);
        let accounts = turn.accounts();
        // Every sentence of the line has an account, in the order said; none was dropped without a record.
        assert_eq!(accounts.iter().map(|(sentence, _)| *sentence).collect::<Vec<_>>(), [0, 1, 2], "{order:?}: {accounts:?}");
        assert!(turn.coverage.dropped.is_empty() && turn.pending().is_none(), "{order:?}: {:?}", turn.coverage);
        // The stock and the price are answered, in whichever place they were asked.
        let said = |question: usize| {
            let sentence = order.iter().position(|&i| i == question).expect("asked") as u8;
            accounts.iter().find(|(s, _)| *s == sentence).map(|(_, settled)| *settled)
        };
        assert_eq!(said(0), Some(Settled::Said(Disposition::Answered)), "{order:?}: the stock");
        assert_eq!(said(1), Some(Settled::Said(Disposition::Answered)), "{order:?}: the price");
        // Who told is said by the resident as what it is: never as the resident's own sight of the matter.
        let who = order.iter().position(|&i| i == 2).expect("asked") as u8;
        // Nobody told the resident anything here: the question is said to be open, or written down as one with no answer.
        assert!(matches!(said(2), Some(Settled::Said(_) | Settled::Left(crate::reply::Omitted::NoAnswer))), "{order:?}: who told is accounted for");
        let sight = turn.parts.iter().filter(|part| part.id.sentence == who)
            .any(|part| part.said.plan.utt.content.as_ref().is_some_and(|c| c.pred == lingua::concepts::Concept::See));
        assert!(!sight, "{order:?}: a report is not turned into sight");
        // Each part keeps the sentence it answers, and two parts never share an id.
        let mut distinct = ids.clone();
        distinct.sort();
        distinct.dedup();
        assert_eq!(distinct.len(), ids.len(), "{order:?}: {ids:?}");
        assert!(ids.iter().all(|id| id.sentence <= 2));
        // Delivery is read back by those ids: all worded whole leaves nothing pending, the last answer cut leaves it pending.
        let every = arrival(&turn.parts, (0..turn.parts.len()).map(|at| (at, true)));
        assert_eq!((every.whole.len(), every.pending), (ids.len(), None), "{order:?}");
        let last = turn.parts.len() - 1;
        let cut = arrival(&turn.parts, (0..turn.parts.len()).map(|at| (at, at != last)));
        assert!(cut.partial.contains(&turn.parts[last].id) && !cut.arrived(turn.parts[last].id), "{order:?}");
    }
}

/// The trade window and the chat settle one deal through one receipt: confirming the same deal twice moves goods and coins once.
#[test]
fn a_deal_confirmed_twice_gives_one_receipt_and_moves_the_goods_once() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(!asked(&mut f, "How much for two loaves?").is_empty(), "the host quotes a price");
    let (host, visitor) = (f.host, f.visitor);
    let quote = f.life.chat.convs.iter().flat_map(|c| c.open.iter().chain(c.quote.iter())).copied().next().expect("a price is open");
    let deed = Deed::Sell { thing: quote.thing, qty: quote.qty, coins: quote.coins };
    let key = (9_000, host.0, visitor.0);
    let stands = vec![f.host_stand(), f.visitor_stand()];
    let coins = |f: &mut Fix| f.things().ledger.coins(crate::ledger::Account::Person(visitor));
    let before = coins(&mut f);
    let sales = f.life.chat.counters.sales;
    let settle = |f: &mut Fix| {
        let mut gm = GroundMut { sim: &f.sim, soc: &f.soc, needs: f.life.needs.as_ref(), living: f.life.living.as_mut(), projects: &f.life.projects, requests: &[], stands: stands.clone(), minds: None };
        f.life.chat.settle_confirmed(&deed, key, &mut gm)
    };
    let first = settle(&mut f);
    let after_first = coins(&mut f);
    let second = settle(&mut f);
    assert!(first.fresh && !second.fresh, "the second confirmation does nothing");
    assert_eq!(first.outcome, DeedOutcome::Applied);
    assert_eq!(second.outcome, first.outcome, "it reports the receipt of the first");
    assert_eq!((before - after_first, coins(&mut f)), (quote.coins, after_first), "the coins moved once");
    assert_eq!(f.life.chat.receipts.len(), 1);
    assert_eq!(f.life.chat.counters.sales - sales, 1);
}

/// A deal taken in the window retires its open price: a second confirmation under another key sells nothing, and nobody
/// sells to themselves.
#[test]
fn a_taken_offer_is_no_longer_open_and_a_self_sale_is_refused() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(!asked(&mut f, "How much for two loaves?").is_empty(), "the host quotes a price");
    let (host, visitor) = (f.host, f.visitor);
    let quote = f.life.chat.convs.iter().flat_map(|c| c.open.iter().chain(c.quote.iter())).copied().next().expect("a price is open");
    let deed = Deed::Sell { thing: quote.thing, qty: quote.qty, coins: quote.coins };
    let stands = vec![f.host_stand(), f.visitor_stand()];
    let settle = |f: &mut Fix, deed: &Deed, key: OrderId| {
        let mut gm = GroundMut { sim: &f.sim, soc: &f.soc, needs: f.life.needs.as_ref(), living: f.life.living.as_mut(), projects: &f.life.projects, requests: &[], stands: stands.clone(), minds: None };
        f.life.chat.settle_confirmed(deed, key, &mut gm)
    };
    let myself = settle(&mut f, &deed, (9_001, host.0, host.0));
    assert_eq!((myself.outcome, myself.sold), (DeedOutcome::Rejected, None), "a seller is not their own buyer");
    let first = settle(&mut f, &deed, (9_002, host.0, visitor.0));
    assert_eq!(first.outcome, DeedOutcome::Applied);
    assert!(f.life.chat.convs.iter().all(|c| !c.open.iter().chain(c.quote.iter()).any(|q| q.thing == quote.thing)), "the price is retired");
    let again = settle(&mut f, &deed, (9_003, host.0, visitor.0));
    assert_eq!((again.outcome, again.sold), (DeedOutcome::Rejected, None), "no price stands for the same lot");
}
