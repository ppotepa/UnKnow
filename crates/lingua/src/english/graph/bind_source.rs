//! The lines of a recipe as they are written (docs/lingua.md 22.22), parsed and checked into a [`Recipe`]; what a compiled one reads of
//! a tree is in bind.rs.

use super::edge::Joint;
use super::*;

const CLASSES: [Class; 13] = [
    Class::Event, Class::Thing, Class::Trade, Class::Place, Class::Feeling, Class::Time, Class::Quality,
    Class::Person, Class::Skill, Class::Material, Class::Need, Class::Animal, Class::Relation,
];

pub(super) fn class_of(name: &str) -> Option<Class> {
    CLASSES.iter().copied().find(|c| format!("{c:?}") == name)
}

pub(in crate::english::graph) fn path_of(text: &str) -> Result<Vec<String>, String> {
    let steps: Vec<String> = text.trim().split('.').map(|s| s.trim().to_string()).collect();
    let ok = |s: &String| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '(' | ')'));
    if steps.iter().all(ok) {
        Ok(steps)
    } else {
        Err(format!("bad path '{}'", text.trim()))
    }
}

fn quoted(text: &str) -> Result<Vec<String>, String> {
    text.split('|')
        .map(|w| {
            let w = w.trim();
            match w.strip_prefix('"').and_then(|w| w.strip_suffix('"')) {
                Some(word) => Ok(word.to_string()),
                _ => Err(format!("'{w}' is not a quoted word")),
            }
        })
        .collect()
}

/// One recipe line, parsed into the recipe being built.
fn line_into(r: &mut Recipe, line: &str) -> Result<(), String> {
    let (key, rest) = line.split_once(char::is_whitespace).map_or((line, ""), |(k, r)| (k, r.trim()));
    match key {
        "meaning" => {} // read first, by `compile`
        "bind" => {
            let (role, right) = rest.split_once("<-").ok_or("bind needs 'ROLE <- PATH : CLASS'")?;
            let role = Role::from_name(role.trim()).ok_or_else(|| format!("unknown role '{}'", role.trim()))?;
            let (path, classes) = right.split_once(':').ok_or("bind needs ': CLASS' after the path")?;
            let mut it = classes.split_whitespace();
            let names = it.next().ok_or("bind names no class")?;
            let opt = match it.next() {
                None => false,
                Some("opt") if it.next().is_none() => true,
                Some(other) => return Err(format!("unexpected '{other}' after the classes")),
            };
            let reader = ent::reader_of(names)?;
            let classes = match reader {
                Some(_) => Vec::new(),
                None => names.split('|').map(|n| class_of(n).ok_or_else(|| format!("unknown class '{n}'"))).collect::<Result<Vec<_>, _>>()?,
            };
            // two optional binds of one role are two places the line may say it: the first found fills it
            if r.binds.iter().any(|b| b.role == role && !(b.opt && opt)) || r.fixed.iter().any(|(f, _)| *f == role) {
                return Err(format!("role {} is filled twice", role.name()));
            }
            r.binds.push(Bind { role, path: path_of(path)?, classes, reader, opt });
        }
        "fixed" => {
            let (role, what) = rest.split_once('=').ok_or("fixed needs 'ROLE = unknown|speaker|addressee|asked'")?;
            let role = Role::from_name(role.trim()).ok_or_else(|| format!("unknown role '{}'", role.trim()))?;
            let what = match what.trim() {
                "unknown" => Fixed::Unknown,
                "speaker" => Fixed::Speaker,
                "addressee" => Fixed::Addressee,
                "asked" => Fixed::Asked,
                other => {
                    let mut it = other.split_whitespace();
                    let (Some("desc"), Some(name)) = (it.next(), it.next()) else {
                        return Err(format!("'{other}' is not unknown, speaker, addressee, asked or desc CONCEPT [given]"));
                    };
                    let concept = legend::concept(name).ok_or_else(|| format!("'{name}' is not a concept of the legend"))?;
                    match it.next() {
                        None => Fixed::Desc(concept, false),
                        Some("given") if it.next().is_none() => Fixed::Desc(concept, true),
                        Some(extra) => return Err(format!("unexpected '{extra}' after the description")),
                    }
                }
            };
            if r.binds.iter().any(|b| b.role == role) || r.fixed.iter().any(|(f, _)| *f == role) {
                return Err(format!("role {} is filled twice", role.name()));
            }
            r.fixed.push((role, what));
        }
        "require" => {
            let (path, words) = rest.split_once('=').ok_or("require needs 'PATH = \"word\"'")?;
            let words = words.trim();
            let (words, opt) = match words.strip_suffix(" opt") {
                Some(w) => (w, true),
                None => (words, false),
            };
            r.requires.push(Require { path: path_of(path)?, words: quoted(words)?, opt });
        }
        "ignore" => {
            if rest.is_empty() {
                return Err("ignore names no label".to_string());
            }
            r.ignore.extend(rest.split_whitespace().map(str::to_string));
        }
        "direction" => {
            let mut it = rest.split_whitespace();
            r.direction = match it.next() {
                Some("input") => Direction::Input,
                Some("output") => Direction::Output,
                Some("both") => Direction::Both,
                Some("lossy") if it.next().is_some() => Direction::Lossy,
                Some("lossy") => return Err("lossy needs a reason".to_string()),
                _ => return Err("direction is input, output, both or lossy REASON".to_string()),
            };
        }
        other => return Err(format!("unknown recipe line '{other}'")),
    }
    Ok(())
}

