use super::super::{Act, Arg, Content, Det, Engine, LanguageContext, LanguageEngine, Register, Utterance};
use super::*;
use crate::english::Certainty;

fn plan(act: Act, c: Option<Content>, register: Register) -> SpeechPlan {
    SpeechPlan { utt: Utterance { act, content: c, cue: None }, certainty: Certainty::Sure, register, emoji: false }
}

#[test]
fn every_variant_reads_back_the_same() {
    let mut cx = LanguageContext::everything();
    cx.addressee_name = Some("Ada".into());
    let mut greetings = Vec::new();
    for reg in [Register::Plain, Register::Warm, Register::Polite] {
        let p = plan(Act::Greet, None, reg);
        let base = Engine.realize(&p, &cx);
        assert_eq!(base.text, Engine.realize_varied(&p, &cx, Variation::default()).text, "variant 0 is today's wording");
        for id in 0..4u8 {
            let t = Engine.realize_varied(&p, &cx, Variation { greeting: id, item: 0, ..Default::default() }).text;
            let a = Engine.analyze(&t, &cx);
            assert_eq!(a.readings[0].utt.act, Act::Greet, "{t}");
            greetings.push(t);
        }
    }
    greetings.sort();
    greetings.dedup();
    assert!(greetings.len() >= 6, "at least three forms: {greetings:?}");
    let mut c = Content::new(Concept::Need);
    c.agent = Arg::Speaker;
    c.thing = Arg::Thing { concept: Concept::Wood, det: Det::Bare, referent: None };
    let p = plan(Act::Assert, Some(c), Register::Plain);
    let (t0, t1) = (
        Engine.realize_varied(&p, &cx, Variation { greeting: 0, item: 0, ..Default::default() }).text,
        Engine.realize_varied(&p, &cx, Variation { greeting: 0, item: 1, ..Default::default() }).text,
    );
    assert_ne!(t0, t1);
    let (a0, a1) = (Engine.analyze(&t0, &cx), Engine.analyze(&t1, &cx));
    assert_eq!(a0.readings[0].utt, a1.readings[0].utt, "{t0} / {t1}");
}

#[test]
fn wheat_flour_and_grain_keep_their_terms_and_mass_forms() {
    let mut cx = LanguageContext::everything();
    // Flour is intentionally outside the frozen villager vocabulary, but it can be spoken
    // when a speaker has learned the term.
    cx.knows.extend([Concept::Grain, Concept::Flour]);
    cx.knows.sort_unstable();
    cx.says.extend([Concept::Grain, Concept::Flour]);
    cx.says.sort_unstable();
    for (concept, word) in [
        (Concept::Wheat, "wheat"),
        (Concept::Flour, "flour"),
        (Concept::Grain, "grain"),
    ] {
        let thing = Arg::Thing { concept, det: Det::Bare, referent: None };

        let mut need = Content::new(Concept::Need);
        need.agent = Arg::Speaker;
        need.thing = thing.clone();
        let need_plan = plan(Act::Assert, Some(need), Register::Plain);
        let plain = Engine.realize_varied(&need_plan, &cx, Variation { item: 0, ..Default::default() }).text;
        let varied = Engine.realize_varied(&need_plan, &cx, Variation { item: 1, ..Default::default() }).text;
        assert_eq!(plain, format!("I need {word}."));
        assert_eq!(varied, plain, "item variation cannot rename {word}");
        assert!(!Variation::item_varies(concept));
        assert_eq!(Engine.analyze(&plain, &cx).readings[0].utt, need_plan.utt);

        let mut quantity = Content::new(Concept::Have);
        quantity.agent = Arg::Speaker;
        quantity.thing = thing.clone();
        quantity.qty = Some(3);
        let quantity_plan = plan(Act::Assert, Some(quantity), Register::Plain);
        let quantity_text = Engine.realize(&quantity_plan, &cx).text;
        assert_eq!(quantity_text, format!("I have three measures of {word}."));
        assert_eq!(Engine.analyze(&quantity_text, &cx).readings[0].utt, quantity_plan.utt);

        let mut refusal = Content::new(Concept::Have);
        refusal.agent = Arg::Speaker;
        refusal.thing = thing;
        refusal.neg = true;
        let refusal_plan = plan(Act::Assert, Some(refusal), Register::Plain);
        let refusal_text = Engine.realize(&refusal_plan, &cx).text;
        assert_eq!(refusal_text, format!("I don't have {word}."));
        assert_eq!(Engine.analyze(&refusal_text, &cx).readings[0].utt, refusal_plan.utt);
    }
    assert!(Variation::item_varies(Concept::Wood));
}

