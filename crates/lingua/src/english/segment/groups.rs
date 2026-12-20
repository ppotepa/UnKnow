//! The groups of a line: where a clause may begin, with the inverted and the plain starts.

use super::*;

/// Whether words from `m` on begin a finite statement group (used to tell a command from a subject).
pub(super) fn statement_group_from(c: &Ctx, m: usize) -> bool {
    (m + 1..=(m + 8).min(c.n())).any(|j| c.verb_readings(m, j).iter().any(|r| r.form == Form::Statement))
}

pub(super) fn find_groups(c: &Ctx) -> Vec<Group> {
    let n = c.n();
    let mut groups: Vec<Group> = Vec::new();
    let mut i = 0;
    let mut prev_end = 0;
    while i < n {
        let found = inversion_at(c, i, prev_end).or_else(|| plain_at(c, i, prev_end, &groups));
        match found {
            Some(mut g) => {
                g.guessed = g.inversion.is_none() && c.is_guessed(g.lo, g.hi);
                g.stem = (g.lo..g.hi).rev().find(|x| !c.is_adv(*x)).map(|x| c.lc[x].clone()).unwrap_or_default();
                i = g.hi;
                prev_end = g.hi;
                groups.push(g);
            }
            None => i += 1,
        }
    }
    groups
}

/// A group whose operator comes first: a question, a clause after a fronted negative word, or an
/// inverted condition.
pub(super) fn inversion_at(c: &Ctx, i: usize, prev_end: usize) -> Option<Group> {
    let aux = c.lc[i].as_str();
    if !AUX.contains(&aux) {
        return None;
    }
    // What may stand before the operator: nothing, a question word, a fronted word, "not only".
    let (lead, form_hint): (Option<usize>, Option<(&'static str, bool)>) = if c.initial(i) {
        (None, None)
    } else if i >= 1 && c.initial(i - 1) && WH_WORDS.contains(&c.lc[i - 1].as_str()) {
        (Some(i - 1), WH_WORDS.iter().find(|w| **w == c.lc[i - 1]).map(|w| (*w, true)))
    } else if i >= 1 && c.initial(i - 1) && FRONTED.contains(&c.lc[i - 1].as_str()) {
        (Some(i - 1), FRONTED.iter().find(|w| **w == c.lc[i - 1]).map(|w| (*w, false)))
    } else if i >= 2 && c.initial(i - 2) && c.lc[i - 2] == "not" && c.lc[i - 1] == "only" {
        (Some(i - 2), Some(("not only", false)))
    } else if i >= 3 && c.initial(i - 3) && WH_WORDS.contains(&c.lc[i - 3].as_str()) && is_degree(&c.lc[i - 2], &c.lc[i - 1]) {
        // "how much does it cost", "how long is the road": a question word with one more word.
        (Some(i - 3), WH_WORDS.iter().find(|w| **w == c.lc[i - 3]).map(|w| (*w, true)))
    } else if i >= 2 && c.initial(i - 2) && WH_WORDS.contains(&c.lc[i - 2].as_str()) && is_degree_word(&c.lc[i - 1]) {
        (Some(i - 2), WH_WORDS.iter().find(|w| **w == c.lc[i - 2]).map(|w| (*w, true)))
    } else {
        return None;
    };
    if lead.is_some_and(|l| l < prev_end) || i < prev_end {
        return None;
    }
    let n = c.n();
    let neg_at = i + 1 < n && c.lc[i + 1] == "not";
    for skip_not in [false, true] {
        if skip_not && !neg_at {
            continue;
        }
        let s_lo = i + 1 + usize::from(skip_not);
        for s_hi in s_lo + 1..=(s_lo + 6).min(n) {
            if (s_lo + 1..s_hi).any(|x| c.brk[x]) || !c.subject_np(s_lo, s_hi) {
                continue;
            }
            // The rest of the group: the words after the subject.
            let mut run = s_hi;
            while run < n && run < s_hi + 7 && c.verbish[run] {
                run += 1;
            }
            for j in (s_hi..=run).rev() {
                if j > s_hi && c.is_adv(j - 1) {
                    continue;
                }
                let mut words: Vec<&str> = vec![aux];
                if skip_not {
                    words.push("not");
                }
                words.extend((s_hi..j).filter(|x| !c.is_adv(*x)).map(|x| c.lc[x].as_str()));
                let readings: Vec<VerbReading> =
                    read_verb_group(&words).into_iter().filter(|r| r.form == Form::Question).collect();
                if readings.is_empty() {
                    continue;
                }
                // Not a verb group that runs on into a subject-less "to" infinitive.
                let (form, inversion) = match form_hint {
                    Some((w, true)) => (ClauseForm::Wh(w), Some(Inversion::Question)),
                    Some((w, false)) => (ClauseForm::Statement, Some(Inversion::Fronted(static_fronted(w)))),
                    None => {
                        let conditional = i == 0 && matches!(aux, "had" | "were" | "should") && c.mark != Some('?');
                        if conditional {
                            (ClauseForm::Statement, Some(Inversion::Conditional))
                        } else {
                            (ClauseForm::YesNo, Some(Inversion::Question))
                        }
                    }
                };
                return Some(Group {
                    lead,
                    lo: i,
                    hi: j,
                    subject: Some(s_lo..s_hi),
                    readings,
                    form,
                    inversion,
                    subjectless: false,
                    guessed: false,
                    stem: String::new(),
                });
            }
        }
    }
    None
}

pub(super) fn static_fronted(w: &str) -> &'static str {
    FRONTED.iter().find(|f| **f == w).copied().unwrap_or("not only")
}

/// "how much", "how long", "how many", "how often", "what time", "what kind of": the second word.
pub(super) fn is_degree(a: &str, b: &str) -> bool {
    is_degree_word(a) && is_degree_word(b)
}

