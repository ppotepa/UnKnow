//! The frame's ladders run on the message (packet 3S1a): `blur_role` against `Frame::blur`.

use super::frame_blur::blur_role;
use super::frame_conv::{from_frame, to_frame};
use crate::{Frame, Mode, Ref, Role as FRole, Thing as FThing, Verb, When, Where};
use kernel::{PersonId, PlaceId};

fn kind_a(p: PersonId) -> u8 {
    (p.0 % 5) as u8
}

/// A kind beyond the sixteen trades rides as a count.
fn kind_b(p: PersonId) -> u8 {
    ((p.0 * 7 + 13) % 40) as u8
}

fn base(v: Verb) -> Frame {
    let mut f = Frame::new(v);
    if v.takes(FRole::Agent) {
        f = f.agent(Ref::Beast(0));
    }
    if v.takes(FRole::Patient) {
        f = f.patient(Ref::Person(PersonId(12)));
    }
    if v.takes(FRole::Thing) {
        f = f.thing(FThing::Coins(5));
    }
    if v.takes(FRole::Place) {
        f = f.at(Where::At(PlaceId(4)));
    }
    if v.takes(FRole::Time) {
        f = f.on(When::Day(61));
    }
    f
}

const REFS: [Ref; 12] = [
    Ref::Unknown,
    Ref::Unspecified,
    Ref::Someone,
    Ref::SomeBeast,
    Ref::Kind(0),
    Ref::Kind(15),
    Ref::Kind(200),
    Ref::Person(PersonId(0)),
    Ref::Person(PersonId(u32::MAX / 8)),
    Ref::Beast(0),
    Ref::Beast(3),
    Ref::Town,
];
const PLACES: [Where; 7] =
    [Where::Unknown, Where::Wild(7), Where::Outside, Where::InTown, Where::Near(PlaceId(5)), Where::At(PlaceId(4)), Where::At(PlaceId(0))];
const TIMES: [When; 7] = [When::Unknown, When::LongAgo, When::Lately, When::About(40), When::About(61), When::Day(61), When::Day(0)];
const THINGS: [FThing; 7] =
    [FThing::None, FThing::Item(1), FThing::Item(30), FThing::Coins(5), FThing::Fields, FThing::Help, FThing::Feeling(3)];

fn modes() -> [Mode; 6] {
    [Mode::Fact, Mode::Not, Mode::Maybe, Mode::Wants(Ref::Person(PersonId(3))), Mode::Asks(FRole::Agent), Mode::AsksIf]
}

/// For each verb: every rung of every role, one role at a time over a full frame and over an
/// empty one, in every mode, and the frames that blurring those reaches.
fn frames(v: Verb) -> Vec<Frame> {
    let mut out = Vec::new();
    for start in [base(v), Frame::new(v)] {
        for r in REFS {
            if v.takes(FRole::Agent) {
                out.push(start.agent(r));
            }
            if v.takes(FRole::Patient) {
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
        for role in [FRole::Agent, FRole::Patient, FRole::Thing, FRole::Place, FRole::Time] {
            more.push(f.mode(Mode::Asks(role)));
        }
    }
    out.extend(more);
    out.retain(|f| f.valid());
    out.sort();
    out.dedup();
    out
}

fn days(f: &Frame) -> u32 {
    match f.time {
        When::Day(d) | When::About(d) => d,
        _ => 61,
    }
}

#[test]
fn blur_role_is_the_frames_ladder_on_the_message() {
    let (mut compared, mut moved) = (0usize, 0usize);
    for v in Verb::ALL {
        for f in frames(v) {
            let m = from_frame(&f);
            let d = days(&f);
            for kind_of in [&kind_a as &dyn Fn(PersonId) -> u8, &kind_b] {
                for role in FRole::ALL {
                    for today in [0, d, d + 29, d + 30, d + 31, 1_000_000] {
                        let g = f.blur(role, kind_of, today);
                        let want = from_frame(&g);
                        let got = blur_role(&m, role, kind_of, today);
                        compared += 1;
                        assert_eq!(got, want, "{v:?} {role:?} today {today}: {f:?} -> {g:?}\n  {}\n  {}", got.spell(), want.spell());
                        // The frame of it is the frame blurred (a role that is asked holds no value).
                        match f.mode {
                            Mode::Asks(_) => assert_eq!(to_frame(&got), to_frame(&want)),
                            _ => assert_eq!(to_frame(&got), Ok(g), "{f:?} {role:?}"),
                        }
                        // Specificity of the frame falls exactly when the frame changes.
                        assert_eq!(g.specificity() < f.specificity(), g != f, "{f:?} {role:?} {today}");
                        assert!(g.specificity() <= f.specificity());
                        assert!(got.validate().is_ok(), "{}", got.spell());
                        if got != m {
                            moved += 1;
                        }
                    }
                }
            }
        }
    }
    println!("blur_role compared {compared} times, {moved} changed the message");
    assert!(moved > 1000);
}

#[test]
fn a_message_that_is_not_a_frames_stays() {
    let m = super::Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    for role in FRole::ALL {
        assert_eq!(blur_role(&m, role, &kind_a, 70), m);
    }
}