fn thing(concept: Concept) -> Arg {
    Arg::Thing { concept, det: Det::Bare, referent: None }
}

#[test]
fn every_phrase_reads_back_the_same_and_the_first_is_the_plain_wording() {
    let mut cx = LanguageContext::everything();
    cx.addressee_name = Some("Ada".into());
    let the = |concept| Arg::Thing { concept, det: Det::The, referent: None };
    let mut plans = Vec::new();
    for pred in [Concept::Need, Concept::Want] {
        for what in [Concept::Wheat, Concept::Sleep, Concept::Food] {
            let mut c = Content::new(pred);
            c.agent = Arg::Speaker;
            c.thing = if what == Concept::Sleep { thing(Concept::Sleep) } else { thing(what) };
            plans.push(plan(Act::Assert, Some(c), Register::Plain));
        }
    }
    for w in [Concept::Morning, Concept::Day, Concept::Evening, Concept::Work] {
        let mut c = Content::new(Concept::Be);
        c.agent = the(w);
        c.quality = Some(crate::english::Quality::Fine);
        plans.push(plan(Act::Assert, Some(c), Register::Plain));
    }
    for (inn, qty) in [(Concept::Inn, Some(4)), (Concept::Farm, Some(10)), (Concept::Inn, None)] {
        let mut c = Content::new(Concept::Have);
        c.agent = the(inn);
        c.thing = thing(Concept::Wood);
        c.qty = qty;
        c.neg = qty.is_none();
        let mut p = plan(Act::Assert, Some(c.clone()), Register::Plain);
        plans.push(p.clone());
        p.certainty = Certainty::Heard;
        plans.push(p);
    }
    let mut c = Content::new(Concept::Have);
    c.agent = Arg::Speaker;
    c.thing = thing(Concept::Work);
    plans.push(plan(Act::Assert, Some(c), Register::Plain));
    for qty in [1u32, 3] {
        let mut c = Content::new(Concept::Bring);
        c.agent = Arg::Addressee;
        c.patient = Arg::Speaker;
        c.thing = Arg::Thing { concept: Concept::Wood, det: if qty > 1 { Det::Bare } else { Det::Some }, referent: None };
        c.qty = (qty > 1).then_some(qty);
        plans.push(plan(Act::Request, Some(c), Register::Plain));
    }
    for reg in [Register::Plain, Register::Warm, Register::Polite] {
        plans.push(plan(Act::Greet, None, reg));
    }
    for p in &plans {
        let base = Engine.realize_varied(p, &cx, Variation::default());
        assert_eq!(base.text, Engine.realize_phrased(p, &cx, Variation::default(), 0).text, "form 0 is today's wording");
        assert_eq!(base.text, Engine.realize_phrased(p, &cx, Variation::default(), PHRASES).text);
        assert!(!Engine.analyze(&base.text, &cx).readings.is_empty(), "no reading of {:?}", base.text);
        let want = Engine.analyze(&base.text, &cx).readings[0].utt.clone();
        let mut seen = Vec::new();
        for ph in 0..PHRASES {
            let t = Engine.realize_phrased(p, &cx, Variation::default(), ph).text;
            let a = Engine.analyze(&t, &cx);
            assert!(!a.readings.is_empty(), "form {ph}: no reading of {t:?}");
            let r = &a.readings[0];
            assert_eq!(canon(&r.utt), canon(&want), "form {ph}: {t} / {}", base.text);
            assert_eq!(r.certainty, Engine.analyze(&base.text, &cx).readings[0].certainty, "form {ph}: {t}");
            assert!(marker_count(&t) <= 1, "form {ph}: two markers in {t:?}");
            assert!(p.utt.act != Act::Greet || marker_count(&t) == 0, "form {ph}: a marker in a greeting {t:?}");
            seen.push(t);
        }
        println!("FORMS {seen:?}");
        seen.sort();
        seen.dedup();
        let n = seen.len();
        assert!(n >= if p.utt.act == Act::Greet { 3 } else { 4 }, "at least three or four forms of {}: {seen:?}", base.text);
    }
}
