//! The names the game's code has for the concepts (`game.txt`): each list, what a name points to, and the values of the
//! four shaped lists.

use super::*;

impl Source {
    /// The names the game's code has for them.
    pub(super) fn check_game(&self, index: &BTreeMap<&str, usize>, names: &[&str], errs: &mut Vec<Problem>) {
        let dim_names: Vec<&str> = self.dims.iter().map(|d| d.name.as_str()).collect();
        let mut lists: Vec<&str> = self.lists.iter().map(String::as_str).collect();
        lists.extend(SHAPED_LISTS.iter().copied());
        let mut called: BTreeMap<(&str, &str), At> = BTreeMap::new();
        for g in &self.game {
            if !lists.contains(&g.list.as_str()) {
                errs.push(self.problem(g.at, unknown_or("list", &g.list, &lists, &format!("they are: {}", lists.join(", ")))));
            }
            if let Some(first) = called.insert((g.list.as_str(), g.name.as_str()), g.at) {
                errs.push(self.problem(g.at, format!("`{} {}` is written twice; the first is on line {}", g.list, g.name, first.line)));
            }
            if SHAPED_LISTS.contains(&g.list.as_str()) {
                continue;
            }
            let Some(to) = &g.target else { continue };
            match to.split_once(':') {
                None if !index.contains_key(to.as_str()) => errs.push(self.problem(g.at, unknown("concept", to, &names))),
                None => {}
                Some((d, v)) => match self.dim(d) {
                    None => errs.push(self.problem(g.at, unknown_or("dimension", d, &dim_names, "world/schema.txt lists them"))),
                    Some(dim) if dim.kind == DimKind::Flag || v.is_empty() => errs.push(self.problem(g.at, format!("`{to}` is no feature with a value"))),
                    Some(dim) if !dim.values.is_empty() && !dim.values.iter().any(|x| x == v) => {
                        errs.push(self.problem(g.at, format!("`{v}` is not a value of `{d}`; they are: {}", dim.values.join(", "))));
                    }
                    Some(_) => {}
                },
            }
        }
        self.check_shapes(&index, errs);
    }

    /// The values of the four shapes of `game.txt`: `workplace` (a place kind, and pairs of trades
    /// `first/later`), `home` (1, 2, 3 ... in order, each a trade), `recipe` (an activity, and the
    /// items and options of `recipe::parse`) and `cook` (1, 2, 3 ... in order, each a recipe).
    fn check_shapes(&self, index: &BTreeMap<&str, usize>, errs: &mut Vec<Problem>) {
        let places = names_in(&self.game, "place");
        let trades = names_in(&self.game, "trade");
        let recipes = names_in(&self.game, "recipe");
        let concepts: Vec<&str> = self.concepts.iter().map(|c| c.id.as_str()).collect();
        let kinds: Vec<String> = self.game.iter().filter(|g| g.list == "thing").map(|g| g.name.to_lowercase()).collect();
        let kind_names: Vec<&str> = kinds.iter().map(String::as_str).collect();
        let (mut homes, mut cooks, mut n_recipes) = (0usize, 0usize, 0usize);
        // a trade is saved and told as one byte, so a game has at most 256 of them (codes 0 to 255)
        if let Some(g) = self.game.iter().filter(|g| g.list == "trade").nth(MAX_TRADES) {
            errs.push(self.problem(g.at, format!("a game has at most {MAX_TRADES} trades: the code of a trade is one byte")));
        }
        for g in self.game.iter().filter(|g| SHAPED_LISTS.contains(&g.list.as_str())) {
            let Some(to) = g.target.as_deref() else {
                errs.push(self.problem(g.at, format!("`{} {}` needs a value: `{} {} = ...`", g.list, g.name, g.list, g.name)));
                continue;
            };
            match g.list.as_str() {
                "workplace" => {
                    if !places.contains(&g.name.as_str()) {
                        errs.push(self.problem(g.at, not_known("place kind", &g.name, &places)));
                    }
                    for pair in to.split(',') {
                        match pair.split_once('/') {
                            Some((first, later)) if !first.is_empty() && !later.is_empty() && !later.contains('/') => {
                                for t in [first, later] {
                                    if !trades.contains(&t) {
                                        errs.push(self.problem(g.at, not_known("trade", t, &trades)));
                                    }
                                }
                            }
                            _ => errs.push(self.problem(g.at, "a workplace is written `workplace Square = stallkeeper/stallkeeper`: the trade of the first shift and the trade of the later one, joined by `/`; more pairs follow after `,`".into())),
                        }
                    }
                }
                "home" => {
                    homes += 1;
                    if g.name != homes.to_string() {
                        errs.push(self.problem(g.at, format!("the homes are numbered 1, 2, 3 in the order they are written: this is `{}` and should be {homes}", g.name)));
                    }
                    if !trades.contains(&to) {
                        errs.push(self.problem(g.at, not_known("trade", to, &trades)));
                    }
                }
                "recipe" => {
                    if !index.contains_key(g.name.as_str()) {
                        errs.push(self.problem(g.at, not_known("activity", &g.name, &concepts)));
                    } else if !self.under(index, &g.name, "activity") {
                        errs.push(self.problem(g.at, format!("`{}` is no activity, and a recipe is written on one", g.name)));
                    }
                    n_recipes += 1;
                    if n_recipes == crate::recipe::MAX_RECIPES + 1 {
                        errs.push(self.problem(g.at, format!("a game has at most {} recipes: a save names a recipe by one byte", crate::recipe::MAX_RECIPES)));
                    }
                    if let Err(why) = crate::recipe::parse(to, &kind_names) {
                        errs.push(self.problem(g.at, why));
                    }
                }
                "cook" => {
                    cooks += 1;
                    if g.name != cooks.to_string() {
                        errs.push(self.problem(g.at, format!("the cooks are numbered 1, 2, 3 in the order they try recipes: this is `{}` and should be {cooks}", g.name)));
                    }
                    if !recipes.contains(&to) {
                        errs.push(self.problem(g.at, format!("`{to}` has no `recipe` line, so a cook cannot make it")));
                    }
                }
                _ => {}
            }
        }
    }
}
