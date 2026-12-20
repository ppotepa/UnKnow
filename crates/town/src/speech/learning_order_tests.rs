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
