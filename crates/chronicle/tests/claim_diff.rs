//! The chronicle's sources on claims (docs/lingua.md 13.3, step 3S3f): 400 random calls give the
//! same answers as a reference map, and the first source is kept.
use std::collections::BTreeMap;

use chronicle::{Chronicle, Kind};
use kernel::{EventId, GameTime, PersonId};
use know::claim::Claim;
use know::claim::build::deed;
use kernel::PlaceId;
use world::{Ref, Thing, Verb};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn claim(r: &mut Rng) -> Claim {
    let verbs = [Verb::Attack, Verb::Kill, Verb::Dwell];
    let verb = verbs[(r.next() % 3) as usize];
    let who = PersonId((r.next() % 4) as u32);
    let thing = Thing::Coins((r.next() % 3) as u16);
    let day = (r.next() % 3) as u32;
    deed(verb, who, Ref::Unknown, thing, PlaceId(1), day)
}

#[test]
fn sources_agree_with_a_reference_map() {
    let mut r = Rng(7);
    let mut c = Chronicle::new();
    let mut reference: BTreeMap<(PersonId, Claim), EventId> = BTreeMap::new();
    let mut hits = 0;
    for i in 0..400u32 {
        let who = PersonId((r.next() % 3) as u32);
        let claim = claim(&mut r);
        let ev = EventId(i);
        let want = reference.get(&(who, claim.clone())).copied();
        assert_eq!(c.source(who, &claim), want);
        hits += usize::from(want.is_some());
        match i % 3 {
            0 | 1 => c.set_source(who, &claim, ev),
            _ => {
                c.set_source(who, &claim, ev);
                c.set_source(who, &claim, EventId(i + 1000));
            }
        }
        reference.entry((who, claim.clone())).or_insert(ev);
    }
    assert!(hits > 100);
    for ((who, f), ev) in &reference {
        assert_eq!(c.source(*who, f), Some(*ev));
    }
}

#[test]
fn discarding_lines_keeps_sources_and_text() {
    let mut c = Chronicle::new();
    let claim = Claim::event(Verb::Dwell).edited(|f| f.agent(Ref::Person(PersonId(1))));
    let id = c.push(Kind::Key, GameTime::default(), None, "Z", &[]);
    c.set_source(PersonId(1), &claim, id);
    let before = c.lines_from(0).to_vec();
    c.discard_through(1);
    assert_eq!(c.source(PersonId(1), &claim), Some(id));
    assert_eq!(c.len(), before.len());
    assert!(c.lines_from(0).is_empty());
}
