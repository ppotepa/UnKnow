//! The flour fixture: follow-through of requests, answers, reports, trust and gifts.

use super::*;
use crate::fixtures::{self, FARMER, KEEPER};
use crate::organic::SpeechMode;

fn lines(f: &fixtures::Flour) -> Vec<(PersonId, SpeechTarget, Option<Motive>, String)> {
    f.life.chat().emissions().iter().map(|e| (e.speaker, e.target, e.motive, e.surface.clone())).collect()
}

fn coins(f: &fixtures::Flour, who: PersonId) -> u32 {
    f.life.living().expect("living").ledger.coins(crate::ledger::Account::Person(who))
}

fn flour_of(f: &fixtures::Flour, who: PersonId) -> i32 {
    admit::world_stock(f.sim.world(), &f.life.living().expect("living").things, Stuff::Flour, Holder::Person(who))
}

#[test]
fn flour_fixture_follow_through() {
    let mut f = fixtures::flour(false);
    f.life.set_speech_mode(SpeechMode::Organic);
    let (kc, fc, ff) = (coins(&f, KEEPER), coins(&f, FARMER), flour_of(&f, FARMER));
    // The purses are read as the flour sale is booked. Later in the window the keeper sells
    // loaves to the same neighbours (packet M7: hungry customers at the inn), which moves coins
    // between these purses again; the flour trade is judged by what it moved at the time.
    let mut at_sale = None;
    for _ in 0..360 {
        f.sim.advance(60);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.tick(&mut cx);
        let booked = f.life.chat().motives().outcomes().iter().any(|o| o.who == KEEPER && o.to == FARMER && matches!(o.ending, Ending::Bought { .. }));
        if at_sale.is_none() && booked {
            at_sale = Some((coins(&f, KEEPER), coins(&f, FARMER)));
        }
    }
    let said = lines(&f);
    let to = |a: PersonId, b: PersonId| said.iter().filter(|l| l.0 == a && l.1 == SpeechTarget::Person(b)).count();
    // The request is put, and the farmer answers it.
    assert!(said.iter().any(|l| l.0 == KEEPER && l.1 == SpeechTarget::Person(FARMER) && l.2 == Some(Motive::Shortage(Stuff::Flour)) && l.3.contains("flour")));
    assert!(to(FARMER, KEEPER) >= 1, "the farmer answered");
    // Nobody says "Pardon?" to an answer it understood.
    assert!(!said.iter().any(|l| l.3.contains("Pardon")), "{said:?}");
    // The same request to the same person is put at most once.
    let asks = said.iter().filter(|l| l.0 == KEEPER && l.2 == Some(Motive::Shortage(Stuff::Flour)) && l.1 == SpeechTarget::Person(FARMER)).count();
    assert_eq!(asks, 1, "{said:?}");
    // The trade: stock and coins moved together, and both sides know what they saw.
    let outcomes = f.life.chat().motives().outcomes();
    let bought = outcomes.iter().find_map(|o| match o.ending {
        Ending::Bought { qty, coins } if o.who == KEEPER && o.to == FARMER => Some((qty, coins)),
        _ => None,
    });
    let (qty, paid) = bought.unwrap_or_else(|| panic!("no sale and no reason recorded: {outcomes:?} {said:?}"));
    assert_eq!((qty, paid), (2, 6), "two for six coins: three a measure to a neighbour");
    let (kc_sale, fc_sale) = at_sale.expect("the sale is booked within the window");
    assert_eq!((kc_sale, fc_sale), (kc - paid, fc + paid));
    assert_eq!((flour_of(&f, FARMER), flour_of(&f, KEEPER)), (ff - qty as i32, qty as i32));
    assert_eq!(f.life.living().unwrap().reconcile(), Ok(()));
    let now = f.sim.now();
    let farmer_sees = f.soc.minds.state(FARMER, person_key(Stuff::Flour, FARMER), now).and_then(|v| v.value);
    assert_eq!(farmer_sees, Some(ff - qty as i32));
    let keeper_sees = f.soc.minds.state(KEEPER, place_key(Stuff::Flour, f.at.inn), now).and_then(|v| v.value);
    assert_eq!(keeper_sees, Some(qty as i32));
}

