//! The frames of activities: who fills each role, what can be asked of it, a notice (SPEC 11).

use crate::data::{Graph, NodeId};
use crate::describe::cap;
use crate::town::{Single, Town};

#[derive(Clone, Debug)]
pub struct RoleFill {
    pub role: String,
    pub ty: Vec<String>,
    pub need: Vec<String>,
    pub fixed: Option<NodeId>,
    pub cand: Vec<NodeId>,
    /// Something in the files speaks for the candidates: the entry names one, the frame asks for a
    /// feature, or the target leads to them. Otherwise they are only of the right kind, and an
    /// answer had better not name one.
    pub sure: bool,
}

#[derive(Clone, Debug)]
pub struct Resolved { pub act: NodeId, pub frame: String, pub group_default: bool, pub roles: Vec<RoleFill> }

impl Resolved {
    /// What fills a role, when the files say so.
    pub fn value(&self, role: &str) -> Option<NodeId> { self.roles.iter().find(|r| r.role == role && r.sure).and_then(|r| r.cand.first().copied()) }
}

impl Graph {
    /// The nearest frame wins. A more specific activity can override individual
    /// bindings of the same frame; a change of frame starts a new set of bindings.
    pub fn act_spec(&self, act: NodeId) -> Option<(String, Vec<(String, NodeId)>, bool)> {
        let mut frame: Option<&str> = None;
        let mut fixed = Vec::new();
        let mut current = Some(act);
        while let Some(id) = current {
            let node = self.node(id);
            let explicit = self.acts.get(&id);
            let inherited_group = self.frame_group.get(&node.id).filter(|_| id != act);
            if let Some(name) = explicit.map(|a| &a.frame).or(inherited_group) {
                if frame.is_some_and(|selected| selected != name.as_str()) { break; }
                frame = Some(name.as_str());
                if let Some(a) = explicit {
                    for binding in &a.fix {
                        if !fixed.iter().any(|(role, _)| role == &binding.0) {
                            fixed.push(binding.clone());
                        }
                    }
                }
            }
            current = node.parent;
        }
        Some((frame?.to_string(), fixed, !self.acts.contains_key(&act)))
    }

    pub fn activities(&self) -> Vec<NodeId> {
        self.leaves.iter().copied().filter(|&x| self.node(x).dom == "activity" && self.act_spec(x).is_some()).collect()
    }

    fn need_score(&self, x: NodeId, need: &[String]) -> u8 {
        let eff = &self.node(x).eff;
        let mut s = 0;
        for k in need {
            if let Some(pre) = k.strip_suffix('*') { for &(f, w) in eff { if self.key(f).starts_with(pre) { s = s.max(w); } } }
            else { s = s.max(self.w(x, k)); }
        }
        s
    }

    /// The leaves that could fill a role: of one of its kinds, in the order the kinds are listed,
    /// with one of the features it needs.
    pub fn candidates(&self, ty: &[String], need: &[String]) -> Vec<NodeId> {
        let mut l: Vec<NodeId> = vec![];
        for t in ty { l.extend(self.leaves.iter().copied().filter(|&x| self.under(x, t))); }
        if need.is_empty() { return l.into_iter().filter(|&x| self.node(x).reality == crate::Reality::Sim).collect(); }
        let mut v: Vec<(NodeId, u8)> = l.into_iter().map(|x| (x, self.need_score(x, need))).filter(|z| z.1 >= 30).collect();
        let is_s = |x: NodeId| (self.node(x).reality == crate::Reality::Sim) as u8;
        v.sort_by(|a, b| is_s(b.0).cmp(&is_s(a.0)).then(b.1.cmp(&a.1)));
        v.into_iter().map(|z| z.0).collect()
    }

