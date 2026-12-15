//! Differential test of `Claim` against `Frame` (docs/lingua.md 13.1, step 3S1c): over the set
//! of frames of 3S1a every comparison, the order, the hash bytes and the token of a claim
//! equal the frame's. The set is the one of `lingua`'s `tests_c.rs`, widened with rival cases.
use kernel::{Hash64, PersonId, PlaceId};
use know::claim::Claim;
use lingua::mcl::frame_conv::from_frame;
use lingua::mcl::frame_rules::round_trips;
use lingua::mcl::{Certainty, Message, Node, Source, Tense};
use world::{Frame, Mode, Ref, Role as FRole, Thing as FThing, Verb, When, Where};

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


pub fn all_frames() -> Vec<Frame> {
    let mut v: Vec<Frame> = Verb::ALL.into_iter().flat_map(frames).collect();
    v.sort();
    v.dedup();
    v
}

/// Frames paired for the two-claim operations: every frame with itself, with its neighbours in
/// the sorted set and with every blurring of it; plus the rival cases.
fn pairs(set: &[Frame]) -> Vec<(Frame, Frame)> {
    let mut out = Vec::new();
    for (i, f) in set.iter().enumerate() {
        for g in set.iter().take((i + 7).min(set.len())).skip(i.saturating_sub(6)) {
            out.push((*f, *g));
            out.push((*g, *f));
        }
        for role in FRole::ALL {
            for today in [0, days(f), days(f) + 40] {
                let g = f.blur(role, &kind_a, today);
                out.push((*f, g));
                out.push((g, *f));
            }
        }
    }
    // Strided partners across the whole set, so that far frames meet too.
    for (i, f) in set.iter().enumerate() {
        let g = set[(i * 7919 + 13) % set.len()];
        out.push((*f, g));
    }
    let attack = |a: Ref, p: Ref, w: Where, t: When| Frame::new(Verb::Attack).agent(a).patient(p).at(w).on(t);
    let someone = Ref::Person(PersonId(1));
    let (x, y) = (Ref::Person(PersonId(2)), Ref::Person(PersonId(3)));
    let on = When::Day(10);
    let a = attack(x, someone, Where::At(PlaceId(4)), on);
    let b = attack(y, someone, Where::At(PlaceId(4)), on);
    out.push((a, b));
    out.push((a, a.mode(Mode::Not)));
    out.push((a.mode(Mode::Not), attack(x, someone, Where::InTown, on)));
    out.push((attack(x, someone, Where::InTown, on).mode(Mode::Not), a));
    out.push((attack(x, someone, Where::At(PlaceId(5)), on).mode(Mode::Not), a));
    let kill = |k: Ref, p: Ref| Frame::new(Verb::Kill).agent(k).patient(p).on(on);
    out.push((kill(x, someone), kill(y, someone)));
    out.push((kill(x, someone), kill(x, someone).mode(Mode::Not)));
    let live = |at: u32, t: When| Frame::new(Verb::Dwell).agent(someone).at(Where::At(PlaceId(at))).on(t);
    out.push((live(1, on), live(2, on)));
    out.push((live(1, on), live(2, When::Day(11))));
    out
}

fn bytes(f: impl FnOnce(&mut Hash64)) -> u64 {
    let mut h = Hash64::new();
    f(&mut h);
    h.finish()
}

#[test]
fn from_frame_keeps_the_view_and_knows_when_it_is_exact() {
    let set = all_frames();
    let mut inexact = 0;
    for f in &set {
        let c = Claim::from_frame(f);
        assert_eq!(c.view(), f);
        assert_eq!(c.message(), &from_frame(f));
        assert_eq!(c.exact(), round_trips(f), "{f:?}");
        inexact += usize::from(!c.exact());
        assert_eq!(c.specificity(), f.specificity());
    }
    assert!(inexact > 0, "the set holds a question about a filled role");
    println!("{} frames, {inexact} not exact", set.len());
}

#[test]
fn covers_merge_and_contradicts_are_the_frames() {
    let set = all_frames();
    let (mut n, mut merged, mut covered, mut clashed) = (0usize, 0usize, 0usize, 0usize);
    for (f, g) in pairs(&set) {
        let (a, b) = (Claim::from_frame(&f), Claim::from_frame(&g));
        n += 1;
        assert_eq!(a.covers(&b), f.covers(&g), "covers {f:?} {g:?}");
        assert_eq!(a.contradicts(&b), f.contradicts(&g), "contradicts {f:?} {g:?}");
        let want = f.merge(&g);
        let got = a.merge(&b);
        assert_eq!(got.as_ref().map(|c| *c.view()), want, "merge {f:?} {g:?}");
        if let Some(c) = got {
            merged += 1;
            assert!(c.message().validate().is_ok());
        }
        covered += usize::from(f.covers(&g));
        clashed += usize::from(f.contradicts(&g));
    }
    println!("{n} pairs: {covered} cover, {merged} merge, {clashed} contradict");
    assert!(merged > 100 && covered > 100 && clashed > 5);
}

