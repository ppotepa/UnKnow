//! How far a listener believes a claim (SPEC 9). Whole numbers only.
//!
//! Who the listener is, what they saw and whom they trust is the town's to say ([`Town`]). The score
//! is the point: the texts of `reply` show what can be said of it, and the game words its own.

use crate::data::{FeatId, Graph, NodeId};
use crate::describe::{art, cap};
use crate::town::{SingleId, Teller, Town, Who};

/// The place of a value in a scale, -1 when it is not there.
pub fn idx<S: AsRef<str>>(sc: &[S], v: Option<&str>) -> i32 { v.and_then(|v| sc.iter().position(|x| x.as_ref() == v)).map(|x| x as i32).unwrap_or(-1) }

#[derive(Clone, Debug)]
pub enum Subj { Kind(NodeId), One(SingleId) }

#[derive(Clone, Debug)]
pub enum Claim {
    Feat { subj: Subj, key: String },
    Exists { kind: NodeId, pol: bool },
    Rel { a: NodeId, r: String, b: NodeId },
    /// What the player says they did; with no `instr`, with bare hands.
    Did { target: Subj, instr: Option<NodeId> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Accept, Doubt, Reject }
impl Kind { pub fn code(self) -> &'static str { match self { Self::Accept => "acc", Self::Doubt => "dbt", Self::Reject => "rej" } } }

#[derive(Clone, Debug, Default)]
pub struct Surprise { pub s: i32, pub exp: Option<String>, pub no: bool, pub witness: bool, pub real: Option<NodeId> }

#[derive(Clone, Debug)]
pub struct Verdict { pub score: i32, pub kind: Kind, pub surprise: Surprise, pub trust: u8 }

impl Graph {
    fn kind_of(&self, t: &dyn Town, s: &Subj) -> NodeId { match s { Subj::Kind(k) => *k, Subj::One(i) => t.single(*i).kind } }
    fn explicit_no(&self, t: &dyn Town, s: &Subj, key: &str) -> bool {
        let Some(f) = self.feat(key) else { return false };
        let mut k = match s { Subj::Kind(k) => *k, Subj::One(i) => { let one = t.single(*i); if one.over.iter().any(|x| x.0 == f && x.1 == 0) { return true; } one.kind } };
        loop {
            if self.node(k).own.iter().any(|x| x.0 == f && x.1 == 0) { return true; }
            match self.node(k).parent { Some(p) => k = p, None => return false }
        }
    }
    fn saw(&self, t: &dyn Town, who: Who, s: &Subj) -> bool { matches!(s, Subj::One(i) if t.saw(who, *i)) }

