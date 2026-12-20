//! Tasks that arise (packet 6S8): the general chain from an unmet need in the world, through the
//! reports of villagers, to the leader's task, the receiver's answer, the deed and its completion.
//! A villager who cannot work for lack of something, or goes hungry, tells the leader; the leader
//! (6S5, 6S7) publishes a task from that and hires, orders or waits for a volunteer; the receiver
//! answers from their character with one of five answers; a hand that took the task goes and does
//! it, and the world says it is done when the goods have landed (a declared import in the ledger).
//! Off unless a caller makes a `Chain`: nothing in `Life` or the headless run does, so with it off
//! no hash moves. With it on the ledger and the stores change (taxes, wages, imports) and so do
//! the hashes of a run that uses it. All integers, no draws.

mod shortage;

use crate::board::Board;
use crate::leader::Leadership;
use crate::living::{Living, LivingReport, HUNGRY};
use crate::orders::{self, Reason};
use crate::treasury::Treasury;
use crate::Life;
use kernel::{GameTime, PersonId, PlaceId};

use overmind::leader::{Character, Decree, Deed, TaskState};
use overmind::picture::{Measure, Report};
use overmind::Society;
use world::things::Kind;
use world::{Evidence, PlaceKind, World};

use shortage::{told_shortage, told_value};
#[cfg(test)]
use shortage::TOLD_SHORTAGE;

/// How a receiver answers an order, a hire or an offer (docs/overmind.md section 11).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reply {
    Accept,
    Refuse,
    /// Asks for more: the wage rises by half if the stores can bear it, else it is a refusal.
    Bargain,
    /// Not today.
    Postpone,
    /// Cannot be done by this person.
    Impossible,
}

/// A task taken and being done.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Errand {
    pub task: u32,
    pub hand: PersonId,
    /// What to bring and where: the lack the task answers.
    pub goods: Option<(Kind, PlaceId, u16)>,
    pub due: u32,
}

/// Who did what, for reading afterwards.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    Reported(Measure, u32),
    Answered { task: u32, who: PersonId, reply: Reply },
    Volunteered { task: u32, who: PersonId },
    Done { task: u32, who: PersonId },
    /// A counter on the wage (the stores met it or not).
    Counter { task: u32, wage: u32, met: bool },
    /// The receiver will do it on a later day.
    Postponed { task: u32, until: u32 },
    /// The receiver cannot do it: the task fails, with the reason.
    Failed { task: u32, who: PersonId, reason: Reason },
}

/// The chain: the leader with their stores, the lacks villagers have told of, and the errands.
#[derive(Clone, Debug)]
pub struct Chain {
    pub lead: Leadership,
    pub treasury: Treasury,
    /// People gone from the town: they report nothing, answer nothing and do nothing.
    pub removed: Vec<PersonId>,
    pub errands: Vec<Errand>,
    pub log: Vec<(u32, Event)>,
    /// What each measure lacks now: the goods and the place that wants them.
    lacks: [Option<(Kind, PlaceId, u16)>; 5],
    was_low: [bool; 5],
    done: Vec<u32>,
    /// Tasks whose delivery landed and whose wage was not paid (the stores could not): the payment is asked again on
    /// the next morning and the delivery is never made twice. Not saved and not hashed.
    awaiting: Vec<u32>,
    /// Hires and orders already answered (decrees seen so far).
    seen: usize,
    /// Goods carried between places by hands, and the times a hand found nothing to carry.
    pub carried: u32,
    pub short: u32,
    /// Days a task stays open to the player before a villager may offer for it (packet 7G8); 0
    /// for none, as in the headless run.
    pub head_start: u32,
    /// The real time of the morning being run, set by [`Chain::set_morning`] and spent by the next [`Chain::day`]; without it
    /// the morning is taken to be at the start of its day.
    morning_at: Option<GameTime>,
    /// Answers to orders and hires by outcome: Accept, Refuse, Bargain, Postpone, Impossible (packet 6S6).
    pub outcomes: [u32; 5],
    /// Refusals recorded: (day, task, who).
    pub refusals: Vec<(u32, u32, PersonId)>,
    /// Counters on a wage: (day, task, asked, now, met by the stores).
    pub counters: Vec<(u32, u32, u32, u32, bool)>,
    /// Tasks failed as impossible: (day, task, who, reason).
    pub failures: Vec<(u32, u32, PersonId, Reason)>,
    /// Tasks put off: (task, the day the receiver will do it).
    pub postponed: Vec<(u32, u32)>,
    /// The first orders and answers as MCL text: (day, task, order, answer, outcome).
    pub samples: Vec<(u32, u32, String, String, Reply)>,
}

