//! Size probe. It touches every platform surface the game needs, so the release
//! binary's size is a floor for the real game:
//! a Win32 window, a 640x480 palette-indexed framebuffer shown with StretchDIBits,
//! waveOut audio with a synthesized tone, keyboard input, a worker thread with a
//! channel, a child process, a loopback TCP client, and the std collections and
//! formatting the simulation will use.
//!
//! `size-probe --frames N` exits after N frames with code 0 (used by the measurement script).
#![windows_subsystem = "windows"]
#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]

use std::collections::{BTreeMap, BinaryHeap};
use std::ffi::c_void;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

type HANDLE = *mut c_void;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;

#[repr(C)]
struct WNDCLASSEXW {
    cbSize: u32, style: u32,
    lpfnWndProc: Option<unsafe extern "system" fn(HANDLE, u32, WPARAM, LPARAM) -> LRESULT>,
    cbClsExtra: i32, cbWndExtra: i32,
    hInstance: HANDLE, hIcon: HANDLE, hCursor: HANDLE, hbrBackground: HANDLE,
    lpszMenuName: *const u16, lpszClassName: *const u16, hIconSm: HANDLE,
}
#[repr(C)]
struct MSG { hwnd: HANDLE, message: u32, wParam: WPARAM, lParam: LPARAM, time: u32, pt: [i32; 2] }
#[repr(C)]
struct RECT { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
struct BITMAPINFO256 {
    biSize: u32, biWidth: i32, biHeight: i32, biPlanes: u16, biBitCount: u16, biCompression: u32,
    biSizeImage: u32, biXPelsPerMeter: i32, biYPelsPerMeter: i32, biClrUsed: u32, biClrImportant: u32,
    colors: [u32; 256],
}
#[repr(C)]
struct WAVEFORMATEX { wFormatTag: u16, nChannels: u16, nSamplesPerSec: u32, nAvgBytesPerSec: u32, nBlockAlign: u16, wBitsPerSample: u16, cbSize: u16 }
#[repr(C)]
struct WAVEHDR { lpData: *mut u8, dwBufferLength: u32, dwBytesRecorded: u32, dwUser: usize, dwFlags: u32, dwLoops: u32, lpNext: *mut WAVEHDR, reserved: usize }

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(c: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: HANDLE, menu: HANDLE, inst: HANDLE, param: *mut c_void) -> HANDLE;
    fn DefWindowProcW(h: HANDLE, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    fn PeekMessageW(m: *mut MSG, h: HANDLE, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(m: *const MSG) -> i32;
    fn DispatchMessageW(m: *const MSG) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn GetDC(h: HANDLE) -> HANDLE;
    fn GetClientRect(h: HANDLE, r: *mut RECT) -> i32;
    fn AdjustWindowRect(r: *mut RECT, style: u32, menu: i32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn StretchDIBits(dc: HANDLE, xd: i32, yd: i32, wd: i32, hd: i32, xs: i32, ys: i32, ws: i32, hs: i32, bits: *const c_void, info: *const BITMAPINFO256, usage: u32, rop: u32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HANDLE;
}
#[link(name = "winmm")]
extern "system" {
    fn waveOutOpen(out: *mut HANDLE, dev: u32, fmt: *const WAVEFORMATEX, cb: usize, inst: usize, flags: u32) -> u32;
    fn waveOutPrepareHeader(h: HANDLE, hdr: *mut WAVEHDR, size: u32) -> u32;
    fn waveOutWrite(h: HANDLE, hdr: *mut WAVEHDR, size: u32) -> u32;
}

const W: usize = 640;
const H: usize = 480;
static mut QUIT: bool = false;
static mut LAST_KEY: usize = 0;

unsafe extern "system" fn wnd_proc(h: HANDLE, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        0x0002 => { QUIT = true; PostQuitMessage(0); 0 }      // WM_DESTROY
        0x0100 => { LAST_KEY = w; if w == 0x1B { QUIT = true; } 0 } // WM_KEYDOWN, Esc quits
        _ => DefWindowProcW(h, m, w, l),
    }
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

/// The LLM adapter surface: a worker thread that runs a child process and a loopback HTTP request.
fn worker(tx: mpsc::Sender<String>) {
    std::thread::spawn(move || {
        let child = Command::new("cmd").args(["/c", "echo", "voice"]).stdin(Stdio::null()).stdout(Stdio::piped()).spawn();
        let said = child.and_then(|c| c.wait_with_output()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
        let mut http = String::new();
        if let Ok(mut s) = TcpStream::connect_timeout(&"127.0.0.1:9".parse().unwrap(), Duration::from_millis(50)) {
            let _ = s.write_all(b"GET /health HTTP/1.0\r\n\r\n");
            let _ = s.read_to_string(&mut http);
        }
        let _ = tx.send(format!("{said}|{}", http.len()));
    });
}

fn main() {
    let frames: Option<u32> = std::env::args().skip_while(|a| a != "--frames").nth(1).and_then(|n| n.parse().ok());

    // What the simulation will lean on: an event queue, ordered maps, formatting.
    let mut queue = BinaryHeap::new();
    let mut people = BTreeMap::new();
    for i in 0..256u64 {
        queue.push(std::cmp::Reverse((i.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40, i)));
        people.insert(i, format!("person-{i}"));
    }
    let (tx, rx) = mpsc::channel();
    worker(tx);

    unsafe {
        let inst = GetModuleHandleW(std::ptr::null());
        let class = wide("probe");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32, style: 0, lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0, cbWndExtra: 0, hInstance: inst, hIcon: std::ptr::null_mut(), hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(), lpszMenuName: std::ptr::null(), lpszClassName: class.as_ptr(), hIconSm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc);
        let style = 0x10CF_0000u32; // WS_OVERLAPPEDWINDOW | WS_VISIBLE
        let mut r = RECT { left: 0, top: 0, right: (W * 2) as i32, bottom: (H * 2) as i32 };
        AdjustWindowRect(&mut r, style, 0);
        let title = wide("size probe");
        let hwnd = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), style, 80, 60, r.right - r.left, r.bottom - r.top,
            std::ptr::null_mut(), std::ptr::null_mut(), inst, std::ptr::null_mut());
        let dc = GetDC(hwnd);

        let mut info: BITMAPINFO256 = std::mem::zeroed();
        info.biSize = 40; info.biWidth = W as i32; info.biHeight = -(H as i32); info.biPlanes = 1; info.biBitCount = 8; info.biClrUsed = 256;
        for (i, c) in info.colors.iter_mut().enumerate() { *c = ((i as u32 * 7) & 255) << 16 | ((i as u32 * 3) & 255) << 8 | (i as u32); }
        let mut fb = vec![0u8; W * H];

        // One second of a square wave at 22.05 kHz, 8-bit mono: the synth's output path.
        let fmt = WAVEFORMATEX { wFormatTag: 1, nChannels: 1, nSamplesPerSec: 22050, nAvgBytesPerSec: 22050, nBlockAlign: 1, wBitsPerSample: 8, cbSize: 0 };
        let mut tone: Vec<u8> = (0..22050u32).map(|i| if (i / 50) % 2 == 0 { 136 } else { 120 }).collect();
        let mut wave: HANDLE = std::ptr::null_mut();
        let mut hdr: WAVEHDR = std::mem::zeroed();
        if waveOutOpen(&mut wave, 0xFFFF_FFFF, &fmt, 0, 0, 0) == 0 {
            hdr.lpData = tone.as_mut_ptr(); hdr.dwBufferLength = tone.len() as u32;
            waveOutPrepareHeader(wave, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
            waveOutWrite(wave, &mut hdr, std::mem::size_of::<WAVEHDR>() as u32);
        }

        let mut msg: MSG = std::mem::zeroed();
        let mut frame = 0u32;
        let mut voice = String::new();
        while !QUIT {
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 1) != 0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
            if let Ok(v) = rx.try_recv() { voice = v; }
            let shift = frame as usize + LAST_KEY + voice.len() + queue.len() + people.len();
            for (i, p) in fb.iter_mut().enumerate() { *p = ((i % W) ^ (i / W)).wrapping_add(shift) as u8; }
            let mut cr = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetClientRect(hwnd, &mut cr);
            StretchDIBits(dc, 0, 0, cr.right, cr.bottom, 0, 0, W as i32, H as i32, fb.as_ptr() as *const c_void, &info, 0, 0x00CC_0020);
            std::thread::sleep(Duration::from_millis(16));
            frame += 1;
            if frames.is_some_and(|n| frame >= n) { break; }
        }
    }
}
