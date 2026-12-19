//! The graph of concepts: built from the files, with inherited features and the indexes over them
//! (SPEC section 3). The files are read and checked by [`crate::source`]; see world/FORMAT.md.

use std::collections::BTreeMap;

use crate::game::Names;
use crate::lexicon::Lexicon;
use crate::source::{DimKind, Source};
use crate::Sources;

pub type NodeId = u16;
pub type FeatId = u16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reality { Sim, Canon, Belief, Story }

impl Reality {
    /// The word an entry uses: sim, canon, belief, story.
    pub fn word(s: &str) -> Option<Self> {
        Some(match s { "sim" => Self::Sim, "canon" => Self::Canon, "belief" => Self::Belief, "story" => Self::Story, _ => return None })
    }
    pub fn code(self) -> &'static str { match self { Self::Sim => "S", Self::Canon => "C", Self::Belief => "B", Self::Story => "F" } }
}

pub const DOMAINS: [&str; 12] = ["creature", "person", "place", "item", "material", "food", "plant", "activity", "event", "state", "idea", "time"];
#[derive(Clone, Debug)]
pub struct Feat { pub key: String, pub dim: String, pub val: String }

#[derive(Clone, Debug)]
pub struct Node {
    pub id: String,
    pub name: String,
    pub word: String,
    pub parent: Option<NodeId>,
    pub reality: Reality,
    pub depth: u8,
    pub dom: String,
    pub children: Vec<NodeId>,
    pub own: Vec<(FeatId, u8)>,
    pub eff: Vec<(FeatId, u8)>,
}

#[derive(Clone, Debug)]
pub struct Rel { pub a: NodeId, pub r: String, pub b: NodeId, pub w: u8 }

#[derive(Clone, Debug)]
pub struct Role { pub name: String, pub ty: Vec<String>, pub need: Vec<String> }

#[derive(Clone, Debug)]
pub struct Frame { pub name: String, pub verb: String, pub past: String, pub roles: Vec<Role>, pub contract: crate::source::Contract, pub pre: Vec<String>, pub eff: Vec<String> }

#[derive(Clone, Debug)]
pub struct Act { pub frame: String, pub fix: Vec<(String, NodeId)> }

/// How features are worded in English (world/lex/en). The grammar that does not depend on the
/// data is in describe.rs; the words for concepts are in [`Lexicon`].
#[derive(Default, Debug)]
pub struct Lex {
    pub adj: BTreeMap<String, String>,
    pub made: BTreeMap<String, String>,
    pub verb: BTreeMap<String, String>,
    pub lives: BTreeMap<String, String>,
    pub kin: BTreeMap<String, String>,
    pub bond: BTreeMap<String, String>,
    pub simile: BTreeMap<String, String>,
    pub comparative: BTreeMap<String, String>,
    pub heads: BTreeMap<String, String>,
    pub syn: BTreeMap<String, Vec<String>>,
    /// Words that tell what the next ones are about: "lives" -> lives, grows.
    pub cues: BTreeMap<String, Vec<String>>,
    pub stop: Vec<String>,
    /// stem -> the stem that stands for all that come to the same: "garment" -> "cloth"
    pub same: BTreeMap<String, String>,
    pub prep: BTreeMap<String, String>,
    pub redundant: Vec<(String, String)>,
    pub sing: Vec<String>,
}

impl Lex {
    pub fn is_stop(&self, w: &str) -> bool { self.stop.iter().any(|m| m == w) }
    /// What a word comes to: its stem, or the one its equals share.
    pub fn root(&self, w: &str) -> String {
        let s = crate::understand::stem(w);
        self.same.get(&s).cloned().unwrap_or(s)
    }
    pub fn is_sing(&self, w: &str) -> bool { self.sing.iter().any(|m| m == w) }
}

