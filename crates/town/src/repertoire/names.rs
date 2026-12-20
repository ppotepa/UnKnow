//! The words a resident was taught, or made for itself, as kinds of known things (docs/lingua.md 22.16, B06C and B07A).
//!
//! Each word carries where it came from and how far it is grounded, and none of that is a licence:
//!
//! * a word taught (or taught again, by anyone) is **testimony**: the resident keeps who said it and when, and can say so
//!   ("I was told ..."). Repeating it grants no authority over goods and no productive use;
//! * a word is **said** only after it was met with its referent in front of the resident, or used in a grounded exchange
//!   (`Repertoire::meet`, `Repertoire::ground_name`); until then it is understood and never produced;
//! * two senses for one word are not merged by the later one: the word is **disputed**, read as neither sense, and the
//!   dispute lasts at most `DISPUTE_BUDGET` teachings, unless a clarification settles it (`Repertoire::settle`);
//! * two words for one sense are two entries; each keeps its own history;
//! * a word that is let go (the list is full, or a dispute ran out) is traced in `Repertoire::dropped`.
//!
//! Nothing here draws a random number or reads a clock; a word is stored lower case, in single spaces, made of letters.

use super::*;

/// How many conflicting teachings of one word are weighed before the word is let go.
pub const DISPUTE_BUDGET: u8 = 3;
/// How many dropped words are remembered for the trace.
pub const MAX_DROPPED: usize = 8;
/// How many distinct teachers of a word are remembered.
const MAX_TEACHERS: usize = 4;
/// The longest a name is, in characters and in words.
pub const MAX_NAME_CHARS: usize = 40;
pub const MAX_NAME_WORDS: usize = 4;
/// The most uses of a word that count.
pub const USES_CAP: u16 = 16;

/// A way a name is unfit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NameFault {
    Empty,
    /// Something other than letters, an apostrophe or a hyphen is in it.
    NotAName,
    TooLong,
    /// Another word has the same key (`word_key`): neither is let overwrite the other.
    Collides,
}

/// What a teaching did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Coin {
    /// The word is new here.
    New,
    /// The word was known with this very sense: the teacher is noted, nothing else changes.
    Again,
    /// The word was known with another sense: it is disputed now, and read as neither.
    Disputed,
    /// The dispute ran out its budget: the word is let go.
    Dropped,
    Refused(NameFault),
}

/// What a teaching says of a word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Teaching {
    /// The kind of thing the word was said to be a kind of.
    pub parent: Concept,
    /// Who taught it: the immediate teacher (the resident itself for a name it made).
    pub from: u32,
    pub day: u32,
    /// The entry of the graph of the world's concepts (`graph_view::entry_taught`), when there is one.
    pub entry: Option<u32>,
    /// The referent the word names, when it names one thing and not a kind.
    pub sense: Option<u32>,
    /// The speech the word was met in; 0 when it is not known.
    pub origin: u64,
}

/// A second sense of a word, taught after the first and not settled.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Rival {
    pub parent: Concept,
    pub entry: Option<u32>,
    pub sense: Option<u32>,
    pub from: u32,
    pub day: u32,
    pub origin: u64,
    /// How many teachings of this word were weighed since the dispute began.
    pub weighed: u8,
}

/// A word the resident was taught as a kind of a known thing ("A crossbow is a kind of bow."), or made for a thing it knows.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Coined {
    /// `word_key` of the word.
    pub key: u64,
    /// The word, lower case, in single spaces.
    pub text: String,
    /// The kind it was said to be a kind of.
    pub parent: Concept,
    /// Who taught it last: the immediate teacher.
    pub from: u32,
    /// The day it was taught last.
    pub day: u32,
    /// The entry of the graph of the world's concepts the kind is (`worldgraph::Graph::key_of`), when the switch
    /// `worldgraph` found one: any entry, not only a name of the legend. In the hash only when there is one.
    pub entry: Option<u32>,
    /// The referent the word names (its local sense), when it names one thing.
    pub sense: Option<u32>,
    /// The speech the word was first met in (0 when unknown) and the day of the first exposure.
    pub origin: u64,
    pub first: u32,
    /// Who told it, each once, the newest last (bounded): testimony, with its sources.
    pub teachers: Vec<u32>,
    /// The day it last served in a line that was understood or said, and how often (each speech once).
    pub last_used: Option<u32>,
    pub uses: u16,
    /// How far it is grounded in front of the resident. Only `Identified` or more lets it be said.
    pub grounding: Grounding,
    /// Another sense that was taught and is not settled: while there is one the word is read as neither.
    pub rival: Option<Rival>,
    /// The speeches that counted as uses, to count each once (bounded; in no hash).
    seen: Vec<u64>,
}