pub(super) fn is_degree_word(w: &str) -> bool {
    matches!(w, "much" | "many" | "long" | "far" | "often" | "old" | "time" | "kind" | "big" | "soon" | "late" | "money")
        || analyse(w).iter().any(|a| matches!(a.cat, Cat::Noun))
}

/// A group with the subject before it, or with none: after a relative word, after a coordinator, as a
/// command, or as the main verb that follows a clause which is its subject.
pub(super) fn plain_at(c: &Ctx, i: usize, prev_end: usize, groups: &[Group]) -> Option<Group> {
    if c.is_adv(i) || i < prev_end || !c.verbish[i] {
        return None;
    }
    let n = c.n();
    let mut best: Option<(usize, Vec<VerbReading>)> = None;
    let mut run = i;
    while run < n && run < i + 8 && c.verbish[run] {
        run += 1;
    }
    for j in (i + 1..=run).rev() {
        if c.is_adv(j - 1) {
            continue;
        }
        let r = c.verb_readings(i, j);
        if !r.is_empty() {
            best = Some((j, r));
            break;
        }
    }
    let (hi, readings) = best?;
    let statement: Vec<VerbReading> = readings.iter().filter(|r| r.form == Form::Statement).cloned().collect();
    let command: Vec<VerbReading> = readings.iter().filter(|r| r.form == Form::Command).cloned().collect();
    // The end of what lies before the group, past the adverbs.
    let mut e = i;
    while e > prev_end && c.is_adv(e - 1) {
        e -= 1;
    }
    let make = |subject: Option<Range<usize>>, readings: Vec<VerbReading>, form: ClauseForm, subjectless: bool| {
        Some(Group { lead: None, lo: i, hi, subject, readings, form, inversion: None, subjectless, guessed: false, stem: String::new() })
    };
    // A subject: the longest noun group right before.
    if !statement.is_empty() && e > prev_end && !c.brk[e.min(n - 1)] || (e == i && e > prev_end && !c.brk[i]) {
        let mut found: Option<usize> = None;
        for k in prev_end..e {
            if (k + 1..e).any(|x| c.brk[x]) {
                continue;
            }
            if c.subject_np(k, e) {
                found = Some(k);
                break;
            }
        }
        if let Some(mut k) = found {
            if !statement.is_empty() {
                // "the smith and the baker work": a coordinated subject at the start of the line.
                if groups.is_empty() && k >= 2 && matches!(c.lc[k - 1].as_str(), "and" | "or") && !c.brk[k - 1] {
                    if let Some(k2) = (prev_end..k - 1).find(|x| c.subject_np(*x, k - 1)) {
                        k = k2;
                    }
                }
                return make(Some(k..e), statement, ClauseForm::Statement, false);
            }
        }
    }
    if statement.is_empty() && command.is_empty() {
        return None;
    }
    // No subject. After a relative word or "that": the word is the subject.
    let prev = if e > prev_end && e >= 1 && !c.brk[e.min(n - 1)] { Some(c.lc[e - 1].as_str()) } else { None };
    if !statement.is_empty() {
        if let Some(p) = prev {
            let question = c.mark == Some('?') && e >= 1 && c.initial(e - 1) && e == i && WH_WORDS.contains(&p);
            if !question
                && (matches!(p, "who" | "which" | "that" | "whom")
                    || (matches!(p, "what" | "where" | "when") && e == prev_end + 1 && !groups.is_empty()))
            {
                return make(None, statement, ClauseForm::Statement, true);
            }
            // After a coordinator: the subject of the clause before it ("I went and bought bread").
            if matches!(p, "and" | "but" | "or" | "so") && !groups.is_empty() {
                return make(None, statement, ClauseForm::Statement, true);
            }
        }
        // A wh-question about the subject: "who sold you bread".
        if e >= 1 && e > prev_end && c.initial(e - 1) && WH_WORDS.contains(&c.lc[e - 1].as_str()) && e == i {
            let w = WH_WORDS.iter().find(|w| **w == c.lc[e - 1]).copied().unwrap_or("who");
            if c.mark == Some('?') {
                return Some(Group {
                    lead: Some(e - 1),
                    lo: i,
                    hi,
                    subject: None,
                    readings: statement,
                    form: ClauseForm::Wh(w),
                    inversion: None,
                    subjectless: true,
                    guessed: false,
                    stem: String::new(),
                });
            }
        }
    }
    // A command: at the start of a clause, and no subject and group follow.
    if !command.is_empty() && c.initial(e) && e == i {
        let subject_first = (i + 1..=(i + 6).min(n)).any(|m| c.subject_np(i, m) && statement_group_from(c, m));
        if !subject_first {
            return make(None, command, ClauseForm::Command, true);
        }
    }
    // The main verb after a clause that opens the line and has no verb of its own: "What I need is".
    if !statement.is_empty() && groups.len() == 1 && opens_with_front_marker(c, &groups[0]) && e == prev_end {
        return make(None, statement, ClauseForm::Statement, true);
    }
    // The main verb after a relative clause with the line's first noun group as its subject.
    if !statement.is_empty() && groups.len() == 1 && groups[0].subjectless && opens_with_front_marker(c, &groups[0]) {
        return make(None, statement, ClauseForm::Statement, true);
    }
    None
}

/// Whether a clause starts the line with a "that", "whether" or question-word marker, or has a
/// relative word after the line's first noun group.
pub(super) fn opens_with_front_marker(c: &Ctx, g: &Group) -> bool {
    let start = g.start();
    c.markers(0, start + 1).iter().any(|f| matches!(f.marker, Marker::That | Marker::Whether | Marker::Wh(_)))
}
