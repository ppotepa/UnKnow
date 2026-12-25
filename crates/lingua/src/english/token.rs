//! Tokens: Unicode-safe, with contractions expanded and cues set apart.
//! Every token keeps the byte span of the text it came from.

use std::cell::RefCell;

use super::Cue;
use crate::kept::{kept, Store};

/// What a token is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TK {
    Word,
    Num(u32),
    Punct(char),
    Cue(Cue),
}

/// One token. A contraction gives several tokens with the same span.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Tok {
    /// Lower case, apostrophes normalised.
    pub t: String,
    /// The word as written (for names).
    pub orig: String,
    pub s: usize,
    pub e: usize,
    pub cap: bool,
    pub k: TK,
}

const EMOTICONS: [(&str, Cue); 13] = [
    (":-)", Cue::Smile),
    (":)", Cue::Smile),
    (":-D", Cue::Laugh),
    (":D", Cue::Laugh),
    (";-)", Cue::Wink),
    (";)", Cue::Wink),
    (":-(", Cue::Frown),
    (":(", Cue::Frown),
    (":'(", Cue::Tears),
    (":P", Cue::Laugh),
    (":p", Cue::Laugh),
    ("<3", Cue::Heart),
    (":/", Cue::Shrug),
];

/// The cue of a pictograph, by its first scalar.
pub fn cue_of(c: char) -> Cue {
    match c {
        '\u{1F642}' | '\u{1F60A}' | '\u{263A}' | '\u{1F600}' | '\u{1F603}' | '\u{1F604}' | '\u{1F601}' => Cue::Smile,
        '\u{1F602}' | '\u{1F923}' | '\u{1F606}' | '\u{1F61B}' => Cue::Laugh,
        '\u{1F641}' | '\u{2639}' | '\u{1F61E}' | '\u{1F61F}' | '\u{1F620}' | '\u{1F614}' => Cue::Frown,
        '\u{1F609}' => Cue::Wink,
        '\u{2764}' | '\u{1F495}' | '\u{1F496}' | '\u{1F497}' | '\u{1F60D}' | '\u{1F970}' => Cue::Heart,
        '\u{1F44B}' => Cue::Wave,
        '\u{1F622}' | '\u{1F62D}' | '\u{1F625}' => Cue::Tears,
        '\u{1F937}' => Cue::Shrug,
        c => Cue::Other(c),
    }
}

fn is_modifier(c: char) -> bool {
    matches!(c, '\u{FE0F}' | '\u{FE0E}' | '\u{20E3}' | '\u{1F3FB}'..='\u{1F3FF}' | '\u{E0020}'..='\u{E007F}')
}

fn ends_token(c: Option<char>) -> bool {
    c.is_none_or(|c| !c.is_alphanumeric())
}

thread_local! {
    /// The words of the last lines asked about: a reading cuts the same line into words at every step.
    static CUT: RefCell<Store<String, Vec<Tok>>> = const { RefCell::new(Store::new(1024)) };
}

/// Splits text into tokens.
pub fn tokenize(text: &str) -> Vec<Tok> {
    // made of the text and the word lists alone, so the text is the whole key
    kept(&CUT, &text.to_string(), || cut(text))
}

