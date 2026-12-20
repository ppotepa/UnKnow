//! The leader's economy (packet 6S7): the common stores as a real ledger account, and the leader's
//! powers applied through it. Taxes, wages, the leader's deposits and repairs are each one `Pay`
//! with a reason of this file, so the ledger stays conserved and every coin move can be read. Off
//! unless a caller makes a `Treasury`: nothing in `Life` or the headless run does, so no hash moves.
//! Powers that move no coin (post, order, rule, warn, delegate) are kept in `uses`.

use crate::board::{Board, Note, Section, Source};
use crate::leader::Leadership;
use crate::ledger::Account;
use crate::Life;
use kernel::PersonId;
use overmind::leader::{Act, Decree, Deed, Power, RuleKind};
use overmind::Society;
use kernel::id::PlaceId;

/// The reserved place of the common stores: above any place a world makes.
pub const COMMON: PlaceId = PlaceId(u32::MAX);
/// A tax paid by a person into the common stores.
pub const WHY_TAX: u32 = 0x5456_0001;
/// The leader's own coins paid into the common stores.
pub const WHY_STORE: u32 = 0x5456_0002;
/// A wage paid from the common stores to someone who did a hired task.
pub const WHY_WAGE: u32 = 0x5456_0003;
/// Marks of the notes the leader posts beyond tasks.
pub const RULE_MARK: u32 = 0x4000_0000;
pub const WARN_MARK: u32 = 0x2000_0000;

/// The common stores and what the leader has done with them.
#[derive(Clone, Debug)]
pub struct Treasury {
    pub account: Account,
    /// Hired and not yet paid: (task, hand, wage).
    pub owed: Vec<(u32, PersonId, u32)>,
    /// Every use of a power: (day, power).
    pub uses: Vec<(u32, Power)>,
    /// Rules in force, with the day they were posted.
    pub rules: Vec<(u32, RuleKind)>,
    /// Every decree of the leader, with its day (packet 6S8 reads the hires and orders).
    pub decrees: Vec<(u32, Decree)>,
}

fn rule_text(k: RuleKind) -> &'static str {
    match k {
        RuleKind::NoNightWandering => "Rule: no wandering the streets at night",
        RuleKind::NoBrawling => "Rule: no brawling in the square",
    }
}

impl Treasury {
    /// The common stores are the account of a reserved place that is not a real one, so that the
    /// takings of an inn or a shop (accounts of real places) never count as common coins.
    pub fn new() -> Treasury {
        Treasury { account: Account::Place(COMMON),  owed: Vec::new(), uses: Vec::new(), rules: Vec::new(), decrees: Vec::new() }
    }

    /// Coins in the stores.
    pub fn coins(&self, life: &Life) -> u32 {
        life.living().map_or(0, |l| l.ledger.coins(self.account))
    }

    /// Coins in the stores that no wage is owed from.
    pub fn free(&self, life: &Life) -> u32 {
        self.coins(life).saturating_sub(self.owed.iter().map(|o| o.2).sum())
    }

    /// How many times a power was used.
    pub fn used(&self, p: Power) -> usize {
        self.uses.iter().filter(|u| u.1 == p).count()
    }

    fn note(board: &mut Board, mark: u32, text: String, who: PersonId, day: u32) {
        let id = board.next;
        board.next += 1;
        board.notes.push(Note { id, section: Section::News, source: Source::Warning(mark), claim: None, text, read: false, author: Some(who), backers: Vec::new(), reward: 0, day });
    }

