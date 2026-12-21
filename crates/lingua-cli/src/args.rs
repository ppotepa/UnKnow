//! The command line: `lingua [--root DIR] LANG COMMAND [OPTIONS]`, read by hand. `--root` comes before LANG only.

use std::path::PathBuf;

pub const USAGE: &str = "usage: lingua [--root DIR] LANG compile --emit OUT | LANG validate [--json] | LANG stats [--json]";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Checks the package and writes its tables and texts into the folder `emit`.
    Compile { emit: PathBuf },
    /// Loads and checks the package; prints each problem.
    Validate { json: bool },
    /// Counts what the package holds.
    Stats { json: bool },
}

#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    /// The folder that holds `languages/`; `None` for the nearest one above the current folder.
    pub root: Option<PathBuf>,
    pub lang: String,
    pub command: Command,
}

/// Reads the arguments, without the program name. An error is shown with the usage line and exits with 2.
pub fn parse(argv: &[String]) -> Result<Args, String> {
    let mut index = 0;
    let mut root = None;
    while argv.get(index).map(String::as_str) == Some("--root") {
        let dir = argv.get(index + 1).ok_or("--root needs a folder")?;
        root = Some(PathBuf::from(dir));
        index += 2;
    }
    let lang = argv.get(index).ok_or("missing LANG")?;
    if lang.starts_with("--") {
        return Err(format!("unknown option {lang}"));
    }
    index += 1;
    let name = argv.get(index).ok_or("missing command")?.as_str();
    let options = &argv[index + 1..];
    let command = match name {
        "compile" => Command::Compile { emit: compile_options(options)? },
        "validate" => Command::Validate { json: json_option(options, "validate")? },
        "stats" => Command::Stats { json: json_option(options, "stats")? },
        other => return Err(format!("unknown command {other}")),
    };
    Ok(Args { root, lang: lang.clone(), command })
}

/// The options of `compile`: `--emit OUT`, given once.
fn compile_options(options: &[String]) -> Result<PathBuf, String> {
    let mut emit = None;
    let mut index = 0;
    while index < options.len() {
        match options[index].as_str() {
            "--emit" => {
                let out = options.get(index + 1).ok_or("--emit needs a folder")?;
                if emit.is_some() {
                    return Err("--emit given twice".to_string());
                }
                emit = Some(PathBuf::from(out));
                index += 2;
            }
            other => return Err(format!("compile takes --emit OUT, not {other}")),
        }
    }
    emit.ok_or_else(|| "compile needs --emit OUT".to_string())
}

/// The options of `validate` and `stats`: `--json`, or nothing.
fn json_option(options: &[String], command: &str) -> Result<bool, String> {
    let mut json = false;
    for option in options {
        match option.as_str() {
            "--json" if !json => json = true,
            "--json" => return Err("--json given twice".to_string()),
            other => return Err(format!("{command} takes only --json, not {other}")),
        }
    }
    Ok(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn compile_takes_emit() {
        let args = parse(&argv(&["en", "compile", "--emit", "out"])).unwrap();
        assert_eq!(
            args,
            Args { root: None, lang: "en".to_string(), command: Command::Compile { emit: PathBuf::from("out") } }
        );
    }

    #[test]
    fn compile_without_emit_is_an_error() {
        assert!(parse(&argv(&["en", "compile"])).is_err());
    }

    #[test]
    fn validate_and_stats_take_json() {
        let args = parse(&argv(&["en", "validate", "--json"])).unwrap();
        assert_eq!(args.command, Command::Validate { json: true });
        let args = parse(&argv(&["en", "stats"])).unwrap();
        assert_eq!(args.command, Command::Stats { json: false });
        assert!(parse(&argv(&["en", "stats", "--emit", "x"])).is_err());
    }

    #[test]
    fn root_comes_before_the_language() {
        let args = parse(&argv(&["--root", "F:/work", "en", "stats"])).unwrap();
        assert_eq!(args.root, Some(PathBuf::from("F:/work")));
        assert_eq!(args.lang, "en");
        assert!(parse(&argv(&["--root"])).is_err());
    }

    #[test]
    fn an_unknown_command_is_an_error() {
        assert!(parse(&argv(&["en", "frobnicate"])).is_err());
        assert!(parse(&argv(&[])).is_err());
    }
}