/// The measure of the town that a lack of this kind bears on.
pub fn measure_of(k: Kind) -> Measure {
    match k {
        Kind::Grain | Kind::Flour | Kind::Loaf | Kind::Stew => Measure::Food,
        _ => Measure::Economy,
    }
}

/// What a measure lacks when nobody told of a particular want: food lacks grain at the tavern.
/// None for the measures that have no goods.
fn default_lack(world: &World, m: Measure) -> Option<(Kind, PlaceId, u16)> {
    match m {
        Measure::Food => world.places.iter().find(|p| p.kind == PlaceKind::Tavern).map(|t| (Kind::Grain, t.id, 8)),
        _ => None,
    }
}

/// How willing a person is to take a task: duty (loyalty, empathy), the pull of a wage (ambition),
/// and for an order the lean against being told what to do (independence). 0 to 100.
pub fn willing(c: &world::Character, paid: bool, ordered: bool) -> i32 {
    let mut w = (i32::from(c.loyalty) + i32::from(c.empathy)) / 2;
    if paid {
        w += (i32::from(c.ambition) - 50) / 2 + 8;
    }
    if ordered {
        w -= (i32::from(c.independence) - 50) / 2;
    }
    w.clamp(0, 100)
}

impl Chain {
    pub fn new(soc: &Society, character: Character) -> Option<Chain> {
        Some(Chain { lead: Leadership::new(soc, character)?, treasury: Treasury::new(), removed: Vec::new(), errands: Vec::new(), log: Vec::new(), lacks: [None; 5], was_low: [false; 5], done: Vec::new(), awaiting: Vec::new(), seen: 0, carried: 0, short: 0, head_start: 0, morning_at: None, outcomes: [0; 5], refusals: Vec::new(), counters: Vec::new(), failures: Vec::new(), postponed: Vec::new(), samples: Vec::new() })
    }

    /// The office changes hands (packet 6S11): the next person with a trade holds it, with this
    /// character. Tasks, the picture of the office and the stores stay; a hand's errand goes on.
    pub fn change_leader(&mut self, soc: &Society, character: Character) -> Option<PersonId> {
        let n = soc.goods.len() as u32;
        let old = self.lead.leader.who;
        let next = (1..n).map(|k| PersonId((old.0 + k) % n)).find(|&p| !self.gone(p) && soc.trades.get(p.index()).is_some_and(|t| !t.is_empty()))?;
        self.lead.leader.who = next;
        self.lead.leader.character = character;
        Some(next)
    }

    /// A person leaves the town.
    pub fn remove(&mut self, who: PersonId) {
        if !self.removed.contains(&who) {
            self.removed.push(who);
        }
    }

    pub fn return_person(&mut self, who: PersonId) {
        self.removed.retain(|id| *id != who);
    }

    fn gone(&self, who: PersonId) -> bool {
        self.removed.contains(&who)
    }

    /// The five answers: from the person's character and where they stand today.
    pub fn answer(&self, world: &World, life: &Life, who: PersonId, deed: Deed, paid: bool, ordered: bool) -> Reply {
        if self.gone(who) || who == self.lead.leader.who || who.index() >= world.people.len() {
            return Reply::Impossible;
        }
        let p = world.person(who);
        let hungry = life.living().is_some_and(|l| l.hunger(who) >= HUNGRY);
        let w = willing(&p.character, paid, ordered);
        if ordered && p.character.independence >= 70 {
            Reply::Refuse
        } else if hungry {
            Reply::Postpone
        } else if paid && p.character.ambition >= 70 && w >= 35 && deed != Deed::Guard {
            Reply::Bargain
        } else if w >= 45 {
            Reply::Accept
        } else {
            Reply::Refuse
        }
    }

