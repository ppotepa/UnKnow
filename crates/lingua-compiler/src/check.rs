//! The checks of a loaded package: what the schema's types cannot say. Every problem is returned with its file and line,
//! found by a search in the file's text for the lemma or the name of the entry. `check` does not stop at the first.

use crate::diag::{file_of, Cursor, Diag};
use crate::legend::Legend;
use crate::load::{named_files, Grammar, Package, MANIFEST};
use crate::schema::{Block, Cat, Comp, Item, Recipe};
use std::collections::{BTreeMap, BTreeSet};

mod acts;
mod agree;
mod catalogue;
mod covers;
mod first;
mod forms;
mod game;
mod general;
mod morph;
mod nesting;
mod parts;
mod variation;

pub(crate) use variation::idiom_sizes;
mod ui;

/// Every problem of the package; empty when it is sound. Never panics.
pub fn check(p: &Package, legend: &Legend) -> Vec<Diag> {
    let mut out = Vec::new();
    manifest(p, &mut out);
    lexicon(p, legend, &mut out);
    overlay(p, legend, &mut out);
    valency(p, legend, &mut out);
    for grammar in &p.grammars {
        grammar_checks(p, grammar, &mut out);
    }
    forms::check(p, &mut out);
    morph::check(p, &mut out);
    general::check(p, legend, &mut out);
    game::check(p, legend, &mut out);
    catalogue::check(p, &mut out);
    covers::check(p, &mut out);
    first::check(p, &mut out);
    parts::check(p, legend, &mut out);
    variation::check(p, legend, &mut out);
    ui::check(p, legend, &mut out);
    acts::check(p, &mut out);
    out
}

/// The text of a file of the package as it was read.
fn text_of<'a>(p: &'a Package, rel: &str) -> &'a str {
    p.texts.get(rel).map_or("", String::as_str)
}

fn diag(p: &Package, rel: &str, line: u32, message: String) -> Diag {
    Diag::new(file_of(&p.root, rel), line, message)
}

/// A line of a file that has no better place for a problem: the start of the file.
fn at_least_one(line: u32) -> u32 {
    line.max(1)
}

/// A lemma is lower case: letters, a space, `-` and `'`.
fn lemma_ok(lemma: &str) -> bool {
    !lemma.is_empty() && lemma.bytes().all(|b| b.is_ascii_lowercase() || b == b' ' || b == b'-' || b == b'\'')
}

fn manifest(p: &Package, out: &mut Vec<Diag>) {
    let text = text_of(p, MANIFEST);
    let nth = |rel: &str, n: usize| {
        let mut cursor = Cursor::new(text);
        let mut line = 0;
        for _ in 0..=n {
            line = cursor.next(None, rel);
        }
        line
    };
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for rel in named_files(&p.manifest) {
        let count = seen.entry(rel).or_insert(0);
        if *count > 0 {
            out.push(diag(p, MANIFEST, nth(rel, *count), format!("file {rel} is named twice")));
        } else if !p.root.join(rel).is_file() {
            out.push(diag(p, MANIFEST, nth(rel, 0), format!("file {rel} is named but does not exist")));
        }
        *count += 1;
    }
    let mut emits: BTreeSet<&str> = BTreeSet::new();
    let names = p.manifest.grammars.iter().map(|g| g.emit.as_str()).chain(p.manifest.sections.iter().map(|s| s.emit.as_str()));
    for emit in names {
        if !emits.insert(emit) {
            out.push(diag(p, MANIFEST, nth(emit, 1), format!("text {emit} is emitted twice")));
        }
    }
    for entry in &p.manifest.grammars {
        if let Some(recipes) = &entry.recipes {
            if emits.contains(recipes.as_str()) {
                out.push(diag(p, MANIFEST, nth(recipes, 0), format!("recipes name {recipes} is also an emit name")));
            }
        }
    }
}

