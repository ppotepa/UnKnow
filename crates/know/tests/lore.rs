//! Packet 5S8: the memory model. A rumour without a source arises when a heavy or often
//! recalled belief outlives its teller; the episodes keep 256 with recall counts.
use know::claim::build::deed;
use know::claim::Claim;
use know::episode::{Cue, Episode};
use know::lore::{claim_weight, Book, BOOK_CAP};
use know::{Held, Minds};
use kernel::{GameTime, PersonId, PlaceId, Unit};
use world::{Evidence, Stuff, Who};

const P: fn(u32) -> PersonId = PersonId;

fn day(d: u64) -> GameTime {
    GameTime(d * GameTime::DAY)
}

fn grave() -> Claim {
    deed("Attack", P(3), Who::Person(P(4)), Stuff::None, PlaceId(2), 0)
}

fn light() -> Claim {
    deed("Insult", P(3), Who::Person(P(4)), Stuff::None, PlaceId(2), 0)
}

fn heard(c: Claim) -> Held {
    Held { claim: c, confidence: Unit::from_percent(60), evidence: Evidence::Hearsay, teller: Some(P(1)), via: Some(P(2)), hops: 2, acquired: day(0), worn: 0 }
}

fn town(lore: bool) -> Minds {
    let mut m = Minds::new(6);
    if lore { m.enable_lore(); }
    m
}

#[test]
fn a_grave_deed_outlives_its_source_as_a_rumour() {
    assert!(claim_weight(&grave()) > claim_weight(&light()));
    let mut m = town(true);
    m.learn_held(P(0), heard(grave()));
    m.fade(day(13));
    let h = m.held_of(P(0));
    assert_eq!(h.len(), 1, "kept past the twelfth day");
    assert_eq!((h[0].teller, h[0].via, h[0].evidence), (None, None, Evidence::Hearsay));
    assert!(h[0].confidence <= Unit::from_percent(45) && h[0].confidence >= Unit::from_percent(35));
    assert_eq!(m.rumours_without_source(P(0)).len(), 1);
    assert_eq!(m.rumours_made(), 1);
}

#[test]
fn off_it_is_forgotten_with_its_source_as_before() {
    let mut m = town(false);
    m.learn_held(P(0), heard(grave()));
    m.fade(day(13));
    assert!(m.held_of(P(0)).is_empty());
    assert_eq!(m.rumours_made(), 0);
}

#[test]
fn off_changes_no_digest() {
    let (mut a, mut b) = (town(false), town(true));
    for m in [&mut a, &mut b] {
        m.learn_held(P(0), heard(light()));
        m.fade(day(5));
    }
    assert_eq!(a.hash(), b.hash(), "a light belief touched by nothing leaves the digest alone");
}

#[test]
fn a_light_deed_is_forgotten_unless_it_is_recalled() {
    let mut m = town(true);
    m.learn_held(P(0), heard(light()));
    m.learn_held(P(1), heard(light()));
    for _ in 0..3 {
        m.tell_held(P(0), P(5), &light(), day(2));
    }
    assert_eq!(m.trace_of(P(0), &light()).map(|t| t.recalls), Some(3));
    m.fade(day(13));
    assert_eq!(m.held_of(P(0)).len(), 1, "three recalls keep it");
    assert!(m.held_of(P(1)).is_empty(), "never recalled, forgotten");
    assert_eq!(m.rumours_without_source(P(0)).len(), 1);
}

#[test]
fn the_town_can_give_a_belief_a_feeling() {
    let mut m = town(true);
    m.learn_held(P(0), heard(light()));
    m.feel(P(0), &light(), 80);
    m.fade(day(13));
    assert_eq!(m.held_of(P(0)).len(), 1);
}

#[test]
fn a_kept_rumour_fades_in_the_end() {
    let mut m = town(true);
    m.learn_held(P(0), heard(grave()));
    m.fade(day(13));
    assert_eq!(m.held_of(P(0)).len(), 1);
    m.fade(day(26));
    assert!(m.held_of(P(0)).is_empty(), "kept once, not for ever");
}

#[test]
fn the_same_calls_give_the_same_state() {
    let run = || {
        let mut m = town(true);
        for i in 0..4u32 {
            m.learn_held(P(0), heard(deed("Attack", P(3), Who::Person(P(i)), Stuff::None, PlaceId(1), 0)));
        }
        m.tell_held(P(0), P(1), &grave(), day(1));
        m.fade(day(13));
        m.hash()
    };
    assert_eq!(run(), run());
}

fn ep(id: u64, day: u32, sal: u8, valence: i8) -> Episode {
    Episode { id, who: vec![P(1)], place: PlaceId(1 + (id % 3) as u32), day, minute: 0, frame: deed("Attack", P(1), Who::Person(P(2)), Stuff::None, PlaceId(1), day), salience: sal, valence, causes: Vec::new(), firsthand: true }
}

#[test]
fn the_book_holds_256_and_drops_the_least_worth() {
    let mut b = Book::new();
    for id in 0..300u64 {
        b.record(ep(id, id as u32 / 10, 10 + (id % 50) as u8, 0));
    }
    assert_eq!(b.len(), BOOK_CAP);
    assert!(b.entries().iter().all(|x| x.worth() >= 10));
    // A felt, salient one stays when the book is full; the plain old one goes.
    b.record(ep(1000, 40, 200, -3));
    assert_eq!(b.len(), BOOK_CAP);
    assert!(b.entries().iter().any(|x| x.episode.id == 1000));
}

#[test]
fn recalling_counts_and_a_recalled_episode_does_not_blur() {
    let mut b = Book::new();
    b.record(ep(1, 0, 40, 0));
    b.record(ep(2, 0, 40, 0));
    let cue = Cue { who: None, place: None, frame: Some(ep(1, 0, 0, 0).frame), day: 1 };
    for _ in 0..6 {
        let got = b.recall(&Cue { who: Some(P(1)), place: Some(PlaceId(2)), frame: None, day: 1 }, 1);
        assert_eq!(got[0].id, 1 + 0 * got[0].id, "the one at place 2 answers");
    }
    let _ = cue;
    b.fade(30);
    let sharp = b.entries().iter().find(|x| x.episode.id == 2).unwrap();
    let kept = b.entries().iter().find(|x| x.episode.id == 1).unwrap();
    assert_eq!(kept.recalls, 6);
    assert_eq!(kept.episode.frame, ep(1, 0, 0, 0).frame, "salience 40 plus six recalls of 16 is worth 136: it stays");
    assert!(sharp.episode.frame.specificity() < ep(2, 0, 0, 0).frame.specificity(), "the other blurred");
}
