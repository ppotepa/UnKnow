//! The words a resident was taught or made (B06C, B07A): testimony and grounding, senses in dispute, synonyms, eviction, and the
//! uses that count a learnt way of asking. Pure state: no world is built.

use super::*;
use Concept::*;
use super::names::Coin;

fn taught(parent: Concept, from: u32, day: u32, origin: u64) -> Teaching {
    Teaching { parent, from, day, entry: None, sense: None, origin }
}

fn hash_of(r: &Repertoire) -> u64 {
    let mut h = Hash64::new();
    hash_all(&BTreeMap::from([(1, r.clone())]), &mut h);
    h.finish()
}

#[test]
fn a_definition_repeated_is_testimony_with_its_sources_and_grants_no_authority_and_no_speech() {
    let mut r = Repertoire::new();
    let key = word_key("crossbow");
    assert_eq!(r.teach("Crossbow", taught(Bow, 7, 1, 10)), Coin::New);
    // Said again by the same teacher, by another, and by the first once more: one entry, the sources kept in order, the origin kept.
    assert_eq!(r.teach("crossbow", taught(Bow, 7, 2, 11)), Coin::Again);
    assert_eq!(r.teach("CROSSBOW.", taught(Bow, 8, 3, 12)), Coin::Again);
    assert_eq!(r.teach("crossbow", taught(Bow, 7, 4, 13)), Coin::Again);
    let c = r.coined_of(key).expect("the word is known");
    assert_eq!(r.coined().len(), 1);
    assert_eq!((c.teachers.clone(), c.from, c.origin, c.first, c.day), (vec![7, 8], 7, 10, 1, 4));
    // Nothing was earned by hearing it: it is understood, never said, and no word of the vocabulary changed.
    assert_eq!((c.grounding, c.uses, c.last_used), (Grounding::Mentioned, 0, None));
    assert!(!r.speaks_name(key));
    assert!(r.productive().is_empty() && r.receptive().is_empty());
    assert!(!r.says(Bow, false) && !r.knows(Bow, false));
    // However often it is repeated, and by however many, the list of teachers stays bounded and nothing is granted.
    for from in 20..60 {
        r.teach("crossbow", taught(Bow, from, 5, 100 + u64::from(from)));
    }
    let c = r.coined_of(key).expect("still known");
    assert!(!c.teachers.is_empty() && c.teachers.len() <= 4, "{:?}", c.teachers);
    assert_eq!(c.grounding, Grounding::Mentioned);
    assert!(!r.speaks_name(key) && r.productive().is_empty());
}

#[test]
fn a_name_is_said_only_after_its_own_referent_was_met_or_a_grounded_exchange_used_it() {
    let mut r = Repertoire::new();
    let key = word_key("hera's axe");
    let made = Teaching { sense: Some(5), ..taught(Axe, 3, 1, 9) };
    assert_eq!(r.teach("Hera's axe", made), Coin::New);
    assert!(!r.speaks_name(key), "made or heard, not yet met");
    // Another thing of the kind, the same thing under another kind, nothing: none of them is this name's referent.
    assert_eq!(r.meet(6, Axe, false), 0);
    assert_eq!(r.meet(5, Saw, false), 0);
    assert!(!r.speaks_name(key));
    // The referent itself.
    assert_eq!(r.meet(5, Axe, false), 1);
    assert!(r.speaks_name(key));
    assert_eq!(r.coined_of(key).map(|c| c.grounding), Some(Grounding::Identified));
    // A deal raises it, and nothing lowers it.
    assert_eq!(r.meet(5, Axe, true), 1);
    assert_eq!(r.meet(5, Axe, false), 0);
    assert!(!r.ground_name(key, Grounding::Mentioned));
    assert_eq!(r.coined_of(key).map(|c| c.grounding), Some(Grounding::Confirmed));
}

#[test]
fn a_word_taught_for_a_kind_is_grounded_by_an_exchange_and_not_by_the_sight_of_something_else() {
    let mut r = Repertoire::new();
    let key = word_key("crossbow");
    r.teach("crossbow", taught(Bow, 7, 1, 10));
    for referent in 0..20 {
        assert_eq!(r.meet(referent, Bow, true), 0, "a name of a kind has no referent of its own");
    }
    assert!(!r.speaks_name(key));
    assert!(r.ground_name(key, Grounding::Identified), "a grounded exchange used it");
    assert!(r.speaks_name(key));
    assert!(!r.ground_name(word_key("unheard"), Grounding::Identified), "a word never taught is not grounded");
}

