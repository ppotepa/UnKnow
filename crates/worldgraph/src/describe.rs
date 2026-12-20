//! A concept described from its features (SPEC sections 4 and 5). The grammar that does not depend on
//! the data is here; the wording of features is in world/lex/en, the words for concepts in the packs.

use crate::data::{dim_of, val_of, FeatId, Graph, NodeId};

pub const ADJ_ORDER: [&str; 18] = ["value", "wealth", "size", "age", "strength", "speed", "danger", "mood", "temp", "weight", "light", "sound", "texture", "taste", "smell", "colour", "made", "magic"];
/// The dimensions a description says in a clause, after "that" or "who".
const CLAUSE_D: [&str; 46] = ["agent", "kin", "bond", "wants", "needs", "target", "theme", "does", "moves", "lives", "grows", "haunts", "eats", "hunts", "guards", "steals", "robs", "gathers",
    "makes", "keeps", "sells", "uses", "used", "works_at", "rules", "serves", "from", "made", "made_by", "belongs", "time", "season", "at", "near", "wear", "holds", "owns", "under", "ruled_by",
    "causes", "omen_of", "about", "part", "omen", "edible", "alive"];
/// The domains whose concepts are described from their features; the others by their meaning.
pub const THINGS: [&str; 7] = ["creature", "person", "place", "item", "material", "food", "plant"];
/// Two values of one of these are said together: "makes bread and cakes".
const MERGE: [&str; 11] = ["used", "makes", "eats", "sells", "keeps", "hunts", "guards", "gathers", "uses", "holds", "causes"];
const PRE: [(&str, &str); 3] = [("wings", "winged"), ("stripes", "striped"), ("spines", "spiny")];
const HEAD_STOP: [&str; 15] = ["tool", "weapon", "armour", "tree", "crop", "herb", "metal", "stone", "wood", "grain", "meat", "drink", "spice", "dish", "fuel"];
const HEAD_THING: [&str; 27] = ["other", "social", "daily", "body", "mind", "thing", "world", "life", "calendar", "nature", "quest", "myth", "realm", "craft", "land", "wild", "ground", "trade", "care", "order", "faith", "word", "learn", "travel", "conflict", "relative", "part_of"];

pub fn art(s: &str) -> String {
    match s.chars().next().map(|c| c.to_ascii_lowercase()) { Some('a' | 'e' | 'i' | 'o' | 'u') => format!("an {s}"), _ => format!("a {s}") }
}
pub fn sp(s: &str) -> String { s.replace('_', " ") }
pub fn cap(s: &str) -> String { let mut c = s.chars(); match c.next() { Some(f) => f.to_uppercase().collect::<String>() + c.as_str(), None => String::new() } }

impl Graph {
    pub fn head_of(&self, n: NodeId) -> String {
        let nd = self.node(n);
        let (mut best, mut bw): (Option<&str>, u8) = (None, 0);
        for &(f, w) in &nd.eff {
            let ft = &self.feats[f as usize];
            if ft.dim == "like" && (w > bw || (w == bw && best == Some("person"))) { bw = w; best = Some(&ft.val); }
        }
        if best == Some("person") { return "someone".into(); }
        if let Some(b) = best { return sp(b); }
        let mut p = nd.parent;
        while let Some(pi) = p {
            let pn = self.node(pi);
            if self.lex.heads.contains_key(&pn.name) || pn.parent.is_none() || HEAD_STOP.contains(&pn.name.as_str()) { break; }
            p = pn.parent;
        }
        let Some(pi) = p else { return "thing".into() };
        let pn = self.node(pi);
        if let Some(h) = self.lex.heads.get(&pn.name) { return h.clone(); }
        let mut nm = pn.name.clone();
        for suf in ["_role", "_act", "_stuff", "_item", "_event", "_state", "_place", "_plant"] { if let Some(x) = nm.strip_suffix(suf) { nm = x.to_string(); break; } }
        if HEAD_THING.contains(&nm.as_str()) { nm = "thing".into(); }
        sp(&nm)
    }

