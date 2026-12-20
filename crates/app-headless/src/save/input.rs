//! The input lines of a save: how one visitor input is written and read back.

use town::speech::Volume;

use crate::chat_script::Cmd;

/// One input as a line (with its `in` tag).
pub(crate) fn input_line(c: &Cmd) -> String {
    match c {
        Cmd::Speak { at, volume, to, text } => format!("in\t{at}\t{}\t{}\t{}", verb(*volume), escape(to.as_deref().unwrap_or("")), escape(text)),
        Cmd::Goto { at, place } => format!("in\t{at}\tgoto\t{}", escape(place)),
    }
}

/// Reads the part of an input line after the `in` tag; `i` counts from 0 for the message.
pub(crate) fn parse_input(i: usize, line: &str) -> Result<Cmd, String> {
    let f: Vec<&str> = line.split('\t').collect();
    let at: u64 = f.first().and_then(|a| a.parse().ok()).ok_or_else(|| format!("input {}: bad time", i + 1))?;
    match (f.get(1).copied(), f.len()) {
        (Some("goto"), 3) => Ok(Cmd::Goto { at, place: unescape(f[2])? }),
        (Some(v @ ("say" | "whisper" | "call")), 4) => {
            let volume = match v {
                "say" => Volume::Say,
                "whisper" => Volume::Whisper,
                _ => Volume::Call,
            };
            let to = unescape(f[2])?;
            Ok(Cmd::Speak { at, volume, to: (!to.is_empty()).then_some(to), text: unescape(f[3])? })
        }
        _ => Err(format!("input {}: unreadable", i + 1)),
    }
}

fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\t' => o.push_str("\\t"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            c => o.push(c),
        }
    }
    o
}

fn unescape(s: &str) -> Result<String, String> {
    let mut o = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next() {
            Some('\\') => o.push('\\'),
            Some('t') => o.push('\t'),
            Some('n') => o.push('\n'),
            Some('r') => o.push('\r'),
            _ => return Err(format!("bad escape in {s:?}")),
        }
    }
    Ok(o)
}

fn verb(v: Volume) -> &'static str {
    match v {
        Volume::Say => "say",
        Volume::Whisper => "whisper",
        Volume::Call => "call",
    }
}
