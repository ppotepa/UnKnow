//! Common work and tasks (rows 26 to 31 and 33 of the contract `family-questions.md`; packet P32c, second part).
//!
//! A pledge is not work done; a job taken is not done; done is not paid. A resident speaks only of the roads it
//! proposed or pledged to (`works::known`) and of the tasks and orders it was told of (`tasks`). What it does not hold it
//! does not say, and "nothing is being built" is never said from a short list. Row 27 ("Is the road finished?"),
//! row 32 ("What does the job pay?") stay with the older path. An order's author is named only when the record of the
//! task names one, and it is the leader who gave the order, not the one in office now (card B06B). Rows 34 and 35 ("Did you
//! bring it?", "Were you paid?") answer from what the resident itself carried and was paid (`tasks::delivered`, `tasks::paid`):
//! no record is "I can't say", never "no"; and a resident with no task of its own gives no answer here, so the older path
//! keeps every other "bring" and "pay".

use lingua::english::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept as C;
use lingua::english::Certainty;
use lingua::mcl::{legend, Act as MclAct, Aspect, Modality, Tense};
use lingua::mcl::Role;

use super::families::{cannot_say, np_person, Ask, Event, Reply, Who};
use super::projection::{self, IssuerQuery};
use super::tasks;
use super::when;
use super::works::{self, Job, Mine, Progress};

fn kind_is(w: &Who, name: &str) -> bool {
    matches!(w, Who::Kind(c) if legend::name_of(*c) == name)
}

pub(super) fn answer(a: &Ask, e: &Event) -> Option<Reply> {
    if e.negated {
        return None;
    }
    let ongoing = e.attrs.aspect == Some(Aspect::Ongoing);
    let theme = projection::who(a, e, Role::Theme);
    let agent = projection::who(a, e, Role::Agent);
    // Row 26. Look-alike: "What is Yora building?" has a named agent, and "What did you build?" is the one asked's own.
    if e.is("Build") && ongoing && agent == Who::Other && theme == Who::Asked {
        return being_built(a);
    }
    // Row 28. Look-alike: "Who is working on the market?" is another thing than the road.
    if e.is("Labour") && ongoing && agent == Who::Asked && kind_is(&theme, "Road") {
        return who_works(a);
    }
    // Row 29. Look-alike: "What does Yora need?" has a person as agent.
    if e.is("Need") && kind_is(&agent, "Road") && theme == Who::Asked {
        return still_needs(a);
    }
    // Row 30. Look-alike: "Are you helping Yora?" has a person as recipient.
    if e.is("Aid") && agent == Who::Me && ongoing && projection::who(a, e, Role::Recipient) == Who::Other && kind_is(&projection::who(a, e, Role::Place), "Road") {
        return helping(a);
    }
    // Rows 31 and 35, by `projection::issuer`. Look-alikes: "Who told you that?" has a person or a record as topic, not a
    // job; "Did you pay me?" has the one asked as the payer. "Who asked you?" is answered only by a resident that holds an order.
    match projection::issuer(a, e) {
        Some(IssuerQuery::Told) => return order_author(a),
        Some(IssuerQuery::Asked) => return last_order(a).and_then(|_| order_author(a)),
        Some(IssuerQuery::Paid) => return wage(a),
        None => {}
    }
    // Row 34. Look-alike: "Did you bring me bread?" has a recipient: that is a sale, not an errand.
    if e.is("Bring") && e.past() && matches!(e.m.act, MclAct::AskIf) && agent == Who::Me && projection::who(a, e, Role::Recipient) == Who::Other {
        return delivery(a);
    }
    // Row 33. Look-alike: "When did you do it?" is past and has an agent.
    if e.is("Do") && e.future() && e.attrs.modality == Modality::Must && agent == Who::Other && projection::who(a, e, Role::Time) == Who::Asked {
        return deadline(a);
    }
    None
}

/// The road the resident speaks of: one still going (not done), else the last it knows.
fn road(a: &Ask) -> Option<Job> {
    let mut jobs = works::known(a.me, a.g, a.now);
    jobs.sort_by_key(|j| (matches!(works::progress(j), Some(Progress::Done) | None), j.id));
    jobs.into_iter().next()
}

/// The article of a thing spoken of (docs/lingua.md 22.16): "the" for a thing already mentioned in the talk or the one of its
/// kind the canon has, else "a". Nobody here keeps the mentions of a talk yet, so `mentioned` is what the caller knows.
pub(crate) fn np_for(world: &world::World, concept: C, mentioned: bool) -> Np {
    let unique = world.canon.by_concept(legend::name_of(concept.mcl())).len() == 1;
    if mentioned || unique {
        Np::The(concept)
    } else {
        Np::A(concept)
    }
}

