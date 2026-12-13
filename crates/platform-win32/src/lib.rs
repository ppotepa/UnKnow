//! Windows adapter for the `platform` ports: window, clock, audio and file storage.
//! On other targets this crate is an empty library.
#![cfg(windows)]
#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use platform::{AudioSink, Clock, Frame, InputEvent, Key, Storage, Window, SCREEN_H, SCREEN_W};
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

fn set_user_data(h: HANDLE, v: isize) {
    unsafe {
        #[cfg(target_pointer_width = "64")]
        SetWindowLongPtrW(h, GWLP_USERDATA, v);
        #[cfg(target_pointer_width = "32")]
        SetWindowLongW(h, GWLP_USERDATA, v as i32);
    }
}

fn get_user_data(h: HANDLE) -> isize {
    unsafe {
        #[cfg(target_pointer_width = "64")]
        return GetWindowLongPtrW(h, GWLP_USERDATA);
        #[cfg(target_pointer_width = "32")]
        return GetWindowLongW(h, GWLP_USERDATA) as isize;
    }
}

/// Maps a Windows virtual-key code to a logical key.
fn map_vkey(vk: usize) -> Option<Key> {
    Some(match vk {
        0x26 | 0x57 => Key::Up,
        0x28 | 0x53 => Key::Down,
        0x25 | 0x41 => Key::Left,
        0x27 | 0x44 => Key::Right,
        0x5A | 0x0D => Key::Confirm,
        0x58 | 0x1B => Key::Cancel,
        0x09 => Key::Menu,
        0x54 => Key::Text,
        0x70 => Key::Dev1,
        0x71 => Key::Dev2,
        0x72 => Key::Dev3,
        0x73 => Key::Dev4,
        _ => return None,
    })
}

/// State reached from the window procedure through the window's user data.
struct WindowState {
    events: Vec<InputEvent>,
    high_surrogate: Option<u16>,
}

unsafe extern "system" fn wnd_proc(h: HANDLE, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let ptr = get_user_data(h) as *mut WindowState;
    if ptr.is_null() {
        return DefWindowProcW(h, m, w, l);
    }
    let st = &mut *ptr;
    match m {
        WM_CLOSE => {
            st.events.push(InputEvent::Quit);
            0
        }
        WM_ERASEBKGND => 1,
        WM_KEYDOWN => {
            // Bit 30 of lParam is set when the key was already down: a repeat.
            if (l >> 30) & 1 == 0 {
                if let Some(k) = map_vkey(w) {
                    st.events.push(InputEvent::Press(k));
                }
            }
            0
        }
        WM_KEYUP => {
            if let Some(k) = map_vkey(w) {
                st.events.push(InputEvent::Release(k));
            }
            0
        }
        WM_CHAR => {
            let unit = w as u16;
            let ch = if (0xD800..0xDC00).contains(&unit) {
                st.high_surrogate = Some(unit);
                None
            } else if (0xDC00..0xE000).contains(&unit) {
                st.high_surrogate.take().and_then(|hi| char::decode_utf16([hi, unit]).next().and_then(|r| r.ok()))
            } else {
                char::from_u32(unit as u32)
            };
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
}

impl Win32Window {
    /// Opens a resizable window whose client area is `640*scale` by `480*scale`.
    pub fn open(title: &str, scale: u32) -> Option<Self> {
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
            let mut r = RECT { left: 0, top: 0, right: SCREEN_W as i32 * scale, bottom: SCREEN_H as i32 * scale };
            AdjustWindowRect(&mut r, WS_OVERLAPPEDWINDOW_VISIBLE, 0);
            let title = wide(title);
            let hwnd = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), WS_OVERLAPPEDWINDOW_VISIBLE, 80, 60, r.right - r.left, r.bottom - r.top, null_mut(), null_mut(), inst, null_mut());
            if hwnd.is_null() {
                return None;
            }
            let state = Box::into_raw(Box::new(WindowState { events: Vec::new(), high_surrogate: None }));
            set_user_data(hwnd, state as isize);
            let mut info: Box<BITMAPINFO256> = Box::new(std::mem::zeroed());
            info.biSize = 40;
            info.biWidth = SCREEN_W as i32;
            info.biHeight = -(SCREEN_H as i32);
            info.biPlanes = 1;
            info.biBitCount = 8;
            info.biClrUsed = 256;
            Some(Win32Window { hwnd, state, info })
        }
    }
}

impl Window for Win32Window {
    fn poll(&mut self, events: &mut Vec<InputEvent>) {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, 1) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            events.append(&mut (*self.state).events);
        }
    }

    fn present(&mut self, frame: &Frame) {
        if frame.pixels.len() < SCREEN_W * SCREEN_H {
            return;
        }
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
            let factor = (cw / SCREEN_W as i32).min(ch / SCREEN_H as i32).max(1);
            let (iw, ih) = (SCREEN_W as i32 * factor, SCREEN_H as i32 * factor);
            let (x0, y0) = (((cw - iw) / 2).max(0), ((ch - ih) / 2).max(0));
            // Black around the image.
            PatBlt(dc, 0, 0, cw, y0, BLACKNESS);
            PatBlt(dc, 0, y0 + ih, cw, (ch - y0 - ih).max(0), BLACKNESS);
            PatBlt(dc, 0, y0, x0, ih, BLACKNESS);
            PatBlt(dc, x0 + iw, y0, (cw - x0 - iw).max(0), ih, BLACKNESS);
            StretchDIBits(dc, x0, y0, iw, ih, 0, 0, SCREEN_W as i32, SCREEN_H as i32, frame.pixels.as_ptr() as *const c_void, &*self.info, 0, SRCCOPY);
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
    fn key_map() {
        assert_eq!(map_vkey(0x57), Some(Key::Up));
        assert_eq!(map_vkey(0x25), Some(Key::Left));
        assert_eq!(map_vkey(0x0D), Some(Key::Confirm));
        assert_eq!(map_vkey(0x1B), Some(Key::Cancel));
        assert_eq!(map_vkey(0x73), Some(Key::Dev4));
        assert_eq!(map_vkey(0x51), None);
    }
}
