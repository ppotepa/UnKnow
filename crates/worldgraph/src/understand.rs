//! A description met in talk, matched against the concepts: "a big bird that hunts at night" is
//! the owl (SPEC section 6). Whole numbers only.
//!
//! Each word that says something makes a group: the features it may stand for, the kinds it may
//! name, the concepts it names outright, the concepts whose meaning (`en/meanings.txt`) uses it.
//! A cue word ("lives", "made", "with") tells which dimensions the words after it are about. The
//! last word before the first clause says what is spoken of: the insect in "a night flying insect
//! that ..."; a concept named further on is only what the thing has to do with. A concept's score is how much of the description it fits, rare words counting more than common
//! ones, and a little for how much of the concept the description tells.

use crate::data::{wv, FeatId, Graph, NodeId};

/// The part of a word its forms share: "baking", "bakes" and "baked" are all "bak".
pub fn stem(w: &str) -> String {
    let mut w = w.to_lowercase();
    let n = w.chars().count();
    let cut = |w: &str, k: usize| w[..w.len() - k].to_string();
    if n > 4 && w.ends_with("ies") { w = cut(&w, 3) + "y"; }
    else if n > 4 && (w.ends_with("shes") || w.ends_with("ches") || w.ends_with("xes") || w.ends_with("ses")) { w = cut(&w, 2); }
    else if n > 3 && w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("us") { w = cut(&w, 1); }
    else if n > 5 && w.ends_with("ing") { w = undouble(cut(&w, 3)); }
    else if n > 5 && w.ends_with("ied") { w = cut(&w, 3) + "y"; }
    else if n > 4 && w.ends_with("ed") { w = undouble(cut(&w, 2)); }
    else if n > 5 && w.ends_with("ly") { w = cut(&w, 2); }
    if w.len() > 3 && w.ends_with('e') { w = cut(&w, 1); }
    if w.len() > 3 && w.ends_with('y') { w = cut(&w, 1) + "i"; }
    w
}

/// "chopp" -> "chop"; "fall" and "pass" keep their double letter.
fn undouble(w: String) -> String {
    let c: Vec<char> = w.chars().collect();
    match c.as_slice() {
        [.., _, a, b] if a == b && !matches!(b, 'l' | 's' | 'z' | 'f') => w[..w.len() - 1].to_string(),
        _ => w,
    }
}