fn the_road() -> Np {
    Np::The(C::Road)
}

/// Row 26: what is being built, among what it knows. It does not say that nothing is.
fn being_built(a: &Ask) -> Option<Reply> {
    let Some(job) = road(a) else { return cannot_say(a) };
    match works::progress(&job) {
        Some(Progress::Begun | Progress::GoingOn | Progress::StandingStill) => {
            Reply::of(Say::new(Act::Assert, C::Build).agent(Np::Unknown).thing(Np::A(C::Road)).ongoing().register(a.reg))
        }
        _ => cannot_say(a),
    }
}

/// How the resident itself stands to the road: working at it, pledged to it, or not.
fn my_part(a: &Ask, job: Option<&Job>) -> Say {
    let work = Say::new(Act::Assert, C::WorkV).agent(Np::Speaker).place(the_road()).register(a.reg);
    match job.map(|j| j.mine) {
        Some(Mine::Works) => work.ongoing(),
        // A pledge is not work done: it is said as what it will do.
        Some(Mine::Pledged) => work.verb_group(Some(Tense::Future), None, Modality::None),
        _ => work.negated(true).ongoing(),
    }
}

/// Row 28: only what it knows of itself. Others at the road are not known to it.
fn who_works(a: &Ask) -> Option<Reply> {
    let job = road(a)?;
    if job.mine == Mine::Neither {
        return cannot_say(a);
    }
    Reply::of(my_part(a, Some(&job)))
}

/// Row 30: its own part is always known to it.
fn helping(a: &Ask) -> Option<Reply> {
    Reply::of(my_part(a, road(a).as_ref()))
}

/// Row 29: what the road lacks, for one who takes part.
fn still_needs(a: &Ask) -> Option<Reply> {
    let Some(job) = road(a) else { return cannot_say(a) };
    let Some(needs) = works::needs(a.me, &job, a.g) else { return cannot_say(a) };
    let need = |c: C| Say::new(Act::Assert, C::Need).agent(the_road()).thing(Np::Bare(c)).register(a.reg);
    match (needs.hands, needs.tool.map(crate::concepts::eng_of_thing)) {
        (true, Some(tool)) => Reply::of(need(C::Help).link(lingua::mcl::Op::And, vec![need(tool)], None)),
        (true, None) => Reply::of(need(C::Help)),
        (false, Some(tool)) => Reply::of(need(tool)),
        (false, None) => cannot_say(a),
    }
}

/// The order the resident was last told of, with its task when the chain knows it.
fn last_order(a: &Ask) -> Option<(tasks::Order, Option<tasks::Task>)> {
    let chain = a.chain?;
    let order = tasks::orders(a.me, chain).into_iter().max_by_key(|o| o.day)?;
    let task = match order.kind {
        tasks::OrderKind::Task(id) => tasks::known(a.me, chain, a.now).into_iter().find(|t| t.id == id),
        _ => None,
    };
    Some((order, task))
}

/// Row 31: whom the order came from: the leader who gave it, as the chain wrote it when the order reached the resident.
fn order_author(a: &Ask) -> Option<Reply> {
    let Some((order, Some(_))) = last_order(a) else { return cannot_say(a) };
    let by = np_person(a, order.by)?;
    Reply::of(Say::new(Act::Assert, C::Tell).agent(by).patient(Np::Speaker).thing(Np::The(C::Job)).verb_group(Some(Tense::Past), None, Modality::None).register(a.reg))
}

/// The task the resident was last a hand of, with what it carried and was paid; None when it has none (and the older path answers).
fn my_standing(a: &Ask) -> Option<tasks::Standing> {
    tasks::as_hand(a.me, a.chain?, a.now).into_iter().next()
}

/// Row 34: what the resident itself carried. A partial move says only what moved; a task it holds and has not carried is "no";
/// one it cannot tell (a record the chain no longer keeps, a task it only made) is "I can't say".
fn delivery(a: &Ask) -> Option<Reply> {
    let standing = my_standing(a)?;
    let said = |s: Say| s.agent(Np::Speaker).verb_group(Some(Tense::Past), None, Modality::None).register(a.reg);
    match standing.delivered {
        tasks::Delivered::Carried { goods, moved, .. } => {
            let carried = Say::new(Act::Assert, C::Bring);
            Reply::of(said(match goods.filter(|_| moved > 0) {
                Some(kind) => carried.thing(Np::Bare(crate::concepts::eng_of_thing(kind))).qty(u32::from(moved)),
                None => carried,
            }))
        }
        tasks::Delivered::NotYet => Reply::of(said(Say::new(Act::Assert, C::Bring).negated(true))),
        tasks::Delivered::NoRecord => cannot_say(a),
    }
}

