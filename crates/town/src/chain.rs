//! Tasks that arise (packet 6S8): the general chain from an unmet need in the world, through the
//! reports of villagers, to the leader's task, the receiver's answer, the deed and its completion.
//! A villager who cannot work for lack of something, or goes hungry, tells the leader; the leader
//! (6S5, 6S7) publishes a task from that and hires, orders or waits for a volunteer; the receiver
//! answers from their character with one of five answers; a hand that took the task goes and does
//! it, and the world says it is done when the goods have landed (a declared import in the ledger).
//! Off unless a caller makes a `Chain`: nothing in `Life` or the headless run does, so with it off
//! no hash moves. With it on the ledger and the stores change (taxes, wages, imports) and so do
//! the hashes of a run that uses it. All integers, no draws.

use crate::board::Board;
use crate::concepts::things_of_mcl;
use crate::leader::Leadership;
use crate::living::{Living, LivingReport, HUNGRY};
use crate::orders::{self, Reason};
use crate::treasury::Treasury;
use crate::Life;
use kernel::{GameTime, PersonId, PlaceId};
use lingua::mcl::{Ent, Message, Node, Role};
use overmind::leader::{Character, Decree, Deed, TaskState};
use overmind::picture::{Measure, Report};
use overmind::Society;
use world::things::Kind;
use world::{Evidence, PlaceKind, World};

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
    /// Hires and orders already answered (decrees seen so far).
    seen: usize,
    /// Goods carried between places by hands, and the times a hand found nothing to carry.
    pub carried: u32,
    pub short: u32,
    /// Days a task stays open to the player before a villager may offer for it (packet 7G8); 0
    /// for none, as in the headless run.
    pub head_start: u32,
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

/// The value of a told shortage of Food: milder than the hungry share at its threshold (20 percent, 60), so the
/// hunger report of the same day still wins a lower value. `Chain::day` lowers it when the leader's act threshold
/// is at or below it: a value starts a task only below `alarm_below` (`Leader::act`).
const TOLD_SHORTAGE: u8 = 70;

/// The value a told shortage is reported at when nothing measured outranks it: its own, or the largest below the leader's
/// act threshold when its own is not below it, so that a credible claim alone can start a task. An `alarm_below` of 0
/// (a leader who never acts) gives none.
fn told_value(v: u8, alarm: u8) -> Option<u8> {
    if v < alarm { Some(v) } else { alarm.checked_sub(1) }
}

/// What a held claim says of a stock: the concept of the thing, and whether it says that none is left (negated, or
/// counted zero). None for any claim that is not a `Have` of a thing (`docs/overmind.md` section 12).
fn stock_claim(m: &Message) -> Option<(lingua::mcl::Concept, bool)> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if *concept != lingua::english::Concept::Have.mcl() {
        return None;
    }
    let thing = roles.iter().find(|(r, _)| *r == Role::Theme).and_then(|(_, id)| m.nodes.get(usize::from(id.0)))?;
    let (of, count) = match thing {
        Node::En(Ent::Desc { concept, count, .. }) => (*concept, *count),
        Node::En(Ent::Kind(concept)) => (*concept, None),
        _ => return None,
    };
    let zero_amount = roles.iter().any(|(r, id)| *r == Role::Amount && matches!(m.nodes.get(usize::from(id.0)), Some(Node::Nu { n: 0, coins: false })));
    Some((of, attrs.negative || count == Some(0) || zero_amount))
}

/// The Food measure of what the leader was told is gone: `TOLD_SHORTAGE` when a held claim that is told, at least
/// 50 percent sure and at most 3 days old (from `acquired`) says that a Food thing is none, and no held claim of that
/// thing acquired at or after it says the thing is there (it is not negated back). None otherwise.
fn told_shortage(held: &[know::Held], now: GameTime) -> Option<u8> {
    let stocks: Vec<(&know::Held, lingua::mcl::Concept, bool)> = held.iter()
        .filter_map(|h| stock_claim(h.claim.message()).map(|(of, none)| (h, of, none)))
        .collect();
    for &(h, of, none) in &stocks {
        if !none || h.evidence != Evidence::Told || u32::from(h.confidence.0) * 100 / 65_535 < 50 {
            continue;
        }
        if now.since(h.acquired) > 3 * GameTime::DAY {
            continue;
        }
        if !things_of_mcl(of).iter().any(|&k| measure_of(k) == Measure::Food) {
            continue;
        }
        let negated_back = stocks.iter().any(|&(o, oof, onone)| !onone && oof == of && o.acquired >= h.acquired);
        if !negated_back {
            return Some(TOLD_SHORTAGE);
        }
    }
    None
}