fn lexicon(p: &Package, legend: &Legend, out: &mut Vec<Diag>) {
    let mut seen: BTreeSet<(&str, Cat)> = BTreeSet::new();
    for (rel, part) in &p.lexicon {
        let mut cursor = Cursor::new(text_of(p, rel));
        for word in &part.words {
            let lemma = word.lemma.as_str();
            let line = cursor.next(Some("lemma"), lemma);
            if !lemma_ok(lemma) {
                out.push(diag(p, rel, line, format!("lemma {lemma:?} has a character outside a-z, space, - and '")));
            }
            if !seen.insert((lemma, word.cat)) {
                out.push(diag(p, rel, line, format!("{lemma} {:?} is given twice", word.cat)));
            }
            if let Some(concept) = &word.concept {
                if legend.index(concept).is_none() {
                    out.push(diag(p, rel, line, format!("{lemma}: unknown concept {concept}")));
                }
            }
        }
    }
}

fn overlay(p: &Package, legend: &Legend, out: &mut Vec<Diag>) {
    // Each verb of the lexicon: whether the lexicon gives it a concept.
    let mut verbs: BTreeMap<&str, bool> = BTreeMap::new();
    for (_, part) in &p.lexicon {
        for word in part.words.iter().filter(|w| w.cat == Cat::Verb) {
            verbs.entry(word.lemma.as_str()).or_insert(word.concept.is_some());
        }
    }
    let valency: BTreeSet<&str> = p.valency.iter().flat_map(|(_, part)| part.verbs.iter().map(|v| v.lemma.as_str())).collect();
    let (rel, content) = &p.overlay;
    let mut cursor = Cursor::new(text_of(p, rel));
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for verb in &content.verbs {
        let lemma = verb.lemma.as_str();
        let concept = verb.concept.as_str();
        let line = cursor.next(Some("lemma"), lemma);
        match verbs.get(lemma) {
            None => out.push(diag(p, rel, line, format!("{lemma} is no verb of the lexicon"))),
            Some(true) => out.push(diag(p, rel, line, format!("{lemma} has a concept in the lexicon already"))),
            Some(false) => {}
        }
        if !valency.contains(lemma) {
            out.push(diag(p, rel, line, format!("{lemma} has no valency")));
        }
        if legend.index(concept).is_none() {
            out.push(diag(p, rel, line, format!("{lemma}: {concept} is no concept of the legend")));
        } else if !legend.events.contains(concept) {
            out.push(diag(p, rel, line, format!("{lemma}: {concept} is no event")));
        }
        if !seen.insert(lemma) {
            out.push(diag(p, rel, line, format!("{lemma} is given twice in the overlay")));
        }
    }
}

fn valency(p: &Package, legend: &Legend, out: &mut Vec<Diag>) {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for (rel, part) in &p.valency {
        let mut cursor = Cursor::new(text_of(p, rel));
        for verb in &part.verbs {
            let lemma = verb.lemma.as_str();
            let line = cursor.next(Some("lemma"), lemma);
            if !lemma_ok(lemma) {
                out.push(diag(p, rel, line, format!("lemma {lemma:?} has a character outside a-z, space, - and '")));
            }
            if !seen.insert(lemma) {
                out.push(diag(p, rel, line, format!("{lemma} is given twice in the valency")));
            }
            for (index, pattern) in verb.patterns.iter().enumerate() {
                let number = index + 1;
                if pattern.comps.len() != pattern.roles.len() {
                    let message =
                        format!("{lemma}: pattern {number} has {} complements and {} roles", pattern.comps.len(), pattern.roles.len());
                    out.push(diag(p, rel, line, message));
                }
                if !pattern.example.ends_with('.') {
                    out.push(diag(p, rel, line, format!("{lemma}: pattern {number}: an example ends in a full stop, not {:?}", pattern.example)));
                }
                if let Some(concept) = pattern.concept.as_deref().filter(|c| !legend.events.contains(*c)) {
                    out.push(diag(p, rel, line, format!("{lemma}: pattern {number}: {concept} is no event of the legend")));
                }
                for comp in &pattern.comps {
                    if let Comp::Particle(word) = comp {
                        if word.is_empty() || !word.bytes().all(|b| b.is_ascii_lowercase()) {
                            out.push(diag(p, rel, line, format!("{lemma}: invalid particle {word:?}")));
                        }
                    }
                }
            }
        }
    }
}