impl Coined {
    fn new(key: u64, text: String, t: Teaching) -> Coined {
        Coined {
            key,
            text,
            parent: t.parent,
            from: t.from,
            day: t.day,
            entry: t.entry,
            sense: t.sense,
            origin: t.origin,
            first: t.day,
            teachers: vec![t.from],
            last_used: None,
            uses: 0,
            grounding: Grounding::Mentioned,
            rival: None,
            seen: Vec::new(),
        }
    }

    /// Whether two senses are being weighed: the word is read as neither.
    pub fn disputed(&self) -> bool {
        self.rival.is_some()
    }
}

/// A word that was let go, and why (for the trace; in no hash).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Dropped {
    pub key: u64,
    pub text: String,
    pub day: u32,
    pub why: DropWhy,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DropWhy {
    /// The list was full and this was the oldest word.
    Full,
    /// Its senses were not settled within the budget.
    Unresolved,
}

/// A name as it is kept: lower case, single spaces, letters with inner apostrophes and hyphens, at most `MAX_NAME_WORDS` words.
pub fn normal_name(text: &str) -> Result<String, NameFault> {
    let words: Vec<String> = text
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
        .filter(|w| !w.is_empty())
        .collect();
    if words.is_empty() {
        return Err(NameFault::Empty);
    }
    if words.iter().any(|w| !w.chars().all(|c| c.is_alphanumeric() || c == '\'' || c == '-')) {
        return Err(NameFault::NotAName);
    }
    let name = words.join(" ");
    if words.len() > MAX_NAME_WORDS || name.chars().count() > MAX_NAME_CHARS {
        return Err(NameFault::TooLong);
    }
    Ok(name)
}

impl Repertoire {
    /// A word taught, or made. The same word with the same sense again only notes the teacher; a word with another sense is
    /// disputed (read as neither) until a clarification settles it or the budget is spent and the word is let go. Past
    /// `MAX_COINED` the oldest word goes first, and is traced.
    pub fn teach(&mut self, text: &str, t: Teaching) -> Coin {
        let text = match normal_name(text) {
            Ok(text) => text,
            Err(fault) => return Coin::Refused(fault),
        };
        let key = word_key(&text);
        if self.coined.iter().any(|c| c.key == key && c.text != text) {
            return Coin::Refused(NameFault::Collides);
        }
        if let Some(i) = self.coined.iter().position(|c| c.text == text) {
            return self.reteach(i, t);
        }
        if self.coined.len() >= MAX_COINED {
            let old = self.coined.remove(0);
            self.drop_trace(old, t.day, DropWhy::Full);
        }
        self.coined.push(Coined::new(key, text, t));
        Coin::New
    }

    fn reteach(&mut self, i: usize, t: Teaching) -> Coin {
        let c = &mut self.coined[i];
        let same = c.parent == t.parent && (c.sense == t.sense || c.sense.is_none() || t.sense.is_none());
        if same && c.rival.is_none() {
            // The same sense again: one more witness. Authority and grounding are not touched.
            c.from = t.from;
            c.day = t.day;
            c.entry = t.entry.or(c.entry);
            c.sense = c.sense.or(t.sense);
            if !c.teachers.contains(&t.from) {
                if c.teachers.len() >= MAX_TEACHERS {
                    c.teachers.remove(0);
                }
                c.teachers.push(t.from);
            }
            return Coin::Again;
        }
        let weighed = match c.rival.as_mut() {
            Some(r) => {
                r.weighed = r.weighed.saturating_add(1);
                if r.parent == t.parent {
                    (r.from, r.day) = (t.from, t.day);
                }
                r.weighed
            }
            None => {
                c.rival = Some(Rival { parent: t.parent, entry: t.entry, sense: t.sense, from: t.from, day: t.day, origin: t.origin, weighed: 1 });
                1
            }
        };
        if weighed >= DISPUTE_BUDGET {
            let gone = self.coined.remove(i);
            self.drop_trace(gone, t.day, DropWhy::Unresolved);
            return Coin::Dropped;
        }
        Coin::Disputed
    }

