//! Reads the text of a grammar line by line and compiles it into rules, productions and constructions.
//! The syntax is described in the crate comment (lib.rs).

use crate::{Given, Grammar, Sym};

mod resolve;

/// The most features a token can have: one bit each in a `u64`.
const MAX_FEATURES: usize = 64;
/// The most sequences one alternative (or one construction) may expand to.
const MAX_SEQUENCES: usize = 256;

/// The fields of a block as read: `seq`, `means`, `level` and `penalty` once (a later one replaces),
/// `example` repeated, and any other key in `other`.
#[derive(Clone, Debug, Default)]
struct Fields {
    seq: Option<(usize, String)>,
    means: Option<String>,
    level: Option<String>,
    penalty: Option<u32>,
    examples: Vec<String>,
    /// The meaning-recipe lines (`meaning`, `bind`, `fixed`, `require`, `direction`) as written, with their lines.
    semantics: Vec<(usize, String)>,
    /// The `agree` lines as written, with their lines.
    agreements: Vec<(usize, String)>,
    other: Vec<(String, String)>,
}

/// The keys of the meaning-recipe lines; the crate keeps them as text and never reads them.
const SEMANTIC_KEYS: [&str; 6] = ["meaning", "bind", "fixed", "require", "ignore", "direction"];

impl Fields {
    fn set(&mut self, line: usize, key: &str, value: &str) -> Result<(), String> {
        match key {
            "seq" => self.seq = Some((line, value.to_string())),
            "means" => self.means = Some(value.to_string()),
            "level" => self.level = Some(value.to_string()),
            "penalty" => {
                let p = value
                    .parse::<u32>()
                    .map_err(|_| format!("line {line}: penalty {value} is not a number"))?;
                self.penalty = Some(p);
            }
            "example" => self.examples.push(value.to_string()),
            "agree" => self.agreements.push((line, value.to_string())),
            k if SEMANTIC_KEYS.contains(&k) => self.semantics.push((line, format!("{k} {value}"))),
            _ => match self.other.iter_mut().find(|(k, _)| k == key) {
                Some(slot) => slot.1 = value.to_string(),
                None => self.other.push((key.to_string(), value.to_string())),
            },
        }
        Ok(())
    }

    /// The fields of a construction made from this template: the parameters replaced by the arguments
    /// in `seq`, `means` and the other fields. Examples and the level are copied as they are.
    fn instance(&self, params: &[String], args: &[String]) -> Fields {
        Fields {
            seq: self
                .seq
                .as_ref()
                .map(|(line, s)| (*line, substitute(s, params, args))),
            means: self.means.as_ref().map(|s| substitute(s, params, args)),
            level: self.level.clone(),
            penalty: self.penalty,
            examples: self.examples.clone(),
            semantics: self
                .semantics
                .iter()
                .map(|(line, v)| (*line, substitute(v, params, args)))
                .collect(),
            agreements: self
                .agreements
                .iter()
                .map(|(line, v)| (*line, substitute(v, params, args)))
                .collect(),
            other: self
                .other
                .iter()
                .map(|(k, v)| (k.clone(), substitute(v, params, args)))
                .collect(),
        }
    }
}

/// A template as read: its name, its parameters, and its fields.
struct Template {
    name: String,
    params: Vec<String>,
    fields: Fields,
}

/// A construction as read and checked: `seq` and `means` are present.
struct RawConstruction {
    name: String,
    template: Option<String>,
    seq_line: usize,
    seq: String,
    means: String,
    semantics: Vec<(usize, String)>,
    agreements: Vec<(usize, String)>,
    level: String,
    /// Up to `u32::MAX`. The chart adds it to the cost of the words in a `u64` (`chart/alternatives.rs`), so no sum wraps.
    penalty: u32,
    examples: Vec<String>,
    other: Vec<(String, String)>,
}

/// A rule as read: its name and its alternatives, each with the line it was written on.
struct RawRule {
    name: String,
    alts: Vec<(usize, Vec<String>)>,
}

/// The block that is open: a template or a construction, and its fields so far.
struct Block {
    name: String,
    line: usize,
    params: Vec<String>,
    template: Option<String>,
    is_template: bool,
    fields: Fields,
}

/// Everything the text declares, before the symbols are resolved.
#[derive(Default)]
struct Source {
    classes: Vec<String>,
    features: Vec<String>,
    open: Vec<(usize, String)>,
    rules: Vec<RawRule>,
    /// The `gives` lines, with the line each was written on.
    gives: Vec<(usize, Given)>,
    templates: Vec<Template>,
    constructions: Vec<RawConstruction>,
}

