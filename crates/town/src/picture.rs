//! The town's true state, computed per day from the simulation, the society and the living
//! world's things and ledger, and the reports the board gives an observer (packet 6S3). The
//! shapes are `overmind::picture`. Read-only: nothing here changes a decision or enters a hash.

use crate::board::{Board, Source};
use crate::ledger::{Account, Entry};
use crate::living::Living;
use crate::Life;
use overmind::picture::{Measure, Picture, Report, State};
use overmind::Society;
use phrase::Notice;
use sim::{Sim, STORES_MAX};
use world::things::Kind;
use world::Evidence;

/// Days of food in the house that count as full security.
const FULL_DAYS: u32 = 7;
/// Stores the board's notice counts for one day.
const STORES_PER_DAY: u16 = 10;

/// Meals (and what becomes them: grain at one half, flour whole) per person per day, times ten.
pub fn food_days_x10(living: &Living, people: usize) -> u32 {
    let (mut meals, mut grain, mut flour) = (0u32, 0u32, 0u32);
    for id in living.things.ids() {
        let Some(t) = living.things.get(id) else { continue };
        match t.kind {
            Kind::Loaf | Kind::Stew => meals += u32::from(t.qty),
            Kind::Grain => grain += u32::from(t.qty),
            Kind::Flour => flour += u32::from(t.qty),
            _ => {}
        }
    }
    (meals + grain / 2 + flour) * 10 / people.max(1) as u32
}

/// Spread of coins, 0 (one holds all) to 100 (all equal): 100 less the Gini measure.
pub fn coin_spread(coins: &[u32]) -> u8 {
    let n = coins.len() as u64;
    let total: u64 = coins.iter().map(|&c| u64::from(c)).sum();
    if n < 2 || total == 0 {
        return 100;
    }
    let mut diff = 0u64;
    for &a in coins {
        for &b in coins {
            diff += u64::from(a.abs_diff(b));
        }
    }
    (100 - (diff * 100 / (2 * n * total)).min(100)) as u8
}

/// The town as it truly is. `ledger_from` is the number of ledger entries seen before today
/// (trade volume counts payments since then). The economy needs the living world; without it
/// food comes from the town's stores and the economy is absent.
pub fn true_state(sim: &Sim, soc: &Society, life: &Life, ledger_from: usize) -> State {
    let n = sim.world().people.len().max(1);
    let mut s = State::default();
    let living = life.living();
    let stock = match living {
        Some(l) => (food_days_x10(l, n) * 100 / (FULL_DAYS * 10)).min(100) as u8,
        None => (u32::from(sim.stores()) * 100 / u32::from(STORES_MAX)) as u8,
    };
    let fed = living.map_or(100, |l| {
        let hungry = sim.world().people.iter().filter(|p| l.hunger(p.id) >= crate::living::HUNGRY).count();
        (100 - hungry * 100 / n) as u8
    });
    s.set(Measure::Food, ((u32::from(stock) + u32::from(fed)) / 2) as u8);
    if let Some(l) = living {
        let coins: Vec<u32> = sim.world().people.iter().map(|p| l.ledger.coins(Account::Person(p.id))).collect();
        let pays = l.ledger.entries().iter().skip(ledger_from).filter(|e| matches!(e, Entry::Pay { .. })).count();
        let volume = (pays * 100 / n).min(100) as u32;
        s.set(Measure::Economy, ((u32::from(coin_spread(&coins)) + volume) / 2) as u8);
    }
    let (mut sum, mut pairs) = (0i64, 0i64);
    for a in 0..n as u32 {
        for b in 0..n as u32 {
            if a != b {
                sum += i64::from(soc.minds.relation(kernel::PersonId(a), kernel::PersonId(b)).trust);
                pairs += 1;
            }
        }
    }
    if pairs > 0 {
        s.set(Measure::Trust, ((sum / pairs + 100) / 2) as u8);
    }
    let mood = sim.mood();
    s.set(Measure::Safety, 100 - (u32::from(mood.anxiety.0) * 100 / 65535) as u8);
    let health = soc.health.iter().map(|&h| u32::from(h)).sum::<u32>() / soc.health.len().max(1) as u32;
    let calm = 100 - u32::from(mood.level().0) * 100 / 65535;
    s.set(Measure::Wellbeing, ((health + calm) / 2) as u8);
    s
}

