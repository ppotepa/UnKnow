//! The answer of a decision as the town keeps it (docs/lingua.md 13.6, step 3S7a): the
//! operation `Say` of MCL beside the plan the realizer says. `Said::of` makes the message and the
//! manner of a plan; `Said::wording` is "worded through the adapter": it hands the realizer a
//! plan equal to the decision's own, by way of the message when the adapter gives that plan back
//! (`Via::Adapter`) and the decision's plan when it does not (`Via::Passed`). The text cannot
//! differ either way. Not used by the town yet: 3S7b to 3S7d move the callers onto it.
#![allow(dead_code)]

use std::sync::atomic::{AtomicU8, Ordering};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Register as English;
use lingua::speech_plan::SpeechPlan;
use lingua::mcl::{Manner, Operation};

static OLD: AtomicU8 = AtomicU8::new(2);

/// Whether the old way is on: the realizer is handed the decision's own plan and not the one read
/// from the message. The switch of packet 4L11. It is read once from the environment variable
/// `UKNOWN_COMPOSER` (`old` turns it on), and [`set_old_composer`] sets it.
pub fn old_composer() -> bool {
    match OLD.load(Ordering::Relaxed) {
        2 => {
            let on = std::env::var("UKNOWN_COMPOSER").is_ok_and(|v| v == "old");
            OLD.store(u8::from(on), Ordering::Relaxed);
            crate::speech::default_tongue().apply(&lingua::bridge::Switches { composer: Some(!on), ..Default::default() });
            on
        }
        n => n == 1,
    }
}

/// Turns the old way on or off (for tests and for a binary that offers the switch).
pub fn set_old_composer(on: bool) {
    OLD.store(u8::from(on), Ordering::Relaxed);
    crate::speech::default_tongue().apply(&lingua::bridge::Switches { composer: Some(!on), ..Default::default() });
}

/// Whether a person is a man, for "he" and "she": a resident as the world says; the id past the last of them is the
/// player, a man.
pub(crate) fn sex_of(world: &world::World) -> impl Fn(&lingua::mcl::Ent) -> Option<bool> + '_ {
    move |e| match e {
        lingua::mcl::Ent::Person(n) => Some(world.people.get(*n as usize).is_none_or(|p| p.sex == world::Sex::Man)),
        _ => None,
    }
}

/// How a line was worded.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Via {
    /// The plan the adapter reads from the message is the decision's plan, field by field.
    Adapter,
    /// It is not: the decision's plan is worded, and the message rides beside it.
    Passed,
    /// A text made without a plan (a repair, a short line): it is said as it is.
    Text,
}

/// The exact age asserted by the speaker, with brevity kept apart from its meaning.
pub(crate) fn exact_age(years: u8, brief: bool, register: English) -> SpeechPlan {
    use lingua::mcl::{self, Attrs, Ent, Message, Node, NodeId, Role, Source, legend};

    let concept = |name| legend::concept(name).expect("age concepts are in the legend");
    let meaning = Message {
        act: mcl::Act::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: mcl::Certainty::Sure,
        source: Source::None,
        nodes: vec![
            Node::Ev { concept: concept("Have"), roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))], attrs: Attrs::NONE },
            Node::En(Ent::Speaker),
            Node::En(Ent::Desc { concept: concept("Year"), count: Some(u16::from(years)),
                qualities: Vec::new(), of: None, given: false }),
        ],
        names: Vec::new(),
    }.canonical();
    crate::speech::default_tongue().age_plan_for_meaning(&meaning, brief, register)
        .expect("English can word the age assertion")
}

/// One thing said: the operation that is the answer, the plan the realizer is given, and what the
/// conversion of the plan to a message left out.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Said {
    pub op: Operation,
    pub plan: SpeechPlan,
    pub lost: Vec<&'static str>,
}