#[test]
fn two_senses_of_one_word_are_disputed_read_as_neither_and_settled_only_by_a_clarification() {
    let mut r = Repertoire::new();
    let key = word_key("crossbow");
    r.teach("crossbow", taught(Bow, 7, 1, 10));
    assert!(r.ground_name(key, Grounding::Identified));
    assert_eq!(r.teach("crossbow", taught(Spear, 8, 2, 11)), Coin::Disputed);
    // The first sense is kept, not replaced, and the word is read as neither sense and cannot be said or used.
    let c = r.coined_of(key).expect("kept");
    assert_eq!((c.parent, c.disputed(), c.rival.as_ref().map(|x| x.parent)), (Bow, true, Some(Spear)));
    assert_eq!(r.settled().count(), 0);
    assert!(!r.speaks_name(key) && !r.note_use(key, 2, 5) && !r.ground_name(key, Grounding::Confirmed));
    // A choice that is neither sense settles nothing.
    assert!(!r.settle(key, Rope));
    assert!(r.coined_of(key).is_some_and(Coined::disputed));
    // The clarification picks the second: it starts from nothing.
    assert!(r.settle(key, Spear));
    let c = r.coined_of(key).expect("kept");
    assert_eq!((c.parent, c.from, c.disputed(), c.grounding, c.uses), (Spear, 8, false, Grounding::Mentioned, 0));
    assert_eq!(r.settled().count(), 1);
    assert!(!r.speaks_name(key));
    // And the first can be the one it keeps.
    let mut s = Repertoire::new();
    s.teach("crossbow", taught(Bow, 7, 1, 10));
    s.teach("crossbow", taught(Spear, 8, 2, 11));
    assert!(s.settle(key, Bow));
    assert_eq!(s.coined_of(key).map(|c| (c.parent, c.disputed())), Some((Bow, false)));
    assert!(!s.settle(key, Bow), "a word that is not in dispute has nothing to settle");
}

#[test]
fn a_dispute_not_settled_within_the_budget_lets_the_word_go_and_the_trace_says_why() {
    let mut r = Repertoire::new();
    r.teach("crossbow", taught(Bow, 7, 1, 10));
    for n in 1..DISPUTE_BUDGET {
        assert_eq!(r.teach("crossbow", taught(Spear, 8, 2, 20 + u64::from(n))), Coin::Disputed, "teaching {n}");
        assert_eq!(r.coined().len(), 1);
    }
    assert_eq!(r.teach("crossbow", taught(Bow, 9, 3, 30)), Coin::Dropped, "the budget is spent, whichever sense is taught last");
    assert!(r.coined().is_empty());
    assert_eq!(r.dropped().len(), 1);
    assert_eq!((r.dropped()[0].text.as_str(), r.dropped()[0].why, r.dropped()[0].day), ("crossbow", DropWhy::Unresolved, 3));
    // Taught afresh it is a new word: nothing of the dispute is kept.
    assert_eq!(r.teach("crossbow", taught(Spear, 8, 4, 40)), Coin::New);
    assert!(r.coined_of(word_key("crossbow")).is_some_and(|c| !c.disputed()));
}

#[test]
fn synonyms_are_two_words_each_with_its_own_history_and_one_word_in_other_spellings_is_one() {
    let mut r = Repertoire::new();
    assert_eq!(r.teach("crossbow", taught(Bow, 7, 1, 10)), Coin::New);
    assert_eq!(r.teach("arbalest", taught(Bow, 8, 2, 11)), Coin::New);
    assert_eq!(r.coined().len(), 2);
    assert!(r.settled().all(|c| c.parent == Bow));
    assert!(r.note_use(word_key("crossbow"), 3, 50));
    assert_eq!(r.coined_of(word_key("crossbow")).map(|c| c.uses), Some(1));
    assert_eq!(r.coined_of(word_key("arbalest")).map(|c| (c.uses, c.from, c.origin)), Some((0, 8, 11)));
    // Neither replaced the other, and neither is a dispute.
    assert!(r.coined().iter().all(|c| !c.disputed()));
    assert!(r.dropped().is_empty());
    // Case, spacing and a closing mark are not another word.
    assert_eq!(r.teach("  Cross-bow ", taught(Bow, 7, 1, 12)), Coin::New, "a hyphen is part of a word");
    assert_eq!(r.teach("CROSSBOW!", taught(Bow, 7, 1, 13)), Coin::Again);
    assert_eq!(r.coined().len(), 3);
}

#[test]
fn a_full_list_lets_the_oldest_word_go_and_traces_each_one_within_a_bound() {
    let mut r = Repertoire::new();
    let name = |i: usize| format!("word{}", char::from(b'a' + (i % 26) as u8));
    for i in 0..MAX_COINED + 2 {
        assert_eq!(r.teach(&name(i), taught(Bow, 7, 1, i as u64 + 1)), Coin::New);
    }
    assert_eq!(r.coined().len(), MAX_COINED);
    assert_eq!(r.dropped().iter().map(|d| (d.text.clone(), d.why)).collect::<Vec<_>>(), vec![(name(0), DropWhy::Full), (name(1), DropWhy::Full)]);
    assert!(r.coined_of(word_key(&name(0))).is_none() && r.coined_of(word_key(&name(2))).is_some());
    for i in 0..40 {
        r.teach(&format!("extra{}", char::from(b'a' + (i % 26) as u8)), taught(Bow, 7, 2, 100 + i as u64));
    }
    assert!(r.dropped().len() <= MAX_DROPPED, "{}", r.dropped().len());
}

