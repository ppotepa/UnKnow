//! Which productions can start with a token: the terminals each rule and production may begin with, worked out once when
//! the grammar is built. The chart opens only the productions the next token can start, so a line costs about as much as
//! the constructions that fit it and not as much as the whole grammar. Worked out beside it: the terminals a production
//! cannot be complete without, and the fewest tokens it takes ([`Needs`]). A production that needs a mark or a word the
//! rest of the line does not hold is in no parse of it.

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

/// What every production needs of the rest of a line, as bits over all terminals of the grammar, and its least length.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Needs {
    classes: Vec<(u16, u64, usize)>,
    literals: BTreeMap<String, usize>,
    prods: Vec<Vec<u64>>,
    least: Vec<usize>,
    words: usize,
}

impl Needs {
    pub(crate) fn of(rules: &[Rule], prods: &[Prod]) -> Needs {
        let mut out = Needs::default();
        let mut next = 0;
        for sym in prods.iter().flat_map(|p| &p.items).map(|e| &e.sym) {
            match sym {
                Sym::Class(c, f) if !out.classes.iter().any(|(d, g, _)| (d, g) == (c, f)) => out.classes.push((*c, *f, next)),
                Sym::Lit(s) if !out.literals.contains_key(s) => drop(out.literals.insert(s.clone(), next)),
                _ => continue,
            }
            next += 1;
        }
        out.words = next.div_ceil(64);
        // from "needs everything" down, and from "never complete" down, until nothing moves
        let mut by_rule = vec![vec![u64::MAX; out.words]; rules.len()];
        let mut least = vec![usize::MAX; rules.len()];
        loop {
            let mut moved = false;
            for (r, rule) in rules.iter().enumerate() {
                let mut needs = vec![u64::MAX; out.words];
                let mut length = usize::MAX;
                for &p in &rule.prods {
                    let (bits, n) = out.sum(&prods[p], &by_rule, &least);
                    needs.iter_mut().zip(bits).for_each(|(have, new)| *have &= new);
                    length = length.min(n);
                }
                if needs != by_rule[r] || length != least[r] {
                    (by_rule[r], least[r], moved) = (needs, length, true);
                }
            }
            if !moved {
                break;
            }
        }
        (out.prods, out.least) = prods.iter().map(|p| out.sum(p, &by_rule, &least)).unzip();
        out
    }

    /// The needs of all items of a production together, and the sum of their lengths.
    fn sum(&self, prod: &Prod, by_rule: &[Vec<u64>], least: &[usize]) -> (Vec<u64>, usize) {
        let mut bits = vec![0u64; self.words];
        let mut length = 0usize;
        for item in &prod.items {
            let at = match &item.sym {
                Sym::Rule(r) => {
                    bits.iter_mut().zip(&by_rule[*r]).for_each(|(have, new)| *have |= new);
                    length = length.saturating_add(least[*r]);
                    continue;
                }
                Sym::Class(c, f) => self.classes.iter().find(|(d, g, _)| (d, g) == (c, f)).map(|(_, _, at)| *at),
                Sym::Lit(s) => self.literals.get(s).copied(),
            };
            if let Some(at) = at {
                bits[at / 64] |= 1 << (at % 64);
            }
            length = length.saturating_add(1);
        }
        (bits, length)
    }

    pub(super) fn words(&self) -> usize {
        self.words
    }

    /// Sets in `bits` the terminals the token can be read as, as [`Firsts::of_token`].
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

    /// Whether a rest of a line of `left` tokens, readable as the terminals `held`, can hold the production.
    pub(super) fn met(&self, prod: usize, held: &[u64], left: usize) -> bool {
        self.least[prod] <= left && self.prods[prod].iter().zip(held).all(|(need, have)| need & !have == 0)
    }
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