/// The symbols of a `seq` or of an alternative of a rule that must be named somewhere: the capitalised ones. A literal
/// (`"see"`), a label (`:S`), a feature list (`(3s)`), `?`, `*`, `|` and `none` are not symbols.
pub(crate) fn symbols(seq: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for item in seq.split_whitespace() {
        let core = item.strip_suffix('?').or_else(|| item.strip_suffix('*')).unwrap_or(item);
        if core.starts_with('"') {
            continue;
        }
        let name = &core[..core.find(['(', ':']).unwrap_or(core.len())];
        if name != "none" && name.starts_with(|c: char| c.is_ascii_uppercase()) {
            found.push(name);
        }
    }
    found
}

/// Every whole word equal to a parameter replaced by its argument, as the grammar crate does for a template.
fn substitute(text: &str, params: &[String], args: &[String]) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |out: &mut String, word: &mut String| {
        match params.iter().position(|param| param.as_str() == word.as_str()) {
            Some(at) => out.push_str(&args[at]),
            None => out.push_str(word),
        }
        word.clear();
    };
    for c in text.chars() {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            flush(&mut out, &mut word);
            out.push(c);
        }
    }
    flush(&mut out, &mut word);
    out
}

/// The symbols of `seq` that are no class, no rule and no parameter, each once.
fn unknown<'a>(seq: &'a str, known: &dyn Fn(&str) -> bool) -> Vec<&'a str> {
    let mut found: Vec<&str> = Vec::new();
    for name in symbols(seq) {
        if !known(name) && !found.contains(&name) {
            found.push(name);
        }
    }
    found
}

/// A recipe with `bind`, `fixed`, `require` or `ignore` has a `head`.
fn recipe_has_head(recipe: &Recipe) -> bool {
    recipe.head.is_some() || (recipe.bind.is_empty() && recipe.fixed.is_empty() && recipe.require.is_empty() && recipe.ignore.is_empty())
}

