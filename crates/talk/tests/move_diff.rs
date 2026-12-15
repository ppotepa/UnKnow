//! `Move::new` and `Move::claim` (docs/lingua.md 13.3, step 3S3b): over a wide set of claims, the
//! constructor equals the struct expression and the reader gives the topic.
use kernel::{PersonId, PlaceId};
use know::claim::Claim;
use lingua::mcl::frame_conv::event_message;
use talk::{Act, Move, Tone};
use world::{Ref, Role, Thing, Verb};

fn base(v: Verb) -> Claim {
    let a = if v.takes(Role::Agent) { Ref::Beast(0) } else { Ref::Unknown };
    let p = if v.takes(Role::Patient) { Ref::Person(PersonId(12)) } else { Ref::Unknown };
    let t = if v.takes(Role::Thing) { Thing::Coins(5) } else { Thing::None };
    Claim::of(&event_message(v, a, p, t, v.takes(Role::Place).then_some(PlaceId(4)), v.takes(Role::Time).then_some(61), None))
}

fn all_claims() -> Vec<Claim> {
    let mut out = Vec::new();
    for v in Verb::ALL {
        for start in [base(v), Claim::event(v)] {
            for m in [start.clone(), start.not(), start.maybe(), start.wanted_by(Ref::Person(PersonId(3))), start.asks(Role::Agent), start.asks_if()] {
                out.push(m);
            }
            for r in [Ref::Unknown, Ref::Someone, Ref::Kind(3), Ref::Person(PersonId(0)), Ref::Town] {
                if v.takes(Role::Agent) {
                    out.push(start.edited(|f| f.agent(r)));
                }
                if v.takes(Role::Patient) {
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
fn new_is_the_struct_expression_and_claim_is_from_frame() {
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
