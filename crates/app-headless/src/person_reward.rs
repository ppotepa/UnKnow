//! `--person-reward` (packet 7S2): the reward of each person for the day before, written beside the
//! town's reward. It reads the town and the day's reports and changes nothing the town decides.

use chronicle::Kind;
use kernel::PersonId;
use overmind::person_reward::{line, person_reward, PersonDay, PersonReward, Traits};
use town::{Act, What};

use crate::Town;

/// What `--person-reward` keeps: the counts of the day so far, for each person.
#[derive(Default)]
pub struct Watch {
    /// Intents formed, intents given up, lines said and errands run since the last morning.
    counts: Vec<[u32; 4]>,
    /// The first five people's rewards of the last morning, as one line for the run's output.
    pub last: Option<String>,
    /// Every reward of the last morning, by person.
    pub rewards: Vec<PersonReward>,
}

impl Watch {
    fn bump(&mut self, who: PersonId, slot: usize) {
        if self.counts.len() <= who.index() {
            self.counts.resize(who.index() + 1, [0; 4]);
        }
        self.counts[who.index()][slot] += 1;
    }
}

impl Town {
    /// Turns the person's reward on (`--person-reward`); call it right after `start`.
    pub fn enable_person_reward(&mut self) {
        self.person = Some(Watch::default());
    }

    /// Counts what the reports say each person did.
    pub(crate) fn tally_person(&mut self, reports: &[town::Report]) {
        let Some(w) = self.person.as_mut() else { return };
        for r in reports {
            match &r.what {
                What::Intent { who, .. } => w.bump(*who, 0),
                What::Told { from, .. } => w.bump(*from, 2),
                What::GroupTold { from, primary: true, .. } => w.bump(*from, 2),
                What::Act(Act::GaveUp { who, .. }) => w.bump(*who, 1),
                What::Act(Act::Seek { who, .. } | Act::Go { who, .. } | Act::Asked { who, .. } | Act::Offered { who, .. } | Act::Back { who, .. } | Act::TakeUp { who, .. } | Act::Accept { who, .. }) => w.bump(*who, 3),
                _ => {}
            }
        }
    }

    /// Each person's reward for the day just ended, one chronicle line each.
    pub(crate) fn person_reward_line(&mut self) {
        let Some(mut w) = self.person.take() else { return };
        let day = self.sim.now().day() as u32;
        let n = self.sim.world().people.len();
        w.counts.resize(n, [0; 4]);
        w.rewards.clear();
        let mut shown = Vec::new();
        for i in 0..n {
            let who = PersonId(i as u32);
            let person = self.sim.world().person(who);
            let traits = Traits {
                sociability: (u32::from(person.temperament.sociability.0) * 100 / 65535) as u8,
                ambition: person.character.ambition,
                neuroticism: (u32::from(person.temperament.neuroticism.0) * 100 / 65535) as u8,
            };
            let needs = self.life.kept_needs().map(|k| {
                let hunger = self.life.living().map_or(0, |l| l.hunger(who));
                k.levels(who, town::pressure(who, &self.sim, &self.soc), hunger, self.life.coins(&self.soc, who))
            });
            let known = (0..n as u32)
                .map(PersonId)
                .filter(|&o| o != who)
                .filter_map(|o| {
                    let r = self.soc.minds.relation(who, o);
                    (r.familiarity >= 20).then_some((r.liking, r.trust))
                })
                .collect();
            let [intents, given_up, lines, errands] = w.counts[i];
            let d = PersonDay {
                health: self.soc.health[i],
                anxiety: (u32::from(self.sim.tension(who).anxiety.0) * 100 / 65535) as u8,
                needs,
                intents,
                given_up,
                known,
                lines,
                errands,
            };
            let r = person_reward(day, &d, traits);
            let name = self.journal.name(who);
            if self.journal.on {
                self.journal.at = self.sim.now();
                self.journal.push(Kind::Snap, None, &line(day, &name, &r), &[]);
            }
            if i < 5 {
                shown.push(format!("{name} {}", r.total));
            }
            w.rewards.push(r);
        }
        w.counts.iter_mut().for_each(|c| *c = [0; 4]);
        w.last = Some(format!("person reward (thousandths): {}", shown.join(", ")));
        self.person = Some(w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Journal;

    fn run(seed: u64, days: u32, on: bool) -> Town {
        let mut town = Town::new(&world::Params { seed, size: 44, people: 16, ..world::Params::default() }, Journal::on("test "), None);
        town.enable_living();
        if on { town.enable_person_reward(); }
        town.run_days(days);
        town
    }

    #[test]
    fn the_reward_of_each_person_is_in_the_chronicle_and_changes_nothing() {
        for seed in 1..=3 {
            let (a, b, bare) = (run(seed, 10, true), run(seed, 10, true), run(seed, 10, false));
            let lines = |t: &Town| t.journal.lines_from(0).iter().filter(|l| l.contains("PREWARD day:")).cloned().collect::<Vec<String>>();
            assert_eq!(lines(&a), lines(&b), "seed {seed}: the same input gives the same lines");
            let n = a.sim.world().people.len();
            assert!(lines(&a).len() >= 9 * n, "one line a person a day: {}", lines(&a).len());
            assert!(lines(&a)[n].contains(" health:") && lines(&a)[n].contains(" needs:") && lines(&a)[n].contains(" | total:"), "{}", lines(&a)[n]);
            assert!(lines(&bare).is_empty());
            assert_eq!(a.hash(), bare.hash(), "seed {seed}: the option does not change the town");
        }
    }

    #[test]
    fn the_rewards_are_in_range_and_people_differ() {
        let town = run(1, 10, true);
        let rewards = &town.person.as_ref().unwrap().rewards;
        assert_eq!(rewards.len(), town.sim.world().people.len());
        assert!(rewards.iter().all(|r| (0..=1000).contains(&r.total)), "{:?}", rewards.iter().map(|r| r.total).collect::<Vec<_>>());
        assert!(rewards.iter().any(|r| r.total != rewards[0].total), "people differ");
    }
}