impl Chain {
    pub fn new(soc: &Society, character: Character) -> Option<Chain> {
        Some(Chain { lead: Leadership::new(soc, character)?, treasury: Treasury::new(), removed: Vec::new(), errands: Vec::new(), log: Vec::new(), lacks: [None; 5], was_low: [false; 5], done: Vec::new(), seen: 0, carried: 0, short: 0, head_start: 0, outcomes: [0; 5], refusals: Vec::new(), counters: Vec::new(), failures: Vec::new(), postponed: Vec::new(), samples: Vec::new() })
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

    /// One morning. `rep` is what the world reported the day before.
    pub fn day(&mut self, world: &World, life: &mut Life, soc: &mut Society, board: &mut Board, day: u32, rep: &LivingReport) {
        // What the leader was told of a shortage and still holds, as a Food report. The value must start a task:
        // below the leader's act threshold (`alarm_below`), so a larger value becomes the largest one below it.
        let alarm = self.lead.leader.character.alarm_below;
        let told = told_shortage(soc.minds.held_of(self.lead.leader.who), GameTime(u64::from(day) * GameTime::DAY)).and_then(|v| told_value(v, alarm));
        self.reports(world, life.living(), rep, day, told);
        let done = std::mem::take(&mut self.done);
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
            if !self.errands.iter().any(|e| e.task == task) {
                let goods = match deed {
                    Deed::Bring => self.lacks[m as usize].or_else(|| default_lack(world, m)),
                    Deed::Make | Deed::Repair => self.lacks[m as usize],
                    Deed::Find | Deed::Guard => None,
                };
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
mod tests {
    mod told;

    use super::*;
    use crate::ledger::Entry;
    use crate::living::Without;
    use kernel::Unit;
    use overmind::Persona;
    use sim::Sim;
    use world::things::{At, Owner};
    use world::{Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    struct Run {
        chain: Chain,
        life: Life,
        world: World,
        board: Board,
        soc: Society,
        reps: Vec<LivingReport>,
    }

    /// The woodcutter of the brief is removed: his axe is gone and he leaves the town.
    fn run(seed: u64, days: u32, remove_cutter: bool) -> Run {
        let world = genesis::generate(&Params { seed, size: 64, people: 30, ..Params::default() });
        let mut board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        let world = sim.world().clone();
        let mut chain = Chain::new(&soc, Character::from_neuroticism(60)).unwrap();
        if remove_cutter {
            let cutter = crate::living::axe_holder(&world).expect("a woodcutter");
            life.living_mut().unwrap().without(Without::Axe);
            chain.remove(cutter);
        }
        let mut reps = Vec::new();
        let mut rep = LivingReport::default();
        for day in 1..=days {
            chain.day(&world, &mut life, &mut soc, &mut board, day, &rep);
            rep = life.living_mut().unwrap().day(&world, day, seed);
            reps.push(rep.clone());
        }
        Run { chain, life, world, board, soc, reps }
    }

    #[test]
    fn food_reports_follow_residency_at_the_twenty_percent_threshold() {
        let Run { mut chain, mut life, world, .. } = run(2, 0, false);
        let leader = chain.lead.leader.who;
        let others: Vec<_> = world.people.iter().map(|p| p.id).filter(|&who| who != leader).collect();
        let living = life.living_mut().unwrap();
        for &who in &others[6..] {
            living.remove_person(who);
        }
        let rep = LivingReport { hungry: vec![others[0], others[0], others[6], leader], ..LivingReport::default() };

        chain.reports(&world, Some(living), &rep, 1, None);
        assert!(chain.log.is_empty());

        living.remove_person(others[5]);
        chain.reports(&world, Some(living), &rep, 2, None);
        assert_eq!(chain.log, vec![(2, Event::Reported(Measure::Food, 60))]);

        living.return_person(others[5]);
        chain.reports(&world, Some(living), &rep, 3, None);
        assert_eq!(chain.log.last(), Some(&(3, Event::Reported(Measure::Food, 85))));

        for person in &world.people {
            living.remove_person(person.id);
        }
        assert_eq!(living.hunger_count(&world), (0, 0));
        chain.reports(&world, Some(living), &rep, 4, None);
        assert_eq!(chain.log.len(), 2);
    }

    #[test]
    fn the_woodcutters_chain_happens_from_a_removed_person_with_a_real_delivery() {
        let r = run(2, 30, true);
        let log = &r.chain.log;
        let first = |f: &dyn Fn(&Event) -> bool| log.iter().find(|e| f(&e.1)).map(|e| e.0);
        let reported = first(&|e| matches!(e, Event::Reported(Measure::Economy, v) if *v < 40)).expect("the carpenter reports the lack");
        let task = r.chain.lead.leader.tasks().iter().find(|t| t.cause.measure == Measure::Economy).expect("a task from the report");
        assert!(task.made_on >= reported, "the task follows the report");
        // A villager took a task. With the delivery real and shops, workshops and tools spared, no home
        // or farm has wood to spare in this town: the hand finds nothing to carry and the task fails.
        let taken = r.chain.lead.leader.tasks().iter().any(|t| matches!(t.state, TaskState::Taken(_) | TaskState::Done | TaskState::Failed) && t.cause.measure == Measure::Economy);
        assert!(taken, "a villager took a task: {:?}", r.chain.lead.leader.tasks());
        assert!(r.chain.short + u32::from(r.chain.carried > 0) > 0, "a hand tried to carry: found nothing to spare or carried");
        let l = r.life.living().unwrap();
        assert!(r.chain.treasury.owed.iter().all(|o| matches!(r.chain.lead.leader.task(o.0).map(|t| t.state), Some(TaskState::Taken(_)))), "a wage is owed only for a task still under way: {:?}", r.chain.treasury.owed);
        assert!(!r.chain.lead.leader.tasks().iter().any(|t| t.state == TaskState::Done && r.chain.treasury.owed.iter().any(|o| o.0 == t.id)), "nothing is owed for a done task");
        l.reconcile().unwrap();
        let b = l.ledger.balance(&l.things);
        assert_eq!(b.coins_total, b.coins_declared);
        // The cutter did nothing in the chain.
        let cutter = r.chain.removed[0];
        assert!(!r.chain.log.iter().any(|e| matches!(e.1, Event::Done { who, .. } | Event::Volunteered { who, .. } if who == cutter)));
        let _ = (&r.board, &r.soc, &r.world, &r.reps);
    }

    #[test]
    fn with_nobody_removed_nothing_is_asked() {
        for seed in 1..=3u64 {
            let r = run(seed, 12, false);
            assert!(r.chain.lead.leader.tasks().iter().all(|t| t.cause.measure != Measure::Economy), "seed {seed}: no lack, no task");
        }
    }


    #[test]
    fn every_order_is_answered_once_and_each_outcome_is_handled() {
        let r = run(2, 30, true);
        let answered = r.chain.log.iter().filter(|e| matches!(e.1, Event::Answered { .. })).count() as u32;
        assert_eq!(r.chain.outcomes.iter().sum::<u32>(), answered);
        assert_eq!(r.chain.refusals.len() as u32, r.chain.outcomes[Reply::Refuse as usize]);
        assert_eq!(r.chain.counters.len() as u32, r.chain.outcomes[Reply::Bargain as usize]);
        assert_eq!(r.chain.failures.len() as u32, r.chain.outcomes[Reply::Impossible as usize]);
        assert_eq!(r.chain.postponed.len() as u32, r.chain.outcomes[Reply::Postpone as usize]);
        // A failed order's task is Failed; the first sample is an MCL order and its answer.
        for f in &r.chain.failures {
            assert_eq!(r.chain.lead.leader.task(f.1).map(|t| t.state), Some(TaskState::Failed));
        }
        let again = run(2, 30, true);
        assert_eq!(r.chain.outcomes, again.chain.outcomes);
        assert_eq!(r.chain.samples, again.chain.samples);
    }
    #[test]
    fn the_chain_is_deterministic() {
        let a = run(2, 20, true);
        let b = run(2, 20, true);
        assert_eq!(a.chain.log, b.chain.log);
        assert_eq!(a.chain.lead.leader.tasks(), b.chain.lead.leader.tasks());
    }

    #[test]
    fn the_five_answers_follow_the_character() {
        let r = run(2, 1, false);
        let l = &r.chain;
        let mut w = r.world.clone();
        let who = w.people.iter().map(|p| p.id).find(|&p| p != l.lead.leader.who).unwrap();
        let set = |w: &mut World, f: &dyn Fn(&mut world::Character)| f(&mut w.people[who.index()].character);
        set(&mut w, &|c| *c = world::Character::MID);
        assert_eq!(l.answer(&w, &r.life, who, Deed::Bring, false, false), Reply::Accept);
        set(&mut w, &|c| { c.loyalty = 0; c.empathy = 0; });
        assert_eq!(l.answer(&w, &r.life, who, Deed::Bring, false, false), Reply::Refuse);
        set(&mut w, &|c| { *c = world::Character::MID; c.independence = 90; });
        assert_eq!(l.answer(&w, &r.life, who, Deed::Guard, false, true), Reply::Refuse);
        set(&mut w, &|c| { *c = world::Character::MID; c.ambition = 90; });
        assert_eq!(l.answer(&w, &r.life, who, Deed::Bring, true, false), Reply::Bargain);
        let mut gone = l.clone();
        gone.remove(who);
        assert_eq!(gone.answer(&w, &r.life, who, Deed::Bring, false, false), Reply::Impossible);
    }

    #[test]
    fn a_failed_or_lapsed_task_leaves_no_wage_reserved() {
        let r = run(2, 30, true);
        let tasks = r.chain.lead.leader.tasks();
        assert!(tasks.iter().any(|t| matches!(t.state, TaskState::Failed | TaskState::Lapsed(_))), "the run forces a failure or a lapse");
        for o in &r.chain.treasury.owed {
            assert!(matches!(r.chain.lead.leader.task(o.0).map(|t| t.state), Some(TaskState::Taken(_))), "owed {o:?} for a task not under way");
        }
        let owed: u32 = r.chain.treasury.owed.iter().map(|o| o.2).sum();
        assert_eq!(r.chain.treasury.free(&r.life) + owed, r.chain.treasury.coins(&r.life), "no coins reserved beyond live wages");
    }

    #[test]
    fn a_transfer_moves_goods_between_places_and_spares_shops_and_tools() {
        use world::things::{At, Kind, Owner};
        let world = genesis::generate(&Params { seed: 2, size: 64, people: 30, ..Params::default() });
        let mut l = crate::living::Living::seed(&world, 2);
        let of = |k: PlaceKind| world.places.iter().filter(|p| p.kind == k).map(|p| p.id).collect::<Vec<_>>();
        let (homes, farms, stores) = (of(PlaceKind::Home), of(PlaceKind::Farm), of(PlaceKind::Store));
        let to = of(PlaceKind::Tavern)[0];
        let put = |l: &mut crate::living::Living, kind, qty, p: PlaceId| {
            let spots = world::rooms::lay(&world, p).spots;
            l.ledger.import(&mut l.things, kind, qty, At::Room(p, spots[0]), Owner::Place(p)).unwrap();
        };
        put(&mut l, Kind::Grain, 20, homes[0]);
        put(&mut l, Kind::Axe, 1, homes[0]);
        let shop = stores.first().copied().expect("a store");
        put(&mut l, Kind::Grain, 30, shop);
        let at = |l: &crate::living::Living, kind: Kind, ps: &[PlaceId]| -> u32 {
            l.things.ids().into_iter().filter_map(|id| l.things.get(id)).filter(|t| t.kind == kind && matches!(l.things.root(t.id), At::Room(p, _) if ps.contains(&p))).map(|t| u32::from(t.qty)).sum()
        };
        let spare: Vec<PlaceId> = homes.iter().chain(&farms).copied().collect();
        let (src0, dst0, shop0, axe0, tot0) = (at(&l, Kind::Grain, &spare), at(&l, Kind::Grain, &[to]), at(&l, Kind::Grain, &[shop]), at(&l, Kind::Axe, &[homes[0]]), l.things.total(Kind::Grain));
        let n = l.transfer_goods(&world, Kind::Grain, 8, to, 4);
        assert_eq!(n, 8, "a home or farm had grain to spare");
        assert_eq!(at(&l, Kind::Grain, &spare), src0 - 8, "the source lost what moved");
        assert_eq!(at(&l, Kind::Grain, &[to]), dst0 + 8, "the destination gained it");
        assert_eq!(at(&l, Kind::Grain, &[shop]), shop0, "a shop's stock is untouched");
        assert_eq!(l.things.total(Kind::Grain), tot0, "nothing made or lost");
        assert_eq!(l.transfer_goods(&world, Kind::Axe, 1, to, 0), 0, "a tool is never carried off");
        assert_eq!(at(&l, Kind::Axe, &[homes[0]]), axe0);
        l.reconcile().unwrap();
    }

    /// A Food task made from the stores notice alone (a told report, as `picture::board_reports`
    /// gives it; no lack named by a villager), taken by `hand`.
    fn food_task_taken(chain: &mut Chain, hand: PersonId) -> u32 {
        chain.lead.report(Report { measure: Measure::Food, value: 10, evidence: Evidence::Told, day: 0 });
        chain.lead.leader.act(0, 100);
        let id = chain.lead.leader.tasks()[0].id;
        assert!(chain.lead.leader.take(id, hand));
        id
    }

    /// The grain in stacks whose room is `p`.
    fn grain_in(l: &Living, p: PlaceId) -> u32 {
        l.things.ids().into_iter().filter_map(|id| l.things.get(id)).filter(|t| t.kind == Kind::Grain && matches!(l.things.root(t.id), At::Room(q, _) if q == p)).map(|t| u32::from(t.qty)).sum()
    }

    /// Uses up the grain of every home and farm, so that no place can spare any.
    fn no_spare_grain(world: &World, l: &mut Living) {
        for id in l.things.ids() {
            let Some(t) = l.things.get(id).copied() else { continue };
            let in_home_or_farm = match l.things.root(id) {
                At::Room(p, _) => world.places.get(p.index()).is_some_and(|pl| matches!(pl.kind, PlaceKind::Home | PlaceKind::Farm)),
                _ => false,
            };
            if t.kind == Kind::Grain && in_home_or_farm {
                let _ = l.things.consume(id, t.qty);
            }
        }
    }

    #[test]
    fn a_task_from_the_stores_notice_carries_grain() {
        let Run { mut chain, mut life, world, .. } = run(2, 0, false);
        let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
        let tavern = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).unwrap().id;
        let id = food_task_taken(&mut chain, hand);
        assert!(chain.lacks[Measure::Food as usize].is_none(), "nobody named a want");
        chain.run_errands(&world, &mut life, 0);
        assert_eq!(chain.errands.len(), 1);
        assert_eq!(chain.errands[0].task, id);
        assert_eq!(chain.errands[0].goods, Some((Kind::Grain, tavern, 8)));
    }

    #[test]
    fn the_grain_lands_when_a_home_can_spare_it() {
        let Run { mut chain, mut life, world, .. } = run(2, 0, false);
        let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
        let tavern = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).unwrap().id;
        let home = world.places.iter().find(|p| p.kind == PlaceKind::Home).unwrap().id;
        let id = food_task_taken(&mut chain, hand);
        {
            let l = life.living_mut().unwrap();
            let spots = world::rooms::lay(&world, home).spots;
            l.ledger.import(&mut l.things, Kind::Grain, 20, At::Room(home, spots[0]), Owner::Place(home)).unwrap();
        }
        let before = grain_in(life.living().unwrap(), tavern);
        chain.run_errands(&world, &mut life, 0);
        chain.run_errands(&world, &mut life, 2);
        assert!(chain.carried > 0, "a home had grain to spare");
        assert!(grain_in(life.living().unwrap(), tavern) > before, "the tavern gained the grain");
        assert!(chain.errands.is_empty(), "the errand is done");
        assert!(chain.log.iter().any(|e| e.1 == Event::Done { task: id, who: hand }));
    }

    #[test]
    fn no_spare_grain_keeps_the_errand_waiting() {
        let Run { mut chain, mut life, world, .. } = run(2, 0, false);
        let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
        let id = food_task_taken(&mut chain, hand);
        no_spare_grain(&world, life.living_mut().unwrap());
        chain.run_errands(&world, &mut life, 0);
        chain.run_errands(&world, &mut life, 2);
        assert_eq!(chain.short, 1, "the hand found nothing to carry");
        assert_eq!(chain.carried, 0);
        assert_eq!(chain.errands.len(), 1, "the errand waits");
        assert_eq!(chain.errands[0].task, id);
        assert_eq!(chain.lead.leader.task(id).map(|t| t.state), Some(TaskState::Taken(hand)));
    }

    #[test]
    fn a_safety_task_carries_nothing() {
        let Run { mut chain, mut life, world, .. } = run(2, 0, false);
        let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
        chain.lead.report(Report { measure: Measure::Safety, value: 10, evidence: Evidence::Own, day: 0 });
        chain.lead.leader.act(0, 100);
        let id = chain.lead.leader.tasks()[0].id;
        assert_eq!(chain.lead.leader.task(id).map(|t| t.deed), Some(Deed::Guard));
        assert!(chain.lead.leader.take(id, hand));
        chain.run_errands(&world, &mut life, 0);
        assert_eq!(chain.errands.len(), 1);
        assert_eq!(chain.errands[0].goods, None);
    }

    /// A line the leader was told, kept as the hearing keeps a line (wide, trust 0, the player's person as speaker),
    /// then set to the first-hand telling of 70 percent and acquired at `at`.
    fn told_line(who: PersonId, speaker: PersonId, text: &str, at: GameTime) -> know::Held {
        use crate::hear::{normalise_with, Hearing};
        use lingua::english::{Engine, LanguageContext, LanguageEngine};
        fn nobody(_: &str) -> Option<PersonId> {
            None
        }
        let known = nobody;
        let h = Hearing { listener: who, speaker, trust: 0, now: at, known: &known, likely: None };
        let reading = Engine.analyze(text, &LanguageContext::everything()).readings.into_iter().next().expect("a reading");
        let mut held = normalise_with(&reading, &h, true, 100).expect("kept").held;
        held.evidence = Evidence::Told;
        held.confidence = Unit::from_percent(70);
        held.acquired = at;
        held
    }

    /// The leader of the run and another person of the town, who tells the leader.
    fn leader_and_a_speaker(chain: &Chain, world: &World) -> (PersonId, PersonId) {
        let leader = chain.lead.leader.who;
        let speaker = world.people.iter().map(|p| p.id).find(|&p| p != leader).unwrap();
        (leader, speaker)
    }

    #[test]
    fn a_told_shortage_starts_a_food_task() {
        let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
        let (leader, speaker) = leader_and_a_speaker(&chain, &world);
        soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY)));
        chain.day(&world, &mut life, &mut soc, &mut board, 1, &LivingReport::default());
        assert!(chain.log.iter().any(|e| matches!(e.1, Event::Reported(Measure::Food, v) if v <= 70)), "{:?}", chain.log);
        assert!(chain.lead.leader.tasks().iter().any(|t| t.cause.measure == Measure::Food), "{:?}", chain.lead.leader.tasks());
    }

