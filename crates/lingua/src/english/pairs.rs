//! Paired composer and reader cases (packet 0L2).
//!
//! Each case builds a speech plan A, and a plan B that is equal to A except in
//! one field. The realizer must say the two differently, and the analyser, given
//! what the realizer said, must give back the changed field of A and of B. A
//! case the engine does not meet today is `#[ignore]`d with the reason; the
//! report lists how many pass. Nothing here changes how English is read or
//! written.
//!
//! Run `cargo test -p lingua pairs::pairs_report -- --nocapture`.

use super::*;

/// The field in which A and B differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diff {
    Pred,
    Agent,
    Patient,
    Thing,
    Neg,
    Time,
    Qty,
    Coins,
    Certainty,
    Act,
}

/// One pair of plans.
pub struct Case {
    pub id: &'static str,
    pub field: Diff,
    pub a: SpeechPlan,
    pub b: SpeechPlan,
    pub gap: Option<&'static str>,
}

fn thing(c: Concept) -> Arg {
    Arg::Thing { concept: c, det: Det::Bare, referent: None }
}

fn plan(act: Act, content: Option<Content>) -> SpeechPlan {
    SpeechPlan {
        utt: Utterance { act, content, cue: None },
        certainty: Certainty::Sure,
        register: Register::Plain,
        emoji: false,
    }
}

fn say(act: Act, c: Content) -> SpeechPlan {
    plan(act, Some(c))
}

/// A clause of this predicate with the speaker as the agent and a thing.
fn clause(pred: Concept, agent: Arg, what: Concept) -> Content {
    Content { agent, thing: thing(what), ..Content::new(pred) }
}

/// The value of a field in a reading, with the concept of a thing only.
fn value(field: Diff, utt: &Utterance, certainty: Certainty) -> String {
    let arg = |a: &Arg| match a {
        Arg::Thing { concept, .. } => format!("Thing({concept:?})"),
        other => format!("{other:?}"),
    };
    let c = utt.content.as_ref();
    match field {
        Diff::Act => format!("{:?}", utt.act),
        Diff::Certainty => format!("{certainty:?}"),
        Diff::Pred => c.map_or("none".into(), |c| format!("{:?}", c.pred)),
        Diff::Agent => c.map_or("none".into(), |c| arg(&c.agent)),
        Diff::Patient => c.map_or("none".into(), |c| arg(&c.patient)),
        Diff::Thing => c.map_or("none".into(), |c| arg(&c.thing)),
        Diff::Neg => c.map_or("none".into(), |c| format!("{}", c.neg)),
        Diff::Time => c.map_or("none".into(), |c| format!("{:?}", c.time)),
        Diff::Qty => c.map_or("none".into(), |c| format!("{:?}", c.qty)),
        Diff::Coins => c.map_or("none".into(), |c| format!("{:?}", c.coins)),
    }
}

/// Checks one case; `Err` says what failed.
pub fn outcome(case: &Case) -> Result<(), String> {
    outcome_by(case, |p, cx| Engine.realize(p, cx).text)
}

/// As [`outcome`], with the text of a plan said by `say` (the composer of packet 4L11 is tried so).
pub fn outcome_by(case: &Case, say: impl Fn(&SpeechPlan, &LanguageContext) -> String) -> Result<(), String> {
    let cx = LanguageContext::everything();
    let (ra, rb) = (Realization { text: say(&case.a, &cx), used: Vec::new(), lost: Vec::new() }, Realization { text: say(&case.b, &cx), used: Vec::new(), lost: Vec::new() });
    if ra.text.is_empty() || rb.text.is_empty() {
        return Err(format!("nothing said: A {:?}, B {:?}", ra.text, rb.text));
    }
    if ra.text == rb.text {
        return Err(format!("A and B are said the same: {:?}", ra.text));
    }
    let mut bad = Vec::new();
    for (name, plan, said) in [("A", &case.a, &ra.text), ("B", &case.b, &rb.text)] {
        let an = Engine.analyze(said, &cx);
        match an.readings.first() {
            None => bad.push(format!("{name} {said:?} gives no reading")),
            Some(r) => {
                let want = value(case.field, &plan.utt, plan.certainty);
                let got = value(case.field, &r.utt, r.certainty);
                if want != got {
                    bad.push(format!("{name} {said:?}: {:?} is {got}, want {want}", case.field));
                }
            }
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("; "))
    }
}

fn with_certainty(mut p: SpeechPlan, c: Certainty) -> SpeechPlan {
    p.certainty = c;
    p
}