pub struct Graph {
    pub nodes: Vec<Node>,
    pub feats: Vec<Feat>,
    feat_idx: BTreeMap<String, FeatId>,
    by_id: BTreeMap<String, NodeId>,
    by_name: BTreeMap<String, NodeId>,
    pub leaves: Vec<NodeId>,
    /// feature -> leaves, in the order of the tree
    pub fidx: Vec<Vec<NodeId>>,
    /// stem of a word -> features, in the order they were first met
    pub vidx: BTreeMap<String, Vec<FeatId>>,
    /// IDF in Q16 (a fixed-point natural logarithm)
    pub idf_q16: Vec<i64>,
    pub rels: Vec<Rel>,
    pub frames: Vec<Frame>,
    pub frame_group: BTreeMap<String, String>,
    pub acts: BTreeMap<NodeId, Act>,
    pub lex: Lex,
    /// The ordered dimensions and their values, from the least to the most.
    pub scales: Vec<(String, Vec<String>)>,
    /// Every dimension that holds one value at a time: the scales and the choices.
    pub one_of: Vec<String>,
    /// The number of each name, present and past -> its node. See [`Graph::key_of`].
    pub keys: BTreeMap<u32, NodeId>,
    /// node -> the features whose value names it: the river -> lives:river, near:river
    pub names: Vec<Vec<FeatId>>,
    /// node -> what it means, where en/meanings.txt says
    pub meanings: Vec<Option<String>>,
    /// node -> the stems of the telling words of its meaning
    pub meaning_stems: Vec<Vec<String>>,
    /// stem -> the nodes whose meaning uses it
    pub meant: BTreeMap<String, Vec<NodeId>>,
    /// stem -> the nodes whose meaning denies it: "with no rain"
    pub denied: BTreeMap<String, Vec<NodeId>>,
    /// stem -> the nodes people tell with it, by en/hints.txt
    pub hinted: BTreeMap<String, Vec<NodeId>>,
    /// The roles that name the one who does an activity, in the order they are tried.
    pub doer: Vec<String>,
    /// The words for the concepts.
    pub words: Lexicon,
    /// The names of the numbers, and node -> its numbers, by their place in `counts`. See
    /// [`Graph::number`].
    pub counts: Vec<String>,
    pub numbers: Vec<Vec<(u8, u32)>>,
    /// What the game's code calls the concepts. See [`Graph::named`].
    pub game: Names,
}

/// The lines of a file without comments and blank lines.
pub fn lines(s: &str) -> impl Iterator<Item = &str> {
    s.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
}
/// The rows of a TSV file without comments and without its header.
pub fn rows(s: &str) -> impl Iterator<Item = Vec<&str>> {
    lines(s).skip(1).map(|l| l.split('\t').collect())
}

pub fn dim_of(key: &str) -> &str { key.split_once(':').map(|x| x.0).unwrap_or(key) }
pub fn val_of(key: &str) -> &str { key.split_once(':').map(|x| x.1).unwrap_or("") }

impl Graph {
    /// From the files, already read and checked. `tables` gives the wording of features
    /// (world/lex/en).
    pub fn from_source(src: &Source, tables: &Sources) -> Result<Graph, String> {
        let names = |k: DimKind| src.dims.iter().filter(move |d| d.kind == k);
        let mut g = Graph {
            nodes: vec![], feats: vec![], feat_idx: BTreeMap::new(), by_id: BTreeMap::new(), by_name: BTreeMap::new(),
            leaves: vec![], fidx: vec![], vidx: BTreeMap::new(), idf_q16: vec![], rels: vec![],
            frames: src.frames.iter().map(|f| Frame {
                name: f.name.clone(), verb: f.verb.clone(), past: f.past.clone(), contract: f.contract.clone(), pre: f.pre.clone(), eff: f.eff.clone(),
                roles: f.roles.iter().map(|r| Role { name: r.name.clone(), ty: r.ty.clone(), need: r.need.clone() }).collect(),
            }).collect(),
            frame_group: src.groups.iter().map(|g| (g.0.clone(), g.1.clone())).collect(),
            acts: BTreeMap::new(), keys: BTreeMap::new(), names: vec![], meanings: vec![], meaning_stems: vec![], meant: BTreeMap::new(), denied: BTreeMap::new(), hinted: BTreeMap::new(), lex: load_lex(tables)?, words: Lexicon::default(), doer: src.doer.clone(), counts: vec![], numbers: vec![], game: Names::default(),
            scales: names(DimKind::Scale).map(|d| (d.name.clone(), d.values.clone())).collect(),
            one_of: names(DimKind::Scale).chain(names(DimKind::Choice)).map(|d| d.name.clone()).collect(),
        };
        g.add_nodes(src)?;
        g.add_facts(src)?;
        g.add_numbers(src);
        g.inherit();
        g.add_names(src)?;
        g.index();
        g.index_meanings(src);
        Ok(g)
    }