/// The recipe of a construction; None when it has no `meaning` line. An error names the construction and the source
/// line of the fault.
pub(crate) fn compile(c: &Construction) -> Result<Option<Recipe>, String> {
    let at = |i: usize| c.semantics_lines.get(i).copied().unwrap_or(0);
    let fault = |i: usize, why: String| format!("{}: line {}: {why}", c.name, at(i));
    let key = |l: &String| l.split_whitespace().next().unwrap_or("").to_string();
    let heads: Vec<usize> = (0..c.semantics.len()).filter(|&i| key(&c.semantics[i]) == "meaning").collect();
    let Some(&head) = heads.first() else {
        return match c.semantics.iter().position(|l| key(l) != "direction") {
            Some(i) => Err(fault(i, "recipe lines with no `meaning` line".to_string())),
            None => Ok(None),
        };
    };
    if heads.len() > 1 {
        return Err(fault(heads[1], "a construction has one `meaning` line".to_string()));
    }
    let line = c.semantics[head].trim();
    let rest = line.strip_prefix("meaning").unwrap_or(line).trim();
    let mut words = rest.split_whitespace();
    let act = words.next().and_then(Act::from_name).ok_or_else(|| fault(head, "meaning needs an act of MCL".to_string()))?;
    let name = words.next().ok_or_else(|| fault(head, "meaning needs an event".to_string()))?;
    let mut r = Recipe {
        act, event: None, attrs: AttrSpec::default(), view: None, graph: None, negative: false, wants: false, heard: false, saw: false, clause: false, halves: None, beneficiary: false,
        fixed: Vec::new(), binds: Vec::new(), requires: Vec::new(), ignore: Vec::new(), direction: Direction::Input,
        parts: group::parts_of(c).map_err(|why| fault(head, why))?,
    };
    let mut tail: Vec<&str> = words.collect();
    if name == "graph" {
        let text = rest.split_once("graph").map_or("", |(_, t)| t).trim();
        let graph = GraphSpec::compile(text, act).map_err(|why| fault(head, why))?;
        r.graph = Some(graph);
        tail.clear();
    } else if name == "halves" {
        r.halves = Some(match tail.iter().find_map(|w| w.strip_prefix("op=")) {
            Some("said") => Joint::Said,
            Some("if") => Joint::By(Op::If(crate::mcl::IfKind::Open)),
            Some("and") => Joint::By(Op::And),
            Some("before") => Joint::By(Op::Before),
            Some("after") => Joint::By(Op::After),
            Some("because") => Joint::By(Op::Because),
            Some("sothat") => Joint::By(Op::SoThat),
            other => return Err(fault(head, format!("halves needs op=said|if|and|before|after|because|sothat, not {other:?}"))),
        });
        tail.clear();
    } else if name == "part" {
        r.halves = Some(Joint::Part);
        tail.clear();
    } else if let Some(view) = name.strip_prefix('@') {
        r.view = Some(View::parse(view).map_err(|why| fault(head, why))?);
    } else {
        r.event = Some(legend::concept(name).filter(|e| legend::get(*e).is_some_and(|e| e.class == Class::Event)).ok_or_else(|| fault(head, format!("'{name}' is not an event of the legend")))?);
    }
    for word in tail {
        match word {
            "neg" => r.negative = true,
            "wants" => r.wants = true,
            "clause" => r.clause = true, // `ties` reads the word from the line too
            "heard" => r.heard = true,
            "saw" => r.saw = true,
            "beneficiary" => r.beneficiary = true,
            other => r.attrs.word(other).map_err(|why| fault(head, why))?,
        }
    }
    if r.graph.is_some() && r.negative {
        return Err(fault(head, "a graph says its own negation".to_string()));
    }
    for (i, line) in c.semantics.iter().enumerate() {
        line_into(&mut r, line.trim()).map_err(|why| fault(i, why))?;
    }
    // `ignore` is no key of the grammar crate's recipe lines; the crate keeps it among the other fields of the block.
    for (key, value) in &c.fields {
        if key == "ignore" {
            line_into(&mut r, &format!("ignore {value}")).map_err(|why| fault(head, why))?;
        }
    }
    Ok(Some(r))
}

