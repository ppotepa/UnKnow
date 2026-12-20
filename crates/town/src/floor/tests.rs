use super::*;
use world::Pos;

fn at(who: u32, x: i32) -> Stand {
    Stand { who: PersonId(who), place: Some(PlaceId(1)), tile: Pos::new(x, 0) }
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
    f.note_turn(id, &st[w as usize], to.map(PersonId), &hearers, st, 3, t(secs))
}

fn ask(f: &mut Floor, st: &[Stand], w: u32, value: Value, answer: bool, secs: u64) -> Permit {
    f.permit(&st[w as usize], st, st.len() - 1, value, answer, t(secs))
}

#[test]
fn two_people_have_no_floor_and_a_group_of_three_does() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 1);
    // Two: nobody waits.
    assert_eq!(f.permit(&st[2], &st[..2], 1, Value::Normal, false, t(1)), Permit::Allow);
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
    assert_eq!(f.target_group(&st[0], &st), f.group_of(PersonId(0)));
    assert!(f.target_group(&st[0], &st[..2]).is_none());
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
    assert!(f.review(&st, t(100), &never).is_empty(), "all still near and recent");
    // Person 3 (never a member) is not reviewed. Person 2 has heard nothing that concerns it
    // for a quarter of an hour, the pair 0 and 1 keep talking: 2 leaves, the topic over.
    for k in 1..=3u64 {
        say(&mut f, &st, 0, Some(1), 60 + k * 400, 10 + k);
        say(&mut f, &st, 1, Some(0), 90 + k * 400, 20 + k);
    }
    let gone = f.review(&st, t(1300), &never);
    assert_eq!(gone.iter().map(|l| (l.who, l.reason)).collect::<Vec<_>>(), vec![(PersonId(2), LeaveReason::TopicOver)]);
    assert_eq!(f.leaves().last().unwrap().reason, LeaveReason::TopicOver);
    assert!(!f.members_of(PersonId(0)).contains(&PersonId(2)));
    // Work calls: 1 walks off to its work and is no longer beside the others.
    let mut away = st.clone();
    away[1].tile = Pos::new(40, 0);
    say(&mut f, &st, 0, Some(1), 1400, 30);
    let gone = f.review(&away, t(1500), &|w| w == PersonId(1));
    assert!(gone.iter().any(|l| l.who == PersonId(1) && l.reason == LeaveReason::WorkCalls), "{gone:?}");
    // And one who simply wanders off has walked.
    let mut f2 = Floor::default();
    say(&mut f2, &st, 0, Some(1), 0, 1);
    let mut away = st.clone();
    away[1].tile = Pos::new(40, 0);
    let gone = f2.review(&away, t(100), &never);
    assert!(gone.iter().any(|l| l.who == PersonId(1) && l.reason == LeaveReason::Walked), "{gone:?}");
}

#[test]
fn walking_to_a_group_ends_on_arrival_or_when_time_runs_out() {
    let mut f = Floor::default();
    let mut st = room();
    st[3].tile = Pos::new(30, 0);
    f.walks(PersonId(3), PersonId(0), t(600));
    assert!(f.is_walking(PersonId(3)));
    assert!(f.arrived(&st, t(10)).is_empty());
    st[3].tile = Pos::new(2, 0);
    assert_eq!(f.arrived(&st, t(20)), vec![(PersonId(3), true)]);
    f.walks(PersonId(3), PersonId(0), t(30));
    st[3].tile = Pos::new(30, 0);
    assert_eq!(f.arrived(&st, t(40)), vec![(PersonId(3), false)]);
    assert!(!f.is_walking(PersonId(3)));
}
