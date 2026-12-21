//! Looking things up in a [`Source`]: concepts by name and by kind, the dimensions, relations and frames, what the
//! activities say of their roles, and the names the checks offer for a mistyped one.

use super::*;

impl Source {
    /// The position of each concept by its name.
    pub fn index(&self) -> BTreeMap<&str, usize> {
        let mut m = BTreeMap::new();
        for (i, c) in self.concepts.iter().enumerate() {
            m.entry(c.id.as_str()).or_insert(i);
        }
        m
    }

    /// Whether a concept is the named kind or belongs to it, however far up.
    pub fn under(&self, index: &BTreeMap<&str, usize>, id: &str, kind: &str) -> bool {
        let mut cur = Some(id);
        for _ in 0..=self.concepts.len() {
            let Some(c) = cur else { return false };
            if c == kind {
                return true;
            }
            cur = index.get(c).and_then(|&i| self.concepts[i].parent.as_ref()).map(|p| p.0.as_str());
        }
        false
    }

    pub fn dim(&self, name: &str) -> Option<&Dim> {
        self.dims.iter().find(|d| d.name == name)
    }

    pub fn relation(&self, name: &str) -> Option<&Relation> {
        self.relations.iter().find(|r| r.name == name)
    }

    /// The one who does an activity: the first of the doer's roles its entry fills.
    pub fn doer_of<'a>(&self, c: &'a Concept) -> Option<&'a str> {
        self.doer.iter().find_map(|d| c.roles.iter().find(|r| &r.0 == d)).map(|r| r.1.as_str())
    }

    /// What the activities say of the concepts in their roles, in the order of the activities.
    pub fn given(&self) -> Vec<Given<'_>> {
        let index = self.index();
        let mut out: Vec<Given<'_>> = vec![];
        for c in self.concepts.iter().filter(|c| c.frame.is_some()) {
            let filler = |role: &str| match role {
                "activity" => Some(c.id.as_str()),
                "doer" => self.doer_of(c),
                _ => c.roles.iter().find(|r| r.0 == role).map(|r| r.1.as_str()),
            };
            for g in &self.gives {
                let (Some(who), Some(to)) = (filler(&g.who), filler(&g.what)) else { continue };
                if let Some((activity, subject)) = &g.when {
                    if !self.under(&index, &c.id, activity) || !self.under(&index, who, subject) { continue; }
                }
                // two activities may say the same of one person: the smith forges and smelts at the smithy
                if !out.iter().any(|o| (o.who, o.rel, o.to) == (who, g.rel.as_str(), to)) {
                    out.push(Given { who, rel: &g.rel, to, weight: g.weight, act: &c.id });
                }
            }
        }
        out
    }

    /// The concept a feature's value names, if it names one: `pots` and `pot` are both the pot,
    /// `baking` is the activity `bake`.
    pub(super) fn named<'a>(&'a self, index: &BTreeMap<&'a str, usize>, short: &BTreeMap<&'a str, &'a str>, v: &str) -> Option<&'a str> {
        let hit = |v: &str| index.get_key_value(v).map(|x| *x.0).or_else(|| short.get(v).copied());
        let verb = |v: &str| {
            let m = self.morph?;
            let said = |w: &&Word| w.pos == Pos::Verb && !w.lemma.contains(' ') && (m.ing(&w.lemma, w.marks.iter().any(|x| x == "double")) == v);
            self.words.iter().find(said).map(|w| w.concept.as_str())
        };
        hit(v).or_else(|| v.strip_suffix('s').and_then(hit)).or_else(|| verb(v))
    }

    pub fn frame(&self, name: &str) -> Option<&Frame> {
        self.frames.iter().find(|f| f.name == name)
    }
}

/// The names a list of `game.txt` has, in the order of the file.
pub(super) fn names_in<'a>(game: &'a [GameName], list: &str) -> Vec<&'a str> {
    game.iter().filter(|g| g.list == list).map(|g| g.name.as_str()).collect()
}

/// The message for a name that is none of `known`: the nearest of them, or else all of them.
pub(crate) fn not_known(what: &str, name: &str, known: &[&str]) -> String {
    match nearest(name, known) {
        Some(n) => format!("there is no {what} `{name}`; did you mean `{n}`?"),
        None => format!("there is no {what} `{name}`; they are: {}", known.join(", ")),
    }
}

/// The known name closest to a mistyped one, if one is close enough to be meant.
pub fn nearest<'a>(name: &str, known: &[&'a str]) -> Option<&'a str> {
    let limit = if name.len() <= 4 { 1 } else { 2 };
    let mut best: Option<(&str, usize)> = None;
    for k in known {
        let d = distance(name, k, limit);
        if d <= limit && best.map_or(true, |b| d < b.1) {
            best = Some((k, d));
        }
    }
    best.map(|b| b.0)
}

/// Edit distance, given up as `limit + 1` once it must exceed the limit.
fn distance(a: &str, b: &str, limit: usize) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > limit {
        return limit + 1;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut prev = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let cur = row[j];
            row[j] = (prev + usize::from(a[i - 1] != b[j - 1])).min(row[j] + 1).min(row[j - 1] + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

/// The message for a name that is none of `known`, when a hint may say where the known names are listed: the nearest
/// of them is offered; failing one, the hint (or nothing).
pub(super) fn unknown_or(what: &str, name: &str, known: &[&str], hint: &str) -> String {
    match nearest(name, known) {
        Some(n) => format!("there is no {what} `{name}`; did you mean `{n}`?"),
        None if hint.is_empty() => format!("there is no {what} `{name}`"),
        None => format!("there is no {what} `{name}`; {hint}"),
    }
}

pub(super) fn unknown(what: &str, name: &str, known: &[&str]) -> String {
    unknown_or(what, name, known, "")
}
