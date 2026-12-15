#![cfg(feature = "old-tests")]
//! The spelling of a claim is read from its message (docs/lingua.md 13.9, step 4L1d): over every
//! frame of the set of `know`'s `claim_diff` (the generator is copied here), `spell_claim` of the
//! claim equals `spell_frame` of the frame wherever the message holds the frame exactly; the
//! frames it does not hold exactly (a question about a role it also fills) are counted, and
//! spelled as the message reads, without the role's value.
use kernel::{PersonId, PlaceId};
use know::claim::Claim;
use overmind::{spell_claim, spell_frame};
use world::{Frame, Mode, Names, Ref, Role as FRole, Thing as FThing, Verb, When, Where};

struct N;

impl Names for N {
    fn person(&self, p: PersonId) -> String {
        ["you", "edda", "tom", "ada", "bram"].get(p.index()).map_or("Some One".to_string(), |s| s.to_string())
    }
    fn place(&self, p: PlaceId) -> String {
        ["the mill", "the well", "north gate"][(p.0 % 3) as usize].to_string()
    }
    fn kind(&self, k: u8) -> String {
        world::kind_word(k).to_string()
    }
    fn beast(&self, b: u8) -> String {
        world::beast::word(b).to_string()
    }
    fn item(&self, i: u8) -> String {
        format!("item {i}")
    }
    fn feeling(&self, f: u8) -> String {
        format!("feeling{f}")
    }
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

pub fn all_frames() -> Vec<Frame> {
    let mut v: Vec<Frame> = Verb::ALL.into_iter().flat_map(frames).collect();
    v.sort();
    v.dedup();
    v
}


#[test]
fn spell_claim_equals_spell_frame_over_the_set() {
    let set = all_frames();
    let (mut exact, mut inexact) = (0usize, 0usize);
    for f in &set {
        let c = Claim::from_frame(f);
        assert_eq!(spell_claim(&c, &N), spell_frame(f, &N), "{f:?}");
        if c.exact() {
            exact += 1;
            // Read from the message alone.
            assert_eq!(overmind::spell_message(c.message(), &N), spell_frame(f, &N), "{f:?}");
        } else {
            inexact += 1;
        }
    }
    println!("spell equality: {} frames equal, {exact} spelled from the message, {inexact} questions that fill the role they ask (from the view)", set.len());
    assert!(exact > 4000 && exact + inexact == set.len(), "{exact} {inexact}");
}