impl Said {
    /// The answer for `plan`, said to the record `to` (none: to all near). Confidence is 100, the
    /// manner is the plan's register with brevity 0, and the delay is 0.
    pub fn of(plan: SpeechPlan, to: Option<u8>) -> Said {
        
        let (message, lost) = crate::speech::default_tongue().said(&plan);
        let manner = Manner { register: plan.register, brevity: 0, broken: false, cut_off: false };
        Said { op: Operation::Say { to, message, manner, delay: 0 }, plan, lost: lost.0 }
    }

    /// The same answer in another manner: the register stays the plan's, brevity, broken and cut
    /// off are the manner's. The message, the plan and the loss are not touched.
    pub fn in_manner(mut self, manner: Manner) -> Said {
        if let Operation::Say { manner: m, .. } = &mut self.op {
            *m = Manner { register: m.register, ..manner };
        }
        self
    }

    /// The manner of the answer.
    pub fn manner(&self) -> Option<Manner> {
        match &self.op {
            Operation::Say { manner, .. } => Some(*manner),
            _ => None,
        }
    }

    /// The text of the answer's message in its manner, when the manner is not whole and the
    /// composer can say the message in it; none otherwise (the whole text then stands). Joined
    /// clauses and formulas stay whole; no word of the message is added or changed.
    pub fn mannered(&self, sex: &dyn Fn(&lingua::mcl::Ent) -> Option<bool>) -> Option<String> {
        use lingua::voice::{nobody, Who};
        let Operation::Say { message, manner, .. } = &self.op else { return None };
        if lingua::voice::speech(*manner) == lingua::voice::Speech::Whole {
            return None;
        }
        // A courtesy or an exclamation is a formula ("You are welcome.", "I see."): its message says what it means ("I help
        // you."), not how it is said, so a speaker under stress says the formula, never the message.
        if matches!(self.plan.utt.act, Act::Exclaim | Act::Thank | Act::Apologize | Act::Greet | Act::Farewell) {
            return None;
        }
        // A message that lost part of the plan ("I see." has a thing no message holds) would be worded as another sentence
        // ("I see something."): a speaker under stress says the same words shortly, never other words.
        if self.lost.iter().any(|l| *l != "cue") {
            return None;
        }
        let who = Who { speaker: &lingua::mcl::Ent::Speaker, addressee: &lingua::mcl::Ent::Addressee, sex, name: &nobody };
        let style = lingua::voice::Style { contract: manner.register != English::Curt };
        crate::speech::default_tongue().say_manner(message, &who, style, *manner).ok().filter(|t| !t.trim().is_empty())
    }

    /// Whether the line was made with its own message (`Say`): the plan carries it, or the line says no clause.
    pub fn is_native(&self) -> bool {
        crate::line::is_native(&self.plan)
    }

    /// The plan to word and how it came (6L5). The realizer words the line from its message: the plan
    /// carries the line's own message when `Say` made it (`Via::Adapter`, the name kept for the record), and the
    /// message the realizer takes of a plan that has none is the adapter's (`Via::Passed`). The plan is the
    /// decision's own either way, so the text cannot differ.
    pub fn wording(&self) -> (SpeechPlan, Via) {
        (self.plan.clone(), self.wording_source())
    }

    pub(crate) fn wording_source(&self) -> Via {
        // Reading the switch sets the realizer's composer once.
        let _ = old_composer();
        if self.is_native() { Via::Adapter } else { Via::Passed }
    }

