//! The talk about the talk (packet 3 of docs/measures/gaps.md): "Repeat that.", "What did you say?", "Pardon?",
//! "I do not understand.", "Are you sure?", "Really?", "Can you hear me?", and the bare "Ok." / "Yes." / "No." that
//! answers nothing open. The resident repeats or rewords their own last line (`Trade::again`), says how sure
//! they are of it, answers a plain yes to being heard, and meets an acknowledgement with a short one of their
//! own, never "Thank you very much."
//!
//! The reader gives one reading, `Clarify` with no content, to "Pardon?", "Repeat that." and "I do not
//! understand."; the resident cannot tell them apart, so all three are met the same way: the last line again,
//! in plain words and without its reason (the shorter form of the same thing). "What did you say?" and "Could you
//! repeat that?" are read as such and get the line again whole.
use kernel::{GameTime, PersonId};
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Quality, Register};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};

use super::me::{draw, Me};
use super::Said;
use crate::basis::Basis;
use crate::speech::Ground;

pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    /// The last line this resident said in this talk, as the plan that was worded.
    pub again: Option<&'a SpeechPlan>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Meta {
    /// Say it again, whole.
    Repeat,
    /// Say it again, shorter and plain (the reader does not tell "Pardon?" from "I do not understand.").
    Reword,
    /// "Are you sure?", "Really?", "Is that true?"
    Sure,
    /// "Can you hear me?"
    Hear,
}

/// "Wish me luck.": a wish is to be said, not a line said before.
fn wishes(c: &Content) -> bool {
    use lingua::mcl::{legend, Ent, Node};
    c.frame.as_ref().and_then(|f| f.message.as_ref()).is_some_and(|m| m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Hope")))
}

pub fn want(act: Act, c: Option<&Content>) -> Option<Meta> {
    match (act, c) {
        (Act::Clarify, None) => Some(Meta::Reword),
        (Act::Request, Some(c)) if c.pred == Concept::Tell && c.agent == Arg::Addressee &&
            c.patient == Arg::Speaker && c.thing == Arg::Third(2) => Some(Meta::Repeat),
        (Act::AskWh(Wh::What), Some(c)) if c.pred == Concept::Say && c.agent == Arg::Addressee && c.thing == Arg::Asked => Some(Meta::Repeat),
        (Act::Request, Some(c)) if c.pred == Concept::Say && c.agent == Arg::Addressee && !wishes(c) && !matches!(c.thing, Arg::None | Arg::Asked | Arg::Unknown) && !matches!(c.thing, Arg::Thing { concept: Concept::Thing, .. }) => Some(Meta::Repeat),
        // "Say that again.": what is to be said again is the line itself, which no slot of the clause holds
        (Act::Request, Some(c)) if c.pred == Concept::Say && c.agent == Arg::Addressee && c.thing == Arg::None && c.patient == Arg::None => Some(Meta::Repeat),
        (Act::Assert, Some(c)) if c.pred == Concept::Hear && c.agent == Arg::Speaker && c.neg => Some(Meta::Repeat),
        (Act::AskIf, None) => Some(Meta::Sure),
        (Act::AskIf, Some(c)) if c.pred == Concept::Be && c.agent == Arg::Addressee && c.quality == Some(Quality::Sure) => Some(Meta::Sure),
        (Act::Request, Some(c)) if c.pred == Concept::Hear && c.agent == Arg::Addressee => Some(Meta::Hear),
        _ => None,
    }
}

pub fn asks(act: Act, c: Option<&Content>) -> bool {
    want(act, c).is_some()
}

/// Under this the resident does not follow the talk (docs/lingua.md 16.5).
pub const ATTENDS_AT: u8 = 30;

/// "Are you listening?", "Did you hear me?", "Do you hear me?".
pub fn asks_attention(act: Act, c: Option<&Content>) -> bool {
    matches!((act, c), (Act::AskIf, Some(c)) if c.pred == Concept::Hear && c.agent == Arg::Addressee && !c.neg)
}

/// "Do you understand me?": the reader gives it as knowing what was just said, an empty span.
pub fn asks_understood(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    m.act == MAct::AskIf && !attrs.negative && legend::name_of(*concept) == "Know"
        && at(Role::Agent) == Some(&Node::En(Ent::Addressee)) && matches!(at(Role::Topic), Some(Node::Nx { len: 0, .. }))
}

/// The true answer from the listening level; under it, the cause the body holds.
pub fn attention(a: &Ask, listening: Option<u8>) -> (SpeechPlan, crate::basis::Basis) {
    use crate::basis::Basis;
    let reg = if a.reg == Register::Curt { Register::Plain } else { a.reg };
    if listening.unwrap_or(100) >= ATTENDS_AT {
        return (Say::bare(Act::Accept).register(reg).said(), Basis::Inferred("listening"));
    }
    match Me::of(a.me, a.asker, a.now, a.g) {
        Some(me) if me.working => (Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Busy).register(a.reg).said(), Basis::SelfModel),
        _ => (Say::bare(Act::Refuse).register(a.reg).said(), Basis::Inferred("listening")),
    }
}

