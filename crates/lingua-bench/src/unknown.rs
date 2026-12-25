//! Counting the unknown tokens of the development corpus, and their report.

use super::*;

/// The counts of unknown tokens over a corpus. A token is a run of letters, digits and apostrophes
/// (punctuation is not counted). It is unknown when the reader marks its span unknown or class-only.
/// Names are known: a capitalised word that does not start a sentence is a name of the world, as
/// `english::read` takes it (see [`is_name`]). Numbers are known to the reader. Neither is unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownCount {
    /// Tokens of all lines.
    pub tokens: usize,
    /// Tokens the reader does not understand: the unknown spans and the class-only spans.
    pub unknown: usize,
    /// Of `unknown`, the tokens known only by their class (the general table, read as a guess).
    pub class_only: usize,
    /// Each unknown word once, most frequent first (ties alphabetical).
    pub words: Vec<UnknownWord>,
}

/// One unknown word: its count, how many of them are class-only, and the first line it is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownWord {
    pub word: String,
    pub count: usize,
    pub class_only: usize,
    pub id: String,
    pub example: String,
}

impl UnknownCount {
    /// Unknown tokens per mille, rounded down: `unknown * 1000 / tokens`, 0 with no tokens.
    pub fn per_mille(&self) -> usize {
        per_mille(self.unknown, self.tokens)
    }
}

/// `part * 1000 / whole` in whole numbers, 0 when `whole` is 0.
pub fn per_mille(part: usize, whole: usize) -> usize {
    (part * 1000).checked_div(whole).unwrap_or(0)
}

/// Counts the unknown tokens of `lines` (id, text) as the reader analyses each line.
pub fn count_unknown(lines: &[(String, String)], cx: &LanguageContext) -> UnknownCount {
    let mut tokens = 0;
    let (mut unknown, mut class_only) = (0, 0);
    let mut by_word: BTreeMap<String, UnknownWord> = BTreeMap::new();
    let judged = par::map(lines, |(_, text)| judge(text, cx));
    for ((id, text), spans) in lines.iter().zip(judged) {
        for (s, e, is_unknown, is_class) in spans {
            tokens += 1;
            if !is_unknown && !is_class {
                continue;
            }
            unknown += 1;
            let word = text[s..e].to_lowercase();
            let entry = by_word.entry(word.clone()).or_insert_with(|| UnknownWord {
                word,
                count: 0,
                class_only: 0,
                id: id.clone(),
                example: text.clone(),
            });
            entry.count += 1;
            if is_class {
                entry.class_only += 1;
                class_only += 1;
            }
        }
    }
    let mut words: Vec<UnknownWord> = by_word.into_values().collect();
    words.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.word.cmp(&b.word)));
    UnknownCount { tokens, unknown, class_only, words }
}

/// Every token of a line: its span and whether it is unknown or class-only. A name is neither.
fn judge(text: &str, cx: &LanguageContext) -> Vec<(usize, usize, bool, bool)> {
    let analysis = Engine.analyze(text, cx);
    token_spans(text)
        .into_iter()
        .map(|(s, e)| {
            let (is_unknown, is_class) = if is_name(text, s, e) {
                (false, false)
            } else if capital_word(text, s, e) {
                // Sentence-initial: the reader would take it as a name, so it is judged as lower case.
                seen(&Engine.analyze(&lower_at(text, s), cx), s, e)
            } else {
                seen(&analysis, s, e)
            };
            (s, e, is_unknown, is_class)
        })
        .collect()
}

/// Whether the token at `s..e` is a name of the world: a capitalised word that does not start a
/// sentence. The reader marks such a word a name, but a construction's reading can still give it as
/// unknown ("My name is Anna").
pub fn is_name(text: &str, s: usize, e: usize) -> bool {
    capital_word(text, s, e) && !starts_sentence(text, s)
}

/// Whether the token at `s..e` is capitalised, and is not the pronoun "I".
fn capital_word(text: &str, s: usize, e: usize) -> bool {
    let word = &text[s..e];
    let capital = word.chars().next().is_some_and(char::is_uppercase);
    let pronoun = word == "I" || word.starts_with("I'") || word.starts_with("I\u{2019}");
    capital && !pronoun
}

/// Whether a token at `s` starts a sentence: nothing, or `.`, `!` or `?`, comes before it.
fn starts_sentence(text: &str, s: usize) -> bool {
    text[..s].trim_end().chars().last().is_none_or(|c| matches!(c, '.' | '!' | '?'))
}

/// The line with the first letter of the token at `s` in lower case.
fn lower_at(text: &str, s: usize) -> String {
    let first = text[s..].chars().next().unwrap_or(' ');
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..s]);
    out.extend(first.to_lowercase());
    out.push_str(&text[s + first.len_utf8()..]);
    out
}

/// Whether the token at `s..e` is unknown, and whether it is class-only, by the reader's spans.
fn seen(analysis: &Analysis, s: usize, e: usize) -> (bool, bool) {
    let hit = |spans: &[(usize, usize)]| spans.iter().any(|&(a, b)| a < e && s < b);
    let unknown = hit(&analysis.unknown);
    (unknown, !unknown && hit(&analysis.class_only))
}

/// The byte spans of the tokens of a text: runs of letters, digits and apostrophes, with the
/// apostrophes at their ends set aside.
fn token_spans(text: &str) -> Vec<(usize, usize)> {
    let is_apos = |c: char| c == '\'' || c == '\u{2019}';
    let mut runs = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        match (c.is_alphanumeric() || is_apos(c), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                runs.push((s, i));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        runs.push((s, text.len()));
    }
    runs.into_iter()
        .filter_map(|(s, e)| {
            let run = &text[s..e];
            let lead = run.len() - run.trim_start_matches(is_apos).len();
            let core = run.trim_matches(is_apos);
            (!core.is_empty()).then_some((s + lead, s + lead + core.len()))
        })
        .collect()
}

/// The report of the unknown tokens: a header, one line per unknown word (count, word, the first
/// line it is in), and a summary whose per mille figure is the counts' own.
pub fn unknown_report(count: &UnknownCount, lines: usize) -> String {
    let mut out = vec![
        format!("# unknown tokens of the development corpus ({DEV_CORPUS}, {lines} lines, D001 to D{lines:03})"),
        "# a token is unknown when the reader marks it unknown or class-only; a capitalised word inside a sentence is a name (known); one that starts a sentence is judged in lower case; numbers and punctuation are not counted".to_string(),
        "# count | word | first line it is unknown in".to_string(),
    ];
    for w in &count.words {
        let tag = match (w.class_only, w.count - w.class_only) {
            (0, _) => "",
            (_, 0) => " [class-only]",
            _ => " [partly class-only]",
        };
        out.push(format!("{:>4} | {}{tag} | {} \"{}\"", w.count, w.word, w.id, w.example));
    }
    let pm = count.per_mille();
    let verdict = if pm < UNKNOWN_LIMIT_PER_MILLE { "yes" } else { "no" };
    out.push(format!(
        "tokens {} | unknown {} (class-only {}) | {} per mille ({}.{} percent) | under 2 percent: {verdict}",
        count.tokens,
        count.unknown,
        count.class_only,
        pm,
        pm / 10,
        pm % 10
    ));
    join(&out)
}
