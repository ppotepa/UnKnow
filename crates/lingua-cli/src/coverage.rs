//! `lingua LANG coverage [--level L] [--pins FILE] [--strict] [--json]`: joins each catalogue row with the engine's recorded
//! answer to its example (`examples.tsv`, read, not run), counts the states per level, and lists where the hand mark
//! `read` and the engine disagree: `yes` against `none`, or `no` against `read` or `weak`. A `weak` answer counts as read
//! in the comparison; its rows are also listed apart. The text ends with the rows that a construction covers, a level a
//! line and the total a line. Exit 0, or with `--strict` 1 when a row is missing from the file.

use std::path::{Path, PathBuf};

use lingua_compiler::schema::CatalogueRow;
use lingua_compiler::{load, Package};

use crate::catalogue::{all_rows, level_value, mark_of};
use crate::constructions::covering;
use crate::filters::{dash, row, Options};
use crate::json;
use crate::package;
use crate::pins::{Pin, Pins};

/// The levels, in the order the table prints them.
const LEVELS: [&str; 7] = ["A1", "A2", "B1", "B2", "C1", "C2", "FAM"];

/// One `coverage` question, as read from the command line.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub level: Option<String>,
    /// The recorded answers; `None` for `examples.tsv` in the package folder.
    pub pins: Option<PathBuf>,
    pub strict: bool,
    pub json: bool,
}

/// Reads the options after `coverage`.
pub fn parse(options: &[String]) -> Result<Request, String> {
    let mut request = Request::default();
    let mut reader = Options::new(options);
    while let Some(option) = reader.next_option() {
        match option {
            "--level" => request.level = Some(level_value(reader.value(option)?)?),
            "--pins" => request.pins = Some(PathBuf::from(reader.value(option)?)),
            "--strict" => request.strict = true,
            "--json" => request.json = true,
            other => return Err(format!("coverage takes --level, --pins, --strict and --json; not {other}")),
        }
    }
    Ok(request)
}

/// Whether a hand mark `read` disagrees with the engine's state: `yes` against `none`, or `no` against `read` or `weak`.
pub fn disagrees(mark: &str, state: &str) -> bool {
    matches!((mark, state), ("yes", "none") | ("no", "read") | ("no", "weak"))
}

/// The states of a set of rows, and the rows that have no recorded answer.
#[derive(Default, Clone, Copy)]
struct Counts {
    rows: usize,
    read: usize,
    weak: usize,
    none: usize,
    missing: usize,
}

impl Counts {
    fn add(&mut self, pin: Option<&Pin>) {
        self.rows += 1;
        match pin.map(|pin| pin.state.as_str()) {
            Some("read") => self.read += 1,
            Some("weak") => self.weak += 1,
            // The file holds only `read`, `weak` or `none`; anything else left is `none`.
            Some(_) => self.none += 1,
            None => self.missing += 1,
        }
    }

    fn fields(&self) -> [usize; 5] {
        [self.rows, self.read, self.weak, self.none, self.missing]
    }

    fn json(&self) -> String {
        json::object(&[
            ("rows", self.rows.to_string()),
            ("read", self.read.to_string()),
            ("weak", self.weak.to_string()),
            ("none", self.none.to_string()),
            ("missing", self.missing.to_string()),
        ])
    }
}

/// A catalogue row with its recorded answer, if the file has one, and whether a construction covers it.
struct Joined<'a> {
    row: &'a CatalogueRow,
    pin: Option<&'a Pin>,
    covered: bool,
}

impl Joined<'_> {
    fn disagrees(&self) -> bool {
        match (self.pin, mark_of(self.row, "read")) {
            (Some(pin), Some(mark)) => disagrees(mark, &pin.state),
            _ => false,
        }
    }

    fn engine(&self) -> &str {
        self.pin.map_or("missing", |pin| pin.state.as_str())
    }

    fn plain(&self) -> String {
        row(&[
            self.row.id.clone(),
            dash(mark_of(self.row, "read")),
            self.engine().to_string(),
            self.row.example.clone(),
        ])
    }

    fn json(&self) -> String {
        json::object(&[
            ("id", json::string(&self.row.id)),
            ("mark", json::optional(mark_of(self.row, "read"))),
            ("engine", json::optional(self.pin.map(|pin| pin.state.as_str()))),
            ("example", json::string(&self.row.example)),
        ])
    }
}

/// The answer text, and how many rows have no recorded answer (for `--strict`).
pub struct Outcome {
    pub text: String,
    pub missing: usize,
}

