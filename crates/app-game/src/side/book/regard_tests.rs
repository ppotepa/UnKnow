use super::*;
use crate::lines::{Source, Thread};

#[test]
fn the_people_page_words_only_what_was_said_and_heard_never_the_true_regard() {
    let mut g = Game::new(&world::Params { seed: 2, size: 44, people: 16, ..world::Params::default() }, 32);
    let who = kernel::PersonId(1);
    assert_eq!(g.regard_words(who), "You have not spoken with them.");
    g.note_line(Thread::Person(who), Source::Said, None, "Hello.".into(), None);
    g.note_line(Thread::Person(who), Source::Heard, Some(who), "Good day.".into(), None);
    let text = g.regard_words(who);
    assert!(text.contains("once today") && text.contains("Good day."), "{text}");
    for word in ["like", "trust", "dislike", "undecided"] {
        assert!(!text.contains(word), "{text}");
    }
}
