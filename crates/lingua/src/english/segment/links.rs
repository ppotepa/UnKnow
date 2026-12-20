//! The links of the groups: what each clause hangs on, and the search over the choices.

use super::*;

/// The link options of clause k, from what lies between the previous group and this one.
pub(super) fn link_options(c: &Ctx, groups: &[Group], k: usize) -> Vec<Opt> {
    let g = &groups[k];
    let gap_lo = if k == 0 { 0 } else { groups[k - 1].hi };
    let start = g.start();
    let mut out: Vec<Opt> = Vec::new();
    if g.inversion == Some(Inversion::Conditional) {
        out.push(Opt { link: Link::Subordinate("if"), at: None, hang: Hang::Any, antecedent: None });
        return out;
    }
    if start < gap_lo {
        out.push(Opt { link: Link::Root, at: None, hang: Hang::Own, antecedent: None });
        return out;
    }
    let found = c.markers(gap_lo, start.max(gap_lo));
    let prev = if k > 0 { Some(&groups[k - 1]) } else { None };
    // The marker nearest the clause that has only the words a marker may have before the subject.
    for f in found.iter().rev() {
        let sub_start = start;
        let between = sub_start.saturating_sub(f.at + f.len);
        let allowed = match f.marker {
            Marker::Wh("how" | "what" | "which" | "whose" | "why") => between <= 3,
            _ => between == 0,
        };
        if !allowed || f.at + f.len > sub_start.max(f.at + f.len) {
            continue;
        }
        let ant = noun_antecedent(c, gap_lo, f.at);
        let after_pronoun = f.at > gap_lo && c.is_pronoun(f.at - 1) && ant.is_none();
        let interrogative = prev.is_some_and(|p| p.lemma_in(&INTERROGATIVE));
        let tail_short = f.at.saturating_sub(gap_lo) <= 3;
        let has_subject = g.subject.is_some();
        match f.marker {
            Marker::Coordinator(w) => {
                if k > 0 {
                    out.push(Opt { link: Link::Coordinate(w), at: Some(f.at), hang: Hang::Any, antecedent: None });
                } else {
                    continue;
                }
            }
            Marker::Subordinator(w) => {
                out.push(Opt { link: Link::Subordinate(w), at: Some(f.at), hang: Hang::Any, antecedent: None });
            }
            Marker::Whether => out.push(Opt {
                link: Link::Complement(Comp::Whether("whether")),
                at: Some(f.at),
                hang: Hang::Near,
                antecedent: None,
            }),
            Marker::If => {
                let comma = f.at < c.n() && c.brk[f.at];
                if interrogative && tail_short && !comma {
                    out.push(Opt { link: Link::Complement(Comp::Whether("if")), at: Some(f.at), hang: Hang::Near, antecedent: None });
                } else {
                    out.push(Opt { link: Link::Subordinate("if"), at: Some(f.at), hang: Hang::Any, antecedent: None });
                    if interrogative && !comma {
                        out.push(Opt { link: Link::Complement(Comp::Whether("if")), at: Some(f.at), hang: Hang::Near, antecedent: None });
                    }
                }
            }
            Marker::That => {
                if let (Some(a), false) = (ant.clone(), after_pronoun) {
                    out.push(Opt { link: Link::Relative("that"), at: Some(f.at), hang: Hang::Near, antecedent: Some(a) });
                    if has_subject {
                        out.push(Opt { link: Link::Complement(Comp::That), at: Some(f.at), hang: Hang::Near, antecedent: None });
                    }
                } else {
                    out.push(Opt { link: Link::Complement(Comp::That), at: Some(f.at), hang: Hang::Near, antecedent: None });
                }
            }
            Marker::Wh(w) => {
                let relative_word = matches!(w, "who" | "whom" | "which" | "whose" | "where" | "when");
                if relative_word {
                    if let Some(a) = ant.clone() {
                        out.push(Opt { link: Link::Relative(w), at: Some(f.at), hang: Hang::Near, antecedent: Some(a) });
                    }
                }
                if !(relative_word && ant.is_some() && !interrogative) {
                    if w == "when" && !interrogative {
                        out.push(Opt { link: Link::Subordinate("when"), at: Some(f.at), hang: Hang::Any, antecedent: None });
                    } else {
                        out.push(Opt { link: Link::Complement(Comp::Wh(w)), at: Some(f.at), hang: Hang::Near, antecedent: None });
                    }
                } else if w == "when" {
                    out.push(Opt { link: Link::Subordinate("when"), at: Some(f.at), hang: Hang::Any, antecedent: None });
                }
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    // No marker. A command, or a group with no subject, starts a main clause.
    let comma = c.brk[start.min(c.n() - 1)] && start >= gap_lo;
    let colon = c.colon[start.min(c.n() - 1)];
    if g.subject.is_none() || k == 0 || g.inversion.is_some() {
        out.push(Opt { link: if colon && k > 0 { Link::Juxtaposed } else { Link::Root }, at: None, hang: Hang::Own, antecedent: None });
        return out;
    }
    if !comma && !colon {
        let prev_zero = prev.is_some_and(|p| p.lemma_in(&ZERO_THAT));
        let ant = noun_antecedent(c, gap_lo, start);
        if prev_zero {
            out.push(Opt { link: Link::Complement(Comp::Zero), at: None, hang: Hang::Near, antecedent: None });
        }
        if let Some(a) = ant {
            out.push(Opt { link: Link::Relative(""), at: None, hang: Hang::Near, antecedent: Some(a) });
        }
    }
    if out.is_empty() {
        out.push(Opt { link: Link::Root, at: None, hang: Hang::Own, antecedent: None });
    }
    out
}

/// The noun group (not a pronoun) that ends right before word `end`, no earlier than `from`.
pub(super) fn noun_antecedent(c: &Ctx, from: usize, end: usize) -> Option<Range<usize>> {
    if end <= from {
        return None;
    }
    c.noun_before(from, end)
}

/// The states that link the clauses, and whether the search stopped at [`MAX_STATES`], so a reading may be missing.
pub(super) fn link_all(c: &Ctx, groups: &[Group]) -> (Vec<State>, bool) {
    let blank = State {
        parent: Vec::new(),
        link: Vec::new(),
        at: Vec::new(),
        ante: Vec::new(),
        lo: Vec::new(),
        cut: Vec::new(),
        resumed: Vec::new(),
        as_subject: Vec::new(),
        stack: Vec::new(),
        rooted: false,
    };
    let mut states = vec![blank];
    let mut stopped = false;
    for k in 0..groups.len() {
        let opts = link_options(c, groups, k);
        let mut next: Vec<State> = Vec::new();
        for st in &states {
            for o in &opts {
                expand(c, groups, k, st, o, &mut next);
                if next.len() >= MAX_STATES {
                    stopped = true;
                    break;
                }
            }
        }
        if next.is_empty() {
            return (Vec::new(), stopped);
        }
        next.truncate(MAX_STATES);
        states = next;
    }
    (states, stopped)
}

pub(super) fn push_clause(st: &mut State, o: &Opt, parent: Option<usize>) {
    st.parent.push(parent);
    st.link.push(o.link);
    st.at.push(o.at);
    st.ante.push(o.antecedent.clone());
    st.lo.push(None);
    st.cut.push(None);
    st.resumed.push(false);
    st.as_subject.push(false);
}

pub(super) fn expand(c: &Ctx, groups: &[Group], k: usize, st: &State, o: &Opt, out: &mut Vec<State>) {
    let g = &groups[k];
    match o.hang {
        Hang::Own => {
            let mut s = st.clone();
            // A relative clause or a complement that opens the line, and this clause is its main verb.
            if !s.stack.is_empty() && !s.rooted {
                let front = s.stack[0];
                let resumes = matches!(s.link[front], Link::Relative(_))
                    && s.ante[front].is_some()
                    && matches!(o.link, Link::Root)
                    && c.markers(groups[k - 1].hi, g.start()).is_empty();
                push_clause(&mut s, o, None);
                let me = s.parent.len() - 1;
                if resumes {
                    let a = s.ante[front].clone().unwrap_or(0..0);
                    s.lo[me] = Some(a.start);
                    s.resumed[me] = true;
                    s.cut[front] = Some(g.lo);
                }
                if matches!(s.link[front], Link::Complement(_)) && g.subject.is_none() {
                    s.as_subject[front] = true;
                }
                s.parent[front] = Some(me);
                s.stack = vec![me];
                s.rooted = true;
                out.push(s);
                return;
            }
            if s.stack.is_empty() {
                push_clause(&mut s, o, None);
                s.stack = vec![s.parent.len() - 1];
                s.rooted = true;
                out.push(s);
                return;
            }
            // Next to the main clause.
            let root = s.stack[0];
            let mut o2 = o.clone();
            if !matches!(o.link, Link::Juxtaposed) {
                o2.link = Link::Juxtaposed;
            }
            push_clause(&mut s, &o2, Some(root));
            s.stack = vec![root, s.parent.len() - 1];
            out.push(s);
        }
        Hang::Near => {
            let mut s = st.clone();
            if s.stack.is_empty() {
                // Opens the line: its parent is the main clause that follows.
                push_clause(&mut s, o, None);
                s.stack = vec![s.parent.len() - 1];
                out.push(s);
                return;
            }
            let top = *s.stack.last().unwrap_or(&0);
            push_clause(&mut s, o, Some(top));
            s.stack.push(s.parent.len() - 1);
            out.push(s);
        }
        Hang::Any => {
            if st.stack.is_empty() {
                let mut s = st.clone();
                push_clause(&mut s, o, None);
                s.stack = vec![s.parent.len() - 1];
                out.push(s);
                return;
            }
            let comma_before = o.at.is_some_and(|a| c.brk[a]);
            let levels: Vec<usize> = if comma_before || matches!(o.link, Link::Coordinate("but" | "so")) {
                (0..st.stack.len()).collect()
            } else {
                (0..st.stack.len()).rev().collect()
            };
            for l in levels {
                let mut s = st.clone();
                let parent = s.stack[l];
                // A condition or an elided-subject conjunct only hangs on the clause before it.
                push_clause(&mut s, o, Some(parent));
                s.stack.truncate(l + 1);
                s.stack.push(s.parent.len() - 1);
                out.push(s);
            }
        }
    }
}

/// A tag question at the end of the line: its words, or none. Comma, operator, optional "not",
/// subject pronoun.
pub(super) fn tag_at(c: &Ctx) -> Option<(usize, Vec<VerbReading>, usize)> {
    let n = c.n();
    for len in [3usize, 2] {
        if n < len + 2 {
            continue;
        }
        let s = n - len;
        if !c.brk[s] || !AUX.contains(&c.lc[s].as_str()) || !TAG_SUBJECTS.contains(&c.lc[n - 1].as_str()) {
            continue;
        }
        if len == 3 && c.lc[s + 1] != "not" {
            continue;
        }
        let mut words: Vec<&str> = vec![c.lc[s].as_str()];
        if len == 3 {
            words.push("not");
        }
        // "do", "does", "did" and the modals have no group of their own: the tag is read from its shape.
        let readings = read_verb_group(&words);
        return Some((s, readings, n));
    }
    None
}
