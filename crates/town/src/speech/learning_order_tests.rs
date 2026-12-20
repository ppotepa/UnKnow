// Included into `speech::tests` (it uses its fixture). Card D03: a question about a new form that was never said
// leaves no guess behind, so a later "yes" teaches nothing.

fn d3_learning() -> crate::features::Organic {
    crate::features::Organic { learning: true, grammar: true, intent: true, ..Default::default() }
}

fn d3_guesses(f: &Fix) -> usize {
    f.life.chat.convs.iter().filter(|c| c.guess.is_some()).count()
}

fn d3_rules(f: &Fix) -> usize {
    f.life.chat.repertoires.get(&f.host.0).map_or(0, |r| r.learned_rules().len())
}

#[test]
fn d3_a_question_cancelled_before_it_is_said_leaves_no_guess_and_a_yes_teaches_nothing() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let to = Some(f.host);
    f.say("Fancy some bread?", Volume::Say, to);
    // Out of the door before the clarifying question is due: it is cancelled, never said.
    f.place_visitor(None, Some(Pos::new(0, 0)));
    assert!(f.wait(15).is_empty());
    assert_eq!(f.life.chat().counters().cancelled, 1);
    assert_eq!(d3_guesses(&f), 0, "no guess is left by a question nobody heard");
    // Back within the ten minutes: an accidental "yes" confirms nothing.
    let tile = f.host_stand().tile;
    let inn = f.inn;
    f.place_visitor(Some(inn), Some(tile));
    f.say("yes", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_rules(&f), 0, "no pattern is learnt from a question that was not asked");
    assert_eq!(d3_guesses(&f), 0);
}

#[test]
fn d3_a_question_that_is_said_keeps_its_guess_and_a_yes_confirms_it() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let to = Some(f.host);
    f.say("Fancy some bread?", Volume::Say, to);
    let spoken = f.wait(15);
    assert_eq!(f.life.chat().counters().cancelled, 0);
    assert!(spoken.iter().any(|s| s.utter.text.starts_with("Do you mean")), "{:?}", spoken.iter().map(|s| s.utter.text.clone()).collect::<Vec<_>>());
    assert_eq!(d3_guesses(&f), 1, "the delivered question waits for its answer");
    f.say("yes", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_guesses(&f), 0, "the answer spends the guess");
    assert!(d3_rules(&f) >= 1, "and the form is learnt");
}

fn d42_commitments(f: &Fix) -> (usize, usize, usize) {
    (f.life.chat.bonds.len(), f.life.chat.taken_up.len(), f.life.chat.meat.len())
}

/// Card D42: the reply is checked against the way it is delivered. The guest steps away in the same room, beyond
/// what a spoken line carries (7 tiles for "say"; the older `hearing` let the whole room hear), before the question is due.
#[test]
fn d42_a_guest_out_of_range_in_the_same_room_is_not_asked_and_a_later_yes_teaches_nothing() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let to = Some(f.host);
    let tile = f.host_stand().tile;
    let inn = f.inn;
    f.say("Fancy some bread?", Volume::Say, to);
    f.place_visitor(Some(inn), Some(Pos::new(tile.x + 7, tile.y)));
    assert!(f.wait(15).is_empty(), "nothing is said to a guest who cannot be reached");
    assert_eq!(f.life.chat().counters().cancelled, 1);
    assert_eq!(d3_guesses(&f), 0, "no hypothesis is left");
    let commitments = d42_commitments(&f);
    f.place_visitor(Some(inn), Some(tile));
    f.say("yes", Volume::Say, to);
    f.wait(15);
    assert_eq!(d3_rules(&f), 0, "no pattern is learnt from a question that was not delivered");
    assert_eq!(d3_guesses(&f), 0);
    assert_eq!(d42_commitments(&f), commitments, "no commitment changed");
}

/// The edge: at 6 tiles the same room still hears the question (the control of the test above).
#[test]
fn d42_a_guest_at_the_edge_of_a_say_is_still_asked() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(d3_learning());
    let to = Some(f.host);
    let tile = f.host_stand().tile;
    let inn = f.inn;
    f.say("Fancy some bread?", Volume::Say, to);
    f.place_visitor(Some(inn), Some(Pos::new(tile.x + 6, tile.y)));
    let spoken = f.wait(15);
    assert!(spoken.iter().any(|s| s.utter.text.starts_with("Do you mean")), "{:?}", spoken.iter().map(|s| s.utter.text.clone()).collect::<Vec<_>>());
    assert_eq!(d3_guesses(&f), 1);
}
