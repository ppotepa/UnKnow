//! The context of one segmentation: the tokens, their readings and the questions asked of them.

use super::*;

impl Ctx {
    pub(super) fn new(tokens: &[&str]) -> Ctx {
        let mut lc = Vec::new();
        let mut orig = Vec::new();
        let mut brk = Vec::new();
        let mut colon = Vec::new();
        let mut mark = None;
        let (mut pending, mut pending_colon) = (false, false);
        for t in tokens {
            let t = t.trim();
            if t.is_empty() {
                continue;
            }
            if !t.chars().any(char::is_alphanumeric) {
                match t.chars().next() {
                    Some(',' | ';' | '-' | '\u{2013}' | '\u{2014}') => pending = true,
                    Some(':') => {
                        pending = true;
                        pending_colon = true;
                    }
                    Some(c @ ('.' | '?' | '!')) => mark = Some(c),
                    _ => {}
                }
                continue;
            }
            let word = t.to_lowercase().replace('\u{2019}', "'");
            if word == "not" && lc.last().is_some_and(|w| w == "can") && !pending {
                if let (Some(l), Some(o)) = (lc.last_mut(), orig.last_mut()) {
                    *l = "cannot".to_string();
                    *o = "cannot".to_string();
                }
            } else {
                lc.push(word);
                orig.push(t.to_string());
                brk.push(pending);
                colon.push(pending_colon);
            }
            pending = false;
            pending_colon = false;
        }
        let npw: Vec<String> = (0..lc.len())
            .map(|i| {
                if lc[i] == "i" {
                    "I".to_string()
                } else if orig[i].chars().next().is_some_and(char::is_uppercase) && is_unknown_word(&lc[i]) {
                    orig[i].clone()
                } else {
                    lc[i].clone()
                }
            })
            .collect();
        let analyses: Vec<Vec<super::super::morph::Analysis>> = lc.iter().map(|w| analyse(w)).collect();
        let adj: Vec<bool> = lc
            .iter()
            .zip(&orig)
            .zip(&analyses)
            .map(|((w, o), a)| {
                a.iter().any(|x| x.cat == Cat::Adj && x.features != Features::Adj(AForm::Plain))
                    || (a.is_empty() && is_open_word(w) && !o.chars().next().is_some_and(char::is_uppercase))
            })
            .collect();
        let verbish: Vec<bool> = lc
            .iter()
            .zip(&orig)
            .zip(&analyses)
            .map(|((w, o), a)| {
                AUX.contains(&w.as_str())
                    || w == "not"
                    || ADVERBS.contains(&w.as_str())
                    || a.iter().any(|x| x.cat == Cat::Verb)
                    || (a.is_empty() && is_open_word(w) && !o.chars().next().is_some_and(char::is_uppercase))
                    || (a.iter().all(|x| x.cat == Cat::Noun) && !a.is_empty())
            })
            .collect();
        Ctx {
            lc,
            orig,
            brk,
            colon,
            mark,
            verbs: RefCell::new(HashMap::new()),
            nouns: RefCell::new(HashMap::new()),
            guessed: RefCell::new(Vec::new()),
            npw,
            adj,
            verbish,
            before: RefCell::new(HashMap::new()),
        }
    }

    pub(super) fn n(&self) -> usize {
        self.lc.len()
    }

    pub(super) fn is_adv(&self, i: usize) -> bool {
        ADVERBS.contains(&self.lc[i].as_str())
    }

    /// The words lo..hi as the noun group reader wants them: "I" a capital, a name as written, and a
    /// comparative, superlative or unknown word between the first and the last as an adjective.
    pub(super) fn np_words(&self, lo: usize, hi: usize) -> Vec<&str> {
        (lo..hi).map(|i| if i > lo && i + 1 < hi && self.adj[i] { "old" } else { self.npw[i].as_str() }).collect()
    }

    /// The readings of the verb group in words lo..hi, with the adverbs inside it left out. A last
    /// word the lexicon has no verb for stands in as a regular verb (see [`Ctx::guess`]).
    pub(super) fn verb_readings(&self, lo: usize, hi: usize) -> Vec<VerbReading> {
        if let Some(r) = self.verbs.borrow().get(&(lo, hi)) {
            return r.clone();
        }
        let words: Vec<&str> = (lo..hi).filter(|i| !self.is_adv(*i)).map(|i| self.lc[i].as_str()).collect();
        let ends_ok = !words.is_empty() && !self.is_adv(lo) && !self.is_adv(hi - 1);
        let mut out = if ends_ok { read_verb_group(&words) } else { Vec::new() };
        let mut guessed = false;
        if out.is_empty() && ends_ok {
            out = self.guess(lo, hi, &words);
            guessed = !out.is_empty();
        }
        self.verbs.borrow_mut().insert((lo, hi), out.clone());
        if guessed {
            self.guessed.borrow_mut().push((lo, hi));
        }
        out
    }

