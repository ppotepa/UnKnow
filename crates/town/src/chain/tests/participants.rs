//! Card B06B: what a resident can show of the orders it was given, what it carried and the wage it was paid, and who cannot.
//! The records are the chain's own (`Chain::issued`, `Chain::deliveries`, `Chain::receipts`) read through `answers::tasks`, and the
//! answers go through the real registry of the families (`families::answer_traced`) on hand-written meanings, so no reading of
//! English stands between the question and the check. Written without a run: none of these has been run yet.

use super::delivery::{paid_task, refused_wage, waiting_errand};
use super::*;
use crate::answers::families::{self, Ask, Reply as Said};
use crate::answers::modes::Modes;
use crate::answers::tasks::{self, Delivered, OrderKind, Paid};
use crate::answers::works::How;
use crate::speech::Ground;
use lingua::concepts::Concept as C;
use lingua::marks::Register;
use lingua::say::Arg;
use lingua::mcl::Message;
use overmind::leader::Character;

const DAY0: GameTime = GameTime(0);

// ------------------------------------------------------------------------------------------------ the order and who gave it

/// An open Food task made by the leader of the run, and a resident who would say yes to an order for it, other than the leader and
/// than the person the next change of office would make leader (so the successor is told apart from the hand).
fn order_setup(run: &mut Run) -> (u32, PersonId, PersonId) {
    let first = run.chain.lead.leader.who;
    run.chain.lead.report(Report { measure: Measure::Food, value: 10, evidence: Evidence::Told, day: 0 });
    run.chain.lead.leader.act(0, 100);
    let task = run.chain.lead.leader.tasks()[0].clone();
    let mut probe = run.chain.clone();
    let next = probe.change_leader(&run.soc, Character::from_neuroticism(10)).expect("another person can hold the office");
    let hand = run.world.people.iter().map(|p| p.id)
        .find(|&p| p != first && p != next && run.chain.answer(&run.world, &run.life, p, task.deed, false, true) == Reply::Accept)
        .expect("a resident who says yes to an order");
    (task.id, hand, next)
}

/// The order reaches the hand on day 1 and the office changes hands on day 2.
fn ordered_then_changed(run: &mut Run) -> (u32, PersonId, PersonId, PersonId) {
    let first = run.chain.lead.leader.who;
    let (id, hand, next) = order_setup(run);
    assert!(run.chain.lead.leader.take(id, hand));
    run.chain.treasury.decrees.push((1, Decree::Order { task: id, who: hand }));
    run.chain.receive(&run.world, &mut run.life, id, hand, false, true, 1);
    let second = run.chain.change_leader(&run.soc, Character::from_neuroticism(10)).expect("another leader");
    assert_eq!(second, next, "the probe and the change agree");
    (id, hand, first, second)
}

#[test]
fn an_order_names_the_leader_who_gave_it_even_after_the_office_changes_hands() {
    let mut run = run(2, 0, false);
    let (id, hand, first, second) = ordered_then_changed(&mut run);
    let chain = &run.chain;
    assert_ne!(first, second);
    assert_eq!(chain.lead.leader.who, second);
    let orders = tasks::orders(hand, chain);
    assert_eq!(orders.len(), 1, "{orders:?}");
    // On the old code `by` was the leader in office now, the second.
    assert_eq!((orders[0].by, orders[0].day, orders[0].kind), (first, 1, OrderKind::Task(id)));
    let mine: Vec<_> = tasks::known(hand, chain, DAY0).into_iter().filter(|t| t.id == id).collect();
    assert_eq!(mine.len(), 1, "the hand knows of the task it was ordered to do");
    assert_eq!(mine[0].issuer, Some(first), "told by the leader of the day");
    // It took the order up, or it only heard it (the receiver's own answer is its character's); either way it was told by `first`.
    assert!(matches!(mine[0].known, How::TakesPart) || mine[0].known == How::Heard(first), "{:?}", mine[0].known);
}

#[test]
fn only_the_hand_the_author_and_nobody_else_know_of_an_order() {
    let mut run = run(2, 0, false);
    let (id, hand, first, second) = ordered_then_changed(&mut run);
    let chain = &run.chain;
    let outsider = run.world.people.iter().map(|p| p.id).find(|&p| ![first, second, hand].contains(&p)).expect("an outsider");
    for (who, name) in [(outsider, "an outsider"), (second, "the successor, who did not write the task")] {
        assert!(tasks::orders(who, chain).is_empty(), "{name} was told no order");
        assert!(tasks::known(who, chain, DAY0).iter().all(|t| t.id != id), "{name} has no record of the task");
    }
    let author: Vec<_> = tasks::known(first, chain, DAY0).into_iter().filter(|t| t.id == id).collect();
    assert_eq!(author.len(), 1, "the one who made the task knows it");
    assert_eq!((author[0].known, author[0].issuer), (How::Made, None), "it made the task, it was told nothing");
}

