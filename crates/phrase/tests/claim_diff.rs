//! Differential test of `phrase` on claims (docs/lingua.md 13.3, step 3S3e): the twins say what the
//! frame functions say over the 7,121 frames of the differential set of 3S1c, and the oracle for 4L1
//! (`to_frame` of the message against the view, and `plain` of it) is counted.
use kernel::{PersonId, PlaceId, Unit};
use know::claim::Claim;
use lingua::mcl::frame_conv::to_frame;
use phrase::{notice, plain, say, Notice, Speaker, Utterance};
use talk::{Act, Tone};
use world::{beast, Evidence, Feeling, Frame, Mode, Names, Ref, Role as FRole, Tension, Thing as FThing, Verb, When, Where};

struct N;
impl Names for N {
    fn person(&self, id: PersonId) -> String {
        ["Tom", "Anna", "Edda", "Boris", "Mira", "Joss", "Olga", "Finn"][id.index() % 8].into()
    }
    fn place(&self, id: PlaceId) -> String {
        ["the well", "the tavern", "the mill", "the square", "the store"][id.index() % 5].into()
    }
    fn kind(&self, k: u8) -> String {
        world::kind_word(k).into()
    }
    fn beast(&self, b: u8) -> String {
        beast::word(b).into()
    }
    fn item(&self, i: u8) -> String {
        ["knife", "bread"][i as usize % 2].into()
    }
    fn feeling(&self, f: u8) -> String {
        Feeling::from_code(f).word().into()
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


fn all_frames() -> Vec<Frame> {
    let mut v: Vec<Frame> = Verb::ALL.into_iter().flat_map(frames).collect();
    v.sort();
    v.dedup();
    v
}
fn speaker(wits: u8, tense: bool) -> Speaker {
    let mut s = Speaker { id: PersonId(0), wits, warmth: 5, tension: Tension::default() };
    if tense {
        s.tension.anxiety = Unit::ONE;
    }
    s
}

fn literal(act: Act, tone: Tone, f: Option<Frame>, i: usize) -> Utterance {
    Utterance {
        act,
        tone,
        claim: f.as_ref().map(Claim::from_frame),
        evidence: [None, Some(Evidence::Hearsay), Some(Evidence::Told), Some(Evidence::Witnessed), Some(Evidence::Own)][i % 5],
        source: i.is_multiple_of(2).then_some(PersonId(i as u32 % 4 + 1)),
        confidence: Unit([10u16, 40, 90][i % 3] * 655),
        about: Some(PersonId(3)),
    }
}

#[test]
fn plain_of_a_claim_made_from_its_message_is_the_same() {
    let set = all_frames();
    assert!(set.len() > 7000);
    for f in &set {
        let c = Claim::from_frame(f);
        if let (true, Ok(made)) = (c.exact(), Claim::try_from_message(c.message())) {
            for today in [0u32, 8, 100] {
                assert_eq!(plain(&c, today, &N), plain(&made, today, &N), "{f:?}");
            }
        }
    }
}

#[test]
fn with_claim_then_say_is_say_of_the_literal() {
    let set = all_frames();
    let mut i = 0usize;
    for (k, f) in set.iter().enumerate().step_by(7) {
        let c = Claim::from_frame(f);
        for tone in [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly] {
            for act in Act::ALL {
                let wits = [0u8, 5, 8][i % 3];
                let sp = speaker(wits, i % 2 == 1);
                let seed = (k % 3 + 1) as u64;
                let a = literal(act, tone, Some(*f), i);
                let b = literal(act, tone, None, i).with_claim(&c);
                assert_eq!(b.claim, Some(c.clone()));
                assert_eq!(b.claim_of(), Some(&c));
                assert_eq!(say(&a, &sp, PersonId(1), 10, &N, seed), say(&b, &sp, PersonId(1), 10, &N, seed), "{f:?} {act:?} {tone:?}");
                i += 1;
            }
        }
    }
    assert!(literal(Act::Tell, Tone::Plain, None, 0).claim_of().is_none());
}

#[test]
fn notices_on_claims() {
    let set = all_frames();
    for f in set.iter().step_by(5) {
        let c = Claim::from_frame(f);
        assert_eq!(Notice::fact(&c), Notice::Fact(Box::new(c.clone())));
        assert_eq!(Notice::talk(&c), Notice::Talk(Box::new(c.clone())));
        assert_eq!(Notice::fact(&c).claim(), Some(&c));
        assert_eq!(Notice::talk(&c).claim(), Some(&c));
        for seed in 0..3 {
            assert_eq!(notice(&Notice::fact(&c), 10, &N, seed), notice(&Notice::Fact(Box::new(c.clone())), 10, &N, seed));
        }
    }
    assert!(Notice::Quiet { day: 3 }.claim().is_none());
    assert!(Notice::Folk { count: 3 }.claim().is_none());
}

/// The oracle for 4L1: the message gives the view back for every exact claim, and `plain` of what
/// it gives is the same text. The inexact claims (a question about a filled role) are counted.
#[test]
fn the_message_reads_back_as_the_face() {
    let set = all_frames();
    let (mut inexact, mut differ, mut unread) = (0usize, 0usize, 0usize);
    for f in &set {
        let c = Claim::from_frame(f);
        if c.exact() {
            let back = to_frame(c.message()).expect("an exact claim converts");
            assert_eq!(&back, c.view(), "{f:?}");
            assert_eq!(plain(&Claim::from_frame(&back), 10, &N), plain(&c, 10, &N), "{f:?}");
        } else {
            inexact += 1;
            // 13.3 says the text is the same here; it is not for every asked role (a filled role
            // may set the tense or a pronoun), so the differing ones are counted and bound.
            match to_frame(c.message()) {
                Ok(back) if plain(&Claim::from_frame(&back), 10, &N) != plain(&c, 10, &N) => {
                    assert!(matches!(f.mode, Mode::Asks(_)), "{f:?}");
                    differ += 1;
                }
                Ok(_) => {}
                Err(_) => unread += 1,
            }
        }
    }
    println!("inexact {inexact}, text differs {differ}, unreadable {unread}");
    assert_eq!((set.len(), inexact), (7121, 2869));
    assert_eq!((differ, unread), (198, 0), "drift in the inexact claims");
}
