//! Two senses of one word, an observer who was never exposed, and the bounds of what a resident keeps (cards F196-F198; O11.06, O11.09).
//! Pure state: no world is built.

use super::*;
use super::names::Coin;
use Concept::*;

fn taught(parent: Concept, from: u32, day: u32, origin: u64) -> Teaching {
    Teaching { parent, from, day, entry: None, sense: None, origin }
}

/// The hash of one resident's repertoire under its own number: what a town digest would see of that person.
fn hash_of(who: u32, r: &Repertoire) -> u64 {
    let mut h = Hash64::new();
    hash_all(&BTreeMap::from([(who, r.clone())]), &mut h);
    h.finish()
}

#[test]
fn a_second_sense_never_overwrites_the_first_and_a_correction_reaches_only_the_resident_it_was_made_to() {
    let key = word_key("crossbow");
    let (mut told, observer) = (Repertoire::new(), Repertoire::new());
    let observer_hash = hash_of(2, &observer);
    assert_eq!(told.teach("crossbow", taught(Bow, 7, 1, 10)), Coin::New);
    assert!(told.ground_name(key, Grounding::Identified));
    assert!(told.speaks_name(key));
    let told_hash = hash_of(1, &told);
    // The same words in other spelling, with another sense: a dispute. The first sense, teacher and grounding are all still there.
    assert_eq!(told.teach("  CrossBow. ", taught(Spear, 8, 2, 11)), Coin::Disputed);
    let c = told.coined_of(key).expect("kept");
    assert_eq!((c.parent, c.from, c.teachers.clone(), c.grounding, c.origin), (Bow, 7, vec![7], Grounding::Identified, 10));
    assert_eq!(c.rival.as_ref().map(|r| (r.parent, r.from, r.origin)), Some((Spear, 8, 11)));
    // While the two stand, it is read as neither and said as neither.
    assert_eq!(told.settled().count(), 0);
    assert!(!told.speaks_name(key));
    assert_ne!(hash_of(1, &told), told_hash, "the dispute is in the state that is hashed");
    // The one who was never taught anything holds nothing and hashes as before.
    assert!(observer.coined().is_empty() && observer.settled().count() == 0 && observer.dropped().is_empty());
    assert_eq!(hash_of(2, &observer), observer_hash);
    // The clarification goes back to the first sense: it is read again, grounded as it was, and the observer is still untouched.
    assert!(told.settle(key, Bow));
    assert_eq!(told.settled().count(), 1);
    assert!(told.speaks_name(key), "the first sense kept its grounding through the dispute");
    assert_eq!(told.coined_of(key).map(|c| (c.parent, c.from)), Some((Bow, 7)));
    assert_eq!(hash_of(2, &observer), observer_hash);
    // The same repertoire under another number is another resident's: the key of the hash is the actor.
    assert_ne!(hash_of(1, &told), hash_of(3, &told));
}

#[test]
fn a_rival_sense_from_another_referent_of_the_same_kind_is_a_dispute_too() {
    let key = word_key("hera's axe");
    let mut r = Repertoire::new();
    let of = |sense| Teaching { sense: Some(sense), ..taught(Axe, 3, 1, 9) };
    assert_eq!(r.teach("Hera's axe", of(5)), Coin::New);
    assert_eq!(r.teach("hera's axe", of(5)), Coin::Again, "the same referent again is a witness");
    assert_eq!(r.teach("hera's axe", of(6)), Coin::Disputed, "another referent under the same name is not merged into the first");
    assert_eq!(r.coined_of(key).and_then(|c| c.sense), Some(5));
    assert_eq!(r.coined_of(key).and_then(|c| c.rival.as_ref().and_then(|x| x.sense)), Some(6));
    assert_eq!(r.meet(5, Axe, false), 0, "a disputed name is grounded by no sight");
    assert!(!r.speaks_name(key));
}

#[test]
fn recognition_grounding_and_production_are_three_steps_and_none_gives_another() {
    let mut r = Repertoire::new();
    let key = word_key("crossbow");
    r.teach("crossbow", taught(Bow, 7, 1, 10));
    // Told: recognised as a kept word, and nothing of the vocabulary moved.
    assert!(r.coined_of(key).is_some());
    assert!(r.receptive().is_empty() && r.productive().is_empty());
    assert!(!r.speaks_name(key));
    // Used in an understood line: counted, still not said.
    assert!(r.note_use(key, 2, 20));
    assert!(!r.speaks_name(key) && r.productive().is_empty());
    // Grounded: said, and still no word of the vocabulary is said or understood because of it.
    assert!(r.ground_name(key, Grounding::Identified));
    assert!(r.speaks_name(key) && r.productive().is_empty() && r.receptive().is_empty());
    // And a word of the vocabulary understood is not a name said.
    assert_eq!(r.understood(Salt, false), Gain::Receptive);
    assert!(r.knows(Salt, false) && !r.says(Salt, false));
}

#[test]
fn the_ways_of_asking_are_bounded_and_the_least_used_then_the_oldest_goes_first() {
    let mut r = Repertoire::new();
    let name = |i: usize| format!("fancy{i} {{x}}");
    for i in 0..MAX_LEARNED {
        assert!(r.learn_pattern(&name(i), "Do you want {x}?", 7, i as u32), "{i}");
    }
    assert!(!r.learn_pattern(&name(3), "Do you mean {x}?", 9, 50), "a pattern known already is not taken again, nor changed");
    assert_eq!(r.learned_rules().iter().find(|(p, _)| *p == name(3)).map(|(_, c)| c.as_str()), Some("Do you want {x}?"));
    // Only the first was met afterwards: it outlasts the older ones that never were.
    assert!(r.used(&name(0), 1));
    assert!(r.learn_pattern("brand new {x}", "Do you want {x}?", 7, 20));
    let rules = r.learned_rules();
    assert_eq!(rules.len(), MAX_LEARNED);
    assert!(rules.iter().any(|(p, _)| *p == name(0)), "the one that was used stays");
    assert!(rules.iter().all(|(p, _)| *p != name(1)), "of those never used, the oldest goes");
    assert!(rules.iter().any(|(p, _)| p == "brand new {x}"));
}