/// How many times an item repeats: once, optional (`?`), or any number of times (`*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Quant {
    One,
    Opt,
    Star,
}

/// The symbol of an item as written.
enum RawSym {
    Drop,
    Lit(String),
    Name(String, Vec<String>),
}

/// An item as written: its symbol, its label, and its quantifier.
struct RawItem {
    sym: RawSym,
    label: Option<String>,
    quant: Quant,
}

/// An item with its symbol resolved; `None` is a dropped item (`none`).
struct ResItem {
    sym: Option<Sym>,
    label: Option<String>,
    quant: Quant,
}

impl Grammar {
    /// Compiles the text of a grammar (the syntax is in the crate comment). An error names its line.
    pub fn compile(src: &str) -> Result<Grammar, String> {
        let mut s = Source::default();
        let mut block: Option<Block> = None;
        let mut last_rule: Option<usize> = None;
        for (i, raw) in src.lines().enumerate() {
            let line = i + 1;
            let indented = raw.starts_with([' ', '\t']);
            let text = strip_comment(raw).trim();
            if text.is_empty() {
                continue;
            }
            if let Some(body) = text.strip_prefix('|') {
                let Some(r) = last_rule else {
                    return Err(format!("line {line}: '|' with no rule before it"));
                };
                for alt in alternatives(body, line)? {
                    s.rules[r].alts.push((line, alt));
                }
                continue;
            }
            if indented {
                let Some(b) = block.as_mut() else {
                    return Err(format!("line {line}: a field outside a block"));
                };
                let (key, value) = split_word(text);
                if value.is_empty() {
                    return Err(format!("line {line}: {key} has no value"));
                }
                b.fields.set(line, key, value)?;
                continue;
            }
            if let Some(b) = block.take() {
                s.close(b)?;
            }
            last_rule = None;
            let (word, rest) = split_word(text);
            match word {
                "classes" => s.add_classes(line, rest)?,
                "features" => s.add_features(line, rest)?,
                "open" => s.add_open(line, rest),
                "gives" => s.add_gives(line, rest)?,
                "rule" => last_rule = Some(s.add_rule(line, rest)?),
                "template" => block = Some(s.open_template(line, rest)?),
                "construction" => block = Some(s.open_construction(line, rest)?),
                other => return Err(format!("line {line}: unknown line '{other}'")),
            }
        }
        if let Some(b) = block.take() {
            s.close(b)?;
        }
        // FNV-1a over the bytes of the text
        let print = src.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
        s.resolve().map(|g| Grammar { print, ..g })
    }
}

impl Source {
    fn add_classes(&mut self, line: usize, rest: &str) -> Result<(), String> {
        for word in rest.split_whitespace() {
            check_name(word, line)?;
            if self.classes.iter().any(|c| c == word) {
                return Err(format!("line {line}: class {word} is declared twice"));
            }
            if self.classes.len() >= usize::from(u16::MAX) {
                return Err(format!("line {line}: too many classes"));
            }
            self.classes.push(word.to_string());
        }
        Ok(())
    }

    fn add_features(&mut self, line: usize, rest: &str) -> Result<(), String> {
        for word in rest.split_whitespace() {
            check_name(word, line)?;
            if self.features.iter().any(|f| f == word) {
                return Err(format!("line {line}: feature {word} is declared twice"));
            }
            if self.features.len() >= MAX_FEATURES {
                return Err(format!("line {line}: more than {MAX_FEATURES} features"));
            }
            self.features.push(word.to_string());
        }
        Ok(())
    }

    fn add_open(&mut self, line: usize, rest: &str) {
        for word in rest.split_whitespace() {
            self.open.push((line, word.to_string()));
        }
    }

    /// Adds a rule and returns its index in `rules`.
    fn add_rule(&mut self, line: usize, rest: &str) -> Result<usize, String> {
        let Some((name, body)) = rest.split_once(":=") else {
            return Err(format!("line {line}: a rule needs ':='"));
        };
        let name = name.trim();
        check_name(name, line)?;
        if name == "Line" {
            return Err(format!("line {line}: Line is the name of the constructions' rule"));
        }
        if self.rules.iter().any(|r| r.name == name) {
            return Err(format!("line {line}: rule {name} is declared twice"));
        }
        let alts = alternatives(body, line)?
            .into_iter()
            .map(|alt| (line, alt))
            .collect();
        self.rules.push(RawRule {
            name: name.to_string(),
            alts,
        });
        Ok(self.rules.len() - 1)
    }