#[test]
fn an_order_that_never_reached_its_receiver_tells_it_nothing() {
    let mut run = run(2, 0, false);
    let (id, hand, _) = order_setup(&mut run);
    // The decree names someone who has left the town: the order is not delivered and no answer comes back.
    run.chain.remove(hand);
    assert!(run.chain.lead.leader.take(id, hand));
    run.chain.treasury.decrees.push((1, Decree::Order { task: id, who: hand }));
    run.chain.receive(&run.world, &mut run.life, id, hand, false, true, 1);
    assert!(run.chain.issued.iter().all(|i| i.to != hand), "nothing was issued to a person who was gone: {:?}", run.chain.issued);
    // On the old code the decree alone made it "heard".
    assert!(tasks::orders(hand, &run.chain).is_empty());
    // The books log the failure of the one who could not answer, but nobody told it of the order.
    assert!(tasks::known(hand, &run.chain, DAY0).iter().all(|t| t.issuer.is_none()), "nobody gave it the order");
}

// ------------------------------------------------------------------------------------------------ the wage and the receipt

struct Paying {
    chain: Chain,
    life: Life,
    soc: Society,
    board: Board,
    world: World,
    hand: PersonId,
    task: u32,
    wage: u32,
}

/// A paid task taken by a hand, its delivery landed and its wage refused by the empty stores (the wage is owed, nothing paid).
fn refused() -> Paying {
    let Run { mut chain, mut life, mut soc, mut board, world, .. } = run(2, 0, false);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    let task = paid_task(&mut chain, &mut life, hand);
    let wage = chain.treasury.owed.iter().find(|o| o.0 == task).expect("a wage is owed").2;
    refused_wage(&mut chain, &mut life, &mut soc, &mut board, &world, hand, task);
    Paying { chain, life, soc, board, world, hand, task, wage }
}

/// The stores can pay again and the mornings that follow pay the wage once.
fn pay(p: &mut Paying) {
    p.life.living_mut().unwrap().ledger.mint(p.chain.treasury.account, 400, crate::treasury::WHY_STORE);
    for day in 4..=9 {
        p.chain.day(&p.world, &mut p.life, &mut p.soc, &mut p.board, day, &LivingReport::default());
    }
}

fn standing(p: &Paying, who: PersonId) -> Option<tasks::Task> {
    tasks::known(who, &p.chain, DAY0).into_iter().find(|t| t.id == p.task)
}

#[test]
fn a_wage_is_receipted_only_after_the_ledger_paid_it() {
    let mut p = refused();
    // The delivery is done and the wage is owed and refused: the hand knows it carried and has not been paid.
    assert!(p.chain.receipts.iter().all(|r| r.task != p.task), "no receipt for a wage the stores refused: {:?}", p.chain.receipts);
    let task = standing(&p, p.hand).expect("the hand holds the task");
    assert_eq!(tasks::paid(p.hand, &task, &p.chain), Paid::NotYet);
    assert!(matches!(tasks::delivered(p.hand, &task, &p.chain), Delivered::Carried { moved, .. } if moved > 0), "{:?}", tasks::delivered(p.hand, &task, &p.chain));
    pay(&mut p);
    let mine: Vec<_> = p.chain.receipts.iter().filter(|r| r.task == p.task).copied().collect();
    assert_eq!(mine.len(), 1, "one wage, one receipt: {mine:?}");
    let r = mine[0];
    assert_eq!((r.payee, r.coins), (p.hand, p.wage));
    assert!(r.day >= 4, "paid on a morning after the refusal: {r:?}");
    assert!(r.backed_by(&p.life.living().unwrap().ledger), "the receipt names the real wage entry of the ledger");
    assert_eq!(p.chain.day_of_entry(r.entry), Some(r.day), "the chain knows the day of the entry it wrote");
    let task = standing(&p, p.hand).unwrap();
    assert_eq!((task.state, tasks::paid(p.hand, &task, &p.chain)), (TaskState::Done, Paid::Received(p.wage)));
}

#[test]
fn a_receipt_that_names_another_entry_is_not_backed() {
    let mut p = refused();
    pay(&mut p);
    let r = *p.chain.receipts.iter().find(|r| r.task == p.task).expect("paid");
    let ledger = &p.life.living().unwrap().ledger;
    assert!(r.backed_by(ledger));
    assert!(!crate::chain::receipt::Receipt { entry: r.entry + 1, ..r }.backed_by(ledger), "the next entry is not this wage");
    assert!(!crate::chain::receipt::Receipt { coins: r.coins + 1, ..r }.backed_by(ledger), "other coins");
    assert!(!crate::chain::receipt::Receipt { entry: usize::MAX, ..r }.backed_by(ledger), "no such entry");
}

