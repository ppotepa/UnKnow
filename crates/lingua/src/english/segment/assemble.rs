//! The segmentation of a line from the chosen links: `segment`, its checked form and the build.

use super::*;
use crate::kept::{kept, Store};

/// Every way to cut a line into clauses, the most likely first; none when the line has no verb
/// group the composer writes. `tokens` are the words and punctuation of the line as the tokenizer
/// gives them (contractions already split: "isn't" is "is", "not").
pub fn segment(tokens: &[&str]) -> Vec<Segmentation> {
    segment_checked(tokens).0
}

/// [`segment`], and whether the search of links stopped at a limit, so that a cutting may be missing.
///
/// A cutting is made of the words and the composer's own tables; the forms a word can come from also read the words of
/// entries when those are open and the graph of the world is on. The last lines cut are kept by all of that.
pub fn segment_checked(tokens: &[&str]) -> (Vec<Segmentation>, bool) {
    use crate::english::worldread::{entries_open, worldgraph_enabled};
    let key = (entries_open() && worldgraph_enabled(), tokens.iter().map(|t| t.to_string()).collect::<Vec<_>>());
    kept(&CUT, &key, || cut(tokens))
}

/// A line by its words, and whether the words of entries were read with them.
type Words = (bool, Vec<String>);
/// The cuttings of a line, and whether one may be missing.
type Cuttings = (Vec<Segmentation>, bool);

thread_local! {
    static CUT: std::cell::RefCell<Store<Words, Cuttings>> = const { std::cell::RefCell::new(Store::new(2048)) };
}

fn cut(tokens: &[&str]) -> Cuttings {
    let c = Ctx::new(tokens);
    if c.n() == 0 {
        return (Vec::new(), false);
    }
    // A tag question is taken off the end first and hung on the main clause afterwards.
    let tag = tag_at(&c);
    let body = Ctx::new(&tokens_without_tag(tokens, &c, tag.as_ref().map(|t| t.0)));
    let groups = find_groups(&body);
    if groups.is_empty() {
        return (Vec::new(), false);
    }
    let mut out: Vec<Segmentation> = Vec::new();
    let (states, stopped) = link_all(&body, &groups);
    for st in states {
        let seg = build(&body, &groups, &st, tag.as_ref(), &c);
        if !out.contains(&seg) {
            out.push(seg);
        }
    }
    (out, stopped)
}

/// The tokens of the line up to the tag question.
pub(super) fn tokens_without_tag<'a>(tokens: &[&'a str], c: &Ctx, tag_start: Option<usize>) -> Vec<&'a str> {
    let Some(s) = tag_start else {
        return tokens.to_vec();
    };
    // The word index s is the s-th word token; keep the tokens before the comma that precedes it.
    let mut words = 0usize;
    let mut keep = tokens.len();
    for (i, t) in tokens.iter().enumerate() {
        if t.chars().any(char::is_alphanumeric) {
            if words == s {
                keep = i;
                break;
            }
            words += 1;
        }
    }
    let _ = c;
    let mut out: Vec<&str> = tokens[..keep].to_vec();
    while out.last().is_some_and(|t| !t.chars().any(char::is_alphanumeric)) {
        out.pop();
    }
    out.push("?");
    out
}

pub(super) fn build(c: &Ctx, groups: &[Group], st: &State, tag: Option<&(usize, Vec<VerbReading>, usize)>, whole: &Ctx) -> Segmentation {
    let m = groups.len();
    // The first word and the end of each clause's own text.
    let own_lo: Vec<usize> = (0..m).map(|k| st.lo[k].unwrap_or_else(|| link_start(c, groups, st, k))).collect();
    let mut lo = own_lo.clone();
    let mut hi = vec![c.n(); m];
    // The end of a clause: the first word of the next clause that does not hang below it.
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by_key(|k| (own_lo[*k], *k));
    let below = |a: usize, b: usize| -> bool {
        // Whether b hangs, directly or not, below a.
        let mut x = st.parent[b];
        while let Some(p) = x {
            if p == a {
                return true;
            }
            x = st.parent[p];
        }
        false
    };
    for (pos, &a) in order.iter().enumerate() {
        let mut end = c.n();
        for &b in &order[pos + 1..] {
            if !below(a, b) {
                end = own_lo[b];
                break;
            }
        }
        hi[a] = st.cut[a].map_or(end, |cut| cut.min(end));
        if hi[a] < groups[a].hi {
            hi[a] = groups[a].hi;
        }
    }
    // A parent covers its dependents, including those before it.
    for _ in 0..m {
        for k in 0..m {
            if let Some(p) = st.parent[k] {
                lo[p] = lo[p].min(lo[k]);
                hi[p] = hi[p].max(hi[k]);
            }
        }
    }
    let mut segments: Vec<Segment> = (0..m)
        .map(|k| {
            let g = &groups[k];
            let resumed_subject = if st.resumed[k] { st.ante.iter().flatten().find(|a| a.start == lo[k]).cloned() } else { None };
            Segment {
                span: lo[k]..hi[k],
                link: st.link[k],
                link_at: st.at[k],
                parent: st.parent[k],
                verb: g.lo..g.hi,
                readings: g.readings.clone(),
                subject: resumed_subject.or_else(|| g.subject.clone()).filter(|s| !(s.start >= g.lo && s.end <= g.hi && g.inversion.is_none())),
                form: g.form,
                inversion: g.inversion,
                antecedent: st.ante[k].clone(),
                elided_subject: g.subjectless && matches!(st.link[k], Link::Coordinate(_)),
                as_subject: st.as_subject[k],
            }
        })
        .collect();
    // The order of the segments: first word, the wider one first.
    let mut idx: Vec<usize> = (0..m).collect();
    idx.sort_by_key(|k| (segments[*k].span.start, std::cmp::Reverse(segments[*k].span.end), *k));
    let mut rank = vec![0usize; m];
    for (r, k) in idx.iter().enumerate() {
        rank[*k] = r;
    }
    let mut sorted: Vec<Segment> = idx.iter().map(|k| segments[*k].clone()).collect();
    for s in &mut sorted {
        s.parent = s.parent.map(|p| rank[p]);
    }
    segments = sorted;
    distribute_subject(c, &mut segments);
    if let Some((s, readings, _)) = tag {
        let root = segments.iter().position(|s| s.parent.is_none()).unwrap_or(0);
        let words_len = whole.n();
        let verb = *s..*s + if whole.lc[*s + 1] == "not" { 2 } else { 1 };
        segments.push(Segment {
            span: *s..words_len,
            link: Link::Tag,
            link_at: None,
            parent: Some(root),
            verb,
            readings: readings.clone(),
            subject: Some(words_len - 1..words_len),
            form: ClauseForm::YesNo,
            inversion: None,
            antecedent: None,
            elided_subject: false,
            as_subject: false,
        });
        segments[root].span.end = words_len;
    }
    Segmentation { words: whole.lc.clone(), mark: whole.mark, segments }
}

