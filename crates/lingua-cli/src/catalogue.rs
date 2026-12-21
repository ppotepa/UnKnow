//! `lingua LANG catalogue list|show`: the catalogue of constructions (`catalogue/*.ron`): each row with its level, area,
//! name, example and the three hand marks `read`, `written` and `composed`. `show` adds the engine's recorded answer to
//! the example, when `examples.tsv` has the row.

use std::fs;

use lingua_compiler::schema::CatalogueRow;
use lingua_compiler::Package;

use crate::constructions;
use crate::filters::{self, dash, joined, Options};
use crate::json;
use crate::package::{nth_line, shown};
use crate::pins::{Pin, Pins};

/// The levels a catalogue row may have: the six of the scale and `FAM`.
const LEVELS: [&str; 7] = ["A1", "A2", "B1", "B2", "C1", "C2", "FAM"];

/// The marks a row carries, by name.
const MARKS: [&str; 3] = ["read", "written", "composed"];

/// What `catalogue list` keeps: every filter given must hold.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub level: Option<String>,
    pub area: Option<String>,
    /// Each `--mark NAME=VALUE` given: the mark `NAME` of the row is `VALUE`.
    pub marks: Vec<(String, String)>,
    /// Rows that no construction covers.
    pub uncovered: bool,
}

/// One `catalogue` question, as read from the command line.
#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    List { filter: Filter, json: bool },
    Show { id: String, json: bool },
}

impl Request {
    pub fn json(&self) -> bool {
        match self {
            Request::List { json, .. } | Request::Show { json, .. } => *json,
        }
    }
}

/// Reads the words after `catalogue`: `list` with its filters, or `show ID`, each with `--json` or without.
pub fn parse(options: &[String]) -> Result<Request, String> {
    let Some((sub, rest)) = options.split_first() else {
        return Err("catalogue needs list or show ID".to_string());
    };
    match sub.as_str() {
        "list" => {
            let (filter, json) = list_options(rest)?;
            Ok(Request::List { filter, json })
        }
        "show" => {
            let Some((id, more)) = rest.split_first() else {
                return Err("catalogue show needs ID".to_string());
            };
            if id.starts_with("--") {
                return Err(format!("catalogue show needs ID, not {id}"));
            }
            let json = filters::json_only(more, "catalogue show")?;
            Ok(Request::Show { id: id.clone(), json })
        }
        other => Err(format!("catalogue takes list or show, not {other}")),
    }
}

fn list_options(rest: &[String]) -> Result<(Filter, bool), String> {
    let mut filter = Filter::default();
    let mut json = false;
    let mut options = Options::new(rest);
    while let Some(option) = options.next_option() {
        match option {
            "--level" => filter.level = Some(level_value(options.value(option)?)?),
            "--area" => filter.area = Some(options.value(option)?.to_string()),
            "--mark" => filter.marks.push(mark_value(options.value(option)?)?),
            "--uncovered" => filter.uncovered = true,
            "--json" => json = true,
            other => {
                return Err(format!(
                    "catalogue list takes --level, --area, --mark, --uncovered and --json; not {other}"
                ))
            }
        }
    }
    Ok((filter, json))
}

/// `--level`: A1 to C2 or FAM, in either case.
pub fn level_value(text: &str) -> Result<String, String> {
    let upper = text.to_ascii_uppercase();
    if LEVELS.contains(&upper.as_str()) {
        Ok(upper)
    } else {
        Err(format!("--level takes A1 to C2 or FAM, not {text}"))
    }
}

/// `--mark`: `read`, `written` or `composed`, then `=`, then `yes` or `no`.
fn mark_value(text: &str) -> Result<(String, String), String> {
    let Some((name, value)) = text.split_once('=') else {
        return Err(format!("--mark takes read|written|composed=yes|no, not {text}"));
    };
    if !MARKS.contains(&name) || !matches!(value, "yes" | "no") {
        return Err(format!("--mark takes read|written|composed=yes|no, not {text}"));
    }
    Ok((name.to_string(), value.to_string()))
}

