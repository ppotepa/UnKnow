//! Who does what: the link between a trade and a verb.
//!
//! The link is a fact of the world, not a likeness of spelling. An activity's entry names the kind
//! of person who does it (`agent: baker` under `frame: make`), and the activity has its verb in
//! the words file. So "baker" leads to "bake" the same way "blacksmith" leads to "forge".
//!
//! [`Graph::ask`] reads four shapes of question, enough to show the links at work on a typed
//! line. It is not the game's reader.

use crate::data::{Graph, NodeId};
use crate::describe::{art, cap};
use crate::lexicon::{Form, Pos};
use crate::town::Town;

impl Graph {
    /// The concept an activity's entry puts in a role.
    pub fn fixed(&self, act: NodeId, role: &str) -> Option<NodeId> {
        self.act_spec(act)?.1.into_iter().find(|x| x.0 == role).map(|x| x.1)
    }

    /// The kind of person an activity's entry names as the one who does it.
    pub fn doer(&self, act: NodeId) -> Option<NodeId> {
        self.doer.iter().find_map(|r| self.fixed(act, r))
    }

    /// Every activity whose entry names this kind as the one who does it, in the order of the tree.
    pub fn work_of(&self, kind: NodeId) -> Vec<NodeId> {
        self.activities().into_iter().filter(|&a| self.doer(a) == Some(kind)).collect()
    }

    /// What a thing stands to in a relation of the files (`made_of`, `used_for`, `has_part`), in the files' order: its own
    /// values, else those of the nearest kind above it that has any.
    pub fn linked(&self, thing: NodeId, rel: &str) -> Vec<NodeId> {
        let mut at = Some(thing);
        while let Some(n) = at {
            let found: Vec<NodeId> = self.rels.iter().filter(|r| r.a == n && r.r == rel).map(|r| r.b).collect();
            if !found.is_empty() {
                return found;
            }
            at = self.node(n).parent;
        }
        Vec::new()
    }

    /// Every activity whose entry names this thing as what it makes.
    pub fn makers(&self, thing: NodeId) -> Vec<NodeId> {
        self.activities().into_iter().filter(|&a| self.fixed(a, "result") == Some(thing)).collect()
    }

    /// A thing spoken of in general: "bread", "swords", "tongs"; an activity: "baking bread".
    pub fn general(&self, n: NodeId) -> String {
        if self.node(n).dom == "activity" {
            if let Some(s) = self.said(n, Form::Ing) { return s; }
        }
        match self.words.noun(n) {
            Some(l) if l.mass || l.plural_only => l.lemma.clone(),
            Some(l) => l.form(Form::Plural).unwrap_or(&l.lemma).to_string(),
            None => self.node(n).word.clone(),
        }
    }

    /// One of a thing: "a sword", "bread", "tongs".
    pub fn one(&self, n: NodeId) -> String {
        match self.words.noun(n) {
            Some(l) if l.mass || l.plural_only => l.lemma.clone(),
            _ => art(&self.node(n).word),
        }
    }

    /// As much of a thing as is needed: "some flour", "a hide".
    pub fn some(&self, n: NodeId) -> String {
        match self.words.noun(n) {
            Some(l) if l.mass || l.plural_only => format!("some {}", l.lemma),
            _ => art(&self.node(n).word),
        }
    }

    /// An activity said of the one who does it: "bakes bread", "chops wood", "shears sheep".
    pub fn does(&self, act: NodeId) -> Option<String> { self.said(act, Form::Third) }

    /// An activity's verb in one form, with what it is done to.
    pub fn said(&self, act: NodeId, form: Form) -> Option<String> {
        let v = self.words.verb(act)?;
        let mut s = v.form(form)?.to_string();
        // a verb of several words carries its object already: "chops wood"
        if v.rest.is_empty() {
            if let Some(o) = self.fixed(act, "target").or(self.fixed(act, "theme")).or(self.fixed(act, "coin")).or(self.fixed(act, "result")) {
                s += &format!(" {}", self.general(o));
            }
        }
        Some(s)
    }

    /// "The baker bakes bread at the bakery.": what a kind of person does, from the activities
    /// that name it. `None` when no activity does.
    pub fn work_line(&self, kind: NodeId) -> Option<String> {
        let acts: Vec<NodeId> = self.work_of(kind).into_iter().filter(|&a| self.words.verb(a).is_some()).take(3).collect();
        let parts: Vec<String> = acts.iter().filter_map(|&a| self.does(a)).collect();
        let all = match parts.as_slice() {
            [] => return None,
            [one] => one.clone(),
            [first @ .., last] => format!("{} and {last}", first.join(", ")),
        };
        let place = self.fixed(acts[0], "place").filter(|p| acts.iter().all(|&a| self.fixed(a, "place") == Some(*p)));
        // "runs an inn", and then not "at the inn"
        let at = place.filter(|&p| !crate::describe::share(&all, &self.node(p).word)).map(|p| format!(" at the {}", self.node(p).word)).unwrap_or_default();
        Some(format!("The {} {all}{at}.", self.node(kind).word))
    }