    pub fn surprise(&self, t: &dyn Town, who: Who, c: &Claim) -> Surprise {
        let cred = t.credulity(who);
        match c {
            Claim::Feat { subj, key } => {
                let seen = self.saw(t, who, subj);
                let eff: &[(FeatId, u8)] = match subj { Subj::One(i) if seen => &t.single(*i).eff, _ => &self.node(self.kind_of(t, subj)).eff };
                let (d, v) = (crate::data::dim_of(key), crate::data::val_of(key));
                if let Some(sc) = self.scale(d) {
                    let cur = self.dim_val(eff, d);
                    let Some(cur) = cur else { return Surprise { s: 20, ..Default::default() } };
                    let dd = (idx(sc, Some(v)) - idx(sc, Some(cur))).abs();
                    return Surprise { s: if dd <= 1 { dd * 15 } else { 15 + (dd - 1) * 30 }, exp: Some(cur.into()), ..Default::default() };
                }
                let s2 = if seen { subj.clone() } else { Subj::Kind(self.kind_of(t, subj)) };
                if self.explicit_no(t, &s2, key) { return Surprise { s: if seen { 60 } else { 45 }, no: true, ..Default::default() }; }
                let wt = self.feat(key).map(|f| crate::data::wv(eff, f)).unwrap_or(0);
                Surprise { s: if wt >= 50 { 0 } else if wt > 0 { 15 } else { 25 }, ..Default::default() }
            }
            Claim::Exists { kind, pol } => {
                let b = self.node(*kind).reality == crate::Reality::Belief;
                let s = if *pol { if b { if cred >= 60 { 30 } else { 50 } } else { 0 } }
                        else if b { if cred >= 70 { 55 } else if cred >= 60 { 40 } else { 5 } } else { 60 };
                Surprise { s, ..Default::default() }
            }
            Claim::Rel { a, r, b } => {
                if self.node(*a).reality == crate::Reality::Belief { return Surprise { s: if cred >= 60 { 30 } else { 50 }, ..Default::default() }; }
                if t.day_place(who) == Some(*b) { return Surprise { s: 70, witness: true, ..Default::default() }; }
                if self.rels.iter().any(|x| x.a == *a && &x.r == r && x.b == *b) { return Surprise::default(); }
                let alt = self.rels.iter().find(|x| x.a == *a && &x.r == r);
                if let Some(al) = alt { if self.rels.iter().any(|x| x.a == *b && x.r == "has_part" && x.b == al.b) { return Surprise { s: 10, real: Some(al.b), ..Default::default() }; } }
                Surprise { s: if alt.is_some() { 40 } else { 25 }, real: alt.map(|x| x.b), ..Default::default() }
            }
            Claim::Did { target, instr } => Surprise { s: 20 + self.risk(t, target, *instr).max(0) * 30, ..Default::default() },
        }
    }

    pub fn risk(&self, t: &dyn Town, target: &Subj, instr: Option<NodeId>) -> i32 {
        let eff: &[(FeatId, u8)] = match target { Subj::One(i) => &t.single(*i).eff, Subj::Kind(k) => &self.node(*k).eff };
        let td = idx(self.scale("danger").unwrap_or(&[]), Some(self.dim_val(eff, "danger").unwrap_or("wary")));
        let sz = if idx(self.scale("size").unwrap_or(&[]), Some(self.dim_val(eff, "size").unwrap_or("medium"))) >= 4 { 1 } else { 0 };
        let ip = match instr {
            None => 0,
            Some(i) => { let ie = &self.node(i).eff; match self.dim_val(ie, "danger") { Some(d) => idx(self.scale("danger").unwrap_or(&[]), Some(d)), None => if self.w(i, "used:cutting") > 0 { 1 } else { 0 } } }
        };
        td + sz - ip
    }

    /// score = round(20 + trust/2 + credulity/2 - surprise + evidence + legend)
    pub fn check(&self, t: &dyn Town, who: Who, teller: Teller, c: &Claim, evidence: bool) -> Verdict {
        let (cred, old) = (t.credulity(who), t.old(who));
        let su = self.surprise(t, who, c);
        // the old hold by the old stories, the rest less than by a stranger
        let (tr, leg) = match teller {
            Teller::Person(p) => (t.trust(who, p), 0),
            Teller::Legend => (if old { 75 } else { 40 }, (if old { 20 } else { 0 }) + (if cred >= 70 { 10 } else { 0 })),
        };
        let ev = if evidence { 60 } else { 0 };
        let twice = 40 + tr as i32 + cred as i32 - 2 * su.s + 2 * ev + 2 * leg;
        let score = (twice + 1).div_euclid(2);
        let kind = if score >= 60 { Kind::Accept } else if score >= 30 { Kind::Doubt } else { Kind::Reject };
        Verdict { score, kind, surprise: su, trust: tr }
    }

    fn best_weapon(&self) -> Option<NodeId> {
        let mut l: Vec<NodeId> = self.leaves.iter().copied().filter(|&x| self.under(x, "weapon") && (self.w(x, "used:hunt") > 0 || self.w(x, "used:shooting") > 0)).collect();
        let dz = |x: NodeId| idx(self.scale("danger").unwrap_or(&[]), self.dim_val(&self.node(x).eff, "danger"));
        l.sort_by(|&a, &b| dz(b).cmp(&dz(a)));
        l.first().copied()
    }

