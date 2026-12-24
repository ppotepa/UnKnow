//! Threads of a room (card B06A, O10.05 to O10.07): two pairs asking alike keep their own questions, a reply finds the one it
//! answers or the listener asks which, an interruption suspends only what was not said, the rest comes back once after a recheck,
//! and an exit or a closed topic ends what was queued for it. Pure floor state: stands are made by hand, no world is built.

use crate::floor::{CloseWhy, Floor, Permit, Recheck, Resolved, ThreadState, Value, Why, REST_MAX, THREAD_FOR};
use crate::handle::Stand;
use crate::sight::Sight;
use kernel::{GameTime, PersonId};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::speech_plan::SpeechPlan;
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

fn p(n: u32) -> PersonId {
    PersonId(n)
}

/// Person `w` says a line to `to`, heard by the others.
fn say(f: &mut Floor, st: &[Stand], w: u32, to: Option<u32>, secs: u64, id: u64) {
    let hearers: Vec<PersonId> = st.iter().filter(|s| s.who.0 != w).map(|s| s.who).collect();
    f.note_turn(id, &st[w as usize], to.map(PersonId), &hearers, &open(st), 3, t(secs));
}

fn ask(f: &mut Floor, st: &[Stand], w: u32, value: Value, answer: bool, secs: u64) -> Permit {
    f.permit(&st[w as usize], &open(st), st.len() - 1, value, answer, t(secs))
}

/// Person 0 asked person 1 something in two parts (speech 10) and said the first; person 2 broke in urgently and took the floor.
fn interrupted() -> (Floor, Vec<Stand>) {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 10);
    assert!(f.open_thread(10, p(0), p(1), Some(Concept::Bread), 2, t(0)));
    assert!(f.part_said(10, t(0)));
    assert_eq!(ask(&mut f, &st, 2, Value::Urgent, false, 1), Permit::Interrupt);
    say(&mut f, &st, 2, Some(0), 1, 11);
    (f, st)
}

#[test]
fn two_pairs_asking_alike_keep_their_own_threads_and_each_reply_finds_its_own_whatever_the_order() {
    for flip in [false, true] {
        let mut f = Floor::default();
        let (first, second) = ((10, p(0), p(1)), (20, p(2), p(3)));
        let order = if flip { [second, first] } else { [first, second] };
        for (id, by, to) in order {
            assert!(f.open_thread(id, by, to, Some(Concept::Bread), 1, t(0)));
        }
        assert_eq!(f.resolve(p(0), p(1), None, Some(Concept::Bread), t(1)), Resolved::One(10), "flip {flip}");
        assert_eq!(f.resolve(p(2), p(3), None, Some(Concept::Bread), t(1)), Resolved::One(20), "flip {flip}");
        // The same question asked of the other person, or by the other, is not this pair's.
        assert_eq!(f.resolve(p(0), p(3), None, Some(Concept::Bread), t(1)), Resolved::None);
        assert_eq!(f.resolve(p(1), p(0), None, Some(Concept::Bread), t(1)), Resolved::None);
        // One pair's answer leaves the other pair's thread open.
        assert!(f.answer(10, t(2)));
        assert_eq!(f.resolve(p(0), p(1), None, None, t(3)), Resolved::None);
        assert_eq!(f.resolve(p(2), p(3), None, None, t(3)), Resolved::One(20));
        assert!(!f.answer(10, t(3)), "an answered thread is answered once");
    }
}

#[test]
fn a_reply_names_its_turn_or_takes_the_one_open_question_of_its_topic_and_two_that_fit_mean_asking_which() {
    let mut f = Floor::default();
    f.open_thread(6, p(0), p(1), Some(Concept::Salt), 1, t(0));
    f.open_thread(5, p(0), p(1), Some(Concept::Bread), 1, t(1));
    // The topic narrows to the one; with no topic both fit and none is chosen by order.
    assert_eq!(f.resolve(p(0), p(1), None, Some(Concept::Bread), t(2)), Resolved::One(5));
    assert_eq!(f.resolve(p(0), p(1), None, Some(Concept::Salt), t(2)), Resolved::One(6));
    assert_eq!(f.resolve(p(0), p(1), None, None, t(2)), Resolved::Which(vec![5, 6]));
    // An explicit turn wins over the topic, and a turn that is not the pair's, or was never asked, binds nothing.
    assert_eq!(f.resolve(p(0), p(1), Some(6), Some(Concept::Bread), t(2)), Resolved::One(6));
    assert_eq!(f.resolve(p(0), p(1), Some(99), None, t(2)), Resolved::None);
    assert_eq!(f.resolve(p(0), p(2), Some(6), None, t(2)), Resolved::None);
    // Two questions of the same topic: asking which, in the same order whichever was asked first.
    f.open_thread(7, p(0), p(1), Some(Concept::Bread), 1, t(2));
    assert_eq!(f.resolve(p(0), p(1), None, Some(Concept::Bread), t(3)), Resolved::Which(vec![5, 7]));
    // A question nobody took up in time is not revived by being named.
    let late = t(2).plus(THREAD_FOR + 1);
    assert_eq!(f.resolve(p(0), p(1), Some(5), None, late), Resolved::None);
    assert_eq!(f.resolve(p(0), p(1), None, Some(Concept::Bread), late), Resolved::None);
}

