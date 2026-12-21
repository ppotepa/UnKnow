//! `lingua en graph "SENTENCE" [--json]`: the MCL graph of one line, one node a line (`n0 Ev Buy agent:n1 theme:n2`), from
//! the first candidate of the English port's reading. Exit 0 when there is a candidate, 1 when there is none.

use lingua::english::port::English;
use lingua::english::LanguageContext;
use lingua::mcl::Context;
use lingua::plan::LanguagePort;

use crate::en_text;
use crate::json;

/// The nodes of the first candidate's message, one string each, in the order of the message; `None` when the port
/// reads no candidate. The message's header and its names are not nodes.
pub fn nodes(text: &str) -> Option<Vec<String>> {
    let readings = English::new(&LanguageContext::everything()).read(text, &Context::default());
    let first = readings.candidates.first()?;
    let spelled = first.meaning.spell();
    Some(spelled.split(" | ").skip(1).filter(|part| !part.starts_with("names ")).map(str::to_string).collect())
}

/// The nodes as lines, or nothing when there is no candidate.
pub fn text(nodes: &[String]) -> String {
    nodes.iter().map(|node| format!("{node}\n")).collect()
}

/// The nodes as one JSON object with the list `nodes`.
pub fn json_text(nodes: &[String]) -> String {
    format!("{}\n", json::object(&[("nodes", json::strings(nodes))]))
}

/// Reads the line, prints its graph and returns the exit code: 0 when a candidate was read, else 1.
pub fn run(request: &en_text::Request) -> i32 {
    let found = nodes(&request.text);
    let list = found.clone().unwrap_or_default();
    if request.json {
        print!("{}", json_text(&list));
    } else {
        print!("{}", text(&list));
    }
    if found.is_some() {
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
    fn graph_prints_one_line_a_node() {
        let found = nodes("How much is the bread?").expect("the port reads a question");
        assert!(!found.is_empty());
        assert!(found[0].starts_with("n0 "), "{found:?}");
        assert!(found.iter().all(|node| node.starts_with('n') && !node.contains(" | ")), "{found:?}");
        let lines = text(&found);
        assert_eq!(lines.lines().count(), found.len());
        assert_eq!(run(&en_text::Request { text: "How much is the bread?".to_string(), json: false }), 0);
    }

    #[test]
    fn graph_answers_in_json() {
        let found = nodes("How much is the bread?").unwrap_or_default();
        check_object(&json_text(&found), &["nodes"]);
    }
}
