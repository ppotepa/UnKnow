//! The frame doors of `overmind` (docs/lingua.md 13.9, step 4L1h1): the public calls that take or
//! give a frame, for the callers (`town`, `app-game`) that still hold one. Every one is the
//! claim form of its name wrapped in `claim_of`. This is the one file of the crate that names the
//! frame in shipped code; 4L1h2 and 4L1h3 delete it with the last caller.
use crate::group::{group_catch_claim, group_correction_claim, group_hear_claim};
use crate::{Op, Society, Town};
use know::claim::Claim;
use kernel::{AccountId, GameTime, PersonId};
use know::Told;
use crate::spell::{token, COMPASS};
use world::{Frame, Mode, Names, Ref, Thing, When, Where};

/// Return what `who` catches of a public frame, if they hear it.
///
/// This shares the legacy distance and muffling rules without changing the
/// one-to-one `Society::exchange` path.
pub fn group_catch(
    society: &Society,
    frame: &Frame,
    who: PersonId,
    steps: u32,
    now: GameTime,
    seed: u64,
    salt: u64,
) -> Option<Frame> {
    group_catch_claim(society, &claim_of(frame), who, steps, now, seed, salt).map(|c| *c.view())
}

pub fn group_hear(
    society: &mut Society,
    from: PersonId,
    to: PersonId,
    original: Frame,
    heard: Frame,
    now: GameTime,
) -> Option<Told> {
    group_hear_claim(society, from, to, &claim_of(&original), &claim_of(&heard), now)
}

/// Choose the best firsthand frame that corrects or fills out this report.
///
/// When an account is supplied it identifies the occurrence. Without one,
/// the report must carry an exact day and place so nearby events cannot be
/// conflated. Compatible refinements sort before contradictions, then stronger
/// firsthand evidence and confidence win, with frame order as a stable tie.
pub fn group_correction(
    society: &Society,
    listener: PersonId,
    report: Frame,
    account: Option<AccountId>,
) -> Option<Frame> {
    group_correction_claim(society, listener, &claim_of(&report), account).map(|c| *c.view())
}

/// `thanks_claim` for a gift held as a frame.
pub fn thanks(me: PersonId, giver: PersonId, gift: Frame, to_me: bool) -> Vec<Op> {
    crate::hunt::thanks_claim(me, giver, &claim_of(&gift), to_me)
}

/// True when a frame of a deed is false as far as the engine knows: nobody
/// holds it as their own doing or undergoing.
impl Society {
    pub fn known_false(&self, claim: &Frame) -> bool {
        self.known_false_claim(&claim_of(claim))
    }
}

impl Town {
    /// `strength_of` for a frame (a door for callers that still hold one).
    pub fn strength(&self, claim: &Frame) -> u8 {
        self.strength_of(&Claim::from_frame(claim))
    }

    /// `add_claim` for a frame (a door for callers that still hold one).
    pub fn add(&mut self, claim: Frame, by: i8) -> u8 {
        self.add_claim(&Claim::from_frame(&claim), by)
    }
}

/// A frame as a claim: the one door.
pub fn claim_of(f: &Frame) -> Claim {
    Claim::from_frame(f)
}

/// A frame in the project's context language, with names in place of ids:
/// `kill(agent:you patient:boar place:at(p4) time:d60)`. Roles that say
/// nothing are left out; a mode other than fact wraps the frame, as in
/// `not(...)`, `maybe(...)`, `wants(edda kill(...))`, `ask(agent attack(...))`.
pub fn spell_frame(f: &Frame, n: &dyn Names) -> String {
    spell_view(f, n)
}

fn spell_ref(r: Ref, n: &dyn Names) -> String {
    match r {
        Ref::Unknown => "unknown".into(),
        Ref::Someone => "someone".into(),
        Ref::SomeBeast => "some-beast".into(),
        Ref::Unspecified => "unspecified".into(),
        Ref::Kind(k) => format!("a-{}", token(&n.kind(k))),
        Ref::Person(p) => token(&n.person(p)),
        Ref::Beast(b) => token(&n.beast(b)),
        Ref::Town => "town".into(),
    }
}

fn spell_thing(t: Thing, n: &dyn Names) -> String {
    match t {
        Thing::None => "none".into(),
        Thing::Item(i) => token(&n.item(i)),
        Thing::Coins(c) => format!("{c}-coins"),
        Thing::Fields => "fields".into(),
        Thing::Stores => "stores".into(),
        Thing::Help => "help".into(),
        Thing::Work => "work".into(),
        Thing::Feeling(f) => token(&n.feeling(f)),
    }
}

fn spell_where(w: Where, n: &dyn Names) -> String {
    match w {
        Where::Unknown => "unknown".into(),
        Where::Outside => "outside".into(),
        Where::InTown => "intown".into(),
        Where::Wild(d) => format!("wild-{}", COMPASS[usize::from(d % 8)]),
        Where::Near(p) => format!("near({})", token(&n.place(p))),
        Where::At(p) => format!("at({})", token(&n.place(p))),
    }
}

fn spell_when(t: When) -> String {
    match t {
        When::Unknown => "unknown".into(),
        When::LongAgo => "longago".into(),
        When::Lately => "lately".into(),
        When::About(d) => format!("about(d{d})"),
        When::Day(d) => format!("d{d}"),
    }
}

pub(crate) fn spell_view(f: &Frame, n: &dyn Names) -> String {
    let mut args: Vec<String> = Vec::new();
    if f.agent != Ref::Unknown {
        args.push(format!("agent:{}", spell_ref(f.agent, n)));
    }
    if f.patient != Ref::Unknown {
        args.push(format!("patient:{}", spell_ref(f.patient, n)));
    }
    if f.thing != Thing::None {
        args.push(format!("thing:{}", spell_thing(f.thing, n)));
    }
    if f.place != Where::Unknown {
        args.push(format!("place:{}", spell_where(f.place, n)));
    }
    if f.time != When::Unknown {
        args.push(format!("time:{}", spell_when(f.time)));
    }
    let body = format!("{}({})", f.verb.name(), args.join(" "));
    match f.mode {
        Mode::Fact => body,
        Mode::Not => format!("not({body})"),
        Mode::Maybe => format!("maybe({body})"),
        Mode::Wants(r) => format!("wants({} {body})", spell_ref(r, n)),
        Mode::Asks(role) => format!("ask({} {body})", role.name()),
        Mode::AsksIf => format!("askif({body})"),
    }
}

