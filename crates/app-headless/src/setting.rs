//! The prototype town as a named setting (packet 7S6, docs/overmind.md#measured-state): what the generator
//! makes at day 0 for 32 people, on seeds 1 to 5. Measured, not tuned: genesis is not changed here,
//! so the figures are what the generator gives for the brief's people count.
//!
//! - families: the households, one home place each (the generator has no family field);
//! - trades: the distinct trade words of the people;
//! - buildings: the places people go inside (`indoor`), of all places;
//! - resources: the goods kinds people eat, make things from and hold at day 0, plus the tools.

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use world::things::Kind;
    use world::Params;

    use crate::journal::Journal;
    use crate::Town;

    /// The counts of one seed's town at day 0.
    #[derive(Debug, PartialEq, Eq)]
    struct Setting {
        people: usize,
        families: usize,
        trades: usize,
        buildings: usize,
        places: usize,
        goods: usize,
        tools: usize,
    }

    const GOODS: [Kind; 7] = [Kind::Loaf, Kind::Stew, Kind::Grain, Kind::Flour, Kind::Seed, Kind::Wood, Kind::Plank];
    const TOOLS: [Kind; 4] = [Kind::Axe, Kind::Saw, Kind::Hammer, Kind::Spade];

    fn setting(seed: u64) -> Setting {
        let params = Params { seed, people: 32, ..Params::default() };
        let mut town = Town::new(&params, Journal::off(), None);
        town.enable_living();
        let world = town.sim.world();
        let homes: BTreeSet<_> = world.people.iter().map(|p| p.home).collect();
        let trades: BTreeSet<&str> = world.people.iter().map(|p| p.trade.as_str()).collect();
        let living = town.life.living().expect("the living world is on");
        let present = |kinds: &[Kind]| kinds.iter().filter(|k| living.things.total(**k) > 0).count();
        Setting {
            people: world.people.len(),
            families: homes.len(),
            trades: trades.len(),
            buildings: world.places.iter().filter(|p| p.indoor).count(),
            places: world.places.len(),
            goods: present(&GOODS),
            tools: present(&TOOLS),
        }
    }

    /// The detail behind the counts: the trade words, the place kinds and the goods held at day 0.
    fn detail(seed: u64) {
        let params = Params { seed, people: 32, ..Params::default() };
        let mut town = Town::new(&params, Journal::off(), None);
        town.enable_living();
        let world = town.sim.world();
        let mut trades: Vec<&str> = world.people.iter().map(|p| p.trade.as_str()).collect();
        trades.sort_unstable();
        trades.dedup();
        let mut kinds: Vec<String> = Vec::new();
        for place in &world.places {
            let k = format!("{:?}", place.kind);
            match kinds.iter_mut().find(|s| s.starts_with(&format!("{k}="))) {
                Some(s) => {
                    let n: usize = s.split('=').nth(1).unwrap().parse().unwrap();
                    *s = format!("{k}={}", n + 1);
                }
                None => kinds.push(format!("{k}=1")),
            }
        }
        let living = town.life.living().expect("the living world is on");
        let goods: Vec<String> = GOODS.iter().chain(TOOLS.iter()).map(|k| format!("{k:?}={}", living.things.total(*k))).collect();
        println!("detail seed {seed}: trades {trades:?}");
        println!("detail seed {seed}: places {kinds:?}");
        println!("detail seed {seed}: goods {goods:?}");
    }

    /// Packet 7S6: the setting of seeds 1 to 5 at day 0, as the generator gives it. Prints every
    /// seed's counts and detail (run with `--nocapture` to read them) and asserts each seed's counts.
    #[test]
    fn the_setting_of_seeds_one_to_five_counts_what_the_generator_makes() {
        let expected = [
            (1, Setting { people: 32, families: 17, trades: 11, buildings: 22, places: 26, goods: 5, tools: 4 }),
            (2, Setting { people: 32, families: 18, trades: 12, buildings: 23, places: 27, goods: 5, tools: 4 }),
            (3, Setting { people: 32, families: 14, trades: 13, buildings: 19, places: 23, goods: 5, tools: 4 }),
            (4, Setting { people: 32, families: 13, trades: 13, buildings: 18, places: 24, goods: 5, tools: 4 }),
            (5, Setting { people: 32, families: 17, trades: 12, buildings: 22, places: 26, goods: 5, tools: 4 }),
        ];
        for (seed, want) in expected {
            println!("setting seed {seed}: {:?}", setting(seed));
            detail(seed);
            assert_eq!(setting(seed), want, "seed {seed}");
        }
    }
}