#[test]
fn the_speech_of_a_line_is_what_its_thread_and_its_interruption_carry() {
    let (f, _) = interrupted();
    let broke = f.interruptions();
    assert_eq!(broke.len(), 1);
    assert_eq!((broke[0].by, broke[0].over, broke[0].over_speech), (p(2), p(0), 10));
    let thread = f.thread(10).expect("the thread of the interrupted line");
    assert_eq!((thread.speech, thread.by, thread.to, thread.said, thread.parts), (10, p(0), p(1), 1, 2));
    assert_eq!(thread.state, ThreadState::Suspended { at: t(1) });
    // The interrupter's own line has no thread and is not suspended by anything.
    assert!(f.thread(11).is_none());
}

#[test]
fn a_line_said_to_its_end_is_not_suspended_by_an_interruption() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 10);
    f.open_thread(10, p(0), p(1), None, 1, t(0));
    assert!(f.part_said(10, t(0)));
    assert!(!f.part_said(10, t(0)), "no part past the last");
    assert_eq!(ask(&mut f, &st, 2, Value::Urgent, false, 1), Permit::Interrupt);
    assert_eq!(f.thread(10).map(|x| x.state), Some(ThreadState::Open), "nothing was left unsaid");
}

#[test]
fn an_interrupted_reply_is_taken_up_once_with_the_missing_part_only_when_the_floor_is_free() {
    let (mut f, st) = interrupted();
    let awake = |_: PersonId| true;
    // The interrupter is still speaking: nothing is resumed into its line.
    assert!(f.tend_threads(&open(&st), t(2), &awake).is_empty());
    assert!(matches!(f.thread(10).map(|x| x.state), Some(ThreadState::Suspended { .. })));
    // The line has ended: the second part, and only it, comes back.
    let back = f.tend_threads(&open(&st), t(60), &awake);
    assert_eq!(back.len(), 1);
    assert_eq!((back[0].speech, back[0].by, back[0].to, back[0].from_part, back[0].left), (10, p(0), p(1), 1, 1));
    assert_eq!(f.thread(10).map(|x| x.state), Some(ThreadState::Resumed { at: t(60) }));
    // Once: it is not taken up again, by a look or by a direct call.
    assert!(f.tend_threads(&open(&st), t(61), &awake).is_empty());
    assert_eq!(f.resume(10, t(61), Recheck { near: true, awake: true, needed: true }), None);
    assert_eq!(f.resumed().len(), 1);
}

#[test]
fn a_reply_is_not_taken_up_when_the_pair_moved_apart_one_fell_asleep_or_the_rest_is_no_longer_wanted() {
    // Apart: the listener walked off.
    let (mut f, mut st) = interrupted();
    st[1] = at(1, 40);
    assert!(f.tend_threads(&open(&st), t(60), &|_| true).is_empty());
    assert_eq!(f.thread(10).map(|x| x.state), Some(ThreadState::Closed(CloseWhy::Exit)));
    // Asleep: the listener cannot hear a rest.
    let (mut f, st) = interrupted();
    assert!(f.tend_threads(&open(&st), t(60), &|w| w != p(1)).is_empty());
    assert_eq!(f.thread(10).map(|x| x.state), Some(ThreadState::Closed(CloseWhy::Exit)));
    // Not wanted: asked directly, the rest is dropped as a closed topic and never said.
    let (mut f, _) = interrupted();
    assert_eq!(f.resume(10, t(60), Recheck { near: true, awake: true, needed: false }), None);
    assert_eq!(f.thread(10).map(|x| x.state), Some(ThreadState::Closed(CloseWhy::Topic)));
    assert!(f.resumed().is_empty());
    // Too late: a rest nobody took up in time expires.
    let (mut f, st) = interrupted();
    assert!(f.tend_threads(&open(&st), t(0).plus(THREAD_FOR + 1), &|_| true).is_empty());
    assert_eq!(f.thread(10).map(|x| x.state), Some(ThreadState::Closed(CloseWhy::Expired)));
}