pub fn tokens(text: &str) -> Vec<String> {
    let t = text.to_lowercase().replace('\u{2019}', "'");
    t.split(|c: char| !(c.is_ascii_lowercase() || c == '-' || c == '\''))
        .map(|w| w.strip_suffix("'s").unwrap_or(w).trim_matches(|c| c == '\'' || c == '-').to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

/// What one word of a description may stand for.
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub t: String,
    /// Features and how surely the word means each, 0 to 100.
    pub keys: Vec<(FeatId, u8)>,
    /// Kinds it names: "bird", "someone".
    pub kinds: Vec<NodeId>,
    /// Concepts it names outright.
    pub own: Vec<NodeId>,
    /// Concepts whose meaning uses it.
    pub meant: Vec<NodeId>,
    /// Concepts whose meaning denies it.
    pub denied: Vec<NodeId>,
    /// Concepts people tell with it.
    pub hinted: Vec<NodeId>,
    /// "of the opposite of what it names"
    pub anti: Vec<FeatId>,
    /// It stands before the first clause, where what is spoken of is named.
    pub front: bool,
    /// Like a man or like a woman: what the one spoken of is told to be.
    pub sex: Option<FeatId>,
    /// It was denied: "not wet" is not the wet one.
    pub not: bool,
    /// It says what is spoken of: "a big bird that hunts at night".
    pub head: bool,
    /// The head, with more told after it: "a worker who shapes clay" is some worker, not the
    /// worker in general.
    pub genus: bool,
}

impl Group {
    fn is_empty(&self) -> bool { self.keys.is_empty() && self.kinds.is_empty() && self.own.is_empty() && self.meant.is_empty() && self.denied.is_empty() && self.hinted.is_empty() }
}

#[derive(Clone, Debug)]
pub struct Hit { pub id: NodeId, /// 0 to 1000
    pub score: u32 }
impl Hit {
    pub fn pct(&self) -> u32 { (self.score + 5) / 10 }
}

pub struct Understood { pub res: Vec<Hit>, pub groups: Vec<Group>, pub unknown: Vec<String> }

pub enum Verdict { Unknown, Unsure(NodeId), Ambiguous(NodeId, NodeId), Understood(NodeId) }

pub enum Learned { Confirms(NodeId), Contradicts(NodeId, Vec<String>), Synonym(String, NodeId), Proto(String, Vec<FeatId>) }

/// Words that end the first part of a description, beside the cues.
const CLAUSE: [&str; 13] = ["that", "which", "who", "whom", "whose", "to", "when", "until", "because", "after", "before", "between", "than"];
const ARTICLES: [&str; 8] = ["a", "an", "the", "your", "you", "his", "their", "its"];
/// Words that deny the next one that says something. The opposite of sharp is not sharp.
pub const NOT: [&str; 7] = ["not", "no", "never", "without", "opposite", "unlike", "nor"];
const SEX: [&str; 2] = ["like:man", "like:woman"];
/// How well a concept fits a word that names it: as what is spoken of, as the kind of it, or as
/// something told of it.
const NAMED: (u32, u32, u32) = (100, 45, 20);
/// How well a concept fits a word of en/hints.txt.
const HINTED: u32 = 90;
/// What is left of a score, in hundredths, when the description speaks of another kind of thing; when it
/// begins as no description of the concept's domain does; when it tells of a person with no word for
/// one; when it tells of a deed without "to".
const OTHER: (u32, u32, u32, u32) = (75, 60, 75, 60);
/// The share of a score that comes from how much of the concept was told, in hundredths.
const TOLD: u32 = 15;
/// Dimensions that say nothing a person would tell of a thing.
const SILENT: [&str; 4] = ["rarity", "frame", "animate", "alive"];
/// A fit below this, in thousandths, is no guess at all.
const LEAST: u32 = 150;
/// Below this the guess is said as a question.
const SURE: u32 = 520;
/// Two guesses closer than this are both offered.
const CLOSE: u32 = 45;

impl Graph {
    /// What the words of a description may stand for, and the words that say nothing to the graph.
    pub fn groups(&self, text: &str) -> (Vec<Group>, Vec<String>) {
        // "flat-topped" is flat and topped, "in-law" is one word
        let toks: Vec<String> = tokens(text).into_iter().flat_map(|t| if self.words.find(&t).is_empty() { t.split('-').map(String::from).collect() } else { vec![t] }).filter(|t| !t.is_empty()).collect();
        let (mut gs, mut unk): (Vec<Group>, Vec<String>) = (vec![], vec![]);
        let mut cue: Option<&Vec<String>> = None;
        let mut denied = false;
        // still before the first clause, and the last word was one the graph knows
        let (mut open, mut known) = (true, false);
        let mut i = 0;
        while i < toks.len() {
            let t = &toks[i];
            if open && (self.lex.cues.contains_key(t) || CLAUSE.contains(&t.as_str())) {
                if let (true, Some(g)) = (known, gs.last_mut()) { g.head = true; g.genus = i + 1 < toks.len(); }
                open = false;
            }
            // "the moment a baby comes", "the rules a town keeps": a new article begins a clause too
            if open && known && ARTICLES.contains(&t.as_str()) {
                if let Some(g) = gs.last_mut() { g.head = true; g.genus = true; }
                open = false;
            }
            if let Some(c) = self.lex.cues.get(t) {
                // "serves", "hunts" and "between" say something themselves as well
                if !self.lex.is_stop(t) {
                    let mut g = self.group(t, None);
                    g.keys.clear();
                    g.own.clear();
                    g.kinds.clear();
                    if !g.is_empty() { gs.push(g); }
                }
                cue = Some(c);
                i += 1;
                continue;
            }
            // "feeling unwell": the first word tells that a state is spoken of, see `understand`
            if self.lex.is_stop(t) || (i == 0 && t == "feeling" && toks.len() > 1) { i += 1; continue; }
            // the longest run of words that is one word of the lexicon
            let mut n = 1;
            for k in (2..=4.min(toks.len() - i)).rev() {
                if self.words.find(&toks[i..i + k].join(" ")).iter().any(|h| h.whole) { n = k; break; }
            }
            let said = toks[i..i + n].join(" ");
            if NOT.contains(&said.as_str()) { denied = true; i += n; continue; }
            let mut g = self.group(&said, cue);
            g.not = std::mem::take(&mut denied);
            g.front = open;
            known = !g.is_empty();
            if known { gs.push(g); } else { unk.push(said); }
            i += n;
        }
        if let (true, true, Some(g)) = (open, known, gs.last_mut()) { g.head = true; }
        // "someone" further on says nothing: everything is done to someone
        gs.retain(|g| g.head || !["someone", "somebody", "anyone", "anybody", "something", "anything", "who"].contains(&g.t.as_str()));
        // "a worker who ...": one of the people; "a tree that ...": already a kind
        for g in gs.iter_mut().filter(|g| g.genus && g.kinds.is_empty()) {
            let doms: Vec<NodeId> = g.own.iter().filter_map(|&n| self.look(&self.node(n).dom)).collect();
            g.sex = g.own.iter().find_map(|&n| SEX.iter().filter_map(|k| self.feat(k)).find(|&f| wv(&self.node(n).eff, f) >= 60));
            g.kinds.extend(doms);
            g.kinds.sort_unstable();
            g.kinds.dedup();
        }
        (gs, unk)
    }

    fn group(&self, t: &str, cue: Option<&Vec<String>>) -> Group {
        let (s, root) = (stem(t), self.lex.root(t));
        let mut g = Group { t: t.to_string(), ..Group::default() };
        let mut anti = vec![];
        let mut key = |f: FeatId, w: u8| {
            let dim = &self.feats[f as usize].dim;
            if dim == "opposite" { return; }
            // a feature only a single thing may have leads to no kind
            if SILENT.contains(&dim.as_str()) || self.fidx[f as usize].is_empty() { return; }
            // a cue narrows what the word is about; what it does not name still counts for something
            let w = match cue { Some(c) if !c.contains(dim) => w / 2, _ => w };
            match g.keys.iter_mut().find(|k| k.0 == f) { Some(k) => k.1 = k.1.max(w), None => g.keys.push((f, w)) }
        };
        for k in [self.lex.syn.get(t), self.lex.syn.get(&s)].into_iter().flatten().flatten() {
            if let Some(kind) = k.strip_prefix("is:") {
                if let Some(n) = self.look(kind) { g.kinds.push(n); }
            } else if let Some(f) = self.feat(k) { key(f, 100); }
        }
        for &f in self.vidx.get(&root).into_iter().flatten() { key(f, 90); }
        let mut hits = self.words.find(t).to_vec();
        if hits.is_empty() { hits = self.words.find(&s).to_vec(); }
        for h in hits {
            let c = self.words.lexeme(h.lexeme).concept;
            if h.whole {
                if self.is_leaf(c) { g.own.push(c); } else { g.kinds.push(c); }
            }
            for &f in &self.names[c as usize] {
                key(f, if h.whole { 100 } else { 80 });
                if h.whole && self.feats[f as usize].dim == "opposite" { anti.push(f); }
            }
            // "weapon" says something of one who works with a spear
            for &k in &self.node(c).children { for &f in &self.names[k as usize] { key(f, 50); } }
        }
        g.anti = anti;
        g.sex = g.keys.iter().map(|k| k.0).find(|&f| SEX.contains(&self.key(f)));
        g.denied = self.denied.get(&root).cloned().unwrap_or_default();
        g.meant = self.meant.get(&root).cloned().unwrap_or_default();
        g.hinted = self.hinted.get(&root).cloned().unwrap_or_default();
        // "the day after monday" speaks of Tuesday, whatever else Monday has to do with
        let order = |f: &(FeatId, u8)| { let d = self.feats[f.0 as usize].dim.as_str(); (d == "after" || d == "before") && cue.is_some_and(|c| c.iter().any(|x| x == d)) };
        if g.keys.iter().any(order) {
            g.keys.retain(order);
            g.meant.clear();
            g.hinted.clear();
        }
        g.kinds.sort_unstable();
        g.kinds.dedup();
        g
    }

    /// How well one word fits a concept, 0 to 100.
    fn fits(&self, n: NodeId, g: &Group) -> u32 {
        let own = match (g.own.contains(&n), g.not) {
            (true, true) => return 0,
            (true, false) if g.genus => NAMED.1,
            (true, false) if g.head => return NAMED.0,
            (true, false) => NAMED.2,
            _ => 0,
        };
        if g.not {
            return if g.anti.iter().any(|&f| wv(&self.node(n).eff, f) > 0) { 100 } else if g.denied.contains(&n) { 95 } else if g.hinted.contains(&n) { 60 } else { 0 };
        }
        // "a woman who ..." is no king
        let sex = match g.sex {
            Some(f) if wv(&self.node(n).eff, f) >= 60 => 95,
            Some(_) if SEX.iter().filter_map(|k| self.feat(k)).any(|f| wv(&self.node(n).eff, f) >= 60) => return 0,
            Some(_) => 60,
            None => 90,
        };
        if own == 0 && g.meant.contains(&n) { return 95; }
        let own = if g.hinted.contains(&n) { own.max(HINTED) } else { own };
        let kind = if g.kinds.iter().any(|&k| self.is_under(n, k)) { sex } else if g.denied.contains(&n) { 25 } else { 0 };
        let eff = &self.node(n).eff;
        g.keys.iter().map(|&(f, w)| wv(eff, f) as u32 * w as u32 / 100).max().unwrap_or(0).max(kind).max(own)
    }

    pub fn is_under(&self, n: NodeId, kind: NodeId) -> bool {
        let mut x = Some(n);
        while let Some(i) = x { if i == kind { return true; } x = self.node(i).parent; }
        false
    }

    /// How much of a concept the description tells, 0 to 1000.
    fn told(&self, n: NodeId, gs: &[Group]) -> u32 {
        let mean = &self.meaning_stems[n as usize];
        let meant = mean.iter().filter(|m| gs.iter().any(|g| g.meant.contains(&n) && self.lex.root(&g.t) == **m)).count() * 1000 / mean.len().max(1);
        let (mut all, mut hit) = (0i64, 0i64);
        for &(f, w) in &self.node(n).eff {
            if SILENT.contains(&self.feats[f as usize].dim.as_str()) || ["opposite", "after", "before"].contains(&self.feats[f as usize].dim.as_str()) { continue; }
            let v = w as i64 * self.idf_q16[f as usize];
            all += v;
            if gs.iter().any(|g| g.keys.iter().any(|k| k.0 == f && k.1 >= 50)) { hit += v; }
        }
        (if all == 0 { 0 } else { (hit * 1000 / all) as u32 }).max(meant as u32)
    }

    pub fn understand(&self, text: &str) -> Understood {
        let (groups, unknown) = self.groups(text);
        let first = tokens(text).into_iter().next().unwrap_or_default();
        // "to ..." tells an activity; "when ..." an event or a time
        let lead: &[&str] = match first.as_str() {
            "to" => &["activity"],
            "when" => &["event", "time", "state"],
            "where" => &["place"],
            "someone" | "somebody" | "who" => &["person"],
            "feeling" | "having" | "being" | "not" | "how" => &["state", "idea"],
            _ => &[],
        };
        // a person is told by a word for people: "a roofer who ...", "someone ..."
        let person = |&n: &NodeId| self.node(n).dom == "person" || self.node(n).name == "person";
        let people = ["someone", "somebody", "one", "who"].contains(&first.as_str()) || groups.iter().any(|g| g.front && g.kinds.iter().chain(&g.own).any(person));
        // what is done is told by "to ..." or "shaping ..."
        let deed = first == "to" || first.ends_with("ing");
        let head = groups.iter().find(|g| g.head && !g.kinds.is_empty());
        let mut fit: Vec<Vec<u32>> = vec![];
        let mut weight: Vec<i64> = vec![];
        let of = crate::data::ln_q16(self.leaves.len() as i64 + 1);
        for g in &groups {
            let row: Vec<u32> = self.leaves.iter().map(|&n| self.fits(n, g)).collect();
            let df = row.iter().filter(|&&x| x >= 30).count() as i64;
            weight.push((of - crate::data::ln_q16(df + 1)).max(1 << 15));
            fit.push(row);
        }
        // a word the graph does not know may have told something else
        let total: i64 = weight.iter().sum::<i64>() + unknown.len() as i64 * (1 << 16);
        let mut res: Vec<Hit> = vec![];
        if !groups.is_empty() {
            for (i, &n) in self.leaves.iter().enumerate() {
                let sum: i64 = fit.iter().zip(&weight).map(|(r, w)| r[i] as i64 * w).sum();
                if sum == 0 { continue; }
                // "the moment a baby comes": a time may tell an event or a state
                let when = matches!(self.node(n).dom.as_str(), "event" | "state");
                let mut score = (sum * 10 / total) as u32 * (100 - TOLD) / 100 + self.told(n, &groups) * TOLD / 100;
                if head.is_some_and(|h| !h.own.contains(&n) && !h.kinds.iter().any(|&k| self.is_under(n, k) || (when && self.node(k).dom == "time"))) { score = score * OTHER.0 / 100; }
                if !lead.is_empty() && !lead.contains(&self.node(n).dom.as_str()) { score = score * if first == "to" { 35 } else { OTHER.1 } / 100; }
                if !people && self.node(n).dom == "person" { score = score * OTHER.2 / 100; }
                if !deed && self.node(n).dom == "activity" { score = score * OTHER.3 / 100; }
                if score >= LEAST { res.push(Hit { id: n, score }); }
            }
        }
        res.sort_by(|a, b| b.score.cmp(&a.score).then(a.id.cmp(&b.id)));
        res.truncate(8);
        Understood { res, groups, unknown }
    }

    /// What to make of it in talk: a guess below [`SURE`] is asked back, two close ones are both named.
    pub fn verdict(&self, u: &Understood) -> Verdict {
        match (u.res.first(), u.res.get(1)) {
            (None, _) => Verdict::Unknown,
            (Some(a), _) if a.score < SURE => Verdict::Unsure(a.id),
            (Some(a), Some(b)) if a.score - b.score < CLOSE => Verdict::Ambiguous(a.id, b.id),
            (Some(a), _) => Verdict::Understood(a.id),
        }
    }

    /// Learning from a definition, "X is ..." (SPEC 6.4).
    pub fn learn(&self, word: &str, definition: &str) -> Learned {
        let w = word.to_lowercase();
        let known = self.words.find(&w).iter().filter(|h| h.whole).map(|h| self.words.lexeme(h.lexeme).concept).find(|&c| self.is_leaf(c));
        let u = self.understand(definition);
        if let Some(k) = known {
            let bad: Vec<String> = u.groups.iter().filter(|g| g.own.is_empty() && !(g.keys.is_empty() && g.kinds.is_empty()) && self.fits(k, g) < 30).map(|g| g.t.clone()).collect();
            return if bad.is_empty() { Learned::Confirms(k) } else { Learned::Contradicts(k, bad) };
        }
        if let Verdict::Understood(n) = self.verdict(&u) { if u.res[0].score >= 700 { return Learned::Synonym(w, n); } }
        let feats = u.groups.iter().filter_map(|g| g.keys.iter().max_by_key(|k| k.1).map(|k| k.0)).collect();
        Learned::Proto(w, feats)
    }
}
