//! The checks that compare the parts of a [`Source`] with each other, in the order the mistakes are reported: the schema,
//! the numbers made from the names, the numbers and bands, and the tree of concepts. A wrong tree stops the checks of
//! what the entries say (`entries.rs`), the frames and the game's names (`game.rs`) and the words (`words.rs`), since a
//! concept's kind is unknown then and each of them would say so again.

use super::*;

impl Source {
    pub(super) fn check(&self, errs: &mut Vec<Problem>) {
        let index = self.index();
        let names: Vec<&str> = self.concepts.iter().map(|c| c.id.as_str()).collect();
        self.check_schema(&index, &names, errs);
        self.check_keys(&index, errs);
        self.check_numbers(&index, &names, errs);
        let tree_from = errs.len();
        self.check_tree(&index, &names, errs);
        // with the tree wrong, a concept's kind is unknown and every check below would say so again
        if errs.len() > tree_from {
            return;
        }
        self.check_entries(&index, &names, errs);
        self.check_frames(&index, &names, errs);
        self.check_game(&index, &names, errs);
        self.check_words(&index, &names, errs);
    }

    fn check_schema(&self, index: &BTreeMap<&str, usize>, names: &[&str], errs: &mut Vec<Problem>) {
        for (i, d) in self.dims.iter().enumerate() {
            if self.dims[..i].iter().any(|o| o.name == d.name) {
                errs.push(self.problem(d.at, format!("`{}` is declared twice", d.name)));
            }
            if DERIVED.contains(&d.name.as_str()) {
                errs.push(self.problem(d.at, format!("`{}` is made from the roles of an activity and cannot be declared", d.name)));
            }
        }
        for (i, r) in self.relations.iter().enumerate() {
            if self.relations[..i].iter().any(|o| o.name == r.name) {
                errs.push(self.problem(r.at, format!("the relation `{}` is declared twice", r.name)));
            }
            if LINES.contains(&r.name.as_str()) {
                errs.push(self.problem(r.at, format!("`{}` is a line of every entry and cannot name a relation", r.name)));
            }
            if DERIVED.contains(&r.dim.as_str()) || self.dim(&r.dim).is_some_and(|d| d.kind != DimKind::Feature) {
                errs.push(self.problem(r.at, format!("`{}` cannot describe a concept as `{}`: that is no feature", r.name, r.dim)));
            }
            for k in r.from.iter().chain(&r.to) {
                if !index.contains_key(k.as_str()) {
                    errs.push(self.problem(r.at, unknown("concept", k, &names)));
                }
            }
        }
    }

    /// The numbers made from the names, which saved games hold.
    fn check_keys(&self, index: &BTreeMap<&str, usize>, errs: &mut Vec<Problem>) {
        let mut keys: BTreeMap<u32, &str> = BTreeMap::new();
        for c in &self.concepts {
            for (name, at, earlier) in std::iter::once((&c.id, c.at, false)).chain(c.was.iter().map(|w| (&w.0, w.1, true))) {
                if earlier && index.contains_key(name.as_str()) {
                    errs.push(self.problem(at, format!("`{name}` is the name of a concept now, so it cannot be an earlier name of `{}`", c.id)));
                } else if let Some(o) = keys.insert(key(name), name) {
                    if o != name {
                        errs.push(self.problem(at, format!("`{name}` and `{o}` happen to get the same number; give one of them another name")));
                    } else if name != &c.id {
                        errs.push(self.problem(at, format!("`{name}` is given twice as an earlier name")));
                    }
                }
            }
        }
    }

