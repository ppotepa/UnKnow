use super::*;
use crate::{Board, Ctx, Life};
use kernel::Unit;
use lingua::mcl::Operation;
use overmind::Persona;
use sim::Sim;
use world::{Params, Sheet, Skill, Temperament};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

/// A town of 16 run for some minutes with organic speech; every turn `respond` gave is kept.
fn run(seed: u64, minutes: u32) -> Vec<(Turn, bool)> {
    TURNS.with(|c| c.borrow_mut().clear());
    let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
    let mut board = Board::on_square(&world);
    let mut sim = Sim::new(world);
    let mut soc = overmind::Society::from_world(sim.world(), persona(), sim.now());
    soc.enable_affect();
    let mut life = Life::new(&sim, &mut soc);
    life.set_living(&sim);
    life.set_speech_mode(crate::organic::SpeechMode::Organic);
    for _ in 0..minutes {
        sim.advance(60);
        let mut timed = Vec::new();
        sim.drain_timed(&mut timed);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        for t in &timed {
            life.happening(t, None, &mut cx);
        }
        life.tick(&mut cx);
        if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
            life.morning(&mut cx);
        }
        life.take();
    }
    TURNS.with(|c| c.borrow().clone())
}

#[test]
fn main_is_unchanged() {
    let t = Turn::of(vec![plan(Act::Greet, None, Certainty::Sure, Register::Plain), plan(Act::Accept, None, Certainty::Sure, Register::Plain)], 1, None, 3);
    assert_eq!((t.main, t.latency, t.print, t.parts.len()), (1, 3, 0, 2));
    assert_eq!(t.plan().utt.act, Act::Accept);
}

#[test]
fn sentence_composition_accounts_for_prefixes_and_keeps_the_deeds_main() {
    let p = |act| plan(act, None, Certainty::Sure, Register::Plain);
    let first = Turn::of(vec![p(Act::Greet), p(Act::Assert)], 1, None, 1);
    let second = Turn::of(vec![p(Act::Greet), p(Act::Refuse)], 1, None, 2);
    let third = Turn::of(vec![p(Act::Greet), p(Act::Farewell)], 1, Some(Deed::Leave), 3);
    let joined = join_sentence_answers(vec![first, second, third]).expect("three replies");
    assert_eq!(joined.parts.iter().map(|part| part.said.plan.utt.act).collect::<Vec<_>>(),
        [Act::Assert, Act::Refuse, Act::Farewell]);
    assert_eq!(joined.main, 2);
    assert!(matches!(joined.deed(), Some(Deed::Leave)));
    assert_eq!(joined.latency, 3);

    let first = Turn::of(vec![p(Act::Greet), p(Act::Assert)], 1, None, 1);
    let second = Turn::of(vec![p(Act::Greet), p(Act::Farewell)], 1, Some(Deed::Leave), 2);
    let joined = join_sentence_answers(vec![first, second]).expect("two replies");
    assert_eq!(joined.parts.iter().map(|part| part.said.plan.utt.act).collect::<Vec<_>>(),
        [Act::Greet, Act::Assert, Act::Farewell]);
    assert_eq!(joined.main, 2);
}

#[test]
fn bounded_answers_keep_stock_when_a_price_would_displace_another_answer() {
    let p = |act| plan(act, None, Certainty::Sure, Register::Plain);
    let stock = || Turn::stock_and_price(p(Act::Assert), p(Act::Offer), 0);
    let first = Turn::one(p(Act::Greet), None, 0);
    let third = Turn::one(p(Act::Refuse), None, 0);
    let mut earlier = stock();
    let mut later = join_sentence_answers(vec![first, third]).unwrap();
    Turn::bound_pair(&mut earlier, &mut later);
    assert_eq!(earlier.parts.iter().map(|part| part.role).collect::<Vec<_>>(), [Role::Stock]);
    assert_eq!(earlier.plan().utt.act, Act::Assert);
    assert_eq!(later.parts.len(), 2);

    let mut earlier = stock();
    let mut later = Turn::one(p(Act::Refuse), None, 0);
    Turn::bound_pair(&mut earlier, &mut later);
    assert_eq!(earlier.parts.iter().map(|part| part.role).collect::<Vec<_>>(), [Role::Stock, Role::Price]);
    assert_eq!(earlier.plan().utt.act, Act::Offer);
}

fn check_to_is_the_facing_record(minutes: u32) {
    let turns = run(2, minutes);
    let mut faced = 0;
    for (t, has) in &turns {
        for s in &t.parts {
            let Operation::Say { to, .. } = &s.said.op else { panic!("not a Say") };
            assert_eq!(*to, has.then_some(FACING_RECORD));
            faced += usize::from(*has);
        }
    }
    assert!(faced > 0, "no reply faced anyone");
}

#[test]
fn to_is_the_facing_record_short() {
    check_to_is_the_facing_record(8 * 60);
}

mod slow {
    use super::*;

    #[test]
    fn to_is_the_facing_record() {
        check_to_is_the_facing_record(6 * 24 * 60);
    }
}
