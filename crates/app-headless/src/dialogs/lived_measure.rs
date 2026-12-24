//! A measure, not a check: what sixty unseen days make of the game's town, on ten seeds. Run by name with
//! `--ignored --nocapture`; `LIVED_SEED` keeps one seed.

use std::collections::{BTreeMap, BTreeSet};

use kernel::PersonId;

const DAYS: u32 = 60;

/// Mean liking over every ordered pair of residents, the pairs at odds and the close pairs.
fn bonds(town: &crate::Town, folk: u32) -> (f64, u32, u32) {
    let liking = |a, b| i32::from(town.soc.minds.relation(PersonId(a), PersonId(b)).liking);
    let (mut sum, mut n, mut odds, mut close) = (0, 0, 0, 0);
    for a in 0..folk {
        for b in a + 1..folk {
            let (x, y) = (liking(a, b), liking(b, a));
            sum += x + y;
            n += 2;
            odds += u32::from(x.min(y) < -20);
            close += u32::from(x.min(y) > 40);
        }
    }
    (f64::from(sum) / f64::from(n), odds, close)
}

#[test]
#[ignore = "a measure of ten towns"]
fn sixty_days_of_the_games_town() {
    const KINDS: [&str; 13] = ["theft", "mislaid", "insult", "beast", "mishap", "noise", "gift", "aid", "back", "ill", "tool", "paid", "seen"];
    println!("seed {} | named% doers victims top% | liking start end odds close | claims told", KINDS.join(" "));
    let only: Option<u64> = std::env::var("LIVED_SEED").ok().and_then(|s| s.parse().ok());
    for seed in only.map_or(1..=10, |s| s..=s) {
        let mut town = super::build_town("full", seed, true, DAYS, None).expect("the town");
        let folk = town.sim.world().people.len() as u32;
        let start = bonds(&town, folk);
        let mut tally = crate::Tally::default();
        town.live_unseen(DAYS, &mut tally).expect("sixty days");
        let end = bonds(&town, folk);
        let mut kinds = [0u32; 13];
        let (mut all, mut named) = (0, 0);
        let (mut doers, mut victims) = (BTreeSet::new(), BTreeSet::new());
        let mut wrongs: BTreeMap<String, u32> = BTreeMap::new();
        for (key, n) in town.life.usage().with_prefix("deed ") {
            let mut part = key.split('|');
            let (Some(text), Some(who), Some(doer), Some(to)) = (part.next(), part.next(), part.next(), part.next()) else { continue };
            let kind = match text {
                t if t.starts_with("theft") => 0,
                "mislaid" => 1,
                "insult temper" => 2,
                "fright beast" => 3,
                "fright mishap" => 4,
                "fright noise" => 5,
                "gift" => 6,
                "aid" => 7,
                "gives back" => 8,
                "ill" => 9,
                "tool broke" => 10,
                "debt paid" => 11,
                _ => continue,
            };
            kinds[kind] += n;
            all += n;
            if doer != "-" || to != "-" {
                named += n;
            }
            if doer != "-" {
                doers.insert(doer.to_string());
            }
            if to != "-" {
                victims.insert(to.to_string());
            }
            // The wrongs: a theft and an insult, by the one who did it.
            if kind == 0 || kind == 2 {
                *wrongs.entry(who.to_string()).or_default() += n;
            }
        }
        kinds[12] = town.life.usage().get("theft seen");
        let total: u32 = wrongs.values().sum();
        let top = wrongs.values().copied().max().unwrap_or(0);
        let held: usize = (0..folk).map(|p| town.soc.minds.held_of(PersonId(p)).len()).sum();
        let told: usize = (0..folk).map(|p| town.soc.minds.held_of(PersonId(p)).iter().filter(|h| h.teller.is_some_and(|t| t.0 < folk)).count()).sum();
        println!(
            "{seed} {} | {} {} {} {} | {:.1} {:.1} {} {} | {} {}",
            kinds.map(|k| k.to_string()).join(" "),
            named * 100 / all.max(1),
            doers.len(),
            victims.len(),
            top * 100 / total.max(1),
            start.0,
            end.0,
            end.1,
            end.2,
            held / folk as usize,
            told / folk as usize,
        );
    }
}
