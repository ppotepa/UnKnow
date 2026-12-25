//! A reply is matched to the line it answers: one that answers an earlier line is heard and shown, and is not
//! taken for the answer of the line being said now.

use super::*;
use crate::chatlab::session::Scene;

/// Says "Hello." to the one spoken with and returns its id, without playing the time on: the reply stays owed.
fn say_without_waiting(s: &mut Session) -> u64 {
    s.restand();
    let from = play::stand_of(&s.town, s.who, s.visitor);
    let id = s.town.life.next_line_id();
    let u = Utter { id, speaker: s.visitor, from, text: "Hello.".to_string(), volume: Volume::Say, to: Some(s.who) };
    let mut cx = Ctx { sim: &mut s.town.sim, soc: &mut s.town.soc, board: &mut s.town.board };
    s.town.life.say(u, &mut cx);
    id
}

#[test]
fn a_reply_to_an_earlier_line_is_shown_but_not_taken_for_the_current_line() {
    crate::kept_tests::on_kept(|| {
    // The control: the reply to the line, waited for as that line.
    let mut control = Session::new(Scene::default()).unwrap();
    let id = say_without_waiting(&mut control);
    let (until, who) = (control.now() + PATIENCE, control.who);
    let mut shown = Vec::new();
    assert!(control.flow(until, true, who, Some(id), &mut shown), "the reply to the line is its answer: {shown:?}");
    assert!(control.reply_mcl.is_some() && !control.worded.is_empty(), "the answer is recorded for this line");
    assert!(shown.iter().any(|e| matches!(e, Event::Say { .. })));

    // The same town, waited for as if another line were the one said: the same reply arrives and is shown,
    // but it answers no line of this flow.
    let mut s = Session::new(Scene::default()).unwrap();
    let id = say_without_waiting(&mut s);
    let (until, who) = (s.now() + PATIENCE, s.who);
    let mut out = Vec::new();
    assert!(!s.flow(until, true, who, Some(id + 1_000), &mut out), "{out:?}");
    assert_eq!(out, shown, "everything heard is still shown, in order");
    assert!(s.reply_mcl.is_none() && s.worded.is_empty() && s.reply_parts.is_empty(), "nothing of it is recorded for the other line");

    // `/wait` has no line in particular and keeps taking any reply to the visitor, as before.
    let mut w = Session::new(Scene::default()).unwrap();
    say_without_waiting(&mut w);
    let (until, who) = (w.now() + PATIENCE, w.who);
    assert!(w.flow(until, false, who, None, &mut Vec::new()));
    })
}
