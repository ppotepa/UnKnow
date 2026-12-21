//! `lingua LANG constructions list|show`: the constructions of the grammars with their level, direction and meaning. A
//! construction made from a template takes from that template the seq, means, meaning and level it has none of its
//! own, and each answer says which ones it took.

use lingua_compiler::schema::Level;
use lingua_compiler::Package;

use crate::filters::{
    self, dash, direction_name, joined, level_text, meaning_json, recipe_lines, row, tagged, tagged_json,
    template_json, template_text, Options,
};
use crate::json;
use crate::package::{emit_name, nth_line, shown, views, Sources, View};

/// What `constructions list` keeps: every filter given must hold. The level and the meaning are the effective ones.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ConstructionFilter {
    /// The grammar by its emitted name, with or without `.txt`.
    pub grammar: Option<String>,
    pub level: Option<Level>,
    pub missing_meaning: bool,
    pub missing_level: bool,
    /// `input`, `output`, `both`, `lossy` or `none`.
    pub direction: Option<String>,
    /// Constructions with no catalogue id. A template and a block with `params` are never listed.
    pub missing_covers: bool,
    /// Constructions that name this catalogue id.
    pub covers: Option<String>,
}

/// One `constructions` question, as read from the command line.
#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    List { filter: ConstructionFilter, json: bool },
    Show { name: String, json: bool },
}

impl Request {
    pub fn json(&self) -> bool {
        match self {
            Request::List { json, .. } | Request::Show { json, .. } => *json,
        }
    }
}

/// Reads the words after `constructions`: `list` with its filters, or `show NAME`, each with `--json` or without.
pub fn parse(options: &[String]) -> Result<Request, String> {
    let Some((sub, rest)) = options.split_first() else {
        return Err("constructions needs list or show NAME".to_string());
    };
    match sub.as_str() {
        "list" => {
            let (filter, json) = list_options(rest)?;
            Ok(Request::List { filter, json })
        }
        "show" => {
            let Some((name, more)) = rest.split_first() else {
                return Err("constructions show needs NAME".to_string());
            };
            if name.starts_with("--") {
                return Err(format!("constructions show needs NAME, not {name}"));
            }
            let json = filters::json_only(more, "constructions show")?;
            Ok(Request::Show { name: name.clone(), json })
        }
        other => Err(format!("constructions takes list or show, not {other}")),
    }
}

fn list_options(rest: &[String]) -> Result<(ConstructionFilter, bool), String> {
    let mut filter = ConstructionFilter::default();
    let mut json = false;
    let mut options = Options::new(rest);
    while let Some(option) = options.next_option() {
        match option {
            "--grammar" => filter.grammar = Some(options.value(option)?.to_string()),
            "--level" => filter.level = Some(filters::level_value(options.value(option)?)?),
            "--missing-meaning" => filter.missing_meaning = true,
            "--missing-level" => filter.missing_level = true,
            "--direction" => filter.direction = Some(direction_value(options.value(option)?)?),
            "--missing-covers" => filter.missing_covers = true,
            "--covers" => filter.covers = Some(options.value(option)?.to_string()),
            "--json" => json = true,
            other => {
                return Err(format!(
                    "constructions list takes --grammar, --level, --missing-meaning, --missing-level, --direction, --missing-covers, --covers and --json; not {other}"
                ))
            }
        }
    }
    Ok((filter, json))
}

fn direction_value(text: &str) -> Result<String, String> {
    match text {
        "input" | "output" | "both" | "lossy" | "none" => Ok(text.to_string()),
        other => Err(format!("--direction takes input, output, both, lossy or none, not {other}")),
    }
}

/// The answer to a question, or `Err` with the grammar or the construction the package does not hold.
pub fn answer(package: &Package, request: &Request) -> Result<String, String> {
    match request {
        Request::List { filter, json } => list(package, filter, *json),
        Request::Show { name, json } => show(package, name, *json),
    }
}

