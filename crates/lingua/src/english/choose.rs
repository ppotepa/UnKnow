//! A small model in its first use (packet 8L1, OD8, docs/FOUNDATION.md section 4 entries 47 to 50):
//! it chooses among the composer's variants of one message. Nothing else.
//!
//! **The use.** `realize::dress` finds the sentences that mean what the plain wording means and that
//! the reader reads back as the same message (the gate). The rules then take one by the speaker's
//! phrase number. With the switch on, this module takes the one the model prefers instead, still by
//! the phrase number among the model's better half so that speakers differ. The model reads a line
//! only as its function words and its shape (content words become `_`), so it cannot bring a word of
//! its own into the town: it can only pick a line the composer and the reader already agreed on.
//!
//! **The gate again.** The candidates are the plain wording and the gated variants. [`pick`] tries
//! them best first and takes the first that the caller's `reads` check passes; if none does, or if the
//! weights are missing, it returns the rules' wording. So every line it chooses reads back as the same
//! message (or is the rules' own line).
//!
//! **The model.** Hashed features of the masked line (words, word pairs, the end mark, the length) into
//! [`BUCKETS`] buckets; each bucket has [`HIDDEN`] weights; the sum is clamped to `0..=CAP` (a rectifier);
//! the score is a dot product with the output weights. All `i16` and `i32`/`i64` integers, no floats, no
//! hash map, no outside crate. Training is [`train`]: pairwise hinge updates in integers, from lines people
//! typed against lines the composer said; the same input and seed give the same weights. The weights are
//! the text file `crates/lingua/data/choose.weights`, read at compile time.
//!
//! **The switch.** Off by default: [`is_on`] is false unless [`set_on`] was called (the headless option
//! `--lingua-choose`) or a test is inside [`with_on`]. Off, `dress` runs exactly the rules' code.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;

/// Hash buckets of features.
pub const BUCKETS: usize = 256;
/// Hidden units.
pub const HIDDEN: usize = 8;
/// The cap of a hidden unit (fixed point, 256 is one).
const CAP: i32 = 4096;
/// Weight bound.
const LIMIT: i32 = 4000;

static ON: AtomicBool = AtomicBool::new(false);
thread_local! {
    static SCOPED: Cell<bool> = const { Cell::new(false) };
}
thread_local! {
    static LOCAL_CALLS: Cell<u64> = const { Cell::new(0) };
}
static CALLS: AtomicU64 = AtomicU64::new(0);
static CHANGED: AtomicU64 = AtomicU64::new(0);
static FELL_BACK: AtomicU64 = AtomicU64::new(0);