/// What an observer who reads the board learns of the town: the stores notice tells of food, a
/// quiet day or the day's incidents and quarrels tell of safety. Nothing else reaches them here,
/// so a shortage in the homes that no notice shows is not in their picture.
pub fn board_reports(board: &Board, day: u32) -> Vec<Report> {
    let mut out = Vec::new();
    let mut troubles = 0u32;
    let mut quiet = false;
    for n in board.notes.iter().filter(|n| n.day + 1 >= day) {
        if let Source::Town(notice) = &n.source {
            match notice {
                &Notice::Stores { days } => {
                    let d = u32::from(days).min(u32::from(STORES_MAX / STORES_PER_DAY));
                    out.push(Report { measure: Measure::Food, value: (d * 100 / FULL_DAYS).min(100) as u8, evidence: Evidence::Told, day: n.day });
                }
                Notice::Quiet { .. } => quiet = true,
                Notice::Quarrel { .. } | Notice::Fact(_) => troubles += 1,
                _ => {}
            }
        }
    }
    if quiet || troubles > 0 {
        let value = if quiet { 90 } else { 90u32.saturating_sub(15 * troubles) as u8 };
        out.push(Report { measure: Measure::Safety, value, evidence: Evidence::Told, day });
    }
    out
}

/// The observer's picture after reading the board today.
pub fn read_board(picture: &mut Picture, board: &Board, day: u32) {
    for r in board_reports(board, day) {
        // A told shortage of the same day (`Chain::reports`) stays: the board's milder notice does not take its place.
        if !picture.holds_worse(&r) {
            picture.take(r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coins_spread_is_full_when_equal_and_empty_when_one_holds_all() {
        assert_eq!(coin_spread(&[5, 5, 5, 5]), 100);
        assert_eq!(coin_spread(&[0, 0, 0, 40]), 25);
        assert_eq!(coin_spread(&[]), 100);
    }
}

#[cfg(test)]
mod town_tests {
    use super::*;
    use crate::board::{Note, Section};
    use crate::living::Without;
    use crate::{Board, Life};
    use kernel::Unit;
    use overmind::picture::{gap, Gap};
    use overmind::Persona;
    use world::{Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    /// A hand-built town of 16, furnished, with nothing yet happened.
    fn built() -> (Sim, Society, Life, Board) {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        (sim, soc, life, board)
    }

    fn note(day: u32, notice: Notice) -> Note {
        Note { id: day, section: Section::News, source: Source::Town(notice), claim: None, text: String::new(), read: false, author: None, backers: Vec::new(), reward: 0, day }
    }

    #[test]
    fn the_true_state_of_a_hand_built_town() {
        let (sim, soc, life, _) = built();
        let s = true_state(&sim, &soc, &life, 0);
        for m in Measure::ALL {
            assert!(s.get(m).is_some_and(|v| v <= 100), "{m:?} {s:?}");
        }
        assert!(s.get(Measure::Trust).is_some_and(|t| t > 0 && t < 100), "a fresh town trusts a little: {s:?}");
        assert_eq!(s.get(Measure::Safety), Some(100 - (u32::from(sim.mood().anxiety.0) * 100 / 65535) as u8));
        assert_eq!(s.get(Measure::Wellbeing).map(|v| v > 50), Some(true), "a fresh town is well");
        assert_eq!(s, true_state(&sim, &soc, &life, 0), "the same twice");
    }

    #[test]
    fn a_hidden_shortage_is_absent_from_the_leaders_picture() {
        let (sim, soc, mut life, mut board) = built();
        let full = true_state(&sim, &soc, &life, 0).get(Measure::Food).unwrap();
        life.living_mut().unwrap().without(Without::Food);
        let empty = true_state(&sim, &soc, &life, 0).get(Measure::Food).unwrap();
        assert!(empty < full, "the shortage is true: {empty} against {full}");
        // Nobody reported it and the board is silent about food.
        let mut picture = Picture::new();
        read_board(&mut picture, &board, 0);
        let believed = picture.believed(0);
        assert_eq!(believed.get(Measure::Food), None, "the hidden shortage is absent");
        assert_eq!(gap(Some(empty), None), Gap::Blind);
        // The board's stores notice says all is well while the homes are bare: the picture is wrong, not empty.
        board.notes.push(note(0, Notice::Stores { days: 14 }));
        read_board(&mut picture, &board, 0);
        let believed = picture.believed(0);
        assert_eq!(believed.get(Measure::Food).map(|b| b.value), Some(100));
        assert!(matches!(gap(Some(empty), Some(100)), Gap::Off(d) if d > 20), "{full} {empty}");
    }
}
