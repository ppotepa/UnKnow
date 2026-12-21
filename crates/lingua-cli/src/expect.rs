//! `lingua LANG expect PREFIX [--json]`: what the English grammar allows after a prefix, read by the engine as it was
//! built (the package is compiled into it: rebuild after editing the package). Each line is one open slot of the chart,
//! `construction.role=CLASS` or `construction=CLASS`, sorted; a prefix the engine does not read as a whole gives none.

use lingua::english::dialogue;

use crate::json;

/// One `expect` question, as read from the command line.
#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub prefix: String,
    pub json: bool,
}

/// Reads the words after `expect`: one prefix, and `--json` if asked for.
pub fn parse(options: &[String]) -> Result<Request, String> {
    let mut prefix = None;
    let mut json = false;
    for option in options {
        match option.as_str() {
            "--json" if !json => json = true,
            "--json" => return Err("--json given twice".to_string()),
            other if other.starts_with("--") => return Err(format!("expect takes --json, not {other}")),
            other if prefix.is_some() => return Err(format!("expect takes one PREFIX, not also {other}")),
            other => prefix = Some(other.to_string()),
        }
    }
    Ok(Request { prefix: prefix.ok_or("expect needs a PREFIX")?, json })
}

/// Prints the answer. An empty answer is not an error: the prefix may simply allow nothing more.
pub fn run(request: &Request) -> i32 {
    print!("{}", answer(request));
    0
}

/// The answer as lines, or as one JSON object with the prefix and the list of slots.
pub fn answer(request: &Request) -> String {
    let slots = dialogue::expect(&request.prefix);
    if request.json {
        let fields = [("prefix", json::string(&request.prefix)), ("expect", json::strings(&slots))];
        format!("{}\n", json::object(&fields))
    } else {
        slots.iter().map(|slot| format!("{slot}\n")).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture::check_object;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    /// The English package as built: after "Where is the" the chart opens the destination of a locate-place
    /// construction, whose class is the semantic `Destination` (not a lemma).
    #[test]
    fn expect_after_a_prefix_lists_words() {
        let request = parse(&argv(&["Where is the"])).unwrap();
        let text = answer(&request);
        assert_eq!(text, "locate-place.destination=Destination\n", "{text}");
        assert_eq!(run(&request), 0);
    }

    #[test]
    fn expect_answers_in_json() {
        let request = parse(&argv(&["Where is the", "--json"])).unwrap();
        check_object(&answer(&request), &["prefix", "expect"]);
    }

    #[test]
    fn a_prefix_the_engine_does_not_read_gives_no_slots() {
        let request = parse(&argv(&["Zorblax frobnicates the quux"])).unwrap();
        assert_eq!(answer(&request), "");
    }

    #[test]
    fn bad_use_is_an_error() {
        assert!(parse(&argv(&[])).is_err());
        assert!(parse(&argv(&["a", "b"])).is_err());
        assert!(parse(&argv(&["a", "--json", "--json"])).is_err());
        assert!(parse(&argv(&["a", "--frob"])).is_err());
    }
}