    /// What a feature's value names in general ("sheep", "mushrooms"), one of it ("a crown"), or the
    /// one there is ("the river"). A value that names no concept is said as it is written.
    fn val(&self, v: &str, how: How) -> String {
        match (self.look(v), how) {
            (Some(n), How::General) => self.general(n),
            (Some(n), How::One) => self.one(n),
            (Some(n), How::The) => match self.words.noun(n) { Some(l) if l.mass => l.lemma.clone(), _ => format!("the {}", self.node(n).word) },
            (None, How::The) => format!("the {}", sp(v)),
            (None, _) => sp(v),
        }
    }

    /// The verb of a clause and what follows it: ("makes", "bread").
    fn clause_parts(&self, key: &str, n: NodeId) -> Option<(String, String)> {
        let (d, v) = (dim_of(key), val_of(key));
        let lx = &self.lex;
        let whole = |s: &str| Some((s.to_string(), String::new()));
        let with = |verb: &str, how: How| Some((verb.to_string(), self.val(v, how)));
        if let Some(said) = match d { "does" => lx.verb.get(v), "lives" => lx.lives.get(v), "kin" => lx.kin.get(v), "bond" => lx.bond.get(v), _ => None } { return whole(said); }
        if self.node(n).dom == "activity" {
            match d {
                "uses" => return with("is done with", How::One),
                "at" => return with("is done at", How::The),
                "needs" => return with("needs", How::One),
                "target" => return with("goes after", How::General),
                "theme" => return with("has to do with", How::One),
                "agent" => return with("is done by", How::The),
                "makes" => return with("makes", How::One),
                _ => {}
            }
        }
        match d {
            "does" => match self.look(v).and_then(|a| self.does(a)) { Some(s) => whole(&s), None => whole(&sp(v)) },
            "moves" => whole(v),
            "lives" => with("lives in", How::The),
            "grows" => with("grows in", How::The),
            "part" if self.look(v).is_none() && lx.is_sing(v) => Some(("has".into(), art(&sp(v)))),
            "part" => with("has", How::One),
            "made" => with("is made of", How::General),
            "made_by" => with("is made by", How::The),
            "eats" | "hunts" | "guards" | "steals" | "robs" | "gathers" | "makes" | "keeps" | "sells" | "holds" | "haunts" => with(d, How::General),
            "uses" => with("works with", How::One),
            "owns" => with("owns", How::One),
            "rules" | "serves" => with(d, How::The),
            "wants" => with("makes you want", How::General),
            "used" => with("is used for", How::General),
            "works_at" => with("works at", How::The),
            "from" => match v { "far" => whole("comes from far away"), "sky" => whole("fell from the sky"), _ => with("comes from", How::The) },
            "belongs" => with("belongs to", How::The),
            "time" => if v == "night" { whole("comes out at night") } else { with("comes at", How::General) },
            "season" => with("comes in", How::General),
            "at" => match v { "far" => whole("lies far away"), "outside" => whole("lies outside the town"), "unknown" => whole("is nobody knows where"), _ => with("is found at", How::The) },
            "near" => with("lies near", How::The),
            "wear" => with("is worn on", How::The),
            "under" => with("lies under", How::The),
            "ruled_by" => with("is ruled by", How::The),
            "causes" => with("brings", How::General),
            "omen_of" => with("is a sign of", How::One),
            "about" => with("is about", How::One),
            "omen" => whole("is a bad omen"),
            "edible" => whole("can be eaten"),
            _ => None,
        }
    }

    pub(crate) fn clause(&self, key: &str, n: NodeId) -> Option<String> {
        self.clause_parts(key, n).map(|(v, o)| if o.is_empty() { v } else { format!("{v} {o}") })
    }

    pub fn adj_of(&self, key: &str, n: NodeId) -> Option<String> {
        let (d, v) = (dim_of(key), val_of(key));
        if let Some(a) = self.lex.adj.get(key) { return Some(a.clone()); }
        // nobody says of a thing that it is neither big nor small
        if key == "size:medium" { return None; }
        let dom = self.node(n).dom.as_str();
        if dom == "person" && !["wealth", "age", "strength", "mood", "size", "magic"].contains(&d) { return None; }
        if d == "made" { if dom == "creature" || dom == "person" { return None; } return self.lex.made.get(v).cloned(); }
        if ["taste", "texture", "smell", "colour", "mood"].contains(&d) { return Some(sp(v)); }
        if self.is_one_of(d) && d != "rarity" { return Some(sp(v)); }
        if d == "rarity" { return if v == "rare" { Some("rare".into()) } else { None }; }
        None
    }