/// A plan equal to `p` with the content changed by `f`.
fn tweak(p: &SpeechPlan, f: impl FnOnce(&mut Content)) -> SpeechPlan {
    let mut q = p.clone();
    if let Some(c) = q.utt.content.as_mut() {
        f(c);
    }
    q
}

fn gap_of(id: &str) -> Option<&'static str> {
    DECLARED.iter().find(|(g, _)| *g == id).and_then(|(_, why)| *why)
}

pub fn cases() -> Vec<Case> {
    use Concept::*;
    let sp = Arg::Speaker;
    let ad = Arg::Addressee;
    let mut v: Vec<(&'static str, Diff, SpeechPlan, SpeechPlan)> = Vec::new();

    // pred
    let a = say(Act::Assert, clause(Need, sp.clone(), Bread));
    v.push(("pred_need_want", Diff::Pred, a.clone(), tweak(&a, |c| c.pred = Want)));
    let a = say(Act::AskIf, clause(Have, ad.clone(), Axe));
    v.push(("pred_have_own", Diff::Pred, a.clone(), tweak(&a, |c| c.pred = Own)));
    let a = say(Act::Request, Content { patient: sp.clone(), ..clause(Give, ad.clone(), Axe) });
    v.push(("pred_give_lend", Diff::Pred, a.clone(), tweak(&a, |c| c.pred = Lend)));
    let a = say(Act::AskWh(Wh::What), Content { agent: ad.clone(), thing: Arg::Asked, ..Content::new(Sell) });
    v.push(("pred_sell_buy", Diff::Pred, a.clone(), tweak(&a, |c| c.pred = Buy)));
    let a = say(Act::Promise, Content { patient: ad.clone(), ..clause(Bring, sp.clone(), Bread) });
    v.push(("pred_bring_give", Diff::Pred, a.clone(), tweak(&a, |c| c.pred = Give)));

    // agent
    let a = say(Act::Assert, clause(Have, sp.clone(), Bread));
    v.push(("agent_speaker_he", Diff::Agent, a.clone(), tweak(&a, |c| c.agent = Arg::Third(0))));
    let a = say(Act::Assert, clause(Need, sp.clone(), Bread));
    v.push(("agent_speaker_addressee", Diff::Agent, a.clone(), tweak(&a, |c| c.agent = ad.clone())));
    let a = say(Act::AskIf, clause(Have, ad.clone(), Axe));
    v.push(("agent_addressee_baker", Diff::Agent, a.clone(), tweak(&a, |c| c.agent = thing(Baker))));
    let a = say(Act::Assert, clause(Eat, Arg::Third(1), Bread));
    v.push(("agent_she_they", Diff::Agent, a.clone(), tweak(&a, |c| c.agent = Arg::Third(3))));

    // patient
    let a = say(Act::Request, Content { patient: sp.clone(), ..clause(Give, ad.clone(), Bread) });
    v.push(("patient_speaker_man", Diff::Patient, a.clone(), tweak(&a, |c| c.patient = thing(Man))));
    let a = say(Act::Offer, Content { patient: ad.clone(), ..clause(Give, sp.clone(), Bread) });
    v.push(("patient_addressee_child", Diff::Patient, a.clone(), tweak(&a, |c| c.patient = thing(Child))));
    let a = say(Act::Promise, Content { patient: ad.clone(), ..clause(Bring, sp.clone(), Bread) });
    v.push(("patient_addressee_he", Diff::Patient, a.clone(), tweak(&a, |c| c.patient = Arg::Third(0))));

    // thing
    let a = say(Act::Assert, clause(Have, sp.clone(), Bread));
    v.push(("thing_bread_wheat", Diff::Thing, a.clone(), tweak(&a, |c| c.thing = thing(Wheat))));
    let a = say(Act::AskIf, clause(Have, ad.clone(), Bread));
    v.push(("thing_ask_bread_axe", Diff::Thing, a.clone(), tweak(&a, |c| c.thing = thing(Axe))));
    let a = say(Act::AskWh(Wh::HowMuch), Content { thing: thing(Bread), ..Content::new(Cost) });
    v.push(("thing_cost_bread_egg", Diff::Thing, a.clone(), tweak(&a, |c| c.thing = thing(Egg))));
    let a = say(Act::Request, Content { patient: sp.clone(), ..clause(Give, ad.clone(), Bread) });
    v.push(("thing_request_bread_salt", Diff::Thing, a.clone(), tweak(&a, |c| c.thing = thing(Salt))));
    let a = say(Act::Offer, Content { patient: ad.clone(), ..clause(Sell, sp.clone(), Bread) });
    v.push(("thing_offer_bread_milk", Diff::Thing, a.clone(), tweak(&a, |c| c.thing = thing(Milk))));

    // neg
    let a = say(Act::Assert, clause(Have, sp.clone(), Bread));
    v.push(("neg_have", Diff::Neg, a.clone(), tweak(&a, |c| c.neg = true)));
    let a = say(Act::Assert, clause(Need, sp.clone(), Work));
    v.push(("neg_need", Diff::Neg, a.clone(), tweak(&a, |c| c.neg = true)));
    let a = say(Act::AskIf, clause(Have, ad.clone(), Bread));
    v.push(("neg_ask_have", Diff::Neg, a.clone(), tweak(&a, |c| c.neg = true)));
    let a = say(Act::Assert, clause(Eat, Arg::Third(0), Bread));
    v.push(("neg_he_eats", Diff::Neg, a.clone(), tweak(&a, |c| c.neg = true)));

    // time
    let a = say(Act::Assert, Content { time: Time::Yesterday, agent: sp.clone(), ..Content::new(Go) });
    v.push(("time_go_yesterday_tomorrow", Diff::Time, a.clone(), tweak(&a, |c| c.time = Time::Tomorrow)));
    let a = say(Act::Promise, Content { time: Time::Tomorrow, patient: ad.clone(), ..clause(Bring, sp.clone(), Bread) });
    v.push(("time_promise_tomorrow_today", Diff::Time, a.clone(), tweak(&a, |c| c.time = Time::Today)));
    let a = say(Act::Request, Content { time: Time::Until(Box::new(Time::Tomorrow)), ..clause(Borrow, sp.clone(), Axe) });
    v.push(("time_borrow_until_none", Diff::Time, a.clone(), tweak(&a, |c| c.time = Time::None)));
    let a = say(Act::Assert, Content { time: Time::Today, ..clause(Need, sp.clone(), Bread) });
    v.push(("time_need_today_tomorrow", Diff::Time, a.clone(), tweak(&a, |c| c.time = Time::Tomorrow)));

    // qty
    let a = say(Act::Assert, Content { qty: Some(2), ..clause(Have, sp.clone(), Bread) });
    v.push(("qty_have_2_3", Diff::Qty, a.clone(), tweak(&a, |c| c.qty = Some(3))));
    let a = say(Act::Offer, Content { qty: Some(2), coins: Some(6), patient: ad.clone(), ..clause(Sell, sp.clone(), Bread) });
    v.push(("qty_offer_2_5", Diff::Qty, a.clone(), tweak(&a, |c| c.qty = Some(5))));
    let a = say(Act::Request, Content { qty: Some(1), patient: sp.clone(), ..clause(Give, ad.clone(), Egg) });
    v.push(("qty_request_1_4", Diff::Qty, a.clone(), tweak(&a, |c| c.qty = Some(4))));

    // coins
    let a = say(Act::Offer, Content { qty: Some(2), coins: Some(3), patient: ad.clone(), ..clause(Sell, sp.clone(), Bread) });
    v.push(("coins_offer_3_5", Diff::Coins, a.clone(), tweak(&a, |c| c.coins = Some(5))));
    let a = say(Act::Propose, Content { coins: Some(4), ..clause(Pay, sp.clone(), Bread) });
    v.push(("coins_propose_4_6", Diff::Coins, a.clone(), tweak(&a, |c| c.coins = Some(6))));
    let a = say(Act::Assert, Content { agent: sp.clone(), coins: Some(10), ..Content::new(Have) });
    v.push(("coins_have_10_20", Diff::Coins, a.clone(), tweak(&a, |c| c.coins = Some(20))));

    // certainty
    let a = say(Act::Assert, clause(Have, sp.clone(), Bread));
    v.push(("certainty_sure_think", Diff::Certainty, a.clone(), with_certainty(a.clone(), Certainty::Think)));
    v.push(("certainty_think_heard", Diff::Certainty, with_certainty(a.clone(), Certainty::Think), with_certainty(a.clone(), Certainty::Heard)));
    v.push(("certainty_sure_guess", Diff::Certainty, a.clone(), with_certainty(a.clone(), Certainty::Guess)));
    let a = say(Act::Assert, clause(Need, sp.clone(), Wood));
    v.push(("certainty_guess_heard", Diff::Certainty, with_certainty(a.clone(), Certainty::Guess), with_certainty(a.clone(), Certainty::Heard)));

    // act
    let a = say(Act::AskIf, clause(Have, ad.clone(), Bread));
    v.push(("act_askif_assert", Diff::Act, a.clone(), say(Act::Assert, a.utt.content.clone().unwrap_or_else(|| Content::new(Have)))));
    let a = say(Act::Promise, Content { patient: ad.clone(), ..clause(Bring, sp.clone(), Bread) });
    v.push(("act_promise_offer", Diff::Act, a.clone(), SpeechPlan { utt: Utterance { act: Act::Offer, ..a.utt.clone() }, ..a.clone() }));
    let a = say(Act::Request, Content { patient: sp.clone(), ..clause(Give, ad.clone(), Bread) });
    v.push(("act_request_offer", Diff::Act, a.clone(), SpeechPlan { utt: Utterance { act: Act::Offer, ..a.utt.clone() }, ..a.clone() }));
    v.push(("act_greet_farewell", Diff::Act, plan(Act::Greet, None), plan(Act::Farewell, None)));
    v.push(("act_thank_apologize", Diff::Act, plan(Act::Thank, None), plan(Act::Apologize, None)));

    v.into_iter().map(|(id, field, a, b)| Case { id, field, a, b, gap: gap_of(id) }).collect()
}

macro_rules! gap_of {
    () => {
        None
    };
    ($g:literal) => {
        Some($g)
    };
}

/// Declares one test per case; a case in `GAPS` is `#[ignore]`d with its reason.
macro_rules! pair_tests {
    ($( $id:ident $(= $gap:literal)? ),* $(,)?) => {
        $(
            #[test]
            $( #[ignore = $gap] )?
            fn $id() {
                let c = cases().into_iter().find(|c| c.id == stringify!($id)).expect("case exists");
                if let Err(e) = outcome(&c) {
                    panic!("{}: {e}", c.id);
                }
            }
        )*
        /// The ids declared as tests, with the reason when the case is a known gap.
        const DECLARED: &[(&str, Option<&str>)] = &[ $( (stringify!($id), gap_of!($($gap)?)) ),* ];
    };
}

pair_tests! {
    pred_need_want, pred_have_own, pred_give_lend, pred_sell_buy, pred_bring_give,
    agent_speaker_he, agent_speaker_addressee, agent_addressee_baker, agent_she_they,
    patient_speaker_man, patient_addressee_child, patient_addressee_he,
    thing_bread_wheat, thing_ask_bread_axe, thing_cost_bread_egg, thing_request_bread_salt, thing_offer_bread_milk,
    neg_have, neg_need, neg_ask_have, neg_he_eats,
    time_go_yesterday_tomorrow, time_promise_tomorrow_today, time_borrow_until_none, time_need_today_tomorrow,
    qty_have_2_3, qty_offer_2_5, qty_request_1_4,
    coins_offer_3_5, coins_propose_4_6, coins_have_10_20,
    certainty_sure_think, certainty_think_heard, certainty_sure_guess, certainty_guess_heard,
    act_askif_assert, act_promise_offer, act_request_offer, act_greet_farewell, act_thank_apologize,
}

#[test]
fn every_case_has_a_test() {
    let ids: Vec<&str> = cases().iter().map(|c| c.id).collect();
    assert_eq!(ids.len(), 40);
    let declared: Vec<&str> = DECLARED.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, declared);
}

/// Prints how many pairs pass and fails when a gap marker is out of step.
#[test]
fn pairs_report() {
    let all = cases();
    let mut pass = 0;
    let mut problems = Vec::new();
    for c in &all {
        let res = outcome(c);
        let status = match (&res, c.gap) {
            (Ok(()), None) => "pass",
            (Err(_), Some(_)) => "gap",
            (Ok(()), Some(_)) => "PASSES-BUT-MARKED-GAP",
            (Err(_), None) => "FAIL",
        };
        pass += usize::from(res.is_ok());
        println!("PAIR\t{}\t{:?}\t{}\t{}", c.id, c.field, status, res.err().unwrap_or_default());
        if status == "FAIL" || status == "PASSES-BUT-MARKED-GAP" {
            problems.push(format!("{} {status}", c.id));
        }
    }
    println!("PAIRS\tpass {}/{}", pass, all.len());
    assert!(problems.is_empty(), "pairs out of step with their gap markers: {problems:?}");
}
