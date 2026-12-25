//! How the resident knows, who says so, and whether it holds a claim true (packet P29c, commit 2).
//!
//! The resident holds reports and what it saw; the world's fact is never read here. A claim is answered from `know`
//! (`Minds::held`, `sources_of` through `claims::stands`): what it saw is said as seen, what it was told is said with
//! the teller named when the asker may be given the name (a person the resident has not met is "somebody"), and two
//! reports that disagree are told as two reports, each with its holder, and the resident's own view apart, with the
//! certainty `news.rs` gives. Nothing in the minds says a source was told in confidence, so no source is withheld on
//! that account; the name rule of `day::nameable` is one rule, and `telling` is the other: one who holds the claim and
//! is wary of the asker, or whose claim is of a home or a farm, refuses (`Telling::Withheld`), which is a different
//! decision from one who holds nothing ("I can't say.") and from one who saw it. The caller gives the claim the question is about
//! (the claim last told or asked in the talk); this file reads no question message.

use kernel::PersonId;
use know::claim::Claim;
use lingua::response::Response;
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept as C;
use lingua::marks::Certainty;
use lingua::mcl::{Ent, Modality, Node, Op, Tense};
use world::{Evidence, PlaceKind};

use super::claims::{self, Stands};
use super::families::{cannot_say, disclosed_person, resting, Ask, Reply};
use super::news::{SURE_AT, THINK_AT};
use crate::memory::Ev;
use crate::basis::{Basis, Origin};
use crate::reply::Known;

/// How wary of the asker a resident is from here on (`Trade::suspicion`, 0 to 100): it keeps back what it holds of others.
const WARY_FROM: i32 = 60;

/// How the one asked stands to telling where a claim comes from (docs/lingua.md 22.16, card B05C). Three different
/// decisions for the same question: one who saw it, one who holds nothing about it, and one who holds it and keeps it back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Telling {
    /// It saw the claim, or did it.
    Saw,
    /// It holds the claim from what it was told.
    Told,
    /// It holds nothing that bears on the claim.
    Uninformed,
    /// It holds the claim and does not say: the claim is of a home or a farm, or it is wary of the asker.
    Withheld,
}

/// The claim names a home or a farm: a private place, never given away (as `day::withheld` keeps it from the account).
fn private_place(a: &Ask, claim: &Claim) -> bool {
    let world = a.g.sim.world();
    claim.message().nodes.iter().any(|n| matches!(n, Node::En(Ent::Place(l))
        if world.places.get(*l as usize).is_some_and(|p| p.id.0 == *l && matches!(p.kind, PlaceKind::Home | PlaceKind::Farm))))
}

/// How the resident stands to telling `claim`, from what it holds and who asks. Nothing held is `Uninformed` whoever asks:
/// a resident cannot keep back what it does not have.
pub(crate) fn telling(a: &Ask, claim: &Claim) -> Telling {
    let held = crate::answers::hush::held(&a.g.soc.minds, a.me, claim);
    if held.is_none() && claims::stands(a.me, claim, a.g) == Stands::Unknown {
        return Telling::Uninformed;
    }
    if a.tr.suspicion >= WARY_FROM || private_place(a, claim) {
        return Telling::Withheld;
    }
    if held.is_some_and(|h| h.evidence >= Evidence::Witnessed) { Telling::Saw } else { Telling::Told }
}

/// The refusal to say: a decision of its own, which "I can't say." (nothing is held) never is.
fn withhold(a: &Ask) -> Option<Reply> {
    Reply::of(Say::new(Act::Refuse, C::Tell).agent(Np::Speaker).patient(Np::Addressee).register(a.reg))
}

/// A question about what was said last in this talk: a thing of the account just told, which rests on the resident's
/// own memory, a claim it told, or the ground the last part it said rests on (`Trade::said_on`). `None` only when the last
/// thing said was none of these, so there is nothing to ask about.
/// Whether the last deed the asker told of is held as more likely than not.
fn believes_asker(a: &Ask) -> bool {
    believes(a.me, a.asker, a.g)
}

/// Whether `me` thinks true the newest deed `asker` told it of: what "Is it true?" is answered from, whatever was said since.
pub(crate) fn believes(me: PersonId, asker: PersonId, g: &crate::speech::Ground) -> bool {
    crate::answers::hush::held_of(&g.soc.minds, me).filter(|h| h.teller == Some(asker) && (h.claim.is_deed() || h.claim.wrong())).max_by_key(|h| h.acquired)
        .is_some_and(|h| u32::from(h.confidence.0) * 100 / 65_535 >= THINK_AT)
}

