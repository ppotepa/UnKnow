//! A colour in the form a window takes it.

use platform::Rgb;

/// A colour as 0x00RRGGBB, the form `platform::Frame::rgb` takes.
pub const fn rgb32(c: Rgb) -> u32 {
    (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32
}