fn selected(view: &View, filter: &ConstructionFilter) -> bool {
    let level = view.level().map(|(level, _)| level);
    let grammar_ok = match &filter.grammar {
        Some(name) => view.grammar == emit_name(name).as_str(),
        None => true,
    };
    let direction_ok = match &filter.direction {
        Some(wanted) => direction_name(view.direction()) == wanted.as_str(),
        None => true,
    };
    grammar_ok
        && (filter.level.is_none() || level == filter.level)
        && (!filter.missing_meaning || view.head().is_none())
        && (!filter.missing_level || level.is_none())
        && direction_ok
        && (!filter.missing_covers || (view.block.covers.is_empty() && view.block.params.is_empty()))
        && filter.covers.as_ref().is_none_or(|id| view.block.covers.contains(id))
}

/// The constructions that name the catalogue row `id`, in grammar order. Templates are not constructions.
pub fn covering<'a>(package: &'a Package, id: &str) -> Vec<View<'a>> {
    package.grammars.iter().flat_map(views).filter(|view| view.block.covers.iter().any(|named| named == id)).collect()
}

/// `constructions list`: one row a construction: grammar, name, level, direction, means, head, template and the number
/// of catalogue ids it covers.
fn list(package: &Package, filter: &ConstructionFilter, as_json: bool) -> Result<String, String> {
    if let Some(name) = &filter.grammar {
        let emit = emit_name(name);
        if !package.grammars.iter().any(|grammar| grammar.emit == emit) {
            return Err(format!("no grammar named {name}"));
        }
    }
    let rows: Vec<View> = package
        .grammars
        .iter()
        .flat_map(views)
        .filter(|view| selected(view, filter))
        .collect();
    if as_json {
        let items: Vec<String> = rows.iter().map(list_json).collect();
        let count = rows.len().to_string();
        return Ok(format!("{}\n", json::object(&[("count", count), ("rows", json::array(&items))])));
    }
    Ok(rows.iter().map(|view| row(&row_fields(view))).collect())
}

fn row_fields(view: &View) -> Vec<String> {
    vec![
        view.grammar.to_string(),
        view.block.name.clone(),
        dash(view.level().map(|(level, _)| level_text(level)).as_deref()),
        direction_name(view.direction()).to_string(),
        dash(view.means().map(|(means, _)| means)),
        dash(view.head()),
        dash(view.block.template.as_ref().map(|used| used.name.as_str())),
        view.block.covers.len().to_string(),
    ]
}

fn list_json(view: &View) -> String {
    json::object(&[
        ("grammar", json::string(view.grammar)),
        ("name", json::string(&view.block.name)),
        ("level", json::optional(view.level().map(|(level, _)| level_text(level)).as_deref())),
        ("direction", json::string(direction_name(view.direction()))),
        ("means", json::optional(view.means().map(|(means, _)| means))),
        ("head", json::optional(view.head())),
        ("template", json::optional(view.block.template.as_ref().map(|used| used.name.as_str()))),
        ("covers", json::strings(&view.block.covers)),
    ])
}

/// `constructions show NAME`: every construction of that name, in each grammar that has one.
fn show(package: &Package, name: &str, as_json: bool) -> Result<String, String> {
    let sources = Sources::of(package);
    let mut hits: Vec<(View, u32)> = Vec::new();
    for grammar in &package.grammars {
        for view in views(grammar) {
            if view.block.name == name {
                let line = nth_line(sources.text(view.file), &format!("name: \"{name}\""), 0);
                hits.push((view, line));
            }
        }
    }
    if hits.is_empty() {
        return Err(format!("no construction named {name}"));
    }
    if as_json {
        let items: Vec<String> = hits.iter().map(|(view, line)| show_json(package, *view, *line)).collect();
        return Ok(format!("{}\n", json::object(&[("name", json::string(name)), ("matches", json::array(&items))])));
    }
    Ok(hits.iter().map(|(view, line)| show_plain(package, *view, *line)).collect())
}

