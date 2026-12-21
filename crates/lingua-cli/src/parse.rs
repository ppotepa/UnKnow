//! `lingua en parse "SENTENCE" [--json]`: how the engine reads one sentence. Two readers are asked, as the bench's shadow
//! tool asks them: the older analysis, which gives one line or `-`, and the turn reader, which gives one line a message
//! (its weight, the scope it was said under, and the message) best first, or `refused` when it gives none. Exit 0 when
//! a message was read, 1 when none was. The engine has the package compiled in, so the reading is made with the package
//! as it was when the tool was built: rebuild after editing the package.

use lingua::english::port::English;
use lingua::english::speech::heard;
use lingua::english::{Engine, LanguageContext, LanguageEngine};
use lingua::mcl::Context;
use lingua::plan::LanguagePort;

use crate::json;

/// One message the turn reader gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadMessage {
    /// The confidence of the turn it belongs to, 0 to 100.
    pub weight: u8,
    /// The scope the move was said under.
    pub kind: String,
    /// The message as its spelling.
    pub text: String,
}

/// How the engine reads one sentence.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Reading {
    /// The older analysis as one line, or `None` when it has no reading.
    pub analysis: Option<String>,
    /// The turn reader's messages, best first.
    pub messages: Vec<ReadMessage>,
}

impl Reading {
    /// Whether the turn reader gave at least one message.
    pub fn is_read(&self) -> bool {
        !self.messages.is_empty()
    }
}

/// One `parse` question, as read from the command line.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub sentence: String,
    pub json: bool,
}

/// Reads the words after `parse`: one sentence, and `--json` if asked for.
pub fn parse(options: &[String]) -> Result<Request, String> {
    let mut request = Request::default();
    let mut sentence = None;
    for option in options {
        match option.as_str() {
            "--json" if !request.json => request.json = true,
            "--json" => return Err("--json given twice".to_string()),
            other if other.starts_with("--") => return Err(format!("parse takes --json, not {other}")),
            other if sentence.is_some() => return Err(format!("parse takes one sentence, not also {other}")),
            other => sentence = Some(other.to_string()),
        }
    }
    request.sentence = sentence.ok_or("parse needs a SENTENCE")?;
    Ok(request)
}

/// Reads one sentence with both readers the tool uses.
pub fn read_sentence(text: &str) -> Reading {
    let cx = LanguageContext::everything();
    let analysis = Engine.analyze(text, &cx);
    let analysis = analysis.readings.first().map(|r| {
        let (message, lost) = heard(r);
        let lost = if lost.0.is_empty() { String::new() } else { format!(" lost: {}", lost.0.join(", ")) };
        one_line(&format!("{:?} {} {}{lost}", r.utt.act, r.confidence, message.spell()))
    });
    let turns = English::new(&cx).read_turn(text, &Context::default());
    let messages = turns
        .turns
        .iter()
        .flat_map(|turn| {
            turn.moves.iter().map(move |m| ReadMessage {
                weight: turn.confidence,
                kind: format!("{:?}", m.scope),
                text: one_line(&m.meaning.spell()),
            })
        })
        .collect();
    Reading { analysis, messages }
}

fn one_line(text: &str) -> String {
    text.replace(['\t', '\n', '\r'], " ")
}

/// The answer as plain lines: `analysis`, then one `read` line a message or one `refused` line.
pub fn text(reading: &Reading) -> String {
    let mut out = format!("analysis\t{}\n", reading.analysis.as_deref().unwrap_or("-"));
    if reading.messages.is_empty() {
        out.push_str("refused\n");
    }
    for m in &reading.messages {
        out.push_str(&format!("read\t{}\t{}\t{}\n", m.weight, m.kind, m.text));
    }
    out
}

/// The answer as one JSON object: the analysis, whether a message was read, and the messages.
pub fn json_text(reading: &Reading) -> String {
    let messages: Vec<String> = reading
        .messages
        .iter()
        .map(|m| {
            json::object(&[
                ("weight", m.weight.to_string()),
                ("kind", json::string(&m.kind)),
                ("message", json::string(&m.text)),
            ])
        })
        .collect();
    let read = reading.is_read().to_string();
    let analysis = json::optional(reading.analysis.as_deref());
    format!("{}\n", json::object(&[("analysis", analysis), ("read", read), ("messages", json::array(&messages))]))
}

/// Reads the sentence, prints the answer and returns the exit code: 0 when a message was read, else 1.
pub fn run(request: &Request) -> i32 {
    let reading = read_sentence(&request.sentence);
    if request.json {
        print!("{}", json_text(&reading));
    } else {
        print!("{}", text(&reading));
    }
    if reading.is_read() {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn hello_is_read_and_says_so_on_a_read_line() {
        let reading = read_sentence("Hello.");
        assert!(reading.is_read());
        let text = text(&reading);
        assert!(text.starts_with("analysis\t"));
        assert!(text.lines().any(|line| line.starts_with("read\t")));
        assert!(!text.contains("refused"));
        assert_eq!(run(&Request { sentence: "Hello.".to_string(), json: false }), 0);
    }

    #[test]
    fn a_nonsense_sentence_is_refused_and_exits_1() {
        let reading = read_sentence("Zorblax frobnicates the quux.");
        assert!(!reading.is_read());
        let text = text(&reading);
        assert!(text.ends_with("refused\n"));
        assert_eq!(run(&Request { sentence: "Zorblax frobnicates the quux.".to_string(), json: false }), 1);
    }

    #[test]
    fn json_has_the_three_fields() {
        let text = json_text(&read_sentence("Hello."));
        assert!(text.starts_with("{\"analysis\":"));
        assert!(text.contains("\"read\":true"));
        assert!(text.contains("\"messages\":["));
        assert!(json_text(&read_sentence("Zorblax frobnicates the quux.")).contains("\"read\":false"));
    }

    #[test]
    fn parse_takes_one_sentence_and_json() {
        let request = parse(&argv(&["Hello.", "--json"])).unwrap();
        assert_eq!(request, Request { sentence: "Hello.".to_string(), json: true });
        assert!(parse(&argv(&[])).is_err());
        assert!(parse(&argv(&["a", "b"])).is_err());
        assert!(parse(&argv(&["Hi.", "--json", "--json"])).is_err());
        assert!(parse(&argv(&["Hi.", "--frob"])).is_err());
    }
}
