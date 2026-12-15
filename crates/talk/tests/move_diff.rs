//! `Move::new` and `Move::claim` (docs/lingua.md 13.3, step 3S3b): over a wide set of claims, the
//! constructor equals the struct expression and the reader gives the topic.
use kernel::{PersonId, PlaceId};
use know::claim::Claim;
use lingua::mcl::gist::event_message;
use talk::{Act, Move, Tone};
use world::{Who, Facet, Stuff};

fn base(v: &'static str) -> Claim {
    let a = if world::takes(v, Facet::Agent) { Who::Beast(0) } else { Who::Unknown };
    let p = if world::takes(v, Facet::Patient) { Who::Person(PersonId(12)) } else { Who::Unknown };
    let t = if world::takes(v, Facet::Thing) { Stuff::Coins(5) } else { Stuff::None };
    Claim::of(&event_message(v, a, p, t, world::takes(v, Facet::Place).then_some(PlaceId(4)), world::takes(v, Facet::Time).then_some(61), None))
}

fn all_claims() -> Vec<Claim> {
    let mut out = Vec::new();
    for v in world::Gist::VERBS {
        for start in [base(v), Claim::event(v)] {
            for m in [start.clone(), start.not(), start.maybe(), start.wanted_by(Who::Person(PersonId(3))), start.asks(Facet::Agent), start.asks_if()] {
                out.push(m);
            }
            for r in [Who::Unknown, Who::Someone, Who::Kind(3), Who::Person(PersonId(0)), Who::Town] {
                if world::takes(v, Facet::Agent) {
                    out.push(start.edited(|f| f.agent(r)));
                }
                if world::takes(v, Facet::Patient) {
                    out.push(start.edited(|f| f.patient(r)));
                }
            }
        }
    }
    out.retain(|c| c.valid());
    out.sort();
    out.dedup();
    out
}

#[test]
fn new_is_the_struct_expression_and_claim_is_from_gist() {
    let claims = all_claims();
    assert!(claims.len() > 250, "the set is wide: {}", claims.len());
    let tones = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];
    let mut n = 0usize;
    for (i, c) in claims.iter().enumerate() {
        let act = Act::ALL[i % Act::ALL.len()];
        let tone = tones[i % 4];
        let (a, b) = (PersonId(i as u32 % 7), PersonId(1 + i as u32 % 5));
        let made = Move::new(a, b, act, tone, Some(c));
        let lit = Move { actor: a, target: b, act, tone, topic: Some(c.clone()) };
        assert_eq!(made, lit);
        assert_eq!(made.claim(), Some(c));
        n += 1;
    }
    for act in Act::ALL {
        for tone in tones {
            let made = Move::new(PersonId(1), PersonId(2), act, tone, None);
            assert_eq!(made, Move { actor: PersonId(1), target: PersonId(2), act, tone, topic: None });
            assert_eq!(made.claim(), None);
        }
    }
    assert_eq!(n, claims.len());
}
