//! One paid hour of work covering an absent farm hand's next morning count.

use kernel::{GameTime, Hash64, PersonId, PlaceId};
use overmind::Society;
use sim::Sim;
use world::{Activity, PlaceKind};

const WAGE: u32 = 10;

/// A funded farm absence and its next 07:00 production slot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Job {
    /// Regular farm hand who is away.
    pub worker: PersonId,
    /// The farm and the work the substitute covers.
    pub work: PlaceId,
    /// Non-avoiding co-worker who funds the wage.
    pub payer: PersonId,
    pub wage: u32,
    /// Next 07:00 farm count.
    pub due: GameTime,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Trial {
    job: Job,
    substitute: PersonId,
    started: GameTime,
    completed: bool,
}

/// At most one live or completed trial per scenario.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Shift {
    trial: Option<Trial>,
    spent: bool,
}

impl Shift {
    /// Finds the first funded, uncovered absence lasting through next morning.
    pub fn vacancy(&self, sim: &Sim, soc: &Society) -> Option<Job> {
        if self.spent || self.trial.is_some() {
            return None;
        }
        let now = sim.now();
        let due = next_seven(now)?;
        let world = sim.world();
        world.lair?;
        for farm in &world.places {
            if farm.kind != PlaceKind::Farm {
                continue;
            }
            for worker in &world.people {
                if worker.work != farm.id
                    || !worker
                        .routine
                        .iter()
                        .any(|s| s.activity == Activity::Work && s.place == farm.id)
                    || !sim.avoids_on(worker.id, farm.id, now.day())
                    || !sim.avoids_on(worker.id, farm.id, due.day())
                    || sim.farm_covered(worker.id, farm.id, due.day())
                {
                    continue;
                }
                let payer = world.people.iter().find(|p| {
                    p.id != worker.id
                        && p.work == farm.id
                        && !sim.avoids_on(p.id, farm.id, now.day())
                        && !sim.avoids_on(p.id, farm.id, due.day())
                        && soc.goods.get(p.id.index()).is_some_and(|g| g.coins >= WAGE)
                });
                if let Some(payer) = payer {
                    return Some(Job {
                        worker: worker.id,
                        work: farm.id,
                        payer: payer.id,
                        wage: WAGE,
                        due,
                    });
                }
            }
        }
        None
    }

    /// Rechecks the vacancy and reserves its wage before the hour starts.
    pub fn begin(&mut self, job: Job, substitute: PersonId, cx: &mut crate::Ctx) -> bool {
        if self.spent || self.trial.is_some() || self.vacancy(cx.sim, cx.soc) != Some(job) {
            return false;
        }
        let people = cx.sim.world().people.len();
        let goods_len = cx.soc.goods.len();
        if substitute == job.worker
            || substitute == job.payer
            || substitute.index() >= goods_len
            || substitute.index() > people
            || (substitute.index() < people
                && cx.sim.avoids_on(substitute, job.work, job.due.day()))
        {
            return false;
        }
        let now = cx.sim.now();
        let finish = now.plus(GameTime::HOUR);
        if finish >= job.due || now >= job.due {
            return false;
        }
        if cx
            .soc
            .goods
            .get(substitute.index())
            .is_none_or(|g| g.coins.checked_add(job.wage).is_none())
        {
            return false;
        }
        // The wage is not taken out now: it moves in one step at `complete`, payer to hand, so the
        // ledger sees one payment (packet 3S10). The payer must be able to pay when it falls due.
        if cx.soc.goods.get(job.payer.index()).is_none_or(|g| g.coins < job.wage) {
            return false;
        }
        self.trial = Some(Trial {
            job,
            substitute,
            started: now,
            completed: false,
        });
        true
    }

    pub fn finish_at(&self) -> Option<GameTime> {
        let trial = self.trial.filter(|t| !t.completed)?;
        Some(trial.started.plus(GameTime::HOUR))
    }