#[test]
fn the_wage_stays_told_after_other_days_and_a_bystander_has_no_record_of_it() {
    let mut p = refused();
    pay(&mut p);
    // A digression: days go by with other tasks and other wages.
    for day in 10..=16 {
        p.chain.day(&p.world, &mut p.life, &mut p.soc, &mut p.board, day, &LivingReport::default());
    }
    assert_eq!(p.chain.receipts.iter().filter(|r| r.task == p.task).count(), 1, "still one receipt for the task");
    let task = standing(&p, p.hand).expect("still known");
    assert_eq!(tasks::paid(p.hand, &task, &p.chain), Paid::Received(p.wage));
    let leader = p.chain.lead.leader.who;
    let bystander = p.world.people.iter().map(|q| q.id).find(|&q| q != p.hand && q != leader).unwrap();
    assert!(standing(&p, bystander).is_none(), "someone who did not take the task has no record of it, so nothing to say of its wage");
    assert!(tasks::as_hand(bystander, &p.chain, DAY0).iter().all(|s| s.task.id != p.task));
}

#[test]
fn the_same_inputs_write_the_same_receipts_and_orders() {
    let go = || {
        let mut p = refused();
        pay(&mut p);
        (p.chain.receipts.clone(), p.chain.issued.clone())
    };
    let (a, b) = (go(), go());
    assert!(!a.0.is_empty(), "the run paid a wage");
    assert_eq!(a, b, "replay writes the same records");
}

// ------------------------------------------------------------------------------------------------ late and on time

#[test]
fn a_hand_whose_errand_falls_due_after_the_deadline_carries_nothing() {
    let (mut chain, mut life, world, _hand, id) = waiting_errand(&[8, 8]);
    let deadline = chain.lead.leader.task(id).unwrap().deadline;
    // Put off to two days after the deadline: the task fails on the morning after the deadline, before the errand falls due.
    chain.postponed.push((id, deadline + 2));
    for day in 0..=deadline + 3 {
        chain.lead.leader.act(day, 0);
        chain.run_errands(&world, &mut life, day);
    }
    assert_eq!(chain.lead.leader.task(id).map(|t| t.state), Some(TaskState::Failed), "{:?}", chain.lead.leader.task(id));
    assert_eq!(chain.deliveries_of(id).count(), 0, "no try was made past the deadline");
    assert_eq!(chain.moved_for(id), 0);
    assert!(!chain.log.iter().any(|e| matches!(e.1, Event::Done { task, .. } if task == id)), "no Done for a delivery that never happened");
    assert!(chain.errands.iter().all(|e| e.task != id), "the errand of a failed task is dropped");
}

#[test]
fn a_hand_on_time_has_its_delivery_and_the_day_of_every_entry_it_wrote() {
    let (mut chain, mut life, world, hand, id) = waiting_errand(&[8, 8]);
    let deadline = chain.lead.leader.task(id).unwrap().deadline;
    for day in 0..=2 {
        chain.lead.leader.act(day, 0);
        chain.run_errands(&world, &mut life, day);
    }
    let tries: Vec<_> = chain.deliveries_of(id).copied().collect();
    assert_eq!(tries.len(), 1, "{tries:?}");
    let d = tries[0];
    assert!(d.day <= deadline, "on time: day {} of {deadline}", d.day);
    assert!(d.entries.0 < d.entries.1, "the try wrote ledger entries: {d:?}");
    for entry in d.entries.0..d.entries.1 {
        assert_eq!(chain.day_of_entry(entry), Some(d.day), "entry {entry}");
    }
    assert_eq!(chain.day_of_entry(d.entries.1 + 10_000), None, "an entry the chain did not write has no day here");
    let me = tasks::Task { id, what: Deed::Bring, author: chain.lead.leader.who, recipient: None, wage: None, deadline: None, state: TaskState::Taken(hand), known: How::TakesPart, issuer: None };
    assert!(matches!(tasks::delivered(hand, &me, &chain), Delivered::Carried { day, moved, .. } if day == d.day && moved == d.moved));
}

// ------------------------------------------------------------------------------------------------ the answers

/// The town as an answer reads it: the chain and the places the chain ran in.
struct Town<'a> {
    chain: &'a Chain,
    life: &'a Life,
    soc: &'a Society,
    world: &'a World,
}

