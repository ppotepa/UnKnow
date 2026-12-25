//! The table of words of talk: `languages/en/discourse/peel.ron` read into its rows, with the courtesies and the addresses
//! (docs/lingua.md 22.18). A child of [`super`], so that the layer's file stays under the line limit; `peel.rs` reads the rows.

use std::sync::OnceLock;

use super::{is_apostrophe, Courtesy, Kind, Place, Sort, DATA, NO_ADDRESS_AFTER};

pub(super) struct Row {
    pub(super) kind: Kind,
    /// The sort written before the row in the file.
    pub(super) sort: Sort,
    pub(super) words: Vec<String>,
    pub(super) question: bool,
    pub(super) comma: bool,
    pub(super) comma_or_question: bool,
    pub(super) not_past: bool,
    pub(super) after_wh: bool,
    pub(super) free: bool,
    pub(super) not_before: Vec<String>,
    pub(super) not_after: Vec<String>,
    pub(super) grade: Option<u8>,
    /// A row of `[soft]` that is said at the end of a line.
    pub(super) last: bool,
}

/// The file: what this layer takes off, the longest first within the order of the file, and the courtesies in their order.
pub(super) struct Lists {
    pub(super) rows: Vec<Row>,
    pub(super) soft: Vec<Courtesy>,
    /// The openers that only name a topic ("as for"), as their words.
    topics: Vec<Vec<String>>,
}

fn file() -> &'static Lists {
    static L: OnceLock<Lists> = OnceLock::new();
    L.get_or_init(|| parse(DATA))
}

pub(super) fn rows() -> &'static [Row] {
    &file().rows
}

/// The wordings of courtesy, in the order of the file.
pub fn courtesies() -> &'static [Courtesy] {
    &file().soft
}

/// Whether a word that ends a sentence is who it is said to ("..., mate") and no part of it, by the list of addresses: for the
/// reader of one sentence, which also reads parts of lines this layer never sees. `before` is the word in front of it.
pub fn addresses(word: &str, before: &str, comma: bool) -> bool {
    let fits = |r: &Row| r.kind == Kind::Address && matches!(r.words.as_slice(), [w] if w == word);
    rows().iter().any(|r| fits(r) && (comma || (r.free && !NO_ADDRESS_AFTER.contains(&before) && !before.contains(is_apostrophe))))
}

/// Whether some row, or some opener of a topic, is this one word.
pub(super) fn one_word(word: &str) -> bool {
    let alone = |words: &[String]| matches!(words, [w] if w == word);
    rows().iter().any(|r| alone(&r.words)) || file().topics.iter().any(|words| alone(words))
}

/// The sort written before a row's bar ("filler | so ! long far"), and the row after it.
fn sort_of(line: &str) -> (Sort, &str) {
    let Some((sort, row)) = line.split_once('|') else { panic!("peel.txt: row `{line}` without a sort") };
    let sort = match sort.trim() {
        "filler" => Sort::Filler,
        "hedge" => Sort::Hedge,
        "focus" => Sort::Focus,
        "time" => Sort::Time,
        "place" => Sort::Place,
        other => panic!("peel.txt: sort `{other}` in `{line}`"),
    };
    (sort, row.trim())
}

