//! Wounds close hour by hour (decision 389; the rules are in `overmind::wounds`).
use crate::{Ctx, Life};
use kernel::{GameTime, PersonId};
use overmind::wounds::Care;
use world::Activity;

/// Hunger from which a wound closes more slowly.
const HUNGRY: u8 = 60;

impl Life {
    /// Lets every whole hour that has come pass over the wounded. A resident under a roof has the worst open wound
    /// dressed; the player, who has no body in the simulation, rests at night.
    pub(crate) fn heal_hours(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        if now < self.heal_next {
            return;
        }
        let hours = 1 + now.since(self.heal_next) / GameTime::HOUR;
        self.heal_next = self.heal_next.plus(hours * GameTime::HOUR);
        for i in 0..cx.soc.wounds.len() {
            if cx.soc.wounds[i].open.is_empty() {
                continue;
            }
            let who = PersonId(i as u32);
            let care = match cx.sim.bodies().get(i) {
                Some(b) => {
                    if b.inside().is_some() {
                        cx.soc.wounds[i].dress();
                    }
                    let hungry = self.living.as_ref().is_some_and(|l| l.is_resident(who) && l.hunger(who) >= HUNGRY);
                    Care { resting: b.activity == Activity::Sleep, working: b.activity == Activity::Work, hungry }
                }
                None => Care { resting: !(6..22).contains(&now.hour()), ..Care::default() },
            };
            for _ in 0..hours {
                cx.soc.hour_of_healing(who, care);
            }
        }
    }
}