    #[test]
    fn a_negated_shortage_makes_no_report() {
        let r = run(2, 0, false);
        let (leader, speaker) = leader_and_a_speaker(&r.chain, &r.world);
        let short = told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY));
        assert_eq!(told_shortage(std::slice::from_ref(&short), GameTime(GameTime::DAY)), Some(TOLD_SHORTAGE));
        // Later, the leader is told the bread is there: the shortage is negated back.
        let back = told_line(leader, speaker, "I have bread.", GameTime(2 * GameTime::DAY));
        assert_eq!(told_shortage(&[short, back], GameTime(2 * GameTime::DAY)), None);
    }

    #[test]
    fn an_old_or_doubted_claim_makes_no_report() {
        let r = run(2, 0, false);
        let (leader, speaker) = leader_and_a_speaker(&r.chain, &r.world);
        let old = told_line(leader, speaker, "I have no bread.", GameTime(0));
        assert_eq!(told_shortage(&[old], GameTime(4 * GameTime::DAY)), None, "older than three days");
        let mut doubted = told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY));
        doubted.confidence = Unit::from_percent(40);
        assert_eq!(told_shortage(&[doubted], GameTime(GameTime::DAY)), None, "a telling held at 40 percent");
    }

    #[test]
    fn a_non_food_shortage_makes_no_food_report() {
        let r = run(2, 0, false);
        let (leader, speaker) = leader_and_a_speaker(&r.chain, &r.world);
        let wood = told_line(leader, speaker, "I have no wood.", GameTime(GameTime::DAY));
        assert_eq!(told_shortage(&[wood], GameTime(GameTime::DAY)), None);
    }

    #[test]
    fn the_same_claim_does_not_pile_up() {
        let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
        let (leader, speaker) = leader_and_a_speaker(&chain, &world);
        soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY)));
        for day in 1..=2u32 {
            chain.day(&world, &mut life, &mut soc, &mut board, day, &LivingReport::default());
        }
        let food = chain.log.iter().filter(|e| matches!(e.1, Event::Reported(Measure::Food, _))).count();
        assert_eq!(food, 2, "one Food report a day, for the one claim: {:?}", chain.log);
        assert_eq!(chain.lead.leader.picture().len(), 2, "one report a measure, source and day");
    }
}
