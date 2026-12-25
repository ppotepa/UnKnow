//! Which productions can start with a token: the terminals each rule and production may begin with, worked out once when
//! the grammar is built. The chart opens only the productions the next token can start, so a line costs about as much as
//! the constructions that fit it and not as much as the whole grammar.

use crate::{Prod, Rule, Sym, Token};
use std::collections::{BTreeMap, BTreeSet};

/// The terminals a production may begin with, as bits over `terms`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Firsts {
    classes: Vec<(u16, u64, usize)>,
    literals: BTreeMap<String, usize>,
    prods: Vec<Vec<u64>>,
    words: usize,
    /// Every literal word of the grammar, wherever it stands.
    written: BTreeSet<String>,
}

impl Firsts {
    /// No production is empty (the compiler of the text refuses that), so what a production begins with is what its first
    /// symbol begins with.
    pub(crate) fn of(rules: &[Rule], prods: &[Prod]) -> Firsts {
        let mut out = Firsts::default();
        let mut next = 0;
        for prod in prods {
            match prod.items.first().map(|e| &e.sym) {
                Some(Sym::Class(c, f)) if !out.classes.iter().any(|(d, g, _)| (d, g) == (c, f)) => out.classes.push((*c, *f, next)),
                Some(Sym::Lit(s)) if !out.literals.contains_key(s) => drop(out.literals.insert(s.clone(), next)),
                _ => continue,
            }
            next += 1;
        }
        out.written = prods.iter().flat_map(|p| &p.items).filter_map(|e| if let Sym::Lit(s) = &e.sym { Some(s.clone()) } else { None }).collect();
        out.words = next.div_ceil(64);
        let mut by_rule = vec![vec![0u64; out.words]; rules.len()];
        loop {
            let mut moved = false;
            for prod in prods {
                let Some(starts) = out.starts(prod, &by_rule) else { continue };
                for (have, new) in by_rule[prod.lhs].iter_mut().zip(starts) {
                    moved |= new & !*have != 0;
                    *have |= new;
                }
            }
            if !moved {
                break;
            }
        }
        out.prods = prods.iter().map(|p| out.starts(p, &by_rule).unwrap_or_default()).collect();
        out
    }

    fn starts(&self, prod: &Prod, by_rule: &[Vec<u64>]) -> Option<Vec<u64>> {
        let bit = |at: usize| {
            let mut bits = vec![0u64; self.words];
            bits[at / 64] |= 1 << (at % 64);
            bits
        };
        match &prod.items.first()?.sym {
            Sym::Rule(r) => by_rule.get(*r).cloned(),
            Sym::Class(c, f) => self.classes.iter().find(|(d, g, _)| (d, g) == (c, f)).map(|(_, _, at)| bit(*at)),
            Sym::Lit(s) => self.literals.get(s).map(|at| bit(*at)),
        }
    }

    /// Whether the grammar is written with the word.
    pub(crate) fn written(&self, word: &str) -> bool {
        self.written.contains(word)
    }

    /// How many words a row of terminals takes.
    pub(super) fn words(&self) -> usize {
        self.words
    }

    /// Sets in `bits` (empty, [`Firsts::words`] long) the terminals the token can be read as; `open` says which classes
    /// a word with no reading may stand for.
    pub(super) fn of_token(&self, token: &Token, open: impl Fn(u16) -> bool, bits: &mut [u64]) {
        let mut set = |at: usize| bits[at / 64] |= 1 << (at % 64);
        if let Some(at) = self.literals.get(token.text.as_str()) {
            set(*at);
        }
        for (class, feats, at) in &self.classes {
            if token.lex.iter().any(|l| l.class == *class && (l.feats & feats) == *feats) || open(*class) {
                set(*at);
            }
        }
    }

    /// Whether the production can start with a token of these terminals.
    pub(super) fn can_start(&self, prod: usize, token: &[u64]) -> bool {
        self.prods[prod].iter().zip(token).any(|(a, b)| a & b != 0)
    }
}
