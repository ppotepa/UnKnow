//! 3S5b: admission reads the claim from the candidate's message.

use super::*;
use crate::timeline::{advance, Timeline};
use crate::Board;
use kernel::Unit;
use overmind::{Persona, Society};
use sim::Sim;
use world::{Params, Sheet, Skill, Temperament};

struct Run {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
}

impl Timeline for Run {
    fn simulation(&mut self) -> &mut Sim {
        &mut self.sim
    }
    fn resolve(&mut self) {
        let mut timed = Vec::new();
        self.sim.drain_timed(&mut timed);
        for happening in timed {
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            let _ = self.life.happening(&happening, None, &mut cx);
        }
    }
    fn minute(&mut self) {
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let _ = self.life.tick(&mut cx);
    }
    fn morning(&mut self) {
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let _ = self.life.morning(&mut cx);
    }
}

/// The candidates' pairs of ten days, run once for the tests that read them.
fn made_in_ten_days() -> &'static [(Option<Claim>, Option<lingua::mcl::Message>)] {
    static TEN_DAYS: std::sync::OnceLock<Vec<(Option<Claim>, Option<lingua::mcl::Message>)>> = std::sync::OnceLock::new();
    TEN_DAYS.get_or_init(|| made(10 * GameTime::DAY as u32))
}

/// Seed 1, organic speech, for `secs` game seconds: every (claim made, message made) pair of the candidates.
fn made(secs: u32) -> Vec<(Option<Claim>, Option<lingua::mcl::Message>)> {
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let board = Board::on_square(&world);
    let sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.record_choices(false);
    life.set_living(&sim);
    life.set_speech_mode(crate::organic::SpeechMode::Organic);
    let mut t = Run { sim, soc, board, life };
    t.morning();
    MADE.with(|m| m.borrow_mut().clear());
    let mut left = secs;
    while left > 0 {
        let step = left.min(GameTime::DAY as u32);
        let _ = advance(&mut t, step);
        left -= step;
    }
    MADE.with(|m| std::mem::take(&mut *m.borrow_mut()))
}

mod slow {
    use super::*;

    #[test]
    fn admission_reads_the_claim_from_the_message() {
        check_admission(made_in_ten_days());
    }

    #[test]
    fn a_line_with_no_state_is_admitted_as_before() {
        check_a_line_with_no_state(made_in_ten_days());
    }
}

fn check_admission(all: &[(Option<Claim>, Option<lingua::mcl::Message>)]) {
    let claims: Vec<_> = all.iter().filter(|(c, _)| c.is_some()).collect();
    assert!(!claims.is_empty(), "a ten-day run makes candidates that claim a state");
    for (claim, message) in all {
        // A claim is read from the line's own message: a line that claims has one.
        assert!(claim.is_none() || message.is_some(), "{claim:?}");
    }
    // The named case keeps the work place's key: the shelf's, not the speaker's own.
    let key = place_key(Stuff::Flour, PlaceId(3));
    assert_eq!(shortage_claim(key, 2), Claim { key, value: Some(2) });
    assert_ne!(key, person_key(Stuff::Flour, PersonId(3)));
}

fn check_a_line_with_no_state(all: &[(Option<Claim>, Option<lingua::mcl::Message>)]) {
    assert!(all.iter().any(|(c, _)| c.is_none()), "some lines claim no state");
    let cand = Candidate { id: 1, kind: CandKind::Greet, target: SpeechTarget::Open, motive: Motive::Greeting, evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None };
    assert_eq!(cand.claim(), None);
    // A message that is not "the subject has the kind" asserts no state.
    let greet = crate::answer::Said::of(have_plan(Concept::Flour, 3), None);
    let lingua::mcl::Operation::Say { message, .. } = &greet.op else { panic!("a say") };
    assert_eq!(admit::claim_of(Some(message)), None, "a plan's message names the speaker, not a state key");
    let minds = know::Minds::new(4);
    let view = SpeakerView { minds: &minds, who: PersonId(0), now: GameTime(0) };
    let hello = plan(Act::Greet, None);
    assert_eq!(admit::admit(&hello, cand.claim(), &view, &Intent::Sincere), Admission::Admitted(admit::Support::NotAssertive));
    assert_eq!(admit::admit(&have_plan(Concept::Flour, 3), cand.claim(), &view, &Intent::Sincere), Admission::Refused(admit::Reason::NoClaim));
}

#[test]
fn admission_reads_the_claim_from_the_message_short() {
    check_admission(&made(6 * 3600));
}

#[test]
fn a_line_with_no_state_is_admitted_as_before_short() {
    check_a_line_with_no_state(&made(6 * 3600));
}

#[test]
fn a_mutters_claim_is_the_shelf_not_the_need() {
    let key = place_key(Stuff::Flour, PlaceId(3));
    let message = admit::claim_message(shortage_claim(key, 2));
    let (read, value) = know::state::from_message(&message).expect("a state");
    // "I need flour" says nothing of a place; the message holds the work place's stock.
    assert_eq!((read, value), (key, Some(2)));
    assert_ne!(read.subject & PLACE_BIT, 0, "the subject is a place");
    let mut k = lingua::speech_plan::Content::new(Concept::Need);
    k.agent = Arg::Speaker;
    k.thing = Arg::Thing { concept: Concept::Flour, det: Det::Bare, referent: None };
    let said = crate::answer::Said::of(plan(Act::Assert, Some(k)), None);
    let lingua::mcl::Operation::Say { message, .. } = &said.op else { panic!("a say") };
    assert_eq!(admit::claim_of(Some(message)), None, "the plan's own message holds no state key");
}
