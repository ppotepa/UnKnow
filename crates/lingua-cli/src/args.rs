//! The command line: `lingua [--root DIR] LANG COMMAND [OPTIONS]`, read by hand. `--root` comes before LANG only.

use std::path::PathBuf;

use crate::audit;
use crate::catalogue;
use crate::constructions;
use crate::constructions_add;
use crate::coverage;
use crate::en_text;
use crate::examples;
use crate::expect;
use crate::filters;
use crate::parse;
use crate::readers;
use crate::words;
use crate::words_add;

pub const USAGE: &str = concat!(
    "usage: lingua [--root DIR] LANG compile --emit OUT | LANG validate [--json] | LANG stats [--json]\n",
    "       LANG words list [--pos noun|verb|adj|adv] [--level A1..C2] [--register R] [--concept NAME]\n",
    "                       [--irregular] [--mass] [--forms-only]\n",
    "       LANG words show LEMMA | LANG words search TEXT                     (each with [--json])\n",
    "       LANG words add LEMMA --pos noun|verb|adj|adv --level A1..C2 [--concept NAME] [--plural W] [--past W]\n",
    "                      [--part W] [--mass] [--file REL] [--dry-run] [--json]\n",
    "       LANG constructions list [--grammar NAME] [--level L] [--missing-meaning] [--missing-level] [--direction D]\n",
    "                               [--missing-covers] [--covers ID]\n",
    "       LANG constructions show NAME                                       (each with [--json])\n",
    "       LANG constructions add NAME --grammar NAME --seq \"ITEMS\" --means TEXT --example \"LINE\" [--level L] [--formula WHY]\n",
    "                              [--file REL] [--dry-run] [--json]\n",
    "       LANG catalogue list [--level L] [--area A] [--mark read|written|composed=yes|no] [--uncovered]\n",
    "       LANG catalogue show ID                                             (each with [--json])\n",
    "       LANG audit words [--only KIND]                                     (with [--json])\n",
    "       LANG coverage [--level L] [--pins FILE] [--strict]                 (with [--json])\n",
    "       LANG en parse \"SENTENCE\" [--json]   (the package as the tool was built: rebuild after editing the package)\n",
    "       LANG en expect \"PREFIX\" [--json]    (the slots the English grammar opens after it, as the tool was built)\n",
    "       LANG en generate \"MCL\" [--json]     (the English wording of a message, read back: round-trip same|differs)\n",
    "       LANG en readers FILE (who reads each line of a file, and why no construction does)\n",
    "       LANG en explain \"SENTENCE\" [--json] (the first reading of a line, its gaps, the construction the chart took)\n",
    "       LANG en graph \"SENTENCE\" [--json]   (the MCL graph of a line, one node a line)\n",
    "       LANG test [--construction NAME] [--file REL] [--failing] [--swap] (the package from disk)\n",
    "       LANG levels [--json] | LANG features [--json]\n",
    "       words add and constructions add write one row or block, check the package from disk and take it back when it breaks"
);

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Checks the package and writes its tables and texts into the folder `emit`.
    Compile { emit: PathBuf },
    /// Loads and checks the package; prints each problem.
    Validate { json: bool },
    /// Counts what the package holds.
    Stats { json: bool },
    /// `words list|show|search`: the words of the lexicon.
    Words(words::Request),
    /// `words add`: appends a word row to a lexicon file and checks the package.
    WordsAdd(words_add::Request),
    /// `constructions list|show`: the constructions of the grammars.
    Constructions(constructions::Request),
    /// `constructions add`: appends a construction block to a grammar file and checks the package.
    ConstructionsAdd(constructions_add::Request),
    /// `en expect PREFIX`: the slots the English grammar opens after a prefix.
    Expect(expect::Request),
    /// `en generate MCL`: the English wording of a message, read back.
    Generate(en_text::Request),
    /// `en readers FILE`: which reader reads each line of a file, now and with the constructions first.
    Readers(std::path::PathBuf),
    /// `en explain SENTENCE`: the first reading of a line, its gaps and the construction the chart took.
    Explain(en_text::Request),
    /// `en graph SENTENCE`: the MCL graph of a line, one node a line.
    Graph(en_text::Request),
    /// `catalogue list|show`: the rows of the catalogue of constructions.
    Catalogue(catalogue::Request),
    /// `audit words`: every English word of the lexicon, the core table and the general words, with its verdict.
    Audit(audit::Request),
    /// `coverage`: the catalogue's hand marks against the engine's recorded answers.
    Coverage(coverage::Request),
    /// `parse SENTENCE`: how the engine reads one sentence.
    Parse(parse::Request),
    /// `test`: reads every example of every construction and gives each verdict.
    Test(examples::Request),
    /// `levels`: the words and constructions at each level.
    Levels { json: bool },
    /// `features`: the classes, features and open classes of each grammar.
    Features { json: bool },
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
        "validate" => Command::Validate { json: filters::json_only(options, "validate")? },
        "stats" => Command::Stats { json: filters::json_only(options, "stats")? },
        "words" if options.first().map(String::as_str) == Some("add") => Command::WordsAdd(words_add::parse(&options[1..])?),
        "words" => Command::Words(words::parse(options)?),
        "constructions" if options.first().map(String::as_str) == Some("add") => {
            Command::ConstructionsAdd(constructions_add::parse(&options[1..])?)
        }
        "constructions" => Command::Constructions(constructions::parse(options)?),
        "expect" => Command::Expect(expect::parse(options)?),
        "generate" => Command::Generate(en_text::parse("generate", options)?),
        "explain" => Command::Explain(en_text::parse("explain", options)?),
        "readers" => Command::Readers(readers::parse(options)?),
        "graph" => Command::Graph(en_text::parse("graph", options)?),
        "catalogue" => Command::Catalogue(catalogue::parse(options)?),
        "audit" => Command::Audit(audit::parse(options)?),
        "coverage" => Command::Coverage(coverage::parse(options)?),
        "parse" => Command::Parse(parse::parse(options)?),
        "test" => Command::Test(examples::parse(options)?),
        "levels" => Command::Levels { json: filters::json_only(options, "levels")? },
        "features" => Command::Features { json: filters::json_only(options, "features")? },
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
    fn the_question_commands_parse() {
        let args = parse(&argv(&["en", "words", "list", "--pos", "verb"])).unwrap();
        assert!(matches!(args.command, Command::Words(words::Request::List { .. })));
        assert!(parse(&argv(&["en", "words"])).is_err());
        assert!(parse(&argv(&["en", "constructions", "show"])).is_err());
        assert_eq!(parse(&argv(&["en", "levels", "--json"])).unwrap().command, Command::Levels { json: true });
        assert!(parse(&argv(&["en", "features", "--pos", "x"])).is_err());
    }

    #[test]
    fn the_catalogue_and_coverage_commands_parse() {
        let args = parse(&argv(&["en", "catalogue", "list", "--mark", "read=yes"])).unwrap();
        assert!(matches!(args.command, Command::Catalogue(catalogue::Request::List { .. })));
        assert!(parse(&argv(&["en", "catalogue"])).is_err());
        assert!(parse(&argv(&["en", "catalogue", "show"])).is_err());
        let args = parse(&argv(&["en", "coverage", "--strict"])).unwrap();
        assert!(matches!(args.command, Command::Coverage(coverage::Request { strict: true, .. })));
        assert!(parse(&argv(&["en", "coverage", "--pins"])).is_err());
    }

    #[test]
    fn the_add_and_expect_commands_parse() {
        let args = parse(&argv(&["en", "words", "add", "dog", "--pos", "noun", "--level", "A1"])).unwrap();
        assert!(matches!(args.command, Command::WordsAdd(_)));
        assert!(parse(&argv(&["en", "words", "add"])).is_err());
        let args = parse(&argv(&["en", "constructions", "add", "x", "--grammar", "turns", "--seq", "END", "--means", "m", "--example", "e"])).unwrap();
        assert!(matches!(args.command, Command::ConstructionsAdd(_)));
        let args = parse(&argv(&["en", "expect", "Where is the"])).unwrap();
        assert!(matches!(args.command, Command::Expect(_)));
        assert!(parse(&argv(&["en", "expect"])).is_err());
    }

    #[test]
    fn the_generate_explain_and_graph_commands_parse() {
        let args = parse(&argv(&["en", "generate", "mcl1 Greet sp:speaker | n0 En unknown", "--json"])).unwrap();
        assert!(matches!(args.command, Command::Generate(en_text::Request { json: true, .. })));
        let args = parse(&argv(&["en", "explain", "How much is the bread?"])).unwrap();
        assert!(matches!(args.command, Command::Explain(_)));
        let args = parse(&argv(&["en", "graph", "How much is the bread?"])).unwrap();
        assert!(matches!(args.command, Command::Graph(_)));
        assert!(parse(&argv(&["en", "graph"])).is_err());
        assert!(parse(&argv(&["en", "generate", "a", "b"])).is_err());
    }

    #[test]
    fn an_unknown_command_is_an_error() {
        assert!(parse(&argv(&["en", "frobnicate"])).is_err());
        assert!(parse(&argv(&[])).is_err());
    }
}
