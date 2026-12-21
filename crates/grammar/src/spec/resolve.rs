//! Resolution of the names of a read grammar: classes, features and rules become indices, and every
//! alternative becomes productions (the expansion is in `expand`).

use crate::spec::{parse_item, RawSym, ResItem, Source};
use crate::{Construction, Elem, Grammar, Prod, Rule, Sym};

mod expand;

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
        let mut res = Resolver::new(self);
        for (ri, raw) in self.rules.iter().enumerate() {
            for (line, alt) in &raw.alts {
                let items = res.items(alt, *line)?;
                for seq in res.expand(&items, *line)? {
                    res.push_prod(ri + 1, seq, None);
                }
            }
        }
        let mut constructions = Vec::new();
        for (ci, c) in self.constructions.iter().enumerate() {
            let words: Vec<String> = c.seq.split_whitespace().map(str::to_string).collect();
            let items = res.items(&words, c.seq_line)?;
            for seq in res.expand(&items, c.seq_line)? {
                res.push_prod(0, seq, Some(ci));
            }
            constructions.push(Construction {
                name: c.name.clone(),
                template: c.template.clone(),
                seq: c.seq.clone(),
                means: c.means.clone(),
                semantics: c.semantics.iter().map(|(_, v)| v.clone()).collect(),
                semantics_lines: c.semantics.iter().map(|(l, _)| *l).collect(),
                level: c.level.clone(),
                penalty: c.penalty,
                examples: c.examples.clone(),
                fields: c.other.clone(),
            });
        }
        let Resolver { rules, prods, .. } = res;
        Ok(Grammar {
            classes: self.classes.clone(),
            features: self.features.clone(),
            open,
            rules,
            prods,
            constructions,
        })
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
    rules: Vec<Rule>,
    prods: Vec<Prod>,
}

impl<'a> Resolver<'a> {
    fn new(src: &'a Source) -> Self {
        let mut rules = vec![Rule {
            name: "Line".to_string(),
            prods: Vec::new(),
            star: None,
        }];
        rules.extend(src.rules.iter().map(|r| Rule {
            name: r.name.clone(),
            prods: Vec::new(),
            star: None,
        }));
        Resolver {
            src,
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

    fn items(&self, words: &[String], line: usize) -> Result<Vec<ResItem>, String> {
        let mut out = Vec::new();
        for w in words {
            let raw = parse_item(w, line)?;
            let sym = match raw.sym {
                RawSym::Drop => None,
                RawSym::Lit(s) => Some(Sym::Lit(s)),
                RawSym::Name(name, feats) => Some(self.name_sym(&name, &feats, line)?),
            };
            out.push(ResItem {
                sym,
                label: raw.label,
                quant: raw.quant,
            });
        }
        Ok(out)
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
