//! Opens a window, shows 30 frames of a moving pattern, plays a short tone, exits 0.
#[cfg(windows)]
fn main() {
    use platform::{AudioSink, Clock, Frame, InputEvent, Rgb, Window};
    use platform_win32::{Win32Audio, Win32Clock, Win32Window};

    let Some(mut win) = Win32Window::open("platform-win32 smoke", 1, false) else {
        eprintln!("could not open a window");
        std::process::exit(1);
    };
    let clock = Win32Clock::new();
    let mut audio = Win32Audio::open(22050);
    if let Some(a) = audio.as_mut() {
        let tone: Vec<i16> = (0..6615u32).map(|i| if (i / 25) % 2 == 0 { 3000 } else { -3000 }).collect();
        a.submit(&tone);
    }
    let (w, h) = win.frame_size();
    let mut frame = Frame::new(w, h);
    for (i, c) in frame.palette.iter_mut().enumerate() {
        *c = Rgb { r: i as u8, g: (i * 3) as u8, b: (255 - i) as u8 };
    }
    let mut events = Vec::new();
    for n in 0..30usize {
        events.clear();
        win.poll(&mut events);
        if events.contains(&InputEvent::Quit) {
            break;
        }
        for (i, p) in frame.pixels.iter_mut().enumerate() {
            *p = ((i % w) ^ (i / w)).wrapping_add(n * 4) as u8;
        }
        win.present(&frame);
        clock.sleep(16_000);
    }
    if let Some(a) = audio.as_ref() {
        println!("audio pending at end: {}", a.pending());
    }
}
#[cfg(not(windows))]
fn main() {}