    /// Adds a `gives NAME "w" "w" = VALUE` line. The rule is looked up at resolution, so the order of the lines is free.
    fn add_gives(&mut self, line: usize, rest: &str) -> Result<(), String> {
        let bad = || format!("line {line}: gives needs 'NAME \"word\" ... = VALUE'");
        let (left, value) = rest.rsplit_once('=').ok_or_else(bad)?;
        let (rule, words) = split_word(left.trim());
        check_name(rule, line)?;
        let value = value.trim();
        check_name(value, line)?;
        let words = words
            .split_whitespace()
            .map(|w| w.strip_prefix('"').and_then(|w| w.strip_suffix('"')).filter(|w| !w.is_empty()).map(str::to_string).ok_or_else(bad))
            .collect::<Result<Vec<String>, String>>()?;
        if words.is_empty() {
            return Err(bad());
        }
        let given = Given { rule: rule.to_string(), words, value: value.to_string() };
        if self.gives.iter().any(|(_, g)| g.rule == given.rule && g.words == given.words) {
            return Err(format!("line {line}: {rule} \"{}\" is given twice", given.words.join(" ")));
        }
        self.gives.push((line, given));
        Ok(())
    }

    fn open_template(&mut self, line: usize, rest: &str) -> Result<Block, String> {
        let (name, params) = parse_call(rest, line)?;
        if self.templates.iter().any(|t| t.name == name) {
            return Err(format!("line {line}: template {name} is declared twice"));
        }
        Ok(Block {
            name,
            line,
            params,
            template: None,
            is_template: true,
            fields: Fields::default(),
        })
    }

    /// Opens a construction; `= template<args>` starts it with the template's fields, instantiated.
    fn open_construction(&mut self, line: usize, rest: &str) -> Result<Block, String> {
        let (name, call) = match rest.split_once('=') {
            Some((n, c)) => (n.trim(), Some(c)),
            None => (rest.trim(), None),
        };
        check_name(name, line)?;
        let (template, fields) = match call {
            None => (None, Fields::default()),
            Some(call) => {
                let (tname, args) = parse_call(call, line)?;
                let Some(t) = self.templates.iter().find(|t| t.name == tname) else {
                    return Err(format!("line {line}: unknown template {tname}"));
                };
                if t.params.len() != args.len() {
                    return Err(format!(
                        "line {line}: template {tname} takes {} arguments, not {}",
                        t.params.len(),
                        args.len()
                    ));
                }
                (Some(tname.clone()), t.fields.instance(&t.params, &args))
            }
        };
        Ok(Block {
            name: name.to_string(),
            line,
            params: Vec::new(),
            template,
            is_template: false,
            fields,
        })
    }

    /// Ends a block: a template is kept; a construction must have `seq` and `means`.
    fn close(&mut self, b: Block) -> Result<(), String> {
        if b.is_template {
            self.templates.push(Template {
                name: b.name,
                params: b.params,
                fields: b.fields,
            });
            return Ok(());
        }
        let Block {
            name,
            line,
            template,
            fields,
            ..
        } = b;
        if self.constructions.iter().any(|c| c.name == name) {
            return Err(format!("line {line}: construction {name} is declared twice"));
        }
        let Some((seq_line, seq)) = fields.seq.clone() else {
            return Err(format!("line {line}: construction {name} has no seq"));
        };
        let has_meaning = fields.semantics.iter().any(|(_, v)| split_word(v).0 == "meaning");
        let means = match (fields.means.clone(), has_meaning) {
            // A recipe and a `means` together: the recipe reads what it matches, the `means` reads the rest (lingua.md
            // 22.22). The crate keeps both and reads neither.
            (Some(m), _) => m,
            (None, true) => String::new(),
            (None, false) => {
                return Err(format!("line {line}: construction {name} has no means"));
            }
        };
        self.constructions.push(RawConstruction {
            name,
            template,
            seq_line,
            seq,
            means,
            semantics: fields.semantics,
            agreements: fields.agreements,
            level: fields.level.unwrap_or_default(),
            penalty: fields.penalty.unwrap_or(0),
            examples: fields.examples,
            other: fields.other,
        });
        Ok(())
    }
}

/// Splits a line at its first white space: the first word and the rest, trimmed.
fn split_word(text: &str) -> (&str, &str) {
    match text.find(|c: char| c.is_whitespace()) {
        Some(i) => (&text[..i], text[i..].trim()),
        None => (text, ""),
    }
}

