//! Tests of postings, the book and the thanks for a deed.

use super::*;

pub(super) fn boar_wish() -> Claim {
    Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)))
}

/// What `who` holds of the wish and what they remember of posting.
pub(super) fn knows_posting(life: &Life, soc: &Society, who: PersonId) -> (bool, bool) {
    let remembered = life.chat.memory().of(who).iter().any(|m| m.kind == crate::memory::Kind::Deed && m.ev == crate::memory::Ev::Did && m.msg.spell().contains("Post"));
    let held = soc.minds.held_of(who).iter().any(|h| h.evidence == world::Evidence::Own && h.claim.gist().verb == "Kill");
    (remembered, held)
}

#[test]
fn the_author_and_a_backer_know_they_posted() {
    let (mut sim, mut soc, mut board, mut life, host, _) = request_up();
    assert_eq!(knows_posting(&life, &soc, host), (true, true), "the author");
    let other = PersonId((host.0 + 1) % 16);
    assert_eq!(knows_posting(&life, &soc, other), (false, false));
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    life.post_request(other, boar_wish(), 5, 0, &mut cx);
    assert_eq!(knows_posting(&life, &soc, other), (true, true), "a backer");
}

#[test]
fn with_intent_off_nothing_is_written_of_a_posting() {
    let (mut sim, mut soc, mut board, mut life, host, _) = counter(1);
    let before = soc.minds.held_of(host).len();
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    life.post_request(host, boar_wish(), 13, 0, &mut cx);
    assert_eq!(life.requests().len(), 1);
    assert_eq!(knows_posting(&life, &soc, host), (false, false));
    assert_eq!(soc.minds.held_of(host).len(), before);
}

pub(super) fn ground<'a>(sim: &'a Sim, soc: &'a Society, life: &'a Life, projects: &'a crate::project::Projects) -> crate::speech::Ground<'a> {
    crate::speech::Ground { sim, soc, needs: None, living: None, projects, stands: crate::speech::resident_stands(sim), quote: None, requests: life.requests() }
}

pub(super) fn content(pred: Concept, agent: Arg, thing: Arg) -> lingua::speech_plan::Content {
    let mut c = lingua::speech_plan::Content::new(pred);
    c.agent = agent;
    c.thing = thing;
    c
}

#[test]
fn the_notice_and_its_reward_are_answered_from_the_book() {
    use crate::answers::takeup::{reply_posted, Ask};
    let (sim, soc, _, life, host, player) = request_up();
    let projects = crate::project::Projects::new();
    let g = ground(&sim, &soc, &life, &projects);
    let thing = |c| Arg::Thing { concept: c, det: lingua::marks::Det::A, referent: None };
    let post = content(Concept::Post, Arg::Addressee, thing(Concept::Notice));
    let reward = content(Concept::Be, thing(Concept::Reward), Arg::Asked);
    let ask = |me| Ask { me, asker: player, now: sim.now(), reg: lingua::marks::Register::Plain, g: &g, again: None };
    let plan = reply_posted(&ask(host), Act::AskIf, &post).expect("the author answers");
    let said = plan.utt.content.clone().expect("a clause");
    assert_eq!((said.pred, said.coins), (Concept::Kill, None), "yes, with the work");
    let news = crate::answers::news::Ask { me: host, asker: player, now: sim.now(), reg: lingua::marks::Register::Plain, g: &g, mentioned: &[] };
    let pay = crate::answers::news::job_pay(&news, &plan).and_then(|p| p.utt.content).expect("the second part");
    assert_eq!((pay.pred, pay.coins), (Concept::Pay, Some(13)), "and what the job pays");
    let said = reply_posted(&ask(host), Act::AskWh(lingua::acts::Wh::What), &reward).and_then(|p| p.utt.content).expect("the reward");
    assert_eq!((said.pred, said.coins), (Concept::Pay, Some(13)));
    let other = PersonId((host.0 + 1) % 16);
    let said = reply_posted(&ask(other), Act::AskIf, &post).expect("another answers");
    assert!(said.utt.content.is_some_and(|c| c.pred == Concept::Post && c.neg), "one who posted none did not post");
    let said = reply_posted(&ask(other), Act::AskWh(lingua::acts::Wh::What), &reward).expect("another answers");
    let coins = said.utt.content.and_then(|c| c.coins);
    assert_eq!(coins, Some(13), "one who backs none says the reward of the only notice");
}

#[test]
fn work_is_the_request_one_backs_then_the_one_a_known_person_backs() {
    let (sim, mut soc, _board, life, host, player) = request_up();
    let me = PersonId((host.0 + 2) % 16);
    soc.minds.adjust(me, host, 60, 0, 0);
    let projects = crate::project::Projects::new();
    let g = ground(&sim, &soc, &life, &projects);
    let tr = crate::reply::Trade { intent: true, ..crate::reply::Trade::OLD };
    let said = crate::reply::work_step(me, player, &g, &tr, lingua::marks::Register::Plain).and_then(|p| p.utt.content).expect("work");
    let name = sim.world().people[host.index()].name.clone();
    assert_eq!((said.pred, said.agent), (Concept::Need, Arg::Name(name)), "another resident needs help");
    let mine = crate::reply::work_step(host, player, &g, &tr, lingua::marks::Register::Plain).and_then(|p| p.utt.content).expect("work");
    assert_eq!((mine.pred, mine.coins), (Concept::Kill, None), "the one who backs it says its work");
    let news = crate::answers::news::Ask { me: host, asker: player, now: sim.now(), reg: lingua::marks::Register::Plain, g: &g, mentioned: &[] };
    let pay = crate::answers::news::job_pay(&news, &crate::answers::news::request_work(&news).expect("work")).and_then(|p| p.utt.content).expect("its reward");
    assert_eq!(pay.coins, Some(13), "and, as the second part, its reward");
}