/// Whether a line stated a doubt: not said as sure, or a plain "I am not sure." The ladder answers a request to say it again
/// with the doubt put another way, and a request to mend the talk leaves such a line to it.
pub fn unsure(p: &SpeechPlan) -> bool {
    p.certainty != Certainty::Sure || p.utt.content.as_ref().is_some_and(|k| k.pred == Concept::Be && k.neg && k.quality == Some(Quality::Sure))
}

/// What a request to mend the talk is answered with, by the plans of the parts of the last reply that were delivered whole
/// (card B05D). `Repeat` says exactly those parts again; `Reword` says the same parts in plainer words: the very same message
/// (every role, the reason and the doubt are kept), a plain register, and no turn of phrase of its own (`Mend::plain`). None
/// when there is nothing to go back to (a question is said again by `Repeat` and never reworded) and for a request of another kind (`Meta::Sure`, `Meta::Hear`). Pure: the plans in, the plans out; a deed is never carried.
pub fn mend(meta: Meta, last: &[SpeechPlan]) -> Option<Vec<SpeechPlan>> {
    // A request for clearer words (`Clarify`) is never said again from here.
    if last.is_empty() || last.iter().any(|p| p.utt.act == Act::Clarify) {
        return None;
    }
    let asked = last.iter().any(|p| matches!(p.utt.act, Act::AskIf | Act::AskWh(_)));
    match meta {
        // The resident's own question is said again as it was.
        Meta::Repeat => Some(last.to_vec()),
        // A question is not put in plainer words as if it were an answer.
        Meta::Reword if asked => None,
        Meta::Reword => Some(last.iter().cloned().map(|mut p| {
            p.register = Register::Plain;
            p.emoji = false;
            p
        }).collect()),
        Meta::Sure | Meta::Hear => None,
    }
}

/// "Is it true?": whether something is true, with nothing else asked.
pub(crate) fn asks_truth(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return false };
    m.act == MAct::AskIf && legend::name_of(*concept) == "Be"
        && roles.iter().any(|(r, id)| *r == Role::Quality && matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) if legend::name_of(*concept) == "True"))
}

/// What the resident thinks of what was told it, asked right after a line on its source.
pub(crate) fn of_the_told(last: &SpeechPlan) -> Option<lingua::response::Response> {
    use lingua::response::Response;
    let pred = last.utt.content.as_ref()?.pred;
    if last.utt == Response::Believed.plan(last.register).utt {
        Some(Response::Believed)
    } else {
        (pred == Concept::Tell).then_some(Response::Doubtful)
    }
}

/// "What do you mean by that?": the reader's question of what the one addressed means.
pub(crate) fn asks_meaning(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return false };
    m.act == MAct::AskWh && legend::name_of(*concept) == "Mean"
        && roles.iter().any(|(r, id)| *r == Role::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee)))
}