#[test]
fn a_closed_topic_or_an_exit_ends_the_threads_concerned_and_nothing_else() {
    let mut f = Floor::default();
    f.open_thread(1, p(0), p(1), Some(Concept::Bread), 1, t(0));
    f.open_thread(2, p(0), p(1), Some(Concept::Salt), 1, t(0));
    f.open_thread(3, p(0), p(2), Some(Concept::Bread), 1, t(0));
    // A topic closes for the pair and not for its other threads.
    assert_eq!(f.close_pair(p(1), p(0), Some(Concept::Bread), CloseWhy::Topic), 1, "the pair is the same either way round");
    assert_eq!(f.thread(1).map(|x| x.state), Some(ThreadState::Closed(CloseWhy::Topic)));
    assert_eq!(f.resolve(p(0), p(1), None, None, t(1)), Resolved::One(2));
    // Whoever leaves takes every thread it is in; the others are left.
    assert_eq!(f.forget(p(1), CloseWhy::Exit), 1);
    assert_eq!(f.resolve(p(0), p(1), None, None, t(1)), Resolved::None);
    assert_eq!(f.resolve(p(0), p(2), None, None, t(1)), Resolved::One(3));
    // A closed thread is not closed again, and not revived.
    assert_eq!(f.close_pair(p(0), p(1), None, CloseWhy::Exit), 0);
    assert_eq!(f.thread(1).map(|x| x.state), Some(ThreadState::Closed(CloseWhy::Topic)));
}

#[test]
fn a_reply_queued_for_one_who_left_is_not_revived_and_the_next_in_line_goes() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, None, 0, 1);
    assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
    // Person 2 waited first, so person 3 waits behind it.
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 60), Permit::Defer(Why::Queue));
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 61), Permit::Defer(Why::Queue), "still behind the one who waited first");
    // Person 2 goes out of the talk: its place in the queue goes with it.
    f.forget(p(2), CloseWhy::Exit);
    assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 62), Permit::Allow);
}

#[test]
fn a_member_who_walks_out_of_the_group_takes_its_threads_with_it() {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 10);
    f.open_thread(10, p(0), p(1), None, 1, t(0));
    f.open_thread(11, p(2), p(3), None, 1, t(0));
    // Person 1 is no longer anywhere near: the review lets it go and closes what was owed to it.
    let rest: Vec<Stand> = st.iter().copied().filter(|s| s.who != p(1)).collect();
    let gone = f.review(&open(&rest), t(100), &|_| false);
    assert!(gone.iter().any(|l| l.who == p(1)), "{gone:?}");
    assert_eq!(f.thread(10).map(|x| x.state), Some(ThreadState::Closed(CloseWhy::Exit)));
    assert_eq!(f.thread(11).map(|x| x.state), Some(ThreadState::Open), "a pair that stayed keeps its thread");
}

/// The plan of one part of a reply: "I have bread." and the like, told apart by the thing and the amount.
fn part(n: u32) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Bread)).qty(n).plan()
}

/// Person 0 said a reply of `n` parts to person 1 (speech 10, three seconds long, from `t(0)`), the plans kept; person 2 broke in
/// urgently at `t(secs)`.
fn broken_in(n: u32, secs: u64) -> (Floor, Vec<Stand>) {
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 10);
    assert!(f.open_thread(10, p(0), p(1), Some(Concept::Bread), n as u8, t(0)));
    assert!(f.keep_rest(10, (1..=n).map(part).collect()));
    assert_eq!(ask(&mut f, &st, 2, Value::Urgent, false, secs), Permit::Interrupt);
    say(&mut f, &st, 2, Some(0), secs, 11);
    (f, st)
}

#[test]
fn an_interrupted_reply_keeps_only_the_parts_not_said_and_the_speech_they_belong_to() {
    // Three parts over three seconds: one second in, the first was said and two wait.
    let (f, _) = broken_in(3, 1);
    let thread = f.thread(10).expect("the thread of the broken reply");
    assert_eq!((thread.speech, thread.parts, thread.said), (10, 3, 1));
    assert_eq!(thread.rest, vec![part(2), part(3)], "the first part was said and is not kept");
    assert_eq!(thread.state, ThreadState::Suspended { at: t(1) });
    assert_eq!(f.interruptions()[0].over_speech, 10);
    // Broken in at the very start, all three wait.
    let (f, _) = broken_in(3, 0);
    assert_eq!(f.thread(10).map(|x| (x.said, x.rest.clone())), Some((0, vec![part(1), part(2), part(3)])));
}