    /// The features that set a concept apart, the most telling first (SPEC 4). How far a weight is
    /// above the mean of its kin, w - S/cnt, is kept whole as w*cnt - S.
    pub fn distinct(&self, n: NodeId) -> Vec<Distinct> {
        let nd = self.node(n);
        let sibs: Vec<NodeId> = match nd.parent { Some(p) => self.node(p).children.iter().copied().filter(|&x| x != n).collect(), None => vec![] };
        let mut out: Vec<Distinct> = nd.eff.iter().map(|&(f, w)| {
            let (s, cnt) = if !sibs.is_empty() {
                (sibs.iter().map(|&x| crate::data::wv(&self.node(x).eff, f) as i64).sum::<i64>(), sibs.len() as i64)
            } else {
                (nd.parent.map(|p| crate::data::wv(&self.node(p).eff, f) as i64).unwrap_or(0), 1)
            };
            Distinct { f, w, d_num: w as i64 * cnt - s, cnt }
        }).collect();
        // the score (w + d)/2 is compared as 2*w*cnt - S: all features of a node share the divisor
        out.sort_by(|a, b| (b.w as i64 * b.cnt + b.d_num).cmp(&(a.w as i64 * a.cnt + a.d_num)).then(b.w.cmp(&a.w)));
        out
    }

