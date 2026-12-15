//! Evidence handling for turns in town-owned group conversations.
//!
//! Acoustic reach and turn scheduling belong to the town. These helpers only
//! apply a checked hearing to a person's existing knowledge and select a
//! correction that the proposed speaker can support from firsthand evidence.

use crate::Society;
use kernel::{AccountId, GameTime, PersonId};
use crate::said::clashes;
use know::claim::Claim;
use know::{Draw, Told};
use world::{Attribute, Evidence};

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
        || !society.minds.fits_claims(original, heard)
        || society.minds.held(from, original).is_none()
    {
        return None;
    }
    Some(society.minds.retell_held(from, to, original, heard, now))
}

/// `group_correction` on claims. Ties sort by `(contradiction, Reverse(evidence),
/// Reverse(confidence), claim)` with the claim's own order.
pub fn group_correction_claim(
    society: &Society,
    listener: PersonId,
    report: &Claim,
    account: Option<AccountId>,
) -> Option<Claim> {
    if listener.index() >= society.people.len() || !report.is_deed() || !report.is_fact() {
        return None;
    }
    if account.is_none() && (report.day().is_none() || !report.at_a_place()) {
        return None;
    }

    let minds = &society.minds;
    minds.held_of(listener).iter().filter_map(|belief| {
        let seen = &belief.claim;
        // Reject on the cheap reads first.
        if seen == report || !seen.is_deed() || !seen.is_fact() || !seen.same_verb(report) {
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
        if account.is_none() && (seen.day() != report.day() || !seen.same_place(report)) {
            return None;
        }
        let refinement = minds.fits_claims(seen, report);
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
    use know::claim::build::deed;
    use know::Held;
    use world::{Ref, Sheet, Skill, Temperament, Thing, Verb};

    fn society() -> Society {
        let half = Unit::HALF;
        let persona = crate::Persona {
            sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
            temperament: Temperament { openness: half, discipline: half, sociability: half, warmth: half, neuroticism: half },
        };
        Society::new(vec![persona; 4])
    }

    fn claim(actor: Ref, thing: Thing) -> Claim {
        deed(Verb::Steal, PersonId(0), actor, thing, PlaceId(2), 4)
    }

    fn witnessed(claim: Claim) -> Held {
        Held::own(claim, Evidence::Witnessed, Unit::from_percent(90), GameTime(4))
    }

    #[test]
    fn group_hearing_requires_a_held_source_and_carries_its_account() {
        let mut society = society();
        let account = AccountId(11);
        let original = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        society.minds.absorb_account_held(PersonId(0), witnessed(original.clone()), account, SourceId(7));

        let heard = group_hear_claim(&mut society, PersonId(0), PersonId(1), &original, &original, GameTime(5)).unwrap();
        assert!(heard.new_belief);
        assert_eq!(society.minds.account_of_claim(PersonId(1), &original), Some(account));
        assert!(group_hear_claim(&mut society, PersonId(2), PersonId(1), &original, &original, GameTime(5)).is_none());
    }

    #[test]
    fn repeating_one_witness_is_distinct_from_independent_corroboration() {
        let mut society = society();
        let account = AccountId(18);
        let report = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        let (witness, relay, listener, other_witness) = (PersonId(0), PersonId(1), PersonId(2), PersonId(3));
        society.minds.absorb_account_held(witness, witnessed(report.clone()), account, SourceId(20));
        society.minds.absorb_account_held(other_witness, witnessed(report.clone()), account, SourceId(21));
        for recipient in [relay, listener] {
            group_hear_claim(&mut society, witness, recipient, &report, &report, GameTime(5)).unwrap();
        }
        let confidence = |society: &Society| society.minds.held_account(listener, &report, account).unwrap().confidence;
        let heard_first = confidence(&society);
        group_hear_claim(&mut society, relay, listener, &report, &report, GameTime(6)).unwrap();
        assert_eq!(confidence(&society), heard_first);
        group_hear_claim(&mut society, other_witness, listener, &report, &report, GameTime(7)).unwrap();
        assert!(confidence(&society) > heard_first);
    }

    #[test]
    fn group_correction_prefers_a_supported_refinement() {
        let mut society = society();
        let account = AccountId(12);
        let report = claim(Ref::Someone, Thing::None);
        let firsthand = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        society.minds.absorb_account_held(PersonId(1), witnessed(firsthand.clone()), account, SourceId(8));

        assert_eq!(group_correction_claim(&society, PersonId(1), &report, Some(account)), Some(firsthand));
        assert_eq!(group_correction_claim(&society, PersonId(2), &report, Some(account)), None);
    }

    #[test]
    fn group_catch_uses_existing_reach_and_blurring_rules() {
        let society = society();
        let claim = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        assert_eq!(group_catch_claim(&society, &claim, PersonId(1), 1, GameTime(4), 1, 0), Some(claim.clone()));
        assert_eq!(group_catch_claim(&society, &claim, PersonId(1), 20, GameTime(4), 1, 0), None);
    }

    /// The group functions over a claim report, digested as text: `golden/overmind-group-twins.txt`
    /// was written from the frame results before the claims.
    #[test]
    fn the_group_functions_give_the_golden_results() {
        let mut society = society();
        let account = AccountId(13);
        let report = claim(Ref::Someone, Thing::None);
        let firsthand = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        society.minds.absorb_account_held(PersonId(1), witnessed(firsthand.clone()), account, SourceId(9));
        let mut text = String::new();
        for acc in [Some(account), None] {
            for who in [PersonId(1), PersonId(2)] {
                let new = group_correction_claim(&society, who, &report, acc);
                text.push_str(&format!("correction {who:?} {acc:?} {}\n", new.map_or_else(|| "-".to_string(), |c| c.spell_view())));
            }
        }
        let f = claim(Ref::Person(PersonId(2)), Thing::Coins(8));
        for steps in [1, 20] {
            let new = group_catch_claim(&society, &f, PersonId(1), steps, GameTime(4), 1, 0);
            text.push_str(&format!("catch {steps} {}\n", new.map_or_else(|| "-".to_string(), |c| c.spell_view())));
        }
        golden::check("overmind-group-twins", &text);
        let told = group_hear_claim(&mut society, PersonId(1), PersonId(0), &firsthand, &firsthand, GameTime(5)).unwrap();
        assert!(told.new_belief);
        assert!(group_hear_claim(&mut society, PersonId(3), PersonId(0), &firsthand, &firsthand, GameTime(5)).is_none());
    }
}