    /// The last word of a group the lexicon has no verb for, read as a regular verb of its shape
    /// ("gather" as "go", "gathers" as "goes", "gathered" as "went" or "gone", "gathering" as
    /// "going"). Only a word the lexicon does not know, or a noun right after a subject pronoun
    /// ("it rains"), and never a name, a function word or a word of a closed class.
    pub(super) fn guess(&self, lo: usize, hi: usize, words: &[&str]) -> Vec<VerbReading> {
        let p = hi - 1;
        let u = self.lc[p].as_str();
        let capital = self.orig[p].chars().next().is_some_and(char::is_uppercase);
        if (capital && p > 0) || u.len() < 3 || !u.chars().all(char::is_alphabetic) || !is_open_word(u) {
            return Vec::new();
        }
        let known = analyse(u);
        let after_pronoun = p > 0
            && lo == p
            && matches!(self.lc[p - 1].as_str(), "it" | "he" | "she" | "i" | "you" | "we" | "they");
        let mut out = Vec::new();
        let stand_in_for = |f: VForm| match f {
            VForm::Base => "go",
            VForm::Third => "goes",
            VForm::Past => "went",
            VForm::Participle => "gone",
            VForm::Ing => "going",
        };
        // A verb the lexicon has, in a group the composer refuses ("was wondering"): the group of
        // its stand-in, with the verb's own lemma put back.
        for a in known.iter().filter(|a| a.cat == Cat::Verb) {
            if let Features::Verb(form) = a.features {
                let mut w: Vec<&str> = words.to_vec();
                if let Some(last) = w.last_mut() {
                    *last = stand_in_for(form);
                }
                for mut r in read_verb_group(&w) {
                    r.group.lemma = a.lemma;
                    out.push(r);
                }
            }
        }
        let eligible = known.is_empty() || (known.iter().all(|a| a.cat == Cat::Noun) && after_pronoun);
        if !eligible {
            return out;
        }
        let stand_ins: &[&str] = if u.ends_with("ing") {
            &["going"]
        } else if u.ends_with("ed") {
            &["went", "gone"]
        } else if u.ends_with('s') && !u.ends_with("ss") {
            &["goes"]
        } else {
            &["go"]
        };
        for st in stand_ins {
            let mut w: Vec<&str> = words.to_vec();
            if let Some(last) = w.last_mut() {
                *last = st;
            }
            out.extend(read_verb_group(&w));
        }
        out
    }

    /// Whether the verb group of words lo..hi stands on a verb the lexicon lacks.
    pub(super) fn is_guessed(&self, lo: usize, hi: usize) -> bool {
        self.guessed.borrow().contains(&(lo, hi))
    }

    /// Whether words lo..hi are a noun group that can be a subject.
    pub(super) fn subject_np(&self, lo: usize, hi: usize) -> bool {
        if lo >= hi || hi - lo > 8 {
            return false;
        }
        if let Some(v) = self.nouns.borrow().get(&(lo, hi)) {
            return *v;
        }
        let first = self.lc[lo].as_str();
        let indefinite = INDEFINITE.contains(&first)
            && (hi - lo == 1 || (hi - lo == 2 && matches!(self.lc[lo + 1].as_str(), "here" | "there")));
        let ok = indefinite || {
            let words = self.np_words(lo, hi);
            read_noun_group(&words).iter().any(|g| match &g.head {
                NounHead::Pronoun(p) => p.case == Case::Subject && words.len() == 1,
                NounHead::Name(_) => true,
                NounHead::Noun(lemma) => {
                    g.det != Det::None
                        || g.quantity.is_some()
                        || g.number == Number::Plural
                        || UNCOUNTABLE.contains(lemma)
                        || g.of.is_some()
                }
            })
        };
        self.nouns.borrow_mut().insert((lo, hi), ok);
        ok
    }

    /// The longest noun group (not a pronoun) that ends right before `end`, no earlier than `from`.
    pub(super) fn noun_before(&self, from: usize, end: usize) -> Option<Range<usize>> {
        if let Some(r) = self.before.borrow().get(&(from, end)) {
            return r.clone();
        }
        let r = self.noun_before_uncached(from, end);
        self.before.borrow_mut().insert((from, end), r.clone());
        r
    }

    pub(super) fn noun_before_uncached(&self, from: usize, end: usize) -> Option<Range<usize>> {
        for k in from..end {
            if end - k > 8 || (k + 1..end).any(|x| self.brk[x]) {
                continue;
            }
            let words = self.np_words(k, end);
            let ok = read_noun_group(&words).iter().any(|g| {
                !matches!(g.head, NounHead::Pronoun(_))
                    && (g.det != Det::None
                        || g.quantity.is_some()
                        || g.number == Number::Plural
                        || matches!(&g.head, NounHead::Name(_))
                        || matches!(&g.head, NounHead::Noun(l) if UNCOUNTABLE.contains(l)))
            });
            if ok {
                return Some(k..end);
            }
        }
        None
    }

    pub(super) fn is_pronoun(&self, i: usize) -> bool {
        PRONOUN_WORDS.contains(&self.lc[i].as_str())
    }

    /// Whether a clause may start at word i: the line starts, or a comma or colon stands before it.
    pub(super) fn initial(&self, i: usize) -> bool {
        i == 0 || self.brk[i] || (i >= 1 && COORDINATORS.contains(&self.lc[i - 1].as_str()))
    }

    /// The markers that stand in words lo..hi, in order.
    pub(super) fn markers(&self, lo: usize, hi: usize) -> Vec<Found> {
        let mut out = Vec::new();
        let mut i = lo;
        while i < hi {
            let rest: Vec<&str> = (i..hi).map(|j| self.lc[j].as_str()).collect();
            if let Some(f) = marker_at(i, &rest) {
                i += f.len;
                out.push(f);
            } else {
                i += 1;
            }
        }
        out
    }
}