    /// What a concept is, in words: a thing from its features; an activity, an event, a state, an
    /// idea or a time from its meaning.
    /// `level` 2 says all it can, 1 less, 0 only the kind of thing; `excl` leaves out dimensions.
    pub fn describe(&self, n: NodeId, level: u8, excl: &[&str]) -> String {
        if level > 0 && !THINGS.contains(&self.node(n).dom.as_str()) {
            if let Some(Some(m)) = self.meanings.get(n as usize) { return m.clone(); }
        }
        let head = self.head_of(n);
        let ds: Vec<Distinct> = self.distinct(n).into_iter()
            .filter(|x| x.w >= 40 && x.d_num >= 15 * x.cnt && !excl.contains(&dim_of(self.key(x.f)))).collect();
        let cand: Vec<&str> = ds.iter().map(|x| self.key(x.f)).collect();
        let mut dropped: Vec<&str> = vec![];
        for (a, b) in &self.lex.redundant {
            if cand.contains(&a.as_str()) && cand.contains(&b.as_str()) { dropped.push(if dim_of(a) == "part" { b } else { a }); }
        }
        // "bakes bread" says that bread is made
        for k in cand.iter().filter(|k| dim_of(k) == "does") {
            let Some(made) = self.look(val_of(k)).and_then(|a| self.fixed(a, "result")) else { continue };
            dropped.extend(cand.iter().filter(|m| dim_of(m) == "makes" && self.look(val_of(m)) == Some(made)));
        }
        let (na, nc) = if level == 2 { (2, 2) } else { (1, 1) };
        let mut adjs: Vec<(String, &str)> = vec![];
        let mut cls: Vec<(String, String, u8)> = vec![];
        let mut named: Vec<NodeId> = vec![];
        let (mut part, mut pre0): (Option<&str>, Option<&str>) = (None, None);
        for x in &ds {
            let k = self.key(x.f);
            if dropped.contains(&k) { continue; }
            let d = dim_of(k);
            if d == "like" { continue; }
            let pv = PRE.iter().find(|p| p.0 == val_of(k)).map(|p| p.1);
            if d == "part" && level == 2 && pv.is_some() && pre0.is_none() { pre0 = pv; continue; }
            if d == "part" && part.is_none() && level == 2 && pv.is_none() { part = Some(val_of(k)); continue; }
            if ADJ_ORDER.contains(&d) && adjs.len() < na {
                if let Some(a) = self.adj_of(k, n) { if !adjs.iter().any(|z| z.0 == a) { adjs.push((a, d)); } continue; }
                // what has no adjective may still have a clause: "is made of apples"
            }
            if !CLAUSE_D.contains(&d) { continue; }
            // what one clause names, no other names again: "bakes bread", then not "makes bread"
            let about = self.look(val_of(k));
            if about.is_some_and(|a| named.contains(&a)) { continue; }
            let Some((verb, what)) = self.clause_parts(k, n) else { continue };
            if MERGE.contains(&d) && !what.is_empty() {
                if let Some(i) = cls.iter().position(|c| c.0 == verb) {
                    // "for digging" says "for digging ore" already
                    if cls[i].2 == 1 && !share(&cls[i].1, &what) { cls[i].1 = if cls[i].1.is_empty() { what } else { format!("{} and {what}", cls[i].1) }; cls[i].2 = 2; named.extend(about); }
                    continue;
                }
            }
            // and nothing is said twice: "ploughs fields", then not "works at the fields"
            if cls.iter().any(|c| share(&format!("{} {}", c.0, c.1), &format!("{verb} {what}"))) { continue; }
            if cls.len() < nc && !(verb == "flies" && part == Some("wings")) {
                named.extend(about);
                if d == "does" { if let Some(a) = about { named.extend(["target", "theme", "coin", "result"].iter().filter_map(|r| self.fixed(a, r))); } }
                cls.push((verb, what, 1));
            }
        }
        // two words are no description: "a food", "a small place"
        if level == 2 && cls.is_empty() && adjs.len() + usize::from(pre0.is_some()) + usize::from(part.is_some()) < 2 {
            if let Some(Some(m)) = self.meanings.get(n as usize) { return m.clone(); }
        }
        if level == 0 { return if head == "someone" { "someone, I think".into() } else { format!("some kind of {head}") }; }
        adjs.sort_by_key(|a| ADJ_ORDER.iter().position(|o| *o == a.1).unwrap());
        let mut pre: Vec<String> = adjs.into_iter().map(|a| a.0).collect();
        if let Some(p) = pre0 { pre.push(p.into()); }
        let post = match part { Some(p) => format!(" with {}", if self.lex.is_sing(p) { art(&sp(p)) } else { sp(p) }), None => String::new() };
        let who = if head == "someone" { " who " } else { " that " };
        let np = if head == "someone" {
            if pre.is_empty() { "someone".to_string() } else { art(&format!("{} person", pre.join(" "))) }
        } else { let mut v = pre.clone(); v.push(head.clone()); art(&v.join(" ")) };
        let mut s = np + &post;
        if !cls.is_empty() {
            let said: Vec<String> = cls.into_iter().map(|(v, o, _)| if o.is_empty() { v } else { format!("{v} {o}") }).collect();
            s += who;
            s += &said[0];
            for (before, c) in said.iter().zip(&said[1..]) {
                // two clauses with one verb say it once
                let verb = |s: &str| s.split(' ').next().unwrap_or("").to_string();
                let rest = if verb(before) == verb(c) && !before.contains(" and ") { c.split_once(' ').map_or("", |x| x.1) } else { c.as_str() };
                s += &format!(" and {rest}");
            }
        }
        // features that fit another thing as well are no way to tell it; its meaning may be
        if level == 2 && excl.is_empty() {
            let leads = |t: &str| self.understand(t).res.first().is_some_and(|h| h.id == n);
            if let Some(Some(m)) = self.meanings.get(n as usize) { if !leads(&s) && leads(m) { return m.clone(); } }
        }
        s
    }
}

/// Two phrases name the same thing, or one does what the other does. Their first words may be the same
/// verb, if both go on: "lives alone", "lives in the forest".
pub(crate) fn share(a: &str, b: &str) -> bool {
    let words = |s: &str| -> Vec<String> { s.split_whitespace().map(crate::understand::stem).collect() };
    let (a, b) = (words(a), words(b));
    if a.len() > 1 && b.len() > 1 && a[0] == b[0] { return a[1..].iter().any(|x| x.len() > 3 && b[1..].contains(x)); }
    a.iter().any(|x| x.len() > 3 && b.contains(x))
}

#[derive(Clone, Copy)]
enum How { General, One, The }

#[derive(Clone, Copy, Debug)]
pub struct Distinct { pub f: FeatId, pub w: u8, pub d_num: i64, pub cnt: i64 }