#[test]
fn blur_is_the_frames() {
    let set = all_frames();
    for f in &set {
        let a = Claim::from_frame(f);
        for kind_of in [&kind_a as &dyn Fn(PersonId) -> u8, &kind_b] {
            for role in FRole::ALL {
                for today in [0, days(f), days(f) + 30, 1_000_000] {
                    let g = f.blur(role, kind_of, today);
                    let c = a.blur(role, kind_of, today);
                    assert_eq!(c.view(), &g, "{f:?} {role:?} {today}");
                    assert_eq!(c, Claim::from_frame(&g));
                    assert!(c.specificity() <= a.specificity());
                }
            }
        }
    }
}

#[test]
fn the_order_the_hash_and_the_token_come_from_the_message() {
    // Since 4L1a: the order is the frame's (a key of the message), the hash is the message's
    // canonical bytes, the token is the message's text in hex, and a frame's token is still read.
    let set = all_frames();
    let claims: Vec<Claim> = set.iter().map(Claim::from_frame).collect();
    // The exact claims (the message gives the frame back) sort as their frames, strictly.
    let exact: Vec<&Claim> = claims.iter().filter(|c| c.exact()).collect();
    for w in exact.windows(2) {
        assert!(w[0] < w[1], "{:?} {:?}", w[0].view(), w[1].view());
    }
    for (f, c) in set.iter().zip(&claims) {
        let mut canon = Hash64::new();
        c.hash_into(&mut canon);
        let mut view = Hash64::new();
        f.hash_into(&mut view);
        assert_ne!(canon.finish(), view.finish(), "the hash is the message's now: {f:?}");
        let token = c.encode();
        assert_ne!(token, f.encode(), "version 2 is not the frame's token");
        let back = Claim::decode(&token).unwrap_or_else(|| panic!("a version 2 token decodes: {f:?}"));
        assert_eq!(back, *c);
        assert_eq!(back.view(), f, "a token keeps the view: a version 2 token of an inexact claim carries it after a ~");
        assert_eq!(back.encode(), token);
        assert_eq!(token.contains('~'), !c.exact());
        // The legacy token of the frame reads as the same message.
        let old = Claim::decode(&f.encode()).expect("a version 1 token decodes");
        assert_eq!(old.message(), c.message(), "{f:?}");
        assert_eq!(old.view(), f, "the legacy token keeps the whole frame");
        assert_eq!(old.encode(), token);
    }
    assert!(Claim::decode("zz").is_none());
    assert!(Claim::decode("").is_none());
}

#[test]
fn std_hash_follows_the_message() {
    use std::hash::{Hash, Hasher};
    let f = base(Verb::Attack);
    let (a, b) = (Claim::from_frame(&f), Claim::from_frame(&f));
    let h = |c: &Claim| {
        let mut s = std::collections::hash_map::DefaultHasher::new();
        c.hash(&mut s);
        s.finish()
    };
    assert_eq!(h(&a), h(&b));
}

#[test]
fn try_from_message_takes_a_frames_message_and_refuses_the_rest_with_a_reason() {
    for f in all_frames() {
        if !round_trips(&f) {
            continue;
        }
        let c = Claim::try_from_message(&from_frame(&f)).expect("a frame's message");
        assert_eq!(c.view(), &f);
        assert!(c.exact());
    }
    let m = from_frame(&base(Verb::Attack));
    let mut s = m.clone();
    s.source = Source::Rumour;
    assert_eq!(Claim::try_from_message(&s).unwrap_err(), vec!["source"]);
    let mut k = m.clone();
    k.certainty = Certainty::Think;
    assert_eq!(Claim::try_from_message(&k).unwrap_err(), vec!["certainty"]);
    let mut t = m.clone();
    if let Some(Node::Ev { attrs, .. }) = t.nodes.first_mut() {
        attrs.tense = Some((Tense::Past, None));
    }
    assert_eq!(Claim::try_from_message(&t).unwrap_err(), vec!["attribute"]);
    let g = Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    assert!(Claim::try_from_message(&g).is_err());
}
