//! The network's input of a person is built from what that person holds and has observed (R5.1 cards F178, F179):
//! a fact outside their reach changes nothing in it until they observe it.

use super::*;
use crate::context::{self, Input};
use crate::Life;
use kernel::{PersonId, Unit};
use lingua::mcl::edit::{self, Val};
use overmind::{Persona, Society};
use sim::Sim;
use world::things::{At, Kind, Owner};
use world::{Evidence, Params, Sheet, Skill, Temperament};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

/// A town of 16 with the living world on and nothing run yet.
fn town(seed: u64) -> (Sim, Society, Life) {
    let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
    let sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.set_living(&sim);
    (sim, soc, life)
}

/// The context of `me` with nobody in sight and nothing heard, its fingerprint and the network's whole input.
fn read_by(me: PersonId, sim: &Sim, soc: &Society, life: &Life) -> (Context, u64, Vec<Fx>) {
    let suspicion = |_: PersonId| 0i32;
    let ctx = context::build(&Input {
        me,
        now: sim.now(),
        sim,
        soc,
        living: life.living(),
        projects: life.projects(),
        stands: &[],
        facing: None,
        heard: &[],
        quotes: &[],
        spoken: &[],
        asked: &[],
        suspicion: &suspicion,
        silence: 0,
        cooldown: 0,
        candidates: &[],
    });
    let print = ctx.fingerprint();
    let x = inputs(&ctx, Old::default());
    (ctx, print, x)
}

#[test]
fn what_another_person_holds_is_no_input_of_mine_until_it_is_mine() {
    let (sim, soc, mut life) = town(3);
    let (me, other) = (PersonId(0), PersonId(1));
    let (mine_before, _, my_x_before) = {
        let r = read_by(me, &sim, &soc, &life);
        (r.0, r.1, r.2)
    };
    let (theirs_before, their_print_before, _) = read_by(other, &sim, &soc, &life);
    // A loaf appears in the other person's hands, out of my reach.
    life.living_mut().expect("the living world is on").things.spawn(Kind::Loaf, At::Held(other), 3, Owner::Person(other)).expect("a loaf in a hand");
    let (mine_after, _, my_x_after) = {
        let r = read_by(me, &sim, &soc, &life);
        (r.0, r.1, r.2)
    };
    assert_eq!(mine_before, mine_after, "my records do not hold what another person holds");
    assert_eq!(my_x_before, my_x_after, "nor does my input vector");
    // Non-vacuous: the same loaf is in the other person's own context, and the print moved.
    let (theirs_after, their_print_after, _) = read_by(other, &sim, &soc, &life);
    assert_ne!(theirs_before, theirs_after, "the holder's own context shows what they hold");
    assert_ne!(their_print_before, their_print_after);
    // Once the loaf is mine, it is in my context.
    life.living_mut().expect("the living world is on").things.spawn(Kind::Loaf, At::Held(me), 1, Owner::Person(me)).expect("a loaf in a hand");
    let (mine_held, ..) = read_by(me, &sim, &soc, &life);
    assert_ne!(mine_after, mine_held, "what I hold is in my context");
}

#[test]
fn a_deed_only_another_person_witnessed_is_no_input_of_mine() {
    let (sim, mut soc, life) = town(3);
    let (me, witness, doer, done_to) = (PersonId(0), PersonId(1), PersonId(2), PersonId(3));
    let (mine_before, print_before, x_before) = read_by(me, &sim, &soc, &life);
    let (theirs_before, ..) = read_by(witness, &sim, &soc, &life);
    let msg = world::social::deed_message("Attack", doer, &edit::person(done_to.0), &Val::Absent, kernel::PlaceId(0), sim.now().day() as u32);
    let held = know::Held { claim: know::claim::Claim::of(&msg), confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: sim.now(), worn: 0 };
    soc.minds.learn_held(witness, held.clone());
    let (mine_after, print_after, x_after) = read_by(me, &sim, &soc, &life);
    assert_eq!(mine_before, mine_after, "a witness's evidence is not in my records");
    assert_eq!((print_before, &x_before), (print_after, &x_after));
    let (theirs_after, ..) = read_by(witness, &sim, &soc, &life);
    assert_ne!(theirs_before, theirs_after, "the witness's own context holds it, so the check can tell");
    // Observed by me (here: learnt from the witness), it enters my input.
    soc.minds.learn_held(me, know::Held { evidence: Evidence::Hearsay, teller: Some(witness), hops: 1, ..held });
    let (mine_told, _, x_told) = read_by(me, &sim, &soc, &life);
    assert_ne!(mine_after, mine_told);
    assert_ne!(x_after, x_told, "what I have been told moves my input vector");
}
