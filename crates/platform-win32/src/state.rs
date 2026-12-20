//! The state the window procedure reaches through the window's user data, and the mouse messages that change it.

use super::*;

/// State reached from the window procedure through the window's user data.
pub(super) struct WindowState {
    pub(super) events: Vec<InputEvent>,
    pub(super) high_surrogate: Option<u16>,
    /// The held keys (see [`is_held_key`]) whose press was delivered and whose release was not, in the order pressed.
    pub(super) held: Vec<Key>,
    /// Pointer in client coordinates, and whether it is inside the window.
    pub(super) pointer: (i32, i32),
    pub(super) inside: bool,
    /// Left and right buttons.
    pub(super) buttons: [Button; 2],
    /// Wheel movement since the last poll, and the part of a step not yet counted.
    pub(super) wheel: i32,
    pub(super) wheel_rest: i32,
}

impl WindowState {
    pub(super) fn new() -> Self {
        WindowState { events: Vec::new(), high_surrogate: None, held: Vec::new(), pointer: (0, 0), inside: false, buttons: [Button::default(); 2], wheel: 0, wheel_rest: 0 }
    }

    /// Delivers a press of a key, and notes a held key as down.
    pub(super) fn press(&mut self, k: Key) {
        if is_held_key(k) && !self.held.contains(&k) {
            self.held.push(k);
        }
        self.events.push(InputEvent::Press(k));
    }

    /// Delivers the press of the virtual key `vk`: as a letter for Z, X and T (see [`InputEvent::PressLetter`]), else as the
    /// logical key it maps to; none for a key the game does not use.
    pub(super) fn press_vk(&mut self, vk: usize) {
        match vk {
            0x5A => self.events.push(InputEvent::PressLetter(Key::Confirm, 'z')),
            0x58 => self.events.push(InputEvent::PressLetter(Key::Cancel, 'x')),
            0x54 => self.events.push(InputEvent::PressLetter(Key::Talk, 't')),
            _ => {
                if let Some(k) = map_vkey(vk) {
                    self.press(k);
                }
            }
        }
    }

    /// Delivers a release of a key and notes it as up.
    pub(super) fn release(&mut self, k: Key) {
        self.held.retain(|&h| h != k);
        self.events.push(InputEvent::Release(k));
    }

    /// The key `vk` came up. A held key (walking, running) is released exactly when its press was delivered and is
    /// still held, whatever the modifiers are now: Ctrl and Alt may have gone down since (AltGr), and the focus may have
    /// been lost since, which released it already. `altgr` is whether the key-up is of a letter typed with AltGr; that is
    /// a character and never a key, so for a key that is not held it is ignored, as it always was.
    pub(super) fn key_up(&mut self, vk: usize, altgr: bool) {
        let Some(k) = map_vkey(vk) else { return };
        if is_held_key(k) {
            if self.held.contains(&k) {
                self.release(k);
            }
        } else if !altgr {
            self.release(k);
        }
    }

    /// The window lost the keyboard focus: the releases the window will not hear are delivered, once, for the held keys
    /// that were pressed, and the half of a character that waited is forgotten. Taking the mouse (capture) does not call this.
    pub(super) fn lose_focus(&mut self) {
        self.high_surrogate = None;
        for k in std::mem::take(&mut self.held) {
            self.events.push(InputEvent::Release(k));
        }
    }

    /// Forgets what happened since the last poll; held buttons stay held.
    pub(super) fn begin_poll(&mut self) {
        for b in self.buttons.iter_mut() {
            b.pressed = false;
            b.released = false;
        }
        self.wheel = 0;
    }

    /// Records a button going down or up; `which` is 0 for left, 1 for right.
    pub(super) fn button(&mut self, which: usize, down: bool) {
        let b = &mut self.buttons[which];
        if down && !b.down {
            b.pressed = true;
        }
        if !down && b.down {
            b.released = true;
        }
        b.down = down;
    }

    pub(super) fn any_down(&self) -> bool {
        self.buttons.iter().any(|b| b.down)
    }

    /// Adds a wheel delta (120 per step) and keeps the remainder of a step.
    pub(super) fn turn(&mut self, delta: i32) {
        let total = self.wheel_rest + delta;
        self.wheel += total / WHEEL_STEP;
        self.wheel_rest = total % WHEEL_STEP;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MouseCapture {
    Keep,
    Set,
    Release,
}

/// Updates the mouse state and returns any Win32 work to perform afterwards.
pub(super) fn mouse_message(st: &mut WindowState, m: u32, w: WPARAM, l: LPARAM) -> Option<(bool, MouseCapture)> {
    let mut track_leave = false;
    let mut capture = MouseCapture::Keep;
    match m {
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP => {
            st.pointer = lparam_point(l);
            if !st.inside {
                st.inside = true;
                track_leave = true;
            }
            let change = match m {
                WM_LBUTTONDOWN => Some((0, true)),
                WM_LBUTTONUP => Some((0, false)),
                WM_RBUTTONDOWN => Some((1, true)),
                WM_RBUTTONUP => Some((1, false)),
                _ => None,
            };
            if let Some((which, down)) = change {
                let was_held = st.any_down();
                st.button(which, down);
                // Capture keeps the button messages coming when the pointer leaves the window.
                if down && !was_held {
                    capture = MouseCapture::Set;
                } else if was_held && !st.any_down() {
                    capture = MouseCapture::Release;
                }
            }
        }
        WM_MOUSEWHEEL => st.turn(((w >> 16) as u16 as i16) as i32),
        WM_MOUSELEAVE => st.inside = false,
        WM_CAPTURECHANGED | WM_CANCELMODE | WM_KILLFOCUS => {
            // Capture was taken away: treat held buttons as let go.
            st.button(0, false);
            st.button(1, false);
            if m != WM_CAPTURECHANGED {
                capture = MouseCapture::Release;
            }
            if m == WM_KILLFOCUS {
                st.lose_focus();
            }
        }
        _ => return None,
    }
    Some((track_leave, capture))
}
