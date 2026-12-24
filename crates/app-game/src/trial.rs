//! A funded absence can be covered once before the next farm count.
use crate::game::Game;
use kernel::{GameTime, PersonId};
use town::{shift::Job, Ctx};
use world::Activity;

impl Game {
    pub(crate) fn shift_offer(&self) -> Option<Job> {
        let w = self.winter.as_ref()?;
        let now = self.sim.now();
        if !w.clock.open(now) { return None; }
        let job = w.shift.as_ref()?.vacancy(&self.sim, &self.soc)?;
        let finish = now.plus(GameTime::HOUR);
        (finish < job.due && job.due < w.clock.bell).then_some(job)
    }

    pub(crate) fn start_trial(&mut self, job: Job, who: PersonId) -> bool {
        let Some(shift) = self.winter.as_mut().and_then(|s| s.shift.as_mut()) else { return false };
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        if !shift.begin(job, who, &mut cx) { return false; }
        self.winter_note(&format!("SHIFT_BEGIN hand:{} for:{} at:p{} payer:{} wage:{} due:{}",
            who.0, job.worker.0, job.work.0, job.payer.0, job.wage, job.due.0));
        true
    }

    pub(crate) fn pack_sacks(&mut self) {
        let Some(job) = self.shift_offer().filter(|_| self.at_register()) else { return };
        if self.start_trial(job, self.player) {
            self.catch_up_town(GameTime::HOUR as u32);
        }
    }

    /// During a jump the same minute boundaries and due effects apply.
    /// People already at a collection point may take a paid hour on either round.
    pub(crate) fn progress_trial(&mut self) {
        let now = self.sim.now();
        let Some(w) = self.winter.as_mut() else { return };
        let Some(shift) = &mut w.shift else { return };
        if shift.finish_at().is_some_and(|at| now >= at) {
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            if let Some((job, who)) = shift.complete(&mut cx) {
                self.life.one_purse_because(&mut self.soc, town::purse::WHY_SHIFT);
                if who == self.player {
                    w.reply = format!("You pack the last sack. Your pay is {} coins. The farm has its load for tomorrow.", job.wage);
                }
                self.winter_note(&format!("SHIFT_PAID hand:{} for:{} at:p{} coins:{}", who.0, job.worker.0, job.work.0, job.wage));
                let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
                let reports = self.life.covered(job, town::Cause::event(self.journal.cause()), &mut cx);
                self.write_town(&reports);
            } else {
                self.winter_note("SHIFT_VOID");
            }
        }
        if !matches!(now.hour(), 15 | 18) || !now.0.is_multiple_of(GameTime::HOUR) { return; }
        let Some(job) = self.shift_offer() else { return };
        let square = self.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Square);
        let worker = self.sim.bodies().iter().enumerate().find_map(|(i, b)| {
            let who = PersonId(i as u32);
            if who == job.payer || who == job.worker || self.sim.errand(who).is_some()
                || !self.life.plans(who).is_empty() || self.sim.avoids_on(who, job.work, job.due.day())
                || matches!(b.activity, Activity::Work | Activity::Sleep | Activity::Errand) {
                return None;
            }
            if b.inside() == Some(job.work) { return Some((who, job.work)); }
            let at = world::Pos::new(b.x.div_euclid(256), b.y.div_euclid(256));
            let desk = square.filter(|p| b.inside().is_none() && p.entry.steps_to(at) <= 3 && !self.sim.avoids(who, p.id))?;
            Some((who, desk.id))
        });
        if let Some((who, place)) = worker {
            if self.start_trial(job, who) {
                self.sim.send(who, sim::Goal::Place(place), now.plus(GameTime::HOUR));
            }
        }
    }
}