/// The mark of a row by its name, if the row has it.
pub fn mark_of<'a>(row: &'a CatalogueRow, name: &str) -> Option<&'a str> {
    match name {
        "read" => row.read.as_deref(),
        "written" => row.written.as_deref(),
        "composed" => row.composed.as_deref(),
        _ => None,
    }
}

/// Every row of the catalogue, in the order of its parts.
pub fn all_rows(package: &Package) -> impl Iterator<Item = &CatalogueRow> {
    package.catalogue.iter().flat_map(|(_, part)| part.rows.iter())
}

/// The answer to a question, or `Err` with the area or the id the package does not hold.
pub fn answer(package: &Package, request: &Request) -> Result<String, String> {
    match request {
        Request::List { filter, json } => list(package, filter, *json),
        Request::Show { id, json } => show(package, id, *json),
    }
}

fn selected(row: &CatalogueRow, covered_by: usize, filter: &Filter) -> bool {
    filter.level.as_ref().is_none_or(|level| *level == row.level)
        && filter.area.as_ref().is_none_or(|area| *area == row.area)
        && filter.marks.iter().all(|(name, value)| mark_of(row, name) == Some(value.as_str()))
        && (!filter.uncovered || covered_by == 0)
}

/// `catalogue list`: one row a construction: id, level, area, name, the three marks, the example and the number of
/// constructions that cover the row; then the count.
fn list(package: &Package, filter: &Filter, as_json: bool) -> Result<String, String> {
    if let Some(area) = &filter.area {
        if !all_rows(package).any(|row| row.area == *area) {
            return Err(format!("no area named {area}"));
        }
    }
    let rows: Vec<(&CatalogueRow, usize)> = all_rows(package)
        .map(|row| (row, constructions::covering(package, &row.id).len()))
        .filter(|(row, by)| selected(row, *by, filter))
        .collect();
    let count = rows.len();
    if as_json {
        let items: Vec<String> = rows.iter().map(|(row, by)| list_json(row, *by)).collect();
        return Ok(format!("{}\n", json::object(&[("count", count.to_string()), ("rows", json::array(&items))])));
    }
    let mut out: String = rows.iter().map(|(row, by)| list_row(row, *by)).collect();
    out.push_str(&filters::row(&["count".to_string(), count.to_string()]));
    Ok(out)
}

fn list_row(row: &CatalogueRow, by: usize) -> String {
    filters::row(&[
        row.id.clone(),
        row.level.clone(),
        row.area.clone(),
        row.name.clone(),
        dash(row.read.as_deref()),
        dash(row.written.as_deref()),
        dash(row.composed.as_deref()),
        row.example.clone(),
        by.to_string(),
    ])
}

fn list_json(row: &CatalogueRow, by: usize) -> String {
    json::object(&[
        ("id", json::string(&row.id)),
        ("level", json::string(&row.level)),
        ("area", json::string(&row.area)),
        ("name", json::string(&row.name)),
        ("read", json::optional(row.read.as_deref())),
        ("written", json::optional(row.written.as_deref())),
        ("composed", json::optional(row.composed.as_deref())),
        ("example", json::string(&row.example)),
        ("by", by.to_string()),
    ])
}

/// The constructions that cover a row, each as `file:name`, the file as the answers show it.
fn covering_names(package: &Package, id: &str) -> Vec<String> {
    constructions::covering(package, id)
        .iter()
        .map(|view| format!("{}:{}", shown(package, view.file), view.block.name))
        .collect()
}

/// The error for an id the package does not hold: the ids that share its level and area, when there are any.
fn unknown(package: &Package, id: &str) -> String {
    let parts: Vec<&str> = id.splitn(3, '.').collect();
    if parts.len() < 3 {
        return format!("no catalogue row named {id}");
    }
    let stem = format!("{}.{}.", parts[0], parts[1]);
    let nearest: Vec<&str> = all_rows(package).map(|row| row.id.as_str()).filter(|other| other.starts_with(&stem)).collect();
    if nearest.is_empty() {
        format!("no catalogue row named {id}; no row at level {} and area {}", parts[0], parts[1])
    } else {
        format!("no catalogue row named {id}; nearest: {}", nearest.join(", "))
    }
}