#[test]
fn a_taker_who_reports_the_deed_is_thanked_and_the_request_is_done() {
    let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
    say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I will kill the boar for 13 coins.");
    assert_eq!(life.request(1).and_then(|r| r.terms_of(player)).map(|t| t.answer), Some(crate::Answer::Agree));
    // the word alone is no proof while the boar troubles the town (`plausible`): the taker carries its meat
    soc.goods[player.index()].add(world::items::Item::Meat, 1);
    let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I killed the boar.");
    let text = words(&said).join(" ");
    assert!(text.contains("pay") && text.contains("13"), "thanked, with the sum: {text}");
    // the claim is held, and the settling gives the request done
    let deed = life.request(1).expect("request").deed_by(player);
    assert!(soc.minds.held_of(host).iter().any(|h| crate::claims::does(&h.claim, &deed)), "the report is held");
    // the book settles at the next tick of the people, within five game minutes
    pass(&mut sim, &mut soc, &mut board, &mut life, 305);
    assert!(life.request(1).is_some_and(|r| r.done.is_some()), "done and known");
}

#[test]
fn one_who_took_nothing_up_is_thanked_without_a_sum() {
    let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
    let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I killed the boar.");
    let text = words(&said).join(" ");
    assert!(!text.contains("pay") && !text.contains("13"), "no sum: {text}");
}

#[test]
fn a_deed_still_to_do_or_asked_about_is_not_thanked() {
    for line in ["I will kill the boar.", "Did I kill the boar?"] {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, line);
        let text = words(&said).join(" ");
        assert!(!text.to_lowercase().contains("thank"), "{line}: {text}");
    }
}

#[test]
fn meat_receipt_waits_for_the_adapter_and_preserves_delivery() {
    use crate::speech::{DeedOutcome, MeatRefusal};
    for moved in [false, true] {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        life.set_lab(true);
        soc.goods[player.index()].add(world::items::Item::Meat, 1);
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "You can have the meat.");
        let mut queue = life.take_meat_orders();
        assert_eq!(queue.len(), 1);
        let order = queue.pop().unwrap();
        assert_eq!((order.giver, order.taker), (player, host));
        assert!(life.take_meat_orders().is_empty());
        let mut traces = life.take_deed_trace();
        assert_eq!(traces.len(), 1);
        let mut expected = traces.pop().unwrap();
        assert_eq!(expected.outcome, DeedOutcome::Queued);
        let result = if moved { Ok(()) } else { Err(MeatRefusal::NotDone) };
        assert!(life.settle_meat_gift(order.id, result));
        expected.outcome = if moved { DeedOutcome::Applied } else { DeedOutcome::Rejected };
        expected.why = result.err();
        assert_eq!(life.take_deed_trace(), vec![expected]);
    }
}

#[test]
fn meat_held_out_by_one_who_carries_it_is_taken_through_a_deed() {
    for line in ["Do you want the meat?", "You can have the meat."] {
        let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
        say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, line);
        assert!(life.take_meat_gifts().is_empty(), "{line}: nothing to give without the meat");
        soc.goods[player.index()].add(world::items::Item::Meat, 1);
        let said = say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, line);
        let gifts = life.take_meat_gifts();
        if line == "Do you want the meat?" {
            assert!(gifts.is_empty(), "a question alone cannot transfer the meat");
        } else {
            assert_eq!(gifts, vec![(player, host)], "{line}: {:?}", words(&said));
        }
    }
}

#[test]
fn i_can_do_it_after_the_work_line_takes_the_request_up() {
    let (mut sim, mut soc, mut board, mut life, host, player) = request_up();
    say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "Do you have any jobs?");
    say_to(&mut sim, &mut soc, &mut board, &mut life, player, host, "I can do it.");
    assert_eq!(life.request(1).and_then(|r| r.terms_of(player)).map(|t| t.with), Some(host), "taken up");
}

#[test]
fn a_told_kill_is_not_followed_by_what_the_job_pays() {
    use crate::answers::news::{job_pay, Ask};
    let (sim, soc, _, life, host, player) = request_up();
    let projects = crate::project::Projects::new();
    let g = ground(&sim, &soc, &life, &projects);
    let news = Ask { me: host, asker: player, now: sim.now(), reg: lingua::marks::Register::Plain, g: &g, mentioned: &[] };
    let told = lingua::say::Say::new(Act::Assert, Concept::Kill).agent(lingua::say::Np::Unknown)
        .patient(lingua::say::Np::The(Concept::Boar)).verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None).plan();
    assert!(job_pay(&news, &told).is_none());
    let work = crate::answers::news::request_work(&news).expect("work line");
    assert!(job_pay(&news, &work).is_some());
}
