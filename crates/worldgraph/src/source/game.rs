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
        self.check_trade_names(errs);
    }

    /// A trade is named in the language by its word with a capital (`trade baker` is the legend's `Baker`). The
    /// declaration must not contradict the legend lines of the same file: a trade word that is spelt as another
    /// trade's word apart from case (`Smith` after `smith`) would have one name at two codes, and one that is the
    /// legend name of a line aimed at another entry (`trade boar = baker` against `legend Boar = boar`) would be
    /// read as that other thing. The codecs (`lingua::mcl::codes`) end their named codes at such a trade; this
    /// refuses it before anything is generated. A word with no legend line (an alias) is legal.
    fn check_trade_names(&self, errs: &mut Vec<Problem>) {
        let mut earlier: Vec<&str> = Vec::new();
        for g in self.game.iter().filter(|g| g.list == "trade") {
            if let Some(first) = earlier.iter().find(|t| t.eq_ignore_ascii_case(&g.name)) {
                errs.push(self.problem(g.at, format!("`trade {}` is the same word as `trade {first}` apart from its case: a trade has one name", g.name)));
            }
            earlier.push(g.name.as_str());
            let mut letters = g.name.chars();
            let Some(c) = letters.next() else { continue };
            let name = c.to_ascii_uppercase().to_string() + letters.as_str();
            if let Some(l) = self.game.iter().find(|l| l.list == "legend" && l.name == name && l.target != g.target) {
                errs.push(self.problem(g.at, format!("`trade {}` is named `{name}` in the language, but `legend {name}` on line {} is another concept: name the trade another word", g.name, l.at.line)));
            }
        }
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
        let mut tried: Vec<&str> = Vec::new();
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
                    if crate::tables::NON_WORK_PLACES.contains(&g.name.as_str()) {
                        errs.push(self.problem(g.at, format!("nobody works at a {}: `{}` has no `workplace` line; the roster never gives it one", g.name.to_lowercase(), g.name)));
                    }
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
                    if tried.contains(&to) {
                        errs.push(self.problem(g.at, format!("a cook tries the activity `{to}` twice: each activity stands once in the cook lines")));
                    }
                    tried.push(to);
                }
                _ => {}
            }
        }
    }
}
