//! The claims of `know` over the whole set of their shapes (docs/lingua.md 13.1, step 3S1c;
//! 4L1h: the frame oracle is the golden `golden/know-claim-diff.txt`, written from the frames
//! before they went). Every claim of the set, its message, its exactness, its specificity, its
//! token, its covering, merging and contradicting with every other, and its blurring, is
//! digested; the digests are the golden. The set is built from claims only, with the edits
//! of `know::claim::Claim`.
use golden::check;
use kernel::{Hash64, PersonId, PlaceId};
use know::claim::Claim;
use lingua::mcl::{Certainty, Message, Node, Source, Tense};
use world::{Ref, Role as FRole, Thing as FThing, Verb, When, Where};

fn kind_a(p: PersonId) -> u8 {
    (p.0 % 5) as u8
}

/// A kind beyond the sixteen trades rides as a count.
fn kind_b(p: PersonId) -> u8 {
    ((p.0 * 7 + 13) % 40) as u8
}

/// A claim of a verb with the roles it takes filled in.
fn base(v: Verb) -> Claim {
    let mut c = Claim::event(v);
    if v.takes(FRole::Agent) {
        c = c.agent(Ref::Beast(0));
    }
    if v.takes(FRole::Patient) {
        c = c.patient(Ref::Person(PersonId(12)));
    }
    if v.takes(FRole::Thing) {
        c = c.thing(FThing::Coins(5));
    }
    if v.takes(FRole::Place) {
        c = c.at(Where::At(PlaceId(4)));
    }
    if v.takes(FRole::Time) {
        c = c.on(When::Day(61));
    }
    c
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

/// For each verb: every rung of every role, one role at a time over a full claim and over an
/// empty one, in every mode, and the claims that blurring those reaches.
fn claims(v: Verb) -> Vec<Claim> {
    let mut out = Vec::new();
    for start in [base(v), Claim::event(v)] {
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
    for c in &out {
        more.push(c.fact());
        more.push(c.not());
        more.push(c.maybe());
        more.push(c.wanted_by(Ref::Person(PersonId(3))));
        more.push(c.asks(FRole::Agent));
        more.push(c.asks_if());
        for role in [FRole::Agent, FRole::Patient, FRole::Thing, FRole::Place, FRole::Time] {
            more.push(c.asks(role));
        }
    }
    out.extend(more);
    out.retain(|c| c.valid());
    out.sort();
    out.dedup();
    out
}

fn days(c: &Claim) -> u32 {
    match c.view().time {
        When::Day(d) | When::About(d) => d,
        _ => 61,
    }
}

pub fn all_claims() -> Vec<Claim> {
    let mut v: Vec<Claim> = Verb::ALL.into_iter().flat_map(claims).collect();
    v.sort();
    v.dedup();
    v
}

/// Claims paired for the two-claim operations: every claim with itself, with its neighbours in
/// the sorted set and with every blurring of it; plus the rival cases.
fn pairs(set: &[Claim]) -> Vec<(Claim, Claim)> {
    let mut out = Vec::new();
    for (i, f) in set.iter().enumerate() {
        for g in set.iter().take((i + 7).min(set.len())).skip(i.saturating_sub(6)) {
            out.push((f.clone(), g.clone()));
            out.push((g.clone(), f.clone()));
        }
        for role in FRole::ALL {
            for today in [0, days(f), days(f) + 40] {
                let g = f.blur(role, &kind_a, today);
                out.push((f.clone(), g.clone()));
                out.push((g, f.clone()));
            }
        }
    }
    // Strided partners across the whole set, so that far claims meet too.
    for (i, f) in set.iter().enumerate() {
        let g = set[(i * 7919 + 13) % set.len()].clone();
        out.push((f.clone(), g));
    }
    let attack = |a: Ref, p: Ref, w: Where, t: When| Claim::event(Verb::Attack).agent(a).patient(p).at(w).on(t);
    let someone = Ref::Person(PersonId(1));
    let (x, y) = (Ref::Person(PersonId(2)), Ref::Person(PersonId(3)));
    let on = When::Day(10);
    let a = attack(x, someone, Where::At(PlaceId(4)), on);
    let b = attack(y, someone, Where::At(PlaceId(4)), on);
    out.push((a.clone(), b));
    out.push((a.clone(), a.not()));
    out.push((a.not(), attack(x, someone, Where::InTown, on)));
    out.push((attack(x, someone, Where::InTown, on).not(), a.clone()));
    out.push((attack(x, someone, Where::At(PlaceId(5)), on).not(), a.clone()));
    let kill = |k: Ref, p: Ref| Claim::event(Verb::Kill).agent(k).patient(p).on(on);
    out.push((kill(x, someone), kill(y, someone)));
    out.push((kill(x, someone), kill(x, someone).not()));
    let live = |at: u32, t: When| Claim::event(Verb::Dwell).agent(someone).at(Where::At(PlaceId(at))).on(t);
    out.push((live(1, on), live(2, on)));
    out.push((live(1, on), live(2, When::Day(11))));
    out
}

/// One line of the golden: the name, how many items were folded, and their digest.
fn fold(name: &str, items: impl IntoIterator<Item = String>) -> String {
    let mut h = Hash64::new();
    let mut n = 0usize;
    for s in items {
        h.bytes(s.as_bytes());
        h.bytes(&[b'\n']);
        n += 1;
    }
    format!("{name} {n} {:016x}", h.finish())
}

/// What the claims of the set do, digested, in the golden's order.
fn claim_text() -> String {
    let set = all_claims();
    let pairs = pairs(&set);
    let mut lines = Vec::new();
    lines.push(fold("set", set.iter().map(|c| c.spell_view())));
    lines.push(fold("message", set.iter().map(|c| format!("{} {}", c.message().spell(), c.exact()))));
    lines.push(fold("hash", set.iter().map(|c| {
        let mut h = Hash64::new();
        c.hash_view_into(&mut h);
        format!("{:016x}", h.finish())
    })));
    lines.push(fold("specificity", set.iter().map(|c| c.specificity().to_string())));
    lines.push(fold("token", set.iter().map(|c| c.encode_v1())));
    lines.push(fold("pairs", pairs.iter().map(|(a, b)| {
        let m = a.merge(b).map_or("-".to_string(), |m| m.spell_view());
        format!("{} {} {m}", a.covers(b), a.contradicts(b))
    })));
    let mut blur = Vec::new();
    for c in &set {
        for kind_of in [&kind_a as &dyn Fn(PersonId) -> u8, &kind_b] {
            for role in FRole::ALL {
                for today in [0, days(c), days(c) + 30, 1_000_000] {
                    blur.push(c.blur(role, kind_of, today).spell_view());
                }
            }
        }
    }
    lines.push(fold("blur", blur));
    let covered = pairs.iter().filter(|(a, b)| a.covers(b)).count();
    let clashed = pairs.iter().filter(|(a, b)| a.contradicts(b)).count();
    let merged = pairs.iter().filter(|(a, b)| a.merge(b).is_some()).count();
    let inexact = set.iter().filter(|c| !c.exact()).count();
    lines.push(format!("counts frames {} pairs {} covers {covered} contradicts {clashed} merged {merged} inexact {inexact}", set.len(), pairs.len()));
    lines.join("\n")
}

#[test]
fn the_claims_are_the_golden_of_the_frame_oracle() {
    check("know-claim-diff", &claim_text());
}

#[test]
fn claims_keep_their_message_and_know_when_it_is_exact() {
    let set = all_claims();
    let mut inexact = 0;
    for c in &set {
        inexact += usize::from(!c.exact());
        if c.exact() {
            assert_eq!(Claim::try_from_message(c.message()).as_ref(), Ok(c));
        }
    }
    assert!(inexact > 0, "the set holds a question about a filled role");
    println!("{} claims, {inexact} not exact", set.len());
}

#[test]
fn covers_merge_and_contradicts_have_their_counts() {
    let set = all_claims();
    let (mut n, mut merged, mut covered, mut clashed) = (0usize, 0usize, 0usize, 0usize);
    for (a, b) in pairs(&set) {
        n += 1;
        if let Some(c) = a.merge(&b) {
            merged += 1;
            assert!(c.message().validate().is_ok());
        }
        covered += usize::from(a.covers(&b));
        clashed += usize::from(a.contradicts(&b));
    }
    println!("{n} pairs: {covered} cover, {merged} merge, {clashed} contradict");
    assert!(merged > 100 && covered > 100 && clashed > 5);
}

#[test]
fn blur_keeps_or_lowers_the_specificity() {
    for c in &all_claims() {
        for kind_of in [&kind_a as &dyn Fn(PersonId) -> u8, &kind_b] {
            for role in FRole::ALL {
                for today in [0, days(c), days(c) + 30, 1_000_000] {
                    let g = c.blur(role, kind_of, today);
                    assert!(g.specificity() <= c.specificity(), "{role:?} {today}");
                }
            }
        }
    }
}

#[test]
fn the_order_the_hash_and_the_token_come_from_the_message() {
    // Since 4L1a: the order is a key of the view (the claim's frame), the hash is the message's
    // canonical bytes, the token is the message's text in hex, and a legacy token is still read.
    let set = all_claims();
    // The exact claims (the message gives the view back) sort strictly by their view.
    let exact: Vec<&Claim> = set.iter().filter(|c| c.exact()).collect();
    for w in exact.windows(2) {
        assert!(w[0] < w[1], "{} {}", w[0].spell_view(), w[1].spell_view());
    }
    for c in &set {
        let mut canon = Hash64::new();
        c.hash_into(&mut canon);
        let mut view = Hash64::new();
        c.hash_view_into(&mut view);
        assert_ne!(canon.finish(), view.finish(), "the hash is the message's now: {}", c.spell_view());
        let token = c.encode();
        assert_ne!(token, c.encode_v1(), "version 2 is not the legacy token");
        let back = Claim::decode(&token).unwrap_or_else(|| panic!("a version 2 token decodes: {}", c.spell_view()));
        assert_eq!(back, *c);
        assert_eq!(back.view(), c.view(), "a token keeps the view: a version 2 token of an inexact claim carries it after a ~");
        assert_eq!(back.encode(), token);
        assert_eq!(token.contains('~'), !c.exact());
        // The legacy token of the view reads as the same message.
        let old = Claim::decode(&c.encode_v1()).expect("a version 1 token decodes");
        assert_eq!(old.message(), c.message(), "{}", c.spell_view());
        assert_eq!(old.view(), c.view(), "the legacy token keeps the whole claim");
        assert_eq!(old.encode(), token);
    }
    assert!(Claim::decode("zz").is_none());
    assert!(Claim::decode("").is_none());
}

#[test]
fn std_hash_follows_the_message() {
    use std::hash::{Hash, Hasher};
    let f = base(Verb::Attack);
    let (a, b) = (f.clone(), base(Verb::Attack));
    let h = |c: &Claim| {
        let mut s = std::collections::hash_map::DefaultHasher::new();
        c.hash(&mut s);
        s.finish()
    };
    assert_eq!(h(&a), h(&b));
}

#[test]
fn try_from_message_takes_a_claims_message_and_refuses_the_rest_with_a_reason() {
    for c in all_claims() {
        if !c.exact() {
            continue;
        }
        let d = Claim::try_from_message(c.message()).expect("a claim's message");
        assert_eq!(d.view(), c.view());
        assert!(d.exact());
    }
    let m = base(Verb::Attack).message().clone();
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
