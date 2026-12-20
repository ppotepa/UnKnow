//! Ranking the referents a mention may mean, and the choice, or the ambiguity, that follows.

use super::*;

pub(super) fn matches_filter(kind: RefKind, filter: RefFilter) -> bool {
    match filter {
        RefFilter::Person => matches!(kind, RefKind::Person(_)),
        RefFilter::SpecificThing => matches!(kind, RefKind::Thing(_)),
        RefFilter::ThingOrKind => match kind {
            RefKind::Thing(_) => true,
            RefKind::Kind(c) => is_thing_concept(c),
            RefKind::Person(_) | RefKind::Place(_) => false,
        },
        RefFilter::Place => match kind {
            RefKind::Place(_) => true,
            RefKind::Kind(c) => is_place_concept(c),
            RefKind::Person(_) | RefKind::Thing(_) => false,
        },
        RefFilter::NonPerson => match kind {
            RefKind::Thing(_) | RefKind::Place(_) => true,
            RefKind::Kind(c) => is_thing_concept(c) || is_place_concept(c),
            RefKind::Person(_) => false,
        },
    }
}

pub(super) fn weight_for_role(role: MclRole) -> u8 {
    match role {
        MclRole::Agent | MclRole::Topic => role_weight::AGENT_OR_TOPIC,
        MclRole::Patient | MclRole::Theme => role_weight::PATIENT_OR_THEME,
        MclRole::Recipient | MclRole::Beneficiary | MclRole::Side => role_weight::RECIPIENT,
        MclRole::Place
        | MclRole::Goal
        | MclRole::Source
        | MclRole::Time
        | MclRole::Until
        | MclRole::Instrument
        | MclRole::Cause
        | MclRole::Purpose
        | MclRole::Amount
        | MclRole::Quality => role_weight::PLACE_OR_TIME,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum BroadCategory {
    Person,
    Place,
    Thing,
    Time,
    Quality,
}

pub(super) fn concept_category(c: MclConcept) -> Option<BroadCategory> {
    match mcl::legend::get(c)?.class {
        MclClass::Person | MclClass::Trade => Some(BroadCategory::Person),
        MclClass::Place => Some(BroadCategory::Place),
        MclClass::Time => Some(BroadCategory::Time),
        MclClass::Quality => Some(BroadCategory::Quality),
        MclClass::Thing
        | MclClass::Material
        | MclClass::Animal
        | MclClass::Need
        | MclClass::Skill
        | MclClass::Feeling
        | MclClass::Relation => Some(BroadCategory::Thing),
        MclClass::Event => None,
    }
}

pub(super) fn ent_category(e: &Ent) -> Option<(BroadCategory, bool)> {
    match e {
        Ent::Person(_) | Ent::Name(_) => Some((BroadCategory::Person, true)),
        Ent::Place(_) => Some((BroadCategory::Place, true)),
        Ent::Thing(_) => Some((BroadCategory::Thing, true)),
        Ent::Desc { concept, .. } => Some((concept_category(*concept)?, true)),
        Ent::Speaker | Ent::Addressee => Some((BroadCategory::Person, false)),
        Ent::Record(_) | Ent::Unknown | Ent::Asked | Ent::Kind(_) | Ent::Canon(_) | Ent::Entry(_) => None,
    }
}

impl Context {
    pub(super) fn score_of(&self, r: &Referent) -> i32 {
        let turn_distance = self.turn.saturating_sub(r.turn);
        let specific_id_bonus = match r.kind {
            RefKind::Person(_) | RefKind::Thing(_) | RefKind::Place(_) => 60,
            RefKind::Kind(_) => 0,
        };
        520 + (i32::from(r.salience) * 3) - (35 * (turn_distance as i32)) + specific_id_bonus
    }

    pub(super) fn ranked_candidates(&self, matches: impl Fn(RefKind) -> bool) -> Vec<(&Referent, i32)> {
        let mut ranked: Vec<(usize, &Referent, i32)> = self
            .referents
            .iter()
            .enumerate()
            .filter(|(_, r)| self.turn.saturating_sub(r.turn) <= FORGET_AFTER && matches(r.kind))
            .map(|(i, r)| (i, r, self.score_of(r)))
            .collect();
        // Highest score first; ties favour more recent turn, then later mention.
        ranked.sort_by(|a, b| {
            b.2.cmp(&a.2)
                .then_with(|| b.1.turn.cmp(&a.1.turn))
                .then_with(|| b.0.cmp(&a.0))
        });
        ranked.into_iter().map(|(_, r, s)| (r, s)).collect()
    }

    pub(super) fn resolve_ranked(ranked: &[(&Referent, i32)]) -> Resolve {
        let Some(&(top, top_score)) = ranked.first() else {
            return Resolve::None;
        };
        if top_score < ACCEPT_THRESHOLD {
            return Resolve::None;
        }
        if let Some(&(_, second_score)) = ranked.get(1) {
            if top_score - second_score < AMBIGUITY_MARGIN
                && second_score >= ACCEPT_THRESHOLD - AMBIGUITY_MARGIN
            {
                let floor = ACCEPT_THRESHOLD - AMBIGUITY_MARGIN;
                let rivals = ranked
                    .iter()
                    .filter(|&&(_, s)| top_score - s < AMBIGUITY_MARGIN && s >= floor)
                    .map(|&(r, _)| r.kind)
                    .collect();
                return Resolve::Ambiguous(rivals);
            }
        }
        Resolve::One(top.kind)
    }

    /// Integer coreference resolver adapted from lexFlex (`ACCEPT_THRESHOLD = 700`, `AMBIGUITY_MARGIN = 140`):
    /// For each candidate matching `filter` within `FORGET_AFTER` (12) turns:
    ///   `score = 520 + (i32::from(r.salience) * 3) - (35 * turn_distance as i32) + specific_id_bonus`
    ///   (where `specific_id_bonus` is `+60` for `Person`/`Thing`/`Place` over `Kind`).
    /// - If top score < `ACCEPT_THRESHOLD`: `Resolve::None`.
    /// - If second candidate has `top_score - second_score < AMBIGUITY_MARGIN` AND `second_score >= ACCEPT_THRESHOLD - AMBIGUITY_MARGIN`: `Resolve::Ambiguous(rivals)`.
    /// - Else: `Resolve::One(top.kind)`.
    pub fn resolve_scored(&self, filter: RefFilter) -> Resolve {
        let ranked = self.ranked_candidates(|k| matches_filter(k, filter));
        Self::resolve_ranked(&ranked)
    }

    /// What a pronoun means: a person (`Some(true)`), anything that is not a
    /// person (`Some(false)`) or either (`None`). The most recent fitting one;
    /// ambiguous when two of equal salience were both named in the last 2 turns.
    pub fn resolve(&self, want_person: Option<bool>) -> Resolve {
        let mut fit: Vec<&Referent> = self
            .referents
            .iter()
            .filter(|r| want_person.is_none_or(|p| r.kind.is_person() == p))
            .collect();
        // Most recent first, then most salient; ties put the later mention first.
        fit.reverse();
        fit.sort_by(|a, b| b.turn.cmp(&a.turn).then(b.salience.cmp(&a.salience)));
        let Some(top) = fit.first() else {
            return Resolve::None;
        };
        let near = |r: &Referent| self.turn.saturating_sub(r.turn) < 2;
        if !near(top) {
            return Resolve::One(top.kind);
        }
        let rivals: Vec<RefKind> =
            fit.iter().filter(|r| near(r) && r.salience == top.salience).map(|r| r.kind).collect();
        if rivals.len() > 1 {
            Resolve::Ambiguous(rivals)
        } else {
            Resolve::One(top.kind)
        }
    }
}
