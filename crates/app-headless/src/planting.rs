//! The beliefs `--plant-rumour` and `--plant-false` give a person (moved out of `main.rs`).

use super::*;

/// Gives a person one belief, as hearsay (a rumour: an incident of code 1 at the first place, on the day) or as told
/// with high confidence (false: the person after them feels contempt for the one after that, which no deed bears out).
/// The belief `--plant-rumour` (a rumour) or `--plant-false` (a false belief) gives person `who` on `day`.
fn planted_claim(who: u32, rumour: bool, day: u32, n: u32) -> know::claim::Claim {
    use know::claim::build::{feels, incident};
    if rumour {
        incident(1, kernel::PlaceId(0), day)
    } else {
        feels(kernel::PersonId((who + 1) % n), world::Feeling::Contempt, kernel::PersonId((who + 2) % n))
    }
}

pub(crate) fn plant(town: &mut Town, who: u32, rumour: bool, day: u32) {
    let n = town.sim.world().people.len() as u32;
    if n == 0 { return; }
    let now = town.sim.now();
    let held = if rumour {
        know::Held::own(planted_claim(who, true, day, n), world::Evidence::Hearsay, Unit::from_percent(50), now)
    } else {
        know::Held::own(planted_claim(who, false, day, n), world::Evidence::Told, Unit::from_percent(90), now)
    };
    town.soc.minds.learn_held(kernel::PersonId(who % n), held);
}

/// How many people hold the planted belief (read-only; a line of the day under `--plant-rumour` and `--plant-false`).
pub(crate) fn planted_holders(town: &Town, who: u32, rumour: bool, planted_day: u32) -> usize {
    let n = town.sim.world().people.len() as u32;
    if n == 0 { return 0; }
    let claim = planted_claim(who, rumour, planted_day, n);
    (0..n).filter(|&p| town.soc.minds.held(kernel::PersonId(p), &claim).is_some()).count()
}
