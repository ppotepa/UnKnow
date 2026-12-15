//! One purse (packet 3S10): a window purchase, a request reward, a trial shift and an ending, each
//! run through a real game, leave no entry in the ledger that `Life::one_purse` could not pair.
use crate::{game::Game, parse_options, scenario, session};
use town::ledger::Entry;
use town::purse::{WHY_BED, WHY_GAINED, WHY_LOST, WHY_SHIFT, WHY_WINDOW};

fn arrive(flags: &str) -> Game {
    let args: Vec<_> = flags.split_whitespace().map(str::to_string).collect();
    session(&parse_options(&args), false)
}

/// The entries of the ledger that are faults: coins that appeared or vanished with no counterpart.
pub(crate) fn unmatched(g: &Game) -> usize {
    let l = g.life.living().expect("the living world is on");
    l.reconcile().unwrap();
    l.ledger.entries().iter().filter(|e| matches!(e, Entry::Mint { why: WHY_GAINED, .. } | Entry::Sink { why: WHY_LOST, .. })).count()
}

/// The payments of the ledger with the reason `why`.
pub(crate) fn pays(g: &Game, why: u32) -> usize {
    g.life.living().unwrap().ledger.entries().iter().filter(|e| matches!(e, Entry::Pay { why: w, .. } if *w == why)).count()
}

#[test]
fn a_trial_shift_is_one_payment_from_the_payer_to_the_hand() {
    let mut g = arrive("--demo week --living on");
    g.life.one_purse(&mut g.soc);
    let job = g.shift_offer().unwrap();
    scenario::run(&mut g, "choose:Shift").unwrap();
    assert_eq!(pays(&g, WHY_SHIFT), 1);
    assert_eq!(unmatched(&g), 0);
    assert!(g.life.living().unwrap().ledger.entries().iter().any(|e| matches!(e, Entry::Pay { why: WHY_SHIFT, coins, .. } if *coins == job.wage)));
}

#[test]
fn a_winter_bed_is_paid_through_the_ledger() {
    for script in ["choose:Rent,", "choose:Bread,", "choose:Promise,choose:Deliver,"] {
        let mut g = arrive("--demo evening --living on");
        g.life.one_purse(&mut g.soc);
        scenario::run(&mut g, &format!("{script}choose:Wait,choose:Dawn,choose:Finish")).unwrap();
        assert_eq!(unmatched(&g), 0, "{script}");
        if script == "choose:Rent," {
            assert!(pays(&g, WHY_BED) > 0);
        }
    }
}

#[test]
fn a_window_purchase_leaves_no_unmatched_entry() {
    let mut g = arrive("--seed 1 --people 16 --size 44 --living on");
    g.life.one_purse(&mut g.soc);
    g.sim.advance(6 * 3600);
    let keeper = (0..16).map(kernel::PersonId).find(|&p| g.soc.trades[p.index()] == genesis::STALL_KEEPER).expect("a stall keeper");
    g.begin_trade(keeper);
    let (item, _) = g.soc.goods[keeper.index()].items()[0];
    let deal = g.deal_for(keeper, item, false);
    assert!(g.make_offer(deal, talk::Tone::Plain));
    assert_eq!(pays(&g, WHY_WINDOW), 1);
    assert_eq!(unmatched(&g), 0);
}
