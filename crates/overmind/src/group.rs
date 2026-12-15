//! Evidence handling for turns in town-owned group conversations.
//!
//! Acoustic reach and turn scheduling belong to the town. These helpers only
//! apply a checked hearing to a person's existing knowledge and select a
//! correction that the proposed speaker can support from firsthand evidence.

use crate::Society;
use kernel::{AccountId, GameTime, PersonId};
use crate::said::{claim_of, clashes};
use know::claim::Claim;
use know::{Draw, Told};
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
    group_catch_claim(society, &claim_of(frame), who, steps, now, seed, salt).map(|c| *c.view())
}

/// `group_catch` on a claim.
pub fn group_catch_claim(
    society: &Society,
    claim: &Claim,
    who: PersonId,
    steps: u32,
    now: GameTime,
    seed: u64,
    salt: u64,
) -> Option<Claim> {
    if who.index() >= society.people.len() {
        return None;
    }
    let senses = society.people[who.index()].sheet.attribute(Attribute::Senses);
    if !super::hears(seed, who, steps, senses, salt) {
        return None;
    }
    let clear = 2 + senses as u32 / 3;
    let heard = society.minds.muffled_claim(
        claim,
        steps.saturating_sub(clear),
        senses,
        Draw { seed, who, salt },
        now.day() as u32,
    );
    Some(heard)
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
    group_hear_claim(society, from, to, &claim_of(&original), &claim_of(&heard), now)
}

/// `group_hear` on claims.
pub fn group_hear_claim(
    society: &mut Society,
    from: PersonId,
    to: PersonId,
    original: &Claim,
    heard: &Claim,
    now: GameTime,
) -> Option<Told> {
    if from == to
        || from.index() >= society.people.len()
        || to.index() >= society.people.len()
        || !society.minds.fits(original.view(), heard.view())
        || society.minds.held(from, original).is_none()
    {
        return None;
    }
    Some(society.minds.retell_held(from, to, original, heard, now))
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

/// `group_correction` on claims. Ties sort by `(contradiction, Reverse(evidence),
/// Reverse(confidence), claim)` with the claim's own order.
pub fn group_correction_claim(
    society: &Society,
    listener: PersonId,
    report: &Claim,
    account: Option<AccountId>,
) -> Option<Claim> {
    let view = report.view();
    if listener.index() >= society.people.len() || !view.is_deed() || view.mode != Mode::Fact {
        return None;
    }
    if account.is_none() && (view.day().is_none() || !matches!(view.place, world::Where::At(_))) {
        return None;
    }

    let minds = &society.minds;
    minds.held_of(listener).iter().filter_map(|belief| {
        let seen = belief.claim.view();
        // Reject on the views first; convert only the beliefs that pass.
        if seen == view || !seen.is_deed() || seen.mode != Mode::Fact || seen.verb != view.verb {
            return None;
        }
        let held = match account {
            Some(id) => minds.held_account(listener, &belief.claim, id)?,
            None if minds.account_of_claim(listener, &belief.claim).is_none() => minds.held(listener, &belief.claim)?,
            None => return None,
        };
        if held.evidence < Evidence::Witnessed || !minds.has_seen_claim(listener, &belief.claim) {
            return None;
        }
        if account.is_none() && (seen.day() != view.day() || seen.place != view.place) {
            return None;
        }
        let refinement = minds.fits(seen, view);
        let candidate = belief.claim.clone();
        let contradiction = clashes(&candidate, report);
        (refinement || contradiction).then_some((!refinement, held.evidence, held.confidence, candidate))
    }).min_by(|a, b| {
        (a.0, core::cmp::Reverse(a.1), core::cmp::Reverse(a.2), &a.3).cmp(&(b.0, core::cmp::Reverse(b.1), core::cmp::Reverse(b.2), &b.3))
    }).map(|(_, _, _, claim)| claim)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::{PlaceId, SourceId, Unit};
    use world::social::deed;
    use know::fx::{Belief, FrameForms};
    use world::{Ref, Sheet, Skill, Temperament, Thing, Verb};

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

    #[test]
    fn the_claim_twins_give_the_frame_results() {
        let mut society = society();
        let account = AccountId(13);
        let report = claim(Ref::Someone, Thing::None);
        let firsthand = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        society.minds.absorb_account(PersonId(1), witnessed(firsthand), account, SourceId(9));
        for acc in [Some(account), None] {
            for who in [PersonId(1), PersonId(2)] {
                let old = group_correction(&society, who, report, acc);
                let new = group_correction_claim(&society, who, &claim_of(&report), acc);
                assert_eq!(old, new.map(|c| *c.view()));
            }
        }
        let f = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        for steps in [1, 20] {
            let old = group_catch(&society, &f, PersonId(1), steps, GameTime(4), 1, 0);
            let new = group_catch_claim(&society, &claim_of(&f), PersonId(1), steps, GameTime(4), 1, 0);
            assert_eq!(old, new.map(|c| *c.view()));
        }
        let c = claim_of(&firsthand);
        let told = group_hear_claim(&mut society, PersonId(1), PersonId(0), &c, &c, GameTime(5)).unwrap();
        assert!(told.new_belief);
        assert!(group_hear_claim(&mut society, PersonId(3), PersonId(0), &c, &c, GameTime(5)).is_none());
    }
}
