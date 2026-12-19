//! `trace speech PATH`: checks the speech records that `uknown-headless --speech-log` writes
//! (the format is described in crates/app-headless/src/speechlog.rs).
//!
//! Checked: every line is a known record; one emission per id; no `heard` record without its
//! emission before it; one delivery per listener per emission; no delivery to the speaker;
//! clarity within 0..=ONE; speakers and listeners are `pN` or `visitor`.
//! Not checked here: that a listener was present. The records carry no positions.

use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use kernel::Unit;

const EMIT_KEYS: [&str; 6] = ["id", "at", "speaker", "target", "volume", "place"];
const HEARD_KEYS: [&str; 5] = ["id", "listener", "clarity", "speaker_seen", "address"];

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Person {
    Visitor,
    Resident(u32),
}

/// Checks the text of a file of records. Returns the text to print and the exit code: 0 when
/// every record holds, otherwise one line per violation and 1.
pub fn check(text: &str) -> (String, u8) {
    let mut out = String::new();
    let mut violations = 0usize;
    let mut speakers: HashMap<u64, Person> = HashMap::new();
    let mut delivered: HashSet<(u64, Person)> = HashSet::new();
    let (mut emissions, mut deliveries) = (0usize, 0usize);
    for (n, line) in text.lines().enumerate() {
        let line_no = n + 1;
        let mut fault = |message: String| {
            violations += 1;
            let _ = writeln!(out, "line {line_no}: {message}");
        };
        if line.starts_with("speech-log-gap ") {
            fault(format!("records were lost: {line}"));
            continue;
        }
        let Some((head, kind)) = record(line) else {
            fault("malformed record".to_string());
            continue;
        };
        match kind {
            Kind::Emit => {
                let Some(fields) = fields(head, &EMIT_KEYS) else {
                    fault("malformed emit record".to_string());
                    continue;
                };
                let id = match fields["id"].parse::<u64>() {
                    Ok(id) => id,
                    Err(_) => {
                        fault(format!("emission id {} is not a number", fields["id"]));
                        continue;
                    }
                };
                if !is_number(fields["at"]) {
                    fault(format!("emission time {} is not a number", fields["at"]));
                    continue;
                }
                let speaker = fields["speaker"];
                let Some(speaker_id) = person(speaker) else {
                    fault(format!("speaker {speaker} is not a person or the visitor"));
                    continue;
                };
                if !is_target(fields["target"]) {
                    fault(format!("target {} is not open, self, gN, a person or the visitor", fields["target"]));
                    continue;
                }
                if !matches!(fields["volume"], "whisper" | "say" | "call") {
                    fault(format!("volume {} is not whisper, say or call", fields["volume"]));
                    continue;
                }
                if !is_place(fields["place"]) {
                    fault(format!("place {} is not x,y,room", fields["place"]));
                    continue;
                }
                if speakers.contains_key(&id) {
                    fault(format!("duplicate emission id {id}"));
                    continue;
                }
                speakers.insert(id, speaker_id);
                emissions += 1;
            }
            Kind::Heard => {
                let Some(fields) = fields(head, &HEARD_KEYS) else {
                    fault("malformed heard record".to_string());
                    continue;
                };
                let id = match fields["id"].parse::<u64>() {
                    Ok(id) => id,
                    Err(_) => {
                        fault(format!("heard id {} is not a number", fields["id"]));
                        continue;
                    }
                };
                let Some(speaker) = speakers.get(&id) else {
                    fault(format!("heard for id {id} with no emit before it"));
                    continue;
                };
                let listener = fields["listener"];
                let Some(listener_id) = person(listener) else {
                    fault(format!("listener {listener} is not a person or the visitor"));
                    continue;
                };
                if listener_id == *speaker {
                    fault(format!("delivery of id {id} to its speaker {listener}"));
                    continue;
                }
                match fields["clarity"].parse::<u32>() {
                    Ok(c) if c <= u32::from(Unit::ONE.0) => {}
                    _ => {
                        fault(format!("clarity {} outside 0..{}", fields["clarity"], Unit::ONE.0));
                        continue;
                    }
                }
                if !(is_speaker_seen(fields["speaker_seen"]) && is_address(fields["address"])) {
                    fault(format!("speaker_seen {} or address {} is not valid", fields["speaker_seen"], fields["address"]));
                    continue;
                }
                if !delivered.insert((id, listener_id)) {
                    fault(format!("duplicate delivery of id {id} to {listener}"));
                    continue;
                }
                deliveries += 1;
            }
        }
    }
    if violations == 0 {
        return (format!("speech-check ok emissions={emissions} deliveries={deliveries}\n"), 0);
    }
    (out, 1)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Emit,
    Heard,
}

