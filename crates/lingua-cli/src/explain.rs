//! `lingua en explain "SENTENCE" [--json]`: what the reader did with one line. The first candidate of the English port's
//! reading (its MCL, its confidence and its source span), the gaps the reading left, and the chart's reading of the line:
//! the construction that took it and the verdict. Exit 0 when the port read a candidate, 1 when it read none.

use std::ops::Range;

use lingua::english::graph::{self, verdict::Verdict};
use lingua::english::port::English;
use lingua::english::LanguageContext;
use lingua::mcl::Context;
use lingua::plan::LanguagePort;

use crate::en_text;
use crate::json;

/// What the reader made of one line.
#[derive(Debug, PartialEq, Eq)]
pub struct Explanation {
    /// The first candidate's message as MCL, or `None` when the port read no candidate.
    pub mcl: Option<String>,
    pub confidence: Option<u8>,
    pub source: Option<Range<usize>>,
    /// Each gap of the reading, as its debug form.
    pub gaps: Vec<String>,
    /// The construction the chart took the line for, if any.
    pub construction: Option<String>,
    /// The chart's verdict: `correct`, `slip`, `broken` or `unread`.
    pub verdict: &'static str,
    /// For a line the chart leaves unread: the constructions that fit its words, each with why it gives no message.
    pub fitting: Vec<(String, String)>,
}

/// Reads the line the way the port and the chart read it.
pub fn explain(text: &str) -> Explanation {
    let cx = LanguageContext::everything();
    let readings = English::new(&cx).read(text, &Context::default());
    let first = readings.candidates.first();
    let view = graph::view(text, &cx);
    let verdict = verdict_name(&view.verdict);
    let fitting = if verdict == "unread" { graph::why::reasons(text, &cx) } else { Vec::new() };
    Explanation {
        mcl: first.map(|candidate| candidate.meaning.spell()),
        confidence: first.map(|candidate| candidate.confidence),
        source: first.map(|candidate| candidate.source.clone()),
        gaps: readings.gaps.iter().map(|gap| format!("{gap:?}")).collect(),
        construction: view.construction,
        verdict,
        fitting,
    }
}

fn verdict_name(verdict: &Verdict) -> &'static str {
    match verdict {
        Verdict::Correct => "correct",
        Verdict::Slip(_) => "slip",
        Verdict::Broken(_) => "broken",
        Verdict::Unread => "unread",
    }
}

/// The explanation as lines: `mcl`, `confidence`, `source`, one `gap` line each, `construction` and `verdict`.
/// Without a candidate the reading line says `reading: none`.
pub fn text(explanation: &Explanation) -> String {
    let mut out = String::new();
    match &explanation.mcl {
        Some(mcl) => out.push_str(&format!("mcl: {mcl}\n")),
        None => out.push_str("reading: none\n"),
    }
    if let Some(confidence) = explanation.confidence {
        out.push_str(&format!("confidence: {confidence}\n"));
    }
    if let Some(source) = &explanation.source {
        out.push_str(&format!("source: {}..{}\n", source.start, source.end));
    }
    for gap in &explanation.gaps {
        out.push_str(&format!("gap: {gap}\n"));
    }
    out.push_str(&format!("construction: {}\n", explanation.construction.as_deref().unwrap_or("none")));
    out.push_str(&format!("verdict: {}\n", explanation.verdict));
    for (name, why) in &explanation.fitting {
        out.push_str(&format!("fits: {name}: {why}\n"));
    }
    out
}

/// The explanation as one JSON object with the same fields; the absent parts are `null`.
pub fn json_text(explanation: &Explanation) -> String {
    let source = match &explanation.source {
        Some(source) => json::array(&[source.start.to_string(), source.end.to_string()]),
        None => "null".to_string(),
    };
    let fields = [
        ("mcl", json::optional(explanation.mcl.as_deref())),
        ("confidence", explanation.confidence.map_or_else(|| "null".to_string(), |c| c.to_string())),
        ("source", source),
        ("gaps", json::strings(&explanation.gaps)),
        ("construction", json::optional(explanation.construction.as_deref())),
        ("verdict", json::string(explanation.verdict)),
    ];
    format!("{}\n", json::object(&fields))
}

/// Reads the line, prints the explanation and returns the exit code: 0 when a candidate was read, else 1.
pub fn run(request: &en_text::Request) -> i32 {
    let explanation = explain(&request.text);
    if request.json {
        print!("{}", json_text(&explanation));
    } else {
        print!("{}", text(&explanation));
    }
    if explanation.mcl.is_some() {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture::check_object;

    #[test]
    fn explain_names_the_reading_of_a_question() {
        let explanation = explain("How much is the bread?");
        let text = text(&explanation);
        assert!(text.contains("AskWh"), "{text}");
        assert!(text.contains("Cost"), "{text}");
        assert!(text.contains("construction: "), "{text}");
        assert_eq!(run(&en_text::Request { text: "How much is the bread?".to_string(), json: false }), 0);
    }

    #[test]
    fn explain_answers_in_json() {
        let explanation = explain("How much is the bread?");
        check_object(&json_text(&explanation), &["mcl", "confidence", "source", "gaps", "construction", "verdict"]);
    }

    #[test]
    fn a_line_with_no_candidate_says_so() {
        let none = Explanation {
            mcl: None,
            confidence: None,
            source: None,
            gaps: Vec::new(),
            construction: None,
            verdict: "unread",
            fitting: Vec::new(),
        };
        assert_eq!(text(&none), "reading: none\nconstruction: none\nverdict: unread\n");
        check_object(&json_text(&none), &["mcl", "confidence", "source", "gaps", "construction", "verdict"]);
    }
}
