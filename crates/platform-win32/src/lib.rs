//! Windows adapter for the `platform` ports: window, clock, audio and file storage.
//! On other targets this crate is an empty library.
#![cfg(windows)]
#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use platform::{AudioSink, Button, Clock, Frame, InputEvent, Key, Mouse, Storage, Window, DEFAULT_H, DEFAULT_W};
use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

type HANDLE = *mut c_void;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;

#[repr(C)]
struct WNDCLASSEXW {
    cbSize: u32,
    style: u32,
    lpfnWndProc: Option<unsafe extern "system" fn(HANDLE, u32, WPARAM, LPARAM) -> LRESULT>,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: HANDLE,
    hIcon: HANDLE,
    hCursor: HANDLE,
    hbrBackground: HANDLE,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
    hIconSm: HANDLE,
}
#[repr(C)]
struct MSG {
    hwnd: HANDLE,
    message: u32,
    wParam: WPARAM,
    lParam: LPARAM,
    time: u32,
    pt: [i32; 2],
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct WINDOWPLACEMENT {
    length: u32,
    flags: u32,
    showCmd: u32,
    ptMinPosition: [i32; 2],
    ptMaxPosition: [i32; 2],
    rcNormalPosition: RECT,
}
#[repr(C)]
#[derive(Default)]
struct MONITORINFO {
    cbSize: u32,
    rcMonitor: RECT,
    rcWork: RECT,
    dwFlags: u32,
}
#[repr(C)]
struct TRACKMOUSEEVENT {
    cbSize: u32,
    dwFlags: u32,
    hwndTrack: HANDLE,
    dwHoverTime: u32,
}
#[repr(C)]
struct BITMAPINFO256 {
    biSize: u32,
    biWidth: i32,
    biHeight: i32,
    biPlanes: u16,
    biBitCount: u16,
    biCompression: u32,
    biSizeImage: u32,
    biXPelsPerMeter: i32,
    biYPelsPerMeter: i32,
    biClrUsed: u32,
    biClrImportant: u32,
    colors: [u32; 256],
}
#[repr(C)]
struct WAVEFORMATEX {
    wFormatTag: u16,
    nChannels: u16,
    nSamplesPerSec: u32,
    nAvgBytesPerSec: u32,
    nBlockAlign: u16,
    wBitsPerSample: u16,
    cbSize: u16,
}
#[repr(C)]
struct WAVEHDR {
    lpData: *mut u8,
    dwBufferLength: u32,
    dwBytesRecorded: u32,
    dwUser: usize,
    dwFlags: u32,
    dwLoops: u32,
    lpNext: *mut WAVEHDR,
    reserved: usize,
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(c: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: HANDLE, menu: HANDLE, inst: HANDLE, param: *mut c_void) -> HANDLE;
    fn DestroyWindow(h: HANDLE) -> i32;
    fn DefWindowProcW(h: HANDLE, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    fn PeekMessageW(m: *mut MSG, h: HANDLE, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(m: *const MSG) -> i32;
    fn DispatchMessageW(m: *const MSG) -> LRESULT;
    fn GetDC(h: HANDLE) -> HANDLE;
    fn ReleaseDC(h: HANDLE, dc: HANDLE) -> i32;
    fn GetClientRect(h: HANDLE, r: *mut RECT) -> i32;
    fn AdjustWindowRect(r: *mut RECT, style: u32, menu: i32) -> i32;
    fn SetCapture(h: HANDLE) -> HANDLE;
    fn GetCapture() -> HANDLE;
    fn ReleaseCapture() -> i32;
    #[cfg(test)]
    fn SendMessageW(h: HANDLE, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    #[cfg(test)]
    fn SetFocus(h: HANDLE) -> HANDLE;
    #[cfg(test)]
    fn GetFocus() -> HANDLE;
    fn TrackMouseEvent(t: *mut TRACKMOUSEEVENT) -> i32;
    fn OpenClipboard(h: HANDLE) -> i32;
    fn CloseClipboard() -> i32;
    fn GetClipboardData(format: u32) -> HANDLE;
    fn GetKeyState(vk: i32) -> i16;
    fn MonitorFromWindow(h: HANDLE, flags: u32) -> HANDLE;
    fn GetMonitorInfoW(m: HANDLE, info: *mut MONITORINFO) -> i32;
    fn GetWindowPlacement(h: HANDLE, p: *mut WINDOWPLACEMENT) -> i32;
    fn SetWindowPlacement(h: HANDLE, p: *const WINDOWPLACEMENT) -> i32;
    fn SetWindowPos(h: HANDLE, after: HANDLE, x: i32, y: i32, w: i32, h2: i32, flags: u32) -> i32;
    #[cfg(target_pointer_width = "64")]
    fn SetWindowLongPtrW(h: HANDLE, index: i32, v: isize) -> isize;
    #[cfg(target_pointer_width = "64")]
    fn GetWindowLongPtrW(h: HANDLE, index: i32) -> isize;
    #[cfg(target_pointer_width = "32")]
    fn SetWindowLongW(h: HANDLE, index: i32, v: i32) -> i32;
    #[cfg(target_pointer_width = "32")]
    fn GetWindowLongW(h: HANDLE, index: i32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn StretchDIBits(dc: HANDLE, xd: i32, yd: i32, wd: i32, hd: i32, xs: i32, ys: i32, ws: i32, hs: i32, bits: *const c_void, info: *const BITMAPINFO256, usage: u32, rop: u32) -> i32;
    fn PatBlt(dc: HANDLE, x: i32, y: i32, w: i32, h: i32, rop: u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HANDLE;
    fn QueryPerformanceCounter(v: *mut i64) -> i32;
    fn QueryPerformanceFrequency(v: *mut i64) -> i32;
    fn GlobalLock(h: HANDLE) -> *mut c_void;
    fn GlobalUnlock(h: HANDLE) -> i32;
    fn GlobalSize(h: HANDLE) -> usize;
}
#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(out: *mut HANDLE, dev: u32, fmt: *const WAVEFORMATEX, cb: usize, inst: usize, flags: u32) -> u32;
    fn waveOutClose(h: HANDLE) -> u32;
    fn waveOutReset(h: HANDLE) -> u32;
    fn waveOutPrepareHeader(h: HANDLE, hdr: *mut WAVEHDR, size: u32) -> u32;
    fn waveOutUnprepareHeader(h: HANDLE, hdr: *mut WAVEHDR, size: u32) -> u32;
    fn waveOutWrite(h: HANDLE, hdr: *mut WAVEHDR, size: u32) -> u32;
}

const GWLP_USERDATA: i32 = -21;
const GWL_STYLE: i32 = -16;
const WM_CAPTURECHANGED: u32 = 0x0215;
const WM_CANCELMODE: u32 = 0x001F;
const WM_KILLFOCUS: u32 = 0x0008;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_MOUSELEAVE: u32 = 0x02A3;
const TME_LEAVE: u32 = 2;
const MONITOR_DEFAULTTONEAREST: u32 = 2;
const WHEEL_STEP: i32 = 120;
const POPUP_VISIBLE: isize = 0x9000_0000;
const SWP_FRAME_ONLY: u32 = 0x0037; // no move, size, z-order or activation; redo the frame
const SWP_FULL: u32 = 0x0220; // keep the owner order, redo the frame
const SWP_SIZE_ONLY: u32 = 0x0016; // no move, z-order or activation
const VK_F11: usize = 0x7A;
const VK_V: usize = 0x56;
const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12;
const CF_UNICODETEXT: u32 = 13;
/// The most UTF-16 units taken from the clipboard (the line holds far fewer).
const MAX_PASTE_UNITS: usize = 4096;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_CLOSE: u32 = 0x0010;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_CHAR: u32 = 0x0102;
const BLACKNESS: u32 = 0x0042_0002;
const SRCCOPY: u32 = 0x00CC_0020;
const WS_OVERLAPPEDWINDOW_VISIBLE: u32 = 0x10CF_0000;
const WHDR_DONE: u32 = 1;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn set_long(h: HANDLE, index: i32, v: isize) {
    // SAFETY: plain calls with a window handle and values; a bad handle only makes them fail.
    unsafe {
        #[cfg(target_pointer_width = "64")]
        SetWindowLongPtrW(h, index, v);
        #[cfg(target_pointer_width = "32")]
        SetWindowLongW(h, index, v as i32);
    }
}

fn get_long(h: HANDLE, index: i32) -> isize {
    // SAFETY: as for `set_long`.
    unsafe {
        #[cfg(target_pointer_width = "64")]
        return GetWindowLongPtrW(h, index);
        #[cfg(target_pointer_width = "32")]
        return GetWindowLongW(h, index) as isize;
    }
}

fn set_user_data(h: HANDLE, v: isize) {
    set_long(h, GWLP_USERDATA, v);
}

fn get_user_data(h: HANDLE) -> isize {
    get_long(h, GWLP_USERDATA)
}

/// The height a whole scale is measured against: a screen this tall or less is
/// drawn at scale 1, one twice as tall at scale 2, and so on.
const BASE_H: i32 = 540;

/// The frame for a screen or client area of `cw` by `ch`: the whole scale
/// `max(1, ch / 540)`, and the area divided by it. Returns (width, height, scale).
/// What the division leaves over is a dark border.
fn frame_for(cw: i32, ch: i32) -> (usize, usize, i32) {
    let scale = (ch / BASE_H).max(1);
    ((cw / scale).max(1) as usize, (ch / scale).max(1) as usize, scale)
}

/// Where a frame of `fw` by `fh` sits in a client area of `cw` by `ch`: the left
/// and top offsets of the border, and the largest whole scale that fits (at least 1).
fn layout(cw: i32, ch: i32, fw: usize, fh: usize) -> (i32, i32, i32) {
    let (fw, fh) = (fw.max(1) as i32, fh.max(1) as i32);
    let factor = (cw / fw).min(ch / fh).max(1);
    let (iw, ih) = (fw * factor, fh * factor);
    (((cw - iw) / 2).max(0), ((ch - ih) / 2).max(0), factor)
}

/// Turns a client-area point into coordinates of a frame of `fw` by `fh`, taking
/// out the border and the scale, and says whether the point is over the frame itself.
fn client_to_frame(cx: i32, cy: i32, cw: i32, ch: i32, fw: usize, fh: usize) -> (i32, i32, bool) {
    let (x0, y0, factor) = layout(cw, ch, fw, fh);
    let (x, y) = ((cx - x0).div_euclid(factor), (cy - y0).div_euclid(factor));
    (x, y, (0..fw as i32).contains(&x) && (0..fh as i32).contains(&y))
}

/// The two signed 16-bit halves of a mouse message's `lParam`.
fn lparam_point(l: LPARAM) -> (i32, i32) {
    ((l & 0xFFFF) as u16 as i16 as i32, ((l >> 16) & 0xFFFF) as u16 as i16 as i32)
}

/// Maps a Windows virtual-key code to a logical key.
fn map_vkey(vk: usize) -> Option<Key> {
    Some(match vk {
        0x26 => Key::Up,
        0x28 => Key::Down,
        0x25 => Key::Left,
        0x27 => Key::Right,
        0x57 => Key::WalkUp,
        0x53 => Key::WalkDown,
        0x41 => Key::WalkLeft,
        0x44 => Key::WalkRight,
        0x45 => Key::Act,
        0x54 => Key::Talk,
        0x43 => Key::Page(0),
        0x49 => Key::Page(1),
        0x50 => Key::Page(2),
        0x52 => Key::Page(3),
        0x4A => Key::Page(4),
        0x47 => Key::Page(5),
        0x4D => Key::Page(6),
        0x48 => Key::Hints,
        0x56 => Key::Fold,
        0x5A | 0x0D => Key::Confirm,
        0x58 | 0x1B => Key::Cancel,
        0x09 => Key::Menu,
        0x70 => Key::Dev1,
        0x71 => Key::Dev2,
        0x72 => Key::Dev3,
        0x73 => Key::Dev4,
        0x10 => Key::Run,
        0x08 => Key::Backspace,
        0x2E => Key::Delete,
        0x24 => Key::Home,
        0x23 => Key::End,
        0x21 => Key::PageUp,
        0x22 => Key::PageDown,
        _ => return None,
    })
}

/// Whether holding the key `vk` sends it again, as the window's key repeat does: the keys of
/// the line editor (Backspace, Delete) and the arrows.
fn repeats(vk: usize) -> bool {
    matches!(vk, 0x08 | 0x2E | 0x25..=0x28)
}

/// Whether a press of `vk` is a letter typed with AltGr (Ctrl and Alt down together, as the
/// Windows layouts with an AltGr key report it), as the Polish layout types "ż" with AltGr and
/// Z. It is a character, which `WM_CHAR` delivers, and not the key Z, which means Enter.
fn altgr_letter(vk: usize, ctrl: bool, alt: bool) -> bool {
    ctrl && alt && (0x41..=0x5A).contains(&vk)
}

/// The text of a clipboard block of UTF-16 units: read up to the first zero unit, invalid
/// pairs become U+FFFD, each line break (a CR LF pair too) or tab is one space, and other
/// control characters are dropped. The block is not trusted to end in a zero, so the units
/// given are all that is read.
fn clip_text(units: &[u16]) -> String {
    let end = units.iter().position(|&u| u == 0).unwrap_or(units.len());
    let mut out = String::new();
    let mut cs = char::decode_utf16(units[..end].iter().copied()).map(|r| r.unwrap_or('\u{FFFD}')).peekable();
    while let Some(c) = cs.next() {
        match c {
            '\r' if cs.peek() == Some(&'\n') => {}
            '\r' | '\n' | '\t' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// The text on the clipboard, or none when it holds none or cannot be opened.
fn read_clipboard(h: HANDLE) -> Option<String> {
    // SAFETY: plain calls with our window handle. The handle `GetClipboardData` gives is
    // owned by the clipboard: it is locked only while the clipboard is open and unlocked
    // before it is closed. The block is read as at most `GlobalSize` bytes of u16 and
    // copied out before the unlock, so no reference outlives the lock.
    unsafe {
        if OpenClipboard(h) == 0 {
            return None;
        }
        let mut out = None;
        let mem = GetClipboardData(CF_UNICODETEXT);
        if !mem.is_null() {
            let p = GlobalLock(mem) as *const u16;
            if !p.is_null() {
                let units = (GlobalSize(mem) / 2).min(MAX_PASTE_UNITS);
                out = Some(clip_text(std::slice::from_raw_parts(p, units)));
                GlobalUnlock(mem);
            }
        }
        CloseClipboard();
        out.filter(|s| !s.is_empty())
    }
}

/// The character one `WM_CHAR` unit completes, given the high surrogate that waits (if any). The next unit always settles
/// the one before it: a high surrogate followed by anything but its low half is dropped (the text is typed, so a broken
/// unit is skipped, not replaced as `clip_text` replaces it in a paste), a low surrogate with no high one waiting is
/// dropped, and a unit of the BMP never pairs with a half that came before it.
fn char_of_unit(pending: &mut Option<u16>, unit: u16) -> Option<char> {
    if (0xD800..0xDC00).contains(&unit) {
        // a second high surrogate: the first one was never completed
        *pending = Some(unit);
        None
    } else if (0xDC00..0xE000).contains(&unit) {
        let high = pending.take()?;
        char::decode_utf16([high, unit]).next().and_then(|r| r.ok())
    } else {
        *pending = None;
        char::from_u32(unit as u32)
    }
}

/// The keys of the game that are held while they are down (walking and running): each must be let go once the window can
/// no longer hear the key come up.
fn is_held_key(k: Key) -> bool {
    matches!(k, Key::WalkUp | Key::WalkDown | Key::WalkLeft | Key::WalkRight | Key::Run)
}

/// State reached from the window procedure through the window's user data.
struct WindowState {
    events: Vec<InputEvent>,
    high_surrogate: Option<u16>,
    /// The held keys (see [`is_held_key`]) whose press was delivered and whose release was not, in the order pressed.
    held: Vec<Key>,
    /// Pointer in client coordinates, and whether it is inside the window.
    pointer: (i32, i32),
    inside: bool,
    /// Left and right buttons.
    buttons: [Button; 2],
    /// Wheel movement since the last poll, and the part of a step not yet counted.
    wheel: i32,
    wheel_rest: i32,
}

impl WindowState {
    fn new() -> Self {
        WindowState { events: Vec::new(), high_surrogate: None, held: Vec::new(), pointer: (0, 0), inside: false, buttons: [Button::default(); 2], wheel: 0, wheel_rest: 0 }
    }

    /// Delivers a press of a key, and notes a held key as down.
    fn press(&mut self, k: Key) {
        if is_held_key(k) && !self.held.contains(&k) {
            self.held.push(k);
        }
        self.events.push(InputEvent::Press(k));
    }

    /// Delivers the press of the virtual key `vk`: as a letter for Z, X and T (see [`InputEvent::PressLetter`]), else as the
    /// logical key it maps to; none for a key the game does not use.
    fn press_vk(&mut self, vk: usize) {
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
    fn release(&mut self, k: Key) {
        self.held.retain(|&h| h != k);
        self.events.push(InputEvent::Release(k));
    }

    /// The window lost the keyboard focus: the releases the window will not hear are delivered, once, for the held keys
    /// that were pressed, and the half of a character that waited is forgotten. Taking the mouse (capture) does not call this.
    fn lose_focus(&mut self) {
        self.high_surrogate = None;
        for k in std::mem::take(&mut self.held) {
            self.events.push(InputEvent::Release(k));
        }
    }

    /// Forgets what happened since the last poll; held buttons stay held.
    fn begin_poll(&mut self) {
        for b in self.buttons.iter_mut() {
            b.pressed = false;
            b.released = false;
        }
        self.wheel = 0;
    }

    /// Records a button going down or up; `which` is 0 for left, 1 for right.
    fn button(&mut self, which: usize, down: bool) {
        let b = &mut self.buttons[which];
        if down && !b.down {
            b.pressed = true;
        }
        if !down && b.down {
            b.released = true;
        }
        b.down = down;
    }

    fn any_down(&self) -> bool {
        self.buttons.iter().any(|b| b.down)
    }

    /// Adds a wheel delta (120 per step) and keeps the remainder of a step.
    fn turn(&mut self, delta: i32) {
        let total = self.wheel_rest + delta;
        self.wheel += total / WHEEL_STEP;
        self.wheel_rest = total % WHEEL_STEP;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MouseCapture {
    Keep,
    Set,
    Release,
}

/// Updates the mouse state and returns any Win32 work to perform afterwards.
fn mouse_message(st: &mut WindowState, m: u32, w: WPARAM, l: LPARAM) -> Option<(bool, MouseCapture)> {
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

unsafe extern "system" fn wnd_proc(h: HANDLE, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let ptr = get_user_data(h) as *mut WindowState;
    if ptr.is_null() {
        return DefWindowProcW(h, m, w, l);
    }
    if let Some((track_leave, capture)) = mouse_message(&mut *ptr, m, w, l) {
        // Capture changes can reenter this callback. The state borrow ended above.
        if track_leave {
            let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
            TrackMouseEvent(&mut t);
        }
        match capture {
            MouseCapture::Keep => {}
            MouseCapture::Set => { SetCapture(h); }
            MouseCapture::Release if GetCapture() == h => { ReleaseCapture(); }
            MouseCapture::Release => {}
        }
        return 0;
    }
    match m {
        WM_CLOSE => {
            (*ptr).events.push(InputEvent::Quit);
            0
        }
        WM_ERASEBKGND => 1,
        WM_KEYDOWN => {
            // AltGr and a letter is a character (`WM_CHAR`), not a key of the game.
            if altgr_letter(w, GetKeyState(VK_CONTROL) < 0, GetKeyState(VK_MENU) < 0) {
                return 0;
            }
            // Bit 30 of lParam is set when the key was already down: a repeat. Only the keys of
            // the line editor and the arrows repeat; the rest are pressed once.
            if (l >> 30) & 1 != 0 {
                if repeats(w) {
                    if let Some(k) = map_vkey(w) {
                        (*ptr).events.push(InputEvent::Press(k));
                    }
                }
            } else if w == VK_F11 {
                (*ptr).events.push(InputEvent::ToggleFullscreen);
            } else if w == VK_V && GetKeyState(VK_CONTROL) < 0 {
                if let Some(text) = read_clipboard(h) {
                    (*ptr).events.push(InputEvent::Paste(text));
                }
            } else {
                (*ptr).press_vk(w);
            }
            0
        }
        WM_KEYUP => {
            if altgr_letter(w, GetKeyState(VK_CONTROL) < 0, GetKeyState(VK_MENU) < 0) {
                return 0;
            }
            if let Some(k) = map_vkey(w) {
                (*ptr).release(k);
            }
            0
        }
        WM_CHAR => {
            let st = &mut *ptr;
            let ch = char_of_unit(&mut st.high_surrogate, w as u16);
            if let Some(c) = ch {
                if !c.is_control() {
                    st.events.push(InputEvent::Char(c));
                }
            }
            0
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}

/// A Win32 window that shows palette frames and reports input.
pub struct Win32Window {
    hwnd: HANDLE,
    state: *mut WindowState,
    info: Box<BITMAPINFO256>,
    mouse: Mouse,
    /// Window style and placement to return to; present while in the full screen.
    saved: Option<(isize, WINDOWPLACEMENT)>,
    /// The frame size wanted, from the client area as of the last `poll`.
    size: (usize, usize),
}

impl Win32Window {
    /// Opens the game's window: over the whole of its monitor when `fullscreen`,
    /// otherwise a resizable window whose client area is the default frame times
    /// `scale`, made smaller by whole steps until it fits the monitor's work area.
    pub fn open(title: &str, scale: u32, fullscreen: bool) -> Option<Self> {
        let scale = scale.max(1) as i32;
        unsafe {
            let inst = GetModuleHandleW(null());
            let class = wide("uknown_win32_window");
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: 0,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: inst,
                hIcon: null_mut(),
                hCursor: null_mut(),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: class.as_ptr(),
                hIconSm: null_mut(),
            };
            RegisterClassExW(&wc); // fails harmlessly when the class already exists
            let mut r = RECT { left: 0, top: 0, right: DEFAULT_W as i32 * scale, bottom: DEFAULT_H as i32 * scale };
            AdjustWindowRect(&mut r, WS_OVERLAPPEDWINDOW_VISIBLE, 0);
            let title = wide(title);
            let hwnd = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), WS_OVERLAPPEDWINDOW_VISIBLE, 80, 60, r.right - r.left, r.bottom - r.top, null_mut(), null_mut(), inst, null_mut());
            if hwnd.is_null() {
                return None;
            }
            let state = Box::into_raw(Box::new(WindowState::new()));
            set_user_data(hwnd, state as isize);
            let mut info: Box<BITMAPINFO256> = Box::new(std::mem::zeroed());
            info.biSize = 40;
            info.biPlanes = 1;
            info.biBitCount = 8;
            info.biClrUsed = 256;
            let mut window = Win32Window { hwnd, state, info, mouse: Mouse::default(), saved: None, size: (DEFAULT_W, DEFAULT_H) };
            if fullscreen {
                window.enter_fullscreen();
            } else {
                window.fit_to_monitor(scale);
            }
            window.size = window.wanted_size();
            Some(window)
        }
    }
}

impl Win32Window {
    /// The size of the client area.
    fn client_size(&self) -> (i32, i32) {
        let mut cr = RECT::default();
        // SAFETY: `cr` is a valid RECT for the call to fill in.
        unsafe { GetClientRect(self.hwnd, &mut cr) };
        (cr.right, cr.bottom)
    }

    /// The frame size for the client area now; the last one while the area is empty
    /// (a minimised window).
    fn wanted_size(&self) -> (usize, usize) {
        let (cw, ch) = self.client_size();
        if cw <= 0 || ch <= 0 {
            return self.size;
        }
        let (w, h, _) = frame_for(cw, ch);
        (w, h)
    }

    /// Makes a window opened at `scale` times the default frame smaller by whole
    /// steps until it fits the work area of its monitor.
    fn fit_to_monitor(&mut self, scale: i32) {
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        // SAFETY: `info` is valid and sized as the call requires; the handle is ours.
        if unsafe { GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut info) } == 0 {
            return;
        }
        let work = info.rcWork;
        let (ww, wh) = (work.right - work.left, work.bottom - work.top);
        let mut s = scale;
        loop {
            let mut r = RECT { left: 0, top: 0, right: DEFAULT_W as i32 * s, bottom: DEFAULT_H as i32 * s };
            // SAFETY: `r` is a valid RECT for the call to adjust.
            unsafe { AdjustWindowRect(&mut r, WS_OVERLAPPEDWINDOW_VISIBLE, 0) };
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            if (w <= ww && h <= wh) || s == 1 {
                if s != scale {
                    // SAFETY: a plain call with our handle; keeps the place and the order.
                    unsafe { SetWindowPos(self.hwnd, null_mut(), 0, 0, w, h, SWP_SIZE_ONLY) };
                }
                return;
            }
            s -= 1;
        }
    }

    /// Builds the mouse report from the raw state, in coordinates of the frame size wanted now.
    fn read_mouse(&self) -> Mouse {
        let (cw, ch) = self.client_size();
        // SAFETY: `state` is owned by this window and lives until `drop`; the
        // remainder of this method makes no calls into the window system.
        let st = unsafe { &*self.state };
        let (fw, fh) = self.size;
        let (x, y, in_frame) = client_to_frame(st.pointer.0, st.pointer.1, cw, ch, fw, fh);
        Mouse { x, y, over: st.inside && in_frame, left: st.buttons[0], right: st.buttons[1], wheel: st.wheel }
    }

    /// Covers the monitor the window is on with a borderless window.
    fn enter_fullscreen(&mut self) {
        let mut place = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        // SAFETY: the structs are valid and sized as the calls require; the handle is ours.
        let ok = unsafe { GetWindowPlacement(self.hwnd, &mut place) != 0 && GetMonitorInfoW(MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST), &mut info) != 0 };
        if !ok {
            return;
        }
        self.saved = Some((get_long(self.hwnd, GWL_STYLE), place));
        set_long(self.hwnd, GWL_STYLE, POPUP_VISIBLE);
        let m = info.rcMonitor;
        // SAFETY: a plain call with our handle; a null `after` means the top of the order.
        unsafe { SetWindowPos(self.hwnd, null_mut(), m.left, m.top, m.right - m.left, m.bottom - m.top, SWP_FULL) };
    }

    /// Gives the window its old border, size and place back.
    fn leave_fullscreen(&mut self) {
        let Some((style, place)) = self.saved.take() else { return };
        set_long(self.hwnd, GWL_STYLE, style);
        // SAFETY: `place` is a valid placement saved from this window.
        unsafe {
            SetWindowPlacement(self.hwnd, &place);
            SetWindowPos(self.hwnd, null_mut(), 0, 0, 0, 0, SWP_FRAME_ONLY);
        }
    }
}

impl Window for Win32Window {
    fn poll(&mut self, events: &mut Vec<InputEvent>) {
        // SAFETY: `state` was made by `open` and is freed only in `drop`; the
        // references are short and not held across the message pump.
        unsafe {
            (*self.state).begin_poll();
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, 1) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            events.append(&mut (*self.state).events);
        }
        self.size = self.wanted_size();
        self.mouse = self.read_mouse();
    }

    fn mouse(&self) -> Mouse {
        self.mouse
    }

    fn frame_size(&self) -> (usize, usize) {
        self.size
    }

    fn toggle_fullscreen(&mut self) {
        if self.saved.is_some() {
            self.leave_fullscreen();
        } else {
            self.enter_fullscreen();
        }
    }

    fn is_fullscreen(&self) -> bool {
        self.saved.is_some()
    }

    fn present(&mut self, frame: &Frame) {
        let (fw, fh) = (frame.w, frame.h);
        if fw == 0 || fh == 0 || frame.pixels.len() < fw * fh {
            return;
        }
        self.info.biWidth = fw as i32;
        self.info.biHeight = -(fh as i32);
        for (dst, c) in self.info.colors.iter_mut().zip(frame.palette.iter()) {
            *dst = (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32;
        }
        unsafe {
            let mut cr = RECT::default();
            GetClientRect(self.hwnd, &mut cr);
            let (cw, ch) = (cr.right, cr.bottom);
            if cw <= 0 || ch <= 0 {
                return;
            }
            let dc = GetDC(self.hwnd);
            if dc.is_null() {
                return;
            }
            let (x0, y0, factor) = layout(cw, ch, fw, fh);
            let (iw, ih) = (fw as i32 * factor, fh as i32 * factor);
            // Black around the image.
            PatBlt(dc, 0, 0, cw, y0, BLACKNESS);
            PatBlt(dc, 0, y0 + ih, cw, (ch - y0 - ih).max(0), BLACKNESS);
            PatBlt(dc, 0, y0, x0, ih, BLACKNESS);
            PatBlt(dc, x0 + iw, y0, (cw - x0 - iw).max(0), ih, BLACKNESS);
            StretchDIBits(dc, x0, y0, iw, ih, 0, 0, fw as i32, fh as i32, frame.pixels.as_ptr() as *const c_void, &*self.info, 0, SRCCOPY);
            ReleaseDC(self.hwnd, dc);
        }
    }
}

impl Drop for Win32Window {
    fn drop(&mut self) {
        unsafe {
            set_user_data(self.hwnd, 0);
            DestroyWindow(self.hwnd);
            drop(Box::from_raw(self.state));
        }
    }
}

/// A clock backed by the Windows performance counter.
pub struct Win32Clock {
    start: i64,
    freq: i64,
}

impl Win32Clock {
    /// Creates a clock that reads zero now.
    pub fn new() -> Self {
        let (mut start, mut freq) = (0i64, 1i64);
        unsafe {
            QueryPerformanceFrequency(&mut freq);
            QueryPerformanceCounter(&mut start);
        }
        Win32Clock { start, freq: freq.max(1) }
    }
}

impl Default for Win32Clock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for Win32Clock {
    fn micros(&self) -> u64 {
        let mut now = 0i64;
        unsafe { QueryPerformanceCounter(&mut now) };
        let ticks = (now - self.start).max(0) as u128;
        (ticks * 1_000_000 / self.freq as u128) as u64
    }

    fn sleep(&self, micros: u64) {
        let target = self.micros() + micros;
        std::thread::sleep(std::time::Duration::from_micros(micros));
        // Sleep may wake early on a coarse timer; finish the wait by yielding.
        while self.micros() < target {
            std::thread::yield_now();
        }
    }
}

const RING: usize = 8;

struct Slot {
    hdr: Box<WAVEHDR>,
    data: Vec<i16>,
    queued: bool,
}

/// Mono 16-bit audio output through `waveOut`.
pub struct Win32Audio {
    wave: HANDLE,
    rate: u32,
    slots: Vec<Slot>,
}

const HDR_SIZE: u32 = std::mem::size_of::<WAVEHDR>() as u32;

impl Win32Audio {
    /// Opens the default output device at `rate` samples per second.
    pub fn open(rate: u32) -> Option<Self> {
        let fmt = WAVEFORMATEX { wFormatTag: 1, nChannels: 1, nSamplesPerSec: rate, nAvgBytesPerSec: rate * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
        let mut wave: HANDLE = null_mut();
        let rc = unsafe { waveOutOpen(&mut wave, 0xFFFF_FFFF, &fmt, 0, 0, 0) };
        if rc != 0 || wave.is_null() {
            return None;
        }
        let slots = (0..RING).map(|_| Slot { hdr: Box::new(unsafe { std::mem::zeroed() }), data: Vec::new(), queued: false }).collect();
        Some(Win32Audio { wave, rate, slots })
    }

    /// Releases the slot's header if the device has finished playing it.
    fn reap(wave: HANDLE, s: &mut Slot) {
        if s.queued && unsafe { std::ptr::read_volatile(&s.hdr.dwFlags) } & WHDR_DONE != 0 {
            unsafe { waveOutUnprepareHeader(wave, &mut *s.hdr, HDR_SIZE) };
            s.queued = false;
        }
    }
}

impl AudioSink for Win32Audio {
    fn rate(&self) -> u32 {
        self.rate
    }

    fn pending(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| s.queued && unsafe { std::ptr::read_volatile(&s.hdr.dwFlags) } & WHDR_DONE == 0)
            .map(|s| s.data.len())
            .sum()
    }

    fn submit(&mut self, samples: &[i16]) {
        if samples.is_empty() {
            return;
        }
        let wave = self.wave;
        for s in self.slots.iter_mut() {
            Self::reap(wave, s);
        }
        let Some(s) = self.slots.iter_mut().find(|s| !s.queued) else { return };
        s.data.clear();
        s.data.extend_from_slice(samples);
        *s.hdr = unsafe { std::mem::zeroed() };
        s.hdr.lpData = s.data.as_mut_ptr() as *mut u8;
        s.hdr.dwBufferLength = (s.data.len() * 2) as u32;
        unsafe {
            if waveOutPrepareHeader(wave, &mut *s.hdr, HDR_SIZE) != 0 {
                return;
            }
            if waveOutWrite(wave, &mut *s.hdr, HDR_SIZE) != 0 {
                waveOutUnprepareHeader(wave, &mut *s.hdr, HDR_SIZE);
                return;
            }
        }
        s.queued = true;
    }
}

impl Drop for Win32Audio {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.wave);
            for s in self.slots.iter_mut() {
                if s.queued {
                    waveOutUnprepareHeader(self.wave, &mut *s.hdr, HDR_SIZE);
                    s.queued = false;
                }
            }
            waveOutClose(self.wave);
        }
    }
}

/// Named blobs stored as files in one folder.
pub struct FileStorage {
    dir: PathBuf,
}

impl FileStorage {
    /// Creates a storage that keeps its files in `dir` (made on first save).
    pub fn new(dir: &str) -> Self {
        FileStorage { dir: PathBuf::from(dir) }
    }

    fn path(&self, name: &str) -> Option<PathBuf> {
        let bad = name.is_empty() || name.contains("..") || name.contains(['/', '\\', ':']);
        if bad {
            None
        } else {
            Some(self.dir.join(name))
        }
    }
}

impl Storage for FileStorage {
    fn load(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.path(name)?).ok()
    }

    fn save(&mut self, name: &str, bytes: &[u8]) -> bool {
        let Some(p) = self.path(name) else { return false };
        std::fs::create_dir_all(&self.dir).is_ok() && std::fs::write(p, bytes).is_ok()
    }
}

#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod letter_tests;

#[cfg(test)]
mod tests {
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
        assert_eq!(map_vkey(0x09), Some(Key::Menu));
        assert_eq!(map_vkey(0x5A), Some(Key::Confirm));
        assert_eq!(map_vkey(0x58), Some(Key::Cancel));
        assert_eq!(map_vkey(0x70), Some(Key::Dev1));
        assert_eq!(map_vkey(0x10), Some(Key::Run));
        assert_eq!(map_vkey(0x0D), Some(Key::Confirm));
        assert_eq!(map_vkey(0x1B), Some(Key::Cancel));
        assert_eq!(map_vkey(0x73), Some(Key::Dev4));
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
}