    /// Pays once and records the worker's covered farm count after one hour.
    pub fn complete(&mut self, cx: &mut crate::Ctx) -> Option<(Job, PersonId)> {
        let trial = self.trial.filter(|t| !t.completed)?;
        let now = cx.sim.now();
        let finish = trial.started.plus(GameTime::HOUR);
        if now < finish {
            return None;
        }
        let paid = cx
            .soc
            .goods
            .get(trial.substitute.index())?
            .coins
            .checked_add(trial.job.wage);
        if now >= trial.job.due
            || cx
                .sim
                .farm_covered(trial.job.worker, trial.job.work, trial.job.due.day())
        {
            self.refund(trial, cx);
            return None;
        }
        let Some(paid) = paid else {
            self.refund(trial, cx);
            return None;
        };
        let Some(remaining) = cx.soc.goods.get(trial.job.payer.index()).and_then(|g| g.coins.checked_sub(trial.job.wage)) else {
            self.refund(trial, cx);
            return None;
        };
        // All currency capacity is checked before registering coverage.
        if !cx
            .sim
            .cover_farm(trial.job.worker, trial.job.work, trial.job.due.day())
        {
            self.refund(trial, cx);
            return None;
        }
        cx.soc.goods[trial.job.payer.index()].coins = remaining;
        cx.soc.goods[trial.substitute.index()].coins = paid;
        self.trial = Some(Trial {
            completed: true,
            ..trial
        });
        self.spent = true;
        Some((trial.job, trial.substitute))
    }

    /// The wage was never taken out, so a void trial has nothing to give back.
    fn refund(&mut self, trial: Trial, _cx: &mut crate::Ctx) -> bool {
        self.trial = Some(Trial {
            completed: true,
            ..trial
        });
        self.spent = true;
        true
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        h.u8(self.spent as u8).u8(self.trial.is_some() as u8);
        if let Some(t) = self.trial {
            h.u32(t.job.worker.0)
                .u32(t.job.work.0)
                .u32(t.job.payer.0)
                .u32(t.job.wage)
                .u64(t.job.due.0);
            h.u32(t.substitute.0).u64(t.started.0).u8(t.completed as u8);
        }
    }
}

