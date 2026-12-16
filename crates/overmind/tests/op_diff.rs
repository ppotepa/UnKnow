//! Differential test of the claim constructors of `Op` against the struct expressions
//! (docs/lingua.md 13.2, step 3S2b).
use kernel::{PersonId, PlaceId};
use know::claim::Claim;
use overmind::{spell_claim, Bond, Op, Strand};
use talk::{Act, Tone};
use world::items::Item;
use world::{Stance, Namer, Who, Facet, Stuff, Moment, Site};

struct N;

impl Namer for N {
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

/// At least 200 valid claims: every verb with a spread of roles and modes. Sorted by the view
/// (the order of the frames the golden texts were written from), without repeats.
fn claims() -> Vec<Claim> {
    let refs = [Who::Unknown, Who::Someone, Who::SomeBeast, Who::Kind(2), Who::Person(PersonId(1)), Who::Person(PersonId(3)), Who::Beast(1), Who::Town];
    let places = [Site::Unknown, Site::Outside, Site::InTown, Site::Wild(5), Site::Near(PlaceId(1)), Site::At(PlaceId(2))];
    let times = [Moment::Unknown, Moment::LongAgo, Moment::Lately, Moment::About(30), Moment::Day(61)];
    let things = [Stuff::None, Stuff::Item(1), Stuff::Coins(5), Stuff::Fields, Stuff::Help, Stuff::Feeling(2)];
    let modes = [Stance::Fact, Stance::Not, Stance::Maybe, Stance::Wants(Who::Person(PersonId(2))), Stance::Asks(Facet::Agent), Stance::AsksIf];
    let mut out = Vec::new();
    for (i, v) in world::Gist::VERBS.into_iter().enumerate() {
        for k in 0..80usize {
            let c = Claim::event(v)
                .agent(refs[(i + k) % refs.len()])
                .patient(refs[(i * 3 + k * 5 + 1) % refs.len()])
                .thing(things[(i + k * 2) % things.len()])
                .at(places[(i * 5 + k) % places.len()])
                .on(times[(i + k * 3 + k / 5) % times.len()])
                .mode(modes[k % modes.len()]);
            if c.valid() {
                out.push(c);
            }
        }
    }
    out.sort_by(|a, b| a.gist().cmp(b.gist()));
    out.dedup_by(|a, b| a.gist() == b.gist());
    out
}

#[test]
fn constructors_equal_the_struct_expressions() {
    let set = claims();
    assert!(set.len() >= 200, "only {} claims", set.len());
    let (a, b) = (PersonId(1), PersonId(2));
    for c in &set {
        assert_eq!(Op::say(Act::Tell, Tone::Warm, Some(c)), Op::Say { act: Act::Tell, tone: Tone::Warm, topic: Some(c.clone()) });
        assert_eq!(Op::say(Act::Greet, Tone::Plain, None), Op::Say { act: Act::Greet, tone: Tone::Plain, topic: None });
        assert_eq!(Op::tell(a, b, c), Op::Tell { from: a, to: b, claim: c.clone() });
        assert_eq!(Op::believe(a, c, -15), Op::Believe { who: a, claim: c.clone(), by: -15 });
        assert_eq!(Op::rumour(c, 6), Op::Rumour { claim: c.clone(), by: 6 });
        assert_eq!(Op::remember(b, c), Op::Remember { who: b, claim: c.clone() });
    }
}

#[test]
fn claim_is_some_for_exactly_the_five_variants() {
    let c = claims()[0].clone();
    let with = [
        Op::say(Act::Tell, Tone::Warm, Some(&c)),
        Op::tell(PersonId(0), PersonId(1), &c),
        Op::believe(PersonId(0), &c, 3),
        Op::rumour(&c, 1),
        Op::remember(PersonId(0), &c),
    ];
    for op in with {
        assert_eq!(op.claim(), Some(c.clone()), "{op:?}");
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
        Op::Store { from: PersonId(0), item: Item::Meat, n: 1, at: PlaceId(0) },
    ];
    for op in without {
        assert!(op.claim().is_none(), "{op:?}");
    }
    for c in claims() {
        assert_eq!(Op::tell(PersonId(0), PersonId(1), &c).claim(), Some(c));
    }
}

/// The spelling of every claim of the set, and of the rumour of each: `golden/overmind-op-spell.txt`
/// was written from the frame spelling before the claims.
#[test]
fn spell_claim_is_the_golden_spelling() {
    let mut text = String::new();
    for c in claims() {
        let line = Op::rumour(&c, 4).spell(&N);
        assert_eq!(line, format!("RUMOUR {} +4", spell_claim(&c, &N)));
        text.push_str(&format!("{}\n", spell_claim(&c, &N)));
    }
    golden::check("overmind-op-spell", &text);
}

#[test]
fn op_is_clone_not_copy_and_its_size_is_pinned() {
    fn clone<T: Clone>() {}
    clone::<Op>();
    let size = std::mem::size_of::<Op>();
    assert_eq!(size, 304, "the size of Op moved");
}

/// The Debug text of three ops of the first 60 claims: `golden/overmind-op-debug.txt`.
#[test]
fn debug_of_an_op_shows_the_claim_as_before() {
    let mut text = String::new();
    for c in claims().iter().take(60) {
        text.push_str(&format!("{:?}\n{:?}\n{:?}\n", Op::tell(PersonId(1), PersonId(2), c), Op::say(Act::Tell, Tone::Warm, Some(c)), Op::rumour(c, 6)));
    }
    golden::check("overmind-op-debug", &text);
}
