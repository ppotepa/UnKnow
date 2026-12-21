//! The options of the `en` commands that take one text: `lingua en COMMAND "TEXT" [--json]` (`generate`, `explain`,
//! `graph`). The text is one argument; `--json` asks for one JSON object instead of lines.

/// One question with one text, as read from the command line.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub text: String,
    pub json: bool,
}

/// Reads the words after the command name: one text, and `--json` if asked for. `command` names the command in errors.
pub fn parse(command: &str, options: &[String]) -> Result<Request, String> {
    let mut text = None;
    let mut json = false;
    for option in options {
        match option.as_str() {
            "--json" if !json => json = true,
            "--json" => return Err("--json given twice".to_string()),
            other if other.starts_with("--") => return Err(format!("{command} takes --json, not {other}")),
            other if text.is_some() => return Err(format!("{command} takes one TEXT, not also {other}")),
            other => text = Some(other.to_string()),
        }
    }
    Ok(Request { text: text.ok_or(format!("{command} needs a TEXT"))?, json })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn one_text_and_json_are_read() {
        assert_eq!(parse("explain", &argv(&["Hello.", "--json"])).unwrap(), Request { text: "Hello.".to_string(), json: true });
        assert_eq!(parse("graph", &argv(&["Hello."])).unwrap(), Request { text: "Hello.".to_string(), json: false });
    }

    #[test]
    fn bad_use_is_an_error() {
        assert!(parse("graph", &argv(&[])).is_err());
        assert!(parse("graph", &argv(&["a", "b"])).is_err());
        assert!(parse("graph", &argv(&["a", "--json", "--json"])).is_err());
        assert!(parse("graph", &argv(&["a", "--frob"])).is_err());
    }
}