fn parse(src: &str) -> Lists {
    let mut out: Vec<Row> = Vec::new();
    let mut soft: Vec<Courtesy> = Vec::new();
    let mut kind = None;
    let mut topics: Vec<Vec<String>> = Vec::new();
    let mut topic = false;
    for raw in src.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(h) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            topic = h == "topic";
            if topic {
                continue;
            }
            kind = Some(match h {
                "open" => Kind::Open,
                "greet" => Kind::Greet,
                "address" => Kind::Address,
                "tail" => Kind::Tail,
                "again" => Kind::Again,
                "tag" => Kind::Tag,
                "middle" => Kind::Middle,
                "often" => Kind::Often,
                "soft" => Kind::Soft,
                other => panic!("peel.txt: section `{other}`"),
            });
            continue;
        }
        if topic {
            topics.push(sort_of(line).1.split_whitespace().map(str::to_string).collect());
            continue;
        }
        let kind = kind.unwrap_or_else(|| panic!("peel.txt: row `{line}` before a section"));
        let (sort, line) = sort_of(line);
        let mut row = Row {
            kind, sort, words: Vec::new(), question: false, comma: false, comma_or_question: false, not_past: false, after_wh: false, free: false,
            not_before: Vec::new(), not_after: Vec::new(), grade: None, last: false,
        };
        let (mut place, mut before_wh) = (None, false);
        // which list a plain word goes to: the wording, the words it may not stand before, or after, or the grade
        let mut into = ' ';
        for w in line.split_whitespace() {
            match w {
                "!" | "<" | "=" => into = w.chars().next().unwrap_or(' '),
                "~q" => row.question = true,
                "~c" => row.comma = true,
                "~p" => row.comma_or_question = true,
                "~now" => row.not_past = true,
                "~wh" => row.after_wh = true,
                "~free" => row.free = true,
                "~start" => place = Some(Place::Start),
                "~any" => place = Some(Place::Any),
                "~end" => place = Some(Place::End),
                "~ask" => before_wh = true,
                _ if w.starts_with('~') => panic!("peel.txt: condition `{w}` in `{line}`"),
                _ => match into {
                    '!' => row.not_before.push(w.to_string()),
                    '<' => row.not_after.push(w.to_string()),
                    '=' => row.grade = Some(w.parse().unwrap_or_else(|_| panic!("peel.txt: grade in `{line}`"))),
                    _ => row.words.push(w.to_string()),
                },
            }
        }
        assert!(!row.words.is_empty() && (kind == Kind::Often) == row.grade.is_some(), "peel.txt: row `{line}`");
        assert!((kind == Kind::Soft) == place.is_some(), "peel.txt: place in `{line}`");
        if let Some(place) = place {
            soft.push(Courtesy { words: row.words.join(" "), place, before_wh });
            // A word said at any place is left to the reader of classes. The others come off as noise does: before a
            // question or a comma, and at the end after a comma ("Who says thanks?").
            if place == Place::Any {
                continue;
            }
            row.last = place == Place::End;
            row.comma = row.last;
            row.comma_or_question = !row.last;
        }
        out.push(row);
    }
    out.sort_by_key(|r| std::cmp::Reverse(r.words.len()));
    topics.sort_by_key(|words| std::cmp::Reverse(words.len()));
    Lists { rows: out, soft, topics }
}

/// A line that names a topic and then goes on ("As for the mill, who owns it?"): the thing named, and where the rest starts.
pub(crate) fn topic_opener(text: &str) -> Option<(&str, usize)> {
    let cut = text.find([',', ':', ';', '\u{2013}', '\u{2014}'])?;
    let after = &text[cut..];
    let rest = cut + after.len() - after.trim_start_matches(|c: char| !c.is_alphanumeric()).len();
    if rest >= text.len() {
        return None;
    }
    let head = text[..cut].trim_start();
    file().topics.iter().find_map(|opener| {
        let thing = opener.iter().try_fold(head, |tail, word| {
            let after = tail.get(word.len()..)?;
            (tail[..word.len()].eq_ignore_ascii_case(word) && after.starts_with(char::is_whitespace)).then(|| after.trim_start())
        })?;
        (!thing.is_empty() && thing.split_whitespace().count() <= 4).then_some((thing, rest))
    })
}

/// Whether the file has this wording, whatever its conditions (for the tests that keep the lists of the readers in step).
#[cfg(test)]
pub(crate) fn lists(wording: &str) -> bool {
    let ws: Vec<&str> = wording.split_whitespace().collect();
    rows().iter().any(|r| r.words.iter().map(String::as_str).eq(ws.iter().copied()))
}