/// Splits a record into its head (the `key=value` part) and its kind; the text must be a
/// quoted string with only the escapes the writer makes.
fn record(line: &str) -> Option<(&str, Kind)> {
    let at = line.find(" text=\"")?;
    let head = &line[..at];
    let kind = match head.split_whitespace().next()? {
        "emit" => Kind::Emit,
        "heard" => Kind::Heard,
        _ => return None,
    };
    let tail = &line[at + " text=".len()..];
    if let Some(quoted) = unquote(tail) {
        return escaped_ok(quoted).then_some((head, kind));
    }
    let (quoted, motive) = tail.rsplit_once(" motive=")?;
    let known_shape = !motive.is_empty() && motive.bytes().all(|b| {
        b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b':' | b' ')
    });
    (kind == Kind::Emit && known_shape && unquote(quoted).is_some_and(escaped_ok)).then_some((head, kind))
}

fn unquote(text: &str) -> Option<&str> {
    text.strip_prefix('"')?.strip_suffix('"')
}

/// True when the text has no bare quote and only the escapes `\\`, `\"`, `\n` and `\r`.
fn escaped_ok(inner: &str) -> bool {
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return false,
            '\\' => match chars.next() {
                Some('\\' | '"' | 'n' | 'r') => {}
                _ => return false,
            },
            _ => {}
        }
    }
    true
}

/// The `key=value` fields after the kind: exactly the keys given, each once.
fn fields<'a>(head: &'a str, keys: &[&str]) -> Option<HashMap<&'a str, &'a str>> {
    let mut map = HashMap::new();
    for pair in head.split_whitespace().skip(1) {
        let (key, value) = pair.split_once('=')?;
        if map.insert(key, value).is_some() {
            return None;
        }
    }
    let mut want: Vec<&str> = keys.to_vec();
    let mut have: Vec<&str> = map.keys().copied().collect();
    want.sort_unstable();
    have.sort_unstable();
    (want == have).then_some(map)
}

fn is_person(word: &str) -> bool {
    person(word).is_some()
}

fn person(word: &str) -> Option<Person> {
    if word == "visitor" {
        return Some(Person::Visitor);
    }
    let id = word.strip_prefix('p')?;
    is_number(id).then(|| id.parse().ok()).flatten().map(Person::Resident)
}

fn is_target(word: &str) -> bool {
    matches!(word, "open" | "self")
        || word.strip_prefix('g').is_some_and(|id| is_number(id) && id.parse::<u32>().is_ok())
        || is_person(word)
}

fn is_speaker_seen(word: &str) -> bool {
    matches!(word, "seen" | "unseen") || is_person(word)
}

fn is_address(word: &str) -> bool {
    match word {
        "me" | "open" | "unknown" => true,
        _ => word.strip_prefix("other:").is_some_and(is_speaker_seen),
    }
}

fn is_place(word: &str) -> bool {
    let parts: Vec<&str> = word.split(',').collect();
    parts.len() == 3
        && parts[0].parse::<i32>().is_ok()
        && parts[1].parse::<i32>().is_ok()
        && (parts[2] == "-" || is_number(parts[2]))
}