#[test]
fn answered_motive_does_not_repeat() {
    // The farmer holds none: the keeper is told so, is not made to ask again, and goes on to
    // others; when nobody is left the need is recorded as unmet. Nothing is asked twice.
    let mut f = fixtures::flour(false);
    f.life.set_speech_mode(SpeechMode::Organic);
    let l = f.life.living.as_mut().expect("living");
    let lot = l.things.held_by(FARMER).into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Stuff::Flour)).expect("a lot");
    l.things.move_to(lot, world::things::At::Held(fixtures::SMITH)).expect("moved away");
    l.things.set_owner(lot, world::things::Owner::Person(fixtures::SMITH)).expect("owned away");
    for _ in 0..(8 * 60) {
        f.sim.advance(60);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.tick(&mut cx);
    }
    let said = lines(&f);
    assert!(!said.iter().any(|l| l.3.contains("Pardon")), "{said:?}");
    let mut asked: Vec<(PersonId, SpeechTarget)> = said.iter().filter(|l| l.0 == KEEPER && l.2 == Some(Motive::Shortage(Stuff::Flour)) && l.3.contains("bring me")).map(|l| (l.0, l.1)).collect();
    let n = asked.len();
    asked.sort_by_key(|a| format!("{:?}", a.1));
    asked.dedup();
    assert_eq!(asked.len(), n, "no one was asked twice: {said:?}");
    assert!(said.iter().any(|l| l.0 == FARMER && l.1 == SpeechTarget::Person(KEEPER) && l.3.contains("don't have")), "the farmer says why: {said:?}");
    let outcomes = f.life.chat().motives().outcomes();
    assert!(outcomes.iter().any(|o| o.ending == Ending::NoStock && o.to == FARMER), "{outcomes:?}");
    // The stranger, who names his grain, is asked next and sells; the farmer, who holds none, does not.
    assert!(!outcomes.iter().any(|o| matches!(o.ending, Ending::Bought { .. }) && o.to == FARMER), "{outcomes:?} {said:?}");
    // The keeper learnt from the answer, with the farmer as the source.
    let v = f.soc.minds.state(KEEPER, person_key(Stuff::Flour, FARMER), f.sim.now()).expect("the keeper was told");
    assert_eq!((v.value, v.teller), (Some(0), Some(FARMER)));
}

#[test]
fn resident_answer_updates_listener_state_belief() {
    use crate::speech::{Utter, Volume};
    let mut f = fixtures::flour(false);
    f.life.set_speech_mode(SpeechMode::Organic);
    let key = person_key(Stuff::Flour, FARMER);
    assert!(f.soc.minds.state(KEEPER, key, f.sim.now()).is_none(), "the keeper does not know what the farmer carries");
    let stands = crate::speech::resident_stands(&f.sim);
    let from = stands[FARMER.index()];
    let id = 9000;
    let u = Utter { id, speaker: FARMER, from, text: "I have six measures of flour.".into(), volume: Volume::Say, to: Some(KEEPER) };
    {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.say(u, &mut cx);
    }
    for _ in 0..3 {
        f.sim.advance(60);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.tick(&mut cx);
    }
    let v = f.soc.minds.state(KEEPER, key, f.sim.now()).expect("the keeper heard it");
    assert_eq!((v.value, v.teller), (Some(6), Some(FARMER)));
    assert!(v.evidence < world::Evidence::Witnessed, "told, not seen");
    assert!(!lines(&f).iter().any(|l| l.3.contains("Pardon")), "an understood answer is not met with Pardon");
}
fn run_minutes(f: &mut fixtures::Flour, minutes: u32) {
    for _ in 0..minutes {
        f.sim.advance(60);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.tick(&mut cx);
    }
}

#[test]
fn heard_report_checked_moves_trust() {
    let mut f = fixtures::flour(false);
    f.life.set_speech_mode(SpeechMode::Organic);
    assert_eq!(f.soc.minds.trust(KEEPER, FARMER, TrustDomain::StockReport).successes, 0);
    let stands = crate::speech::resident_stands(&f.sim);
    let u = crate::speech::Utter { id: 9000, speaker: FARMER, from: stands[FARMER.index()], text: "I have six measures of flour.".into(), volume: crate::speech::Volume::Say, to: Some(KEEPER) };
    {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.say(u, &mut cx);
    }
    run_minutes(&mut f, 360);
    // The farmer told the keeper what she held; the sale showed the keeper the same figure.
    let t = f.soc.minds.trust(KEEPER, FARMER, TrustDomain::StockReport);
    assert_eq!((t.successes, t.failures), (1, 0), "{:?}", lines(&f));
    // Hearing her say it also told the keeper that the farmer knows her stock.
    assert!(f.soc.minds.believes_knows(KEEPER, FARMER, person_key(Stuff::Flour, FARMER)).is_some());
    // Other domains and the other direction are untouched.
    assert_eq!(f.soc.minds.trust(KEEPER, FARMER, TrustDomain::Price).successes, 0);
    assert_eq!(f.soc.minds.trust(FARMER, KEEPER, TrustDomain::StockReport).successes, 0);
}

#[test]
fn a_wrong_report_checked_lowers_trust() {
    let mut f = fixtures::flour(false);
    f.life.set_speech_mode(SpeechMode::Organic);
    let key = person_key(Stuff::Flour, FARMER);
    // The farmer says nine while she holds six; the keeper takes it in unchecked.
    let (stands, now) = (crate::speech::resident_stands(&f.sim), f.sim.now());
    let u = crate::speech::Utter { id: 9000, speaker: FARMER, from: stands[FARMER.index()], text: "I have nine measures of flour.".into(), volume: crate::speech::Volume::Say, to: Some(KEEPER) };
    {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.say(u, &mut cx);
    }
    run_minutes(&mut f, 2);
    assert_eq!(f.soc.minds.trust(KEEPER, FARMER, TrustDomain::StockReport).failures, 0, "heard, not yet checked ({now:?})");
    // A sale in her hand shows the keeper what she held.
    f.life.chat.motives_mut().note_sold(KEEPER, FARMER, Stuff::Flour, 2, 6, true, f.sim.now());
    run_minutes(&mut f, 2);
    let t = f.soc.minds.trust(KEEPER, FARMER, TrustDomain::StockReport);
    assert_eq!((t.successes, t.failures), (0, 1));
    let _ = key;
}

