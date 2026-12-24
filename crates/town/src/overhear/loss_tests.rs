//! What is not heard is not kept (R5.1 card F190, controls O10.02 and O10.03): a lost negation or a lost amount is
//! never filled in from the line the speaker said whole, and never guessed from the gap.

use super::*;
use lingua::concepts::Concept;
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use lingua::mcl::{Ent, Node, Role};
use overmind::{Persona, Society};
use sim::Sim;
use world::{Params, Sheet, Skill, Temperament};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

struct Room {
    sim: Sim,
    soc: Society,
}

fn room() -> Room {
    let sim = Sim::new(genesis::generate(&Params { seed: 3, size: 44, people: 16, ..Params::default() }));
    let soc = Society::from_world(sim.world(), persona(), sim.now());
    Room { sim, soc }
}

/// What a wide listener (person 1) keeps of `heard`, said by person 2 and heard at full clarity: every claim, in the order said.
fn kept(r: &Room, heard: &str) -> Vec<Held> {
    let read = |t: &str| tongue().analyze(t, &LanguageContext::everything());
    let mut log = Log::default();
    let l = Line { id: 1, seed: 3, listener: PersonId(1), speaker: PersonId(2), heard, clarity: Unit::ONE, trust: 0, now: r.sim.now(), people: &r.sim.world().people, places: &[], minds: &r.soc.minds };
    keep_wide(&mut log, &l, &read(heard), &read, true).unwrap_or_default().into_iter().map(|h| h.held).collect()
}

fn have_theme(c: &know::claim::Claim) -> Option<Option<&Node>> {
    let m = c.message();
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    if *concept != Concept::Have.mcl() {
        return None;
    }
    Some(roles.iter().find(|(r, _)| *r == Role::Theme).and_then(|(_, id)| m.nodes.get(usize::from(id.0))))
}

/// A `Have` the speaker says is not so: negated, or counted at zero.
fn says_none(c: &know::claim::Claim) -> bool {
    let negated = matches!(c.message().nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative);
    have_theme(c).is_some_and(|theme| negated || matches!(theme, Some(Node::En(Ent::Desc { count: Some(0), .. }))))
}

/// A `Have` the speaker says is so.
fn says_some(c: &know::claim::Claim) -> bool {
    have_theme(c).is_some() && !says_none(c)
}

/// The count a `Have` names, if it names one.
fn counted(c: &know::claim::Claim) -> Option<u16> {
    match have_theme(c)? {
        Some(Node::En(Ent::Desc { count, .. })) => *count,
        _ => None,
    }
}

#[test]
fn a_line_heard_whole_is_kept_as_it_was_said_and_the_controls_of_the_loss_tests_read() {
    let r = room();
    assert!(kept(&r, "I have no bread.").iter().any(|h| says_none(&h.claim)), "no bread is a shortage");
    assert!(kept(&r, "I have bread.").iter().any(|h| says_some(&h.claim)), "bread is a stock");
    assert!(kept(&r, "I have three loaves.").iter().any(|h| counted(&h.claim) == Some(3)), "three loaves is a count");
}

#[test]
fn a_lost_negation_is_never_filled_in_as_a_stock_and_a_lost_amount_is_never_guessed() {
    let r = room();
    // The word that made it a shortage was lost: the line is not read as "I have bread".
    let lost_no = kept(&r, "I have ... bread.");
    assert!(lost_no.iter().all(|h| !says_some(&h.claim)), "a lost negation became a stock: {:?}", lost_no.iter().map(|h| h.claim.message().spell()).collect::<Vec<_>>());
    // The amount was lost: no count is kept, neither the whole line's nor a made-up one.
    let lost_count = kept(&r, "I have ... loaves.");
    assert!(lost_count.iter().all(|h| counted(&h.claim).is_none()), "a lost amount was guessed: {:?}", lost_count.iter().map(|h| h.claim.message().spell()).collect::<Vec<_>>());
    // Whatever is kept of a gapped line is held below what a whole line is.
    let whole = kept(&r, "I have bread.");
    let whole_best = whole.iter().map(|h| h.confidence.0).max().expect("the whole line is kept");
    assert!(lost_no.iter().chain(&lost_count).all(|h| h.confidence.0 < whole_best), "a partly heard line is held as firmly as a whole one");
}

/// What is read through the gaps of a line holds the fillers' guesses beside what was said: of a line with words lost only who
/// did what to whom, where and when is kept, in the roles a claim of the town has, and nothing beyond them.
#[test]
fn a_line_with_words_lost_is_kept_only_as_far_as_a_claim_of_the_town_goes() {
    let r = room();
    let (a, b) = (r.sim.world().people[3].name.clone(), r.sim.world().people[4].name.clone());
    let lines = [format!("{a} told me that a ... attacked {b} ... the ... ... five days ago."), format!("A boar attacked {b} near ... ... yesterday.")];
    for line in &lines {
        for h in kept(&r, line) {
            assert!(!h.claim.is_wide(), "{line}: kept wide as {}", h.claim.message().spell());
        }
    }
}