    pub fn resolve(&self, act: NodeId) -> Resolved {
        let (fname, fix, dflt) = self.act_spec(act).expect("an activity with a frame");
        let fr = self.frame(&fname).expect("a frame the files declare");
        let mut roles: Vec<RoleFill> = vec![];
        let fixed_of = |r: &str| fix.iter().find(|x| x.0 == r).map(|x| x.1);
        for r in &fr.roles {
            let fixed = fixed_of(&r.name);
            let mut cand = match fixed { Some(f) => vec![f], None => self.candidates(&r.ty, &r.need) };
            let mut sure = fixed.is_some() || !r.need.is_empty();
            if fixed.is_none() && (r.name == "place" || r.name == "result") {
                let tg = fixed_of("target").or_else(|| roles.iter().find(|z| z.role == "target").and_then(|z| z.cand.first().copied()));
                if let Some(tg) = tg {
                    let l: Vec<NodeId> = if r.name == "place" { self.rels.iter().filter(|z| z.a == tg && z.r == "lives_in").map(|z| z.b).collect() }
                        else { self.feat(&format!("from:{}", self.node(tg).name)).map(|f| self.fidx[f as usize].clone()).unwrap_or_default() };
                    if !l.is_empty() { cand = l; sure |= fixed_of("target").is_some(); }
                }
            }
            roles.push(RoleFill { role: r.name.clone(), ty: r.ty.clone(), need: r.need.clone(), fixed, cand, sure });
        }
        Resolved { act, frame: fname, group_default: dflt, roles }
    }

    /// The three questions a frame gives, with a resident's answers.
    pub fn frame_qa(&self, t: &dyn Town, r: &Resolved) -> Vec<(String, String)> {
        let mut out = vec![self.needs_line(r)];
        out.extend(self.who_line(t, r));
        out.extend(self.gain_line(r));
        out
    }

    /// Descriptive contract and the role of the person asking about this activity.
    /// Its conditions and transfers refer to the roles in this frame, never to live inventories.
    pub fn contract_view(&self, r: &Resolved) -> Option<(&crate::data::Frame, usize)> {
        let frame = self.frame(&r.frame)?;
        let mut current = Some(r.act);
        while let Some(id) = current {
            let node = self.node(id);
            if let Some((_, actor, _)) = frame.contract.views.iter().find(|(activity, _, _)| activity == &node.id) {
                return Some((frame, *actor));
            }
            current = node.parent;
        }
        None
    }

    fn contract_needs(&self, r: &Resolved) -> Option<String> {
        use crate::source::Condition;
        let (frame, viewpoint) = self.contract_view(r)?;
        let mut needs = Vec::new();
        for condition in &frame.contract.requires {
            match *condition {
                Condition::Owns { actor, object } if actor == viewpoint => {
                    let role = &frame.roles[object];
                    let good = match r.value(&role.name) {
                        Some(n) => self.some(n),
                        None if role.name == "price" => "a means of payment".into(),
                        None => "something to offer".into(),
                    };
                    needs.push(good);
                }
                Condition::Consents { actor } if actor != viewpoint => needs.push("a willing partner".into()),
                _ => {}
            }
        }
        Some(if needs.is_empty() { "I do not know what you need.".into() }
             else { format!("You'll need {}.", needs.join(" and ")) })
    }

    /// "What do you need to bake bread?" and its answer: the tool, the material, the coin, the place.
    pub fn needs_line(&self, r: &Resolved) -> (String, String) {
        let aw = self.node(r.act).word.clone();
        let multi = aw.contains(' ');
        // what it is done to, when the entry itself says so: "bake bread", but "fight"
        let of = |role: &str| self.fixed(r.act, role);
        let obj = of("target").map(|x| self.general(x)).or_else(|| of("result").or(of("theme")).or(of("coin")).or(of("material")).map(|x| self.one(x)));
        let ins = r.roles.iter().find(|x| x.role == "instrument" || x.role == "by");
        let mat = r.value("material");
        let place = r.value("place").or(r.value("to"));
        // who hires pays; who works is paid
        let price = of("employer").is_some_and(|e| self.doer(r.act) == Some(e));
        let mut need: Vec<String> = vec![];
        if let Some(i) = ins { if !i.cand.is_empty() && i.sure { need.push(i.cand.iter().take(2).map(|&x| self.one(x)).collect::<Vec<_>>().join(" or ")); } }
        if let Some(m) = mat { need.push(self.some(m)); }
        if price { need.push("coin".into()); }
        let q = match obj { Some(o) if !multi => format!("What do you need to {aw} {o}?"), _ => format!("What do you need to {aw}?") };
        if let Some(answer) = self.contract_needs(r) { return (q, answer); }
        if self.frame(&r.frame).is_some_and(|frame| !frame.contract.views.is_empty()) {
            return (q, "I do not know what you need.".into());
        }
        let a = if !need.is_empty() { format!("You'll want {}.", need.join(" and ")) + &place.map(|p| format!(" Go to the {}.", self.node(p).word)).unwrap_or_default() }
            else if let Some(p) = place { format!("Nothing much. Just go to the {}.", self.node(p).word) } else { "Nothing much. Just your hands.".into() };
        (q, a)
    }

