//! Z and X are letters, and Enter and Esc are keys, while the free line has the keys (U04). The adapter says which presses
//! came from a letter (`InputEvent::PressLetter`); the order of the events and the edge of a poll change nothing.
//! Written by reading the source; not compiled or run.

use super::tests::beside_someone;
use super::*;

/// The number of lines the player has said.
fn said(g: &Game) -> usize {
    g.life.chat().emissions().len()
}

/// A game with the free line open and `text` typed in it.
fn typing_game(text: &str) -> Game {
    let (mut g, _) = beside_someone();
    g.open_line();
    for c in text.chars() {
        g.typed(c);
    }
    assert!(typing(&g));
    g
}

#[test]
fn z_typed_as_a_letter_neither_sends_nor_changes_the_draft_before_its_character() {
    let mut g = typing_game("Hello ");
    let before = said(&g);
    // press (letter), release, then the character: the order of the adapter, with the release between them
    assert!(!press(&mut g, Key::Confirm, true));
    g.key(Key::Confirm, false);
    assert!(typing(&g), "the line is still open");
    assert_eq!(said(&g), before, "nothing was sent");
    g.typed('z');
    assert_eq!(g.say.editor.text(), "Hello z");
    assert_eq!(said(&g), before);
}

#[test]
fn x_typed_as_a_letter_does_not_cancel_the_draft_and_the_character_may_come_in_the_next_poll() {
    let mut g = typing_game("Hello ");
    // the press is the last event of one poll: nothing follows it in that poll, and the next poll starts with the character
    assert!(!press(&mut g, Key::Cancel, true));
    assert!(typing(&g));
    assert_eq!(g.say.editor.text(), "Hello ");
    g.typed('X');
    assert_eq!(g.say.editor.text(), "Hello X");
}

#[test]
fn enter_sends_exactly_once_and_esc_drops_the_draft_whatever_follows_them() {
    let mut g = typing_game("Hello there");
    let before = said(&g);
    // Enter is a `Press` and not a letter: sent even when the next event is the character z
    assert!(!press(&mut g, Key::Confirm, false));
    assert_eq!(said(&g), before + 1, "Enter says once");
    assert!(!typing(&g));
    g.typed('z');
    assert_eq!(said(&g), before + 1, "the character after Enter is not typed into a closed line and sends nothing");
    // Esc is a key too
    let mut g = typing_game("Draft");
    let before = said(&g);
    assert!(!press(&mut g, Key::Cancel, false));
    assert!(!typing(&g));
    assert_eq!(g.say.editor.text(), "", "the draft is dropped");
    assert_eq!(said(&g), before);
}

#[test]
fn t_opens_the_box_and_its_letter_is_dropped_even_when_it_comes_in_the_next_poll() {
    let (mut g, _) = beside_someone();
    assert!(!typing(&g));
    // `true`: the press came from the letter, and the box opened, so the "t" that follows is not typed. The caller keeps the
    // answer until the next character, whichever poll it is in.
    assert!(press(&mut g, Key::Talk, true));
    assert!(typing(&g));
    assert_eq!(g.say.editor.text(), "");
    // a T typed into the open box is a letter: the press is not a key and nothing is dropped
    assert!(!press(&mut g, Key::Talk, true));
    g.typed('t');
    assert_eq!(g.say.editor.text(), "t");
}

#[test]
fn a_press_that_is_not_a_letter_never_asks_to_drop_the_next_character() {
    let (mut g, _) = beside_someone();
    assert!(!press(&mut g, Key::Talk, false));
}
