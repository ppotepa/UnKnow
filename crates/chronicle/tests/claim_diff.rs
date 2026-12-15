//! Differential test of the chronicle's sources on claims (docs/lingua.md 13.3, step 3S3f):
//! 400 random calls through the frame functions and through the claim twins give the same
//! answers as a reference map, and the first source is kept.
use std::collections::BTreeMap;

use chronicle::{Chronicle, Kind};
use kernel::{EventId, GameTime, PersonId};
use know::claim::Claim;
use world::{Frame, Ref, Thing, Verb, When};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn frame(r: &mut Rng) -> Frame {
    let verbs = [Verb::Attack, Verb::Kill, Verb::Dwell];
    let mut f = Frame::new(verbs[(r.next() % 3) as usize]);
    if f.verb.takes(world::Role::Agent) {
        f = f.agent(Ref::Person(PersonId((r.next() % 4) as u32)));
    }
    if f.verb.takes(world::Role::Thing) {
        f = f.thing(Thing::Coins((r.next() % 3) as u16));
    }
    if f.verb.takes(world::Role::Time) {
        f = f.on(When::Day((r.next() % 3) as u32));
    }
    f
}

#[test]
fn sources_agree_through_frames_and_twins() {
    let mut r = Rng(7);
    let mut c = Chronicle::new();
    let mut reference: BTreeMap<(PersonId, Frame), EventId> = BTreeMap::new();
    let mut hits = 0;
    for i in 0..400u32 {
        let who = PersonId((r.next() % 3) as u32);
        let f = frame(&mut r);
        let claim = Claim::from_frame(&f);
        let ev = EventId(i);
        let want = reference.get(&(who, f)).copied();
        if i % 2 == 0 {
            assert_eq!(c.source(who, &f), want);
            assert_eq!(c.source_claim(who, &claim), want);
        } else {
            assert_eq!(c.source_claim(who, &claim), want);
            assert_eq!(c.source(who, &f), want);
        }
        hits += usize::from(want.is_some());
        match i % 3 {
            0 => c.set_source(who, &f, ev),
            1 => c.set_source_claim(who, &claim, ev),
            _ => {
                c.set_source(who, &f, ev);
                c.set_source_claim(who, &claim, EventId(i + 1000));
            }
        }
        reference.entry((who, f)).or_insert(ev);
    }
    assert!(hits > 100);
    for ((who, f), ev) in &reference {
        assert_eq!(c.source(*who, f), Some(*ev));
        assert_eq!(c.source_claim(*who, &Claim::from_frame(f)), Some(*ev));
    }
}

#[test]
fn discarding_lines_keeps_sources_and_text() {
    let mut c = Chronicle::new();
    let f = Frame::new(Verb::Dwell).agent(Ref::Person(PersonId(1)));
    let claim = Claim::from_frame(&f);
    let id = c.push(Kind::Key, GameTime::default(), None, "Z", &[]);
    c.set_source_claim(PersonId(1), &claim, id);
    let before = c.lines_from(0).to_vec();
    c.discard_through(1);
    assert_eq!(c.source(PersonId(1), &f), Some(id));
    assert_eq!(c.len(), before.len());
    assert!(c.lines_from(0).is_empty());
}
