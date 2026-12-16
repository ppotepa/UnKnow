//! A council in the town (packet 8S1, experiment E-03): the members of `overmind::council` act
//! through one `Leadership` whose leader has the median character, so the treasury, board and
//! ledger work as for one leader. Off unless a caller makes a `TownCouncil`; no run does, so no
//! hash moves. The tests set one leader, a highly neurotic leader and councils side by side on the
//! same scripted reports and print what each did (`cargo test -p town council -- --nocapture`).

use crate::leader::Leadership;
use overmind::council::Council;
use overmind::leader::Character;
use overmind::picture::Report;
use overmind::Society;

#[derive(Clone, Debug)]
pub struct TownCouncil {
    pub council: Council,
    pub lead: Leadership,
}

impl TownCouncil {
    /// A council of the town's office holder and the next `characters.len() - 1` people, one
    /// character each. `None` if the town has no office holder or no character is given.
    pub fn new(soc: &Society, characters: &[Character]) -> Option<TownCouncil> {
        let first = soc.office()?;
        let n = soc.goods.len() as u32;
        let members: Vec<_> = characters.iter().enumerate().map(|(i, &c)| (kernel::PersonId((first.0 + i as u32) % n.max(1)), c)).collect();
        let council = Council::new(members)?;
        let mut lead = Leadership::new(soc, council.chair.character)?;
        lead.leader = council.chair.clone();
        Some(TownCouncil { council, lead })
    }

    /// A report reaches the council (and so its chair).
    pub fn report(&mut self, r: Report) {
        self.council.hear(r);
        self.lead.report(r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::ledger::Entry;
    use crate::purse::{WHY_GAINED, WHY_LOST};
    use crate::treasury::Treasury;
    use crate::Life;
    use kernel::Unit;
    use overmind::picture::Measure;
    use overmind::Persona;
    use sim::Sim;
    use world::{Evidence, Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    struct Out {
        tasks: usize,
        uses: usize,
        stores: u32,
        wages: u32,
        low_days: usize,
    }

    /// 100 days of the scripted reports of the treasury test, under a leader or a council of the
    /// given neuroticisms. `low_days` counts the days a need was believed below 40 with no live task.
    fn run(seed: u64, neuro: &[u8]) -> Out {
        let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
        let mut board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        let chars: Vec<Character> = neuro.iter().map(|&n| Character::from_neuroticism(n)).collect();
        let mut tc = TownCouncil::new(&soc, &chars).unwrap();
        let mut tr = Treasury::new();
        let mut done: Vec<u32> = Vec::new();
        let mut hired_on: Vec<(u32, u32)> = Vec::new();
        let mut low_days = 0;
        for day in 0..100u32 {
            let m = Measure::ALL[((day / 10) as usize + seed as usize) % 5];
            let phase = day % 10;
            for x in Measure::ALL {
                let v = if (x == m || (x == Measure::ALL[(m as usize + 2) % 5] && day % 20 >= 10)) && phase < 6 { if phase < 3 { 5 } else { 25 } } else { 85 };
                tc.report(Report { measure: x, value: v, evidence: Evidence::Told, day });
            }
            tr.day(&mut tc.lead, &mut life, &mut soc, &mut board, day, &done);
            let believed = tc.lead.leader.picture().believed(day);
            low_days += Measure::ALL.iter().filter(|&&x| believed.get(x).is_some_and(|b| b.value < 40) && !tc.lead.leader.tasks().iter().any(|t| t.live() && t.cause.measure == x)).count();
            done.clear();
            for o in &tr.owed {
                if !hired_on.iter().any(|h| h.0 == o.0) {
                    hired_on.push((o.0, day));
                }
            }
            done.extend(hired_on.iter().filter(|h| h.1 < day && tr.owed.iter().any(|o| o.0 == h.0)).map(|h| h.0));
        }
        let l = life.living().unwrap();
        let b = l.ledger.balance(&l.things);
        assert_eq!(b.coins_total, b.coins_declared, "seed {seed}: coins conserved");
        assert!(!l.ledger.entries().iter().any(|e| matches!(e, Entry::Mint { why, .. } | Entry::Sink { why, .. } if *why == WHY_GAINED || *why == WHY_LOST)));
        let wages = l.ledger.entries().iter().map(|e| match e { Entry::Pay { why, coins, .. } if *why == crate::treasury::WHY_WAGE => *coins, _ => 0 }).sum();
        Out { tasks: tc.lead.leader.tasks().len(), uses: tr.uses.len(), stores: tr.coins(&life), wages, low_days }
    }

    #[test]
    fn a_council_of_one_is_that_leader_to_the_coin() {
        for seed in 1..=3u64 {
            let (a, b) = (run(seed, &[60]), run(seed, &[60, 60, 60]));
            assert_eq!((a.tasks, a.uses, a.stores, a.wages), (b.tasks, b.uses, b.stores, b.wages), "seed {seed}");
        }
    }

    #[test]
    fn a_council_is_deterministic_and_acts() {
        let a = run(2, &[10, 30, 60, 80, 100]);
        let b = run(2, &[10, 30, 60, 80, 100]);
        assert_eq!((a.tasks, a.uses, a.stores, a.wages), (b.tasks, b.uses, b.stores, b.wages));
        assert!(a.tasks > 0 && a.uses > 0);
    }

    #[test]
    fn one_leader_a_neurotic_leader_and_councils_compared() {
        let cases: [(&str, &[u8]); 5] = [
            ("one leader n60", &[60]),
            ("one leader n100", &[100]),
            ("one leader n10", &[10]),
            ("council 10 30 60 80 100", &[10, 30, 60, 80, 100]),
            ("council 10 20 30 90 100", &[10, 20, 30, 90, 100]),
        ];
        for seed in 1..=3u64 {
            for (name, n) in cases {
                let o = run(seed, n);
                println!("seed {seed} {name}: tasks {} uses {} stores {} wages {} unanswered-need-days {}", o.tasks, o.uses, o.stores, o.wages, o.low_days);
            }
        }
        // A council of mixed minds sits between its calmest and most nervous members.
        for seed in 1..=3u64 {
            let (calm, nerv, mix) = (run(seed, &[10]), run(seed, &[100]), run(seed, &[10, 30, 60, 80, 100]));
            assert!(mix.tasks >= calm.tasks.min(nerv.tasks) && mix.tasks <= calm.tasks.max(nerv.tasks), "seed {seed}");
        }
    }
}