#[test]
fn what_is_not_a_name_is_refused_and_nothing_is_kept() {
    let mut r = Repertoire::new();
    for (text, fault) in [("", NameFault::Empty), ("  ... ", NameFault::Empty), ("b@d", NameFault::NotAName), ("two plus 2=4", NameFault::NotAName),
        ("one two three four five", NameFault::TooLong), ("abcdefghijklmnopqrstuvwxyzabcdefghijklmnop", NameFault::TooLong)] {
        assert_eq!(r.teach(text, taught(Bow, 7, 1, 10)), Coin::Refused(fault), "{text:?}");
    }
    assert!(r.coined().is_empty() && r.dropped().is_empty());
    assert_eq!(normal_name("  Hera's   RED axe. "), Ok("hera's red axe".to_string()));
}

#[test]
fn a_use_counts_once_for_each_speech_and_only_for_a_word_that_is_read() {
    let mut r = Repertoire::new();
    let key = word_key("crossbow");
    assert!(!r.note_use(key, 1, 1), "a word never taught has no uses");
    r.teach("crossbow", taught(Bow, 7, 1, 10));
    assert!(r.note_use(key, 3, 50));
    assert!(!r.note_use(key, 3, 50), "the same speech read again is the same use");
    assert!(r.note_use(key, 4, 51));
    assert_eq!(r.coined_of(key).map(|c| (c.uses, c.last_used)), Some((2, Some(4))));
    for speech in 100..160 {
        r.note_use(key, 5, speech);
    }
    assert_eq!(r.coined_of(key).map(|c| c.uses), Some(USES_CAP));
}

#[test]
fn a_learnt_way_of_asking_counts_each_understood_speech_once_and_is_said_just_at_three_or_six_uses() {
    let learnt = || {
        let mut r = Repertoire::new();
        assert!(r.learn_pattern("fancy {x}", "Do you want {x}?", 7, 1));
        r
    };
    let (curious, plain) = (CURIOUS_FROM, CURIOUS_FROM - 1);
    let mut r = learnt();
    for speech in 1..=u64::from(OWN_CURIOUS) {
        assert!(r.own_forms(curious).is_empty(), "before use {speech}");
        assert!(r.used("fancy {x}", speech));
        // The same speech met again (read again after a repair) is the same use.
        assert!(!r.used("fancy {x}", speech));
    }
    assert_eq!(r.learned[0].uses, OWN_CURIOUS);
    assert_eq!(r.own_forms(curious).len(), 1, "at three uses a curious one says it");
    assert!(r.own_forms(plain).is_empty(), "a less curious one does not yet");
    for speech in 4..u64::from(OWN_PLAIN) {
        assert!(r.used("fancy {x}", speech));
        assert!(r.own_forms(plain).is_empty(), "just below six, at {} uses", r.learned[0].uses);
    }
    assert!(r.used("fancy {x}", 99));
    assert_eq!(r.learned[0].uses, OWN_PLAIN);
    assert_eq!(r.own_forms(plain).len(), 1, "at six uses everyone does");
    // One use short of the curious threshold stays silent.
    let mut s = learnt();
    for speech in 1..u64::from(OWN_CURIOUS) {
        s.used("fancy {x}", speech);
    }
    assert!(s.own_forms(curious).is_empty(), "two uses are not three");
    // A pattern never learnt has no uses, a speech of unknown number always counts, and the count is capped.
    assert!(!s.used("never learnt {x}", 1));
    assert!(s.used("fancy {x}", 0) && s.used("fancy {x}", 0));
    for speech in 200..400 {
        s.used("fancy {x}", speech);
    }
    assert_eq!(s.learned[0].uses, LEARNED_USES_CAP);
}

#[test]
fn the_hash_follows_what_changes_reading_and_speech_and_not_the_provenance() {
    let build = || {
        let mut r = Repertoire::new();
        r.teach("crossbow", Teaching { sense: None, ..taught(Bow, 7, 1, 10) });
        r
    };
    let plain = build();
    let mut told_again = build();
    told_again.teach("crossbow", taught(Bow, 7, 1, 11));
    told_again.note_use(word_key("crossbow"), 2, 77);
    assert_eq!(hash_of(&plain), hash_of(&told_again), "the speech it came again in, and how often it was used, are not in the hash");
    let mut grounded = build();
    grounded.ground_name(word_key("crossbow"), Grounding::Identified);
    let mut disputed = build();
    disputed.teach("crossbow", taught(Spear, 8, 1, 11));
    assert_ne!(hash_of(&plain), hash_of(&grounded));
    assert_ne!(hash_of(&plain), hash_of(&disputed));
    assert_ne!(hash_of(&grounded), hash_of(&disputed));
    assert_eq!(hash_of(&build()), hash_of(&build()), "the same history, the same hash");
}