    /// One morning of the leader's economy. `done` are the tasks the world reports done (a hired
    /// hand is paid from the stores for each). Returns nothing; read `uses` and the ledger.
    pub fn day(&mut self, lead: &mut Leadership, life: &mut Life, soc: &mut Society, board: &mut Board, day: u32, done: &[u32]) {
        life.one_purse(soc);
        let who = lead.leader.who;
        let n = soc.goods.len() as u32;
        // Tax: a share of every purse, rounded to the nearest coin.
        let pct = u32::from(lead.leader.tax);
        if pct > 0 {
            if let Some(l) = life.living_mut() {
                for i in (0..n).filter(|&i| PersonId(i) != who) {
                    let a = Account::Person(PersonId(i));
                    let due = (l.ledger.coins(a) * pct + 50) / 100;
                    if due > 0 {
                        let _ = l.ledger.pay(a, self.account, due, WHY_TAX);
                    }
                }
            }
        }
        // Wages for what is done.
        for &t in done {
            let Some(k) = self.owed.iter().position(|o| o.0 == t) else { continue };
            let (_, hand, wage) = self.owed[k];
            let paid = life.living_mut().is_some_and(|l| l.ledger.pay(self.account, Account::Person(hand), wage, WHY_WAGE).is_ok());
            // A wage the stores cannot pay stays owed and the task stays taken.
            if paid {
                self.owed.remove(k);
                lead.leader.complete(t);
            }
        }
        // Tasks, then the other powers.
        let free = self.free(life);
        for a in lead.step(board, day, free) {
            if let Act::Publish(id) = a {
                self.uses.push((day, Power::Post));
                let deed = lead.leader.task(id).map(|t| t.deed);
                self.uses.push((day, if deed == Some(Deed::Repair) { Power::Repair } else { Power::Task }));
            }
        }
        let hands: Vec<PersonId> = (0..n).map(PersonId).filter(|&p| p != who).collect();
        for d in lead.leader.govern(day, self.free(life), &hands) {
            self.decrees.push((day, d));
            match d {
                Decree::Tax(_) => self.uses.push((day, Power::Tax)),
                Decree::Store(c) => {
                    if let Some(l) = life.living_mut() {
                        let a = Account::Person(who);
                        let c = c.min(l.ledger.coins(a) / 2);
                        if c > 0 && l.ledger.pay(a, self.account, c, WHY_STORE).is_ok() {
                            self.uses.push((day, Power::Store));
                        }
                    }
                }
                Decree::Hire { task, who: hand, wage } => {
                    self.owed.push((task, hand, wage));
                    self.uses.push((day, Power::Hire));
                }
                Decree::Order { .. } => self.uses.push((day, Power::Order)),
                Decree::Rule(k) => {
                    self.rules.push((day, k));
                    Self::note(board, RULE_MARK | self.rules.len() as u32, rule_text(k).to_string(), who, day);
                    self.uses.push((day, Power::Rule));
                    self.uses.push((day, Power::Post));
                }
                Decree::Warn(m) => {
                    Self::note(board, WARN_MARK | m as u32, format!("The leader warns: {} is in want", m.word()), who, day);
                    self.uses.push((day, Power::Warn));
                    self.uses.push((day, Power::Post));
                }
                Decree::Delegate { .. } => self.uses.push((day, Power::Delegate)),
            }
        }
        life.one_purse(soc);
    }
}

