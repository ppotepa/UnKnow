//! `lingua en generate "MCL" [--json]`: words a message in English and reads the wording back. The text is MCL as
//! `Message::parse` reads it; a text that does not parse is exit 2. The English port words it with the whole vocabulary in
//! the whole manner. `lost` names the roles the wording dropped, and `round-trip` says whether the first reading of the
//! wording means the message again. Exit 0 when a wording was made, 1 when the port cannot word the message.

use lingua::english::manner::WHOLE;
use lingua::english::port::English;
use lingua::english::LanguageContext;
use lingua::mcl::{Context, Error, Message};
use lingua::plan::LanguagePort;

use crate::en_text;
use crate::json;

/// The wording of one message and its check.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    pub text: String,
    /// The roles the wording dropped, by their names.
    pub lost: Vec<String>,
    /// Whether the first reading of the wording means the message again; `None` when the wording reads to nothing.
    pub round_trip: Option<bool>,
}

/// Words the message. `Err` when the text is not MCL; `Ok(None)` when the port cannot word the message.
pub fn answer(mcl: &str) -> Result<Option<Answer>, String> {
    let message = Message::parse(mcl).map_err(describe)?;
    let cx = LanguageContext::everything();
    let port = English::new(&cx);
    let context = Context::default();
    let Some(wording) = port.word(&message, &context, WHOLE) else { return Ok(None) };
    let read = port.read(&wording.text, &context);
    let round_trip = read.candidates.first().map(|candidate| candidate.meaning.spell() == message.spell());
    let lost = wording.lost.iter().map(|role| role.name().to_string()).collect();
    Ok(Some(Answer { text: wording.text, lost, round_trip }))
}

fn describe(error: Error) -> String {
    match error {
        Error::Syntax { at, what } => format!("not MCL: byte {at}, {what} wanted"),
        other => format!("not MCL: {other:?}"),
    }
}

/// The answer as lines: the wording, `lost: ROLE ROLE` when roles were lost, then `round-trip: same|differs|none`.
pub fn text(answer: Option<&Answer>) -> String {
    let Some(answer) = answer else { return "no wording\n".to_string() };
    let mut out = format!("{}\n", answer.text);
    if !answer.lost.is_empty() {
        out.push_str(&format!("lost: {}\n", answer.lost.join(" ")));
    }
    let round_trip = match answer.round_trip {
        Some(true) => "same",
        Some(false) => "differs",
        None => "none",
    };
    out.push_str(&format!("round-trip: {round_trip}\n"));
    out
}

/// The answer as one JSON object: `text`, `lost` and `round_trip` (`null` when there is no wording or no reading).
pub fn json_text(answer: Option<&Answer>) -> String {
    let (text, lost, round_trip) = match answer {
        Some(answer) => (
            json::string(&answer.text),
            json::strings(&answer.lost),
            answer.round_trip.map_or_else(|| "null".to_string(), |same| same.to_string()),
        ),
        None => ("null".to_string(), json::strings(&[]), "null".to_string()),
    };
    format!("{}\n", json::object(&[("text", text), ("lost", lost), ("round_trip", round_trip)]))
}

/// Words the message, prints the answer and returns the exit code.
pub fn run(request: &en_text::Request) -> i32 {
    match answer(&request.text) {
        Err(message) => {
            eprintln!("lingua: {message}");
            2
        }
        Ok(found) => {
            if request.json {
                print!("{}", json_text(found.as_ref()));
            } else {
                print!("{}", text(found.as_ref()));
            }
            if found.is_some() {
                0
            } else {
                1
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture::check_object;

    const GREETING: &str = "mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown";

    #[test]
    fn generate_says_a_greeting_and_reads_it_back() {
        let found = answer(GREETING).unwrap().expect("the port words a greeting");
        assert!(!found.text.is_empty());
        assert_eq!(found.round_trip, Some(true), "{found:?}");
        assert!(text(Some(&found)).contains("round-trip: same"));
        assert_eq!(run(&en_text::Request { text: GREETING.to_string(), json: false }), 0);
    }

    #[test]
    fn generate_refuses_a_text_that_is_not_mcl() {
        assert!(answer("not MCL at all").is_err());
        assert_eq!(run(&en_text::Request { text: "not MCL at all".to_string(), json: false }), 2);
    }

    #[test]
    fn generate_answers_in_json() {
        let found = answer(GREETING).unwrap();
        check_object(&json_text(found.as_ref()), &["text", "lost", "round_trip"]);
        check_object(&json_text(None), &["text", "lost", "round_trip"]);
        assert_eq!(text(None), "no wording\n");
    }
}
