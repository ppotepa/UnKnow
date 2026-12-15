//! What the town did, reported for the chronicle.
//!
//! The town knows nothing of files or event numbers. Each report carries a
//! mark, its serial number over the whole run, and up to two causes, each of
//! which names an event the driver gave, an earlier report by its mark, or
//! something the chronicle itself can look up (where a person got a frame,
//! this morning's snapshot, the trouble, an entry of the board). The game's
//! journal turns each report into one line or a few, with those causes.

use kernel::{EventId, PersonId, PlaceId};
use know::claim::Claim;
use know::Told;
use overmind::Op;
use world::{Frame, Names, Thing};

use crate::board::Section;
use crate::drive::Drive;
use crate::intent::Intent;

/// What a report follows from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cause {
    None,
    /// An event the driver wrote and gave the town.
    Event(EventId),
    /// An earlier report, by its mark.
    Mark(u32),
    /// The event that gave a person this frame.
    Source(PersonId, Frame),
    /// The event a frame on the board reports: its deed, incident or quarrel.
    Claim(Frame),
    /// This morning's snapshot of the town.
    Snap,
    /// The event that began the town's trouble.
    Trouble,
    /// An entry of the board, by its id.
    Board(u32),
    /// The player's latest line in their open talk with a person (packet LIVE).
    Talk(PersonId),
}

impl Cause {
    /// The cause for an event the driver may or may not have written.
    pub fn event(id: Option<EventId>) -> Cause {
        id.map_or(Cause::None, Cause::Event)
    }
}

/// Something a person did in carrying out an intent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Set out to find a person. `SEEK edda bram`
    Seek { who: PersonId, to: PersonId },
    /// Set out for a place. `GOTO edda p3`
    Go { who: PersonId, to: PlaceId },
    /// Keeps away from a place until a day. `AVOID edda p15 until:d64`
    Avoid { who: PersonId, place: PlaceId, until: u32 },
    /// Withdrew one reason for staying away. Another reason may remain.
    Review { who: PersonId, place: PlaceId, still: bool },
    /// Asked a person and got a fuller frame, or nothing. `ASKED edda bram got:-`
    Asked { who: PersonId, of: PersonId, got: Option<Frame> },
    /// Offered a person help, work or goods. `OFFER edda bram help`
    Offered { who: PersonId, to: PersonId, thing: Thing },
    /// Gave up an intent that could not be carried out in time. `GAVEUP edda warn`
    GaveUp { who: PersonId, what: &'static str },
    /// Added coins to a request already posted. `BACK kavin r1 +5 author:cas reward:12`
    Back { who: PersonId, author: PersonId, request: u32, coins: u16, total: u16 },
    /// Offered to do what a request asks, for a reward. `TAKEUP you cas r1 ask:16`
    TakeUp { who: PersonId, with: PersonId, request: u32, ask: u16 },
    /// The one asked answered an offer to take up a request.
    /// `AGREE cas you r1 reward:16`, `COUNTER cas you r1 reward:14`, `DECLINE cas you r1`
    Answer { who: PersonId, to: PersonId, request: u32, answer: Answer, reward: u16 },
    /// Took the sum the other side countered with. `ACCEPT you cas r1 reward:14`
    Accept { who: PersonId, with: PersonId, request: u32, reward: u16 },
    /// A request is done and known to be: who did it, and who came to know. `DONE r1 by:you known:cas`
    Done { request: u32, by: PersonId, known: PersonId },
    /// Someone found that a request was claimed done falsely. `FOUNDOUT cas you r1`
    FoundOut { who: PersonId, liar: PersonId, request: u32 },
}

/// How the one asked to agree on a request answered, and how the terms stand since.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    /// Agreed: the reward is paid when the deed is done and known.
    Agree,
    /// Will pay this much and no more; the taker may accept.
    Counter,
    /// Will not have it.
    Decline,
    /// Done and paid.
    Paid,
    /// Paid on a claim that was found false.
    Lied,
    /// Someone else did it first, or the cause went away.
    Void,
}

impl Answer {
    /// The word in a line.
    pub fn word(self) -> &'static str {
        match self {
            Answer::Agree => "AGREE",
            Answer::Counter => "COUNTER",
            Answer::Decline => "DECLINE",
            Answer::Paid => "PAID",
            Answer::Lied => "LIED",
            Answer::Void => "VOID",
        }
    }
}