fn cut(text: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut it = text.char_indices().peekable();
    let mut prev: Option<char> = None;
    while let Some((i, c)) = it.next() {
        if c.is_whitespace() {
            prev = Some(c);
            continue;
        }
        let rest = &text[i..];
        // Emoticons, only when set apart from letters.
        if matches!(c, ':' | ';' | '<') && prev.is_none_or(|p| !p.is_alphanumeric()) {
            if let Some((pat, cue)) = EMOTICONS.iter().find(|(p, _)| rest.starts_with(p)) {
                if ends_token(rest[pat.len()..].chars().next()) {
                    let end = i + pat.len();
                    out.push(Tok { t: (*pat).to_string(), orig: (*pat).to_string(), s: i, e: end, cap: false, k: TK::Cue(*cue) });
                    while it.peek().is_some_and(|(j, _)| *j < end) {
                        it.next();
                    }
                    prev = Some(')');
                    continue;
                }
            }
        }
        if c.is_alphanumeric() {
            let mut end = i + c.len_utf8();
            while let Some(&(j, d)) = it.peek() {
                let next = text[j + d.len_utf8()..].chars().next();
                let inner_mark = matches!(d, '\'' | '\u{2019}' | '-' | '.') && next.is_some_and(|n| n.is_alphanumeric());
                let dot_ok = d != '.' || (prev_is_digit(text, j) && next.is_some_and(|n| n.is_ascii_digit()));
                if d.is_alphanumeric() || (inner_mark && dot_ok) {
                    end = j + d.len_utf8();
                    it.next();
                } else {
                    break;
                }
            }
            push_word(&mut out, &text[i..end], i, end);
            prev = text[i..end].chars().last();
            continue;
        }
        if c.is_ascii_punctuation() {
            if !matches!(c, '"' | '\'' | '(' | ')' | '[' | ']' | '{' | '}' | '*' | '_' | '`') {
                out.push(Tok { t: c.to_string(), orig: c.to_string(), s: i, e: i + 1, cap: false, k: TK::Punct(c) });
            }
            prev = Some(c);
            continue;
        }
        // Non-ASCII punctuation and spacing.
        match c {
            '\u{2026}' => {
                out.push(Tok { t: ".".into(), orig: ".".into(), s: i, e: i + c.len_utf8(), cap: false, k: TK::Punct('.') });
                prev = Some('.');
                continue;
            }
            '\u{2014}' | '\u{2013}' => {
                out.push(Tok { t: ",".into(), orig: ",".into(), s: i, e: i + c.len_utf8(), cap: false, k: TK::Punct(',') });
                prev = Some(',');
                continue;
            }
            '\u{2018}'..='\u{201F}' | '\u{00AB}' | '\u{00BB}' | '\u{00A1}' | '\u{00BF}' | '\u{200B}'..='\u{200F}'
            | '\u{FE0F}' | '\u{3000}' => {
                prev = Some(c);
                continue;
            }
            _ => {}
        }
        // A pictograph, with its modifiers and joined parts.
        let mut end = i + c.len_utf8();
        let mut joined = false;
        while let Some(&(j, d)) = it.peek() {
            if is_modifier(d) || (joined && !d.is_whitespace()) {
                end = j + d.len_utf8();
                joined = false;
                it.next();
            } else if d == '\u{200D}' {
                end = j + d.len_utf8();
                joined = true;
                it.next();
            } else if is_regional(c) && is_regional(d) && end == i + c.len_utf8() {
                end = j + d.len_utf8();
                it.next();
            } else {
                break;
            }
        }
        out.push(Tok { t: text[i..end].to_string(), orig: text[i..end].to_string(), s: i, e: end, cap: false, k: TK::Cue(cue_of(c)) });
        prev = Some(c);
    }
    settle_contractions(text, &mut out);
    settle_my_names(&mut out);
    join_units(&mut out);
    out
}

/// "my names" is "my name's": the typed "names" after "my" is the word "name" and the verb "is" (H8). A
/// following "is" or "are" is kept as it is ("my names is anna" reads as "my name is anna").
fn settle_my_names(out: &mut Vec<Tok>) {
    let mut i = 1;
    while i < out.len() {
        if out[i - 1].t == "my" && out[i].t == "names" && out[i].k == TK::Word {
            out[i].t = "name".into();
            out[i].orig = "name".into();
            if !out.get(i + 1).is_some_and(|n| matches!(n.t.as_str(), "is" | "are")) {
                let mut is = out[i].clone();
                is.t = "is".into();
                is.orig = "is".into();
                is.cap = false;
                out.insert(i + 1, is);
            }
        }
        i += 1;
    }
}

/// Joins the words of a line that spell a unit of two words (`lexicon::UNITS`, "notice board") into one
/// token: the unit is read before the words in it, so "board" alone stays what it was.
fn join_units(out: &mut Vec<Tok>) {
    let mut i = 0;
    while i + 1 < out.len() {
        let pair = (out[i].k == TK::Word && out[i + 1].k == TK::Word).then(|| format!("{} {}", out[i].t, out[i + 1].t));
        if let Some(p) = pair {
            // a unit is also read in its plural: "notice boards" is a unit, "notice board" and "s" is not
            if super::lexicon::UNITS.contains(&p.as_str()) {
                let next = out.remove(i + 1);
                let first = &mut out[i];
                first.orig = format!("{} {}", first.orig, next.orig);
                first.t = p;
                first.e = next.e;
            }
        }
        i += 1;
    }
}

