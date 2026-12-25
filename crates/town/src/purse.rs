//! One purse (packet 3S10, 2026-12-15). With the living world on, a person's coins are the ledger's
//! account and nowhere else. `overmind` cannot see the ledger (the dependency runs the other way),
//! so its operations and the window move `Holdings::coins`, which is only a mirror between two
//! settlings: `Life::one_purse` turns what the holdings changed into entries (a payment between two
//! people is one `Pay`; coins with no counterpart are a `Mint` or a `Sink` with a reason) and
//! writes the ledger's balance back. Wages, meals and sales go through the ledger and reach the
//! mirror the same way. With the living world off there is no ledger and the holdings are the purse.

use crate::ledger::Account;
use crate::Life;
use kernel::PersonId;
use overmind::Society;

/// The reason on an entry that takes the society's coins into the ledger at the first settling.
pub const WHY_ADOPT: u32 = 0x5055_0001;
/// A payment of the operations of overmind or of the window between two people.
pub const WHY_WINDOW: u32 = 0x5055_0002;
/// Faults: coins that appeared in the holdings with no payer, or left with no payee. No caller
/// should cause either; a test asserts none is written.
pub const WHY_GAINED: u32 = 0x5055_0003;
pub const WHY_LOST: u32 = 0x5055_0004;
/// The reward of a request, paid to the one who did it.
pub const WHY_REWARD: u32 = 0x5055_0005;
/// The fee of the rescue at the inn.
pub const WHY_FEE: u32 = 0x5055_0006;
/// The wage of a trial shift, paid by the payer to the hand when the hour is done.
pub const WHY_SHIFT: u32 = 0x5055_0007;
/// A payment of the winter bed: rent, a bowl, a pledge.
pub const WHY_BED: u32 = 0x5055_0008;
/// A visitor given coins to spend when the living world takes them in.
pub const WHY_VISITOR: u32 = 0x5055_0009;

impl Life {
    /// The coins `who` has: the ledger's account when the living world is on, else the holdings.
    pub fn coins(&self, soc: &Society, who: PersonId) -> u32 {
        match &self.living {
            Some(l) if l.adopted => l.ledger.coins(Account::Person(who)),
            _ => soc.goods.get(who.index()).map_or(0, |h| h.coins),
        }
    }

    /// The other way round, for a town whose ledger was set up by hand: the holdings read the
    /// ledger's balances and the ledger is the one account from now on.
    pub fn adopt_ledger(&mut self, soc: &mut Society) {
        let Some(l) = self.living.as_mut() else { return };
        for (i, h) in soc.goods.iter_mut().enumerate() {
            h.coins = l.ledger.coins(Account::Person(PersonId(i as u32)));
        }
        l.seen = soc.goods.iter().map(|h| h.coins).collect();
        l.adopted = true;
    }

    /// Makes the ledger the one account: what the holdings changed since the last settling becomes
    /// entries, then the holdings read the ledger's balance. A no-op without the living world.
    pub fn one_purse(&mut self, soc: &mut Society) {
        self.one_purse_because(soc, WHY_WINDOW);
    }

    /// Like `one_purse`, with the reason the payments of this settling carry.
    pub fn one_purse_because(&mut self, soc: &mut Society, why: u32) {
        self.settle_with(soc, why, false);
    }

    /// Like `one_purse_because` for an agreement that holds coins: coins that left a purse with no
    /// payee are paid into `Account::Pledged`, and coins that arrived with no payer are paid out of it.
    pub fn one_purse_held(&mut self, soc: &mut Society, why: u32) {
        self.settle_with(soc, why, true);
    }

