//! Resolution of the names of a read grammar: classes, features and rules become indices, and every
//! alternative becomes productions (the expansion is in `expand`).

use crate::spec::{parse_item, RawSym, ResItem, Source};
use crate::{Agreement, Construction, Elem, Given, Grammar, Prod, Rule, Sym};

mod expand;
mod nest;

impl Source {
    /// Resolves every symbol, expands the alternatives and sequences, and builds the grammar.
    pub(super) fn resolve(&self) -> Result<Grammar, String> {
        let mut open = Vec::new();
        for (line, name) in &self.open {
            let id = self
                .class_id(name)
                .ok_or_else(|| format!("line {line}: open class {name} is not declared"))?;
            open.push(id);
        }
        for (line, g) in &self.gives {
            let known = self.rules.iter().find(|r| r.name == g.rule).ok_or_else(|| format!("line {line}: gives names no rule {}", g.rule))?;
            let quoted: Vec<String> = g.words.iter().map(|w| format!("\"{w}\"")).collect();
            if !known.alts.iter().any(|(_, alt)| *alt == quoted) {
                return Err(format!("line {line}: {} has no alternative {}", g.rule, quoted.join(" ")));
            }
        }
        let nested = self.nested()?;
        let mut res = Resolver::new(self, &nested);
        for (ri, raw) in self.rules.iter().enumerate() {
            for (line, alt) in &raw.alts {
                let items = res.items(alt, *line, false)?;
                for seq in res.expand(&items, *line)? {
                    res.push_prod(ri + 1, seq, None);
                }
            }
        }
        for (k, &ci) in nested.iter().enumerate() {
            let c = &self.constructions[ci];
            let words: Vec<String> = c.seq.split_whitespace().map(str::to_string).collect();
            let items = res.items(&words, c.seq_line, true)?;
            for seq in res.expand(&items, c.seq_line)? {
                res.push_prod(self.rules.len() + 1 + k, seq, None);
            }
        }
        let mut constructions = Vec::new();
        for (ci, c) in self.constructions.iter().enumerate() {
            let words: Vec<String> = c.seq.split_whitespace().map(str::to_string).collect();
            let items = res.items(&words, c.seq_line, true)?;
            for seq in res.expand(&items, c.seq_line)? {
                res.push_prod(0, seq, Some(ci));
            }
            let agreements = res.agreements(ci, &c.agreements)?;
            constructions.push(Construction {
                name: c.name.clone(),
                template: c.template.clone(),
                seq: c.seq.clone(),
                means: c.means.clone(),
                semantics: c.semantics.iter().map(|(_, v)| v.clone()).collect(),
                semantics_lines: c.semantics.iter().map(|(l, _)| *l).collect(),
                level: c.level.clone(),
                penalty: c.penalty,
                agreements,
                examples: c.examples.clone(),
                fields: c.other.clone(),
                gives: self.reached(&c.seq, c.seq_line)?,
            });
        }
        let Resolver { rules, prods, .. } = res;
        let firsts = crate::chart::Firsts::of(&rules, &prods);
        let needs = crate::chart::Needs::of(&rules, &prods);
        Ok(Grammar {
            firsts,
            needs,
            classes: self.classes.clone(),
            features: self.features.clone(),
            open,
            rules,
            prods,
            constructions,
            gives: self.gives.iter().map(|(_, g)| g.clone()).collect(),
            print: 0,
        })
    }

    /// The `gives` lines of the rules a `seq` reaches, directly, through other rules and through `@NAME`.
    fn reached(&self, seq: &str, line: usize) -> Result<Vec<Given>, String> {
        if self.gives.is_empty() {
            return Ok(Vec::new());
        }
        let mut seen: Vec<String> = Vec::new();
        let mut open: Vec<String> = seq.split_whitespace().map(str::to_string).collect();
        while let Some(word) = open.pop() {
            let RawSym::Name(name, _) = parse_item(&word, line)?.sym else { continue };
            if seen.contains(&name) {
                continue;
            }
            if let Some(inner) = name.strip_prefix('@') {
                let nested = self.constructions.iter().find(|c| c.name == inner);
                open.extend(nested.into_iter().flat_map(|c| c.seq.split_whitespace().map(str::to_string)));
            }
            let rule = self.rules.iter().find(|r| r.name == name);
            open.extend(rule.into_iter().flat_map(|r| r.alts.iter().flat_map(|(_, alt)| alt.iter().cloned())));
            seen.push(name);
        }
        Ok(self.gives.iter().filter(|(_, g)| seen.contains(&g.rule)).map(|(_, g)| g.clone()).collect())
    }

    fn class_id(&self, name: &str) -> Option<u16> {
        self.classes
            .iter()
            .position(|c| c == name)
            .and_then(|i| u16::try_from(i).ok())
    }
}

/// The state of resolution: the rules (`Line` first, then the text's rules in order, then the
/// repetition rules made on the way) and the productions.
struct Resolver<'a> {
    src: &'a Source,
    /// The constructions that stand as `@NAME` somewhere; the rule of the k-th is `src.rules.len() + 1 + k`.
    nested: &'a [usize],
    rules: Vec<Rule>,
    prods: Vec<Prod>,
}

