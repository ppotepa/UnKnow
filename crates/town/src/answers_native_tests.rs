//! 6S1c proof: every shape the answers build with `Say` is worded the same from its native message as
//! from the plan the adapter would have made of it (the frame message cleared).
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Certainty, Concept, Engine, LanguageContext, LanguageEngine, Quality, Register, Time, Variation};

fn shapes() -> Vec<Say> {
    let name = || Np::Name("Mill Lane".to_string());
    let who = || Np::Name("Yora".to_string());
    vec![
        // own.rs
        Say::new(Act::Assert, Concept::Live).agent(Np::Speaker).place(name()),
        Say::new(Act::Assert, Concept::Sleep).agent(Np::Speaker).place(name()),
        Say::new(Act::Assert, Concept::WorkV).agent(Np::Speaker).place(name()),
        Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(Concept::Baker)),
        Say::new(Act::Assert, Concept::Go).agent(Np::Speaker).place(Np::Bare(Concept::Work)).ongoing(),
        Say::new(Act::Assert, Concept::Eat).agent(Np::Speaker).ongoing().place(name()),
        Say::new(Act::Assert, Concept::Stay).agent(Np::Speaker).ongoing().place(name()),
        Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite),
        // people.rs
        Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(who()).no(),
        Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::The(Concept::Baker)).no(),
        Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(who()).certainty(Certainty::Think),
        Say::new(Act::Assert, Concept::Be).agent(who()).thing(Np::The(Concept::Smith)).place(name()),
        Say::new(Act::Assert, Concept::Be).agent(who()).thing(Np::A(Concept::Farmer)),
        Say::new(Act::Assert, Concept::Live).agent(who()).place(name()),
        Say::new(Act::Assert, Concept::Be).agent(who()).quality(Quality::Fine),
        Say::new(Act::Assert, Concept::Be).agent(who()).quality(Quality::Good).no(),
        // place.rs
        Say::new(Act::Assert, Concept::Be).agent(Np::Addressee).place(name()),
        Say::new(Act::Assert, Concept::Be).agent(Np::Addressee).place(Np::The(Concept::Town)),
        Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Place)).thing(name()),
        Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Town)).thing(name()),
        Say::new(Act::Assert, Concept::Be).agent(who()).place(name()).time(Time::Today).certainty(Certainty::Think),
        Say::new(Act::Assert, Concept::Be).agent(who()).place(name()).time(Time::Yesterday).certainty(Certainty::Guess),
        Say::new(Act::Assert, Concept::Be).agent(who()).place(name()).time(Time::Day(60)).certainty(Certainty::Guess),
        Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Inn)).quality(Quality::Near),
        Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Inn)).quality(Quality::Far),
        Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Inn)).thing(Np::Name("a short walk".to_string())),
        Say::new(Act::Offer, Concept::Sleep).agent(Np::Addressee).place(name()),
        Say::new(Act::Offer, Concept::Eat).agent(Np::Addressee).place(name()),
        // news.rs, time.rs, place.rs: nothing known
        Say::bare(Act::Assert).certainty(Certainty::DontKnow),
    ]
}

#[test]
fn the_native_text_is_the_adapters_text() {
    let cx = LanguageContext::everything();
    for s in shapes() {
        let with = { use crate::answers::Said; s.clone().said() };
        let mut without = with.clone();
        if let Some(c) = without.utt.content.as_mut() {
            c.frame = None;
        }
        for phrase in [0u32, 1, 5] {
            let var = Variation { greeting: (phrase % 4) as u8, item: phrase as u8 };
            let (a, b) = (Engine.realize_phrased(&with, &cx, var, phrase), Engine.realize_phrased(&without, &cx, var, phrase));
            assert_eq!((a.text.clone(), a.lost.is_empty()), (b.text, b.lost.is_empty()), "{s:?}");
            let kept = with.utt.content.as_ref().is_some_and(|c| c.frame.is_some());
            if let Some(m) = kept.then(|| s.message()) {
                // the town words a decision from the plan its message gives back (`Said::wording`)
                let mut back = lingua::english::speech::plan_of(&lingua::english::speech::said(&without).0).0.expect("a plan");
                back.register = with.register;
                let want = Engine.realize_phrased(&back, &cx, var, phrase);
                let got = lingua::english::speech::realize_message(&m, with.register, &cx, var, phrase).expect("a plan");
                assert_eq!(got.text, want.text, "{s:?}");
            }
        }
    }
}
