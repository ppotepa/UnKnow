//! What the questions share: a reader of the options after a command, the values the options take, the names the
//! answers print, the plain row of an answer, and how the values of the schema are printed (plain and JSON): a
//! meaning, a template and a valency pattern.

use std::fmt::Debug;

use lingua_compiler::schema::{Bind, Cat, Comp, Direction, Level, Pattern, Recipe, Register, Require, TemplateUse};

use crate::json;

/// The options after a command, in order. An option that takes a value reads the word after it.
pub struct Options<'a> {
    items: &'a [String],
    at: usize,
}

impl<'a> Options<'a> {
    pub fn new(items: &'a [String]) -> Options<'a> {
        Options { items, at: 0 }
    }

    /// The next option, or `None` at the end of the list.
    pub fn next_option(&mut self) -> Option<&'a str> {
        let items = self.items;
        let item = items.get(self.at)?;
        self.at += 1;
        Some(item.as_str())
    }

    /// The word that follows `option`, which takes a value.
    pub fn value(&mut self, option: &str) -> Result<&'a str, String> {
        let items = self.items;
        let item = items.get(self.at).ok_or_else(|| format!("{option} needs a value"))?;
        self.at += 1;
        Ok(item.as_str())
    }
}

/// The options that only ask for JSON: `--json`, given at most once.
pub fn json_only(options: &[String], command: &str) -> Result<bool, String> {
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

/// `--pos`: a category of the lexicon.
pub fn cat_value(text: &str) -> Result<Cat, String> {
    match text {
        "noun" => Ok(Cat::Noun),
        "verb" => Ok(Cat::Verb),
        "adj" => Ok(Cat::Adj),
        "adv" => Ok(Cat::Adv),
        other => Err(format!("--pos takes noun, verb, adj or adv, not {other}")),
    }
}

/// `--level`: a learner level, A1 to C2, in either case.
pub fn level_value(text: &str) -> Result<Level, String> {
    let upper = text.to_ascii_uppercase();
    match upper.as_str() {
        "A1" => Ok(Level::A1),
        "A2" => Ok(Level::A2),
        "B1" => Ok(Level::B1),
        "B2" => Ok(Level::B2),
        "C1" => Ok(Level::C1),
        "C2" => Ok(Level::C2),
        _ => Err(format!("--level takes A1 to C2, not {text}")),
    }
}

/// `--register`: neutral, formal, informal or slang.
pub fn register_value(text: &str) -> Result<Register, String> {
    match text {
        "neutral" => Ok(Register::Neutral),
        "formal" => Ok(Register::Formal),
        "informal" => Ok(Register::Informal),
        "slang" => Ok(Register::Slang),
        other => Err(format!("--register takes neutral, formal, informal or slang, not {other}")),
    }
}

/// A level as the package writes it: `A1`.
pub fn level_text(level: Level) -> String {
    format!("{level:?}")
}

/// A value of the schema in lower case, as the package writes it: `noun`, `transfer`, `informal`.
pub fn lower<T: Debug>(value: &T) -> String {
    format!("{value:?}").to_ascii_lowercase()
}

/// A field of a plain row: its text, or `-` when there is none.
pub fn dash(value: Option<&str>) -> String {
    value.unwrap_or("-").to_string()
}

/// Items joined by `sep`, or `-` when there are none.
pub fn joined(items: &[String], sep: &str) -> String {
    if items.is_empty() {
        "-".to_string()
    } else {
        items.join(sep)
    }
}

/// One plain row: the fields separated by a tab, and a line end.
pub fn row(fields: &[String]) -> String {
    format!("{}\n", fields.join("\t"))
}

/// A plain row of a field of a construction: its key and value, then `(template)` when the template gives it.
pub fn tagged(key: &str, value: &str, from_template: bool) -> String {
    let mut fields = vec![key.to_string(), value.to_string()];
    if from_template {
        fields.push("(template)".to_string());
    }
    row(&fields)
}

/// The plain lines of a meaning: its head, the labels it ignores, its binds, fixed values, requirements and direction.
pub fn recipe_lines(recipe: &Recipe, from_template: bool) -> String {
    let mut out = tagged("meaning", recipe.head.as_deref().unwrap_or("-"), from_template);
    if !recipe.ignore.is_empty() {
        out.push_str(&tagged("ignore", &recipe.ignore.join(" "), from_template));
    }
    for bind in &recipe.bind {
        out.push_str(&tagged("bind", &bind_text(bind), from_template));
    }
    for fixed in &recipe.fixed {
        out.push_str(&tagged("fixed", &format!("{} = {}", fixed.role, fixed.value), from_template));
    }
    for require in &recipe.require {
        out.push_str(&tagged("require", &require_text(require), from_template));
    }
    if let Some(direction) = &recipe.direction {
        out.push_str(&tagged("direction", &direction_text(direction), from_template));
    }
    out
}

fn bind_text(bind: &Bind) -> String {
    format!("{} <- {} : {}{}", bind.role, bind.from, bind.read, opt_mark(bind.opt))
}

fn require_text(require: &Require) -> String {
    let words: Vec<String> = require.words.iter().map(|word| format!("\"{word}\"")).collect();
    format!("{} = {}{}", require.at, words.join("|"), opt_mark(require.opt))
}

fn opt_mark(opt: bool) -> &'static str {
    if opt {
        " opt"
    } else {
        ""
    }
}