#[test]
fn stranger_names_his_grain() {
    let mut f = fixtures::flour(false);
    let (stands, words) = (crate::speech::resident_stands(&f.sim), |f: &mut fixtures::Flour| {
        let g = Ground { sim: &f.sim, soc: &f.soc, needs: f.life.needs.as_ref(), living: f.life.living.as_ref(), projects: &f.life.projects, stands: Vec::new(), quote: None, requests: &[] };
        f.life.chat.words(fixtures::STRANGER, &g)
    });
    let _ = stands;
    assert!(!words(&mut f).1.contains(&Concept::Wheat), "old mode keeps its vocabulary");
    let mut o = fixtures::flour(false);
    o.life.set_speech_mode(SpeechMode::Organic);
    o.life.chat.set_mode(SpeechMode::Organic);
    let (knows, says) = words(&mut o);
    assert!(knows.contains(&Concept::Wheat) && says.contains(&Concept::Wheat));
}

#[test]
fn gift_with_pending_request_raises_suspicion_in_town() {
    let mut f = fixtures::flour(false);
    f.life.set_speech_mode(SpeechMode::Organic);
    let now = f.sim.now();
    f.life.chat.set_lab(true);
    let sales = f.life.chat().counters().sales;
    // The farmer has an open request of the keeper, and a gift to give: she likes the keeper well.
    let asked = Candidate { id: 1, kind: CandKind::ExpressNeed, target: SpeechTarget::Person(KEEPER), motive: Motive::Shortage(Stuff::Wood), evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None };
    f.life.chat.motives_mut().said(FARMER, &asked, 2, now);
    f.soc.minds.adjust(FARMER, KEEPER, 100, 100, 50);
    let liking = f.soc.minds.relation(KEEPER, FARMER).liking;
    let stands = crate::speech::resident_stands(&f.sim);
    let u = crate::speech::Utter { id: 9100, speaker: KEEPER, from: stands[KEEPER.index()], text: "Can you bring me some flour?".into(), volume: crate::speech::Volume::Say, to: Some(FARMER) };
    {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.say(u, &mut cx);
    }
    run_minutes(&mut f, 6);
    let said = lines(&f);
    assert!(said.iter().any(|l| l.0 == FARMER && l.3.contains("Yes")), "she gave it: {said:?}");
    let deeds = f.life.chat.take_deed_trace();
    let applied = deeds.iter().filter(|d| d.outcome == crate::speech::DeedOutcome::Applied).collect::<Vec<_>>();
    assert_eq!(applied.iter().filter(|d| d.trigger == 9100 && matches!(d.deed, crate::reply::Deed::Gift { .. })).count(), 1, "{deeds:?}");
    let other_sales = applied.iter().filter(|d| d.trigger != 9100 && matches!(d.deed, crate::reply::Deed::Sell { .. })).count();
    assert_eq!(f.life.chat().counters().sales - sales, other_sales as u32, "{deeds:?}");
    assert!(f.life.chat().motives().suspicion(KEEPER, FARMER, f.sim.now()) > 0, "{said:?}");
    assert_eq!(f.soc.minds.relation(KEEPER, FARMER).liking, liking, "a gift read as a motive does not warm");
    // A gift without a request open warms instead (when the receiver likes the thing) or leaves no suspicion.
    let mut g = fixtures::flour(false);
    g.life.set_speech_mode(SpeechMode::Organic);
    g.soc.minds.adjust(FARMER, KEEPER, 100, 100, 50);
    g.soc.minds.adjust(KEEPER, FARMER, 100, 50, 50);
    let u = crate::speech::Utter { id: 9100, speaker: KEEPER, from: stands[KEEPER.index()], text: "Can you bring me some flour?".into(), volume: crate::speech::Volume::Say, to: Some(FARMER) };
    {
        let mut cx = Ctx { sim: &mut g.sim, soc: &mut g.soc, board: &mut g.board };
        g.life.say(u, &mut cx);
    }
    run_minutes(&mut g, 6);
    assert_eq!(g.life.chat().motives().suspicion(KEEPER, FARMER, g.sim.now()), 0);
}


#[test]
fn flour_follow_through_is_deterministic() {
    let go = || {
        let mut f = fixtures::flour(false);
        f.life.set_speech_mode(SpeechMode::Organic);
        for _ in 0..180 {
            f.sim.advance(60);
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.tick(&mut cx);
        }
        (lines(&f), f.life.chat().motives().outcomes().to_vec(), f.life.hash())
    };
    assert_eq!(go(), go());
}
