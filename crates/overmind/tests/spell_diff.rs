//! The spelling of a claim is read from its message (docs/lingua.md 13.9, step 4L1d): over every
//! claim of the set of `know`'s `claim_diff` (the generator is copied here), `spell_claim` of the
//! claim is the golden `golden/overmind-spell-set.txt`, written from the frame spelling before the
//! claims; the claims the message holds exactly are spelled from the message alone; the claims it
//! does not hold exactly (a question about a role it also fills) are counted, and spelled as the
//! message reads, without the role's value.
use kernel::{PersonId, PlaceId};
use know::claim::Claim;
use overmind::{spell_claim, spell_message};
use world::{Mode, Names, Ref, Role as FRole, Thing as FThing, Verb, When, Where};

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

fn modes() -> [Mode; 6] {
    [Mode::Fact, Mode::Not, Mode::Maybe, Mode::Wants(Ref::Person(PersonId(3))), Mode::Asks(FRole::Agent), Mode::AsksIf]
}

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
        for m in modes() {
            more.push(c.mode(m));
        }
        for role in [FRole::Agent, FRole::Patient, FRole::Thing, FRole::Place, FRole::Time] {
            more.push(c.asks(role));
        }
    }
    out.extend(more);
    out.retain(|c| c.valid());
    out
}

pub fn all_claims() -> Vec<Claim> {
    let mut v: Vec<Claim> = Verb::ALL.into_iter().flat_map(claims).collect();
    v.sort_by(|a, b| a.view().cmp(b.view()));
    v.dedup_by(|a, b| a.view() == b.view());
    v
}

#[test]
fn spell_claim_is_the_golden_spelling_over_the_set() {
    let set = all_claims();
    let (mut exact, mut inexact) = (0usize, 0usize);
    let mut spelled = String::new();
    for c in &set {
        spelled.push_str(&spell_claim(c, &N));
        spelled.push('\n');
        if c.exact() {
            exact += 1;
            // Read from the message alone.
            assert_eq!(spell_message(c.message(), &N), spell_claim(c, &N), "{}", c.spell_view());
        } else {
            inexact += 1;
        }
    }
    println!("spell equality: {} claims, {exact} spelled from the message, {inexact} questions that fill the role they ask (from the view)", set.len());
    assert!(exact > 4000 && exact + inexact == set.len(), "{exact} {inexact}");
    let mut h = kernel::Hash64::new();
    h.bytes(spelled.as_bytes());
    golden::check("overmind-spell-set", &format!("set {} exact {exact} inexact {inexact} spelled {:016x}\n", set.len(), h.finish()));
}