    /// The nodes in the order written, which breaks ties everywhere below; their kinds and words.
    fn add_nodes(&mut self, src: &Source) -> Result<(), String> {
        if src.concepts.len() > NodeId::MAX as usize { return Err(format!("{} concepts are more than a node number holds", src.concepts.len())); }
        for (i, c) in src.concepts.iter().enumerate() {
            let name = c.id.rsplit('.').next().unwrap_or(&c.id).to_string();
            if self.by_id.insert(c.id.clone(), i as NodeId).is_some() { return Err(format!("{} is written twice", c.id)); }
            self.by_name.entry(name.clone()).or_insert(i as NodeId);
            let word = name.replace('_', " ");
            self.nodes.push(Node { id: c.id.clone(), name, word, parent: None, reality: Reality::Sim, depth: 0, dom: String::new(), children: vec![], own: vec![], eff: vec![] });
        }
        for (i, c) in src.concepts.iter().enumerate() {
            for name in std::iter::once(&c.id).chain(c.was.iter().map(|w| &w.0)) { self.keys.insert(crate::source::key(name), i as NodeId); }
        }
        for (i, c) in src.concepts.iter().enumerate() {
            let Some((p, _)) = &c.parent else { continue };
            let pi = self.id(p)?;
            self.nodes[i].parent = Some(pi);
            self.nodes[pi as usize].children.push(i as NodeId);
        }
        for i in 0..self.nodes.len() {
            let (mut d, mut x) = (0usize, self.nodes[i].parent);
            while let Some(p) = x {
                d += 1;
                if d > self.nodes.len() { return Err(format!("{} is a kind of itself", self.nodes[i].id)); }
                x = self.nodes[p as usize].parent;
            }
            self.nodes[i].depth = d.min(u8::MAX as usize) as u8;
        }
        for i in self.by_depth() {
            let said = src.concepts[i].reality.as_ref().and_then(|r| Reality::word(&r.0));
            self.nodes[i].reality = said.or(self.nodes[i].parent.map(|p| self.nodes[p as usize].reality)).unwrap_or(Reality::Sim);
        }
        // the domain: the nearest kind that is one of the twelve
        for i in 0..self.nodes.len() {
            let mut x = Some(i as NodeId);
            while let Some(n) = x { if DOMAINS.contains(&self.nodes[n as usize].name.as_str()) { break; } x = self.nodes[n as usize].parent; }
            self.nodes[i].dom = x.map(|n| self.nodes[n as usize].name.clone()).unwrap_or_else(|| "thing".into());
        }
        let words = Lexicon::build(&src.words, "en", |k| self.by_id.get(k).copied());
        for i in 0..self.nodes.len() {
            if let Some(l) = words.first(i as NodeId) { self.nodes[i].word = l.lemma.clone(); }
        }
        self.words = words;
        Ok(())
    }

