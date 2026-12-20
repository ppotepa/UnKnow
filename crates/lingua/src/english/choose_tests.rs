//! Tests of the model's first use (packet 8L1): the switch off changes nothing, and on every line
//! reads back as the plain wording does.

use super::choose::{local_calls, with_on};
use super::realize::canon;
use super::*;

fn thing(concept: Concept) -> Arg {
    Arg::Thing { concept, det: Det::Bare, referent: None }
}

fn plans() -> Vec<SpeechPlan> {
    let mk = |act, c| SpeechPlan { utt: Utterance { act, content: c, cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
    let mut v = Vec::new();
    for pred in [Concept::Need, Concept::Want] {
        for what in [Concept::Wheat, Concept::Sleep, Concept::Food, Concept::Wood] {
            let mut c = Content::new(pred);
            c.agent = Arg::Speaker;
            c.thing = thing(what);
            v.push(mk(Act::Assert, Some(c)));
        }
    }
    for w in [Concept::Morning, Concept::Day, Concept::Evening, Concept::Work] {
        let mut c = Content::new(Concept::Be);
        c.agent = Arg::Thing { concept: w, det: Det::The, referent: None };
        c.quality = Some(Quality::Fine);
        v.push(mk(Act::Assert, Some(c)));
    }
    for qty in [1u32, 3] {
        let mut c = Content::new(Concept::Bring);
        c.agent = Arg::Addressee;
        c.patient = Arg::Speaker;
        c.thing = Arg::Thing { concept: Concept::Wood, det: if qty > 1 { Det::Bare } else { Det::Some }, referent: None };
        c.qty = (qty > 1).then_some(qty);
        v.push(mk(Act::Request, Some(c)));
    }
    v
}

fn all_forms() -> Vec<String> {
    let cx = LanguageContext::everything();
    let mut out = Vec::new();
    for p in plans() {
        for ph in 0..PHRASES {
            out.push(Engine.realize_phrased(&p, &cx, Variation::default(), ph).text);
        }
    }
    out
}

#[test]
fn the_default_never_asks_the_model_and_is_repeatable() {
    let before = local_calls();
    let a = all_forms();
    let b = all_forms();
    assert_eq!(a, b);
    assert_eq!(local_calls(), before, "the switch is off: the model is not asked");
    assert!(a.iter().all(|t| !t.is_empty()));
}

/// The forms of every plan in every phrase, a plan per thread of a pool; with `on` the model chooses (the switch
/// and the call counter are per thread, so each plan sets the switch itself and reports how often the model was asked).
fn all_forms_in_parallel(on: bool) -> (Vec<String>, u64) {
    let cx = LanguageContext::everything();
    let per_plan = crate::testpar::in_parallel(&plans(), |p| {
        let forms = || (0..PHRASES).map(|ph| Engine.realize_phrased(p, &cx, Variation::default(), ph).text).collect::<Vec<String>>();
        let before = local_calls();
        let texts = if on { with_on(forms) } else { forms() };
        (texts, local_calls() - before)
    });
    (per_plan.iter().flat_map(|(t, _)| t.clone()).collect(), per_plan.iter().map(|(_, n)| n).sum())
}

#[test]
fn on_every_phrase_reads_back_as_the_plain_wording_and_the_model_was_asked() {
    let cx = LanguageContext::everything();
    let (off, _) = all_forms_in_parallel(false);
    let (on, asked) = all_forms_in_parallel(true);
    assert!(asked > 0, "with the switch on the model chooses");
    let numbered: Vec<(usize, SpeechPlan)> = plans().into_iter().enumerate().collect();
    let changed: usize = crate::testpar::in_parallel(&numbered, |(i, p)| {
        let mut changed = 0;
        let base = Engine.realize_phrased(p, &cx, Variation::default(), 0).text;
        let want = Engine.analyze(&base, &cx).readings.remove(0);
        for ph in 0..PHRASES as usize {
            let t = &on[i * PHRASES as usize + ph];
            let r = &Engine.analyze(t, &cx).readings[0];
            assert_eq!(canon(&r.utt), canon(&want.utt), "{t} / {base}");
            assert_eq!(r.certainty, want.certainty, "{t} / {base}");
            if *t != off[i * PHRASES as usize + ph] {
                changed += 1;
            }
        }
        changed
    })
    .into_iter()
    .sum();
    assert!(changed > 0, "the model changes some line");
    // Switched off again, the default is back.
    assert_eq!(all_forms(), off);
}

#[test]
fn on_is_repeatable() {
    assert_eq!(all_forms_in_parallel(true).0, all_forms_in_parallel(true).0);
}
