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
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Certainty, Concept, Content, Quality, Register, SpeechPlan, Wh};

use super::me::{draw, Me};
use super::Said;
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

pub fn want(act: Act, c: Option<&Content>) -> Option<Meta> {
    match (act, c) {
        (Act::Clarify, None) => Some(Meta::Reword),
        (Act::Request, Some(c)) if c.pred == Concept::Tell && c.agent == Arg::Addressee &&
            c.patient == Arg::Speaker && c.thing == Arg::Third(2) => Some(Meta::Repeat),
        (Act::AskWh(Wh::What), Some(c)) if c.pred == Concept::Say && c.agent == Arg::Addressee && c.thing == Arg::Asked => Some(Meta::Repeat),
        (Act::Request, Some(c)) if c.pred == Concept::Say && c.agent == Arg::Addressee && !matches!(c.thing, Arg::None | Arg::Asked) && !matches!(c.thing, Arg::Thing { concept: Concept::Thing, .. }) => Some(Meta::Repeat),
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
        let unsure = |p: &SpeechPlan| p.certainty != Certainty::Sure || p.utt.content.as_ref().is_some_and(|k| k.pred == Concept::Be && k.neg && k.quality == Some(Quality::Sure));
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
                    Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(Register::Plain).said()
                } else {
                    Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Sure).no().register(a.reg).said()
                });
            }
            _ => {}
        }
    }
    Some(match meta {
        Meta::Repeat => a.again?.clone(),
        Meta::Reword => {
            let mut p = a.again.filter(|p| !matches!(p.utt.act, Act::Clarify))?.clone();
            if let Some(c) = p.utt.content.as_mut() {
                c.reason = None;
                // The worded message (`frame`) carries the reason too: the realizer then words the plan from its fields.
                c.frame = None;
            }
            p.register = Register::Plain;
            p
        }
        Meta::Sure => {
            let last = a.again?;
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
