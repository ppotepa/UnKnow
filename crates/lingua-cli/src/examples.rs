//! `lingua en test [--construction NAME] [--file REL] [--failing] [--swap]`: reads every example sentence of every construction (a
//! block without `params`) with the reader of `parse`, and prints one line a sentence:
//! `FILE<TAB>CONSTRUCTION<TAB>VERDICT<TAB>SENTENCE<TAB>BEST MESSAGE`. The verdict is `read` when a message has a weight of
//! `READ_AT` or more, `weak` when a message has less, and `none` when the reader gives none. Then the counts of the
//! selection: `count<TAB>read<TAB>N`, `count<TAB>weak<TAB>N`, `count<TAB>none<TAB>N`. `--failing` drops the `read` lines.
//! `--swap` reads each example again with one of its words exchanged for another of the same class (see `swap`).
//! The package is loaded from disk, as `coverage` loads it; the reader has the package as it was built (see `parse`).
//! Exit 0 whenever the package loads: a sentence that is not read is a finding, not a failure of the tool.

use std::path::Path;

use lingua_compiler::Package;

use crate::package;
use crate::parse::{read_sentence, Reading};

/// The weight from which a message counts as `read`: the limit of `english::graph::inventory` and of `lingua-bench`,
/// so that this command, `coverage` and `examples.tsv` name one sentence the same way.
pub const READ_AT: u8 = 50;

/// One `test` question, as read from the command line.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub construction: Option<String>,
    pub file: Option<String>,
    pub failing: bool,
    pub swap: bool,
}

/// Reads the options after `test`.
pub fn parse(options: &[String]) -> Result<Request, String> {
    let mut request = Request::default();
    let mut reader = crate::filters::Options::new(options);
    while let Some(option) = reader.next_option() {
        match option {
            "--construction" => request.construction = Some(reader.value(option)?.to_string()),
            "--file" => request.file = Some(reader.value(option)?.to_string()),
            "--failing" => request.failing = true,
            "--swap" => request.swap = true,
            other => return Err(format!("test takes --construction, --file, --failing and --swap; not {other}")),
        }
    }
    Ok(request)
}

/// The verdict of a reading: `read`, `weak` or `none`.
pub fn verdict(reading: &Reading) -> &'static str {
    match reading.messages.iter().map(|m| m.weight).max() {
        None => "none",
        Some(weight) if weight >= READ_AT => "read",
        Some(_) => "weak",
    }
}

/// One example sentence and the construction it belongs to.
pub struct Example {
    pub file: String,
    pub construction: String,
    pub sentence: String,
}

/// Every example of every construction of the package, in the order of its grammars and files.
fn examples(package: &Package) -> Vec<Example> {
    let mut found = Vec::new();
    for grammar in &package.grammars {
        for view in package::views(grammar) {
            if !view.block.params.is_empty() {
                continue;
            }
            for sentence in &view.block.examples {
                found.push(Example {
                    file: view.file.to_string(),
                    construction: view.block.name.clone(),
                    sentence: sentence.clone(),
                });
            }
        }
    }
    found
}

/// The lines and the summary, or `Err` when the name or the file is not in the package.
pub fn answer(package: &Package, request: &Request) -> Result<String, String> {
    let files: Vec<&str> = package.grammars.iter().flat_map(|g| g.files.iter().map(|(rel, _)| rel.as_str())).collect();
    if let Some(file) = &request.file {
        if !files.contains(&file.as_str()) {
            return Err(format!("no grammar file named {file}"));
        }
    }
    let all = examples(package);
    if let Some(name) = &request.construction {
        if !all.iter().any(|e| e.construction == *name) {
            return Err(format!("no construction named {name} with examples"));
        }
    }
    let selected = all.iter().filter(|e| {
        request.construction.as_ref().is_none_or(|name| *name == e.construction)
            && request.file.as_ref().is_none_or(|file| *file == e.file)
    });
    if request.swap {
        return Ok(crate::swap::answer(package, selected, request.failing));
    }
    let (mut read, mut weak, mut none) = (0usize, 0usize, 0usize);
    let mut out = String::new();
    for example in selected {
        let reading = read_sentence(&example.sentence);
        let verdict = verdict(&reading);
        match verdict {
            "read" => read += 1,
            "weak" => weak += 1,
            _ => none += 1,
        }
        if request.failing && verdict == "read" {
            continue;
        }
        let best = reading.messages.first().map_or("-".to_string(), |m| m.text.clone());
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            example.file,
            example.construction,
            verdict,
            example.sentence.replace(['\t', '\n', '\r'], " "),
            best
        ));
    }
    out.push_str(&format!("count\tread\t{read}\ncount\tweak\t{weak}\ncount\tnone\t{none}\n"));
    Ok(out)
}