    /// The act and the predicate of the line, for counting.
    pub fn kind(&self) -> (Act, Option<Concept>) {
        (self.plan.utt.act, self.plan.utt.content.as_ref().map(|c| c.pred))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_courtesy_is_not_reworded_by_a_manner() {
        use lingua::say::{Np, Say};
        let welcome = Say::new(Act::Exclaim, Concept::HelpV).agent(Np::Speaker).patient(Np::Addressee).plan();
        let broken = Manner { register: English::Plain, brevity: 3, broken: true, cut_off: false };
        assert_eq!(Said::of(welcome, None).in_manner(broken).mannered(&|_| None), None, "a formula stays the formula under stress");
    }

    #[test]
    fn exact_age_keeps_the_compatibility_meaning_and_its_separate_brevity() {
        for brief in [false, true] {
            let plan = super::exact_age(47, brief, lingua::marks::Register::Plain);
            let t = crate::test_tongue::tongue();
            let previous = t.age_plan(47, brief, lingua::marks::Register::Plain);
            let (meaning, loss) = t.said(&plan);
            assert!(loss.0.is_empty());
            assert_eq!(meaning, t.said(&previous).0);
            assert_eq!(t.age_wording_brevity(&plan), Some(u8::from(brief)));
        }
    }
    use super::*;
    use lingua::marks::Det;
    use lingua::say::Arg;
    use lingua::speech_plan::Content;
    use lingua::mcl::answer::Operation as Op;

    fn plan(act: Act, content: Option<Content>, register: English) -> SpeechPlan {
        lingua::say::Say::of_clause(act, content.as_ref()).register(register).plan()
    }

    fn registers() -> [English; 4] {
        [English::Plain, English::Warm, English::Curt, English::Polite]
    }

    fn thing(det: Det) -> Arg {
        Arg::Thing { concept: Concept::Bread, det, referent: None }
    }

    fn have(det: Det, qty: Option<u32>) -> Content {
        let mut c = Content::new(Concept::Have);
        c.agent = Arg::Speaker;
        c.thing = thing(det);
        c.qty = qty;
        c
    }

    #[test]
    fn of_every_plan_builder_gives_a_valid_message() {
        let acts = [Act::Greet, Act::Farewell, Act::Thank, Act::Apologize, Act::Accept, Act::Refuse, Act::Clarify];
        for act in acts {
            for r in registers() {
                let said = Said::of(plan(act, None, r), Some(2));
                let Op::Say { to, message, manner, delay } = &said.op else { panic!("not a Say") };
                assert_eq!((*to, *delay, manner.brevity, manner.broken, manner.cut_off), (Some(2), 0, 0, false, false));
                assert_eq!(manner.register, r);
                assert_eq!(message.validate(), Ok(()), "{act:?}");
            }
        }
        let said = Said::of(plan(Act::Assert, Some(have(Det::The, None)), English::Plain), None);
        let Op::Say { to, message, .. } = &said.op else { panic!("not a Say") };
        assert_eq!(*to, None);
        assert_eq!(message.validate(), Ok(()));
    }

    #[test]
    fn wording_is_the_old_plan_or_an_equal_one() {
        let plans = [
            plan(Act::Greet, None, English::Warm),
            plan(Act::Thank, None, English::Polite),
            plan(Act::Assert, Some(have(Det::The, None)), English::Plain),
            plan(Act::Assert, Some(have(Det::Some, Some(10))), English::Curt),
            plan(Act::Request, Some(have(Det::Some, None)), English::Plain),
        ];
        for p in plans {
            let said = Said::of(p.clone(), None);
            let (w, via) = said.wording();
            assert_eq!(w, p);
            assert_ne!(via, Via::Text);
        }
    }

    #[test]
    fn passed_kinds_are_the_listed_ones() {
        // A greeting comes back equal; a quantity and a determiner do not (13.6, "What was measured").
        let greet = Said::of(plan(Act::Greet, None, English::Plain), None);
        assert_eq!(greet.wording().1, Via::Adapter);
        // 4L11: a quantity and a determiner come back too.
        let quantity = Said::of(plan(Act::Assert, Some(have(Det::The, Some(10))), English::Plain), None);
        assert_eq!(quantity.wording().1, Via::Adapter);
        let some = Said::of(plan(Act::Request, Some(have(Det::Some, None)), English::Plain), None);
        assert_eq!(some.wording().1, Via::Adapter);
        assert_eq!(quantity.kind(), (Act::Assert, Some(Concept::Have)));
    }
}
