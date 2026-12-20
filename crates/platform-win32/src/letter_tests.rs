//! Which presses the adapter delivers as the letter of the key (U04). No window is opened.
//! Written by reading the source; not compiled or run.

use super::*;

fn first(vk: usize) -> Vec<InputEvent> {
    let mut st = WindowState::new();
    st.press_vk(vk);
    st.events
}

#[test]
fn z_x_and_t_say_they_are_letters_and_enter_and_esc_do_not() {
    assert_eq!(first(0x5A), vec![InputEvent::PressLetter(Key::Confirm, 'z')]);
    assert_eq!(first(0x58), vec![InputEvent::PressLetter(Key::Cancel, 'x')]);
    assert_eq!(first(0x54), vec![InputEvent::PressLetter(Key::Talk, 't')]);
    assert_eq!(first(0x0D), vec![InputEvent::Press(Key::Confirm)]);
    assert_eq!(first(0x1B), vec![InputEvent::Press(Key::Cancel)]);
}

#[test]
fn the_other_keys_keep_their_events_and_a_key_the_game_does_not_use_gives_none() {
    assert_eq!(first(0x57), vec![InputEvent::Press(Key::WalkUp)]);
    assert_eq!(first(0x10), vec![InputEvent::Press(Key::Run)]);
    assert_eq!(first(0x08), vec![InputEvent::Press(Key::Backspace)]);
    assert!(first(0x5B).is_empty());
}

#[test]
fn the_letter_press_of_z_is_no_held_key() {
    let mut st = WindowState::new();
    st.press_vk(0x5A);
    st.press_vk(0x57);
    assert_eq!(st.held, vec![Key::WalkUp]);
}