    /// The reports the villagers make today from what the world shows: those who cannot work for
    /// lack of goods, the share who are hungry, and a told shortage of Food the leader still holds
    /// (`told`, from `told_shortage`). One report a measure, the worst felt.
    fn reports(&mut self, world: &World, living: Option<&Living>, rep: &LivingReport, day: u32, told: Option<u8>) {
        let mut low = [None::<u8>; 5];
        let mut count = [0u8; 5];
        let removed = &self.removed;
        let leader = self.lead.leader.who;
        let reportable = |who| !removed.contains(&who) && who != leader
            && living.is_none_or(|living| living.is_resident(who));
        let people_and_hungry = world.people.iter().filter(|p| reportable(p.id))
            .fold((0, 0), |(people, hungry), p| (people + 1, hungry + usize::from(rep.hungry.contains(&p.id))));
        for &(who, kind) in &rep.idle_for_lack {
            if !reportable(who) {
                continue;
            }
            let m = measure_of(kind) as usize;
            count[m] += 1;
            low[m] = Some(30u8.saturating_sub(5 * count[m].min(3)));
            let place = world.person(who).work;
            self.lacks[m] = Some((kind, place, if kind == Kind::Wood { 6 } else { 4 }));
        }
        let (people, hungry) = people_and_hungry;
        let share = hungry * 100 / people.max(1);
        if share >= 20 {
            let m = Measure::Food as usize;
            let v = 100u8.saturating_sub(2 * share.min(50) as u8);
            low[m] = Some(low[m].map_or(v, |x| x.min(v)));
            self.lacks[m] = self.lacks[m].or_else(|| default_lack(world, Measure::Food));
        }
        if let Some(v) = told {
            let m = Measure::Food as usize;
            // What the town shows (the hungry share, a worker idle for lack of food) outranks what was told: hearsay is
            // not given the value a task needs, to be read as worse than the measure. A told shortage that stands alone
            // is the day's Food report, at the value `told_value` gave it.
            low[m] = low[m].or(Some(v));
            self.lacks[m] = self.lacks[m].or_else(|| default_lack(world, Measure::Food));
        }
        for m in Measure::ALL {
            let k = m as usize;
            match low[k] {
                Some(v) => {
                    self.lead.report(Report { measure: m, value: v, evidence: Evidence::Told, day });
                    self.log.push((day, Event::Reported(m, u32::from(v))));
                    self.was_low[k] = true;
                }
                None if self.was_low[k] => {
                    // The same people now work and eat: they say so.
                    self.lead.report(Report { measure: m, value: 85, evidence: Evidence::Told, day });
                    self.log.push((day, Event::Reported(m, 85)));
                    self.was_low[k] = false;
                    self.lacks[k] = None;
                }
                None => {}
            }
        }
    }

    /// Someone takes an open task (a villager's offer, or the player: `who` need not be a
    /// villager of the town's list). Returns whether it was open.
    pub fn take(&mut self, life: &Life, task: u32, who: PersonId, day: u32) -> bool {
        let Some(t) = self.lead.leader.task(task) else { return false };
        let budget = t.budget;
        if !self.lead.leader.take(task, who) {
            return false;
        }
        self.log.push((day, Event::Volunteered { task, who }));
        if budget > 0 && self.treasury.free(life) >= budget && !self.treasury.owed.iter().any(|o| o.0 == task) {
            self.treasury.owed.push((task, who, budget));
        }
        true
    }

    /// The real time of the morning the next [`Chain::day`] runs. The age of what the leader was told is measured from it;
    /// the day numbers (deadlines, taxes, the log) stay the calendar day given to `day`. The clock is not moved.
    pub fn set_morning(&mut self, now: GameTime) {
        self.morning_at = Some(now);
    }

    /// One morning at the real time `now` (06:00 in play): the calendar day is `now.day()`, as for `day`.
    #[allow(clippy::too_many_arguments)]
    pub fn morning(&mut self, now: GameTime, world: &World, life: &mut Life, soc: &mut Society, board: &mut Board, rep: &LivingReport) {
        self.set_morning(now);
        self.day(world, life, soc, board, now.day() as u32, rep);
    }

