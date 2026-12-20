//! The segmentation of a line from the chosen links: `segment`, its checked form and the build.

use super::*;

/// Every way to cut a line into clauses, the most likely first; none when the line has no verb
/// group the composer writes. `tokens` are the words and punctuation of the line as the tokenizer
/// gives them (contractions already split: "isn't" is "is", "not").
pub fn segment(tokens: &[&str]) -> Vec<Segmentation> {
    segment_checked(tokens).0
}

/// [`segment`], and whether the search of links stopped at a limit, so that a cutting may be missing.
pub fn segment_checked(tokens: &[&str]) -> (Vec<Segmentation>, bool) {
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