impl Cause {
    /// The frame the cause names (`Source` or `Claim`), as a claim.
    pub fn claim(&self) -> Option<Claim> {
        match self {
            Cause::Source(_, f) | Cause::Claim(f) => Some(Claim::from_frame(f)),
            _ => None,
        }
    }
}

impl What {
    /// The frame a report is about, as a claim: the `claim` of `Learnt`, `Told`,
    /// `Paper`, `Rumour`, `GroupTold`, `Entry` and `Deed`, the `took` of `Seen`
    /// and the `was` of `Faded`.
    pub fn claim(&self) -> Option<Claim> {
        match self {
            What::Learnt { claim, .. } | What::Told { claim, .. } | What::Paper { claim, .. } | What::Rumour { claim, .. } | What::GroupTold { claim, .. } => Some(Claim::from_frame(claim)),
            What::Seen { took, .. } => Some(Claim::from_frame(took)),
            What::Faded { was, .. } => Some(Claim::from_frame(was)),
            What::Entry { claim, .. } | What::Deed { claim, .. } => claim.as_ref().map(Claim::from_frame),
            _ => None,
        }
    }

    /// The fuller frame: `Learnt.whole`, `Told.whole` and `Faded.now`.
    pub fn whole(&self) -> Option<Claim> {
        match self {
            What::Learnt { whole, .. } | What::Told { whole, .. } => whole.as_ref().map(Claim::from_frame),
            What::Faded { now, .. } => now.as_ref().map(Claim::from_frame),
            _ => None,
        }
    }
}

impl Report {
    /// The frame of the report's `what`, as a claim.
    pub fn claim(&self) -> Option<Claim> {
        self.what.claim()
    }
}

impl Act {
    /// The one-line spelling, in the manner of the operations.
    pub fn spell(&self, n: &dyn Names) -> String {
        let name = |p: PersonId| n.person(p).split_whitespace().collect::<Vec<_>>().join("-").to_lowercase();
        match *self {
            Act::Seek { who, to } => format!("SEEK {} {}", name(who), name(to)),
            Act::Go { who, to } => format!("GOTO {} {}", name(who), n.place(to)),
            Act::Review { who, place, still } => format!("REVIEW {} {} {}", name(who), n.place(place), if still { "keep-away" } else { "resume" }),
            Act::Avoid { who, place, until } => format!("AVOID {} {} until:d{until}", name(who), n.place(place)),
            Act::Asked { who, of, got } => {
                let got = got.map_or("-".to_string(), |f| overmind::spell_claim(&Claim::from_frame(&f), n));
                format!("ASKED {} {} got:{got}", name(who), name(of))
            }
            Act::Offered { who, to, thing } => {
                let t = match thing {
                    Thing::Help => "help".to_string(),
                    Thing::Work => "work".to_string(),
                    Thing::Item(i) => n.item(i),
                    _ => "goods".to_string(),
                };
                format!("OFFER {} {} {t}", name(who), name(to))
            }
            Act::GaveUp { who, what } => format!("GAVEUP {} {what}", name(who)),
            Act::Back { who, author, request, coins, total } => format!("BACK {} r{request} +{coins} author:{} reward:{total}", name(who), name(author)),
            Act::TakeUp { who, with, request, ask } => format!("TAKEUP {} {} r{request} ask:{ask}", name(who), name(with)),
            Act::Answer { who, to, request, answer: Answer::Decline, .. } => format!("DECLINE {} {} r{request}", name(who), name(to)),
            Act::Answer { who, to, request, answer, reward } => format!("{} {} {} r{request} reward:{reward}", answer.word(), name(who), name(to)),
            Act::Accept { who, with, request, reward } => format!("ACCEPT {} {} r{request} reward:{reward}", name(who), name(with)),
            Act::Done { request, by, known } => format!("DONE r{request} by:{} known:{}", name(by), name(known)),
            Act::FoundOut { who, liar, request } => format!("FOUNDOUT {} {} r{request}", name(who), name(liar)),
        }
    }
}