/// Row 35: what the resident was paid, from the receipt of its wage. The payer is not named: a receipt is the resident's own coins.
fn wage(a: &Ask) -> Option<Reply> {
    let standing = my_standing(a)?;
    let paid = |s: Say| s.patient(Np::Speaker).verb_group(Some(Tense::Past), None, Modality::None).register(a.reg);
    match standing.paid {
        tasks::Paid::Received(coins) => Reply::of(paid(Say::new(Act::Assert, C::Pay).agent(Np::Unknown).coins(coins))),
        tasks::Paid::NotYet => Reply::of(paid(Say::new(Act::Assert, C::Pay).agent(Np::Unknown).negated(true))),
        tasks::Paid::NoRecord => cannot_say(a),
    }
}

/// "What happened to the bread?" (`Form::TaskOutcome`): where the errand for that good stands, as the one asked knows it
/// (`tasks::outcome`). A bystander, or a good no errand of its own is for, gets "I can't say", never a guess.
pub(crate) fn task_outcome(a: &Ask, good: C) -> Option<Reply> {
    let Some(chain) = a.chain else { return cannot_say(a) };
    let tasks::Outcome::Known { stage, hand } = tasks::outcome(a.me, chain, a.now, good) else { return cannot_say(a) };
    let who = if hand { Np::Speaker } else { Np::Unknown };
    let past = Some(Tense::Past);
    let line = |s: Say| s.agent(who.clone()).thing(Np::Bare(good)).register(a.reg);
    let said = match stage {
        tasks::Stage::NotStarted => line(Say::new(Act::Assert, C::Bring).negated(true).verb_group(past, None, Modality::None)),
        tasks::Stage::UnderWay => line(Say::new(Act::Assert, C::Bring).ongoing()),
        tasks::Stage::Delivered(carried) => {
            let said = Say::new(Act::Assert, C::Bring).verb_group(past, None, Modality::None);
            line(match carried {
                Some(amount) => said.qty(u32::from(amount.moved)),
                None => said,
            })
        }
        tasks::Stage::Short(amount) => {
            let brought = line(Say::new(Act::Assert, C::Bring).qty(u32::from(amount.moved)).verb_group(past, None, Modality::None));
            let rest = line(Say::new(Act::Assert, C::Bring).qty(u32::from(amount.requested.saturating_sub(amount.moved)))
                .negated(true).verb_group(past, None, Modality::None));
            brought.link(lingua::mcl::Op::And, vec![rest], None)
        }
        tasks::Stage::Failed => line(Say::new(Act::Assert, C::Bring).negated(true).verb_group(past, None, Modality::Can)),
    };
    Reply::of(said)
}

/// Row 33: the deadline, known to the author alone; the order names the deed and not the day.
fn deadline(a: &Ask) -> Option<Reply> {
    let chain = a.chain?;
    let Some(day) = tasks::known(a.me, chain, a.now).into_iter().filter_map(|t| t.deadline).max() else { return cannot_say(a) };
    let when = when::day_word(u64::from(day), a.now)?;
    Reply::of(Say::new(Act::Assert, C::Do).agent(Np::Addressee).thing(Np::The(C::Job)).time(when)
        .verb_group(Some(Tense::Future), None, Modality::Must).certainty(Certainty::Sure).register(a.reg))
}

/// Whether the event is of this family's rows (26 to 31, 33), by concept and roles only.
pub(super) fn mine(e: &Event) -> bool {
    !e.negated
        && (e.is("Build")
            || (e.is("Labour") && projection::asks(e, Role::Agent))
            || (e.is("Need") && projection::asks(e, Role::Theme) && !projection::is_me(e, Role::Agent))
            || (e.is("Aid") && projection::is_me(e, Role::Agent) && projection::has(e, Role::Place))
            || (e.is("Tell") && projection::asks(e, Role::Agent))
            || (e.is("Ask") && projection::asks(e, Role::Agent) && (projection::is_me(e, Role::Patient) || projection::is_me(e, Role::Recipient)))
            || (e.is("Bring") && projection::is_me(e, Role::Agent) && !projection::has(e, Role::Recipient))
            || (e.is("Pay") && !projection::is_me(e, Role::Agent) && (projection::is_me(e, Role::Recipient) || projection::is_me(e, Role::Patient)))
            || (e.is("Do") && e.future() && projection::asks(e, Role::Time)))
}