/// The doer of the telling a line is of ("Fana told me about it."); `None` for a line that tells of no telling.
fn told_by_whom(m: &lingua::mcl::Message) -> Option<Option<&Node>> {
    let Node::Ev { concept, roles, .. } = m.nodes.first()? else { return None };
    matches!(lingua::mcl::legend::name_of(*concept), "Tell" | "Say")
        .then(|| roles.iter().find(|(r, _)| *r == lingua::mcl::Role::Agent).and_then(|(_, id)| m.nodes.get(usize::from(id.0))))
}

pub(crate) fn about_last(a: &Ask, question: Known) -> Option<Reply> {
    // "Is it true?" after the visitor's own claim: they told it.
    // A claim of the resident's own made since then is what is asked about.
    let claimed = a.tr.claimed && a.tr.assertion.is_none() && a.tr.reports.is_empty();
    if claimed && question == Known::True {
        return Reply::fixed(a, if believes_asker(a) { Response::Believed } else { Response::Doubtful });
    }
    if claimed {
        return by_teller(a, question, Np::Addressee, false);
    }
    // The news line just said names its own ground.
    if a.tr.recent.is_empty() && matches!(a.tr.said_on, Some((Basis::Inferred("news"), _))) {
        if let Some(reply) = own_line(a, question) {
            return Some(reply);
        }
    }
    // A report of this talk is still what is asked about while nothing said after it rests on a ground of its own.
    if a.tr.recent.is_empty() && matches!(a.tr.said_on, None | Some((Basis::Inferred("news"), _))) {
        let news = super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
        if let Some(claim) = a.tr.reports.last().and_then(|&id| super::news::claim_reported(&news, id)) {
            return match question {
                Known::WhoSays => who_says(a, &claim),
                Known::SameSay(whom) => same_as(a, whom, &claim),
                Known::WhoElse => who_else(a, &claim),
                Known::HowKnow | Known::True | Known::Saw | Known::Heard => how_known(a, &claim),
            };
        }
    }
    let from_story = a.tr.recent.last().filter(|_| !a.tr.aside).copied();
    // The part just said rests on a memory: the story's, else the one the part names.
    let source = from_story.or_else(|| match a.tr.said_on? {
        (Basis::Mem(fp), _) | (_, Some(fp)) => Some(fp),
        _ => None,
    });
    let told = source.and_then(|source| a.memory?.of(a.me).into_iter().find(|m| m.fp == source));
    if let Some(record) = told {
        return match (record.ev, record.from) {
            (Ev::Did | Ev::Got | Ev::Saw, _) => Reply::fixed(a, Response::WasThere),
            (Ev::Told, Some(p)) => by_teller(a, question, teller(a, p), false),
            _ => resting(cannot_say(a), Basis::Inferred("nothing-held")),
        };
    }
    // A source answer that rested on nothing held is no ground for the next question about it.
    if from_story.is_none() && matches!(a.tr.said_on, Some((Basis::Inferred("family"), _))) {
        return resting(cannot_say(a), Basis::Inferred("nothing-held"));
    }
    if let Some((basis, _)) = a.tr.said_on.filter(|_| from_story.is_none()) {
        return match basis.origin() {
            Origin::Teller(p) => by_teller(a, question, teller(a, p), false),
            // with no claim held there is no teller to name
            Origin::Hearsay if a.tr.assertion.is_none() && a.tr.reports.is_empty() => resting(cannot_say(a), Basis::Inferred("nothing-held")),
            Origin::Hearsay => by_teller(a, question, Np::Unknown, true),
            Origin::Own => Reply::fixed(a, Response::WasThere),
            // A line about itself is not about somebody known: it was there.
            Origin::Acquaintance if a.tr.again.and_then(|p| p.utt.content.as_ref()).is_some_and(|c| c.agent == lingua::say::Arg::Speaker) => Reply::fixed(a, Response::WasThere),
            Origin::Acquaintance => Reply::fixed(a, Response::KnowsThem),
            Origin::Common => Reply::fixed(a, Response::KnownToAll),
        };
    }
    let news = super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    let claim = super::news::claim_told(&news, a.tr.assertion?)?;
    match question {
        Known::HowKnow | Known::True => how_known(a, &claim),
        Known::WhoSays => who_says(a, &claim),
        Known::SameSay(whom) => same_as(a, whom, &claim),
        Known::WhoElse => who_else(a, &claim),
        Known::Saw | Known::Heard => how_known(a, &claim),
    }
}