impl<'a> Resolver<'a> {
    fn new(src: &'a Source, nested: &'a [usize]) -> Self {
        let mut rules = vec![Rule {
            name: "Line".to_string(),
            prods: Vec::new(),
            star: None,
            nest: None,
        }];
        rules.extend(src.rules.iter().map(|r| Rule {
            name: r.name.clone(),
            prods: Vec::new(),
            star: None,
            nest: None,
        }));
        rules.extend(nested.iter().map(|&ci| Rule {
            name: src.constructions[ci].name.clone(),
            prods: Vec::new(),
            star: None,
            nest: Some(ci),
        }));
        Resolver {
            src,
            nested,
            rules,
            prods: Vec::new(),
        }
    }

    /// The index of a text rule: rule i of the text is index i + 1 (0 is `Line`).
    fn rule_id(&self, name: &str) -> Option<usize> {
        self.src
            .rules
            .iter()
            .position(|r| r.name == name)
            .map(|i| i + 1)
    }

    /// The items of a sequence; `@NAME` is allowed only where `nest_ok` (the `seq` of a construction).
    fn items(&self, words: &[String], line: usize, nest_ok: bool) -> Result<Vec<ResItem>, String> {
        let mut out = Vec::new();
        for w in words {
            let raw = parse_item(w, line)?;
            let sym = match raw.sym {
                RawSym::Drop => None,
                RawSym::Lit(s) => Some(Sym::Lit(s)),
                RawSym::Name(name, feats) => match name.strip_prefix('@') {
                    Some(inner) => Some(self.nest_sym(inner, &feats, line, nest_ok)?),
                    None => Some(self.name_sym(&name, &feats, line)?),
                },
            };
            out.push(ResItem {
                sym,
                label: raw.label,
                quant: raw.quant,
            });
        }
        Ok(out)
    }

    /// The rule that stands for `@inner`.
    fn nest_sym(&self, inner: &str, feats: &[String], line: usize, nest_ok: bool) -> Result<Sym, String> {
        if !nest_ok {
            return Err(format!("line {line}: @{inner}: a construction stands inside another only in a seq"));
        }
        if !feats.is_empty() {
            return Err(format!("line {line}: @{inner} takes no features"));
        }
        let at = self.nested.iter().position(|&ci| self.src.constructions[ci].name == inner);
        match at {
            Some(k) => Ok(Sym::Rule(self.src.rules.len() + 1 + k)),
            None => Err(format!("line {line}: @{inner} names no construction")),
        }
    }

    fn name_sym(&self, name: &str, feats: &[String], line: usize) -> Result<Sym, String> {
        if let Some(r) = self.rule_id(name) {
            if !feats.is_empty() {
                return Err(format!("line {line}: rule {name} takes no features"));
            }
            return Ok(Sym::Rule(r));
        }
        let Some(c) = self.src.class_id(name) else {
            return Err(format!("line {line}: unknown symbol {name}"));
        };
        let mut mask = 0u64;
        for f in feats {
            let Some(i) = self.src.features.iter().position(|x| x == f) else {
                return Err(format!("line {line}: unknown feature {f}"));
            };
            mask |= 1u64 << i;
        }
        Ok(Sym::Class(c, mask))
    }

    /// The `agree` lines of construction `ci`: `PATH ~ PATH : FEAT FEAT ...`. A path is labels joined by `.` and its
    /// first step must name an item of the construction (by label, or by symbol when the item has none); every
    /// feature must be declared.
    fn agreements(&self, ci: usize, lines: &[(usize, String)]) -> Result<Vec<Agreement>, String> {
        let mut out = Vec::new();
        for (line, text) in lines {
            let bad = |why: &str| format!("line {line}: agree {text}: {why}");
            let (paths, feats) = text.split_once(':').ok_or_else(|| bad("expected PATH ~ PATH : FEATURES"))?;
            let (left, right) = paths.split_once('~').ok_or_else(|| bad("expected PATH ~ PATH : FEATURES"))?;
            let mut sides = Vec::new();
            for side in [left, right] {
                let mut alternatives = Vec::new();
                for alt in side.split('|') {
                    let path: Vec<String> = alt.trim().split('.').map(str::to_string).collect();
                    if path.iter().any(|step| !crate::spec::valid_name(step)) {
                        return Err(bad("a path is names joined by '.', alternatives joined by '|'"));
                    }
                    let known = self.prods.iter().filter(|p| p.construction == Some(ci)).any(|p| {
                        p.items.iter().any(|e| match (&e.label, &e.sym) {
                            (Some(l), _) => *l == path[0],
                            (None, Sym::Rule(r)) => self.rules[*r].name == path[0],
                            (None, Sym::Class(c, _)) => self.src.classes[usize::from(*c)] == path[0],
                            (None, Sym::Lit(_)) => false,
                        })
                    });
                    if !known {
                        return Err(bad(&format!("no item {} in the construction", path[0])));
                    }
                    alternatives.push(path);
                }
                sides.push(alternatives);
            }
            let mut mask = 0u64;
            for f in feats.split_whitespace() {
                let Some(i) = self.src.features.iter().position(|x| x == f) else {
                    return Err(format!("line {line}: unknown feature {f}"));
                };
                mask |= 1u64 << i;
            }
            if mask == 0 {
                return Err(bad("no features"));
            }
            let right = sides.pop().unwrap_or_default();
            let left = sides.pop().unwrap_or_default();
            out.push(Agreement { left, right, feats: mask });
        }
        Ok(out)
    }

    fn push_prod(&mut self, lhs: usize, items: Vec<Elem>, construction: Option<usize>) {
        let id = self.prods.len();
        self.prods.push(Prod {
            lhs,
            items,
            construction,
        });
        self.rules[lhs].prods.push(id);
    }
}
