use super::oracle::*;
use super::*;
use kernel::{PlaceId, Unit};
use overmind::{claim_of, Persona};
use world::{Gist, Facet, Sheet, Skill, Temperament};

const REFS: [Who; 12] = [
    Who::Unknown,
    Who::Unspecified,
    Who::Someone,
    Who::SomeBeast,
    Who::Kind(0),
    Who::Kind(15),
    Who::Kind(200),
    Who::Person(PersonId(0)),
    Who::Person(PersonId(u32::MAX / 8)),
    Who::Beast(0),
    Who::Beast(3),
    Who::Town,
];
const PLACES: [Site; 7] = [Site::Unknown, Site::Wild(7), Site::Outside, Site::InTown, Site::Near(PlaceId(5)), Site::At(PlaceId(4)), Site::At(PlaceId(0))];
const TIMES: [Moment; 7] = [Moment::Unknown, Moment::LongAgo, Moment::Lately, Moment::About(40), Moment::About(61), Moment::Day(61), Moment::Day(0)];
const THINGS: [Stuff; 7] = [Stuff::None, Stuff::Item(1), Stuff::Item(30), Stuff::Coins(5), Stuff::Fields, Stuff::Help, Stuff::Feeling(3)];

fn modes() -> [Stance; 6] {
    [Stance::Fact, Stance::Not, Stance::Maybe, Stance::Wants(Who::Person(PersonId(3))), Stance::Asks(Facet::Agent), Stance::AsksIf]
}

/// The set of `know/tests/claim_diff.rs` (3S1a), copied: for each verb,
/// every rung of every role in every mode, with the vague references.
fn base(v: &'static str) -> Gist {
    let mut f = Gist::new(v);
    if world::takes(v, Facet::Agent) {
        f = f.agent(Who::Beast(0));
    }
    if world::takes(v, Facet::Patient) {
        f = f.patient(Who::Person(PersonId(12)));
    }
    if world::takes(v, Facet::Thing) {
        f = f.thing(Stuff::Coins(5));
    }
    if world::takes(v, Facet::Place) {
        f = f.at(Site::At(PlaceId(4)));
    }
    if world::takes(v, Facet::Time) {
        f = f.on(Moment::Day(61));
    }
    f
}

fn frames(v: &'static str) -> Vec<Gist> {
    let mut out = Vec::new();
    for start in [base(v), Gist::new(v)] {
        for r in REFS {
            if world::takes(v, Facet::Agent) {
                out.push(start.agent(r));
            }
            if world::takes(v, Facet::Patient) {
                out.push(start.patient(r));
            }
        }
        for w in PLACES {
            out.push(start.at(w));
        }
        for t in TIMES {
            out.push(start.on(t));
        }
        for t in THINGS {
            out.push(start.thing(t));
        }
    }
    let mut more = Vec::new();
    for f in &out {
        for m in modes() {
            more.push(f.mode(m));
        }
        for role in [Facet::Agent, Facet::Patient, Facet::Thing, Facet::Place, Facet::Time] {
            more.push(f.mode(Stance::Asks(role)));
        }
    }
    out.extend(more);
    out.retain(|f| f.valid());
    out
}

fn set() -> Vec<Gist> {
    let mut v: Vec<Gist> = world::Gist::VERBS.into_iter().flat_map(frames).map(|g| Gist::of(&g.message()).unwrap_or(g)).collect();
    v.sort();
    v.dedup();
    v
}

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

/// The town of a seed: 44 tiles to a side and 16 people, as `pin.rs` builds it.
fn town(seed: u64) -> (Sim, Society) {
    let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
    let sim = Sim::new(world);
    let soc = Society::from_world(sim.world(), persona(), sim.now());
    (sim, soc)
}

/// The weights are pure: the same claim, person and world give the same numbers however often they are asked, and asking
/// for one does not move another (F255; `weigh` has no diagnostics switch, so repeatability is the whole of the contract).
#[test]
fn the_same_input_gives_the_same_weights_each_time_it_is_asked() {
    let (sim, soc) = town(1);
    let set = set();
    assert!(!set.is_empty());
    let mut compared = 0u32;
    for f in set.iter().step_by(11) {
        let c = claim_of(f);
        let first: Vec<_> = (0..4u32).map(PersonId).map(|who| (threat_claim(&c), nearness_claim(who, &c, &sim, &soc),
            could_fill_claim(who, &c, &soc), press_claim(who, &c, &sim, &soc))).collect();
        // Ask in the other order, and twice: nothing remembered between calls changes an answer.
        let again: Vec<_> = (0..4u32).rev().map(PersonId).map(|who| (threat_claim(&c), nearness_claim(who, &c, &sim, &soc),
            could_fill_claim(who, &c, &soc), press_claim(who, &c, &sim, &soc))).collect::<Vec<_>>().into_iter().rev().collect();
        assert_eq!(first, again, "weights of {f:?}");
        compared += 1;
    }
    assert!(compared > 0, "at least one claim was compared");
}

#[test]
fn the_set_is_not_empty_and_each_claim_gives_its_frame_back() {
    let set = set();
    assert!(!set.is_empty());
    assert!(set.iter().all(|f| claim_of(f).gist() == f));
}

#[test]
fn threat_claim_is_threat_and_the_twins_are_the_old_frame_forms() {
    // The seeds are independent pure comparisons; nothing thread-local is shared.
    golden::par(vec![1u64, 2, 3], |seed| {
        let (sim, soc) = town(seed);
        for f in set() {
            let c = claim_of(&f);
            assert_eq!(threat_claim(&c), threat_old(&f), "threat of {f:?}");
            for who in (0..6u32).map(PersonId) {
                assert_eq!(nearness_claim(who, &c, &sim, &soc), nearness_old(who, &f, &sim, &soc), "nearness of {f:?}");
                assert_eq!(could_fill_claim(who, &c, &soc), could_fill_old(who, &f, &soc), "could_fill of {f:?}");
                let old = press_old(who, &f, &sim, &soc);
                assert_eq!(press_claim(who, &c, &sim, &soc), old, "press of {f:?} for {who:?}");
            }
        }
    });
}

#[test]
fn options_claim_is_the_old_options_in_list_and_order() {
    let set = set();
    let on_board: Vec<Gist> = set.iter().step_by(37).copied().collect();
    let on_board_claims: Vec<Claim> = on_board.iter().map(claim_of).collect();
    // The seeds are independent pure comparisons; nothing thread-local is shared.
    golden::par(vec![1u64, 2, 3], |seed| {
        let (sim, soc) = town(seed);
        let none: &[Gist] = &[];
        let no_claims: &[Claim] = &[];
        for (posted, claims, office) in [(none, no_claims, None), (on_board.as_slice(), on_board_claims.as_slice(), Some(PersonId(0)))] {
            let sc = Scene { sim: &sim, soc: &soc, office, posted: claims };
            for f in &set {
                let c = claim_of(f);
                for who in (0..6u32).map(PersonId) {
                    let old = options_old(&sc, posted, who, f, 8);
                    assert_eq!(sc.options_claim(who, &c, 8), old, "options of {f:?} for {who:?} on seed {seed}");
                }
            }
        }
    });
}