fn grammar_checks(p: &Package, grammar: &Grammar, out: &mut Vec<Diag>) {
    let emit = grammar.emit.as_str();
    if grammar.files.is_empty() {
        let line = Cursor::new(text_of(p, MANIFEST)).next(None, emit);
        out.push(diag(p, MANIFEST, line, format!("grammar {emit} names no file")));
        return;
    }
    // The header is in the first file and only there.
    let mut classes: BTreeSet<&str> = BTreeSet::new();
    let mut features: BTreeSet<&str> = BTreeSet::new();
    let mut has_header = false;
    for (index, (rel, file)) in grammar.files.iter().enumerate() {
        match (&file.header, index) {
            (None, 0) => {
                let line = at_least_one(Cursor::new(text_of(p, rel)).next_raw("items"));
                out.push(diag(p, rel, line, format!("grammar {emit}: the first file has no header")));
            }
            (Some(header), 0) => {
                has_header = true;
                classes.extend(header.classes.iter().map(String::as_str));
                features.extend(header.features.iter().map(String::as_str));
            }
            (Some(_), _) => {
                let line = at_least_one(Cursor::new(text_of(p, rel)).next_raw("header"));
                out.push(diag(p, rel, line, format!("grammar {emit}: only the first file has a header")));
            }
            (None, _) => {}
        }
    }
    let rules: BTreeSet<&str> = grammar
        .files
        .iter()
        .flat_map(|(_, file)| file.items.iter())
        .filter_map(|item| match item {
            Item::Rule(rule) => Some(rule.name.as_str()),
            Item::Part(part) => Some(part.name.as_str()),
            _ => None,
        })
        .collect();

    let mut seen_rules: BTreeSet<&str> = BTreeSet::new();
    let mut seen_constructions: BTreeSet<&str> = BTreeSet::new();
    // The templates declared so far; one is used only after its own block.
    let mut templates: BTreeMap<&str, &Block> = BTreeMap::new();
    let mut nests: Vec<nesting::Use<'_>> = Vec::new();
    for (rel, file) in &grammar.files {
        let mut cursor = Cursor::new(text_of(p, rel));
        for item in &file.items {
            match item {
                Item::Rule(rule) => {
                    let line = cursor.next(Some("name"), &rule.name);
                    if !seen_rules.insert(rule.name.as_str()) {
                        out.push(diag(p, rel, line, format!("grammar {emit}: rule {} is declared twice", rule.name)));
                    }
                    for alt in &rule.alts {
                        nesting::in_rule(p, rel, line, &rule.name, alt, out);
                    }
                    if has_header {
                        for alt in &rule.alts {
                            for name in undeclared(alt, &features) {
                                out.push(diag(p, rel, line, format!("rule {}: {name} is no feature of the header", rule.name)));
                            }
                            for name in unknown(alt, &|s: &str| classes.contains(s) || rules.contains(s)) {
                                out.push(diag(p, rel, line, format!("rule {}: {name} is no class and no rule", rule.name)));
                            }
                        }
                    }
                }
                Item::Part(part) => {
                    let line = cursor.next(Some("name"), &part.name);
                    if !seen_rules.insert(part.name.as_str()) {
                        out.push(diag(p, rel, line, format!("grammar {emit}: rule {} is declared twice", part.name)));
                    }
                }
                Item::Template(block) => {
                    let line = cursor.next(Some("name"), &block.name);
                    if templates.insert(block.name.as_str(), block).is_some() {
                        out.push(diag(p, rel, line, format!("grammar {emit}: template {} is declared twice", block.name)));
                    }
                    if has_header {
                        if let Some(seq) = &block.seq {
                            let known = |s: &str| classes.contains(s) || rules.contains(s) || block.params.iter().any(|param| param.as_str() == s);
                            for name in unknown(seq, &known) {
                                out.push(diag(p, rel, line, format!("template {}: {name} is no class, no rule and no parameter", block.name)));
                            }
                        }
                    }
                    recipe(p, rel, line, block, out);
                    agree::check(p, rel, line, block, has_header.then_some(&features), &cursor, out);
                }
                Item::Construction(block) => {
                    let line = cursor.next(Some("name"), &block.name);
                    if !seen_constructions.insert(block.name.as_str()) {
                        out.push(diag(p, rel, line, format!("grammar {emit}: construction {} is declared twice", block.name)));
                    }
                    if has_header {
                        for name in undeclared(&effective_seq(block, &templates), &features) {
                            out.push(diag(p, rel, line, format!("construction {}: {name} is no feature of the header", block.name)));
                        }
                    }
                    nests.push(nesting::Use { rel, line: seq_line(block, line, &cursor), name: &block.name, seq: effective_seq(block, &templates) });
                    construction(p, rel, block, line, &mut cursor, &|s: &str| classes.contains(s) || rules.contains(s), has_header, &templates, out);
                    recipe(p, rel, line, block, out);
                    agree::check(p, rel, line, block, has_header.then_some(&features), &cursor, out);
                }
            }
        }
    }    nesting::check(p, &nests, out);
}

/// The features a sequence asks of a class, `CLASS(feature ...)`, that the header does not declare. Text in quotes
/// is words, and a bracket that follows no name groups alternatives.
fn undeclared(seq: &str, features: &BTreeSet<&str>) -> Vec<String> {
    let mut found = Vec::new();
    let (mut quoted, mut before) = (false, ' ');
    let mut chars = seq.chars();
    while let Some(c) = chars.next() {
        if c == '"' {
            quoted = !quoted;
        } else if c == '(' && !quoted && before.is_ascii_uppercase() {
            let inside: String = chars.by_ref().take_while(|c| *c != ')').collect();
            let names = inside.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty());
            found.extend(names.filter(|w| !features.contains(w)).map(str::to_string));
        }
        before = c;
    }
    found
}