fn is_regional(c: char) -> bool {
    ('\u{1F1E6}'..='\u{1F1FF}').contains(&c)
}

fn prev_is_digit(text: &str, j: usize) -> bool {
    text[..j].chars().last().is_some_and(|c| c.is_ascii_digit())
}

fn push_word(out: &mut Vec<Tok>, w: &str, s: usize, e: usize) {
    let cap = w.chars().next().is_some_and(char::is_uppercase);
    if w.chars().all(|c| c.is_ascii_digit()) {
        match w.parse::<u32>() {
            Ok(n) => out.push(Tok { t: w.to_string(), orig: w.to_string(), s, e, cap: false, k: TK::Num(n) }),
            Err(_) => out.push(Tok { t: w.to_string(), orig: w.to_string(), s, e, cap: false, k: TK::Word }),
        }
        return;
    }
    let lower: String = w.chars().flat_map(char::to_lowercase).collect::<String>().replace('\u{2019}', "'");
    let parts = match casual(&lower) {
        Some(p) => p,
        None => expand(&lower),
    };
    let split = parts.len() > 1;
    for (n, t) in parts.into_iter().enumerate() {
        // A lone "i" (also the "i" of "im") is written "I", the form the speaker means (H8).
        let orig = if t == "i" {
            "I".to_string()
        } else if split && n == 0 {
            w.chars().take(t.chars().count()).collect()
        } else if split {
            t.clone()
        } else {
            w.to_string()
        };
        out.push(Tok { t, orig, s, e, cap: cap && n == 0, k: TK::Word });
    }
}

/// "'s" and "'d" are two words each: "he's gone" is "he has gone" and "he's
/// here" is "he is here"; "I'd been" is "I had been" and "I'd like" is "I would
/// like". The next word decides; the text of the token shows which contraction it was.
fn settle_contractions(text: &str, out: &mut [Tok]) {
    const PARTICIPLES: [&str; 12] =
        word_list!(TOKEN_PARTICIPLES);
    for i in 0..out.len().saturating_sub(1) {
        let src = text.get(out[i].s..out[i].e).unwrap_or("").to_lowercase().replace('\u{2019}', "'");
        let next = out[i + 1].t.clone();
        let tail_s = src.ends_with("'s");
        let tail_d = src.ends_with("'d");
        if out[i].t == "is" && tail_s && PARTICIPLES.contains(&next.as_str()) && next != "just" {
            out[i].t = "has".into();
        } else if out[i].t == "'s" && tail_s {
            if PARTICIPLES.contains(&next.as_str()) && next != "just" {
                out[i].t = "has".into();
            } else if next.ends_with("ing") || matches!(next.as_str(), "not" | "very" | "so" | "too" | "ready" | "here" | "there") {
                out[i].t = "is".into();
            }
        } else if out[i].t == "would" && tail_d && (matches!(next.as_str(), "been" | "better" | "gone" | "done" | "seen" | "had") || is_participle(&next)) {
            out[i].t = "had".into();
        }
    }
}

/// A word that is a past participle and no base form ("eaten", "finished"), so that "I'd eaten" is "I had eaten" (packet 6L1).
fn is_participle(w: &str) -> bool {
    const IRREGULAR: [&str; 24] = word_list!(TOKEN_IRREGULAR);
    IRREGULAR.contains(&w) || (w.len() > 4 && w.ends_with("ed") && !matches!(w, "need" | "indeed" | "speed" | "seed"))
}

