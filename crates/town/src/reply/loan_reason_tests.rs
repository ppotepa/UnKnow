use super::*;

fn with_empty_ground<T>(f: impl FnOnce(&Ground<'_>) -> T) -> T {
    let world = genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
    let sim = sim::Sim::new(world);
    let persona = overmind::Persona {
        sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
        temperament: world::Temperament { openness: kernel::Unit::HALF, discipline: kernel::Unit::HALF, sociability: kernel::Unit::HALF, warmth: kernel::Unit::HALF, neuroticism: kernel::Unit::HALF },
    };
    let soc = overmind::Society::from_world(sim.world(), persona, sim.now());
    let projects = crate::project::Projects::new();
    let g = Ground { sim: &sim, soc: &soc, needs: None, living: None, projects: &projects, stands: Vec::new(), quote: None, requests: &[] };
    f(&g)
}

#[test]
fn a_coin_purse_is_a_reason_only_when_it_is_short_of_the_request() {
    let enough = coin_lend_refusal(10, 37, Register::Plain);
    let refusal = enough.utt.content.as_ref().unwrap();
    assert_eq!(enough.utt.act, Act::Refuse);
    assert_eq!(refusal.pred, Concept::Lend);
    assert_eq!(refusal.coins, Some(10));
    assert!(refusal.reason.is_none(), "a sufficient purse does not explain the refusal");

    let short = coin_lend_refusal(10, 3, Register::Plain);
    let refusal = short.utt.content.as_ref().unwrap();
    let cause = refusal.reason.as_deref().expect("the real short purse explains the refusal");
    assert_eq!(cause.pred, Concept::Have);
    assert_eq!(cause.agent, Arg::Speaker);
    assert_eq!(cause.coins, Some(3));
}

#[test]
fn why_not_reuses_a_stated_cause_of_the_live_lend_refusal() {
    let refusal = Say::new(Act::Refuse, Concept::Lend)
        .agent(Np::Speaker)
        .patient(Np::Addressee)
        .thing(Np::The(Concept::Hammer))
        .because(Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::The(Concept::Hammer)))
        .plan();

    with_empty_ground(|ground| {
        assert_eq!(loan_ground(&refusal, PersonId(0), PersonId(1), ground), Some(LoanGround::Stated));
        let answer = Say::of_content(Act::Assert, stated_cause(Some(&refusal)).unwrap()).plan();
        assert_eq!(answer.utt.act, Act::Assert);
        assert_eq!(answer.utt.content.as_ref(), refusal.utt.content.as_ref().unwrap().reason.as_deref());
    });
}

#[test]
fn a_bare_refusal_without_evidence_does_not_invent_a_reason() {
    let refusal = Say::new(Act::Refuse, Concept::Lend)
        .agent(Np::Speaker)
        .patient(Np::Addressee)
        .thing(Np::The(Concept::Hammer))
        .plan();

    with_empty_ground(|ground| {
        assert_eq!(loan_ground(&refusal, PersonId(0), PersonId(1), ground), None);
    });
}

#[test]
fn why_not_does_not_reuse_an_unrelated_refusal_or_statement() {
    let sale = Say::new(Act::Refuse, Concept::Buy).thing(Np::Bare(Concept::Bread)).plan();
    let statement = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).coins(37).plan();

    with_empty_ground(|ground| {
        assert!(loan_ground(&sale, PersonId(0), PersonId(1), ground).is_none());
        assert!(loan_ground(&statement, PersonId(0), PersonId(1), ground).is_none());
        assert!(stated_cause(None).is_none());
    });
}

#[test]
fn a_newcomers_smith_refusal_is_explained_by_unfamiliarity_not_a_false_tool_claim() {
    let world = genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
    let smith = world.people.iter().find(|p| p.trade == "smith").unwrap().id;
    let asker = PersonId(world.people.len() as u32);
    let living = crate::living::Living::seed(&world, 1);
    let sim = sim::Sim::new(world);
    let persona = overmind::Persona {
        sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
        temperament: world::Temperament { openness: kernel::Unit::HALF, discipline: kernel::Unit::HALF, sociability: kernel::Unit::HALF, warmth: kernel::Unit::HALF, neuroticism: kernel::Unit::HALF },
    };
    let soc = overmind::Society::from_world(sim.world(), persona, sim.now());
    let projects = crate::project::Projects::new();
    let ground = Ground { sim: &sim, soc: &soc, needs: None, living: Some(&living), projects: &projects, stands: Vec::new(), quote: None, requests: &[] };
    let hammer = own_things(&ground, smith, Kind::Hammer);
    assert!(hammer.iter().any(|(id, _)| living.things.get(*id).is_some_and(|t| t.at == world::things::At::Held(smith))));
    assert!(!needs_tool(smith, Kind::Hammer, &ground));
    let relation = soc.minds.relation(smith, asker);
    let trust = i32::from(relation.trust)
        + i32::from(relation.liking) / 2
        + i32::from(relation.familiarity) / 2
        + projects.norms().loan_trust(smith, asker, relation.familiarity < 15)
        + promise_trust(&soc, smith, asker);
    assert_eq!(relation.familiarity, 0);
    assert!(trust < 20, "the fresh seed-one borrower must take the low-trust refusal branch: {trust}");

    let refusal = Say::new(Act::Refuse, Concept::Lend).agent(Np::Speaker).patient(Np::Addressee).thing(Np::The(Concept::Hammer)).plan();
    assert_eq!(loan_ground(&refusal, smith, asker, &ground), Some(LoanGround::Trust));
}
