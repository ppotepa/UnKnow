use super::*;
use world::Pos;

fn at(who: u32, x: i32) -> Stand {
    Stand::outdoors(PersonId(who), Pos::new(x, 0))
}

/// The same people in the open, where only the distance parts them.
fn open(stands: &[Stand]) -> Sight<'_> {
    Sight { built: &[], stands, player: None }
}

fn t(s: u64) -> GameTime {
    GameTime(10_000 + s)
}

fn room() -> Vec<Stand> {
    vec![at(0, 0), at(1, 1), at(2, 2), at(3, 3)]
}

/// Person `w` says a line to `to`, heard by the others.
fn say(f: &mut Floor, st: &[Stand], w: u32, to: Option<u32>, secs: u64, id: u64) -> Roles {
    let hearers: Vec<PersonId> = st.iter().filter(|s| s.who.0 != w).map(|s| s.who).collect();
    f.note_turn(id, &st[w as usize], to.map(PersonId), &hearers, &open(st), 3, t(secs))
}

fn ask(f: &mut Floor, st: &[Stand], w: u32, value: Value, answer: bool, secs: u64) -> Permit {
    f.permit(&st[w as usize], &open(st), st.len() - 1, value, answer, t(secs))
}

#[test]
fn two_people_have_no_floor_and_a_group_of_three_does() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    // Two: nobody waits.
    assert_eq!(f.permit(&st[2], &open(&st[..2]), 1, Value::Normal, false, t(1)), Permit::Allow);
    // Three or more: while it is being said and for a beat after, the floor is not theirs.
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 10), Permit::Defer(Why::TheirTurn));
    // The one addressed may answer once the line has ended, and not before.
    assert_eq!(ask(&mut f, &st, 1, Value::Normal, true, 1), Permit::Defer(Why::Overlap));
    assert_eq!(ask(&mut f, &st, 1, Value::Normal, true, 10), Permit::Allow);
    // After the beat the one who waited first may.
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 40), Permit::Allow);
}

#[test]
fn waiting_is_served_in_order() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, None, 0, 1);
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 2), Permit::Defer(Why::Overlap));
    // The beat is over: the one who waited first goes first.
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 60), Permit::Defer(Why::Queue));
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 60), Permit::Allow);
    say(&mut f, &st, 2, None, 60, 2);
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 100), Permit::Allow);
}

#[test]
fn credit_is_bounded_and_comes_back_when_others_speak() {
    let mut f = Floor::default();
    let st = room();
    let mut said = 0;
    // One voice tries every two minutes for an hour; nobody else speaks.
    for k in 0..30u64 {
        if ask(&mut f, &st, 0, Value::Normal, false, k * 120) == Permit::Allow {
            say(&mut f, &st, 0, None, k * 120, k + 1);
            said += 1;
        }
    }
    // Three credits, and one back every twenty minutes.
    assert!(said <= u64::from(CREDIT_MAX) + 3, "{said}");
    assert!(said >= u64::from(CREDIT_MAX), "{said}");
    // Another voice speaks: the first has something again.
    say(&mut f, &st, 1, None, 3500, 80);
    assert_eq!(ask(&mut f, &st, 0, Value::Normal, false, 3600), Permit::Allow);
    say(&mut f, &st, 0, None, 3600, 90);
    let before = f.credit(PersonId(0)).unwrap();
    say(&mut f, &st, 1, None, 3700, 91);
    assert_eq!(f.credit(PersonId(0)), Some((before + 1).min(CREDIT_MAX)));
    assert!(f.credit(PersonId(0)).unwrap() <= CREDIT_MAX);
}

#[test]
fn small_talk_waits_for_a_quiet_spell() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    assert_eq!(ask(&mut f, &st, 2, Value::Low, false, 60), Permit::Defer(Why::Quiet));
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 60), Permit::Allow);
    assert_eq!(ask(&mut f, &st, 2, Value::Low, false, 400), Permit::Allow);
}

#[test]
fn an_urgent_warning_breaks_the_floor_once_in_a_while() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
    assert_eq!(ask(&mut f, &st, 2, Value::Urgent, false, 1), Permit::Interrupt);
    assert_eq!(f.interruptions().len(), 1);
    assert_eq!((f.interruptions()[0].by, f.interruptions()[0].over), (PersonId(2), PersonId(0)));
    say(&mut f, &st, 2, None, 1, 2);
    // The same voice does not break in again at once.
    say(&mut f, &st, 0, Some(1), 100, 3);
    assert_eq!(ask(&mut f, &st, 2, Value::Urgent, false, 101), Permit::Defer(Why::Overlap));
    // A quiet floor needs no breaking.
    assert_eq!(ask(&mut f, &st, 3, Value::Urgent, false, 700), Permit::Allow);
}