/// The plain lines of one construction: a key and its value a line. A field the template gives is marked `(template)`.
fn show_plain(package: &Package, view: View, line: u32) -> String {
    let mut out = String::new();
    out.push_str(&row(&["grammar".to_string(), view.grammar.to_string()]));
    out.push_str(&row(&["file".to_string(), format!("{}:{line}", shown(package, view.file))]));
    out.push_str(&row(&["name".to_string(), view.block.name.clone()]));
    out.push_str(&row(&["template".to_string(), template_text(view.block.template.as_ref())]));
    if let Some((seq, from)) = view.seq() {
        out.push_str(&tagged("seq", seq, from));
    }
    if let Some((means, from)) = view.means() {
        out.push_str(&tagged("means", means, from));
    }
    if let Some((recipe, from)) = view.meaning() {
        out.push_str(&recipe_lines(recipe, from));
    }
    if let Some((level, from)) = view.level() {
        out.push_str(&tagged("level", &level_text(level), from));
    }
    out.push_str(&row(&["covers".to_string(), joined(&view.block.covers, " ")]));
    if let Some(penalty) = view.block.penalty {
        out.push_str(&row(&["penalty".to_string(), penalty.to_string()]));
    }
    for example in &view.block.examples {
        out.push_str(&row(&["example".to_string(), example.clone()]));
    }
    out
}