/// Turns the switch on or off for the whole process (the headless option does this once).
pub fn set_on(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

/// Whether the model chooses.
pub fn is_on() -> bool {
    ON.load(Ordering::Relaxed) || SCOPED.with(Cell::get)
}

/// Runs `f` with the switch on for this thread only (for tests).
pub fn with_on<T>(f: impl FnOnce() -> T) -> T {
    let before = SCOPED.with(|c| c.replace(true));
    let out = f();
    SCOPED.with(|c| c.set(before));
    out
}

/// How many times the model was asked on this thread (for tests: zero means the switch kept it out).
pub fn local_calls() -> u64 {
    LOCAL_CALLS.with(Cell::get)
}

/// What the choosing did so far: (choices made, choices that differ from the rules' wording, choices
/// that fell back to the rules' wording because the weights or the gate refused). Counters only; they
/// feed nothing back.
pub fn stats() -> (u64, u64, u64) {
    (CALLS.load(Ordering::Relaxed), CHANGED.load(Ordering::Relaxed), FELL_BACK.load(Ordering::Relaxed))
}

/// The function words the model sees; every other word is `_`.
const KEEP: &[&str] = &[
    "a", "about", "after", "again", "all", "am", "an", "and", "any", "are", "as", "at", "be", "because", "been", "but", "by", "can", "could", "did", "do", "does",
    "don't", "for", "from", "get", "had", "has", "have", "he", "her", "here", "him", "his", "how", "i", "i'd", "i'll", "i'm", "i've", "if", "in", "indeed", "is", "it",
    "it's", "just", "know", "like", "me", "must", "my", "need", "no", "not", "now", "of", "on", "one", "or", "our", "out", "please", "really", "say", "she", "short",
    "so", "some", "someone", "that", "the", "their", "them", "there", "they", "this", "to", "told", "us", "use", "want", "was", "we", "well", "were", "what", "when",
    "where", "which", "who", "will", "wish", "with", "would", "you", "your", "heard", "holding", "keeps", "has", "good", "nice", "fine",
];

/// The tokens of a line as the model reads them: lower case; a word kept or `_`; the marks `.` `?` `!` `,`
/// as tokens of their own.
fn tokens(line: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut Vec<String>| {
        if !word.is_empty() {
            let w = word.to_lowercase();
            out.push(if KEEP.contains(&w.as_str()) { w } else { "_".to_string() });
            word.clear();
        }
    };
    for ch in line.chars() {
        if ch.is_alphanumeric() || ch == '\'' || ch == '\u{2019}' {
            word.push(if ch == '\u{2019}' { '\'' } else { ch });
        } else {
            flush(&mut word, &mut out);
            if matches!(ch, '.' | '?' | '!' | ',') {
                out.push(ch.to_string());
            }
        }
    }
    flush(&mut word, &mut out);
    out
}

fn fnv(parts: &[&str]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for p in parts {
        for b in p.bytes() {
            h ^= u32::from(b);
            h = h.wrapping_mul(0x0100_0193);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// The feature buckets of a line, one entry per occurrence.
pub fn features(line: &str) -> Vec<usize> {
    let toks = tokens(line);
    let mut f: Vec<usize> = Vec::with_capacity(toks.len() * 2 + 1);
    let mut prev = "^";
    for t in &toks {
        f.push(fnv(&["u", t]) as usize % BUCKETS);
        f.push(fnv(&["b", prev, t]) as usize % BUCKETS);
        prev = t;
    }
    let n = toks.len().min(15).to_string();
    f.push(fnv(&["n", &n]) as usize % BUCKETS);
    f
}

/// The weights.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Model {
    /// `BUCKETS * HIDDEN` input weights, bucket-major (256 is one).
    pub e: Vec<i16>,
    /// `HIDDEN` biases.
    pub b: Vec<i16>,
    /// `HIDDEN` output weights.
    pub w: Vec<i16>,
}

impl Model {
    /// A model from a seed: small weights from a counter, so the same seed gives the same start.
    pub fn init(seed: u64) -> Model {
        let mut s = seed ^ 0x9e37_79b9_7f4a_7c15;
        let mut next = move |span: i64| -> i16 {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((s >> 33) as i64 % (2 * span + 1) - span) as i16
        };
        Model { e: (0..BUCKETS * HIDDEN).map(|_| next(24)).collect(), b: (0..HIDDEN).map(|_| next(8) + 16).collect(), w: (0..HIDDEN).map(|_| next(96)).collect() }
    }

    fn hidden(&self, f: &[usize]) -> ([i32; HIDDEN], [i32; HIDDEN]) {
        let mut raw = [0i32; HIDDEN];
        for j in 0..HIDDEN {
            raw[j] = i32::from(self.b[j]);
        }
        for &k in f {
            for j in 0..HIDDEN {
                raw[j] += i32::from(self.e[k * HIDDEN + j]);
            }
        }
        let mut h = [0i32; HIDDEN];
        for j in 0..HIDDEN {
            h[j] = raw[j].clamp(0, CAP);
        }
        (raw, h)
    }

    /// The score of a line: higher is liked more.
    pub fn score(&self, line: &str) -> i64 {
        let (_, h) = self.hidden(&features(line));
        let mut s: i64 = 0;
        for j in 0..HIDDEN {
            s += i64::from(self.w[j]) * i64::from(h[j]);
        }
        s >> 8
    }

    /// The text of the weights: a header, then `b`, `w` and the rows of `e`, then a checksum line.
    pub fn to_text(&self) -> String {
        let mut t = String::from("UKC 1\n");
        let row = |v: &[i16]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ");
        t.push_str(&format!("b {}\nw {}\n", row(&self.b), row(&self.w)));
        for k in 0..BUCKETS {
            t.push_str(&format!("e {}\n", row(&self.e[k * HIDDEN..(k + 1) * HIDDEN])));
        }
        t.push_str(&format!("sum {:016x}\n", self.checksum()));
        t
    }

    fn checksum(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for x in self.e.iter().chain(&self.b).chain(&self.w) {
            for byte in x.to_le_bytes() {
                h ^= u64::from(byte);
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        h
    }

    /// Reads the text of [`Model::to_text`]; `None` if it is not that, or the checksum is wrong.
    pub fn from_text(text: &str) -> Option<Model> {
        let mut lines = text.lines();
        if lines.next()? != "UKC 1" {
            return None;
        }
        let nums = |l: &str, tag: &str| -> Option<Vec<i16>> {
            let rest = l.strip_prefix(tag)?.strip_prefix(' ')?;
            let v: Vec<i16> = rest.split(' ').map(|x| x.parse().ok()).collect::<Option<_>>()?;
            (v.len() == HIDDEN).then_some(v)
        };
        let b = nums(lines.next()?, "b")?;
        let w = nums(lines.next()?, "w")?;
        let mut e = Vec::with_capacity(BUCKETS * HIDDEN);
        for _ in 0..BUCKETS {
            e.extend(nums(lines.next()?, "e")?);
        }
        let sum = lines.next()?.strip_prefix("sum ")?;
        let m = Model { e, b, w };
        (u64::from_str_radix(sum, 16).ok()? == m.checksum()).then_some(m)
    }
}

/// Trains by pairwise hinge steps: each pass walks the liked lines in order, each against the next
/// disliked line in order (cycling), and moves the weights when the liked one does not beat the other by
/// the margin. Integers only, no shuffling beyond that cycling; the same input and seed give the same
/// weights.
pub fn train(liked: &[String], disliked: &[String], seed: u64, epochs: u32) -> Model {
    let mut m = Model::init(seed);
    if liked.is_empty() || disliked.is_empty() {
        return m;
    }
    let pos: Vec<Vec<usize>> = liked.iter().map(|l| features(l)).collect();
    let neg: Vec<Vec<usize>> = disliked.iter().map(|l| features(l)).collect();
    const MARGIN: i64 = 512;
    let mut at = 0usize;
    for _ in 0..epochs {
        // One epoch: every disliked line once, against a liked line taken in order.
        for n in &neg {
            let p = &pos[at % pos.len()];
            at += 1;
            let (rp, hp) = m.hidden(p);
            let (rn, hn) = m.hidden(n);
            let (mut sp, mut sn) = (0i64, 0i64);
            for j in 0..HIDDEN {
                sp += i64::from(m.w[j]) * i64::from(hp[j]);
                sn += i64::from(m.w[j]) * i64::from(hn[j]);
            }
            if (sp - sn) >> 8 >= MARGIN {
                continue;
            }
            for j in 0..HIDDEN {
                let w = i32::from(m.w[j]);
                let dw = (hp[j] - hn[j]) >> 7;
                // Input side: a unit that was active moves its inputs by its output weight.
                let step = w >> 5;
                if rp[j] > 0 && rp[j] < CAP {
                    for &k in p {
                        m.e[k * HIDDEN + j] = clamp16(i32::from(m.e[k * HIDDEN + j]) + step);
                    }
                    m.b[j] = clamp16(i32::from(m.b[j]) + step);
                }
                if rn[j] > 0 && rn[j] < CAP {
                    for &k in n {
                        m.e[k * HIDDEN + j] = clamp16(i32::from(m.e[k * HIDDEN + j]) - step);
                    }
                    m.b[j] = clamp16(i32::from(m.b[j]) - step);
                }
                m.w[j] = clamp16(w + dw);
            }
        }
    }
    m
}

fn clamp16(x: i32) -> i16 {
    x.clamp(-LIMIT, LIMIT) as i16
}

/// The committed weights, read once.
fn model() -> Option<&'static Model> {
    static M: OnceLock<Option<Model>> = OnceLock::new();
    M.get_or_init(|| Model::from_text(include_str!("../../data/choose.weights")).filter(|m| m.w.iter().any(|&x| x != 0))).as_ref()
}

/// The choice among `alts` (the gated variants, none equal to `text`): the index into `alts` that the
/// rules would take is `rules`. Returns the line to say. `reads` is the gate: whether a line reads back
/// as `text` does. Candidates are `text` and the variants, best score first (ties by position); the
/// phrase number picks among the better half. A line that fails the gate is skipped; if none passes, or
/// there are no weights, the rules' line is returned.
pub fn pick(text: &str, alts: &[String], rules: usize, phrase: usize, reads: &dyn Fn(&str) -> bool) -> String {
    let default = alts[rules].clone();
    CALLS.fetch_add(1, Ordering::Relaxed);
    LOCAL_CALLS.with(|c| c.set(c.get() + 1));
    let Some(m) = model() else {
        FELL_BACK.fetch_add(1, Ordering::Relaxed);
        return default;
    };
    let mut ranked: Vec<(i64, usize, &str)> = Vec::with_capacity(alts.len() + 1);
    ranked.push((m.score(text), 0, text));
    for (i, a) in alts.iter().enumerate() {
        ranked.push((m.score(a), i + 1, a));
    }
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let half = ranked.len().div_ceil(2);
    let start = phrase.saturating_sub(1) % half;
    // From the picked place down the ranking, then from the top: the first line that passes the gate.
    for k in 0..ranked.len() {
        let line = ranked[(start + k) % ranked.len()].2;
        if reads(line) {
            if line != default {
                CHANGED.fetch_add(1, Ordering::Relaxed);
            }
            return line.to_string();
        }
    }
    FELL_BACK.fetch_add(1, Ordering::Relaxed);
    default
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn same_data_and_seed_give_the_same_weights() {
        let liked = lines(&["Could you bring me some bread, please?", "I'd like some water.", "Can you help me?"]);
        let disliked = lines(&["I need two loaves now.", "The helper does not start.", "Give me bread."]);
        let a = train(&liked, &disliked, 3, 5);
        let b = train(&liked, &disliked, 3, 5);
        assert_eq!(a.to_text(), b.to_text());
        assert_ne!(a, train(&liked, &disliked, 4, 5), "the seed matters");
    }

    #[test]
    fn training_separates_the_two_kinds() {
        let liked = lines(&["Could you bring me some bread, please?", "Could you help me, please?", "Would you give me some water, please?", "Could you show me the way, please?"]);
        let disliked = lines(&["I need two loaves now.", "Give me bread.", "Bring me bread.", "I need bread."]);
        let m = train(&liked, &disliked, 1, 40);
        for l in &liked {
            for d in &disliked {
                assert!(m.score(l) > m.score(d), "{l} / {d}");
            }
        }
    }

    #[test]
    fn text_round_trip_and_bad_text() {
        let m = Model::init(9);
        assert_eq!(Model::from_text(&m.to_text()), Some(m.clone()));
        let t = m.to_text().replacen("e ", "e 1 ", 1);
        assert_eq!(Model::from_text(&t), None);
        assert_eq!(Model::from_text(""), None);
    }

    #[test]
    fn off_by_default_and_scoped_on() {
        assert!(!is_on());
        with_on(|| assert!(is_on()));
        assert!(!is_on());
    }

    #[test]
    fn a_line_the_gate_refuses_is_never_chosen() {
        let alts = lines(&["Could you help me?", "Would you help me?", "Please help me."]);
        for phrase in 1..13 {
            let got = with_on(|| pick("Can you help me?", &alts, 0, phrase, &|l| l == "Would you help me?" || l == "Can you help me?"));
            assert!(got == "Would you help me?" || got == "Can you help me?" || got == alts[0], "{got}");
        }
        // Nothing passes: the rules' line.
        assert_eq!(pick("Can you help me?", &alts, 1, 3, &|_| false), "Would you help me?");
    }

    #[test]
    fn the_committed_weights_load() {
        assert!(model().is_some(), "crates/lingua/data/choose.weights is missing or damaged");
    }
}