/// Loads the package from `dir`, prints the answer and returns the exit code (see the module note).
pub fn run(dir: &Path, request: &Request) -> i32 {
    package::run_on(dir, false, |package| answer(package, request))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture;

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    fn ask(tag: &str, words: &[&str]) -> Result<String, String> {
        let package = fixture::package(tag);
        answer(&package, &parse(&argv(words)).expect("the question parses"))
    }

    /// The count lines of an answer, as `(verdict, n)`.
    fn counts(text: &str) -> Vec<(String, usize)> {
        text.lines()
            .filter_map(|line| {
                let f: Vec<&str> = line.split('\t').collect();
                (f.len() == 3 && f[0] == "count").then(|| (f[1].to_string(), f[2].parse().unwrap()))
            })
            .collect()
    }

    fn sentence_lines(text: &str) -> Vec<&str> {
        text.lines().filter(|line| !line.starts_with("count\t")).collect()
    }

    #[test]
    fn every_example_of_every_construction_without_params_is_read_once() {
        // The fixture's two examples: `i-do` ("I do.") and `i-see` ("I see."). The template has no example.
        let text = ask("ex-all", &[]).unwrap();
        assert_eq!(sentence_lines(&text).len(), 2);
        let total: usize = counts(&text).iter().map(|(_, n)| n).sum();
        assert_eq!(total, 2);
        assert_eq!(counts(&text).iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(), ["read", "weak", "none"]);
        assert!(sentence_lines(&text).iter().all(|line| line.starts_with("constructions/one.ron\t")));
    }

    #[test]
    fn the_construction_and_file_filters_narrow_the_list() {
        let one = ask("ex-one", &["--construction", "i-see"]).unwrap();
        assert_eq!(sentence_lines(&one).len(), 1);
        assert!(sentence_lines(&one)[0].contains("\ti-see\t"));
        let file = ask("ex-file", &["--file", "constructions/one.ron"]).unwrap();
        assert_eq!(sentence_lines(&file).len(), 2);
        assert!(ask("ex-bad-name", &["--construction", "nope"]).is_err());
        assert!(ask("ex-bad-file", &["--file", "nope.ron"]).is_err());
    }

    #[test]
    fn failing_drops_the_read_lines_and_keeps_the_counts() {
        let all = ask("ex-f0", &[]).unwrap();
        let failing = ask("ex-f1", &["--failing"]).unwrap();
        let read_lines = sentence_lines(&all).iter().filter(|line| line.split('\t').nth(2) == Some("read")).count();
        assert_eq!(sentence_lines(&failing).len(), sentence_lines(&all).len() - read_lines);
        assert!(sentence_lines(&failing).iter().all(|line| line.split('\t').nth(2) != Some("read")));
        assert_eq!(counts(&failing), counts(&all));
    }

    #[test]
    fn the_verdict_limit_is_the_inventory_s() {
        assert_eq!(READ_AT, 50);
        assert_eq!(parse(&argv(&["--frob"])), Err("test takes --construction, --file, --failing and --swap; not --frob".to_string()));
        assert_eq!(parse(&argv(&["--file"])), Err("--file needs a value".to_string()));
    }
}