/// `catalogue show ID`: the fields of the row, one a line, and the engine's recorded answer when `examples.tsv` has it.
fn show(package: &Package, id: &str, as_json: bool) -> Result<String, String> {
    let found = package
        .catalogue
        .iter()
        .find_map(|(rel, part)| part.rows.iter().find(|row| row.id == id).map(|row| (rel.as_str(), row)));
    let Some((rel, row)) = found else {
        return Err(unknown(package, id));
    };
    let text = fs::read_to_string(package.root.join(rel)).unwrap_or_default();
    let line = nth_line(&text, &format!("id: \"{id}\""), 0);
    let pins = Pins::read(&package.root.join("examples.tsv"))?;
    let pin = pins.find(&row.area, &row.name, &row.level, &row.example);
    if as_json {
        return Ok(format!("{}\n", show_json(package, rel, row, line, pin)));
    }
    let mut out = String::new();
    out.push_str(&filters::row(&["id".to_string(), row.id.clone()]));
    out.push_str(&filters::row(&["level".to_string(), row.level.clone()]));
    out.push_str(&filters::row(&["area".to_string(), row.area.clone()]));
    out.push_str(&filters::row(&["name".to_string(), row.name.clone()]));
    out.push_str(&filters::row(&["example".to_string(), row.example.clone()]));
    for mark in MARKS {
        out.push_str(&filters::row(&[mark.to_string(), dash(mark_of(row, mark))]));
    }
    out.push_str(&filters::row(&["file".to_string(), format!("{}:{line}", shown(package, rel))]));
    out.push_str(&filters::row(&["by".to_string(), joined(&covering_names(package, id), " ")]));
    if let Some(pin) = pin {
        out.push_str(&filters::row(&["engine".to_string(), pin.state.clone(), pin.act.clone()]));
        out.push_str(&filters::row(&["mcl".to_string(), pin.mcl.clone()]));
    }
    Ok(out)
}

