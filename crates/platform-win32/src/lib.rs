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

mod geometry;
use geometry::{frame_for, fine_for, layout, client_to_frame, lparam_point};
mod keymap;
#[cfg(test)]
use keymap::clip_text;
use keymap::{map_vkey, repeats, altgr_letter, read_clipboard, char_of_unit, is_held_key, for_game, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_SYSCHAR};
mod state;
use state::{WindowState, MouseCapture, mouse_message};
mod clock;
pub use clock::Win32Clock;
mod audio;
pub use audio::Win32Audio;
mod storage;
pub use storage::FileStorage;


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
        WM_KEYDOWN | WM_SYSKEYDOWN if for_game(m, w) => {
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
        WM_KEYUP | WM_SYSKEYUP if for_game(m, w) => {
            // The modifiers are read first: the state is touched once, by a call that makes no WinAPI call itself.
            let altgr = altgr_letter(w, GetKeyState(VK_CONTROL) < 0, GetKeyState(VK_MENU) < 0);
            (*ptr).key_up(w, altgr);
            0
        }
        WM_SYSCHAR if for_game(m, w) => 0, // else the window answers with a sound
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
    /// The 32-bit header of a frame that carries its colours (`Frame::rgb`).
    info32: Box<BITMAPINFO256>,
    mouse: Mouse,
    /// Window style and placement to return to; present while in the full screen.
    saved: Option<(isize, WINDOWPLACEMENT)>,
    /// The frame size wanted, from the client area as of the last `poll`.
    size: (usize, usize),
    /// The colours each way a frame pixel can be shown with, as of the same `poll`.
    fine: usize,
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
            // 32 bits a pixel, BI_RGB (zero), no colour table: the bytes are blue, green, red, unused.
            let mut info32: Box<BITMAPINFO256> = Box::new(std::mem::zeroed());
            info32.biSize = 40;
            info32.biPlanes = 1;
            info32.biBitCount = 32;
            let mut window = Win32Window { hwnd, state, info, info32, mouse: Mouse::default(), saved: None, size: (DEFAULT_W, DEFAULT_H), fine: 1 };
            if fullscreen {
                window.enter_fullscreen();
            } else {
                window.fit_to_monitor(scale);
            }
            (window.size, window.fine) = window.wanted_size();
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

    /// The frame size and `fine` for the client area now; the last ones while the area
    /// is empty (a minimised window).
    fn wanted_size(&self) -> ((usize, usize), usize) {
        let (cw, ch) = self.client_size();
        if cw <= 0 || ch <= 0 {
            return (self.size, self.fine);
        }
        let (w, h, scale) = frame_for(cw, ch);
        ((w, h), fine_for(scale))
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
        (self.size, self.fine) = self.wanted_size();
        self.mouse = self.read_mouse();
    }

    fn mouse(&self) -> Mouse {
        self.mouse
    }

    fn frame_size(&self) -> (usize, usize) {
        self.size
    }

    fn fine(&self) -> usize {
        self.fine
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
        if fw == 0 || fh == 0 {
            return;
        }
        // A frame that carries its colours is shown as 32-bit pixels, `fine` of them each way to a pixel of the
        // frame; otherwise as 8-bit indexes.
        let (sw, sh) = (fw * frame.fine.max(1), fh * frame.fine.max(1));
        let full = frame.rgb.len() == sw * sh;
        if !full && frame.pixels.len() < fw * fh {
            return;
        }
        // The size of the picture handed over, in its own pixels.
        let (sw, sh) = if full { (sw as i32, sh as i32) } else { (fw as i32, fh as i32) };
        if full {
            self.info32.biWidth = sw;
            self.info32.biHeight = -sh;
        } else {
            self.info.biWidth = fw as i32;
            self.info.biHeight = -(fh as i32);
            for (dst, c) in self.info.colors.iter_mut().zip(frame.palette.iter()) {
                *dst = (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32;
            }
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
            // SAFETY: `bits` is `sw * sh` pixels of 4 bytes (`rgb`) or of 1 byte (`pixels`, checked above to be
            // at least that long), matching the header chosen; the headers are owned boxes that live for the call.
            let (bits, info): (*const c_void, *const BITMAPINFO256) = if full {
                (frame.rgb.as_ptr() as *const c_void, &*self.info32)
            } else {
                (frame.pixels.as_ptr() as *const c_void, &*self.info)
            };
            // The window's factor is a whole multiple of `fine`, so each colour becomes a whole block.
            StretchDIBits(dc, x0, y0, iw, ih, 0, 0, sw, sh, bits, info, 0, SRCCOPY);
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


#[cfg(test)]
mod focus_tests;
#[cfg(test)]
mod letter_tests;

#[cfg(test)]
mod tests;