#[test]
fn roles_addressee_side_bystander() {
    let mut f = Floor::default();
    let st = vec![at(0, 0), at(1, 1), at(2, 2), at(3, 3)];
    // The first line makes 0 and 1 members.
    let r = say(&mut f, &st, 0, Some(1), 0, 1);
    assert_eq!(r.of(PersonId(1)), Some(Role::Addressee));
    assert_eq!((r.of(PersonId(2)), r.of(PersonId(3))), (Some(Role::Bystander), Some(Role::Bystander)));
    assert_eq!(r.of(PersonId(0)), None, "the speaker has no role in its own line");
    // 2 joins by being spoken to; 3 stays outside the talk.
    say(&mut f, &st, 1, Some(2), 60, 2);
    let r = say(&mut f, &st, 0, Some(1), 120, 3);
    assert_eq!(r.of(PersonId(1)), Some(Role::Addressee));
    assert_eq!(r.of(PersonId(2)), Some(Role::Side));
    assert_eq!(r.of(PersonId(3)), Some(Role::Bystander));
    assert_eq!(f.roles_of(3), Some(&r));
    // A line to nobody is for the group when it has others near.
    assert_eq!(f.target_group(&st[0], &open(&st)), f.group_of(PersonId(0)));
    assert!(f.target_group(&st[0], &open(&st[..2])).is_none());
}

#[test]
fn joining_records_its_reason() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    assert!(f.join(PersonId(3), PersonId(0), Concept::Wheat, t(5)).is_some());
    let j = *f.joins().last().unwrap();
    assert_eq!((j.who, j.reason), (PersonId(3), JoinReason::Topic(Concept::Wheat)));
    assert!(f.members_of(PersonId(0)).contains(&PersonId(3)));
    // Not twice, and not into a group it is already in.
    assert!(f.join(PersonId(3), PersonId(0), Concept::Wheat, t(6)).is_none());
    // Where nobody has spoken there is nothing to join.
    assert!(f.join(PersonId(2), PersonId(9), Concept::Wheat, t(6)).is_none());
}

#[test]
fn leaving_has_a_reason() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    say(&mut f, &st, 1, Some(0), 40, 2);
    f.join(PersonId(2), PersonId(0), Concept::Wheat, t(41)).unwrap();
    say(&mut f, &st, 0, Some(1), 60, 3);
    let never = |_: PersonId| false;
    assert!(f.review(&open(&st), t(100), &never).is_empty(), "all still near and recent");
    // Person 3 (never a member) is not reviewed. Person 2 has heard nothing that concerns it
    // for a quarter of an hour, the pair 0 and 1 keep talking: 2 leaves, the topic over.
    for k in 1..=3u64 {
        say(&mut f, &st, 0, Some(1), 60 + k * 400, 10 + k);
        say(&mut f, &st, 1, Some(0), 90 + k * 400, 20 + k);
    }
    let gone = f.review(&open(&st), t(1300), &never);
    assert_eq!(gone.iter().map(|l| (l.who, l.reason)).collect::<Vec<_>>(), vec![(PersonId(2), LeaveReason::TopicOver)]);
    assert_eq!(f.leaves().last().unwrap().reason, LeaveReason::TopicOver);
    assert!(!f.members_of(PersonId(0)).contains(&PersonId(2)));
    // Work calls: 1 walks off to its work and is no longer beside the others.
    let mut away = st.clone();
    away[1] = at(1, 40);
    say(&mut f, &st, 0, Some(1), 1400, 30);
    let gone = f.review(&open(&away), t(1500), &|w| w == PersonId(1));
    assert!(gone.iter().any(|l| l.who == PersonId(1) && l.reason == LeaveReason::WorkCalls), "{gone:?}");
    // And one who simply wanders off has walked.
    let mut f2 = Floor::default();
    say(&mut f2, &st, 0, Some(1), 0, 1);
    let mut away = st.clone();
    away[1] = at(1, 40);
    let gone = f2.review(&open(&away), t(100), &never);
    assert!(gone.iter().any(|l| l.who == PersonId(1) && l.reason == LeaveReason::Walked), "{gone:?}");
}

