//! The derived records of a chain (causes, decisions, deliveries) are bounded: past the cap the oldest go first, in order,
//! and the newest days still read. The chain itself is rebuilt by replay (never saved, never hashed), so nothing is lost.

use super::*;

#[test]
fn the_oldest_records_go_first_and_the_newest_keep_their_order() {
    let mut v: Vec<u32> = (0..10).collect();
    keep_newest(&mut v, 4);
    assert_eq!(v, vec![6, 7, 8, 9]);
    keep_newest(&mut v, 4);
    assert_eq!(v, vec![6, 7, 8, 9], "at the cap nothing goes");
    keep_newest(&mut v, 10);
    assert_eq!(v, vec![6, 7, 8, 9], "under the cap nothing goes");
}

#[test]
fn a_long_run_keeps_only_the_newest_decisions_and_still_reads_the_recent_days() {
    let Run { mut chain, mut life, world, mut board, mut soc, .. } = run(2, 0, false);
    let last = KEPT_DAYS as u32 + 30;
    for day in 1..=last {
        chain.day(&world, &mut life, &mut soc, &mut board, day, &LivingReport::default());
    }
    assert_eq!(chain.decisions.len(), KEPT_DECISIONS, "one decision a morning, capped");
    assert!(chain.decision_on(last).is_some(), "the newest day reads");
    assert!(chain.decision_on(last - KEPT_DAYS as u32 + 1).is_some(), "the oldest kept day reads");
    assert!(chain.decision_on(30).is_none(), "a day past the cap is dropped, not kept in a corner");
    assert!(chain.decisions.windows(2).all(|w| w[0].0 < w[1].0), "the days stay in order");
    assert!(chain.causes.len() <= KEPT_CAUSES && chain.deliveries.len() <= KEPT_DELIVERIES);
}