/// The symbols and labels of the items of a construction's `seq`: what the first step of a path may name.
pub(super) fn seq_names(seq: &str) -> Vec<String> {
    let mut out = Vec::new();
    for item in seq.split(|c: char| c.is_whitespace() || c == '|') {
        let item = item.trim_end_matches(['?', '*', '+']);
        if item.is_empty() {
            continue;
        }
        // a literal with a label ("i":seller) is named by its label; one with none names nothing
        if let Some(rest) = item.strip_prefix('"') {
            if let Some((_, label)) = rest.split_once("\":") {
                out.push(label.to_string());
            }
            continue;
        }
        match item.rsplit_once(':') {
            Some((sym, label)) => out.extend([sym.to_string(), label.to_string()]),
            None => out.push(item.to_string()),
        }
    }
    out
}

/// Compiles the recipe of every construction of a grammar; the faults, each with the construction and the line, are
/// the error, so a grammar with a bad recipe is refused before it is used. The first step of every path must name an
/// item of the construction's `seq`; the deeper steps are met at lowering (the grammar crate gives no rule listing).
pub(crate) fn check(g: &Grammar) -> Result<(), String> {
    let faults: Vec<String> = g.constructions().iter().filter_map(|c| check_construction(c).err()).collect();
    if faults.is_empty() { Ok(()) } else { Err(faults.join("\n")) }
}

/// [`check`] for one construction (the dialogue grammar gives its recipes from a data file of its own, round R3): the
/// recipe it compiles to, none when it has no `meaning` line; the first path step of every line must name a seq item.
pub(crate) fn check_construction(c: &Construction) -> Result<Option<Recipe>, String> {
    let Some(r) = compile(c)? else { return Ok(None) };
    let names = seq_names(&c.seq);
    let line_of = |what: &str| c.semantics.iter().position(|l| l.contains(what)).and_then(|i| c.semantics_lines.get(i)).copied().unwrap_or(0);
    let firsts = r.paths().into_iter().map(|p| &p[0]).chain(r.ignore.iter());
    for first in firsts {
        if !names.contains(first) {
            return Err(format!("{}: line {}: '{first}' is no item of `seq {}`", c.name, line_of(first), c.seq));
        }
    }
    Ok(Some(r))
}
