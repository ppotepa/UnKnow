//! The lines of `uknown-headless chat --serve` (docs/lingua.md#chat-lab).
//! One line is one event; its fields are separated by a tab.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Hello(u32),
    Say { who: String, text: String },
    Info(String),
    Err(String),
    Why { key: String, value: String },
    Status { key: String, value: String },
    Cmd { name: String, args: String, help: String },
    Opt { key: String, value: String, choices: Vec<String> },
    Choice { value: String, label: String },
    Done,
}

/// One line of the engine. None for an unknown tag or a wrong number of fields.
pub fn parse(line: &str) -> Option<Event> {
    let line = line
        .strip_suffix("\r\n")
        .or_else(|| line.strip_suffix('\n'))
        .unwrap_or(line);
    let fields: Vec<&str> = line.split('\t').collect();
    let (tag, args) = fields.split_first()?;
    match (*tag, args) {
        ("hello", [version]) => version.parse().ok().map(Event::Hello),
        ("say", [who, text]) => Some(Event::Say {
            who: who.to_string(),
            text: text.to_string(),
        }),
        ("info", [text]) => Some(Event::Info(text.to_string())),
        ("err", [text]) => Some(Event::Err(text.to_string())),
        ("why", [key, value]) => Some(Event::Why {
            key: key.to_string(),
            value: value.to_string(),
        }),
        ("status", [key, value]) => Some(Event::Status {
            key: key.to_string(),
            value: value.to_string(),
        }),
        ("cmd", [name, args, help]) => Some(Event::Cmd {
            name: name.to_string(),
            args: args.to_string(),
            help: help.to_string(),
        }),
        ("opt", [key, value, choices]) => Some(Event::Opt {
            key: key.to_string(),
            value: value.to_string(),
            choices: if choices.is_empty() {
                Vec::new()
            } else {
                choices.split(',').map(str::to_string).collect()
            },
        }),
        ("choice", [value, label]) => Some(Event::Choice {
            value: value.to_string(),
            label: label.to_string(),
        }),
        ("done", []) => Some(Event::Done),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hello_say_info_and_err() {
        assert_eq!(parse("hello\t1"), Some(Event::Hello(1)));
        assert_eq!(
            parse("say\tWina\tHello there."),
            Some(Event::Say {
                who: "Wina".to_string(),
                text: "Hello there.".to_string(),
            })
        );
        assert_eq!(parse("info\trebuilt"), Some(Event::Info("rebuilt".to_string())));
        assert_eq!(parse("err\tunknown"), Some(Event::Err("unknown".to_string())));
    }

    #[test]
    fn parses_why_status_and_done() {
        assert_eq!(
            parse("why\tread\tyes"),
            Some(Event::Why {
                key: "read".to_string(),
                value: "yes".to_string(),
            })
        );
        assert_eq!(
            parse("status\tseed\t42"),
            Some(Event::Status {
                key: "seed".to_string(),
                value: "42".to_string(),
            })
        );
        assert_eq!(parse("done"), Some(Event::Done));
    }

    #[test]
    fn parses_cmd_with_empty_fields() {
        assert_eq!(
            parse("cmd\t/who\t\thelp"),
            Some(Event::Cmd {
                name: "/who".to_string(),
                args: String::new(),
                help: "help".to_string(),
            })
        );
    }

    #[test]
    fn parses_opt_with_and_without_choices() {
        assert_eq!(
            parse("opt\tprofile\tfull\tfull,dev"),
            Some(Event::Opt {
                key: "profile".to_string(),
                value: "full".to_string(),
                choices: vec!["full".to_string(), "dev".to_string()],
            })
        );
        assert_eq!(
            parse("opt\tseed\t1\t"),
            Some(Event::Opt {
                key: "seed".to_string(),
                value: "1".to_string(),
                choices: Vec::new(),
            })
        );
    }

    #[test]
    fn parses_choice() {
        assert_eq!(
            parse("choice\twarmth=\tWarmth (0 to 100)"),
            Some(Event::Choice {
                value: "warmth=".to_string(),
                label: "Warmth (0 to 100)".to_string(),
            })
        );
    }

    #[test]
    fn strips_only_the_line_ending() {
        assert_eq!(parse("done\r\n"), Some(Event::Done));
        assert_eq!(parse("done\n"), Some(Event::Done));
        assert_eq!(
            parse("info\tspaces at the end  \n"),
            Some(Event::Info("spaces at the end  ".to_string()))
        );
        assert_eq!(
            parse("say\tWina\t\n"),
            Some(Event::Say {
                who: "Wina".to_string(),
                text: String::new(),
            })
        );
    }

    #[test]
    fn rejects_unknown_tags_and_wrong_field_counts() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("nonsense\tx"), None);
        assert_eq!(parse("hello"), None);
        assert_eq!(parse("hello\tone"), None);
        assert_eq!(parse("hello\t1\t2"), None);
        assert_eq!(parse("say\tWina"), None);
        assert_eq!(parse("say\tWina\ta\tb"), None);
        assert_eq!(parse("info"), None);
        assert_eq!(parse("err\ta\tb"), None);
        assert_eq!(parse("why\tread"), None);
        assert_eq!(parse("status\tseed\t1\t2"), None);
        assert_eq!(parse("cmd\t/who\thelp"), None);
        assert_eq!(parse("opt\tseed\t1"), None);
        assert_eq!(parse("choice\tvalue"), None);
        assert_eq!(parse("done\textra"), None);
    }
}