/// What the last line rests on: who told it, that it was seen, or why it was refused. None when there is nothing of the
/// kind, and the line is then said again.
pub(crate) fn meant(a: &Ask, on: Option<Basis>) -> Option<SpeechPlan> {
    let last = a.again?;
    if last.utt.act == Act::Refuse {
        let why = super::own::refusal_reason(a.me, a.asker, a.g, false)?;
        return crate::speech::default_tongue().plan_of(&why, a.reg);
    }
    let teller = |p: PersonId| {
        let name = a.g.sim.world().people.get(p.index())?.name.clone();
        Some(Say::new(Act::Assert, Concept::Tell).agent(Np::Name(name)).patient(Np::Speaker).time(lingua::marks::Time::Earlier).register(a.reg).said())
    };
    let held_of = a.g.soc.minds.held_of(a.me);
    let held = match on? {
        Basis::Told(p) if p != a.me && p != a.asker => return teller(p),
        Basis::Held(key) => held_of.iter().find(|h| {
            let mut hash = kernel::Hash64::new();
            h.claim.hash_into(&mut hash);
            hash.finish() == key
        }),
        Basis::Inferred("news") => {
            let news = super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
            let claim = super::news::claim_reported(&news, super::news::report_id(last))?;
            held_of.iter().find(|h| h.claim == claim)
        }
        _ => None,
    }?;
    match held.teller {
        Some(p) if p != a.me && p != a.asker => teller(p),
        _ if held.evidence >= world::Evidence::Witnessed => Some(Say::new(Act::Assert, Concept::See).agent(Np::Speaker).thing(Np::Dummy)
            .verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None).register(a.reg).said()),
        _ => None,
    }
}

/// "I didn't say a thing.": what a request about the last line is met with when there is none.
pub(crate) fn nothing_said(reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Say).agent(Np::Speaker).thing(Np::A(Concept::Thing)).no()
        .verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None).register(reg).said()
}

/// The answer to a line of this file's; none when there is nothing of their own to go back to (the caller keeps
/// its old answer: "Sorry, what do you mean?").
#[cfg(test)]
pub fn reply(a: &Ask, act: Act, c: Option<&Content>) -> Option<SpeechPlan> {
    reply_with(a, act, c, false)
}

/// As `reply`; with `ladder` "Really?" confirms a statement stood by, and "What do you mean?" after a line of
/// one's own that was not sure words the doubt another way.
pub fn reply_with(a: &Ask, act: Act, c: Option<&Content>, ladder: bool) -> Option<SpeechPlan> {
    let meta = want(act, c)?;
    if ladder {
        match (meta, a.again) {
            (Meta::Sure, Some(last)) if last.utt.act == Act::Assert && last.utt.content.is_some() && !unsure(last) => {
                // a statement stood by: "Yes." or "I am sure.", by a draw
                return Some(if draw(a.g, a.me, a.asker, a.now, 5, 2) == 0 {
                    Say::bare(Act::Accept).register(a.reg).said()
                } else {
                    Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Sure).register(a.reg).said()
                });
            }
            (Meta::Reword | Meta::Repeat, Some(last)) if unsure(last) => {
                // the doubt put another way: "I am not sure." becomes "I don't know.", and the other way round
                let said_not_sure = crate::line::negated(last);
                return Some(if said_not_sure {
                    super::nonanswer::not_known(None, Register::Plain)
                } else {
                    Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Sure).no().register(a.reg).said()
                });
            }
            _ => {}
        }
    }
    Some(match meta {
        // With nothing said yet, a request to say it again or to explain it is met with that: there is no line to give back.
        Meta::Repeat => match a.again {
            Some(p) => p.clone(),
            None => nothing_said(a.reg),
        },
        Meta::Reword if a.again.is_none() => nothing_said(a.reg),
        Meta::Reword => {
            let mut p = a.again.filter(|p| !matches!(p.utt.act, Act::Clarify))?.clone();
            if let Some(c) = p.utt.content.as_mut() {
                // The worded message (`frame`) carries the reason too: with one to leave out, the plan is worded from its fields.
                if c.reason.take().is_some() {
                    c.frame = None;
                }
                // "I said that I didn't say a thing." is, in plainer words, what was reported.
                if c.neg && c.pred == Concept::Say && c.link.as_deref().is_some_and(|l| l.op == lingua::mcl::Op::Says) {
                    c.link = None;
                    c.frame = None;
                }
            }
            p.register = Register::Plain;
            p
        }
        Meta::Sure => {
            // with nothing said before it there is nothing to be sure of: what is meant is asked
            let Some(last) = a.again else { return ladder.then(|| super::nonanswer::not_followed(None, a.reg)) };
            if last.certainty == Certainty::Sure {
                Say::bare(Act::Accept).register(a.reg).said()
            } else {
                Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Sure).no().register(a.reg).said()
            }
        }
        Meta::Hear => Say::bare(Act::Accept).register(a.reg).said(),
    })
}