/// The coverage of the catalogue, or `Err` when the recorded answers cannot be read.
pub fn answer(package: &Package, request: &Request) -> Result<Outcome, String> {
    let path = request.pins.clone().unwrap_or_else(|| package.root.join("examples.tsv"));
    let pins = Pins::read(&path)?;
    let joined: Vec<Joined> = all_rows(package)
        .filter(|row| request.level.as_ref().is_none_or(|level| *level == row.level))
        .map(|row| Joined {
            row,
            pin: pins.find(&row.area, &row.name, &row.level, &row.example),
            covered: !covering(package, &row.id).is_empty(),
        })
        .collect();

    let mut total = Counts::default();
    for item in &joined {
        total.add(item.pin);
    }
    let per_level: Vec<(&str, Counts)> = LEVELS
        .iter()
        .filter_map(|level| {
            let mut counts = Counts::default();
            for item in joined.iter().filter(|item| item.row.level == *level) {
                counts.add(item.pin);
            }
            (counts.rows > 0).then_some((*level, counts))
        })
        .collect();
    let disagreements: Vec<&Joined> = joined.iter().filter(|item| item.disagrees()).collect();
    let weak: Vec<&Joined> = joined.iter().filter(|item| item.pin.is_some_and(|pin| pin.state == "weak")).collect();
    let missing: Vec<&Joined> = joined.iter().filter(|item| item.pin.is_none()).collect();

    let text = if request.json {
        let levels: Vec<String> = per_level
            .iter()
            .map(|(level, counts)| {
                let mut fields = vec![("level", json::string(level))];
                fields.extend(counts_pairs(counts));
                json::object(&fields)
            })
            .collect();
        let list = |items: &[&Joined]| {
            let rows: Vec<String> = items.iter().map(|item| item.json()).collect();
            json::object(&[("count", items.len().to_string()), ("rows", json::array(&rows))])
        };
        format!(
            "{}\n",
            json::object(&[
                ("levels", json::array(&levels)),
                ("total", total.json()),
                ("disagreements", list(&disagreements)),
                ("weak", list(&weak)),
                ("missing", list(&missing)),
            ])
        )
    } else {
        let mut out = row(&["level", "rows", "read", "weak", "none", "missing"].map(String::from));
        for (level, counts) in &per_level {
            out.push_str(&table_row(level, counts));
        }
        out.push_str(&table_row("total", &total));
        out.push_str(&row(&["disagreements".to_string(), disagreements.len().to_string()]));
        out.extend(disagreements.iter().map(|item| item.plain()));
        out.push_str(&row(&["weak".to_string(), weak.len().to_string()]));
        out.extend(weak.iter().map(|item| item.plain()));
        out.push_str(&row(&["missing".to_string(), missing.len().to_string()]));
        out.extend(missing.iter().map(|item| item.plain()));
        for (level, _) in &per_level {
            let items: Vec<&Joined> = joined.iter().filter(|item| item.row.level == *level).collect();
            out.push_str(&covered_row(level, &items));
        }
        let everything: Vec<&Joined> = joined.iter().collect();
        out.push_str(&covered_row("total", &everything));
        out
    };
    Ok(Outcome { text, missing: missing.len() })
}

/// `covered LEVEL rows with-a-construction`: how many of the rows of a level a construction covers.
fn covered_row(name: &str, items: &[&Joined]) -> String {
    let with = items.iter().filter(|item| item.covered).count();
    row(&["covered".to_string(), name.to_string(), items.len().to_string(), with.to_string()])
}

/// The counts of a level as the table and JSON name them, in order.
fn counts_pairs(counts: &Counts) -> Vec<(&'static str, String)> {
    let names = ["rows", "read", "weak", "none", "missing"];
    names.into_iter().zip(counts.fields().map(|value| value.to_string())).collect()
}

fn table_row(name: &str, counts: &Counts) -> String {
    let mut fields = vec![name.to_string()];
    fields.extend(counts.fields().map(|value| value.to_string()));
    row(&fields)
}