/// What the line just said says of its ground: the one it quotes is the teller, a deed it has a part in was seen by the
/// speaker, and a line that states nothing has nobody behind it.
fn own_line(a: &Ask, question: Known) -> Option<Reply> {
    // The news told last, while its ground still stands; else the line said last.
    let news = a.tr.news.filter(|_| matches!(a.tr.said_on, Some((Basis::Inferred("news"), _))));
    let m = crate::line::message(news.or(a.tr.again)?)?;
    match m.nodes.first()? {
        Node::Op { op: Op::Says, args } => {
            let Some(Node::En(Ent::Name(k))) = args.first().and_then(|id| m.nodes.get(usize::from(id.0))) else { return None };
            let name = m.names.get(usize::from(*k))?;
            let who = a.g.sim.world().people.iter().find(|p| p.name == *name)?.id;
            by_teller(a, question, teller(a, who), false)
        }
        // "Fana told me about it.": what was told rests on the teller, never on the resident's own sight
        Node::Ev { .. } if told_by_whom(&m).is_some() => {
            let who = match told_by_whom(&m).flatten() {
                Some(Node::En(Ent::Name(k))) => m.names.get(usize::from(*k)).and_then(|n| a.g.sim.world().people.iter().find(|p| p.name == *n)).map(|p| p.id),
                Some(Node::En(Ent::Person(p))) => Some(PersonId(*p)),
                _ => None,
            };
            match who {
                Some(who) => by_teller(a, question, teller(a, who), false),
                None => resting(cannot_say(a), Basis::Inferred("nothing-held")),
            }
        }
        Node::Ev { roles, .. } if roles.iter().any(|(_, id)| m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Speaker))) => {
            Reply::fixed(a, Response::WasThere)
        }
        Node::En(_) => resting(cannot_say(a), Basis::Inferred("nothing-held")),
        _ => None,
    }
}
/// What a source question gets when the resident was told by `who`, or heard it around (`heard`, no teller named): the teller.
/// To "Did you see it?" it is the answer too: the one who told it is the one who saw it, not the resident.
fn by_teller(a: &Ask, _question: Known, who: Np, _heard: bool) -> Option<Reply> {
    Reply::of(says(a, who, true)).map(|r| Reply { plan: super::telling::past(r.plan), ..r })
}

/// A teller as the answer says them: "you" for the asker, a name for a person met, else somebody.
fn teller(a: &Ask, p: PersonId) -> Np {
    disclosed_person(a, p)
}

/// How sure the resident is of its own view of the claim, as `news::certainty` words it.
fn own_certainty(h: &know::Held) -> Certainty {
    let pct = u32::from(h.confidence.0) * 100 / 65_535;
    match h.evidence {
        Evidence::Own | Evidence::Witnessed if pct >= SURE_AT => Certainty::Sure,
        Evidence::Own | Evidence::Witnessed if pct >= THINK_AT => Certainty::Think,
        Evidence::Told | Evidence::Hearsay if pct >= THINK_AT => Certainty::Heard,
        _ => Certainty::Guess,
    }
}

fn saw(a: &Ask) -> Say {
    Say::new(Act::Assert, C::See).agent(Np::Speaker).thing(Np::Third(2)).verb_group(Some(Tense::Past), None, Modality::None).register(a.reg)
}

fn says(a: &Ask, who: Np, yes: bool) -> Say {
    Say::new(Act::Assert, C::Tell).agent(who).patient(Np::Speaker).thing(Np::Third(2)).negated(!yes)
        .verb_group(Some(Tense::Past), None, Modality::None).register(a.reg)
}

fn two(first: Say, second: Say) -> Option<Reply> {
    Reply::of(first.link(Op::And, vec![second], None))
}

/// "How do you know?": as seen, or by whom it was told.
pub(crate) fn how_known(a: &Ask, claim: &Claim) -> Option<Reply> {
    if telling(a, claim) == Telling::Withheld {
        return withhold(a);
    }
    let Some(h) = crate::answers::hush::held(&a.g.soc.minds, a.me, claim) else { return resting(cannot_say(a), Basis::Inferred("nothing-held")) };
    match (h.evidence, h.teller) {
        (Evidence::Own | Evidence::Witnessed, _) => Reply::of(saw(a)),
        (_, Some(p)) => Reply::of(says(a, teller(a, p), true)),
        // Told or heard with no teller held (a board, a rumour): said as heard, with no name made up.
        (_, None) => Reply::of(says(a, Np::Unknown, true).certainty(Certainty::Heard)),
    }
}