    /// A parent may be written after its child, so what is inherited goes by depth.
    pub(crate) fn by_depth(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.nodes.len()).collect();
        order.sort_by_key(|&i| self.nodes[i].depth);
        order
    }

    /// The number to save a concept under. A [`NodeId`] is only its place in the files of this
    /// build; this one is made from the name and never moves.
    pub fn key_of(&self, n: NodeId) -> u32 { crate::source::key(&self.nodes[n as usize].id) }

    /// The concept saved under a number, also when it has been renamed since (`was:`).
    pub fn by_key(&self, key: u32) -> Option<NodeId> { self.keys.get(&key).copied() }

    pub(crate) fn id(&self, k: &str) -> Result<NodeId, String> { self.by_id.get(k).copied().ok_or_else(|| format!("there is no concept {k}")) }

    /// How a feature names a concept: by its short name, or in full when another has that name.
    fn short(&self, n: NodeId) -> String {
        let nd = &self.nodes[n as usize];
        if self.by_name.get(&nd.name) == Some(&n) { nd.name.clone() } else { nd.id.clone() }
    }

    /// What each entry says of its own concept: its features, its links and the features they give,
    /// and what the activities say of those who do them.
    fn add_facts(&mut self, src: &Source) -> Result<(), String> {
        for (i, c) in src.concepts.iter().enumerate() {
            for (k, w, _) in &c.has { self.own(i as NodeId, k, *w); }
            for l in &c.links {
                self.link(src, i as NodeId, &l.rel, &l.to, l.weight)?;
                if src.relation(&l.rel).is_some_and(|r| r.mutual) { let to = self.id(&l.to)?; self.link(src, to, &l.rel, &c.id, l.weight)?; }
            }
        }
        for g in src.given() {
            let who = self.id(g.who)?;
            self.link(src, who, g.rel, g.to, g.weight)?;
        }
        // the roles an activity's entry fills, and the features they give it (SPEC 2.4)
        for (i, c) in src.concepts.iter().enumerate() {
            let Some((frame, _)) = &c.frame else { continue };
            let mut fix = vec![];
            for (role, v, _) in &c.roles { fix.push((role.clone(), self.id(v)?)); }
            let get = |names: &[&str]| names.iter().find_map(|nm| fix.iter().find(|(r, _)| r == nm).map(|x| x.1));
            let doer = src.doer_of(c).and_then(|d| self.by_id.get(d).copied());
            let says = [(doer, "agent", 70), (get(&["instrument", "by"]), "uses", 80), (get(&["place", "to"]), "at", 70), (get(&["result"]), "makes", 80),
                (get(&["material"]), "needs", 60), (get(&["target"]), "target", 70), (get(&["theme"]), "theme", 60)];
            self.own(i as NodeId, &format!("frame:{frame}"), 60);
            for (x, dim, w) in says {
                if let Some(x) = x { let k = format!("{dim}:{}", self.short(x)); self.own(i as NodeId, &k, w); }
            }
            self.acts.insert(i as NodeId, Act { frame: frame.clone(), fix });
        }
        Ok(())
    }

    pub(crate) fn own(&mut self, n: NodeId, key: &str, w: u8) {
        let f = self.intern(key);
        set(&mut self.nodes[n as usize].own, f, w);
    }

    fn link(&mut self, src: &Source, a: NodeId, rel: &str, to: &str, w: u8) -> Result<(), String> {
        let b = self.id(to)?;
        self.rels.push(Rel { a, r: rel.to_string(), b, w });
        let dim = src.relation(rel).map(|r| r.dim.as_str()).unwrap_or(rel);
        let key = format!("{dim}:{}", self.short(b));
        self.own(a, &key, w);
        Ok(())
    }

    /// A kind's features, then the node's own over them (SPEC 3 step 4).
    fn inherit(&mut self) {
        for i in self.by_depth() {
            let mut e = match self.nodes[i].parent { Some(p) => self.nodes[p as usize].eff.clone(), None => vec![] };
            for &(f, w) in &self.nodes[i].own.clone() { self.lay(&mut e, f, w); }
            self.nodes[i].eff = e;
        }
        self.leaves = (0..self.nodes.len() as NodeId).filter(|&i| self.nodes[i as usize].children.is_empty()).collect();
    }

    /// Lays one feature over others: a scale or a choice keeps one value, a weight of 0 takes away.
    pub fn lay(&self, e: &mut Vec<(FeatId, u8)>, f: FeatId, w: u8) {
        let d = &self.feats[f as usize].dim;
        if self.is_one_of(d) && w > 0 { e.retain(|(x, _)| &self.feats[*x as usize].dim != d); }
        if w == 0 { e.retain(|(x, _)| *x != f); } else { set(e, f, w); }
    }

    fn index(&mut self) {
        self.fidx = vec![vec![]; self.feats.len()];
        for &l in &self.leaves { for &(f, _) in &self.nodes[l as usize].eff { self.fidx[f as usize].push(l); } }
        for i in 0..self.nodes.len() {
            for &(f, _) in &self.nodes[i].eff {
                let ft = &self.feats[f as usize];
                let v = if ft.val.is_empty() { &ft.key } else { &ft.val };
                for part in v.split(['_', '.']) {
                    if part.chars().count() < 3 { continue; }
                    let e = self.vidx.entry(self.lex.root(part)).or_default();
                    if !e.contains(&f) { e.push(f); }
                }
            }
        }
        let ln_l = ln_q16(self.leaves.len() as i64 + 1);
        self.idf_q16 = (0..self.feats.len()).map(|f| ln_l - ln_q16(self.fidx[f].len() as i64 + 1)).collect();
    }

    /// The words of a text that say something, each as its root, and whether it is denied.
    fn telling(&self, text: &str) -> Vec<(String, bool)> {
        let mut not = false;
        let mut out = vec![];
        for t in crate::understand::tokens(text).iter().flat_map(|t| t.split('-')) {
            if crate::understand::NOT.contains(&t) { not = true; continue; }
            if t.is_empty() || self.lex.is_stop(t) { continue; }
            out.push((self.lex.root(t), std::mem::take(&mut not)));
        }
        out
    }

    fn index_meanings(&mut self, src: &Source) {
        self.meanings = vec![None; self.nodes.len()];
        self.meaning_stems = vec![vec![]; self.nodes.len()];
        for m in src.meanings.iter().filter(|m| m.lang == "en") {
            let Some(&n) = self.by_id.get(&m.concept) else { continue };
            for (s, not) in self.telling(&m.text) {
                let e = if not { &mut self.denied } else { &mut self.meant }.entry(s.clone()).or_default();
                if !e.contains(&n) { e.push(n); }
                if !not && !self.meaning_stems[n as usize].contains(&s) { self.meaning_stems[n as usize].push(s); }
            }
            self.meanings[n as usize] = Some(m.text.clone());
        }
        for m in src.hints.iter().filter(|m| m.lang == "en") {
            let Some(&n) = self.by_id.get(&m.concept) else { continue };
            // people tell the well by the sick, but "sick" does not mean the well
            let other: Vec<String> = self.rels.iter().filter(|r| r.a == n && r.r == "opposite").flat_map(|r| self.words.of(r.b)).map(|l| self.lex.root(&l.lemma)).collect();
            for (s, _) in self.telling(&m.text).into_iter().filter(|x| !other.contains(&x.0)) {
                let e = self.hinted.entry(s).or_default();
                if !e.contains(&n) { e.push(n); }
            }
        }
        // an equal of its own word tells a concept as well as its meaning does: "unwell" is sick
        for &n in &self.leaves {
            for word in self.words.of(n).filter(|l| !l.lemma.contains([' ', '-'])) {
                let e = self.meant.entry(self.lex.root(&word.lemma)).or_default();
                if !e.contains(&n) { e.push(n); }
            }
        }
        self.names = vec![vec![]; self.nodes.len()];
        for f in 0..self.feats.len() {
            let v = self.feats[f].val.clone();
            if let Some(n) = self.look(&v) { self.names[n as usize].push(f as FeatId); }
        }
    }

    pub(crate) fn intern(&mut self, key: &str) -> FeatId {
        if let Some(&f) = self.feat_idx.get(key) { return f; }
        let f = self.feats.len() as FeatId;
        self.feats.push(Feat { key: key.into(), dim: dim_of(key).into(), val: val_of(key).into() });
        self.feat_idx.insert(key.into(), f);
        f
    }
    pub fn feat(&self, key: &str) -> Option<FeatId> { self.feat_idx.get(key).copied() }
    /// By its full name or, failing that, the first node with that short name.
    pub fn look(&self, k: &str) -> Option<NodeId> { self.by_id.get(k).or_else(|| self.by_name.get(k)).copied() }
    pub fn by_name(&self, k: &str) -> Option<NodeId> { self.by_name.get(k).copied() }
    pub fn node(&self, n: NodeId) -> &Node { &self.nodes[n as usize] }
    pub fn key(&self, f: FeatId) -> &str { &self.feats[f as usize].key }
    /// The weight of a feature among those the node has or inherits; 0 when it has none.
    pub fn w(&self, n: NodeId, key: &str) -> u8 {
        match self.feat(key) { Some(f) => wv(&self.nodes[n as usize].eff, f), None => 0 }
    }
    pub fn is_leaf(&self, n: NodeId) -> bool { self.nodes[n as usize].children.is_empty() }
    pub fn under(&self, n: NodeId, anc: &str) -> bool {
        let mut x = Some(n);
        while let Some(i) = x { let nd = &self.nodes[i as usize]; if nd.name == anc || nd.id == anc { return true; } x = nd.parent; }
        false
    }
    /// The first value of a dimension among the given features.
    pub fn dim_val<'a>(&'a self, eff: &[(FeatId, u8)], d: &str) -> Option<&'a str> {
        eff.iter().find(|(f, _)| self.feats[*f as usize].dim == d).map(|(f, _)| self.feats[*f as usize].val.as_str())
    }
    pub fn frame(&self, name: &str) -> Option<&Frame> { self.frames.iter().find(|f| f.name == name) }
    /// The values of an ordered dimension, from the least to the most.
    pub fn scale(&self, d: &str) -> Option<&[String]> { self.scales.iter().find(|s| s.0 == d).map(|s| s.1.as_slice()) }
    /// Whether a dimension holds one value at a time.
    pub fn is_one_of(&self, d: &str) -> bool { self.one_of.iter().any(|x| x == d) }
    /// A hash of the graph's content, for the header of a saved game.
    pub fn digest(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        let mut add = |b: u8| { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); };
        for (n, numbers) in self.nodes.iter().zip(&self.numbers) {
            n.id.bytes().for_each(&mut add);
            for &(f, w) in &n.eff { self.key(f).bytes().chain([w]).for_each(&mut add); }
            for &(k, x) in numbers { [k].into_iter().chain(x.to_le_bytes()).for_each(&mut add); }
        }
        h
    }

}