    fn settle_with(&mut self, soc: &mut Society, why: u32, held: bool) {
        let Some(l) = self.living.as_mut() else { return };
        let n = soc.goods.len();
        if !l.adopted {
            for (i, h) in soc.goods.iter().enumerate() {
                let a = Account::Person(PersonId(i as u32));
                let have = l.ledger.coins(a);
                if h.coins > have {
                    l.ledger.mint(a, h.coins - have, WHY_ADOPT);
                } else if have > h.coins {
                    let _ = l.ledger.sink(a, have - h.coins, WHY_ADOPT);
                }
            }
            l.adopted = true;
            l.seen = soc.goods.iter().map(|h| h.coins).collect();
            return;
        }
        l.seen.resize(n, 0);
        let mut gains: Vec<(usize, u32)> = Vec::new();
        let mut losses: Vec<(usize, u32)> = Vec::new();
        for i in 0..n {
            let (h, s) = (soc.goods[i].coins, l.seen[i]);
            if h > s {
                gains.push((i, h - s));
            } else if h < s {
                let can = l.ledger.coins(Account::Person(PersonId(i as u32)));
                losses.push((i, (s - h).min(can)));
            }
        }
        if gains.is_empty() && losses.is_empty() {
            for i in 0..n {
                soc.goods[i].coins = l.ledger.coins(Account::Person(PersonId(i as u32)));
                l.seen[i] = soc.goods[i].coins;
            }
            return;
        }
        let who = |i: usize| Account::Person(PersonId(i as u32));
        // Pair exact amounts first, then the largest loss with the largest gain, so that a payment
        // is one entry between the two people who made it.
        for loss in losses.iter_mut() {
            if let Some(gi) = gains.iter().position(|g| g.1 > 0 && g.1 == loss.1) {
                if l.ledger.pay(who(loss.0), who(gains[gi].0), loss.1, why).is_ok() {
                    loss.1 = 0;
                    gains[gi].1 = 0;
                }
            }
        }
        loop {
            let big = |v: &[(usize, u32)]| v.iter().enumerate().filter(|(_, e)| e.1 > 0).max_by_key(|(k, e)| (e.1, std::cmp::Reverse(*k))).map(|(k, _)| k);
            let (Some(li), Some(gi)) = (big(&losses), big(&gains)) else { break };
            let take = losses[li].1.min(gains[gi].1);
            if l.ledger.pay(who(losses[li].0), who(gains[gi].0), take, why).is_err() {
                break;
            }
            losses[li].1 -= take;
            gains[gi].1 -= take;
        }
        if held {
            for e in losses.iter_mut().filter(|e| e.1 > 0) {
                if l.ledger.pay(who(e.0), Account::Pledged, e.1, why).is_ok() {
                    e.1 = 0;
                }
            }
            for e in gains.iter_mut().filter(|e| e.1 > 0) {
                let take = e.1.min(l.ledger.coins(Account::Pledged));
                if take > 0 && l.ledger.pay(Account::Pledged, who(e.0), take, why).is_ok() {
                    e.1 -= take;
                }
            }
        }
        // What is left has no counterpart: a fault of a caller that moved coins without a payee.
        for &(from, owed) in &losses {
            if owed > 0 {
                let _ = l.ledger.sink(who(from), owed, WHY_LOST);
            }
        }
        for &(to, rest) in &gains {
            if rest > 0 {
                l.ledger.mint(who(to), rest, WHY_GAINED);
            }
        }
        for i in 0..n {
            soc.goods[i].coins = l.ledger.coins(who(i));
            l.seen[i] = soc.goods[i].coins;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::Entry;
    use crate::living::Living;
    use crate::{Board, Ctx};
    use overmind::Persona;
    use sim::Sim;
    use world::{Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = kernel::Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    struct Run {
        sim: Sim,
        soc: Society,
        board: Board,
        life: Life,
    }

    impl Run {
        fn new(seed: u64) -> Run {
            let world = genesis::generate(&Params { seed, ..Params::default() });
            let board = Board::on_square(&world);
            let sim = Sim::new(world);
            let mut soc = Society::from_world(sim.world(), persona(), sim.now());
            let mut life = Life::new(&sim, &mut soc);
            life.set_living(&sim);
            Run { sim, soc, board, life }
        }

        /// One minute of the town: happenings, the tick, and the morning when it comes.
        fn minute(&mut self) {
            self.sim.advance(60);
            let mut timed = Vec::new();
            self.sim.drain_timed(&mut timed);
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            for t in &timed {
                self.life.happening(t, None, &mut cx);
            }
            self.life.tick(&mut cx);
            if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
                self.life.morning(&mut cx);
            }
            self.life.take();
        }

        fn ledger(&self) -> &crate::ledger::Ledger {
            &self.life.living().expect("living").ledger
        }

        /// The coins the window shows for everyone against the ledger's account.
        fn one_purse(&self) -> bool {
            (0..self.soc.goods.len()).all(|i| self.soc.goods[i].coins == self.ledger().coins(Account::Person(PersonId(i as u32))))
        }
    }

    #[test]
    fn a_window_purchase_moves_the_ledger() {
        let mut r = Run::new(1);
        for _ in 0..24 * 60 {
            r.minute();
        }
        assert!(r.one_purse());
        let (buyer, seller) = (PersonId(3), PersonId(7));
        let before: Vec<u32> = (0..r.soc.goods.len()).map(|i| r.ledger().coins(Account::Person(PersonId(i as u32)))).collect();
        let (n, entries) = (3.min(before[3]), r.ledger().entries().len());
        assert!(n > 0);
        // What `overmind::apply` does for `PAY`: the holdings move and nothing else.
        r.soc.goods[buyer.index()].coins -= n;
        r.soc.goods[seller.index()].coins += n;
        r.life.one_purse(&mut r.soc);
        for i in 0..before.len() {
            let want = if i == buyer.index() { before[i] - n } else if i == seller.index() { before[i] + n } else { before[i] };
            assert_eq!(r.ledger().coins(Account::Person(PersonId(i as u32))), want, "person {i}");
        }
        assert!(r.one_purse());
        let new = &r.ledger().entries()[entries..];
        assert!(matches!(new, [Entry::Pay { coins, why: WHY_WINDOW, .. }] if *coins == n), "{new:?}");
        assert_eq!(r.life.coins(&r.soc, buyer), before[3] - n);
        r.life.living().unwrap().reconcile().unwrap();
    }

    fn check_a_wage_and_a_meal_move_one_purse(days: u32) {
        let mut r = Run::new(2);
        for _ in 0..days * 24 * 60 {
            r.minute();
        }
        assert!(r.one_purse(), "the window and the ledger differ");
        let pays = r.ledger().entries().iter().filter(|e| matches!(e, Entry::Pay { .. })).count();
        assert!(pays > 0, "no meal or wage was paid in two days");
        r.life.living().unwrap().reconcile().unwrap();
    }

    #[test]
    fn a_wage_and_a_meal_move_one_purse_short() {
        check_a_wage_and_a_meal_move_one_purse(1);
    }

    fn check_the_ledger_balances_over_thirty_days(days: u32) {
        for seed in 1..=if days < 30 { 1u64 } else { 5 } {
            let mut r = Run::new(seed);
            for day in 1..=days {
                for _ in 0..24 * 60 {
                    r.minute();
                }
                let l = r.life.living().unwrap();
                l.reconcile().unwrap_or_else(|e| panic!("seed {seed} day {day}: {e}"));
                let (mut made, mut gone) = (0u64, 0u64);
                for e in l.ledger.entries() {
                    match *e {
                        Entry::Init { coins, .. } | Entry::Mint { coins, .. } => made += u64::from(coins),
                        Entry::Sink { coins, .. } => gone += u64::from(coins),
                        _ => {}
                    }
                }
                let held: u64 = (0..r.soc.goods.len()).map(|i| u64::from(l.ledger.coins(Account::Person(PersonId(i as u32))))).sum::<u64>()
                    + u64::from(l.ledger.coins(Account::Outside))
                    + u64::from(l.ledger.coins(Account::Pledged))
                    + r.sim.world().places.iter().map(|p| u64::from(l.ledger.coins(Account::Place(p.id)))).sum::<u64>();
                assert_eq!(held, made - gone, "seed {seed} day {day}");
                assert!(r.one_purse(), "seed {seed} day {day}");
            }
        }
    }

    #[test]
    fn the_ledger_balances_over_thirty_days_short() {
        check_the_ledger_balances_over_thirty_days(1);
    }

    #[test]
    fn payments_are_paired_by_amount_not_by_order() {
        let mut r = Run::new(1);
        for _ in 0..24 * 60 {
            r.minute();
        }
        // Losses A:3, B:2 and gains Y:2, X:3 (X before A in id order): A pays X and B pays Y.
        let (x, y, a, b) = (2usize, 3usize, 5usize, 6usize);
        let before: Vec<u32> = [x, y, a, b].iter().map(|&i| r.soc.goods[i].coins).collect();
        assert!(before[2] >= 3 && before[3] >= 2);
        r.soc.goods[a].coins -= 3;
        r.soc.goods[b].coins -= 2;
        r.soc.goods[y].coins += 2;
        r.soc.goods[x].coins += 3;
        let n = r.ledger().entries().len();
        r.life.one_purse(&mut r.soc);
        let new = r.ledger().entries()[n..].to_vec();
        let pay = |from: usize, to: usize, c: u32| Entry::Pay { from: Account::Person(PersonId(from as u32)), to: Account::Person(PersonId(to as u32)), coins: c, why: WHY_WINDOW };
        assert_eq!(new.len(), 2, "{new:?}");
        assert!(new.contains(&pay(a, x, 3)) && new.contains(&pay(b, y, 2)), "{new:?}");
    }

    #[test]
    fn an_old_save_loads_into_one_purse() {
        let mut r = Run::new(4);
        let old = r.life.living.take().unwrap();
        // Version 2 had no flag and no seen counts: cut them out of the version-3 bytes.
        let mut b = Vec::new();
        old.encode(&mut b);
        let tail: usize = {
            let blob = |f: &dyn Fn(&mut Vec<u8>)| {
                let mut v = Vec::new();
                f(&mut v);
                4 + v.len()
            };
            blob(&|o| old.things.encode(o)) + blob(&|o| old.terrain.encode(o)) + blob(&|o| old.ledger.encode(o))
        };
        let extra = 1 + 4 + 4 * old.seen.len();
        let at = b.len() - tail - extra;
        b.drain(at..at + extra);
        b[0] = 2;
        let loaded = Living::decode(&b).expect("an old save decodes");
        assert!(!loaded.adopted);
        // The old town's two purses differ: the holdings are what the player saw.
        let ledger_before: Vec<u32> = (0..r.soc.goods.len()).map(|i| loaded.ledger.coins(Account::Person(PersonId(i as u32)))).collect();
        assert!((0..r.soc.goods.len()).any(|i| r.soc.goods[i].coins != ledger_before[i]));
        let held: Vec<u32> = r.soc.goods.iter().map(|h| h.coins).collect();
        r.life.living = Some(loaded);
        r.life.one_purse(&mut r.soc);
        assert!(r.one_purse());
        assert_eq!(r.soc.goods.iter().map(|h| h.coins).collect::<Vec<_>>(), held, "the coins of the save are kept");
        r.life.living().unwrap().reconcile().unwrap();
        let entries = r.ledger().entries().len();
        r.life.one_purse(&mut r.soc);
        assert_eq!(r.ledger().entries().len(), entries, "the coins are moved once");
    }

    mod slow {
        use super::*;

        #[test]
        fn a_wage_and_a_meal_move_one_purse() {
            check_a_wage_and_a_meal_move_one_purse(2);
        }

        #[test]
        fn the_ledger_balances_over_thirty_days() {
            check_the_ledger_balances_over_thirty_days(30);
        }
    }
}