    /// The numbers, and what is said of them: their bands and what the activities give.
    fn check_numbers(&self, index: &BTreeMap<&str, usize>, names: &[&str], errs: &mut Vec<Problem>) {
        let number_names: Vec<&str> = self.numbers.iter().map(|n| n.name.as_str()).collect();
        for (i, n) in self.numbers.iter().enumerate() {
            if self.numbers[..i].iter().any(|o| o.name == n.name) {
                errs.push(self.problem(n.at, format!("the number `{}` is declared twice", n.name)));
            }
            if LINES.contains(&n.name.as_str()) || self.relation(&n.name).is_some() {
                errs.push(self.problem(n.at, format!("`{}` is another line of an entry and cannot name a number", n.name)));
            }
            for k in n.of.iter().filter(|k| !index.contains_key(k.as_str())) {
                errs.push(self.problem(n.at, unknown("concept", k, &names)));
            }
        }
        for b in &self.bands {
            if !self.numbers.iter().any(|n| n.name == b.number && !n.yesno) {
                errs.push(self.problem(b.at, unknown("number", &b.number, &number_names)));
            }
            let values: &[String] = self.dim(&b.dim).map(|d| d.values.as_slice()).unwrap_or(&[]);
            if values.is_empty() {
                errs.push(self.problem(b.at, format!("`{}` is no scale and no choice, so no number can give it", b.dim)));
                continue;
            }
            for (i, s) in b.steps.iter().enumerate() {
                if !values.contains(&s.value) {
                    errs.push(self.problem(b.at, format!("`{}` is not a value of `{}`; they are: {}", s.value, b.dim, values.join(", "))));
                }
                if s.from > s.to || b.steps[..i].iter().any(|o| o.from <= s.to && s.from <= o.to) {
                    errs.push(self.problem(b.at, format!("the numbers of `{}` run backwards or into another step's", s.value)));
                }
            }
        }

        for g in &self.gives {
            if let Some((activity, subject)) = &g.when {
                for kind in [activity, subject] {
                    if !index.contains_key(kind.as_str()) {
                        errs.push(self.problem(g.at, format!("unknown concept in gives condition: `{kind}`")));
                    }
                }
            }
            if self.relation(&g.rel).is_none() {
                errs.push(self.problem(g.at, unknown("relation", &g.rel, &self.relations.iter().map(|r| r.name.as_str()).collect::<Vec<_>>())));
            }
        }
    }

    fn check_tree(&self, index: &BTreeMap<&str, usize>, names: &[&str], errs: &mut Vec<Problem>) {
        let mut looped: Vec<&str> = vec![];
        let mut roots = 0;
        for (i, c) in self.concepts.iter().enumerate() {
            if index[c.id.as_str()] != i {
                let first = self.concepts[index[c.id.as_str()]].at;
                errs.push(self.problem(c.at, format!("`{}` is written twice; the first is at {}:{}", c.id, self.files[first.file as usize], first.line)));
            }
            match &c.parent {
                None => {
                    roots += 1;
                    if roots > 1 {
                        errs.push(self.problem(c.at, format!("`{}` has no `is:` line; only the top of the tree has none", c.id)));
                    }
                }
                Some((p, at)) if !index.contains_key(p.as_str()) => errs.push(self.problem(*at, unknown("concept", p, &names))),
                Some((_, at)) => {
                    // a loop is reported once, at the first of its members
                    let mut chain: Vec<&str> = vec![];
                    let mut cur = c.parent.as_ref().map(|p| p.0.as_str());
                    while let Some(p) = cur {
                        if looped.contains(&p) || chain.len() > self.concepts.len() {
                            break;
                        }
                        chain.push(p);
                        if p == c.id {
                            let through: Vec<&str> = chain.iter().copied().filter(|x| *x != c.id).collect();
                            let via = if through.is_empty() { String::new() } else { format!(", through {}", through.join(", ")) };
                            errs.push(self.problem(*at, format!("`{}` is a kind of itself{via}", c.id)));
                            looped.extend(chain.iter().copied());
                            break;
                        }
                        cur = index.get(p).and_then(|&j| self.concepts[j].parent.as_ref()).map(|p| p.0.as_str());
                    }
                }
            }
            if let Some((r, at)) = &c.reality {
                if !REALITIES.contains(&r.as_str()) {
                    errs.push(self.problem(*at, format!("`{r}` is not one of: {}", REALITIES.join(", "))));
                }
            }
        }
    }
}