#[cfg(test)]
mod retry_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::Entry;
    use crate::purse::{WHY_GAINED, WHY_LOST};
    use kernel::Unit;
    use overmind::leader::Character;
    use overmind::picture::Measure;
    use overmind::picture::Report;
    use overmind::Persona;
    use sim::Sim;
    use world::{Evidence, Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    /// 100 days of reports from villagers: each ten-day window one measure runs low for six days
    /// (very low at first), then recovers; in every second window another is low with it. Hired tasks are reported done a day after the hire.
    fn run(seed: u64) -> (Treasury, Life) {
        let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
        let mut board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        let mut lead = Leadership::new(&soc, Character::from_neuroticism(60)).unwrap();
        let mut tr = Treasury::new();
        let mut done: Vec<u32> = Vec::new();
        let mut hired_on: Vec<(u32, u32)> = Vec::new();
        for day in 0..100u32 {
            let m = Measure::ALL[((day / 10) as usize + seed as usize) % 5];
            let phase = day % 10;
            for x in Measure::ALL {
                let v = if (x == m || (x == Measure::ALL[(m as usize + 2) % 5] && day % 20 >= 10)) && phase < 6 { if phase < 3 { 5 } else { 25 } } else { 85 };
                lead.report(Report { measure: x, value: v, evidence: Evidence::Told, day });
            }
            tr.day(&mut lead, &mut life, &mut soc, &mut board, day, &done);
            done.clear();
            for o in &tr.owed {
                if !hired_on.iter().any(|h| h.0 == o.0) {
                    hired_on.push((o.0, day));
                }
            }
            done.extend(hired_on.iter().filter(|h| h.1 < day && tr.owed.iter().any(|o| o.0 == h.0)).map(|h| h.0));
        }
        (tr, life)
    }

    #[test]
    fn every_power_is_used_in_100_days_on_five_seeds_and_the_ledger_holds() {
        for seed in 1..=5u64 {
            let (tr, life) = run(seed);
            for p in Power::ALL {
                assert!(tr.used(p) > 0, "seed {seed}: {p:?} never used; uses {:?}", tr.uses.iter().map(|u| u.1).collect::<Vec<_>>());
            }
            let l = life.living().unwrap();
            let b = l.ledger.balance(&l.things);
            assert_eq!(b.coins_total, b.coins_declared, "seed {seed}: coins conserved");
            assert!(!l.ledger.entries().iter().any(|e| matches!(e, Entry::Mint { why, .. } | Entry::Sink { why, .. } if *why == WHY_GAINED || *why == WHY_LOST)), "seed {seed}: no unmatched entry");
            let taxed: u32 = l.ledger.entries().iter().map(|e| match e { Entry::Pay { why, coins, .. } if *why == WHY_TAX => *coins, _ => 0 }).sum();
            let wages: u32 = l.ledger.entries().iter().map(|e| match e { Entry::Pay { why, coins, .. } if *why == WHY_WAGE => *coins, _ => 0 }).sum();
            let stored: u32 = l.ledger.entries().iter().map(|e| match e { Entry::Pay { why, coins, .. } if *why == WHY_STORE => *coins, _ => 0 }).sum();
            assert!(taxed > 0 && wages > 0 && stored > 0, "seed {seed}: tax {taxed} wage {wages} store {stored}");
            assert_eq!(l.ledger.coins(tr.account), taxed + stored - wages, "seed {seed}: the stores are what came in less what went out");
        }
    }

    #[test]
    fn nothing_reported_the_stores_stay_empty() {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let mut board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        let mut lead = Leadership::new(&soc, Character::default()).unwrap();
        let mut tr = Treasury::new();
        for day in 0..20 {
            tr.day(&mut lead, &mut life, &mut soc, &mut board, day, &[]);
        }
        assert!(tr.uses.is_empty());
        assert_eq!(tr.coins(&life), 0);
    }

    #[test]
    fn the_common_account_is_no_real_place() {
        for seed in 1..=5u64 {
            let world = genesis::generate(&Params { seed, ..Params::default() });
            assert!(world.places.iter().all(|p| Account::Place(p.id) != Treasury::new().account), "seed {seed}");
        }
    }

    #[test]
    fn a_wage_the_stores_cannot_pay_stays_owed() {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let mut board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        let mut lead = Leadership::new(&soc, Character::default()).unwrap();
        let mut tr = Treasury::new();
        tr.owed.push((1, PersonId(3), 50));
        tr.day(&mut lead, &mut life, &mut soc, &mut board, 0, &[1]);
        assert_eq!(tr.owed, vec![(1, PersonId(3), 50)], "empty stores: still owed");
        life.living_mut().unwrap().ledger.mint(tr.account, 50, WHY_STORE);
        tr.day(&mut lead, &mut life, &mut soc, &mut board, 1, &[1]);
        assert!(tr.owed.is_empty());
    }

    /// The stores, a hand and a leader of a fresh town, for the tests of the wage.
    fn town_of_wages() -> (Treasury, Leadership, Life, Society, Board) {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        let lead = Leadership::new(&soc, Character::default()).unwrap();
        (Treasury::new(), lead, life, soc, board)
    }

    fn wages(life: &Life, hand: PersonId) -> Vec<u32> {
        life.living().unwrap().ledger.entries().iter()
            .filter_map(|e| match e { Entry::Pay { to, why, coins, .. } if *why == WHY_WAGE && *to == Account::Person(hand) => Some(*coins), _ => None })
            .collect()
    }

    /// Card B01D: a task listed twice as done in one morning, and again on the next, is paid once: the wage leaves `owed` with
    /// the first payment and nothing is owed to pay a second time.
    #[test]
    fn a_task_listed_as_done_again_is_paid_once() {
        let (mut tr, mut lead, mut life, mut soc, mut board) = town_of_wages();
        let hand = PersonId(3);
        tr.owed.push((1, hand, 50));
        life.living_mut().unwrap().ledger.mint(tr.account, 200, WHY_STORE);
        tr.day(&mut lead, &mut life, &mut soc, &mut board, 0, &[1, 1]);
        tr.day(&mut lead, &mut life, &mut soc, &mut board, 1, &[1]);
        assert_eq!(wages(&life, hand), vec![50], "one wage, of the owed amount");
        assert!(tr.owed.is_empty());
    }

    /// Card B01D: a wage the stores cannot pay in full pays nothing and takes nothing: no entry, the stores keep what they hold,
    /// the hand has no part of it, and the debt stays whole until the stores can pay it; then it is paid in one piece.
    #[test]
    fn a_wage_the_stores_cannot_cover_leaves_no_partial_payment() {
        let (mut tr, mut lead, mut life, mut soc, mut board) = town_of_wages();
        let hand = PersonId(3);
        tr.owed.push((1, hand, 50));
        life.living_mut().unwrap().ledger.mint(tr.account, 30, WHY_STORE);
        let (entries, stores, hands) = { let l = life.living().unwrap(); (l.ledger.entries().len(), l.ledger.coins(tr.account), l.ledger.coins(Account::Person(hand))) };
        tr.day(&mut lead, &mut life, &mut soc, &mut board, 0, &[1]);
        let l = life.living().unwrap();
        assert!(wages(&life, hand).is_empty(), "no part of the wage was paid");
        assert_eq!(tr.owed, vec![(1, hand, 50)], "the debt is whole");
        assert_eq!(l.ledger.coins(Account::Person(hand)), hands, "the hand's coins did not move");
        assert!(l.ledger.coins(tr.account) <= stores && l.ledger.entries().len() >= entries, "only other powers may have touched the stores");
        l.reconcile().unwrap();
        life.living_mut().unwrap().ledger.mint(tr.account, 100, WHY_STORE);
        tr.day(&mut lead, &mut life, &mut soc, &mut board, 1, &[1]);
        assert_eq!(wages(&life, hand), vec![50], "paid whole, once");
        assert!(tr.owed.is_empty());
    }
}