    /// Where a thing comes from, by the activity that makes it: "The baker bakes it at the bakery,
    /// from flour." when the verb says the making, "It comes from the beekeeper, who keeps bees."
    /// when it does not. Failing an activity, by what the thing is made of or is said to come from.
    pub fn origin_line(&self, thing: NodeId) -> Option<String> {
        let many = self.words.noun(thing).is_some_and(|l| l.plural_only);
        let it = if many { "them" } else { "it" };
        for a in self.makers(thing) {
            let (Some(v), Some(d)) = (self.words.verb(a), self.doer(a)) else { continue };
            let who = &self.node(d).word;
            let at = self.fixed(a, "place").map(|p| format!(" at the {}", self.node(p).word)).unwrap_or_default();
            // in the frame `make` the thing made is what the verb is done to: bake bread, forge a sword
            if v.rest.is_empty() && self.acts[&a].frame == "make" {
                let from = self.fixed(a, "material").map(|m| format!(", from {}", self.general(m))).unwrap_or_default();
                return Some(format!("The {who} {} {it}{at}{from}.", v.form(Form::Third)?));
            }
            return Some(format!("{} from the {who}, who {}{at}.", if many { "They come" } else { "It comes" }, self.does(a)?));
        }
        if let Some(r) = self.rels.iter().find(|r| r.a == thing && r.r == "made_of") {
            return Some(format!("{} made of {}.", if many { "They are" } else { "It is" }, self.general(r.b)));
        }
        let key = self.node(thing).eff.iter().map(|&(f, _)| self.key(f)).find(|k| crate::data::dim_of(k) == "from")?;
        // the clause is worded for one thing: "comes from the bees"
        self.clause(key, thing).map(|c| format!("It {c}."))
    }

    /// "Ask Ida, the baker.": who does an activity. The kind its entry names comes first; failing
    /// that, the first kind its frame's role fits. A resident of that kind is named when there is one.
    pub fn who_does(&self, t: &dyn Town, act: NodeId) -> Option<String> {
        self.act_spec(act)?;
        let kind = self.doer_of(&self.resolve(act))?;
        let word = &self.node(kind).word;
        Some(match t.resident(kind) {
            Some(name) => format!("Ask {name}, the {word}."),
            None => format!("Ask the {word}."),
        })
    }

    fn verb_at(&self, tokens: &[&str]) -> Option<NodeId> {
        let (hits, _) = self.words.at(tokens, Pos::Verb)?;
        // the first word of several verbs ("make pots", "make shoes") names none of them
        if hits.len() > 1 && !hits[0].whole { return None; }
        hits.first().map(|h| self.words.lexeme(h.lexeme).concept)
    }

    fn noun_at(&self, tokens: &[&str]) -> Option<NodeId> {
        let skip = tokens.iter().take_while(|t| ["the", "a", "an", "some", "your", "my"].contains(t)).count();
        let (hits, _) = self.words.at(&tokens[skip..], Pos::Noun)?;
        hits.first().map(|h| self.words.lexeme(h.lexeme).concept)
    }

    /// Answers a question of one of four shapes from the links alone:
    /// "Who bakes here?", "What does the baker do?", "What do you need to bake bread?",
    /// "Where does flour come from?" (and "Who makes flour?"). `None` for any other line and for a
    /// word it does not know.
    pub fn ask(&self, t: &dyn Town, text: &str) -> Option<String> {
        let low = text.to_lowercase();
        let toks: Vec<&str> = low.split(|c: char| !(c.is_ascii_alphabetic() || c == '\'' || c == '-')).filter(|t| !t.is_empty()).collect();
        // an activity with no frame of its own or of its group has no roles to answer from
        let roles = |act: NodeId| self.act_spec(act).map(|_| self.resolve(act));
        match toks.as_slice() {
            ["what", "do", "you" | "i" | "we", "need", "to", rest @ ..] => Some(self.needs_line(&roles(self.verb_at(rest)?)?).1),
            ["what", "does" | "do", mid @ .., "do"] => {
                let kind = self.noun_at(mid)?;
                self.work_line(kind).or_else(|| Some(format!("{} is {}.", cap(&art(&self.node(kind).word)), self.describe(kind, 2, &[]))))
            }
            ["where", "does" | "do", mid @ .., "come", "from"] => self.origin_line(self.noun_at(mid)?),
            ["who", "makes" | "make", rest @ ..] if self.verb_at(&toks[1..]).is_none() => self.who_does(t, *self.makers(self.noun_at(rest)?).first()?),
            ["who", rest @ ..] => Some(self.who_does(t, self.verb_at(rest)?).unwrap_or_else(|| "No one in particular.".into())),
            _ => None,
        }
    }
}