    /// Who does it: the one the entry names, or the first that has what the frame asks of a doer.
    /// `None` when it might be anyone.
    pub fn doer_of(&self, r: &Resolved) -> Option<NodeId> {
        self.doer(r.act).or_else(|| r.roles.iter().find(|x| self.doer.contains(&x.role) && x.sure).and_then(|x| x.cand.first().copied()))
    }

    /// "Who bakes around here?" and its answer: a resident of the kind that does it, else the kind.
    pub fn who_line(&self, t: &dyn Town, r: &Resolved) -> Option<(String, String)> {
        let a = self.doer_of(r)?;
        Some((format!("Who {} around here?", self.third(r.act)), match t.resident(a) { Some(name) => format!("Ask {name}, the {}.", self.node(a).word), None => format!("Ask the {}.", self.node(a).word) }))
    }

    /// "What do you get from it?" and its answer, for an activity that makes something.
    pub fn gain_line(&self, r: &Resolved) -> Option<(String, String)> {
        if let Some((frame, actor)) = self.contract_view(r) {
            let incoming: Vec<_> = frame.contract.transfers().filter(|edge| edge.to == actor)
                .map(|edge| {
                    let role = &frame.roles[edge.object].name;
                    match r.value(role) {
                        Some(n) => self.one(n),
                        None if role == "price" => "the agreed payment".into(),
                        None => "the agreed goods".into(),
                    }
                }).collect();
            let answer = if incoming.is_empty() { "Nothing changes hands just from doing that.".into() }
                         else { format!("If the exchange goes through, you receive {}.", incoming.join(" and ")) };
            return Some(("What do you get from it?".into(), answer));
        }
        let n = r.value("result")?;
        Some(("What do you get from it?".into(), format!("{}, if you know what you're doing.", cap(&self.one(n)))))
    }

    /// An activity's verb with he, she or it.
    pub fn third(&self, act: NodeId) -> String {
        self.words.verb(act).and_then(|l| l.form(crate::lexicon::Form::Third)).unwrap_or(&self.node(act).word).to_string()
    }

    /// A notice for the frames hunt and fight: the single thing to go after, what proves it and the
    /// reward in coins, which grows with its size and its danger. `ask` is who put the notice up.
    pub fn quest(&self, r: &Resolved, quarry: &Single, ask: &str) -> Option<(String, i32)> {
        if r.frame != "hunt" && r.frame != "fight" { return None; }
        let step = |d: &str, usual: &str| crate::check::idx(self.scale(d).unwrap_or(&[]), Some(self.dim_val(&quarry.eff, d).unwrap_or(usual)));
        let reward = 10 + step("danger", "wary") * 12 + step("size", "medium") * 6;
        let seen = quarry.at.map(|a| format!(", seen {}", self.obj_lives(a))).unwrap_or_default();
        let proof = self.proof(quarry.kind).map(|p| format!(" Bring the {} as proof.", self.node(p).word)).unwrap_or_default();
        Some((format!("WANTED: someone to {} {}{seen}.{proof} Reward: {reward} coins. Ask {ask}.", self.node(r.act).word, self.describe_single(quarry)), reward))
    }
}