/// Runs the question on the package folder: prints the answer and returns the exit code. An unreadable package prints
/// its problems and exits 1; a recorded-answer file that cannot be read exits 2.
pub fn run(dir: &Path, request: &Request) -> i32 {
    let package = match load(dir) {
        Ok(package) => package,
        Err(problems) => {
            package::print_problems(&problems, request.json);
            return 1;
        }
    };
    match answer(&package, request) {
        Ok(outcome) => {
            print!("{}", outcome.text);
            if request.strict && outcome.missing > 0 {
                1
            } else {
                0
            }
        }
        Err(message) => {
            eprintln!("lingua: {message}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture::{self, check_object};

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    fn ask(tag: &str, words: &[&str]) -> Result<Outcome, String> {
        let package = fixture::package(tag);
        let request = parse(&argv(words)).expect("the question parses");
        answer(&package, &request)
    }

    #[test]
    fn the_table_counts_each_state_per_level_and_in_total() {
        let outcome = ask("cov-all", &[]).unwrap();
        assert!(outcome.text.starts_with("level\trows\tread\tweak\tnone\tmissing\n"));
        assert!(outcome.text.contains("A1\t4\t1\t1\t2\t0\n"));
        assert!(outcome.text.contains("A2\t3\t1\t0\t1\t1\n"));
        assert!(outcome.text.contains("total\t7\t2\t1\t3\t1\n"));
        assert_eq!(outcome.missing, 1);
    }

    #[test]
    fn the_covered_lines_come_last_a_level_a_line_then_the_total() {
        let text = ask("cov-covered", &[]).unwrap().text;
        assert!(text.contains("covered\tA1\t4\t1\n"));
        assert!(text.contains("covered\tA2\t3\t0\n"));
        assert!(!text.contains("covered\tB1\t"));
        assert!(text.ends_with("covered\ttotal\t7\t1\n"));
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines[lines.len() - 3].starts_with("covered\tA1\t"));
        assert!(lines[lines.len() - 2].starts_with("covered\tA2\t"));
    }

    #[test]
    fn a_level_filter_narrows_the_covered_lines_too() {
        let text = ask("cov-covered-a1", &["--level", "A1"]).unwrap().text;
        assert!(text.ends_with("covered\tA1\t4\t1\ncovered\ttotal\t4\t1\n"));
        assert!(!text.contains("covered\tA2\t"));
    }

    #[test]
    fn the_disagreement_weak_and_missing_rows_are_listed_one_a_line() {
        let text = ask("cov-lists", &[]).unwrap().text;
        assert!(text.contains("disagreements\t1\na1.function.farewell\tyes\tnone\tGoodbye.\n"));
        assert!(text.contains("weak\t1\na1.act.sorry\tyes\tweak\tSorry.\n"));
        assert!(text.contains("missing\t1\na2.emphasis.wh-cleft\tyes\tmissing\tWhat I need is bread.\n"));
        assert!(!text.contains("a1.act.no-thanks\tno\tnone"));
    }

    #[test]
    fn a_level_filter_narrows_the_table_and_the_lists() {
        let text = ask("cov-a2", &["--level", "a2"]).unwrap().text;
        assert!(!text.contains("A1\t"));
        assert!(text.contains("total\t3\t1\t0\t1\t1\n"));
        assert!(text.contains("disagreements\t0\n"));
        assert!(text.contains("missing\t1\n"));
    }

    #[test]
    fn the_json_has_the_levels_total_and_the_three_lists() {
        let text = ask("cov-json", &["--json"]).unwrap().text;
        check_object(&text, &["levels", "total", "disagreements", "weak", "missing", "count", "engine"]);
        assert!(text.contains("\"engine\":null"));
        assert!(text.contains("\"total\":{\"rows\":7,\"read\":2,\"weak\":1,\"none\":3,\"missing\":1}"));
    }

    #[test]
    fn only_the_stated_pairs_disagree() {
        assert!(disagrees("yes", "none"));
        assert!(disagrees("no", "read"));
        assert!(disagrees("no", "weak"));
        assert!(!disagrees("yes", "read"));
        assert!(!disagrees("yes", "weak"));
        assert!(!disagrees("no", "none"));
        assert!(!disagrees("maybe", "none"));
    }

    #[test]
    fn strict_exits_1_only_when_a_row_is_missing() {
        let dir = fixture::write("cov-strict");
        assert_eq!(run(&dir, &parse(&argv(&["--strict"])).unwrap()), 1);
        assert_eq!(run(&dir, &parse(&argv(&[])).unwrap()), 0);
        assert_eq!(run(&dir, &parse(&argv(&["--strict", "--level", "A1"])).unwrap()), 0);
    }

    #[test]
    fn a_pins_file_that_cannot_be_read_is_an_error_and_exit_2() {
        let missing = std::env::temp_dir().join("lingua-cli-no-such-pins.tsv");
        let request = Request { pins: Some(missing), ..Request::default() };
        let dir = fixture::write("cov-nopins");
        assert!(answer(&fixture::package("cov-nopins-a"), &request).is_err());
        assert_eq!(run(&dir, &request), 2);
    }

    #[test]
    fn bad_options_are_errors() {
        assert!(parse(&argv(&["--level", "Z9"])).is_err());
        assert!(parse(&argv(&["--pins"])).is_err());
        assert!(parse(&argv(&["--frob"])).is_err());
        assert_eq!(parse(&argv(&["--strict", "--json"])).unwrap(), Request { strict: true, json: true, ..Request::default() });
    }
}