fn show_json(package: &Package, view: View, line: u32) -> String {
    json::object(&[
        ("grammar", json::string(view.grammar)),
        ("file", json::string(&shown(package, view.file))),
        ("line", line.to_string()),
        ("name", json::string(&view.block.name)),
        ("template", template_json(view.block.template.as_ref())),
        ("seq", tagged_json(view.seq().map(|(seq, from)| (seq.to_string(), from)))),
        ("means", tagged_json(view.means().map(|(means, from)| (means.to_string(), from)))),
        ("meaning", meaning_json(view.meaning())),
        ("level", tagged_json(view.level().map(|(level, from)| (level_text(level), from)))),
        ("covers", json::strings(&view.block.covers)),
        ("penalty", view.block.penalty.map_or_else(|| "null".to_string(), |penalty| penalty.to_string())),
        ("examples", json::strings(&view.block.examples)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::package::fixture::{self, check_object};

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    /// Asks the fixture package one `constructions` question, written under `tag`.
    fn ask(tag: &str, words: &[&str]) -> Result<String, String> {
        let package = fixture::package(tag);
        let request = parse(&argv(words)).expect("the question parses");
        answer(&package, &request)
    }

    #[test]
    fn list_all_and_by_each_filter() {
        assert_eq!(ask("c-all", &["list"]).unwrap().lines().count(), 4);
        assert_eq!(
            ask("c-a2", &["list", "--level", "A2"]).unwrap(),
            "grammar.txt\ti-do\tA2\tnone\tclause tell\t-\tstatement\t0\n"
        );
        assert_eq!(ask("c-in", &["list", "--direction", "input"]).unwrap(), "grammar.txt\tgreet\tA1\tinput\t-\tGreet\t-\t1\n");
        assert_eq!(ask("c-ml", &["list", "--missing-level"]).unwrap(), "grammar.txt\tbare\t-\tnone\tnone\t-\t-\t0\n");
        let missing = ask("c-mm", &["list", "--missing-meaning"]).unwrap();
        assert_eq!(missing.lines().count(), 3);
        assert!(missing.contains("grammar.txt\ti-see\tA1\tnone\tnone\t-\t-\t0\n"));
    }

    #[test]
    fn the_covers_column_counts_the_ids_and_the_json_lists_them() {
        let text = ask("c-cov", &["list", "--grammar", "grammar", "--level", "A1"]).unwrap();
        assert!(text.contains("grammar.txt\tgreet\tA1\tinput\t-\tGreet\t-\t1\n"));
        assert!(text.contains("grammar.txt\ti-see\tA1\tnone\tnone\t-\t-\t0\n"));
        let object = ask("c-cov-json", &["list", "--level", "A1", "--json"]).unwrap();
        check_object(&object, &["covers"]);
        assert!(object.contains("\"covers\":[\"a1.function.greeting\"]"));
        assert!(object.contains("\"covers\":[]"));
    }

    #[test]
    fn missing_covers_lists_the_constructions_with_no_id_and_no_template_or_params() {
        let missing = ask("c-mc", &["list", "--missing-covers"]).unwrap();
        assert_eq!(missing.lines().count(), 3);
        assert!(missing.contains("grammar.txt\ti-do\t"));
        assert!(missing.contains("grammar.txt\ti-see\t"));
        assert!(missing.contains("grammar.txt\tbare\t"));
        assert!(!missing.contains("\tgreet\t"));
        assert!(!missing.lines().any(|line| line.starts_with("grammar.txt\tstatement\t")));
    }

    #[test]
    fn covers_lists_the_constructions_that_name_the_id() {
        let named = ask("c-cid", &["list", "--covers", "a1.function.greeting"]).unwrap();
        assert_eq!(named, "grammar.txt\tgreet\tA1\tinput\t-\tGreet\t-\t1\n");
        assert_eq!(ask("c-cnone", &["list", "--covers", "a1.function.farewell"]).unwrap(), "");
        assert!(parse(&argv(&["list", "--covers"])).is_err());
    }

    #[test]
    fn filters_together_and_the_grammar_name_with_or_without_txt() {
        let both = ask("c-both", &["list", "--grammar", "grammar.txt", "--missing-meaning", "--level", "A2"]).unwrap();
        assert_eq!(both.lines().count(), 1);
        assert!(both.starts_with("grammar.txt\ti-do\t"));
        assert_eq!(ask("c-gr", &["list", "--grammar", "grammar", "--level", "A1"]).unwrap().lines().count(), 2);
        assert!(ask("c-no", &["list", "--grammar", "nosuch"]).is_err());
        assert!(parse(&argv(&["list", "--direction", "sideways"])).is_err());
    }

    #[test]
    fn show_a_template_instance_marks_what_it_takes_from_the_template() {
        let text = ask("c-show", &["show", "i-do"]).unwrap();
        assert!(text.contains("template\tstatement with args do\n"));
        assert!(text.contains("seq\tPRON:S AUX:x END\t(template)\n"));
        assert!(text.contains("means\tclause tell\t(template)\n"));
        assert!(text.contains("level\tA2\t(template)\n"));
        assert!(text.contains("example\tI do.\n"));
        assert!(!text.contains("meaning\t"));
        assert!(text.lines().next().unwrap().starts_with("grammar\tgrammar.txt"));
    }

    #[test]
    fn show_a_meaning_and_answer_in_json() {
        let text = ask("c-greet", &["show", "greet"]).unwrap();
        assert!(text.contains("meaning\tGreet\n"));
        assert!(text.contains("bind\tagent <- a : Ref\n"));
        assert!(text.contains("direction\tinput\n"));
        assert!(text.contains("penalty\t2\n"));
        assert!(text.contains("covers\ta1.function.greeting\n"));
        assert!(ask("c-nocov", &["show", "i-see"]).unwrap().contains("covers\t-\n"));
        let object = ask("c-json", &["show", "greet", "--json"]).unwrap();
        check_object(&object, &["name", "matches", "meaning", "direction"]);
        assert!(object.contains("\"direction\":{\"kind\":\"input\",\"reason\":null}"));
        assert!(object.contains("\"covers\":[\"a1.function.greeting\"]"));
        assert!(ask("c-unknown", &["show", "nosuch"]).is_err());
        assert!(ask("c-tpl", &["show", "statement"]).is_err());
    }
}