#[test]
fn walking_to_a_group_ends_on_arrival_or_when_time_runs_out() {
    let mut f = Floor::default();
    let mut st = room();
    st[3] = at(3, 30);
    f.walks(PersonId(3), PersonId(0), t(600));
    assert!(f.is_walking(PersonId(3)));
    assert!(f.arrived(&open(&st), t(10)).is_empty());
    st[3] = at(3, 2);
    assert_eq!(f.arrived(&open(&st), t(20)), vec![(PersonId(3), true)]);
    f.walks(PersonId(3), PersonId(0), t(30));
    st[3] = at(3, 30);
    assert_eq!(f.arrived(&open(&st), t(40)), vec![(PersonId(3), false)]);
    assert!(!f.is_walking(PersonId(3)));
}

// --- Independent conversations in one room (R5 card B06A, O10) -------------------------------------------------

#[test]
fn a_check_grants_no_membership_and_charges_no_credit() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    let members = f.members_of(PersonId(0));
    assert!(!members.contains(&PersonId(3)) && f.credit(PersonId(3)).is_none());
    let credit_of_1 = f.credit(PersonId(1)).expect("the one spoken to is a member");
    for k in 1..3u64 {
        // The outsider and the member both ask, over and over, and are held back; asking is no turn.
        assert!(matches!(ask(&mut f, &st, 3, Value::Normal, false, k), Permit::Defer(_)));
        assert!(matches!(ask(&mut f, &st, 1, Value::Normal, false, k), Permit::Defer(_)));
    }
    assert_eq!(f.members_of(PersonId(0)), members, "asking made nobody a member");
    assert_eq!(f.credit(PersonId(3)), None);
    assert_eq!(f.credit(PersonId(1)), Some(credit_of_1), "asking spent no credit");
}

#[test]
fn credit_comes_back_by_the_clock_not_by_how_often_it_is_asked() {
    // Person 0 spends its three credits; then it is asked after, once in a while or every minute.
    let run = |checks: &[u64]| {
        let mut f = Floor::default();
        let st = room();
        for k in 0..3u64 {
            say(&mut f, &st, 0, None, k * 100, k + 1);
        }
        assert_eq!(f.credit(PersonId(0)), Some(0));
        for &secs in checks {
            let _ = ask(&mut f, &st, 0, Value::Normal, false, secs);
        }
        f.credit(PersonId(0))
    };
    let rarely = run(&[2000, 2400]);
    let often = run(&(1..=40).map(|m| m * 60).collect::<Vec<u64>>());
    // Two refill steps of twenty minutes have passed by minute forty.
    assert_eq!(rarely, Some(2), "{rarely:?}");
    assert_eq!(often, rarely);
}

#[test]
fn equal_new_bids_wait_in_the_order_of_their_person_ids() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, None, 0, 1);
    // 3 asks before 2, in the same instant, while the line is being said.
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
    // The beat is over: the lower id is first, the higher waits for it.
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 60), Permit::Defer(Why::Queue));
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 60), Permit::Allow);
}

#[test]
fn one_permission_per_contested_turn_in_a_room_of_four() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, None, 0, 1);
    // Two bid at the same instant once the floor is free: the one asked first gets it and says its line at once.
    assert_eq!(ask(&mut f, &st, 1, Value::Normal, false, 60), Permit::Allow);
    say(&mut f, &st, 1, None, 60, 2);
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 60), Permit::Defer(Why::Overlap));
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 60), Permit::Defer(Why::Overlap));
    // The same holds when the ids are swapped: whoever bids first and says its line holds the floor.
    let mut g = Floor::default();
    say(&mut g, &st, 0, None, 0, 1);
    assert_eq!(ask(&mut g, &st, 3, Value::Normal, false, 60), Permit::Allow);
    say(&mut g, &st, 3, None, 60, 2);
    assert_eq!(ask(&mut g, &st, 1, Value::Normal, false, 60), Permit::Defer(Why::Overlap));
}

#[test]
fn who_waited_and_why_is_logged_once_per_wait() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 2), Permit::Defer(Why::Overlap));
    assert_eq!(f.deferrals().len(), 1, "the same wait is one entry");
    let d = f.deferrals()[0];
    assert_eq!((d.who, d.why, d.at, Some(d.group)), (PersonId(2), Why::Overlap, t(1), f.group_of(PersonId(0))));
    // Later the reason changes: the line has ended, and the floor is the addressee's for a beat.
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 10), Permit::Defer(Why::TheirTurn));
    assert_eq!(f.deferrals().iter().map(|d| (d.who.0, d.why)).collect::<Vec<_>>(), vec![(2, Why::Overlap), (2, Why::TheirTurn)]);
    // An allowed line is no wait.
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 60), Permit::Allow);
    assert_eq!(f.deferrals().len(), 2);
}

