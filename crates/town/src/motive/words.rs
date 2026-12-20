//! What things are called and how a plan is worded (A11).

use super::*;

// --- What the words are --------------------------------------------------------------------

/// The concept a thing is spoken of by. Match the stock and its evidence.
pub fn concept_of(k: Stuff) -> Option<Concept> {
    Some(match k {
        Stuff::Flour => Concept::Flour,
        Stuff::Grain => Concept::Grain,
        Stuff::Loaf | Stuff::Stew => Concept::Bread,
        Stuff::Wood => Concept::Wood,
        Stuff::Plank => Concept::Plank,
        Stuff::Axe => Concept::Axe,
        Stuff::Saw => Concept::Saw,
        Stuff::Hammer => Concept::Hammer,
        Stuff::Cup => Concept::Cup,
        Stuff::Bowl => Concept::Bowl,
        Stuff::Notebook => Concept::Notebook,
        _ => return None,
    })
}

/// The things a spoken concept may mean, nearest first.
pub(super) fn kinds_for(c: Concept) -> &'static [Stuff] {
    match c {
        Concept::Flour => &[Stuff::Flour],
        Concept::Wheat | Concept::Grain => &[Stuff::Grain],
        Concept::Bread | Concept::Food => &[Stuff::Loaf, Stuff::Stew],
        Concept::Wood => &[Stuff::Wood],
        Concept::Plank => &[Stuff::Plank],
        Concept::Axe => &[Stuff::Axe],
        Concept::Saw => &[Stuff::Saw],
        Concept::Hammer => &[Stuff::Hammer],
        Concept::Cup => &[Stuff::Cup],
        Concept::Bowl => &[Stuff::Bowl],
        Concept::Notebook => &[Stuff::Notebook],
        _ => &[],
    }
}

#[cfg(test)]
pub(super) fn plan(act: Act, content: Option<lingua::english::Content>) -> SpeechPlan {
    lingua::english::say::Say::of_clause(act, content.as_ref()).plan()
}

/// "Can you bring me some wheat?": a request for a thing, said to whoever stands near.
pub fn need_plan(c: Concept, qty: u32) -> SpeechPlan {
    Say::new(Act::Request, Concept::Bring).agent(Np::Addressee).patient(Np::Speaker).thing(if qty > 1 { Np::Bare(c) } else { Np::Some(c) }).qty_if((qty > 1).then_some(qty)).plan()
}

/// "I have 3 wheat.": an assertion about what the speaker holds.
pub fn have_plan(c: Concept, qty: u32) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(c)).qty(qty).plan()
}

pub(super) fn daypart(now: GameTime) -> Daypart {
    match now.hour() {
        5..=10 => Daypart::Morning,
        11..=16 => Daypart::Day,
        17..=20 => Daypart::Evening,
        _ => Daypart::Night,
    }
}

// --- What the resident knows ---------------------------------------------------------------

/// The state key of stock held by a place.
pub fn place_key(kind: Stuff, place: PlaceId) -> StateKey {
    admit::stock_key(kind, place.0 | PLACE_BIT)
}

/// The state key of stock held by a person.
pub fn person_key(kind: Stuff, who: PersonId) -> StateKey {
    admit::stock_key(kind, who.0)
}

pub(super) fn believed(minds: &know::Minds, who: PersonId, key: StateKey, now: GameTime) -> Option<i32> {
    minds.state(who, key, now).and_then(|v| v.value)
}

/// What a resident's work plans to use at its workplace, as (thing, quantity): one run of the
/// oven for each six loaves eaten in the recent ledger, at least one, at most three. This is the
/// day's expected use, read from the last days' ledger; there is no stored plan to read yet.
pub fn planned_need(living: &Living) -> Vec<(Stuff, u32)> {
    let entries = living.ledger.entries();
    let eaten: u32 = entries[entries.len().saturating_sub(RECENT)..]
        .iter()
        .map(|e| match e {
            Entry::Eaten { kind: Stuff::Loaf | Stuff::Stew, qty, .. } => u32::from(*qty),
            _ => 0,
        })
        .sum();
    let runs = (1 + eaten / 6).min(3);
    Recipe::Bake.info().inputs.iter().map(|&(k, n)| (k, u32::from(n) * runs)).collect()
}
