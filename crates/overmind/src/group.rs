//! Evidence handling for turns in town-owned group conversations.
//!
//! Acoustic reach and turn scheduling belong to the town. These helpers only
//! apply a checked hearing to a person's existing knowledge and select a
//! correction that the proposed speaker can support from firsthand evidence.

use crate::Society;
use kernel::{AccountId, GameTime, PersonId};
use know::{contradicts, Draw, Told};
use world::{About, Attribute, Evidence, Frame, Mode};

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
    if who.index() >= society.people.len() {
        return None;
    }
    let senses = society.people[who.index()].sheet.attribute(Attribute::Senses);
    if !super::hears(seed, who, steps, senses, salt) {
        return None;
    }
    let clear = 2 + senses as u32 / 3;
    Some(society.minds.muffled(
        frame,
        steps.saturating_sub(clear),
        senses,
        Draw { seed, who, salt },
        now.day() as u32,
    ))
}

/// Transfer one frame a speaker actually holds to one listener.
///
/// `original` is the intact held version; `heard` is the fragment that reached
/// the listener. Invalid speakers, self-hearing, unsupported sources and
/// invented details fail closed.
pub fn group_hear(
    society: &mut Society,
    from: PersonId,
    to: PersonId,
    original: Frame,
    heard: Frame,
    now: GameTime,
) -> Option<Told> {
    if from == to
        || from.index() >= society.people.len()
        || to.index() >= society.people.len()
        || !society.minds.fits(&original, &heard)
        || society.minds.holds(from, &original).is_none()
    {
        return None;
    }
    Some(society.minds.retell_reported(from, to, original, heard, now))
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
    if listener.index() >= society.people.len() || !report.is_deed() || report.mode != Mode::Fact {
        return None;
    }
    if account.is_none() && (report.day().is_none() || !matches!(report.place, world::Where::At(_))) {
        return None;
    }

    let minds = &society.minds;
    minds.beliefs(listener).iter().filter_map(|belief| {
        let candidate = belief.claim;
        if candidate == report || !candidate.is_deed() || candidate.mode != Mode::Fact || candidate.verb != report.verb {
            return None;
        }
        let held = match account {
            Some(id) => minds.holds_account(listener, &candidate, id)?,
            None if minds.account_of(listener, &candidate).is_none() => minds.holds(listener, &candidate)?,
            None => return None,
        };
        if held.evidence < Evidence::Witnessed || !minds.has_seen(listener, &candidate) {
            return None;
        }
        if account.is_none() && (candidate.day() != report.day() || candidate.place != report.place) {
            return None;
        }
        let refinement = minds.fits(&candidate, &report);
        let contradiction = contradicts(&candidate, &report);
        (refinement || contradiction).then_some((!refinement, held.evidence, held.confidence, candidate))
    }).min_by_key(|(contradiction, evidence, confidence, frame)| {
        (*contradiction, core::cmp::Reverse(*evidence), core::cmp::Reverse(*confidence), *frame)
    }).map(|(_, _, _, frame)| frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::{PlaceId, SourceId, Unit};
    use world::social::deed;
    use world::{Belief, Ref, Sheet, Skill, Temperament, Thing, Verb};

    fn society() -> Society {
        let half = Unit::HALF;
        let persona = crate::Persona {
            sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
            temperament: Temperament { openness: half, discipline: half, sociability: half, warmth: half, neuroticism: half },
        };
        Society::new(vec![persona; 4])
    }

    fn claim(actor: Ref, thing: Thing) -> Frame {
        deed(Verb::Steal, PersonId(0), actor, thing, PlaceId(2), 4)
    }

    fn witnessed(frame: Frame) -> Belief {
        Belief { claim: frame, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: GameTime(4), worn: 0 }
    }

    #[test]
    fn group_hearing_requires_a_held_source_and_carries_its_account() {
        let mut society = society();
        let account = AccountId(11);
        let original = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        society.minds.absorb_account(PersonId(0), witnessed(original), account, SourceId(7));

        let heard = group_hear(&mut society, PersonId(0), PersonId(1), original, original, GameTime(5)).unwrap();
        assert!(heard.new_belief);
        assert_eq!(society.minds.account_of(PersonId(1), &original), Some(account));
        assert!(group_hear(&mut society, PersonId(2), PersonId(1), original, original, GameTime(5)).is_none());
    }

    #[test]
    fn repeating_one_witness_is_distinct_from_independent_corroboration() {
        let mut society = society();
        let account = AccountId(18);
        let report = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        let (witness, relay, listener, other_witness) = (PersonId(0), PersonId(1), PersonId(2), PersonId(3));
        society.minds.absorb_account(witness, witnessed(report), account, SourceId(20));
        society.minds.absorb_account(other_witness, witnessed(report), account, SourceId(21));
        for recipient in [relay, listener] {
            group_hear(&mut society, witness, recipient, report, report, GameTime(5)).unwrap();
        }
        let confidence = |society: &Society| society.minds.holds_account(listener, &report, account).unwrap().confidence;
        let heard_first = confidence(&society);
        group_hear(&mut society, relay, listener, report, report, GameTime(6)).unwrap();
        assert_eq!(confidence(&society), heard_first);
        group_hear(&mut society, other_witness, listener, report, report, GameTime(7)).unwrap();
        assert!(confidence(&society) > heard_first);
    }

    #[test]
    fn group_correction_prefers_a_supported_refinement() {
        let mut society = society();
        let account = AccountId(12);
        let report = claim(Ref::Someone, Thing::None);
        let firsthand = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        society.minds.absorb_account(PersonId(1), witnessed(firsthand), account, SourceId(8));

        assert_eq!(group_correction(&society, PersonId(1), report, Some(account)), Some(firsthand));
        assert_eq!(group_correction(&society, PersonId(2), report, Some(account)), None);
    }

    #[test]
    fn group_catch_uses_existing_reach_and_blurring_rules() {
        let society = society();
        let frame = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        assert_eq!(group_catch(&society, &frame, PersonId(1), 1, GameTime(4), 1, 0), Some(frame));
        assert_eq!(group_catch(&society, &frame, PersonId(1), 20, GameTime(4), 1, 0), None);
    }
}