impl<'a> Town<'a> {
    fn of_run(r: &'a Run) -> Town<'a> {
        Town { chain: &r.chain, life: &r.life, soc: &r.soc, world: &r.world }
    }

    fn of_paying(p: &'a Paying) -> Town<'a> {
        Town { chain: &p.chain, life: &p.life, soc: &p.soc, world: &p.world }
    }

    /// What the resident `me` says to the meaning `line` (MCL text), asked by a visitor who is no resident.
    fn says(&self, me: PersonId, line: &str) -> Option<Said> {
        says(self, me, line)
    }
}

fn says(town: &Town, me: PersonId, line: &str) -> Option<Said> {
    let (chain, run_world) = (town.chain, town.world);
    let _ = crate::answer::old_composer();
    let sim = Sim::new(run_world.clone());
    let g = Ground { sim: &sim, soc: town.soc, needs: None, living: None, projects: town.life.projects(), stands: Vec::new(), quote: None, requests: &[] };
    let tr = crate::reply::Trade::OLD;
    let now = sim.now();
    let asker = PersonId(run_world.people.len() as u32);
    let ask = Ask { me, asker, now, heard: now, reg: Register::Plain, g: &g, memory: None, debts: &[], tr: &tr, chain: Some(chain), episodes: None, tongue: crate::test_tongue::tongue() };
    let m = Message::parse(line).expect("a meaning");
    families::answer_traced(&ask, &m, &Modes::default(), None)
}

const WHO_ASKED: &str = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Ask agent:n1 patient:n2 t:past | n1 En asked | n2 En addressee";
const WHO_TOLD_JOB: &str = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Tell agent:n1 patient:n2 topic:n3 t:past | n1 En asked | n2 En addressee | n3 En D Job";
const DID_BRING: &str = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Bring agent:n1 theme:n2 t:past a:done | n1 En addressee | n2 En D Grain";
const WERE_PAID: &str = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Pay recipient:n1 t:past a:done | n1 En addressee";

fn content(r: &Said) -> lingua::speech_plan::Content {
    r.plan.utt.content.clone().expect("a clause")
}

fn cannot_say(c: &lingua::speech_plan::Content) -> bool {
    c.pred == C::Say && c.neg
}

#[test]
fn who_asked_you_names_the_leader_who_gave_the_order_and_only_to_the_one_ordered() {
    let mut run = run(2, 0, false);
    let (id, hand, first, second) = ordered_then_changed(&mut run);
    let name = |p: PersonId| run.world.people[p.index()].name.clone();
    let town = Town::of_run(&run);
    for line in [WHO_ASKED, WHO_TOLD_JOB] {
        let said = town.says(hand, line).unwrap_or_else(|| panic!("the one ordered answers {line}"));
        let c = content(&said);
        assert_eq!(c.pred, C::Tell, "{line}");
        // On the old code this was the author of the task, and by `orders` the leader now in office.
        assert_eq!(c.agent, Arg::Name(name(first)), "{line}: the leader of the day of the order");
        assert_ne!(c.agent, Arg::Name(name(second)), "{line}");
    }
    let outsider = run.world.people.iter().map(|p| p.id).find(|&p| ![first, second, hand].contains(&p)).unwrap();
    assert!(town.says(outsider, WHO_ASKED).is_none(), "an outsider was asked by nobody: the older path answers");
    let told = town.says(outsider, WHO_TOLD_JOB).expect("the row of the job answers");
    assert!(cannot_say(&content(&told)), "and says only that it cannot say");
    let _ = id;
}

#[test]
fn did_you_bring_it_and_were_you_paid_follow_what_the_hand_carried_and_was_given() {
    let mut p = refused();
    // Before the wage: it carried, and says what moved; it has not been paid, and says so.
    let carried = Town::of_paying(&p).says(p.hand, DID_BRING).expect("the hand answers");
    let c = content(&carried);
    let task = standing(&p, p.hand).unwrap();
    let Delivered::Carried { moved, .. } = tasks::delivered(p.hand, &task, &p.chain) else { panic!("it carried") };
    assert_eq!((c.pred, c.neg, c.qty), (C::Bring, false, Some(u32::from(moved))), "it says what moved and no more");
    let unpaid = content(&Town::of_paying(&p).says(p.hand, WERE_PAID).expect("answers"));
    assert_eq!((unpaid.pred, unpaid.neg), (C::Pay, true), "owed, not paid");
    // After the wage, and after a digression of days: paid, by the receipt.
    pay(&mut p);
    for day in 10..=14 {
        p.chain.day(&p.world, &mut p.life, &mut p.soc, &mut p.board, day, &LivingReport::default());
    }
    let town = Town::of_paying(&p);
    let paid = content(&town.says(p.hand, WERE_PAID).expect("answers"));
    assert_eq!((paid.pred, paid.neg, paid.coins), (C::Pay, false, Some(p.wage)));
    // Whoever has no task of its own gives no answer here; the one who made it carried nothing.
    let leader = p.chain.lead.leader.who;
    let bystander = p.world.people.iter().map(|q| q.id).find(|&q| q != p.hand && q != leader).unwrap();
    for (who, why) in [(bystander, "a bystander"), (leader, "the leader, who only made the task")] {
        for line in [DID_BRING, WERE_PAID] {
            assert!(town.says(who, line).is_none(), "{why} has nothing to say to {line}");
        }
    }
}
