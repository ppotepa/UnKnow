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
fn e_opens_the_box_on_a_person_and_its_letter_is_dropped() {
    let (mut g, a) = beside_someone();
    g.stand_where(a);
    assert!(press(&mut g, Key::Act, true));
    assert!(typing(&g));
    assert_eq!(g.say.editor.text(), "");
}

#[test]
fn a_press_that_is_not_a_letter_never_asks_to_drop_the_next_character() {
    let (mut g, _) = beside_someone();
    assert!(!press(&mut g, Key::Talk, false));
}

// The loop's own handling of the events (`input_batch::apply_batch`), poll by poll: only the character that came with the
// opening T is dropped, whatever else is in the batch and wherever the poll ends.

use crate::input_batch::{apply_batch, Effects, Opening};
use platform::InputEvent as Ev;

/// Runs each poll in turn, as the loop does, and gives the draft.
fn polls(g: &mut Game, opening: &mut Opening, polls: &[Vec<Ev>]) -> String {
    for p in polls {
        apply_batch(g, opening, p);
    }
    g.say.editor.text().to_string()
}

fn t_press(letter: char) -> Ev {
    Ev::PressLetter(Key::Talk, letter)
}

#[test]
fn the_press_of_another_key_between_t_and_its_character_does_not_let_the_t_through() {
    let (mut g, _) = beside_someone();
    let mut o = None;
    let draft = polls(&mut g, &mut o, &[vec![t_press('t'), Ev::Press(Key::WalkUp), Ev::Char('t'), Ev::Char('w')]]);
    assert!(typing(&g));
    assert_eq!(draft, "w", "the old flag was cleared by the second press and the t was typed");
    assert_eq!(o, None);
}

#[test]
fn only_a_character_that_is_the_letter_of_the_opening_press_is_dropped() {
    let (mut g, _) = beside_someone();
    let mut o = None;
    // the window sent no t for this press: the next character is a letter of the line
    assert_eq!(polls(&mut g, &mut o, &[vec![t_press('t'), Ev::Char('\u{17c}')]]), "\u{17c}");
    assert_eq!(o, None, "used up by the character that was not it");
    // and a later t is typed
    assert_eq!(polls(&mut g, &mut o, &[vec![Ev::Char('t')]]), "\u{17c}t");
}

#[test]
fn every_boundary_of_two_polls_gives_the_same_draft() {
    let all = [t_press('t'), Ev::Press(Key::WalkUp), Ev::Release(Key::WalkUp), Ev::Char('t'), Ev::Char('w')];
    // one game for all: Esc shuts the box and leaves nothing of its line
    let (mut g, _) = beside_someone();
    for cut in 0..=all.len() {
        for cut2 in cut..=all.len() {
            let mut o = None;
            let parts = [all[..cut].to_vec(), all[cut..cut2].to_vec(), all[cut2..].to_vec()];
            assert_eq!(polls(&mut g, &mut o, &parts), "w", "cuts at {cut} and {cut2}");
            assert!(typing(&g));
            polls(&mut g, &mut None, &[vec![Ev::Press(Key::Cancel)]]);
            assert!(!typing(&g) && g.say.editor.text().is_empty(), "cuts at {cut} and {cut2}");
        }
    }
}

#[test]
fn shift_t_and_t_open_the_box_the_same_way() {
    for letter in ['t', 'T'] {
        let (mut g, _) = beside_someone();
        let mut o = None;
        assert_eq!(polls(&mut g, &mut o, &[vec![t_press(letter), Ev::Char(letter)]]), "", "{letter}");
        assert!(typing(&g));
    }
}

#[test]
fn a_paste_between_the_press_and_its_character_is_kept_whole() {
    let (mut g, _) = beside_someone();
    let mut o = None;
    assert_eq!(polls(&mut g, &mut o, &[vec![t_press('t'), Ev::Paste("abc".into())], vec![Ev::Char('t')]]), "abc");
}

#[test]
fn closing_and_reopening_the_box_and_a_double_t_behave_like_one_t_each() {
    let (mut g, _) = beside_someone();
    let mut o = None;
    // opened, closed with Esc before the character came, opened again: one character to drop, not two
    let draft = polls(&mut g, &mut o, &[vec![t_press('t'), Ev::Press(Key::Cancel), t_press('t'), Ev::Char('t')]]);
    assert!(typing(&g));
    assert_eq!(draft, "");
    // "tt": the second T is a letter of the open line, and its character is typed
    let (mut g, _) = beside_someone();
    let mut o = None;
    assert_eq!(polls(&mut g, &mut o, &[vec![t_press('t'), Ev::Char('t')], vec![t_press('t'), Ev::Char('t')]]), "t");
}

#[test]
fn altgr_z_is_a_letter_of_the_line_and_enter_and_esc_stay_keys() {
    let mut g = typing_game("Hello ");
    let mut o = None;
    // AltGr+Z: the press from the letter, then the character the keyboard makes of it
    assert_eq!(polls(&mut g, &mut o, &[vec![Ev::PressLetter(Key::Confirm, 'z'), Ev::Char('\u{17c}')]]), "Hello \u{17c}");
    let before = said(&g);
    polls(&mut g, &mut o, &[vec![Ev::Press(Key::Confirm), Ev::Char('z')]]);
    assert_eq!(said(&g), before + 1, "Enter says once");
    assert!(!typing(&g));
    let mut g = typing_game("Draft");
    polls(&mut g, &mut o, &[vec![Ev::Press(Key::Cancel)]]);
    assert!(!typing(&g));
    assert_eq!(g.say.editor.text(), "");
}

#[test]
fn quit_and_the_window_keys_are_reported_and_nothing_after_a_quit_is_applied() {
    let (mut g, _) = beside_someone();
    let mut o = None;
    let fx = apply_batch(&mut g, &mut o, &[Ev::Press(Key::Dev1), Ev::ToggleFullscreen, Ev::Quit, t_press('t')]);
    assert_eq!(fx, Effects { fullscreen: 1, palette: 1, quit: true });
    assert!(!typing(&g), "the press after the quit was not applied");
}