/// The answer to "Ok.", "Yes.", "Sure." or "No." when nothing is open: a short acknowledgement by character and a
/// seeded draw, or no word at all from one who says little. Never thanks.
pub fn acknowledge(a: &Ask, refused: bool) -> Option<SpeechPlan> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    let n = draw(a.g, a.me, a.asker, a.now, 3, 3);
    if me.reserved() && n == 0 {
        return None;
    }
    Some(match n {
        // A "No." taken kindly; "Yes." and "Ok." are only heard.
        1 if refused && !me.reserved() => Say::new(Act::Exclaim, Concept::Be).agent(Np::Dummy).quality(Quality::Fine).register(a.reg).plan(),
        _ => Say::new(Act::Exclaim, Concept::See).agent(Np::Speaker).thing(Np::Dummy).register(a.reg).plan(),
    })
}

#[cfg(test)]
mod mend_tests {
    use super::*;
    use crate::answer::Said;

    fn said(register: Register, because: Option<Say>) -> SpeechPlan {
        let mut say = Say::new(Act::Refuse, Concept::Come).agent(Np::Speaker).register(register);
        if let Some(reason) = because {
            say = say.because(reason);
        }
        say.plan()
    }

    fn busy() -> Say {
        Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Busy)
    }

    fn message_of(plan: &SpeechPlan) -> lingua::mcl::Message {
        match Said::of(plan.clone(), None).op {
            lingua::mcl::Operation::Say { message, .. } => message,
            other => panic!("a say was expected: {other:?}"),
        }
    }

    #[test]
    fn a_request_to_follow_says_the_same_message_in_a_plainer_wording_plan() {
        let last = vec![said(Register::Polite, Some(busy())), said(Register::Warm, None)];
        let plainer = mend(Meta::Reword, &last).expect("the last parts are said again");
        assert_eq!(plainer.len(), last.len());
        for (before, after) in last.iter().zip(&plainer) {
            assert_eq!(message_of(before), message_of(after), "the meaning, the reason included, is not touched");
            assert_ne!(before.register, after.register, "the wording plan is another one");
            assert_eq!(after.register, Register::Plain);
            assert_eq!(before.certainty, after.certainty);
        }
        assert!(plainer[0].utt.content.as_ref().is_some_and(|c| c.reason.is_some()), "the reason stays: it is said in simpler words, not dropped");
    }

    #[test]
    fn a_request_to_hear_again_says_exactly_the_parts_that_were_delivered() {
        let last = vec![said(Register::Polite, Some(busy())), said(Register::Warm, None)];
        assert_eq!(mend(Meta::Repeat, &last), Some(last.clone()));
        assert_eq!(mend(Meta::Repeat, &[]), None, "nothing was said to say again");
    }

    #[test]
    fn a_question_of_their_own_or_another_kind_of_request_is_not_mended() {
        let asked = Say::new(Act::AskIf, Concept::Have).agent(Np::Addressee).thing(Np::Bare(Concept::Bread)).plan();
        assert_eq!(mend(Meta::Repeat, std::slice::from_ref(&asked)), Some(vec![asked.clone()]), "the resident's own question is said again");
        assert_eq!(mend(Meta::Reword, std::slice::from_ref(&asked)), None);
        let last = vec![said(Register::Polite, None)];
        assert_eq!(mend(Meta::Sure, &last), None);
        assert_eq!(mend(Meta::Hear, &last), None);
    }

    #[test]
    fn a_line_said_as_less_than_sure_or_as_not_sure_is_unsure_and_a_plain_assertion_is_not() {
        let have = || Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Bread));
        assert!(!unsure(&have().certainty(Certainty::Sure).plan()));
        assert!(unsure(&have().certainty(Certainty::Think).plan()));
        assert!(unsure(&have().certainty(Certainty::Guess).plan()));
        let not_sure = Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Sure).no().plan();
        assert!(unsure(&not_sure), "\"I am not sure.\" states a doubt even when its own certainty is Sure");
    }
}