/// The first word of a clause: its link word, or its lead, or its subject, or its verb group.
pub(super) fn link_start(c: &Ctx, groups: &[Group], st: &State, k: usize) -> usize {
    let g = &groups[k];
    let own = g.start();
    match st.at[k] {
        Some(a) if a < own => a,
        _ => {
            let _ = c;
            own
        }
    }
}

/// Adverbs that make a predicate collective: "Mira and Tom sell bread together" is said of the two as a
/// pair, which two clauses with one subject each (decision 310) cannot say.
const COLLECTIVE: [&str; 2] = word_list!(SEGMENT_ASSEMBLE_COLLECTIVE);

/// A subject of two noun groups joined by "and" in the main clause is read as two clauses joined by
/// "and", one subject each, the second sharing the verb group of the first (decision 310): "Mira and Tom
/// sell bread" is "Mira sells bread" and "Tom sells bread". The first keeps its span; the second begins
/// after the "and" and ends where the first's own words end. A collective predicate is not split (see
/// [`Segmentation::collective_predicate`]).
fn distribute_subject(c: &Ctx, segments: &mut Vec<Segment>) {
    let Some(p) = segments.iter().position(|s| s.parent.is_none() && s.link == Link::Root) else { return };
    let root = segments[p].clone();
    let Some(sub) = root.subject.clone() else { return };
    if root.form != ClauseForm::Statement || root.inversion.is_some() || root.elided_subject {
        return;
    }
    if (root.span.start..root.span.end).any(|w| COLLECTIVE.contains(&c.lc[w].as_str())) {
        return;
    }
    let Some(a) = (sub.start + 1..sub.end.saturating_sub(1))
        .find(|a| c.lc[*a] == "and" && !c.brk[*a] && c.subject_np(sub.start, *a) && c.subject_np(*a + 1, sub.end))
    else {
        return;
    };
    let end = segments
        .iter()
        .filter(|s| s.parent == Some(p) && s.span.start >= root.verb.end)
        .map(|s| s.span.start)
        .min()
        .map_or(root.span.end, |x| x.min(root.span.end));
    let second = Segment {
        span: a + 1..end,
        link: Link::Coordinate("and"),
        link_at: Some(a),
        parent: Some(p),
        subject: Some(a + 1..sub.end),
        elided_subject: false,
        as_subject: false,
        antecedent: None,
        ..root.clone()
    };
    segments[p].subject = Some(sub.start..a);
    let at = (p + 1..segments.len())
        .find(|q| (segments[*q].span.start, std::cmp::Reverse(segments[*q].span.end)) > (second.span.start, std::cmp::Reverse(second.span.end)))
        .unwrap_or(segments.len());
    for s in segments.iter_mut() {
        s.parent = s.parent.map(|x| if x >= at { x + 1 } else { x });
    }
    segments.insert(at, second);
}

impl Segment {
    /// The words of a clause that shares the verb group of the one it hangs on ("Tom", after "and", in
    /// "Mira and Tom sell bread"): the "and" and the subject, which the clause it hangs on does not own.
    /// None for any other clause.
    pub fn borrowed_from_parent(&self, parent: &Segment) -> Option<Range<usize>> {
        let sub = self.subject.as_ref()?;
        let at = self.link_at?;
        (matches!(self.link, Link::Coordinate("and")) && !self.elided_subject && self.verb == parent.verb && sub.start == at + 1 && self.span.start == at + 1)
            .then(|| at..sub.end)
    }
}

impl Segmentation {
    /// The word of a collective predicate ("together") in a main clause with a coordinated subject: the
    /// line is said of the two as a pair, and the reader refuses it with a typed gap instead of reading
    /// two clauses.
    pub fn collective_predicate(&self) -> Option<usize> {
        self.segments.iter().filter(|g| g.parent.is_none() && g.link == Link::Root).find_map(|g| {
            let sub = g.subject.as_ref()?;
            (sub.start + 1..sub.end.saturating_sub(1)).find(|a| self.words[*a] == "and")?;
            (g.span.start..g.span.end).find(|w| COLLECTIVE.contains(&self.words[*w].as_str()))
        })
    }
}

#[cfg(test)]
#[path = "distribute_tests.rs"]
mod distribute_tests;