/// Casual spellings and short forms read as their full forms: a missing
/// apostrophe ("dont", "im", "whats"), "gonna", "wanna", and the chat
/// abbreviations. Only forms that are not words of their own are listed
/// ("ill", "well", "were" and "its" are left as they are).
fn casual(w: &str) -> Option<Vec<String>> {
    let v = |a: &[&str]| Some(a.iter().map(|s| (*s).to_string()).collect::<Vec<_>>());
    match w {
        "dont" => v(&["do", "not"]),
        "doesnt" => v(&["does", "not"]),
        "didnt" => v(&["did", "not"]),
        "cant" => v(&["can", "not"]),
        "wont" => v(&["will", "not"]),
        "isnt" => v(&["is", "not"]),
        "arent" => v(&["are", "not"]),
        "wasnt" => v(&["was", "not"]),
        "werent" => v(&["were", "not"]),
        "havent" => v(&["have", "not"]),
        "hasnt" => v(&["has", "not"]),
        "hadnt" => v(&["had", "not"]),
        "shouldnt" => v(&["should", "not"]),
        "wouldnt" => v(&["would", "not"]),
        "couldnt" => v(&["could", "not"]),
        "mustnt" => v(&["must", "not"]),
        "im" => v(&["i", "am"]),
        "ive" => v(&["i", "have"]),
        "id" => v(&["i", "would"]),
        "youre" => v(&["you", "are"]),
        "youve" => v(&["you", "have"]),
        "youll" => v(&["you", "will"]),
        "theyre" => v(&["they", "are"]),
        "theyve" => v(&["they", "have"]),
        "weve" => v(&["we", "have"]),
        "thats" => v(&["that", "is"]),
        "whats" => v(&["what", "is"]),
        "hows" => v(&["how", "is"]),
        "wheres" => v(&["where", "is"]),
        "whos" => v(&["who", "is"]),
        "heres" => v(&["here", "is"]),
        "theres" => v(&["there", "is"]),
        "itll" => v(&["it", "will"]),
        "gonna" => v(&["going", "to"]),
        "wanna" => v(&["want", "to"]),
        "gotta" => v(&["have", "to"]),
        "dunno" => v(&["do", "not", "know"]),
        "u" => v(&["you"]),
        "ty" | "thx" | "thnx" => v(&["thanks"]),
        "rn" => v(&["right", "now"]),
        "tho" => v(&["although"]),
        "sry" | "soz" => v(&["sorry"]),
        "cya" | "seeya" => v(&["see", "you", "later"]),
        "yep" | "yup" | "yeah" => v(&["yes"]),
        "nah" => v(&["no"]),
        _ => None,
    }
}

/// Contractions into their parts.
fn expand(w: &str) -> Vec<String> {
    let v = |a: &[&str]| a.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    match w {
        "can't" | "cannot" => return v(&["can", "not"]),
        "won't" => return v(&["will", "not"]),
        "shan't" => return v(&["shall", "not"]),
        "let's" => return v(&["let", "us"]),
        "i'm" => return v(&["i", "am"]),
        "ain't" => return v(&["is", "not"]),
        _ => {}
    }
    if let Some(base) = w.strip_suffix("n't") {
        if !base.is_empty() {
            return v(&[base, "not"]);
        }
    }
    for (suffix, aux) in [("'re", "are"), ("'ll", "will"), ("'ve", "have"), ("'d", "would")] {
        if let Some(base) = w.strip_suffix(suffix) {
            if !base.is_empty() {
                return v(&[base, aux]);
            }
        }
    }
    if let Some(base) = w.strip_suffix("'s") {
        if base.is_empty() {
            return v(&["'s"]);
        }
        let is_form = matches!(base, "it" | "he" | "she" | "that" | "there" | "what" | "who" | "where" | "how" | "when" | "here" | "why");
        return if is_form { v(&[base, "is"]) } else { v(&[base, "'s"]) };
    }
    vec![w.to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        tokenize(text).into_iter().map(|t| t.t).collect()
    }

    #[test]
    fn short_forms_read_as_their_full_words() {
        assert_eq!(words("im u"), ["i", "am", "you"]);
        assert_eq!(words("my names anna"), ["my", "name", "is", "anna"]);
        assert_eq!(words("my names is anna"), ["my", "name", "is", "anna"]);
        assert_eq!(words("my name is anna"), ["my", "name", "is", "anna"]);
    }

    #[test]
    fn a_lone_i_is_written_capital_i() {
        let toks = tokenize("i am here");
        assert_eq!(toks[0].orig, "I");
        assert!(!toks[0].cap);
        assert_eq!(tokenize("im here")[0].orig, "I");
    }
}
