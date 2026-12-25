//! Keys and text from the window messages: virtual keys, repeats, the clipboard and the characters.

use super::*;

/// Maps a Windows virtual-key code to a logical key.
pub(super) fn map_vkey(vk: usize) -> Option<Key> {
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
        0x4E => Key::Minimap,
        0x4C => Key::Portraits,
        0x5A | 0x0D => Key::Confirm,
        0x58 | 0x1B => Key::Cancel,
        0x09 => Key::Menu,
        0x70 => Key::Dev1,
        0x71 => Key::Dev2,
        0x72 => Key::Dev3,
        0x73 => Key::Dev4,
        0x74 => Key::Dev5,
        0x75 => Key::Dev6,
        0x76 => Key::Dev7,
        0x77 => Key::Dev8,
        0x10 => Key::Run,
        0x12 => Key::Turn,
        0x08 => Key::Backspace,
        0x2E => Key::Delete,
        0x24 => Key::Home,
        0x23 => Key::End,
        0x21 => Key::PageUp,
        0x22 => Key::PageDown,
        _ => return None,
    })
}

/// While Alt is down the window is told of keys and characters by messages of their own.
pub(super) const WM_SYSKEYDOWN: u32 = 0x0104;
pub(super) const WM_SYSKEYUP: u32 = 0x0105;
pub(super) const WM_SYSCHAR: u32 = 0x0106;

/// Whether a message of a key is for the game: all but those that the system answers itself (F10, and with Alt the space
/// bar for the window's menu and F4 to close it). Alt itself comes by the messages of its own; by the others it is a
/// part of AltGr.
pub(super) fn for_game(m: u32, vk: usize) -> bool {
    match m {
        WM_SYSKEYDOWN | WM_SYSKEYUP | WM_SYSCHAR => !matches!(vk, 0x20 | 0x73 | 0x79),
        WM_KEYDOWN => vk != VK_MENU as usize,
        _ => true,
    }
}

/// Whether holding the key `vk` sends it again, as the window's key repeat does: the keys of
/// the line editor (Backspace, Delete) and the arrows.
pub(super) fn repeats(vk: usize) -> bool {
    matches!(vk, 0x08 | 0x2E | 0x25..=0x28)
}

/// Whether a press of `vk` is a letter typed with AltGr (Ctrl and Alt down together, as the
/// Windows layouts with an AltGr key report it), as the Polish layout types "ż" with AltGr and
/// Z. It is a character, which `WM_CHAR` delivers, and not the key Z, which means Enter.
pub(super) fn altgr_letter(vk: usize, ctrl: bool, alt: bool) -> bool {
    ctrl && alt && (0x41..=0x5A).contains(&vk)
}

/// The text of a clipboard block of UTF-16 units: read up to the first zero unit, invalid
/// pairs become U+FFFD, each line break (a CR LF pair too) or tab is one space, and other
/// control characters are dropped. The block is not trusted to end in a zero, so the units
/// given are all that is read.
pub(super) fn clip_text(units: &[u16]) -> String {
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
pub(super) fn read_clipboard(h: HANDLE) -> Option<String> {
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
pub(super) fn char_of_unit(pending: &mut Option<u16>, unit: u16) -> Option<char> {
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
pub(super) fn is_held_key(k: Key) -> bool {
    matches!(k, Key::WalkUp | Key::WalkDown | Key::WalkLeft | Key::WalkRight | Key::Run | Key::Turn)
}
