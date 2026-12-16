//! The spelling of a claim is read from its message (docs/lingua.md 13.9, step 4L1d): over every
//! claim of the set of `know`'s `claim_diff` (the generator is copied here), `spell_claim` of the
//! claim is the golden `golden/overmind-spell-set.txt`, written from the frame spelling before the
//! claims; the claims the message holds exactly are spelled from the message alone; the claims it
//! does not hold exactly (a question about a role it also fills) are counted, and spelled as the
//! message reads, without the role's value.
use kernel::{PersonId, PlaceId};
use know::claim::Claim;
use overmind::{spell_claim, spell_message};
use world::{Stance, Namer, Who, Facet as FRole, Stuff as FThing, Moment, Site};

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

fn base(v: &'static str) -> Claim {
    let mut c = Claim::event(v);
    if world::takes(v, FRole::Agent) {
        c = c.agent(Who::Beast(0));
    }
    if world::takes(v, FRole::Patient) {
        c = c.patient(Who::Person(PersonId(12)));
    }
    if world::takes(v, FRole::Thing) {
        c = c.thing(FThing::Coins(5));
    }
    if world::takes(v, FRole::Place) {
        c = c.at(Site::At(PlaceId(4)));
    }
    if world::takes(v, FRole::Time) {
        c = c.on(Moment::Day(61));
    }
    c
}

const REFS: [Who; 12] = [
    Who::Unknown,
    Who::Unspecified,
    Who::Someone,
    Who::SomeBeast,
    Who::Kind(0),
    Who::Kind(15),
    Who::Kind(200),
    Who::Person(PersonId(0)),
    Who::Person(PersonId(u32::MAX / 8)),
    Who::Beast(0),
    Who::Beast(3),
    Who::Town,
];
const PLACES: [Site; 7] =
    [Site::Unknown, Site::Wild(7), Site::Outside, Site::InTown, Site::Near(PlaceId(5)), Site::At(PlaceId(4)), Site::At(PlaceId(0))];
const TIMES: [Moment; 7] = [Moment::Unknown, Moment::LongAgo, Moment::Lately, Moment::About(40), Moment::About(61), Moment::Day(61), Moment::Day(0)];
const THINGS: [FThing; 7] =
    [FThing::None, FThing::Item(1), FThing::Item(30), FThing::Coins(5), FThing::Fields, FThing::Help, FThing::Feeling(3)];

fn modes() -> [Stance; 6] {
    [Stance::Fact, Stance::Not, Stance::Maybe, Stance::Wants(Who::Person(PersonId(3))), Stance::Asks(FRole::Agent), Stance::AsksIf]
}

/// For each verb: every rung of every role, one role at a time over a full claim and over an
/// empty one, in every mode, and the claims that blurring those reaches.
fn claims(v: &'static str) -> Vec<Claim> {
    let mut out = Vec::new();
    for start in [base(v), Claim::event(v)] {
        for r in REFS {
            if world::takes(v, FRole::Agent) {
                out.push(start.agent(r));
            }
            if world::takes(v, FRole::Patient) {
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
    let mut v: Vec<Claim> = world::Gist::VERBS.into_iter().flat_map(claims).collect();
    v.sort_by(|a, b| a.gist().cmp(b.gist()));
    v.dedup_by(|a, b| a.gist() == b.gist());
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
        if true {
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