    /// One morning. `rep` is what the world reported the day before.
    pub fn day(&mut self, world: &World, life: &mut Life, soc: &mut Society, board: &mut Board, day: u32, rep: &LivingReport) {
        // What the leader was told of a shortage and still holds, as a Food report. The value must start a task:
        // below the leader's act threshold (`alarm_below`), so a larger value becomes the largest one below it.
        let alarm = self.lead.leader.character.alarm_below;
        let told = told_shortage(soc.minds.held_of(self.lead.leader.who), self.morning_at.take().unwrap_or(GameTime(u64::from(day) * GameTime::DAY))).and_then(|v| told_value(v, alarm));
        self.reports(world, life.living(), rep, day, told);
        // A delivery made on an earlier day whose wage could not be paid is asked for again: only the payment is retried.
        let mut done = std::mem::take(&mut self.done);
        for t in std::mem::take(&mut self.awaiting) {
            if !done.contains(&t) {
                done.push(t);
            }
        }
        for &t in &done {
            // A task with no wage owed is done with the deed alone.
            if !self.treasury.owed.iter().any(|o| o.0 == t) {
                self.lead.leader.complete(t);
            }
        }
        // A wage is owed only while its task is under way: a failed or lapsed task frees its coins.
        let lead = &self.lead.leader;
        self.treasury.owed.retain(|o| matches!(lead.task(o.0).map(|t| t.state), Some(TaskState::Taken(_))));
        self.treasury.day(&mut self.lead, life, soc, board, day, &done);
        // A wage still owed for a task still taken is a delivery waiting for its payment.
        self.awaiting = done.iter().copied()
            .filter(|&t| self.treasury.owed.iter().any(|o| o.0 == t) && matches!(self.lead.leader.task(t).map(|k| k.state), Some(TaskState::Taken(_))))
            .collect();
        // The receivers answer what the leader hired or ordered today: the order travels as an MCL
        // Order message, the receiver's answer comes back as one (packet 6S6, `orders`).
        let fresh: Vec<Decree> = self.treasury.decrees[self.seen..].iter().map(|d| d.1).collect();
        self.seen = self.treasury.decrees.len();
        for d in fresh {
            let (task, who, paid, ordered) = match d {
                Decree::Hire { task, who, .. } => (task, who, true, false),
                Decree::Order { task, who } => (task, who, false, true),
                _ => continue,
            };
            self.receive(world, life, task, who, paid, ordered, day);
        }
        // A villager who is willing and has nothing else on offers to do an open task.
        let head = self.head_start;
        let open: Vec<(u32, u32, Deed)> = self.lead.leader.tasks().iter().filter(|t| t.state == TaskState::Open && day >= t.made_on + head).map(|t| (t.id, t.budget, t.deed)).collect();
        for (id, budget, deed) in open {
            let paid = budget > 0 && self.treasury.free(life) >= budget;
            let best = world.people.iter().filter(|p| p.id != self.lead.leader.who && !self.gone(p.id) && !self.errands.iter().any(|e| e.hand == p.id))
                .filter(|p| self.answer(world, life, p.id, deed, paid, false) == Reply::Accept)
                .map(|p| (willing(&p.character, paid, false), p.id))
                .max_by_key(|&(w, id)| (w, std::cmp::Reverse(id)));
            if let Some((w, who)) = best {
                if w >= 60 {
                    self.take(life, id, who, day);
                }
            }
        }
        self.run_errands(world, life, day);
    }

    /// Hands that hold a task go to do it; the world says done when the goods have landed.
    /// The delivery is real (packet 6S11): after the due day the goods move from a place that can
    /// spare them to the lacking place as a ledger move between owners, so the source is short by
    /// what the place gains. No place with a surplus means no delivery and the errand waits. The
    /// walk is not drawn: the move is made in one step on the due day. A `Bring` errand with no
    /// lack recorded for its measure carries the default lack (`default_lack`), so a task made
    /// from the stores notice moves goods too (audit v2, D-04).
    fn run_errands(&mut self, world: &World, life: &mut Life, day: u32) {
        let taken: Vec<(u32, PersonId, Deed, Measure)> = self.lead.leader.tasks().iter().filter_map(|t| match t.state {
            TaskState::Taken(w) => Some((t.id, w, t.deed, t.cause.measure)),
            _ => None,
        }).collect();
        for (task, hand, deed, m) in taken {
            if !self.errands.iter().any(|e| e.task == task) && !self.awaiting.contains(&task) {
                let goods = match deed {
                    Deed::Bring => self.lacks[m as usize].or_else(|| default_lack(world, m)),
                    Deed::Make | Deed::Repair => self.lacks[m as usize],
                    Deed::Find | Deed::Guard => None,
                };
                if deed == Deed::Bring && m == Measure::Food && goods.is_none() {
                    // Food to bring and nowhere to bring it (no lack named, no tavern): the task is not called done
                    // for a delivery that never happened. The hand is counted short and the task stays taken.
                    self.short += 1;
                    continue;
                }
                let later = self.postponed.iter().find(|p| p.0 == task).map_or(0, |p| p.1);
                self.errands.push(Errand { task, hand, goods, due: (day + if goods.is_some() { 2 } else { 1 }).max(later) });
            }
        }
        let errands = std::mem::take(&mut self.errands);
        for e in errands {
            let live = matches!(self.lead.leader.task(e.task).map(|t| t.state), Some(TaskState::Taken(w)) if w == e.hand);
            if !live {
                continue;
            }
            if day < e.due || self.gone(e.hand) {
                self.errands.push(e);
                continue;
            }
            let landed = match e.goods {
                None => true,
                Some((kind, place, qty)) => life.living_mut().is_some_and(|l| {
                    // Real delivery (packet 6S11): the goods come from a place that can spare them.
                    let n = l.transfer_goods(world, kind, qty, place, 4);
                    if n == 0 {
                        self.short += 1;
                    } else {
                        self.carried += u32::from(n);
                    }
                    n > 0
                }),
            };
            if landed {
                self.done.push(e.task);
                self.log.push((day, Event::Done { task: e.task, who: e.hand }));
            } else {
                self.errands.push(e);
            }
        }
    }