/// "Who says so?": the tellers the resident holds, at most two, each as a report; its own sight is said as seen.
pub(crate) fn who_says(a: &Ask, claim: &Claim) -> Option<Reply> {
    if telling(a, claim) == Telling::Withheld {
        return withhold(a);
    }
    let minds = &a.g.soc.minds;
    let own = crate::answers::hush::held(minds, a.me, claim).filter(|h| h.evidence >= Evidence::Witnessed);
    match claims::stands(a.me, claim, a.g) {
        Stands::Disputed { says: yes, denies } => {
            let (y, n) = (yes.iter().copied().find(|&p| p != a.me), denies.iter().copied().find(|&p| p != a.me));
            match (y, n) {
                (Some(y), Some(n)) => two(says(a, teller(a, y), true), says(a, teller(a, n), false)).map(|r| with_view(crate::answers::hush::held(minds, a.me, claim), r)),
                _ => resting(cannot_say(a), Basis::Inferred("nothing-held")),
            }
        }
        Stands::Alone(p) => Reply::of(says(a, teller(a, p), true).certainty(crate::answers::hush::held(minds, a.me, claim).map_or(Certainty::Guess, own_certainty))),
        Stands::Agreed(_) if own.is_some() => Reply::of(saw(a)),
        Stands::Agreed(n) => {
            let tellers: Vec<PersonId> = minds.sources_of(a.me, claim).into_iter().filter(|s| !s.withdrawn).filter_map(|s| s.teller).take(2).collect();
            match tellers.as_slice() {
                [one] => Reply::of(says(a, teller(a, *one), true)),
                [first, second, ..] => two(says(a, teller(a, *first), true), says(a, teller(a, *second), true)),
                _ => Reply::of(says(a, Np::Unknown, true).certainty(Certainty::Heard)).filter(|_| n > 0),
            }
        }
        Stands::Withdrawn(p) => two(says(a, teller(a, p), true), says(a, teller(a, p), false)),
        Stands::Unknown => resting(cannot_say(a), Basis::Inferred("nothing-held")),
    }
}

/// The resident's own view stands apart from the reports: its certainty goes on the whole answer.
fn with_view(h: Option<&know::Held>, mut r: Reply) -> Reply {
    if let Some(h) = h {
        r.plan.certainty = own_certainty(h);
    }
    r
}

/// "Does Tom say the same?": only what the resident holds of Tom's report. Not held is not "no".
pub(crate) fn same_as(a: &Ask, whom: PersonId, claim: &Claim) -> Option<Reply> {
    if telling(a, claim) == Telling::Withheld {
        return withhold(a);
    }
    match claims::stands(a.me, claim, a.g) {
        Stands::Alone(p) if p == whom => Reply::of(says(a, teller(a, whom), true)),
        Stands::Agreed(_) | Stands::Disputed { .. } | Stands::Withdrawn(_) => {
            let minds = &a.g.soc.minds;
            let held_says = minds.sources_of(a.me, claim).iter().any(|s| !s.withdrawn && s.teller == Some(whom));
            let held_denies = crate::answers::hush::held_of(minds, a.me).any(|h| h.teller == Some(whom) && !minds.fits_claims(&h.claim, claim) && h.claim.contradicts(claim));
            if held_says {
                Reply::of(says(a, teller(a, whom), true))
            } else if held_denies {
                Reply::of(says(a, teller(a, whom), false))
            } else {
                resting(cannot_say(a), Basis::Inferred("nothing-held"))
            }
        }
        _ => resting(cannot_say(a), Basis::Inferred("nothing-held")),
    }
}

/// "Who else knows?": the other tellers it holds, not the asker and not itself; names only of people it has met.
pub(crate) fn who_else(a: &Ask, claim: &Claim) -> Option<Reply> {
    if telling(a, claim) == Telling::Withheld {
        return withhold(a);
    }
    let mut others: Vec<PersonId> = a.g.soc.minds.sources_of(a.me, claim).into_iter().filter(|s| !s.withdrawn)
        .filter_map(|s| s.teller).filter(|&p| p != a.me && p != a.asker).collect();
    others.sort();
    others.dedup();
    others.truncate(2);
    match others.as_slice() {
        [] => resting(cannot_say(a), Basis::Inferred("nothing-held")),
        [one] => Reply::of(says(a, teller(a, *one), true)),
        [first, second, ..] => two(says(a, teller(a, *first), true), says(a, teller(a, *second), true)),
    }
}

/// "Is it true that ...?": what it saw, else what it was told and by whom, never a verdict on the world.
pub(crate) fn is_it_true(a: &Ask, claim: &Claim) -> Option<Reply> {
    if telling(a, claim) == Telling::Withheld {
        return withhold(a);
    }
    if crate::answers::hush::held(&a.g.soc.minds, a.me, claim).is_some_and(|h| h.evidence >= Evidence::Witnessed) {
        return Reply::of(saw(a));
    }
    who_says(a, claim)
}

#[cfg(test)]
#[path = "sources_tests.rs"]
mod tests;
