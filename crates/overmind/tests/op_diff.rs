#![cfg(feature = "old-tests")]
//! Differential test of the claim constructors of `Op` against the struct expressions
//! (docs/lingua.md 13.2, step 3S2b).
use kernel::{PersonId, PlaceId};
use know::claim::Claim;
use overmind::{spell_claim, spell_frame, Bond, Op, Strand};
use talk::{Act, Tone};
use world::items::Item;
use world::{Frame, Mode, Names, Ref, Role, Thing, Verb, When, Where};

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

/// At least 200 valid frames: every verb with a spread of roles and modes.
fn frames() -> Vec<Frame> {
    let refs = [Ref::Unknown, Ref::Someone, Ref::SomeBeast, Ref::Kind(2), Ref::Person(PersonId(1)), Ref::Person(PersonId(3)), Ref::Beast(1), Ref::Town];
    let places = [Where::Unknown, Where::Outside, Where::InTown, Where::Wild(5), Where::Near(PlaceId(1)), Where::At(PlaceId(2))];
    let times = [When::Unknown, When::LongAgo, When::Lately, When::About(30), When::Day(61)];
    let things = [Thing::None, Thing::Item(1), Thing::Coins(5), Thing::Fields, Thing::Help, Thing::Feeling(2)];
    let modes = [Mode::Fact, Mode::Not, Mode::Maybe, Mode::Wants(Ref::Person(PersonId(2))), Mode::Asks(Role::Agent), Mode::AsksIf];
    let mut out = Vec::new();
    for (i, v) in Verb::ALL.into_iter().enumerate() {
        for k in 0..80usize {
            let f = Frame::new(v)
                .agent(refs[(i + k) % refs.len()])
                .patient(refs[(i * 3 + k * 5 + 1) % refs.len()])
                .thing(things[(i + k * 2) % things.len()])
                .at(places[(i * 5 + k) % places.len()])
                .on(times[(i + k * 3 + k / 5) % times.len()])
                .mode(modes[k % modes.len()]);
            if f.valid() {
                out.push(f);
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[test]
fn constructors_equal_the_struct_expressions() {
    let set = frames();
    assert!(set.len() >= 200, "only {} frames", set.len());
    let (a, b) = (PersonId(1), PersonId(2));
    for f in &set {
        let c = Claim::from_frame(f);
        assert_eq!(Op::say(Act::Tell, Tone::Warm, Some(&c)), Op::Say { act: Act::Tell, tone: Tone::Warm, topic: Some(c.clone()) });
        assert_eq!(Op::say(Act::Greet, Tone::Plain, None), Op::Say { act: Act::Greet, tone: Tone::Plain, topic: None });
        assert_eq!(Op::tell(a, b, &c), Op::Tell { from: a, to: b, claim: c.clone() });
        assert_eq!(Op::believe(a, &c, -15), Op::Believe { who: a, claim: c.clone(), by: -15 });
        assert_eq!(Op::rumour(&c, 6), Op::Rumour { claim: c.clone(), by: 6 });
        assert_eq!(Op::remember(b, &c), Op::Remember { who: b, claim: c.clone() });
    }
}

#[test]
fn claim_is_some_for_exactly_the_five_variants() {
    let f = frames()[0];
    let c = Claim::from_frame(&f);
    let with = [
        Op::say(Act::Tell, Tone::Warm, Some(&c)),
        Op::tell(PersonId(0), PersonId(1), &c),
        Op::believe(PersonId(0), &c, 3),
        Op::rumour(&c, 1),
        Op::remember(PersonId(0), &c),
    ];
    for op in with {
        assert_eq!(op.claim().map(|x| *x.view()), Some(f), "{op:?}");
    }
    let without = [
        Op::Say { act: Act::Greet, tone: Tone::Plain, topic: None },
        Op::Relate { from: PersonId(0), to: PersonId(1), bond: Bond::Trust, by: 1 },
        Op::Tense { who: PersonId(0), strand: Strand::Anxiety, by: 1 },
        Op::End,
        Op::Give { from: PersonId(0), to: PersonId(1), item: Item::Bread, n: 1 },
        Op::Pay { from: PersonId(0), to: PersonId(1), n: 1 },
        Op::Use { who: PersonId(0), item: Item::Bread },
        Op::Practise { who: PersonId(0), skill: world::Skill::Charm },
        Op::Wound { who: PersonId(0), by: 1 },
        Op::Take { who: PersonId(0), item: Item::Meat, n: 1 },
        Op::Store { from: PersonId(0), item: Item::Meat, n: 1 },
    ];
    for op in without {
        assert!(op.claim().is_none(), "{op:?}");
    }
    for f in frames() {
        let c = Claim::from_frame(&f);
        assert_eq!(Op::tell(PersonId(0), PersonId(1), &c).claim().map(|x| *x.view()), Some(f));
    }
}

#[test]
fn spell_claim_equals_spell_frame() {
    for f in frames() {
        let c = Claim::from_frame(&f);
        assert_eq!(spell_claim(&c, &N), spell_frame(c.view(), &N));
        assert_eq!(spell_claim(&c, &N), spell_frame(&f, &N));
        let line = Op::rumour(&c, 4).spell(&N);
        assert_eq!(line, format!("RUMOUR {} +4", spell_frame(&f, &N)));
    }
}

#[test]
fn op_is_clone_not_copy_and_its_size_is_pinned() {
    fn clone<T: Clone>() {}
    clone::<Op>();
    let size = std::mem::size_of::<Op>();
    assert_eq!(size, 288, "the size of Op moved");
}

#[test]
fn debug_of_an_op_shows_the_frame_as_before() {
    for f in frames().iter().take(60) {
        let c = Claim::from_frame(f);
        assert_eq!(format!("{:?}", Op::tell(PersonId(1), PersonId(2), &c)), format!("Tell {{ from: PersonId(1), to: PersonId(2), claim: {f:?} }}"));
        assert_eq!(format!("{:?}", Op::say(Act::Tell, Tone::Warm, Some(&c))), format!("Say {{ act: Tell, tone: Warm, topic: Some({f:?}) }}"));
        assert_eq!(format!("{:?}", Op::rumour(&c, 6)), format!("Rumour {{ claim: {f:?}, by: 6 }}"));
    }
}
