// Included into `motive::tests::heads` after `schedule` (both fixtures live in `motive/tests.rs`). Card S07: does the state hash of a
// checkpoint see a line a resident has chosen and not yet said (`Motives::sched`)? Neither `Life::hash` nor
// `Chat::hash_into` reads it (`Motives::hash_suspicion` takes only the spoken counts and the suspicions), yet
// it decides the future: `waiting_for` blocks a second proposal and `next_due` says when the line goes out. No format
// and no golden is changed here. `Life::hash` now reads `Scheduler::hash_active` through `hash_suspicion`; the first
// test is the control (the term changes the future), the second is the invariant that the hash tells it apart.

/// A world with the cook's line to the visitor proposed, due `delay` seconds from now.
fn s07_world(delay: Option<u64>) -> Fix {
    let mut f = Fix::with_minds(&[Without::Food], Some(cfg(Mode::Net, Mask::none())));
    let v = visitor_at(&f, 0, 1);
    f.life.set_visitors(vec![v], 0);
    let (cook, now) = (f.cook, f.sim.now());
    let work = f.sim.world().person(cook).work;
    perceive(cook, work, f.sim.world(), f.life.living().expect("living"), &mut f.soc.minds, now, None);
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

/// What a checkpoint must see: two worlds that differ only in the term of an active proposal are not the same state.
#[test]
fn s07_the_hash_tells_a_pending_initiative_and_its_term_apart() {
    let none = s07_world(None).life.hash();
    let (soon, late) = (s07_world(Some(120)), s07_world(Some(600)));
    assert_ne!(soon.life.hash(), none);
    assert_ne!(soon.life.hash(), late.life.hash());
    // Same construction, same state; and a step between the two terms leaves them apart.
    assert_eq!(soon.life.hash(), s07_world(Some(120)).life.hash());
    let (mut soon, mut late) = (soon, late);
    soon.run(1);
    late.run(1);
    assert!(soon.cook_lines().is_empty() && late.cook_lines().is_empty());
    assert_ne!(soon.life.hash(), late.life.hash());
}

// Card S42: the hash of a pending line reads its plan, motive, evidence and intent, not only its ids and its term.

/// The world of `s07_world` with the cook's line due in two minutes, changed by `edit` before it is scheduled.
fn s42_world(edit: impl FnOnce(&mut Candidate)) -> Fix {
    let mut f = s07_world(None);
    let v = visitor_at(&f, 0, 1);
    let mut c = ask_of(&f, CandKind::Answer, v.who);
    edit(&mut c);
    schedule(&mut f, c, 120);
    f
}

#[test]
fn s42_two_pending_lines_that_differ_only_in_their_content_hash_apart() {
    let flour = |n: u32| s42_world(move |c| c.plan = Some(need_plan(Concept::Flour, n)));
    // Same ids, speaker, kind, target and term: only the quantity of flour in the plan differs.
    assert_eq!(flour(2).life.hash(), flour(2).life.hash());
    assert_ne!(flour(2).life.hash(), flour(3).life.hash());
    // With no plan the quantity is gone; a plan and no plan are told apart too.
    let bare = |c: &mut Candidate| c.plan = None;
    assert_eq!(s42_world(bare).life.hash(), s42_world(bare).life.hash());
    assert_ne!(s42_world(bare).life.hash(), flour(2).life.hash());
    // The other parts of the candidate that decide admission and emission.
    let base = s42_world(|_| {}).life.hash();
    assert_eq!(base, flour(2).life.hash());
    let key = know::state::StateKey { kind: 1, subject: 2 };
    let changed: [Box<dyn Fn(&mut Candidate)>; 6] = [
        Box::new(|c| c.motive = Motive::Hunger),
        Box::new(move |c| c.evidence = Some(key)),
        Box::new(|c| c.intent = Intent::Opinion),
        Box::new(|c| c.intent = Intent::Deceive(crate::admit::Motive::Gain)),
        Box::new(|c| c.urgency = 71),
        Box::new(|c| c.alt_of = Some(4)),
    ];
    for (i, edit) in changed.iter().enumerate() {
        assert_ne!(s42_world(|c| edit(c)).life.hash(), base, "edit {i}");
    }
    // What the hash tells apart is also what is said later: the two quantities give two different lines.
    let (mut two, mut three) = (flour(2), flour(3));
    two.run(4);
    three.run(4);
    assert_ne!(two.cook_lines(), three.cook_lines());
}
