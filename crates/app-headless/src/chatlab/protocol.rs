//! The protocol of `chat --serve` (docs/lingua.md section 17.2): one event a line, its fields separated by tabs.
//! The screen sends one line and reads the events until `done`.

use std::io::{BufRead, Write};

use super::session::{Event, Session};

/// One event as a protocol line, without the line ending. A tab, a carriage return or a line break inside a field
/// becomes a space.
pub fn line(e: &Event) -> String {
    match e {
        Event::Say { who, text } => fields(&["say", who.as_str(), text.as_str()]),
        Event::Info(text) => fields(&["info", text.as_str()]),
        Event::Err(text) => fields(&["err", text.as_str()]),
        Event::Why { key, value } => fields(&["why", key.as_str(), value.as_str()]),
        Event::Status { key, value } => fields(&["status", key.as_str(), value.as_str()]),
        Event::Cmd { name, args, help } => fields(&["cmd", name.as_str(), args.as_str(), help.as_str()]),
        Event::Opt { key, value, choices } => fields(&["opt", key.as_str(), value.as_str(), choices.join(",").as_str()]),
        Event::Choice { value, label } => fields(&["choice", value.as_str(), label.as_str()]),
    }
}

fn fields(parts: &[&str]) -> String {
    parts.iter().map(|p| p.replace(|c| matches!(c, '\t' | '\r' | '\n'), " ")).collect::<Vec<_>>().join("\t")
}

/// Writes the events, then the status and `done`, and flushes.
fn answer(out: &mut impl Write, events: &[Event], status: &[Event]) -> std::io::Result<()> {
    for e in events.iter().chain(status) {
        writeln!(out, "{}", line(e))?;
    }
    writeln!(out, "done")?;
    out.flush()
}

/// Serves the protocol: a hello, the status and `done`; then for each input line its events, the status and
/// `done`. Ends at the end of the input.
pub fn serve(session: &mut Session, input: impl BufRead, mut out: impl Write) -> std::io::Result<()> {
    writeln!(out, "hello\t1")?;
    answer(&mut out, &[], &session.status())?;
    for next in input.lines() {
        let text = next?;
        let events = session.apply(text.trim_end_matches('\r'));
        answer(&mut out, &events, &session.status())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chatlab::session::Scene;

    /// The number of fields each tag of the protocol has, the tab-separated count included.
    fn fields_of(tag: &str) -> Option<usize> {
        match tag {
            "hello" => Some(2),
            "status" | "say" | "why" | "choice" => Some(3),
            "info" | "err" => Some(2),
            "cmd" | "opt" => Some(4),
            "done" => Some(1),
            _ => None,
        }
    }

    #[test]
    fn serve_answers_with_known_tags_and_ends_each_answer_with_done() {
        crate::kept_tests::on_kept(|| {
        let mut session = Session::new(Scene::default()).unwrap();
        let input: &[u8] = b"Hello.\n/why\n/nope\n";
        let mut out = Vec::new();
        serve(&mut session, input, &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for l in &lines {
            let tag = l.split('\t').next().unwrap_or("");
            assert_eq!(fields_of(tag), Some(l.split('\t').count()), "{l:?}");
        }
        assert_eq!(lines.iter().filter(|l| **l == "done").count(), 4, "hello and three answers");
        assert_eq!(lines.last(), Some(&"done"));
        assert!(lines.contains(&"err\tunknown command /nope; try /help"), "{lines:?}");
        })
    }

    #[test]
    fn a_tab_or_a_line_break_in_a_field_becomes_a_space() {
        crate::kept_tests::on_kept(|| {
        let e = Event::Info("one\ttwo\nthree\r".into());
        assert_eq!(line(&e), "info\tone two three ");
        })
    }
}