#[test]
fn the_rest_of_a_reply_is_said_once_and_only_what_was_missing_after_the_floor_is_free_again() {
    let (mut f, st) = broken_in(3, 1);
    // The interrupter is still speaking: nothing is due.
    assert!(f.tend_threads(&open(&st), t(2), &|_| true).is_empty());
    assert!(f.rests_due().is_empty());
    // The line has ended and the two are near and awake: the rest is due, for the speaker of the reply and its listener.
    let back = f.tend_threads(&open(&st), t(60), &|_| true);
    assert_eq!(back.len(), 1);
    assert_eq!((back[0].from_part, back[0].left), (1, 2));
    assert_eq!(f.rests_due(), vec![(10, p(0), p(1))]);
    assert_eq!(f.take_rest(10), vec![part(2), part(3)], "only the missing parts, in order");
    assert!(f.take_rest(10).is_empty(), "a second taking gives nothing: the rest is said once");
    assert!(f.rests_due().is_empty());
    assert!(f.tend_threads(&open(&st), t(61), &|_| true).is_empty(), "and it is not taken up again");
    assert!(f.rest_said(10));
    assert_eq!(f.thread(10).map(|x| (x.state, x.said, x.rest.len())), Some((ThreadState::Answered, 3, 0)));
    assert!(!f.rest_said(10), "done once");
}

#[test]
fn a_reply_cut_off_is_not_said_when_the_pair_parted_the_listener_slept_or_the_talk_closed() {
    // Apart.
    let (mut f, mut st) = broken_in(2, 1);
    st[1] = at(1, 40);
    assert!(f.tend_threads(&open(&st), t(60), &|_| true).is_empty());
    assert_eq!(f.thread(10).map(|x| (x.state, x.rest.len())), Some((ThreadState::Closed(CloseWhy::Exit), 0)));
    assert!(f.take_rest(10).is_empty() && f.rests_due().is_empty());
    // Asleep.
    let (mut f, st) = broken_in(2, 1);
    assert!(f.tend_threads(&open(&st), t(60), &|w| w != p(1)).is_empty());
    assert!(f.take_rest(10).is_empty() && f.rests_due().is_empty());
    // The topic was closed: the rest is dropped with the thread.
    let (mut f, st) = broken_in(2, 1);
    assert_eq!(f.close_pair(p(1), p(0), None, CloseWhy::Topic), 1);
    assert_eq!(f.thread(10).map(|x| (x.state, x.rest.len())), Some((ThreadState::Closed(CloseWhy::Topic), 0)));
    assert!(f.tend_threads(&open(&st), t(60), &|_| true).is_empty());
    assert!(f.resumed().is_empty());
    // One who walked out of the talk takes its threads, the rest of its reply included.
    let (mut f, _) = broken_in(2, 1);
    assert_eq!(f.forget(p(1), CloseWhy::Exit), 1);
    assert!(f.take_rest(10).is_empty() && f.rests_due().is_empty());
    // The speech layer ends a thread it cannot say: nothing is revived.
    let (mut f, st) = broken_in(2, 1);
    assert!(f.end_thread(10, CloseWhy::Exit));
    assert!(!f.end_thread(10, CloseWhy::Exit), "ended once");
    assert!(f.tend_threads(&open(&st), t(60), &|_| true).is_empty() && f.rests_due().is_empty());
}

#[test]
fn a_reply_said_to_its_end_has_nothing_to_resume_and_the_kept_parts_are_bounded() {
    // Broken in when the three seconds were gone: every part was said.
    let mut f = Floor::default();
    let st = room();
    say(&mut f, &st, 0, Some(1), 0, 10);
    f.open_thread(10, p(0), p(1), None, 2, t(0));
    assert!(f.keep_rest(10, vec![part(1), part(2)]));
    assert_eq!(ask(&mut f, &st, 2, Value::Urgent, false, 3), Permit::Interrupt);
    let thread = f.thread(10).expect("the thread");
    assert_eq!((thread.state, thread.rest.len()), (ThreadState::Open, 0), "nothing was left unsaid");
    // A line of one part keeps nothing, and many parts are cut to the bound.
    f.open_thread(20, p(0), p(1), None, 1, t(0));
    assert!(!f.keep_rest(20, vec![part(1)]));
    f.open_thread(30, p(0), p(1), None, 9, t(0));
    assert!(f.keep_rest(30, (1..=9).map(part).collect()));
    assert_eq!(f.thread(30).map(|x| x.rest.len()), Some(REST_MAX));
}