    pub fn obj_lives(&self, n: NodeId) -> String {
        let nd = self.node(n);
        self.lex.prep.get(&nd.name).cloned().unwrap_or_else(|| format!("in the {}", nd.word))
    }

    /// What a person answers. `alt` is a draw the town makes: it picks the wording and the animal compared with.
    pub fn reply(&self, t: &dyn Town, who: Who, teller: Teller, c: &Claim, v: &Verdict, alt: u32) -> String {
        let pick = |a: &[&str]| a[(alt as usize) % a.len()].to_string();
        match v.kind {
            Kind::Accept => {
                if matches!(c, Claim::Did { .. }) { return "Well done! The whole town will hear of it.".into(); }
                if matches!(c, Claim::Exists { pol: false, .. }) { return "Aye. Tales for children.".into(); }
                if teller == Teller::Legend { return "My grandmother said the same.".into(); }
                return pick(&["Is that so? I believe it.", "Aye, that sounds right.", "I'd heard as much."]);
            }
            Kind::Doubt => {
                if let Claim::Did { target, .. } = c {
                    return match self.proof(self.kind_of(t, target)) { Some(p) => format!("Show me the {} and I'll believe you.", self.node(p).word), None => "I'd have to see that.".into() };
                }
                return pick(&["If you say so.", "Hm. Maybe.", "I'll believe it when I see it."]);
            }
            Kind::Reject => {}
        }
        let su = &v.surprise;
        let mut said = match c {
            Claim::Feat { subj, key } => {
                let k = self.kind_of(t, subj);
                let d = crate::data::dim_of(key);
                if d == "size" && su.exp.is_some() {
                    let e = su.exp.as_ref().unwrap();
                    let pool: Vec<NodeId> = self.leaves.iter().copied().filter(|&x| x != k && self.node(x).parent.map(|pp| ["livestock", "beast"].contains(&self.node(pp).name.as_str())).unwrap_or(false) && self.w(x, &format!("size:{e}")) > 0).collect();
                    let mut no = format!("No {} gets that big.", self.node(k).word);
                    if !pool.is_empty() { let cmp = pool[(alt as usize) % pool.len()]; no += &format!(" {} about as big as {}, no more.", if self.saw(t, who, subj) { "I've seen it. It's" } else { "It'd be" }, art(&self.node(cmp).word)); }
                    no
                } else if su.no && key == "moves:flies" {
                    let whose = match subj { Subj::One(i) if t.owns(who, *i) => "My", _ => "Those" };
                    if self.saw(t, who, subj) { format!("{whose} {}? They barely leave the ground.", self.general(k)) } else { "They barely leave the ground.".into() }
                } else { "That's not so.".into() }
            }
            Claim::Exists { kind, pol } => if *pol { format!("{}? Old wives' tales.", cap(&self.general(*kind))) }
                else if t.old(who) { "Mind your tongue. My grandmother saw one with her own eyes.".into() } else { "You don't know that.".into() },
            Claim::Rel { a, b, .. } => {
                if su.witness { format!("I was at the {} all night. I saw nothing.", self.node(*b).word) }
                else if let Some(r) = su.real {
                    if self.node(*a).dom == "person" { format!("No, the {} lives {}.", self.node(*a).word, self.obj_lives(r)) }
                    else { format!("No, {} stay {}.", self.general(*a), self.obj_lives(r)) }
                } else { "I've never heard that.".into() }
            }
            Claim::Did { instr, .. } => {
                let with = instr.map_or_else(|| "your bare hands".to_string(), |i| art(&self.node(i).word));
                let need = self.best_weapon().map_or_else(|| "more than that".to_string(), |i| art(&self.node(i).word));
                format!("With {with}? You'd need {need} for that beast.")
            }
        };
        // a teller they hardly trust is named
        if let Teller::Person(p) = teller { if v.trust < 30 { said += &format!(" {} exaggerates.", t.name(p)); } }
        said
    }
}