    /// One order or hire reaches its receiver (packet 6S6): an Order message goes, an answer
    /// message comes back, and the chain handles the outcome. Accept: the task stays taken (wage
    /// owed if hired). Refuse: recorded, the task reopens. Bargain: a counter on the wage, met if
    /// the stores can bear it, else the task reopens. Postpone: the receiver does it on a later
    /// day (two days on). Impossible: the task fails with a reason.
    #[allow(clippy::too_many_arguments)]
    fn receive(&mut self, world: &World, life: &mut Life, task: u32, who: PersonId, paid: bool, ordered: bool, day: u32) {
        let deed = self.lead.leader.task(task).map_or(Deed::Bring, |t| t.deed);
        let wage = self.treasury.owed.iter().find(|o| o.0 == task).map_or(0, |o| o.2);
        let (reply, said, heard) = if self.gone(who) || who == self.lead.leader.who || who.index() >= world.people.len() {
            (Reply::Impossible, String::new(), (String::new(), Some(Reason::Absent)))
        } else {
            let p = world.person(who);
            let load = self.lead.leader.tasks().iter().filter(|t| t.id != task && t.state == TaskState::Taken(who)).count() as u32;
            let hungry = life.living().is_some_and(|l| l.hunger(who) >= HUNGRY);
            let st = orders::stand(p, deed, paid, ordered, load, hungry);
            let goods = self.lead.leader.task(task).and_then(|t| self.lacks[t.cause.measure as usize]).map(|l| l.0);
            let order = orders::order_message(deed, goods);
            let (msg, r) = orders::answer(&order, &st, ordered, deed, wage);
            let words = |m: &lingua::mcl::Message| m.spell();
            (r, words(&msg), (words(&order), st.cannot))
        };
        self.outcomes[reply as usize] += 1;
        if self.samples.len() < 24 {
            self.samples.push((day, task, heard.0.clone(), said, reply));
        }
        self.log.push((day, Event::Answered { task, who, reply }));
        match reply {
            Reply::Accept => {}
            Reply::Refuse => {
                self.refusals.push((day, task, who));
                self.treasury.owed.retain(|o| o.0 != task);
                self.lead.leader.reopen(task);
            }
            Reply::Bargain => {
                let k = self.treasury.owed.iter().position(|o| o.0 == task);
                let extra = k.map_or(0, |k| self.treasury.owed[k].2.div_ceil(2));
                let met = k.is_some() && extra > 0 && self.treasury.free(life) >= extra;
                if let (Some(k), true) = (k, met) {
                    self.treasury.owed[k].2 += extra;
                } else {
                    self.treasury.owed.retain(|o| o.0 != task);
                    self.lead.leader.reopen(task);
                }
                self.counters.push((day, task, wage, wage + extra, met));
                self.log.push((day, Event::Counter { task, wage: wage + extra, met }));
            }
            Reply::Postpone => {
                let until = day + 2;
                self.postponed.push((task, until));
                self.log.push((day, Event::Postponed { task, until }));
            }
            Reply::Impossible => {
                let reason = heard.1.unwrap_or(Reason::Absent);
                self.treasury.owed.retain(|o| o.0 != task);
                self.lead.leader.fail(task);
                self.failures.push((day, task, who, reason));
                self.log.push((day, Event::Failed { task, who, reason }));
            }
        }
    }
}

#[cfg(test)]
mod tests;