/// The text without its comment: a `#` at the start of the line, or after white space outside quotes.
fn strip_comment(line: &str) -> &str {
    let mut in_quote = false;
    let mut after_space = true;
    for (i, c) in line.char_indices() {
        if c == '"' {
            in_quote = !in_quote;
        } else if c == '#' && !in_quote && after_space {
            return &line[..i];
        }
        after_space = c == ' ' || c == '\t';
    }
    line
}

/// Alternatives separated by `|`; each has at least one item.
fn alternatives(text: &str, line: usize) -> Result<Vec<Vec<String>>, String> {
    text.split('|')
        .map(|piece| {
            let items: Vec<String> = piece.split_whitespace().map(str::to_string).collect();
            if items.is_empty() {
                Err(format!("line {line}: empty alternative"))
            } else {
                Ok(items)
            }
        })
        .collect()
}

/// A name: letters, digits, `_` and `-`.
fn valid_name(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-')
}

fn check_name(name: &str, line: usize) -> Result<(), String> {
    if valid_name(name) {
        Ok(())
    } else {
        Err(format!("line {line}: bad name '{name}'"))
    }
}

/// `name` or `name<A, B>`: the name and its comma-separated arguments.
fn parse_call(text: &str, line: usize) -> Result<(String, Vec<String>), String> {
    let text = text.trim();
    let (name, args): (&str, Vec<String>) = match text.find('<') {
        None => (text, Vec::new()),
        Some(i) => {
            let inner = text[i + 1..]
                .strip_suffix('>')
                .ok_or_else(|| format!("line {line}: '{text}' lacks '>'"))?;
            let args = if inner.trim().is_empty() {
                Vec::new()
            } else {
                inner.split(',').map(|a| a.trim().to_string()).collect()
            };
            (text[..i].trim(), args)
        }
    };
    check_name(name, line)?;
    for a in &args {
        check_name(a, line)?;
    }
    Ok((name.to_string(), args))
}

/// Replaces every whole word equal to a parameter by its argument.
fn substitute(text: &str, params: &[String], args: &[String]) -> String {
    fn flush(out: &mut String, word: &mut String, params: &[String], args: &[String]) {
        match params.iter().position(|p| p.as_str() == word.as_str()) {
            Some(i) => out.push_str(&args[i]),
            None => out.push_str(word),
        }
        word.clear();
    }
    let mut out = String::new();
    let mut word = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            flush(&mut out, &mut word, params, args);
            out.push(c);
        }
    }
    flush(&mut out, &mut word, params, args);
    out
}

/// Reads one item as written: `SYMBOL`, `SYMBOL(f1,f2)`, `SYMBOL:label`, `"word"`, then `?` or `*`.
fn parse_item(word: &str, line: usize) -> Result<RawItem, String> {
    let (core, quant) = if let Some(c) = word.strip_suffix('?') {
        (c, Quant::Opt)
    } else if let Some(c) = word.strip_suffix('*') {
        (c, Quant::Star)
    } else {
        (word, Quant::One)
    };
    let bad = || format!("line {line}: bad item '{word}'");
    if let Some(body) = core.strip_prefix('"') {
        let end = body.find('"').ok_or_else(bad)?;
        let label = label_of(&body[end + 1..], line, word)?;
        return Ok(RawItem {
            sym: RawSym::Lit(body[..end].to_string()),
            label,
            quant,
        });
    }
    let end = core
        .find(['(', ':'])
        .unwrap_or(core.len());
    let name = &core[..end];
    let mut rest = &core[end..];
    let mut feats = Vec::new();
    if let Some(inner) = rest.strip_prefix('(') {
        let close = inner.find(')').ok_or_else(bad)?;
        feats = inner[..close]
            .split(',')
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .collect();
        rest = &inner[close + 1..];
    }
    let label = label_of(rest, line, word)?;
    if name.is_empty() {
        return Err(bad());
    }
    if name == "none" {
        return Ok(RawItem {
            sym: RawSym::Drop,
            label: None,
            quant,
        });
    }
    Ok(RawItem {
        sym: RawSym::Name(name.to_string(), feats),
        label,
        quant,
    })
}

/// The label after an item: nothing, or `:name`.
fn label_of(rest: &str, line: usize, word: &str) -> Result<Option<String>, String> {
    if rest.is_empty() {
        return Ok(None);
    }
    match rest.strip_prefix(':') {
        Some(l) if valid_name(l) => Ok(Some(l.to_string())),
        _ => Err(format!("line {line}: bad item '{word}'")),
    }
}
