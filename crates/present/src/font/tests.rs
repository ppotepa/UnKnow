use super::*;

fn ascii(i: usize) -> String {
    let mut s = String::new();
    for row in GLYPHS[i] {
        for c in 0..8 {
            s.push(if (row >> (7 - c)) & 1 == 1 { '#' } else { '.' });
        }
        s.push('\n');
    }
    s
}

/// Prints every glyph; run with `--nocapture` to look at them.
#[test]
fn print_glyphs() {
    for i in 0..95 {
        println!("'{}'\n{}", (32 + i as u8) as char, ascii(i));
    }
}

#[test]
fn letters_and_digits_are_solid_and_leave_the_last_column_clear() {
    for (i, glyph) in GLYPHS.iter().enumerate() {
        let ch = (32 + i as u8) as char;
        for &row in glyph {
            assert_eq!(row & 1, 0, "glyph {ch:?} touches the right column");
        }
        if ch.is_ascii_alphanumeric() {
            let bits: u32 = glyph.iter().map(|r| r.count_ones()).sum();
            assert!(bits >= 6, "glyph {ch:?} has only {bits} bits");
        }
    }
}

#[test]
fn no_two_printable_glyphs_are_identical() {
    for (a, glyph) in GLYPHS.iter().enumerate().skip(1) {
        assert!(glyph.iter().any(|&r| r != 0), "glyph {a} is empty");
        for (b, other) in GLYPHS.iter().enumerate().skip(a + 1) {
            assert_ne!(glyph, other, "glyphs {a} and {b} are identical");
        }
    }
}

/// FNV-1a over the ASCII table as it was drawn before the Latin letters were added.
const ASCII_HASH: u64 = 0x6db3_9ac8_8171_852d;

#[test]
fn ascii_pixels_unchanged() {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for glyph in GLYPHS.iter() {
        for &b in glyph {
            h ^= b as u64;
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    }
    assert_eq!(h, ASCII_HASH, "the ASCII glyphs changed");
    for ch in ' '..='~' {
        let b = bits(ch);
        assert_eq!(&b[..LIFT], &[0, 0], "{ch:?} draws above the cell");
        assert_eq!(&b[LIFT..], &GLYPHS[ch as usize - 32], "{ch:?} differs from its table entry");
    }
}

#[test]
fn latin_letters_draw() {
    let letters = "ÀÉÎÕÜßàéîõüæøåçñýÿŁłĄąĆćĘęŃńŚśŹźŻżŽžŐőŰűĞğİıŒœ";
    for ch in letters.chars() {
        assert!(covers(ch), "{ch:?} is not covered");
        let b = bits(ch);
        assert!(b.iter().any(|&r| r != 0), "{ch:?} is empty");
        assert_ne!(b, bits(BOX), "{ch:?} draws as the box");
        for &r in &b {
            assert_eq!(r & 1, 0, "{ch:?} touches the right column");
        }
    }
    // An accent is drawn above the letter, and a hook under it.
    assert!(bits('É')[..LIFT].iter().any(|&r| r != 0), "the acute of É is missing");
    assert!(bits('Ą')[LIFT + 7] != 0, "the ogonek of Ą is missing");
    assert!(bits('ł')[LIFT..].iter().zip(bits('l')[LIFT..].iter()).any(|(a, b)| a != b), "ł is l");
    // Extra characters are the ones the font covers, and they are all drawn.
    assert!(extra_chars().count() > 150, "only {} extra characters", extra_chars().count());
    assert!(extra_chars().all(|c| covers(c) && bits(c) != bits(BOX)));
}

#[test]
fn typographic_marks_draw() {
    for ch in ['\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{201A}', '\u{201E}', '\u{2013}', '\u{2014}', '\u{2026}', '«', '»', '¡', '¿'] {
        assert!(covers(ch), "{ch:?} is not covered");
        assert_ne!(bits(ch), bits(BOX), "{ch:?} draws as the box");
    }
    assert_ne!(bits('\u{2019}'), bits('\''), "the curly apostrophe is the straight one");
}

#[test]
fn an_unknown_character_draws_a_box() {
    for ch in ['€', '😀', '中', '\u{200B}', '\u{00A0}', '•', '\u{FFFD}', '©'] {
        assert!(!covers(ch), "{ch:?} is covered");
        assert_eq!(bits(ch), bits(BOX), "{ch:?} does not draw as the box");
    }
    let b = bits(BOX);
    assert_eq!(b[LIFT], 0xFE, "the top of the box");
    assert_eq!(b[LIFT + 7], 0, "the cell's last row is clear");
    assert!(b[LIFT..LIFT + 7].iter().any(|&r| r != 0));
}

#[test]
fn no_two_covered_glyphs_are_identical() {
    let all: Vec<char> = (' '..='~').chain(extra_chars()).chain(std::iter::once(BOX)).collect();
    let mut seen = std::collections::HashMap::new();
    for ch in all {
        if let Some(other) = seen.insert(bits(ch), ch) {
            panic!("{ch:?} and {other:?} draw the same");
        }
    }
}