fn show_json(package: &Package, rel: &str, row: &CatalogueRow, line: u32, pin: Option<&Pin>) -> String {
    let engine = match pin {
        None => "null".to_string(),
        Some(pin) => json::object(&[
            ("state", json::string(&pin.state)),
            ("act", json::string(&pin.act)),
            ("mcl", json::string(&pin.mcl)),
        ]),
    };
    json::object(&[
        ("id", json::string(&row.id)),
        ("level", json::string(&row.level)),
        ("area", json::string(&row.area)),
        ("name", json::string(&row.name)),
        ("example", json::string(&row.example)),
        ("read", json::optional(row.read.as_deref())),
        ("written", json::optional(row.written.as_deref())),
        ("composed", json::optional(row.composed.as_deref())),
        ("file", json::string(&shown(package, rel))),
        ("line", line.to_string()),
        ("by", json::strings(&covering_names(package, &row.id))),
        ("engine", engine),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture::{self, check_object};

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    /// Asks the fixture package one `catalogue` question, written under `tag`.
    fn ask(tag: &str, words: &[&str]) -> Result<String, String> {
        let package = fixture::package(tag);
        let request = parse(&argv(words)).expect("the question parses");
        answer(&package, &request)
    }

    #[test]
    fn list_all_then_the_count_last() {
        let text = ask("cat-all", &["list"]).unwrap();
        assert_eq!(text.lines().count(), 8);
        assert!(text.starts_with("a1.function.greeting\tA1\tfunction\tgreeting\tyes\tyes\tyes\tHello.\t1\n"));
        assert!(text.contains("a1.function.farewell\tA1\tfunction\tfarewell\tyes\tno\t-\tGoodbye.\t0\n"));
        assert!(text.ends_with("count\t7\n"));
    }

    #[test]
    fn list_by_level_area_and_mark_all_hold_together() {
        assert_eq!(ask("cat-a2", &["list", "--level", "a2"]).unwrap().lines().count(), 4);
        assert_eq!(ask("cat-act", &["list", "--area", "act"]).unwrap().lines().count(), 4);
        let read_yes = ask("cat-my", &["list", "--mark", "read=yes"]).unwrap();
        assert_eq!(read_yes.lines().count(), 6);
        let both = ask("cat-both", &["list", "--mark", "read=yes", "--mark", "written=no"]).unwrap();
        assert!(both.contains("a1.function.farewell\t") && both.contains("a2.emphasis.wh-cleft\t"));
        assert!(both.ends_with("count\t2\n"));
        assert_eq!(ask("cat-none", &["list", "--level", "FAM"]).unwrap(), "count\t0\n");
    }

    #[test]
    fn uncovered_rows_are_those_no_construction_names() {
        let all = ask("cat-unc", &["list", "--uncovered"]).unwrap();
        assert_eq!(all.lines().count(), 7);
        assert!(!all.contains("a1.function.greeting\t"));
        assert!(all.ends_with("count\t6\n"));
        let a1 = ask("cat-unc-a1", &["list", "--uncovered", "--level", "A1"]).unwrap();
        assert!(a1.ends_with("count\t3\n"));
        assert!(!ask("cat-unc-by", &["list", "--level", "A1"]).unwrap().contains("\tHello.\t0\n"));
    }

    #[test]
    fn list_json_has_the_count_and_the_marks_or_null() {
        let text = ask("cat-json", &["list", "--level", "A1", "--json"]).unwrap();
        check_object(&text, &["count", "rows", "id", "read", "composed"]);
        assert!(text.contains("\"count\":4"));
        assert!(text.contains("\"composed\":null"));
    }

    #[test]
    fn a_bad_option_level_mark_or_area_is_an_error() {
        assert!(parse(&argv(&["list", "--level", "Z9"])).is_err());
        assert!(parse(&argv(&["list", "--mark", "read=maybe"])).is_err());
        assert!(parse(&argv(&["list", "--mark", "spoken=yes"])).is_err());
        assert!(parse(&argv(&["list", "--frob"])).is_err());
        assert!(ask("cat-area", &["list", "--area", "nosuch"]).is_err());
    }

    #[test]
    fn show_a_row_with_its_engine_answer() {
        let text = ask("cat-show", &["show", "a1.function.farewell"]).unwrap();
        assert!(text.contains("id\ta1.function.farewell\n"));
        assert!(text.contains("written\tno\n"));
        assert!(text.contains("composed\t-\n"));
        assert!(text.contains("file\t"));
        assert!(text.contains("engine\tnone\tFarewell\n"));
        assert!(text.contains("mcl\tmcl1 Farewell\n"));
        let covered = ask("cat-by", &["show", "a1.function.greeting"]).unwrap();
        assert!(covered.lines().any(|line| line.starts_with("by\t") && line.ends_with(":greet")));
        assert!(text.contains("by\t-\n"));
        let by_json = ask("cat-by-json", &["show", "a1.function.greeting", "--json"]).unwrap();
        assert!(by_json.contains("\"by\":[\""));
        assert!(by_json.contains(":greet\"]"));
        let object = ask("cat-show-json", &["show", "a1.act.no-thanks", "--json"]).unwrap();
        check_object(&object, &["id", "file", "line", "engine", "state"]);
        assert!(object.contains("\"engine\":{\"state\":\"none\""));
    }

    #[test]
    fn a_row_the_file_does_not_have_shows_no_engine_line() {
        let text = ask("cat-gap", &["show", "a2.emphasis.wh-cleft"]).unwrap();
        assert!(!text.contains("engine\t"));
        let object = ask("cat-gap-json", &["show", "a2.emphasis.wh-cleft", "--json"]).unwrap();
        assert!(object.contains("\"engine\":null"));
    }

    #[test]
    fn an_unknown_id_names_the_nearest_ids_of_its_level_and_area() {
        let error = ask("cat-near", &["show", "a1.function.farewel"]).unwrap_err();
        assert!(error.contains("nearest: a1.function.greeting, a1.function.farewell"), "{error}");
        let none = ask("cat-far", &["show", "c2.nosuch.row"]).unwrap_err();
        assert!(none.contains("no row at level c2 and area nosuch"), "{none}");
        assert!(parse(&argv(&["show"])).is_err());
    }
}