/// The `seq` of a construction: its own, or its template's with the arguments put in; empty when it has none.
fn effective_seq(block: &Block, templates: &BTreeMap<&str, &Block>) -> String {
    if let Some(seq) = &block.seq {
        return seq.clone();
    }
    let Some(usage) = &block.template else { return String::new() };
    match templates.get(usage.name.as_str()) {
        Some(found) if found.params.len() == usage.args.len() => found.seq.as_deref().map_or_else(String::new, |seq| substitute(seq, &found.params, &usage.args)),
        _ => String::new(),
    }
}

/// The line of the construction's own `seq` in its file, or the line of the construction.
fn seq_line(block: &Block, line: u32, cursor: &Cursor<'_>) -> u32 {
    match block.seq.as_deref().map(|seq| cursor.clone().next(Some("seq"), seq)) {
        Some(found) if found != 0 => found,
        _ => line,
    }
}

/// A construction: its template (declared before it, with as many arguments as parameters), its `seq` (its own or its
/// template's), its symbols, and that it means something.
#[allow(clippy::too_many_arguments)]
fn construction(
    p: &Package,
    rel: &str,
    block: &Block,
    line: u32,
    cursor: &mut Cursor<'_>,
    known: &dyn Fn(&str) -> bool,
    has_header: bool,
    templates: &BTreeMap<&str, &Block>,
    out: &mut Vec<Diag>,
) {
    let name = block.name.as_str();
    let mut template: Option<&Block> = None;
    let mut instance: Option<String> = None;
    let mut unresolved = false;
    if let Some(usage) = &block.template {
        // The name of the template is written after the construction's own, so the search goes on from there.
        let use_line = match cursor.next(Some("name"), &usage.name) {
            0 => line,
            found => found,
        };
        match templates.get(usage.name.as_str()) {
            None => {
                unresolved = true;
                let message = format!("construction {name}: no template {} is declared before it in this grammar", usage.name);
                out.push(diag(p, rel, use_line, message));
            }
            Some(&found) => {
                template = Some(found);
                if found.params.len() == usage.args.len() {
                    instance = found.seq.as_deref().map(|seq| substitute(seq, &found.params, &usage.args));
                } else {
                    let message = format!(
                        "construction {name}: template {} takes {} arguments, not {}",
                        usage.name,
                        found.params.len(),
                        usage.args.len()
                    );
                    out.push(diag(p, rel, use_line, message));
                }
            }
        }
    }
    if block.seq.is_none() && !template.is_some_and(|t| t.seq.is_some()) && !unresolved {
        out.push(diag(p, rel, line, format!("construction {name} has no seq, its own or its template's")));
    }
    if has_header {
        if let Some(seq) = &block.seq {
            let at = match cursor.clone().next(Some("seq"), seq) {
                0 => line,
                found => found,
            };
            for symbol in unknown(seq, known) {
                out.push(diag(p, rel, at, format!("construction {name}: {symbol} is no class and no rule")));
            }
        } else if let (Some(seq), Some(found)) = (&instance, template) {
            // A symbol that is wrong in the template itself is reported there; this is what an argument brings.
            let own = |s: &str| known(s) || found.params.iter().any(|param| param.as_str() == s);
            let reported = found.seq.as_deref().map_or_else(Vec::new, |text| unknown(text, &own));
            for symbol in unknown(seq, known) {
                if !reported.contains(&symbol) {
                    let message = format!("construction {name}: {symbol} (brought by the arguments of its template) is no class and no rule");
                    out.push(diag(p, rel, line, message));
                }
            }
        }
    }
    let means = block.means.is_some()
        || block.meaning.is_some()
        || template.is_some_and(|t| t.means.is_some() || t.meaning.is_some());
    if !means && !unresolved {
        out.push(diag(p, rel, line, format!("construction {name} has neither means nor meaning")));
    }
}

/// A recipe with `bind`, `fixed`, `require` or `ignore` has a `head`.
fn recipe(p: &Package, rel: &str, line: u32, block: &Block, out: &mut Vec<Diag>) {
    if let Some(meaning) = &block.meaning {
        if !recipe_has_head(meaning) {
            out.push(diag(p, rel, line, format!("{}: its meaning has bind, fixed, require or ignore but no head", block.name)));
        }
    }
}
