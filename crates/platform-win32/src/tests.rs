use super::*;

fn temp_dir(tag: &str) -> String {
    let d = std::env::temp_dir().join(format!("platform-win32-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d.to_string_lossy().into_owned()
}

#[test]
fn storage_round_trip() {
    let dir = temp_dir("rt");
    let mut s = FileStorage::new(&dir);
    assert_eq!(s.load("save1"), None);
    assert!(s.save("save1", b"hello"));
    assert_eq!(s.load("save1"), Some(b"hello".to_vec()));
    assert!(s.save("save1", b"bye"));
    assert_eq!(s.load("save1"), Some(b"bye".to_vec()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn storage_rejects_bad_names() {
    let dir = temp_dir("bad");
    let mut s = FileStorage::new(&dir);
    for n in ["", "..", "a/b", "a\\b", "../x", "x..y", "C:evil", "/abs"] {
        assert!(!s.save(n, b"x"), "{n}");
        assert_eq!(s.load(n), None, "{n}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn clock_is_monotone_and_sleeps() {
    let c = Win32Clock::new();
    let mut last = c.micros();
    for _ in 0..1000 {
        let n = c.micros();
        assert!(n >= last);
        last = n;
    }
    let a = c.micros();
    c.sleep(20_000);
    assert!(c.micros() - a >= 20_000);
}

#[test]
fn the_frame_is_the_screen_divided_by_a_whole_scale() {
    assert_eq!(frame_for(1920, 1080), (960, 540, 2));
    assert_eq!(frame_for(2560, 1440), (1280, 720, 2));
    assert_eq!(frame_for(3840, 2160), (960, 540, 4));
    assert_eq!(frame_for(1366, 768), (1366, 768, 1));
    assert_eq!(frame_for(3240, 1620), (1620, 810, 2));
    assert_eq!(frame_for(1920, 1079), (1920, 1079, 1));
    // The colours each way of a frame pixel: two where the scale allows, and they divide it.
    assert_eq!([1, 2, 4, 6].map(fine_for), [1, 2, 2, 2]);
    // The client area of a window opened at `--scale 1` has one.
    assert_eq!(fine_for(frame_for(960, 540).2), 1);
    // Odd sizes: the remainder is a border, never a part pixel.
    assert_eq!(frame_for(1921, 1081), (960, 540, 2));
    assert_eq!(frame_for(800, 300), (800, 300, 1));
    assert_eq!(frame_for(0, 0), (1, 1, 1));
    for (cw, ch) in [(1920, 1080), (2560, 1440), (3840, 2160), (1366, 768), (1921, 1081)] {
        let (w, h, s) = frame_for(cw, ch);
        assert_eq!(layout(cw, ch, w, h).2, s);
    }
}

#[test]
fn layout_fits_the_largest_whole_scale() {
    assert_eq!(layout(640, 480, 640, 480), (0, 0, 1));
    assert_eq!(layout(1280, 960, 640, 480), (0, 0, 2));
    assert_eq!(layout(1920, 1080, 640, 480), (320, 60, 2));
    assert_eq!(layout(2560, 1440, 640, 480), (320, 0, 3));
    assert_eq!(layout(100, 100, 640, 480), (0, 0, 1));
    assert_eq!(layout(1920, 1080, 960, 540), (0, 0, 2));
    assert_eq!(layout(1921, 1081, 960, 540), (0, 0, 2));
    assert_eq!(layout(1924, 1084, 960, 540), (2, 2, 2));
}

#[test]
fn client_points_become_frame_points_without_bars() {
    for s in 1..=4 {
        let (cw, ch) = (960 * s, 540 * s);
        assert_eq!(client_to_frame(0, 0, cw, ch, 960, 540), (0, 0, true));
        assert_eq!(client_to_frame(s * 10 + s - 1, s * 20, cw, ch, 960, 540), (10, 20, true));
        assert_eq!(client_to_frame(cw - 1, ch - 1, cw, ch, 960, 540), (959, 539, true));
        assert!(!client_to_frame(cw, 0, cw, ch, 960, 540).2);
        assert_eq!(client_to_frame(-s, 0, cw, ch, 960, 540), (-1, 0, false));
    }
}

#[test]
fn client_points_become_frame_points_with_bars() {
    // 1920x1080 holds a 640x480 frame at scale 2, bars 320 left and right, 60 above and below.
    assert_eq!(client_to_frame(320, 60, 1920, 1080, 640, 480), (0, 0, true));
    assert_eq!(client_to_frame(320 + 201, 60 + 99, 1920, 1080, 640, 480), (100, 49, true));
    assert_eq!(client_to_frame(1599, 1019, 1920, 1080, 640, 480), (639, 479, true));
    assert!(!client_to_frame(319, 500, 1920, 1080, 640, 480).2);
    assert!(!client_to_frame(1600, 500, 1920, 1080, 640, 480).2);
    assert!(!client_to_frame(900, 59, 1920, 1080, 640, 480).2);
    assert!(!client_to_frame(900, 1020, 1920, 1080, 640, 480).2);
    // Scale 3 with side bars only, and scale 4 with bars on every side.
    assert_eq!(client_to_frame(320 + 3, 0, 2560, 1440, 640, 480), (1, 0, true));
    assert_eq!(client_to_frame(120 + 9, 40 + 4, 2800, 2000, 640, 480), (2, 1, true));
    // The frame chosen for an odd screen leaves a border of one pixel on the right and below.
    let (w, h, _) = frame_for(1921, 1081);
    assert_eq!(client_to_frame(1919, 1079, 1921, 1081, w, h), (959, 539, true));
    assert!(!client_to_frame(1920, 1080, 1921, 1081, w, h).2);
}

#[test]
fn mouse_messages_give_pressed_held_released_and_wheel() {
    let mut st = WindowState::new();
    st.button(0, true);
    st.button(0, true);
    assert!(st.buttons[0].pressed && st.buttons[0].down && !st.buttons[0].released);
    st.begin_poll();
    assert!(!st.buttons[0].pressed && st.buttons[0].down);
    st.button(0, false);
    assert!(st.buttons[0].released && !st.buttons[0].down);
    st.turn(60);
    assert_eq!(st.wheel, 0);
    st.turn(60);
    st.turn(-240);
    assert_eq!(st.wheel, -1);
    assert_eq!(lparam_point(0xFFFE_0005), (5, -2));
}

#[test]
fn mouse_capture_transitions_follow_the_held_buttons() {
    let mut state = WindowState::new();
    let mut dispatch = |message, point| mouse_message(&mut state, message, 0, point).unwrap().1;
    assert_eq!(dispatch(WM_LBUTTONDOWN, 0), MouseCapture::Set);
    assert_eq!(dispatch(WM_RBUTTONDOWN, 0), MouseCapture::Keep);
    assert_eq!(dispatch(WM_LBUTTONUP, 0xFFFE_FFFD_u32 as LPARAM), MouseCapture::Keep);
    assert_eq!(dispatch(WM_RBUTTONUP, 0xFFFE_FFFD_u32 as LPARAM), MouseCapture::Release);
    assert_eq!(dispatch(WM_CAPTURECHANGED, 0), MouseCapture::Keep);
    assert_eq!(state.pointer, (-3, -2));
    assert!(state.buttons.iter().all(|button| button.released && !button.down));
}

#[test]
#[ignore = "opens native windows and exercises the desktop input queue"]
fn native_mouse_capture_survives_nested_messages_and_releases_outside() {
    let first = Win32Window::open("Capture fixture", 1, false).expect("a native window");
    let second = Win32Window::open("Capture fixture peer", 1, false).expect("a second native window");
    let outside = 0xFFFE_FFFD_u32 as LPARAM;
    // SAFETY: the two handles are owned here and all messages are delivered synchronously
    // on this thread. The window state is observed only after each call returns.
    unsafe {
        SetFocus(first.hwnd);
        assert_eq!(GetFocus(), first.hwnd);
        SendMessageW(first.hwnd, WM_LBUTTONDOWN, 0, 0);
        SendMessageW(first.hwnd, WM_RBUTTONDOWN, 0, 0);
        assert_eq!(GetCapture(), first.hwnd);

        SendMessageW(first.hwnd, WM_LBUTTONUP, 0, outside);
        let mouse = first.read_mouse();
        assert!(!mouse.over && mouse.left.released && mouse.right.down);
        assert_eq!(GetCapture(), first.hwnd);
        SendMessageW(first.hwnd, WM_RBUTTONUP, 0, outside);
        assert!(GetCapture().is_null());
        assert!(first.read_mouse().right.released);

        SendMessageW(first.hwnd, WM_LBUTTONDOWN, 0, 0);
        SetCapture(second.hwnd);
        assert_eq!(GetCapture(), second.hwnd);
        assert!(!first.read_mouse().left.down);
        SendMessageW(first.hwnd, WM_CANCELMODE, 0, 0);
        assert_eq!(GetCapture(), second.hwnd);

        SendMessageW(first.hwnd, WM_LBUTTONDOWN, 0, 0);
        assert_eq!(GetCapture(), first.hwnd);
        SetFocus(second.hwnd);
        assert_eq!(GetFocus(), second.hwnd);
        assert!(GetCapture().is_null());
        assert!(!first.read_mouse().left.down);
    }
}

#[test]
fn key_map() {
    assert_eq!(map_vkey(0x26), Some(Key::Up));
    assert_eq!(map_vkey(0x28), Some(Key::Down));
    assert_eq!(map_vkey(0x25), Some(Key::Left));
    assert_eq!(map_vkey(0x27), Some(Key::Right));
    assert_eq!(map_vkey(0x57), Some(Key::WalkUp));
    assert_eq!(map_vkey(0x53), Some(Key::WalkDown));
    assert_eq!(map_vkey(0x41), Some(Key::WalkLeft));
    assert_eq!(map_vkey(0x44), Some(Key::WalkRight));
    assert_eq!(map_vkey(0x45), Some(Key::Act));
    assert_eq!(map_vkey(0x54), Some(Key::Talk));
    assert_eq!(map_vkey(0x43), Some(Key::Page(0)));
    assert_eq!(map_vkey(0x49), Some(Key::Page(1)));
    assert_eq!(map_vkey(0x50), Some(Key::Page(2)));
    assert_eq!(map_vkey(0x52), Some(Key::Page(3)));
    assert_eq!(map_vkey(0x4A), Some(Key::Page(4)));
    assert_eq!(map_vkey(0x47), Some(Key::Page(5)));
    assert_eq!(map_vkey(0x4D), Some(Key::Page(6)));
    assert_eq!(map_vkey(0x48), Some(Key::Hints));
    assert_eq!(map_vkey(0x4E), Some(Key::Minimap));
    assert_eq!(map_vkey(0x4C), Some(Key::Portraits));
    assert_eq!(map_vkey(0x09), Some(Key::Menu));
    assert_eq!(map_vkey(0x5A), Some(Key::Confirm));
    assert_eq!(map_vkey(0x58), Some(Key::Cancel));
    assert_eq!(map_vkey(0x70), Some(Key::Dev1));
    assert_eq!(map_vkey(0x10), Some(Key::Run));
    assert_eq!(map_vkey(0x0D), Some(Key::Confirm));
    assert_eq!(map_vkey(0x1B), Some(Key::Cancel));
    assert_eq!(map_vkey(0x73), Some(Key::Dev4));
    assert_eq!([0x74, 0x75, 0x76, 0x77].map(map_vkey), [Key::Dev5, Key::Dev6, Key::Dev7, Key::Dev8].map(Some));
    assert_eq!(map_vkey(0x08), Some(Key::Backspace));
    assert_eq!(map_vkey(0x2E), Some(Key::Delete));
    assert_eq!(map_vkey(0x24), Some(Key::Home));
    assert_eq!(map_vkey(0x23), Some(Key::End));
    assert_eq!(map_vkey(0x21), Some(Key::PageUp));
    assert_eq!(map_vkey(0x22), Some(Key::PageDown));
    assert_eq!(map_vkey(0x51), None);
}

#[test]
fn clipboard_text_is_utf16_to_string_with_line_breaks_as_spaces() {
    let units: Vec<u16> = "Hi 👍🏽 zażółć\r\n\tok".encode_utf16().chain([0, b'x' as u16]).collect();
    assert_eq!(clip_text(&units), "Hi 👍🏽 zażółć  ok");
    // A surrogate pair is one character; a lone surrogate is the replacement character.
    assert_eq!(clip_text(&[0xD83D, 0xDC4D]), "👍");
    assert_eq!(clip_text(&[0x61, 0xD83D, 0x62]), "a\u{FFFD}b");
    assert_eq!(clip_text(&[]), "");
    assert_eq!(clip_text(&[0x41, 0x42]), "AB");
    // A pasted line break joins no two words: CR LF, LF and CR are one space each.
    let two: Vec<u16> = "one\r\ntwo\nthree\rfour\u{1}".encode_utf16().collect();
    assert_eq!(clip_text(&two), "one two three four");
}

#[test]
fn only_the_editing_keys_and_the_arrows_repeat_when_held() {
    for vk in [0x08, 0x2E, 0x25, 0x26, 0x27, 0x28] {
        assert!(repeats(vk), "{vk:#x}");
    }
    // Enter, Escape, Tab, letters, Shift and the function keys press once.
    for vk in [0x0D, 0x1B, 0x09, 0x54, 0x57, 0x10, 0x70, 0x24, 0x23] {
        assert!(!repeats(vk), "{vk:#x}");
    }
}

#[test]
fn a_letter_with_altgr_is_a_character_and_not_a_key() {
    // AltGr is Ctrl and Alt together: AltGr+Z types "ż", it must not press Enter.
    assert!(altgr_letter(0x5A, true, true));
    assert!(altgr_letter(0x58, true, true));
    assert!(!altgr_letter(0x5A, false, false), "a plain Z is Enter's other key");
    assert!(!altgr_letter(0x5A, true, false), "Ctrl alone is a shortcut");
    assert!(!altgr_letter(0x0D, true, true), "Enter stays Enter");
}