/// A direction as a plain field: `input`, `output`, `both`, or `lossy: REASON`.
fn direction_text(direction: &Direction) -> String {
    match direction {
        Direction::Lossy(reason) => format!("lossy: {reason}"),
        other => direction_name(Some(other)).to_string(),
    }
}

/// A direction as the answers name it: `input`, `output`, `both`, `lossy`, or `none` when there is none.
pub fn direction_name(direction: Option<&Direction>) -> &'static str {
    match direction {
        None => "none",
        Some(Direction::Input) => "input",
        Some(Direction::Output) => "output",
        Some(Direction::Both) => "both",
        Some(Direction::Lossy(_)) => "lossy",
    }
}

/// A template use as a plain field: `statement with args DO base`, or `-`.
pub fn template_text(template: Option<&TemplateUse>) -> String {
    match template {
        Some(used) => format!("{} with args {}", used.name, used.args.join(" ")),
        None => "-".to_string(),
    }
}

/// Where a field of a construction came from, in JSON: `own` or `template`.
fn origin(from_template: bool) -> &'static str {
    if from_template {
        "template"
    } else {
        "own"
    }
}

/// A field of a construction in JSON with where it came from: `{"value":..,"from":..}`, or `null` when it has none.
pub fn tagged_json(value: Option<(String, bool)>) -> String {
    match value {
        None => "null".to_string(),
        Some((value, from_template)) => {
            json::object(&[("value", json::string(&value)), ("from", json::string(origin(from_template)))])
        }
    }
}

/// A template use in JSON: `{"name":..,"args":[..]}`, or `null`.
pub fn template_json(template: Option<&TemplateUse>) -> String {
    match template {
        None => "null".to_string(),
        Some(used) => json::object(&[("name", json::string(&used.name)), ("args", json::strings(&used.args))]),
    }
}

/// A meaning in JSON, with where it came from: its head, ignored labels, binds, fixed values, requirements and direction.
pub fn meaning_json(meaning: Option<(&Recipe, bool)>) -> String {
    let Some((recipe, from_template)) = meaning else {
        return "null".to_string();
    };
    let binds: Vec<String> = recipe
        .bind
        .iter()
        .map(|bind| {
            json::object(&[
                ("role", json::string(&bind.role)),
                ("from", json::string(&bind.from)),
                ("read", json::string(&bind.read)),
                ("opt", bind.opt.to_string()),
            ])
        })
        .collect();
    let fixed: Vec<String> = recipe
        .fixed
        .iter()
        .map(|fixed| json::object(&[("role", json::string(&fixed.role)), ("value", json::string(&fixed.value))]))
        .collect();
    let requires: Vec<String> = recipe
        .require
        .iter()
        .map(|require| {
            json::object(&[
                ("at", json::string(&require.at)),
                ("words", json::strings(&require.words)),
                ("opt", require.opt.to_string()),
            ])
        })
        .collect();
    let direction = match &recipe.direction {
        None => "null".to_string(),
        Some(direction) => json::object(&[
            ("kind", json::string(direction_name(Some(direction)))),
            ("reason", json::optional(lossy_reason(direction))),
        ]),
    };
    json::object(&[
        ("from", json::string(origin(from_template))),
        ("head", json::optional(recipe.head.as_deref())),
        ("ignore", json::strings(&recipe.ignore)),
        ("bind", json::array(&binds)),
        ("fixed", json::array(&fixed)),
        ("require", json::array(&requires)),
        ("direction", direction),
    ])
}

fn lossy_reason(direction: &Direction) -> Option<&str> {
    match direction {
        Direction::Lossy(reason) => Some(reason.as_str()),
        _ => None,
    }
}

/// The complements of a pattern, as the valency file writes them: `Np`, `PpTo`, `Particle:away`.
pub fn comps_of(pattern: &Pattern) -> Vec<String> {
    pattern.comps.iter().map(comp_name).collect()
}

fn comp_name(comp: &Comp) -> String {
    match comp {
        Comp::Particle(word) => format!("Particle:{word}"),
        other => format!("{other:?}"),
    }
}

/// The roles of a pattern in lower case: `theme`, `recipient`.
pub fn roles_of(pattern: &Pattern) -> Vec<String> {
    pattern.roles.iter().map(lower).collect()
}

/// A pattern of a verb in JSON: its complements, its roles and its example.
pub fn pattern_json(pattern: &Pattern) -> String {
    json::object(&[
        ("comps", json::strings(&comps_of(pattern))),
        ("roles", json::strings(&roles_of(pattern))),
        ("example", json::string(&pattern.example)),
    ])
}