    fn drop_trace(&mut self, c: Coined, day: u32, why: DropWhy) {
        if self.dropped.len() >= MAX_DROPPED {
            self.dropped.remove(0);
        }
        self.dropped.push(Dropped { key: c.key, text: c.text, day, why });
    }

    /// A clarification chose the sense of a disputed word: the one of `parent`. The word is then settled with that sense (a
    /// sense taken from the rival starts from nothing: not grounded, no uses). False when the word is not disputed or neither
    /// sense is `parent`.
    pub fn settle(&mut self, key: u64, parent: Concept) -> bool {
        let Some(c) = self.coined.iter_mut().find(|c| c.key == key && c.rival.is_some()) else { return false };
        let Some(r) = c.rival.take() else { return false };
        if c.parent == parent {
            return true;
        }
        if r.parent != parent {
            c.rival = Some(r);
            return false;
        }
        (c.parent, c.entry, c.sense, c.from, c.day, c.origin) = (r.parent, r.entry, r.sense, r.from, r.day, r.origin);
        (c.grounding, c.uses, c.last_used) = (Grounding::Mentioned, 0, None);
        c.seen.clear();
        true
    }

    /// The word taught under a key (`word_key`).
    pub fn coined_of(&self, key: u64) -> Option<&Coined> {
        self.coined.iter().find(|c| c.key == key)
    }

    /// Every word kept, oldest first, disputed ones included.
    pub fn coined(&self) -> &[Coined] {
        &self.coined
    }

    /// The words that are read: those whose sense is not in dispute, oldest first.
    pub fn settled(&self) -> impl Iterator<Item = &Coined> {
        self.coined.iter().filter(|c| c.rival.is_none())
    }

    /// The words let go, oldest first (bounded).
    pub fn dropped(&self) -> &[Dropped] {
        &self.dropped
    }

    /// The word served in a line that was understood or said, in the speech `occurrence` (0 when unknown): counted once for
    /// each speech. False for a word that is not known, is disputed, or was counted for this speech already.
    pub fn note_use(&mut self, key: u64, day: u32, occurrence: u64) -> bool {
        let Some(c) = self.coined.iter_mut().find(|c| c.key == key && c.rival.is_none()) else { return false };
        if !once(&mut c.seen, occurrence) {
            return false;
        }
        c.uses = c.uses.saturating_add(1).min(USES_CAP);
        c.last_used = Some(day);
        true
    }

    /// A grounded exchange raised how far the word is grounded. Never lowers it. False for a word not known, or disputed.
    pub fn ground_name(&mut self, key: u64, level: Grounding) -> bool {
        match self.coined.iter_mut().find(|c| c.key == key && c.rival.is_none() && c.grounding < level) {
            Some(c) => {
                c.grounding = level;
                true
            }
            None => false,
        }
    }

    /// The resident met `referent`, a thing of the kind `concept` (seen, handed over, shown: `settled` when a deal made it so):
    /// the names that were made or given for exactly that referent are grounded. A name of a kind is not grounded by the
    /// sight of one other thing, and a referent met with no name teaches none. Returns how many were raised.
    pub fn meet(&mut self, referent: u32, concept: Concept, settled: bool) -> usize {
        let level = if settled { Grounding::Confirmed } else { Grounding::Identified };
        let mut raised = 0;
        for c in self.coined.iter_mut().filter(|c| c.sense == Some(referent) && c.parent == concept && c.rival.is_none() && c.grounding < level) {
            c.grounding = level;
            raised += 1;
        }
        raised
    }

    /// Whether the resident may say the word itself: not disputed, and grounded in front of it. A word only heard, however
    /// often it is repeated, is understood and not said.
    pub fn speaks_name(&self, key: u64) -> bool {
        self.coined_of(key).is_some_and(|c| c.rival.is_none() && c.grounding >= Grounding::Identified)
    }
}
