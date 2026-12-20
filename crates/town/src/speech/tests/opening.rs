//! A line about oneself opens a talk (card H1, decision 307).

use super::*;

#[test]
fn a_line_about_oneself_opens_a_talk_without_a_greeting() {
    for line in ["My name is Anna.", "I come from Varn.", "I am tired."] {
        let mut f = Fix::new();
        f.life.set_organic(crate::features::Organic::all());
        let said = answers(&mut f, line);
        assert!(!said.is_empty(), "{line}: no answer");
        assert!(said.iter().all(|s| s.utter.speaker == f.host), "{line}: {said:?}");
        assert_eq!(f.life.chat().engaged(f.visitor), Some(f.host), "{line}");
    }
}

#[test]
fn a_busy_resident_may_still_stay_silent() {
    // Beyond the near tiles the resident is not attending, as in `far_people_stay_silent`: the same
    // line, cold, gets no answer.
    let mut f = Fix::new();
    f.life.set_organic(crate::features::Organic::all());
    f.life.set_speech_mode(SpeechMode::Organic);
    let at = f.host_stand();
    f.life.set_visitors(vec![Stand { who: f.visitor, place: at.place, tile: Pos::new(at.tile.x + 9, at.tile.y) }], 0);
    f.say("My name is Anna.", Volume::Say, None);
    assert!(f.wait(30).iter().all(|s| s.utter.to != Some(f.visitor)));
}

#[test]
fn a_statement_about_someone_else_does_not_open_a_talk() {
    for line in ["It is a fine day.", "The baker is tired."] {
        let mut f = Fix::new();
        f.life.set_organic(crate::features::Organic::all());
        let said = answers(&mut f, line);
        assert!(said.is_empty(), "{line}: {said:?}");
        assert_eq!(f.life.chat().engaged(f.visitor), None, "{line}");
    }
}

#[test]
fn a_far_guess_is_asked_about_not_offered() {
    // Each line has a word the reader does not know. The guess the graph made of it is not offered
    // ("Do you mean ham?"); the word is asked about, as any unknown word is.
    for (line, word) in [("I trade in salt.", "salt"), ("I came to find work.", "work"), ("I'm very tired after the road.", "road")] {
        let mut f = Fix::new();
        f.life.set_organic(crate::features::Organic::all());
        let all = texts(answers(&mut f, line)).join(" | ");
        assert!(!all.contains("Do you mean"), "{line}: {all}");
        assert!(all.contains(&format!("What is a {word}?")) || all.contains(&format!("What do you mean, {word}?")), "{line}: {all}");
    }
}