#[test]
fn a_full_list_of_threads_lets_go_of_one_that_no_longer_waits_before_one_that_does() {
    // B06A / F169, S3 investigation 2: the oldest thread is live; fifteen newer ones were answered. A new thread takes the place of
    // a spent one, so the live question of the first pair is not lost to the bound.
    let mut f = Floor::default();
    assert!(f.open_thread(1, p(0), p(1), Some(Concept::Bread), 2, t(0)));
    for id in 2..=crate::floor::THREADS_MAX as u64 {
        assert!(f.open_thread(id, p(2), p(3), Some(Concept::Salt), 1, t(0)));
        assert!(f.answer(id, t(1)));
    }
    assert_eq!(f.threads().len(), crate::floor::THREADS_MAX);
    assert!(f.open_thread(100, p(4), p(5), Some(Concept::Bread), 1, t(2)));
    assert_eq!(f.threads().len(), crate::floor::THREADS_MAX, "still bounded");
    assert_eq!(f.thread(1).map(|x| x.state), Some(ThreadState::Open), "the live thread was kept");
    assert!(f.thread(2).is_none(), "the oldest answered thread made room");
    assert_eq!(f.resolve(p(0), p(1), None, Some(Concept::Bread), t(3)), Resolved::One(1));
    assert_eq!(f.resolve(p(4), p(5), None, Some(Concept::Bread), t(3)), Resolved::One(100));
}

#[test]
fn two_dyads_with_the_same_question_keep_each_rest_with_its_own_pair_through_an_interruption_a_departure_and_a_return() {
    // S3 investigation 2: pair (0,1) and pair (2,3) both ask about bread; a fifth voice breaks into the first reply, one of the
    // second pair walks away and comes back. Every part is owned by one speech, and nothing of one pair is said for the other.
    let mut f = Floor::default();
    let mut st = room();
    st.push(at(4, 4));
    let hearers = |w: u32| -> Vec<PersonId> { st.iter().filter(|s| s.who.0 != w).map(|s| s.who).collect() };
    f.note_turn(10, &st[0], Some(p(1)), &hearers(0), &open(&st), 3, t(0));
    assert!(f.open_thread(10, p(0), p(1), Some(Concept::Bread), 2, t(0)));
    assert!(f.keep_rest(10, vec![part(1), part(2)]));
    assert_eq!(ask(&mut f, &st, 4, Value::Urgent, false, 2), Permit::Interrupt);
    f.note_turn(11, &st[4], Some(p(0)), &hearers(4), &open(&st), 3, t(2));
    f.note_turn(20, &st[2], Some(p(3)), &hearers(2), &open(&st), 3, t(10));
    assert!(f.open_thread(20, p(2), p(3), Some(Concept::Bread), 2, t(10)));
    assert!(f.keep_rest(20, vec![part(7), part(8)]));
    // Person 3 walks off while pair (0,1) is taken up again: only the first pair's rest comes back, and it is its own.
    let mut away = st.clone();
    away[3] = at(3, 40);
    let back = f.tend_threads(&open(&away), t(60), &|_| true);
    assert_eq!(back.iter().map(|r| (r.speech, r.by, r.to)).collect::<Vec<_>>(), vec![(10, p(0), p(1))]);
    assert_eq!(f.thread(20).map(|x| (x.state, x.rest.len())), Some((ThreadState::Closed(CloseWhy::Exit), 0)));
    assert!(f.take_rest(20).is_empty(), "nothing of the pair that was left is said");
    assert_eq!(f.take_rest(10), vec![part(2)], "the part of the first pair that was cut");
    // The one who came back asks again: a new speech, a new thread, not the old one revived.
    assert_eq!(f.resolve(p(2), p(3), None, Some(Concept::Bread), t(70)), Resolved::None);
    assert!(f.open_thread(21, p(2), p(3), Some(Concept::Bread), 1, t(70)));
    assert_eq!(f.resolve(p(2), p(3), None, Some(Concept::Bread), t(71)), Resolved::One(21));
    assert_eq!(f.thread(20).map(|x| x.state), Some(ThreadState::Closed(CloseWhy::Exit)));
}