/// What one report says happened.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum What {
    /// A person gained a belief; `how` says how (`saw`, `attacked`,
    /// `from:board entry:2`); `whole` is the fuller frame it merged into.
    Learnt { who: PersonId, claim: Frame, whole: Option<Frame>, how: String },
    /// A person saw a deed and took in this much of it; `new` when they did not hold it.
    Seen { who: PersonId, took: Frame, new: bool },
    /// One person told another a frame, and how it was taken.
    Told { from: PersonId, to: PersonId, claim: Frame, told: Told, whole: Option<Frame> },
    /// A remembered story, with its original teller for the developer's log.
    Tale { from: PersonId, to: PersonId, origin: PersonId, words: String },
    /// A signed account was read or delivered. It has no audible speakers.
    Paper { from: PersonId, to: PersonId, claim: Frame, told: Told },
    /// The strength of a frame in the town's talk moved.
    Rumour { claim: Frame, by: i8, before: u8, after: u8 },
    /// An operation carried out, with the value it moved.
    Op { op: Op, before: i32, after: i32 },
    /// A memory lost detail with age, or was forgotten (`now` none).
    Faded { who: PersonId, was: Frame, now: Option<Frame> },
    /// An entry put up on the board, by its id, in its section; `backers` are
    /// those who added coins to a request besides its author.
    Entry { id: u32, section: Section, claim: Option<Frame>, author: Option<PersonId>, backers: Vec<PersonId>, reward: u16, text: String },
    /// An entry taken down, and why: `old`, `ended`, `done`, `sold`, `stocked`, `back`, `over`, `expired`.
    Down { id: u32, why: &'static str },
    /// A deed done in the town's own life, as a strike at a beast by a
    /// townsperson: who, the frame when it came to something, and the rest of the line.
    Deed { who: PersonId, claim: Option<Frame>, text: String },
    /// A person read the board.
    Read { who: PersonId, entries: usize },
    /// A person formed an intent from what they learnt.
    Intent { who: PersonId, intent: Intent, score: u8, drive: Drive },
    /// A person did something to carry out an intent.
    Act(Act),
    /// One transition or reception in a group conversation.
    Group(crate::conversation::GroupEvent),
    /// What a particular listener caught from a group utterance.
    GroupTold { id: u32, from: PersonId, to: PersonId, claim: Frame, told: Told, private: bool, primary: bool },
    /// A person the player talked to left the talk: they waited `waited` game seconds
    /// for the next line, and left for `why`. `TALK_LEFT edda you why:patience waited:420`
    Waited { who: PersonId, with: PersonId, waited: u32, why: crate::wait::Why },
}

/// One report: its mark, where it happened, what, and why.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Report {
    pub mark: u32,
    pub place: Option<PlaceId>,
    pub what: What,
    pub because: [Cause; 2],
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Step;
    use world::{Ref, Verb};

    #[test]
    fn claim_readers_give_the_field_and_none_where_there_is_none() {
        let f = Frame::new(Verb::Kill).agent(Ref::Person(PersonId(1))).patient(Ref::Beast(2));
        let g = Frame::new(Verb::Attack).agent(Ref::Person(PersonId(3)));
        let who = PersonId(0);
        let learnt = What::Learnt { who, claim: f, whole: Some(g), how: String::new() };
        assert_eq!(learnt.claim().map(|c| *c.view()), Some(f));
        assert_eq!(learnt.whole().map(|c| *c.view()), Some(g));
        let faded = What::Faded { who, was: f, now: None };
        assert_eq!(faded.claim().map(|c| *c.view()), Some(f));
        assert!(faded.whole().is_none());
        let entry = What::Entry { id: 1, section: Section::News, claim: None, author: None, backers: Vec::new(), reward: 0, text: String::new() };
        assert!(entry.claim().is_none() && entry.whole().is_none());
        assert!(What::Read { who, entries: 1 }.claim().is_none());
        let r = Report { mark: 1, place: None, what: learnt, because: [Cause::Source(who, g), Cause::None] };
        assert_eq!(r.claim().map(|c| *c.view()), Some(f));
        assert_eq!(r.because[0].claim().map(|c| *c.view()), Some(g));
        assert!(r.because[1].claim().is_none());
        assert_eq!(Cause::Claim(f).claim().map(|c| *c.view()), Some(f));
        let step = Step { reports: Vec::new(), told: Some(f), speaker: None };
        assert_eq!(step.told_claim().map(|c| *c.view()), Some(f));
        assert!(Step::default().told_claim().is_none());
    }
}