fn next_seven(now: GameTime) -> Option<GameTime> {
    let day = now.day();
    let today = day
        .checked_mul(GameTime::DAY)?
        .checked_add(7 * GameTime::HOUR)?;
    if now.0 < today {
        Some(GameTime(today))
    } else {
        Some(GameTime(
            day.checked_add(1)?
                .checked_mul(GameTime::DAY)?
                .checked_add(7 * GameTime::HOUR)?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Board, Cause, Life};
    use kernel::Unit;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::{Params, Sheet, Temperament};

    fn setup() -> (Sim, Society, Board, Life, PersonId, PlaceId) {
        let world = genesis::generate(&Params {
            seed: 1,
            size: 44,
            people: 16,
            ..Params::default()
        });
        let half = Unit::HALF;
        let player = Persona {
            sheet: Sheet::new(
                [5; 7],
                [world::Skill::Speak, world::Skill::Read, world::Skill::Charm],
            ),
            temperament: Temperament {
                openness: half,
                discipline: half,
                sociability: half,
                warmth: half,
                neuroticism: half,
            },
        };
        let board = Board::on_square(&world);
        let mut sim = Sim::new(world);
        sim.advance(6 * GameTime::HOUR as u32);
        let mut soc = Society::from_world(sim.world(), player, sim.now());
        let life = Life::new(&sim, &mut soc);
        let worker = sim
            .world()
            .people
            .iter()
            .find(|p| {
                sim.world().place(p.work).kind == PlaceKind::Farm
                    && p.work != p.home
                    && soc.goods[p.id.index()].count(world::items::Item::Bread) > 0
                    && sim.world().people.iter().any(|q| {
                        q.id != p.id && q.work == p.work && soc.goods[q.id.index()].coins >= WAGE
                    })
            })
            .expect("seed 1 has a stocked farm hand")
            .id;
        let farm = sim.world().person(worker).work;
        (sim, soc, board, life, worker, farm)
    }

    fn open_absence<'a>(
        worker: PersonId,
        farm: PlaceId,
        sim: &'a mut Sim,
        soc: &'a mut Society,
        board: &'a mut Board,
        life: &'a mut Life,
    ) {
        let guest = PersonId(sim.world().people.len() as u32);
        let witness = PersonId((worker.0 + 1) % sim.world().people.len() as u32);
        life.open_dispute(
            worker,
            witness,
            guest,
            Cause::Snap,
            &mut crate::Ctx { sim, soc, board },
        )
        .expect("absence");
        assert!(sim.avoids_on(worker, farm, sim.now().day() + 1));
    }

    #[test]
    fn a_real_absence_can_be_packed_once_and_paid_from_escrow() {
        let (mut sim, mut soc, mut board, mut life, worker, farm) = setup();
        open_absence(worker, farm, &mut sim, &mut soc, &mut board, &mut life);
        let mut shift = Shift::default();
        let job = shift.vacancy(&sim, &soc).expect("funded vacancy");
        let payer_before = soc.goods[job.payer.index()].coins;
        let guest = PersonId(sim.world().people.len() as u32);
        let mut cx = crate::Ctx {
            sim: &mut sim,
            soc: &mut soc,
            board: &mut board,
        };
        assert!(shift.begin(job, guest, &mut cx));
        assert_eq!(shift.finish_at(), Some(cx.sim.now().plus(GameTime::HOUR)));
        // The wage moves in one step when the hour is done, not at the start (packet 3S10).
        assert_eq!(cx.soc.goods[job.payer.index()].coins, payer_before);
        cx.sim.advance(GameTime::HOUR as u32);
        assert_eq!(shift.complete(&mut cx), Some((job, guest)));
        assert_eq!(cx.soc.goods[job.payer.index()].coins, payer_before - job.wage);
        assert_eq!(cx.soc.goods[guest.index()].coins, job.wage);
        assert!(cx.sim.farm_covered(worker, farm, job.due.day()));
        assert_eq!(shift.complete(&mut cx), None);
        assert_eq!(cx.soc.goods[guest.index()].coins, job.wage);
        assert!(shift.vacancy(cx.sim, cx.soc).is_none());
    }

    #[test]
    fn a_return_before_start_closes_the_vacancy_but_after_start_does_not_cancel_pay() {
        let (mut sim, mut soc, mut board, mut life, worker, farm) = setup();
        open_absence(worker, farm, &mut sim, &mut soc, &mut board, &mut life);
        let mut shift = Shift::default();
        let job = shift.vacancy(&sim, &soc).unwrap();
        let guest = PersonId(sim.world().people.len() as u32);
        sim.clear_avoidance(worker, farm);
        let mut cx = crate::Ctx {
            sim: &mut sim,
            soc: &mut soc,
            board: &mut board,
        };
        assert!(!shift.begin(job, guest, &mut cx));

        cx.sim.avoid(worker, farm, job.due.day());
        let job = shift.vacancy(cx.sim, cx.soc).unwrap();
        assert!(shift.begin(job, guest, &mut cx));
        cx.sim.clear_avoidance(worker, farm);
        cx.sim.advance(GameTime::HOUR as u32);
        assert_eq!(shift.complete(&mut cx), Some((job, guest)));
    }

    #[test]
    fn an_unfunded_absence_and_a_second_trial_offer_nothing() {
        let (mut sim, mut soc, mut board, mut life, worker, farm) = setup();
        open_absence(worker, farm, &mut sim, &mut soc, &mut board, &mut life);
        for p in &sim.world().people {
            if p.work == farm {
                soc.goods[p.id.index()].coins = 0;
            }
        }
        let shift = Shift::default();
        assert!(shift.vacancy(&sim, &soc).is_none());
    }

    #[test]
    fn recipient_overflow_is_checked_before_reserving_and_refunded_on_completion() {
        let (mut sim, mut soc, mut board, mut life, worker, farm) = setup();
        open_absence(worker, farm, &mut sim, &mut soc, &mut board, &mut life);
        let mut shift = Shift::default();
        let job = shift.vacancy(&sim, &soc).unwrap();
        let guest = PersonId(sim.world().people.len() as u32);
        let payer_before = soc.goods[job.payer.index()].coins;
        soc.goods[guest.index()].coins = u32::MAX;
        let mut cx = crate::Ctx {
            sim: &mut sim,
            soc: &mut soc,
            board: &mut board,
        };
        assert!(!shift.begin(job, guest, &mut cx));
        assert_eq!(cx.soc.goods[job.payer.index()].coins, payer_before);

        cx.soc.goods[guest.index()].coins = 0;
        assert!(shift.begin(job, guest, &mut cx));
        cx.soc.goods[guest.index()].coins = u32::MAX;
        cx.sim.advance(GameTime::HOUR as u32);
        assert_eq!(shift.complete(&mut cx), None);
        assert_eq!(cx.soc.goods[job.payer.index()].coins, payer_before);
        assert!(!cx.sim.farm_covered(worker, farm, job.due.day()));
        assert!(shift.finish_at().is_none());
    }
}