fn is_number(word: &str) -> bool {
    !word.is_empty() && word.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::check;

    const EMIT: &str = "emit id=7 at=100 speaker=p1 target=open volume=say place=3,4,- text=\"hello there\"";
    const HEARD: &str = "heard id=7 listener=p2 clarity=65535 speaker_seen=p1 address=open text=\"hello ...\"";

    #[test]
    fn reads_the_writers_optional_suffix_without_confusing_it_with_text() {
        let head = EMIT.split_once(" text=").unwrap().0;
        let surface = "a \"quoted\" \\\r\n motive=question";
        let old_payload = crate::speech_payload(surface, None);
        assert_eq!(old_payload, r#""a \"quoted\" \\\r\n motive=question""#);
        for motive in [None, Some("none"), Some("shortage:wood axe")] {
            let payload = crate::speech_payload(surface, motive);
            assert_eq!(run(&[&format!("{head} text={payload}"), HEARD]).1, 0);
        }
        let invalid = format!("{HEARD} motive=none");
        assert_eq!(run(&[EMIT, &invalid]).1, 1);
    }

    #[test]
    fn person_aliases_cannot_hide_self_delivery_or_double_count() {
        let own = HEARD.replace("listener=p2", "listener=p01");
        assert_eq!(run(&[EMIT, &own]).1, 1);
        let alias = HEARD.replace("listener=p2", "listener=p02");
        assert_eq!(run(&[EMIT, HEARD, &alias]).1, 1);
        let overflow = HEARD.replace("listener=p2", "listener=p4294967296");
        assert_eq!(run(&[EMIT, &overflow]).1, 1);
    }

    fn run(lines: &[&str]) -> (String, u8) {
        check(&(lines.join("\n") + "\n"))
    }

    #[test]
    fn a_good_file_is_accepted_and_counted() {
        let other = "emit id=8 at=120 speaker=visitor target=p1 volume=call place=3,4,5 text=\"a \\\"quoted\\\" line\\nnext\"";
        let heard2 = "heard id=8 listener=p1 clarity=0 speaker_seen=visitor address=other:p2 text=\"...\"";
        let (out, code) = run(&[EMIT, HEARD, other, heard2]);
        assert_eq!((out.as_str(), code), ("speech-check ok emissions=2 deliveries=2\n", 0));
    }

    #[test]
    fn gap_is_reported_by_the_validator() {
        let (out, code) = run(&[EMIT, "speech-log-gap from=5 to=9 kind=emit", HEARD]);
        assert_eq!(code, 1);
        assert_eq!(out, "line 2: records were lost: speech-log-gap from=5 to=9 kind=emit\n");
    }

    #[test]
    fn an_empty_file_is_ok() {
        assert_eq!(check(""), ("speech-check ok emissions=0 deliveries=0\n".to_string(), 0));
    }

    #[test]
    fn a_duplicate_emission_id_is_rejected() {
        let (out, code) = run(&[EMIT, EMIT]);
        assert_eq!(code, 1);
        assert_eq!(out, "line 2: duplicate emission id 7\n");
    }

    #[test]
    fn a_heard_record_without_an_emission_before_it_is_rejected() {
        let (out, code) = run(&[HEARD, EMIT]);
        assert_eq!(code, 1);
        assert_eq!(out, "line 1: heard for id 7 with no emit before it\n");
    }

    #[test]
    fn a_duplicate_delivery_to_one_listener_is_rejected() {
        let (out, code) = run(&[EMIT, HEARD, HEARD]);
        assert_eq!(code, 1);
        assert_eq!(out, "line 3: duplicate delivery of id 7 to p2\n");
    }

    #[test]
    fn a_delivery_to_the_speaker_is_rejected() {
        let to_self = "heard id=7 listener=p1 clarity=10 speaker_seen=p1 address=open text=\"hi\"";
        let (out, code) = run(&[EMIT, to_self]);
        assert_eq!(code, 1);
        assert_eq!(out, "line 2: delivery of id 7 to its speaker p1\n");
    }

    #[test]
    fn clarity_above_one_is_rejected() {
        let loud = "heard id=7 listener=p2 clarity=65536 speaker_seen=p1 address=open text=\"hi\"";
        let (out, code) = run(&[EMIT, loud]);
        assert_eq!(code, 1);
        assert_eq!(out, "line 2: clarity 65536 outside 0..65535\n");
    }

    #[test]
    fn a_speaker_that_is_not_a_person_is_rejected() {
        let odd = "emit id=9 at=1 speaker=ghost target=open volume=say place=0,0,- text=\"x\"";
        let (out, code) = run(&[odd]);
        assert_eq!(code, 1);
        assert_eq!(out, "line 1: speaker ghost is not a person or the visitor\n");
    }

    #[test]
    fn a_line_that_is_not_a_record_is_rejected() {
        let (out, code) = run(&["emit id=7 text=\"no fields\"", "say hello"]);
        assert_eq!(code, 1);
        assert_eq!(out, "line 1: malformed emit record\nline 2: malformed record\n");
    }

    #[test]
    fn a_bare_quote_in_the_text_is_rejected() {
        let bad = "emit id=7 at=1 speaker=p1 target=open volume=say place=0,0,- text=\"a \"b\"\"";
        let (_, code) = run(&[bad]);
        assert_eq!(code, 1);
    }
}
