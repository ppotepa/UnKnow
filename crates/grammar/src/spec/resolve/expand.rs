//! Expansion of one alternative into sequences: optional items double them, repeated items become
//! repetition rules.

use super::Resolver;
use crate::spec::{Quant, ResItem, MAX_SEQUENCES};
use crate::{Elem, Prod, Rule, Sym};

impl<'a> Resolver<'a> {
    /// The sequences of an alternative: each optional item doubles them (without, with), each
    /// repeated item becomes a rule that repeats it. No sequence may be empty.
    pub(super) fn expand(&mut self, items: &[ResItem], line: usize) -> Result<Vec<Vec<Elem>>, String> {
        let mut seqs: Vec<Vec<Elem>> = vec![Vec::new()];
        for it in items {
            let Some(sym) = &it.sym else {
                continue;
            };
            let base = Elem {
                sym: sym.clone(),
                label: it.label.clone(),
            };
            let elem = if it.quant == Quant::Star {
                let star = self.star_rule(base);
                Elem {
                    sym: Sym::Rule(star),
                    label: it.label.clone(),
                }
            } else {
                base
            };
            let optional = it.quant != Quant::One;
            let mut next = Vec::with_capacity(seqs.len() * 2);
            for s in seqs {
                if optional {
                    next.push(s.clone());
                }
                let mut t = s;
                t.push(elem.clone());
                next.push(t);
            }
            if next.len() > MAX_SEQUENCES {
                return Err(format!("line {line}: more than {MAX_SEQUENCES} sequences"));
            }
            seqs = next;
        }
        if seqs.iter().any(|s| s.is_empty()) {
            return Err(format!("line {line}: a sequence is empty"));
        }
        Ok(seqs)
    }

    /// A repetition rule `_starN` for the element `x`: `x` or `x _starN`. Both kids carry the label of `x`.
    fn star_rule(&mut self, x: Elem) -> usize {
        let id = self.rules.len();
        let star = x.sym.clone();
        let p1 = self.prods.len();
        self.prods.push(Prod {
            lhs: id,
            items: vec![x.clone()],
            construction: None,
        });
        let p2 = self.prods.len();
        self.prods.push(Prod {
            lhs: id,
            items: vec![
                x.clone(),
                Elem {
                    sym: Sym::Rule(id),
                    label: x.label.clone(),
                },
            ],
            construction: None,
        });
        self.rules.push(Rule {
            name: format!("_star{id}"),
            prods: vec![p1, p2],
            star: Some(star),
            nest: None,
        });
        id
    }
}
