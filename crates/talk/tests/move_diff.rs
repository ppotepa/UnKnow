//! Differential test of `Move::new` and `Move::claim` (docs/lingua.md 13.3, step 3S3b): over
//! the set of frames of 3S1c, the constructor equals the struct expression and the reader is
//! `Claim::from_frame` of the topic; `Move` stays `Copy` and keeps its size.
use kernel::{PersonId, PlaceId};
use know::claim::Claim;
use talk::{Act, Move, Tone};
use world::{Frame, Mode, Ref, Role, Thing, Verb, When, Where};

fn base(v: Verb) -> Frame {
    let mut f = Frame::new(v);
    if v.takes(Role::Agent) {
        f = f.agent(Ref::Beast(0));
    }
    if v.takes(Role::Patient) {
        f = f.patient(Ref::Person(PersonId(12)));
    }
    if v.takes(Role::Thing) {
        f = f.thing(Thing::Coins(5));
    }
    if v.takes(Role::Place) {
        f = f.at(Where::At(PlaceId(4)));
    }
    if v.takes(Role::Time) {
        f = f.on(When::Day(61));
    }
    f
}

fn all_frames() -> Vec<Frame> {
    let modes = [Mode::Fact, Mode::Not, Mode::Maybe, Mode::Wants(Ref::Person(PersonId(3))), Mode::Asks(Role::Agent), Mode::AsksIf];
    let mut out = Vec::new();
    for v in Verb::ALL {
        for start in [base(v), Frame::new(v)] {
            for m in modes {
                out.push(start.mode(m));
            }
            for r in [Ref::Unknown, Ref::Someone, Ref::Kind(3), Ref::Person(PersonId(0)), Ref::Town] {
                if v.takes(Role::Agent) {
                    out.push(start.agent(r));
                }
                if v.takes(Role::Patient) {
                    out.push(start.patient(r));
                }
            }
        }
    }
    out.retain(|f| f.valid());
    out.sort();
    out.dedup();
    out
}

fn needs_copy<T: Copy>() {}

#[test]
fn new_is_the_struct_expression_and_claim_is_from_frame() {
    let frames = all_frames();
    assert!(frames.len() > 250, "the set is wide: {}", frames.len());
    let tones = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];
    let mut n = 0usize;
    for (i, f) in frames.iter().enumerate() {
        let c = Claim::from_frame(f);
        let act = Act::ALL[i % Act::ALL.len()];
        let tone = tones[i % 4];
        let (a, b) = (PersonId(i as u32 % 7), PersonId(1 + i as u32 % 5));
        let made = Move::new(a, b, act, tone, Some(&c));
        let lit = Move { actor: a, target: b, act, tone, topic: Some(*f) };
        assert_eq!(made, lit);
        assert_eq!(made.claim(), Some(Claim::from_frame(f)));
        assert_eq!(made.claim().unwrap().view(), f);
        n += 1;
    }
    for act in Act::ALL {
        for tone in tones {
            let made = Move::new(PersonId(1), PersonId(2), act, tone, None);
            assert_eq!(made, Move { actor: PersonId(1), target: PersonId(2), act, tone, topic: None });
            assert_eq!(made.claim(), None);
        }
    }
    assert_eq!(n, frames.len());
}

#[test]
fn move_stays_copy_and_keeps_its_size() {
    needs_copy::<Move>();
    let frame_size = std::mem::size_of::<Option<Frame>>();
    let m = std::mem::size_of::<Move>();
    assert!(m >= frame_size);
    // actor and target (4 each), act and tone (1 each), the topic, with alignment.
    assert!(m <= frame_size + 16, "size_of::<Move>() is {m}");
    let a = Move::new(PersonId(1), PersonId(2), Act::Tell, Tone::Plain, None);
    let b = a;
    assert_eq!(a, b);
}