/// Sets a weight and keeps the place of a key already there.
pub fn set(v: &mut Vec<(FeatId, u8)>, f: FeatId, w: u8) {
    if let Some(x) = v.iter_mut().find(|x| x.0 == f) { x.1 = w; } else { v.push((f, w)); }
}
pub fn wv(v: &[(FeatId, u8)], f: FeatId) -> u8 { v.iter().find(|x| x.0 == f).map(|x| x.1).unwrap_or(0) }

/// ln(x) in Q16, in whole numbers only (log2 by squaring, then times ln 2).
pub fn ln_q16(x: i64) -> i64 {
    assert!(x > 0);
    let x = x as u64;
    let ip = 63 - x.leading_zeros() as i64; // floor(log2 x)
    let mut y: u128 = ((x as u128) << 32) >> ip; // x / 2^ip in Q32, within [1,2)
    let mut frac: i64 = 0;
    for i in 1..=16 {
        y = (y * y) >> 32;
        if y >= (2u128 << 32) { y >>= 1; frac |= 1 << (16 - i); }
    }
    let log2_q16 = (ip << 16) | frac;
    ((log2_q16 as i128 * 2_977_044_472i128) >> 32) as i64 // times ln 2 (Q32)
}

fn load_lex(src: &Sources) -> Result<Lex, String> {
    let mut l = Lex::default();
    for r in rows(src.lex_feats) {
        let (k, role, t) = (r[0], r[1], r[2].to_string());
        match role {
            "adj" => { if let Some(m) = k.strip_prefix("made:") { l.made.insert(m.into(), t); } else { l.adj.insert(k.into(), t); } }
            "clause" => {
                if let Some(v) = k.strip_prefix("does:") { l.verb.insert(v.into(), t); }
                else if let Some(v) = k.strip_prefix("lives:") { l.lives.insert(v.into(), t); }
                else if let Some(v) = k.strip_prefix("kin:") { l.kin.insert(v.into(), t); }
                else if let Some(v) = k.strip_prefix("bond:") { l.bond.insert(v.into(), t); }
            }
            "simile_adj" => { l.simile.insert(k.into(), t); }
            "comparative" => { l.comparative.insert(k.into(), t); }
            _ => {}
        }
    }
    for r in rows(src.lex_heads) { l.heads.insert(r[0].into(), r[1].into()); }
    for r in rows(src.lex_syn) { l.syn.insert(r[0].into(), r[1].split(',').map(String::from).collect()); }
    l.stop = lines(src.lex_stop).map(|s| s.trim().to_string()).collect();
    for group in lines(src.lex_same) {
        let mut stems = group.split_whitespace().map(crate::understand::stem);
        let Some(first) = stems.next() else { continue };
        for s in stems { l.same.entry(s).or_insert_with(|| first.clone()); }
    }
    l.sing = lines(src.lex_sing).map(|s| s.trim().to_string()).collect();
    for r in rows(src.lex_cues) { l.cues.insert(r[0].into(), r[1].split(',').map(String::from).collect()); }
    for r in rows(src.lex_prep) { l.prep.insert(r[0].into(), r[1].into()); }
    for r in rows(src.lex_redundant) { l.redundant.push((r[0].into(), r[1].into())); }
    Ok(l)
}
