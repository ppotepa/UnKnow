// Included into `motive::tests` after `schedule` (it uses the scheduler fixtures). Card S07: does the state hash of a
// checkpoint see a line a resident has chosen and not yet said (`Motives::sched`)? Neither `Life::hash` nor
// `Chat::hash_with_vocab` reads it (`Motives::hash_suspicion` takes only the spoken counts and the suspicions), yet
// it decides the future: `waiting_for` blocks a second proposal and `next_due` says when the line goes out. No format
// and no golden is changed here; the first test states the gap as it stands, the second is the invariant that is
// wanted and waits for the owner's decision on a new hash version.

/// A world with the cook's line to the visitor proposed, due `delay` seconds from now.
fn s07_world(delay: Option<u64>) -> Fix {
    let mut f = Fix::with_minds(&[Without::Food], Some(cfg(Mode::Net, Mask::none())));
    let v = visitor_at(&f, 0, 1);
    f.life.set_visitors(vec![v], 0);
    let (cook, now) = (f.cook, f.sim.now());
    let work = f.sim.world().person(cook).work;
    perceive(cook, work, f.life.living().expect("living"), &mut f.soc.minds, now, None);
    if let Some(delay) = delay {
        let c = ask_of(&f, CandKind::Answer, v.who);
        schedule(&mut f, c, delay);
    }
    f
}

#[test]
fn s07_identical_worlds_hash_alike_and_the_term_of_the_line_changes_what_happens_next() {
    // Control: the same construction twice is the same state.
    assert_eq!(s07_world(Some(120)).life.hash(), s07_world(Some(120)).life.hash());
    // The term does change the future: due in two minutes the line has gone out within four, due in ten it has not.
    let (mut soon, mut late) = (s07_world(Some(120)), s07_world(Some(600)));
    soon.run(4);
    late.run(4);
    assert_eq!(soon.cook_lines().len(), 1, "{:?}", soon.cook_lines());
    assert!(late.cook_lines().is_empty(), "{:?}", late.cook_lines());
}

/// Today's behaviour, written down so that the change cannot pass unseen: the pending line is in no hash. When the hash
/// is versioned to include it (`Scheduler::active` and `next`), this test is turned into its opposite.
#[test]
fn s07_today_the_hash_does_not_see_a_pending_initiative_or_its_term() {
    let none = s07_world(None).life.hash();
    let (soon, late) = (s07_world(Some(120)), s07_world(Some(600)));
    assert_eq!(soon.life.hash(), none, "a pending line is invisible to the hash");
    assert_eq!(soon.life.hash(), late.life.hash(), "so is the term of the line");
    // After a step between the two terms nothing is said yet in either, and the hashes still agree.
    let (mut soon, mut late) = (soon, late);
    soon.run(1);
    late.run(1);
    assert!(soon.cook_lines().is_empty() && late.cook_lines().is_empty());
    assert_eq!(soon.life.hash(), late.life.hash());
}

/// What a checkpoint must see: two worlds that differ only in the term of an active proposal are not the same state.
#[test]
#[ignore = "S07: the state hash does not read the scheduler; waits for the owner's decision on a hash version"]
fn s07_the_hash_tells_a_pending_initiative_and_its_term_apart() {
    let none = s07_world(None).life.hash();
    let (soon, late) = (s07_world(Some(120)), s07_world(Some(600)));
    assert_ne!(soon.life.hash(), none);
    assert_ne!(soon.life.hash(), late.life.hash());
}
