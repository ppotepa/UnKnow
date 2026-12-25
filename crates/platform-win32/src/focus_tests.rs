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

// ---- U42: a held key is released by what was pressed ----

const VK_W: usize = 0x57;

#[test]
fn w_pressed_then_altgr_then_w_released_is_released_once() {
    let mut st = WindowState::new();
    st.press_vk(VK_W);
    assert_eq!(events(&mut st), vec![InputEvent::Press(Key::WalkUp)]);
    // at the key-up Ctrl and Alt are down (AltGr): the key-up of W is still the release of the W that was pressed
    st.key_up(VK_W, altgr_letter(VK_W, true, true));
    assert_eq!(events(&mut st), vec![InputEvent::Release(Key::WalkUp)]);
    assert!(st.held.is_empty());
    // and no second release for a second key-up
    st.key_up(VK_W, true);
    st.key_up(VK_W, false);
    assert!(events(&mut st).is_empty());
}

#[test]
fn altgr_and_w_together_is_a_character_and_causes_no_movement_and_no_release() {
    let mut st = WindowState::new();
    // The key-down of an AltGr letter is not delivered (`wnd_proc` returns before `press_vk`), so nothing is held.
    assert!(altgr_letter(VK_W, true, true));
    st.key_up(VK_W, altgr_letter(VK_W, true, true));
    assert!(events(&mut st).is_empty(), "a release of a key that never moved");
    assert!(st.held.is_empty());
}

#[test]
fn w_then_the_focus_is_lost_then_a_late_key_up_gives_no_second_release_and_a_new_press_works() {
    let mut st = WindowState::new();
    st.press_vk(VK_W);
    mouse_message(&mut st, WM_KILLFOCUS, 0, 0);
    assert_eq!(events(&mut st), vec![InputEvent::Press(Key::WalkUp), InputEvent::Release(Key::WalkUp)]);
    st.key_up(VK_W, false); // the key-up that arrives after the focus came back
    assert!(events(&mut st).is_empty(), "one release for the one hold");
    st.press_vk(VK_W);
    assert_eq!(events(&mut st), vec![InputEvent::Press(Key::WalkUp)]);
    assert_eq!(st.held, vec![Key::WalkUp]);
    st.key_up(VK_W, false);
    assert_eq!(events(&mut st), vec![InputEvent::Release(Key::WalkUp)]);
}

#[test]
fn a_key_that_is_not_held_keeps_its_old_policy_and_shift_follows_the_same_rule_as_w() {
    let mut st = WindowState::new();
    // Enter (Confirm) is not a held key: its release is delivered, unless the key-up is of an AltGr letter
    st.key_up(0x0D, false);
    assert_eq!(events(&mut st), vec![InputEvent::Release(Key::Confirm)]);
    st.key_up(0x5A, true);
    assert!(events(&mut st).is_empty());
    // Shift is held: released once, only if it was pressed
    st.key_up(0x10, false);
    assert!(events(&mut st).is_empty());
    st.press_vk(0x10);
    st.key_up(0x10, false);
    assert_eq!(events(&mut st), vec![InputEvent::Press(Key::Run), InputEvent::Release(Key::Run)]);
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

#[test]
fn alt_and_what_is_pressed_with_it_are_the_games_but_for_the_keys_of_the_system() {
    let (alt, w, space, f4, f10) = (0x12, 0x57, 0x20, 0x73, 0x79);
    for m in [WM_SYSKEYDOWN, WM_SYSKEYUP] {
        assert!(for_game(m, alt) && for_game(m, w), "Alt itself, and walking while it is held");
        assert!(![space, f4, f10].iter().any(|vk| for_game(m, *vk)), "the window's menu and its closing stay");
    }
    // the Alt of AltGr comes with Ctrl, by the ordinary message
    assert!(!for_game(WM_KEYDOWN, alt) && for_game(WM_KEYDOWN, w));
    assert_eq!(map_vkey(0x12), Some(Key::Turn));
    // a window that loses the focus while Alt is down (Alt and Tab) lets it go
    let mut st = WindowState::new();
    st.press(Key::Turn);
    let _ = events(&mut st);
    mouse_message(&mut st, WM_KILLFOCUS, 0, 0);
    assert_eq!(events(&mut st), vec![InputEvent::Release(Key::Turn)]);
}
