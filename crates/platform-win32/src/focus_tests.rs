//! Held keys and half characters when the window loses the keyboard focus (U03, U05). No window is opened: the state of
//! the window procedure and the messages it is given are plain data. Written by reading the source; not compiled or run.

use super::*;

fn events(st: &mut WindowState) -> Vec<InputEvent> {
    std::mem::take(&mut st.events)
}

#[test]
fn losing_the_focus_releases_w_and_shift_once() {
    let mut st = WindowState::new();
    st.press(Key::WalkUp);
    st.press(Key::Run);
    assert_eq!(events(&mut st), vec![InputEvent::Press(Key::WalkUp), InputEvent::Press(Key::Run)]);
    assert!(mouse_message(&mut st, WM_KILLFOCUS, 0, 0).is_some());
    assert_eq!(events(&mut st), vec![InputEvent::Release(Key::WalkUp), InputEvent::Release(Key::Run)]);
    // once: a second loss of focus, and a key up that arrives later from the system, give no second release of what was let go
    assert!(mouse_message(&mut st, WM_KILLFOCUS, 0, 0).is_some());
    assert!(events(&mut st).is_empty());
    assert!(st.held.is_empty());
}

#[test]
fn a_key_that_was_let_go_is_not_released_again_and_a_repeat_is_not_a_second_press() {
    let mut st = WindowState::new();
    st.press(Key::WalkLeft);
    st.press(Key::WalkLeft);
    st.press(Key::WalkDown);
    st.release(Key::WalkLeft);
    let _ = events(&mut st);
    mouse_message(&mut st, WM_KILLFOCUS, 0, 0);
    assert_eq!(events(&mut st), vec![InputEvent::Release(Key::WalkDown)]);
}

#[test]
fn only_keys_that_were_delivered_and_are_held_keys_are_released() {
    let mut st = WindowState::new();
    // a key that is pressed once and does not stay down for the game, and a key that was never delivered
    st.press(Key::Confirm);
    st.press(Key::Up);
    let _ = events(&mut st);
    mouse_message(&mut st, WM_KILLFOCUS, 0, 0);
    assert!(events(&mut st).is_empty());
}

#[test]
fn taking_the_mouse_does_not_release_the_keys() {
    let mut st = WindowState::new();
    st.press(Key::WalkRight);
    st.press(Key::Run);
    let _ = events(&mut st);
    // a button goes down (capture is set) and the capture is taken away: the buttons are let go, the keys are not
    mouse_message(&mut st, WM_LBUTTONDOWN, 0, 0);
    mouse_message(&mut st, WM_CAPTURECHANGED, 0, 0);
    mouse_message(&mut st, WM_CANCELMODE, 0, 0);
    assert!(events(&mut st).is_empty());
    assert_eq!(st.held, vec![Key::WalkRight, Key::Run]);
}

#[test]
fn the_release_of_a_held_key_inside_a_nested_capture_message_is_not_lost() {
    // The state is borrowed only for the call: after it a second message is given at once, as a nested call would.
    let mut st = WindowState::new();
    st.press(Key::WalkUp);
    let first = mouse_message(&mut st, WM_KILLFOCUS, 0, 0);
    let second = mouse_message(&mut st, WM_CAPTURECHANGED, 0, 0);
    assert!(first.is_some() && second.is_some());
    assert_eq!(events(&mut st), vec![InputEvent::Press(Key::WalkUp), InputEvent::Release(Key::WalkUp)]);
}

// ---- U05: the half of a character that waits ----

fn typed(units: &[u16]) -> Vec<char> {
    let mut pending = None;
    units.iter().filter_map(|&u| char_of_unit(&mut pending, u)).collect()
}

#[test]
fn a_pair_of_surrogates_is_one_character() {
    assert_eq!(typed(&[0xD83D, 0xDE00]), vec!['😀']);
    assert_eq!(typed(&[0x41, 0xD83D, 0xDE00, 0x42]), vec!['A', '😀', 'B']);
}

#[test]
fn a_pair_split_by_an_ordinary_letter_is_not_joined() {
    // the high half, a letter, the low half: the letter is typed, and the halves are not one character
    assert_eq!(typed(&[0xD83D, 0x0041, 0xDE00]), vec!['A']);
}

#[test]
fn two_high_surrogates_keep_only_the_last_for_the_low_half() {
    assert_eq!(typed(&[0xD83D, 0xD83D, 0xDE00]), vec!['😀']);
    assert_eq!(typed(&[0xD83D, 0xD83D]), Vec::<char>::new());
}

#[test]
fn a_lone_low_surrogate_is_dropped_and_waits_for_nothing() {
    assert_eq!(typed(&[0xDE00]), Vec::<char>::new());
    assert_eq!(typed(&[0xDE00, 0x41]), vec!['A']);
    // a low half after a completed pair has no high half waiting
    assert_eq!(typed(&[0xD83D, 0xDE00, 0xDE00]), vec!['😀']);
}

#[test]
fn a_waiting_high_surrogate_is_forgotten_when_the_focus_is_lost() {
    let mut st = WindowState::new();
    assert_eq!(char_of_unit(&mut st.high_surrogate, 0xD83D), None);
    assert!(st.high_surrogate.is_some());
    mouse_message(&mut st, WM_KILLFOCUS, 0, 0);
    assert_eq!(st.high_surrogate, None);
    // the low half that comes after the focus returns is alone
    assert_eq!(char_of_unit(&mut st.high_surrogate, 0xDE00), None);
}