#[test]
fn two_voices_answering_each_other_fall_quiet_after_a_bound_and_speak_again_after_a_spell() {
    let mut f = Floor::default();
    let st = room();
    // 0 and 1 answer each other every ten seconds; the others have nothing to add.
    let mut said = 0usize;
    let mut stopped = None;
    for k in 0..40u64 {
        let (me, other) = if k % 2 == 0 { (0u32, 1u32) } else { (1, 0) };
        let secs = k * 10;
        let p = if k == 0 { ask(&mut f, &st, me, Value::Normal, false, secs) } else { ask(&mut f, &st, me, Value::Normal, true, secs) };
        if p == Permit::Allow {
            say(&mut f, &st, me, Some(other), secs, k + 1);
            said += 1;
        } else {
            stopped = Some(p);
            break;
        }
    }
    assert_eq!(stopped, Some(Permit::Defer(Why::Run)), "the exchange ended by the bound");
    assert_eq!(said, usize::from(RUN_MAX) + 1, "{said} lines");
    assert_eq!(f.tally().run, 1);
    // Asking again at once changes nothing; after a quiet spell the same voice is let speak and the run starts afresh.
    assert_eq!(ask(&mut f, &st, 1, Value::Normal, true, 200), Permit::Defer(Why::Run));
    assert_eq!(ask(&mut f, &st, 1, Value::Normal, true, 80 + QUIET), Permit::Allow);
    say(&mut f, &st, 1, Some(0), 80 + QUIET, 99);
    assert_eq!(ask(&mut f, &st, 0, Value::Normal, true, 100 + QUIET), Permit::Allow);
}

#[test]
fn a_third_voice_ends_the_run_of_two() {
    let mut f = Floor::default();
    let st = room();
    for k in 0..6u64 {
        let (me, other) = if k % 2 == 0 { (0u32, 1u32) } else { (1, 0) };
        say(&mut f, &st, me, Some(other), k * 10, k + 1);
    }
    // 2 breaks in; 0 and 1 may answer one another again for another full run.
    say(&mut f, &st, 2, Some(0), 70, 50);
    for k in 0..=u64::from(RUN_MAX) {
        let (me, other) = if k % 2 == 0 { (0u32, 1u32) } else { (1, 0) };
        let secs = 100 + k * 10;
        let p = ask(&mut f, &st, me, Value::Normal, true, secs);
        assert_eq!(p, Permit::Allow, "turn {k} after the third voice");
        say(&mut f, &st, me, Some(other), secs, 60 + k);
    }
}

#[test]
fn joining_grants_no_history() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    assert!(f.join(PersonId(3), PersonId(0), Concept::Wheat, t(50)).is_some());
    // 3 is a member from the time it joined, not from the start of the talk; the line said before is not its own.
    assert_eq!(f.member_since(PersonId(3)), Some(t(50)));
    assert_eq!(f.member_since(PersonId(0)), Some(t(0)));
    assert_eq!(f.roles_of(1).and_then(|r| r.of(PersonId(3))), Some(Role::Bystander), "it only overheard that line");
    // The next line has it as a side participant.
    let r = say(&mut f, &st, 1, Some(0), 60, 2);
    assert_eq!(r.of(PersonId(3)), Some(Role::Side));
}

#[test]
fn two_people_held_back_in_turn_are_each_logged_once_per_wait() {
    // B06A / F164: the log is one entry per wait of one person, even when another person is held back between its checks.
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    for secs in [1, 2] {
        assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, secs), Permit::Defer(Why::Overlap));
        assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, secs), Permit::Defer(Why::Overlap));
    }
    let who: Vec<(u32, Why)> = f.deferrals().iter().map(|d| (d.who.0, d.why)).collect();
    assert_eq!(who, vec![(2, Why::Overlap), (3, Why::Overlap)], "four checks, two waits");
    // The tally still counts every check: logging once is not counting once.
    assert_eq!(f.tally().overlap, 4);
}

#[test]
fn a_wait_ends_when_its_person_speaks_or_is_spoken_to_and_not_when_it_only_hears() {
    // B06A / F164: `Member.last` is the last time of speaking or being spoken to; a new line to a waiter is a new wait, so it is
    // logged again, while a line only overheard leaves the same wait standing.
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
    assert_eq!(f.deferrals().len(), 2);
    // 1 answers 2: 2 is spoken to, 3 only hears.
    say(&mut f, &st, 1, Some(2), 2, 2);
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 3), Permit::Defer(Why::Overlap));
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 3), Permit::Defer(Why::Overlap));
    let log: Vec<(u32, GameTime)> = f.deferrals().iter().map(|d| (d.who.0, d.at)).collect();
    assert_eq!(log, vec![(2, t(1)), (3, t(1)), (2, t(3))], "2 was spoken to: a fresh wait; 3 only heard: still the first wait");
}
