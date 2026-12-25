use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::say_once;
use crate::reply::Turn;

fn like(c: Concept) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(c)).plan()
}

#[test]
fn the_same_part_is_not_said_twice() {
    let mut turn = Turn::of(vec![like(Concept::Bread), like(Concept::Bread)], 1, None, 0);
    say_once(&mut turn, None);
    assert_eq!(turn.parts.len(), 1);
    assert_eq!(turn.main, 0);
}

#[test]
fn the_last_reply_is_left_out_only_when_something_else_is_said() {
    let last = like(Concept::Bread);
    let mut turn = Turn::of(vec![like(Concept::Bread), like(Concept::Fish)], 0, None, 0);
    say_once(&mut turn, Some(&last));
    assert_eq!(turn.parts.len(), 1);
    assert_eq!(turn.plan(), &like(Concept::Fish));
    let of_wheat = |c: Concept| Say::new(Act::Assert, c).agent(Np::Speaker).thing(Np::Bare(Concept::Wheat)).plan();
    let mut same = Turn::of(vec![of_wheat(Concept::Have), of_wheat(Concept::Make)], 0, None, 0);
    say_once(&mut same, Some(&of_wheat(Concept::Have)));
    assert_eq!(same.plan(), &of_wheat(Concept::Have));
    let mut alone = Turn::of(vec![like(Concept::Bread)], 0, None, 0);
    say_once(&mut alone, Some(&last));
    assert_eq!(alone.parts.len(), 1);
}
