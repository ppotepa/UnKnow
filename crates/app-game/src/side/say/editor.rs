//! The line editor: a small segmenter of grapheme clusters for the cases a keyboard makes, and the text edited by cluster.

use super::*;

// ---------------------------------------------------------------------------------------
// Grapheme clusters: a small segmenter for the cases a keyboard makes.
// ---------------------------------------------------------------------------------------

const ZWJ: char = '\u{200D}';

/// A character that joins the one before it into one cluster: a variation selector, a skin
/// tone, a combining mark, the keycap, a tag.
fn extends(c: char) -> bool {
    matches!(c as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F
        | 0x1F3FB..=0x1F3FF | 0xE0020..=0xE007F)
}

fn regional(c: char) -> bool {
    matches!(c as u32, 0x1F1E6..=0x1F1FF)
}

/// The byte offsets where a cluster starts, and the length of the text as the last one.
///
/// A cluster is a base character with the characters that extend it; a zero-width joiner
/// binds the character after it, so a family or a person with a profession is one; two
/// regional indicators make one flag; a carriage return and a line feed make one.
pub(crate) fn boundaries(s: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut it = s.char_indices().peekable();
    while let Some((start, first)) = it.next() {
        out.push(start);
        let mut flags = usize::from(regional(first));
        let mut last = first;
        while let Some(&(_, next)) = it.peek() {
            let join = extends(next)
                || next == ZWJ
                || last == ZWJ
                || (first == '\r' && next == '\n' && last == '\r')
                || (regional(next) && flags == 1 && regional(last));
            if !join {
                break;
            }
            flags += usize::from(regional(next));
            last = next;
            it.next();
        }
    }
    out.push(s.len());
    out
}

/// The text as the font draws it: one glyph for each cluster. A single character is drawn as
/// itself (the font draws its box when it has no glyph for it); a cluster of several characters
/// is drawn as one fallback glyph. Plain text comes back unchanged.
pub(crate) fn shown(s: &str) -> String {
    if s.chars().all(|c| (' '..='~').contains(&c)) {
        return s.to_string();
    }
    let b = boundaries(s);
    b.windows(2)
        .map(|w| {
            let cluster = &s[w[0]..w[1]];
            let mut cs = cluster.chars();
            match (cs.next(), cs.next()) {
                (Some(c), None) => c,
                _ => FALLBACK,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------------------
// The line editor.
// ---------------------------------------------------------------------------------------

/// Pasted text as one line: each line break or tab (a pair of them too) is one space, and
/// every other control character is dropped.
fn flat(s: &str) -> String {
    let mut out = String::new();
    let mut cs = s.chars().peekable();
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

/// A line of text with a cursor, edited by cluster.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Editor {
    text: String,
    /// Byte offset of the cursor in `text`.
    at: usize,
}

impl Editor {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    /// The cursor's byte offset.
    pub(crate) fn cursor(&self) -> usize {
        self.at
    }

    /// Puts a character in at the cursor. Control characters and anything past the most
    /// are dropped. True when it went in.
    pub(crate) fn insert(&mut self, c: char) -> bool {
        if c.is_control() || self.text.chars().count() >= MAX_CHARS {
            return false;
        }
        self.text.insert(self.at, c);
        self.at += c.len_utf8();
        self.settle();
        true
    }

    /// Moves the cursor out of a cluster the last edit made around it: the character put in or the text taken out may join
    /// its neighbours (a joiner between two emoji, a mark after a letter, the letter between two regional indicators), and
    /// the cursor then stands between clusters, on the right boundary as the drawn line takes it ([`Input::of`]).
    fn settle(&mut self) {
        self.at = boundaries(&self.text).into_iter().find(|&b| b >= self.at).unwrap_or(self.text.len());
    }

    /// Puts pasted text in at the cursor: control characters are dropped, and the text is
    /// cut at a cluster boundary where the line would pass its most. Returns how many
    /// characters went in.
    pub(crate) fn paste(&mut self, s: &str) -> usize {
        let s = flat(s);
        let room = MAX_CHARS.saturating_sub(self.text.chars().count());
        let b = boundaries(&s);
        let mut taken = 0;
        let mut end = 0;
        for w in b.windows(2) {
            let n = s[w[0]..w[1]].chars().count();
            if taken + n > room {
                break;
            }
            taken += n;
            end = w[1];
        }
        self.text.insert_str(self.at, &s[..end]);
        self.at += end;
        self.settle();
        taken
    }

    /// The cluster boundary before the cursor, or the start.
    fn before(&self) -> usize {
        boundaries(&self.text).into_iter().rev().find(|&b| b < self.at).unwrap_or(0)
    }

    /// The cluster boundary after the cursor, or the end.
    fn after(&self) -> usize {
        boundaries(&self.text).into_iter().find(|&b| b > self.at).unwrap_or(self.text.len())
    }

    pub(crate) fn left(&mut self) {
        self.at = self.before();
    }

    pub(crate) fn right(&mut self) {
        self.at = self.after();
    }

    pub(crate) fn home(&mut self) {
        self.at = 0;
    }

    pub(crate) fn end(&mut self) {
        self.at = self.text.len();
    }

    /// Removes the whole cluster before the cursor.
    pub(crate) fn backspace(&mut self) {
        let from = self.before();
        self.text.replace_range(from..self.at, "");
        self.at = from;
        self.settle();
    }

    /// Removes the whole cluster after the cursor.
    pub(crate) fn delete(&mut self) {
        let to = self.after();
        self.text.replace_range(self.at..to, "");
        self.settle();
    }

    /// Replaces the text, the cursor at its end.
    pub(crate) fn set(&mut self, text: &str) {
        self.text = text.chars().filter(|c| !c.is_control()).take(MAX_CHARS).collect();
        self.at = self.text.len();
    }

    /// The text, leaving the line empty.
    pub(crate) fn take(&mut self) -> String {
        self.at = 0;
        std::mem::take(&mut self.text)
    }
}
