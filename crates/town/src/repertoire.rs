//! What a resident has picked up of the language (organic speech, packet V1).
//!
//! A start vocabulary is chosen once for each person (`speech::start_vocab`). What a resident learns
//! afterwards lives here, in two steps that never merge:
//!
//! * a word becomes **receptive** (understood) after it was heard in a sentence that was understood;
//! * a word becomes **productive** (said) only after it was heard used and then met with its referent
//!   in front of the resident: a sale of the item, or being shown it. A word never heard is not taught
//!   by seeing the thing, and a word heard many times is never said until it is grounded.
//!
//! A resident that hears a word it does not know asks for it once ("What is a zorbleberry?") for each
//! speaker and each day. A small working context keeps what is being spoken of, with how far each
//! referent is grounded: mentioned, identified (met in front of the resident), confirmed (settled by
//! a deal). Every list is bounded. Nothing here draws a random number or reads a clock.

use std::collections::BTreeMap;

use kernel::Hash64;
use lingua::concepts::Concept;

/// How many words a resident can acquire in each of the two lists.
pub const MAX_ACQUIRED: usize = 48;
/// How many questions about words are remembered (those of the current day only).
pub const MAX_ASKED: usize = 24;
/// How many referents the working context keeps.
pub const MAX_CONTEXT: usize = 8;

/// How far a referent is grounded, in order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Grounding {
    /// Spoken of in a line that was understood.
    Mentioned,
    /// Met in front of the resident: shown, handed over, seen at a sale.
    Identified,
    /// Settled by a deal both sides took part in.
    Confirmed,
}

/// What a hearing or a meeting changed in a vocabulary.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gain {
    None,
    /// The word is now understood.
    Receptive,
    /// The word is now said (and understood).
    Productive,
}

/// One thing in the working context.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spoken {
    pub concept: Concept,
    pub referent: Option<u32>,
    pub state: Grounding,
}

/// One question about a word that was asked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Asked {
    speaker: u32,
    word: u64,
    day: u32,
}

/// How many words taught as a kind of a known thing a resident keeps (the oldest goes first).
pub const MAX_COINED: usize = 16;
/// How many ways of asking a resident keeps (the least used goes first, then the oldest).
pub const MAX_LEARNED: usize = 8;

/// The most uses of a learnt way of asking that count, and how many of its speeches are remembered to count each once.
pub const LEARNED_USES_CAP: u16 = 16;
const SEEN_MAX: usize = 8;
/// Uses from which a resident says a learnt way of asking itself: after `OWN_CURIOUS` for a curious one (`curiosity` of
/// `CURIOUS_FROM` or more), `OWN_PLAIN` for the rest.
pub const OWN_CURIOUS: u16 = 3;
pub const OWN_PLAIN: u16 = 6;
pub const CURIOUS_FROM: u8 = 65;

mod names;
pub use names::*;
#[cfg(test)]
mod names_tests;
#[cfg(test)]
mod dispute_tests;

/// A way of asking the resident took as meaning a known line ("fancy {x}" for "Do you want {x}?").
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Learned {
    pub pattern: String,
    pub canonical: String,
    /// How often it was met after it was learnt: each understood speech once.
    pub uses: u16,
    pub from: u32,
    pub day: u32,
    /// The speeches that counted as uses, to count each once (bounded; in no hash).
    seen: Vec<u64>,
}

/// Notes a speech as seen, once: false when it was seen already. A speech of 0 is not known, and always counts.
fn once(seen: &mut Vec<u64>, occurrence: u64) -> bool {
    if occurrence == 0 {
        return true;
    }
    if seen.contains(&occurrence) {
        return false;
    }
    if seen.len() >= SEEN_MAX {
        seen.remove(0);
    }
    seen.push(occurrence);
    true
}

/// The repertoire of one resident.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct Repertoire {
    receptive: Vec<Concept>,
    productive: Vec<Concept>,
    asked: Vec<Asked>,
    context: Vec<Spoken>,
    coined: Vec<Coined>,
    /// The words let go, for the trace (in no hash).
    dropped: Vec<Dropped>,
    learned: Vec<Learned>,
    /// The word the resident last asked about ("What is a crossbow?"): who was asked, the word, the day.
    wondering: Option<(u32, String, u32)>,
}

/// A fixed key for a word or a question: FNV-1a over its lower-case letters.
pub fn word_key(text: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes().map(|b| b.to_ascii_lowercase()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

impl Repertoire {
    pub fn new() -> Repertoire {
        Repertoire::default()
    }

    /// Words understood since the start, in order of the concept.
    pub fn receptive(&self) -> &[Concept] {
        &self.receptive
    }

    /// Words said since the start, in order of the concept.
    pub fn productive(&self) -> &[Concept] {
        &self.productive
    }

    fn add(list: &mut Vec<Concept>, c: Concept) -> bool {
        match list.binary_search(&c) {
            Ok(_) => false,
            Err(_) if list.len() >= MAX_ACQUIRED => false,
            Err(at) => {
                list.insert(at, c);
                true
            }
        }
    }

    /// The word was heard in a sentence that was understood. `base_known` is whether the start
    /// vocabulary already understood it.
    pub fn understood(&mut self, c: Concept, base_known: bool) -> Gain {
        if base_known || self.receptive.binary_search(&c).is_ok() {
            return Gain::None;
        }
        if Repertoire::add(&mut self.receptive, c) {
            Gain::Receptive
        } else {
            Gain::None
        }
    }

    /// The resident met the referent of a word. The word is said from now on only if it had been
    /// heard before (`base_known`, or understood here): seeing a thing never teaches its name.
    pub fn grounded(&mut self, c: Concept, base_known: bool, base_says: bool) -> Gain {
        let heard = base_known || self.receptive.binary_search(&c).is_ok();
        if !heard || base_says || self.productive.binary_search(&c).is_ok() {
            return Gain::None;
        }
        if Repertoire::add(&mut self.productive, c) {
            Gain::Productive
        } else {
            Gain::None
        }
    }

    /// The word is understood here or in the start vocabulary.
    pub fn knows(&self, c: Concept, base_known: bool) -> bool {
        base_known || self.receptive.binary_search(&c).is_ok() || self.productive.binary_search(&c).is_ok()
    }

    /// The word may be said here or in the start vocabulary.
    pub fn says(&self, c: Concept, base_says: bool) -> bool {
        base_says || self.productive.binary_search(&c).is_ok()
    }

    /// Whether `speaker` may be asked about `word` (see `word_key`) on `day`: once for each word,
    /// speaker and day. Nothing is recorded.
    pub fn may_ask(&self, speaker: u32, word: u64, day: u32) -> bool {
        !self.asked.iter().any(|a| a.speaker == speaker && a.word == word && a.day == day)
    }

    /// Asks, when allowed, and remembers it. Questions of earlier days are forgotten.
    pub fn ask(&mut self, speaker: u32, word: u64, day: u32) -> bool {
        self.asked.retain(|a| a.day == day);
        if !self.may_ask(speaker, word, day) {
            return false;
        }
        if self.asked.len() >= MAX_ASKED {
            self.asked.remove(0);
        }
        self.asked.push(Asked { speaker, word, day });
        true
    }

    fn touch(&mut self, concept: Concept, referent: Option<u32>, state: Grounding) -> Grounding {
        let at = self.context.iter().position(|s| s.concept == concept && (referent.is_none() || s.referent == referent));
        match at {
            Some(i) => {
                let s = &mut self.context[i];
                if state > s.state {
                    s.state = state;
                }
                if s.referent.is_none() {
                    s.referent = referent;
                }
                // the newest comes last
                let s = self.context.remove(i);
                self.context.push(s);
                s.state
            }
            None => {
                if self.context.len() >= MAX_CONTEXT {
                    self.context.remove(0);
                }
                self.context.push(Spoken { concept, referent, state });
                state
            }
        }
    }

    /// Something was spoken of in an understood line.
    pub fn mention(&mut self, concept: Concept, referent: Option<u32>) -> Grounding {
        self.touch(concept, referent, Grounding::Mentioned)
    }

    /// Something was met in front of the resident.
    pub fn identify(&mut self, concept: Concept, referent: Option<u32>) -> Grounding {
        self.touch(concept, referent, Grounding::Identified)
    }

    /// Something was settled by a deal.
    pub fn confirm(&mut self, concept: Concept, referent: Option<u32>) -> Grounding {
        self.touch(concept, referent, Grounding::Confirmed)
    }

    /// How far a concept is grounded in the working context, when it is there.
    pub fn state_of(&self, concept: Concept) -> Option<Grounding> {
        self.context.iter().rev().find(|s| s.concept == concept).map(|s| s.state)
    }

    /// The working context, oldest first.
    pub fn context(&self) -> &[Spoken] {
        &self.context
    }

    /// A word taught as a kind of `parent`, by `from` on `day`: understood from now on. The same word again with the same
    /// parent notes the teacher and teaches nothing new; with another parent it is disputed (`teach`). Past `MAX_COINED` the
    /// oldest word goes first.
    pub fn coin(&mut self, text: &str, parent: Concept, from: u32, day: u32) -> Gain {
        self.coin_entry(text, parent, from, day, None)
    }

    /// `coin`, and the entry of the graph of the world's concepts the word was said to be a kind of (`graph_view::entry_taught`),
    /// when there is one. An entry is in the hash only when it is `Some`, so a repertoire that has none hashes as it did. The
    /// word is `Receptive` only when it is new; `teach` gives the whole outcome, with the sense and the speech it came from.
    pub fn coin_entry(&mut self, text: &str, parent: Concept, from: u32, day: u32, entry: Option<u32>) -> Gain {
        match self.teach(text, Teaching { parent, from, day, entry, sense: None, origin: 0 }) {
            Coin::New => Gain::Receptive,
            _ => Gain::None,
        }
    }

    /// The resident asked `speaker` what `word` is, on `day`; only the last question is kept.
    pub fn wonder(&mut self, speaker: u32, word: &str, day: u32) {
        self.wondering = Some((speaker, word.trim().to_lowercase(), day));
    }

    /// The word `speaker` was asked about on `day`, once: the question is taken off.
    pub fn take_wondering(&mut self, speaker: u32, day: u32) -> Option<String> {
        match self.wondering.take() {
            Some((who, word, asked)) if who == speaker && asked == day => Some(word),
            other => {
                self.wondering = other;
                None
            }
        }
    }

    /// A way of asking taken as meaning `canonical`. False when the pattern is known already. Past `MAX_LEARNED` the least
    /// used goes first, then the oldest.
    pub fn learn_pattern(&mut self, pattern: &str, canonical: &str, from: u32, day: u32) -> bool {
        if self.learned.iter().any(|l| l.pattern == pattern) {
            return false;
        }
        if self.learned.len() >= MAX_LEARNED {
            let worst = self.learned.iter().enumerate().min_by_key(|(_, l)| (l.uses, l.day)).map_or(0, |(i, _)| i);
            self.learned.remove(worst);
        }
        self.learned.push(Learned { pattern: pattern.to_string(), canonical: canonical.to_string(), uses: 0, from, day, seen: Vec::new() });
        true
    }

    /// The ways of asking learnt, as (pattern, canonical line) for the reader.
    /// How often a learnt way of asking was met (each understood speech once), none for a pattern not learnt.
    pub fn learned_uses(&self, pattern: &str) -> Option<u16> {
        self.learned.iter().find(|l| l.pattern == pattern).map(|l| l.uses)
    }

    pub fn learned_rules(&self) -> Vec<(String, String)> {
        self.learned.iter().map(|l| (l.pattern.clone(), l.canonical.clone())).collect()
    }

    /// The learnt ways of asking the resident may use itself: after `OWN_CURIOUS` (3) uses for a curious one (`curiosity` of
    /// `CURIOUS_FROM`, 65, or more), `OWN_PLAIN` (6) for the rest. A use is a distinct understood speech (`used`).
    pub fn own_forms(&self, curiosity: u8) -> Vec<&Learned> {
        let from = if curiosity >= CURIOUS_FROM { OWN_CURIOUS } else { OWN_PLAIN };
        self.learned.iter().filter(|l| l.uses >= from).collect()
    }

    /// A learnt way of asking was met again in the speech `occurrence` (0 when unknown): an understood speech counts once,
    /// however often it is read again, and the count stops at `LEARNED_USES_CAP`. False when it was not counted.
    pub fn used(&mut self, pattern: &str, occurrence: u64) -> bool {
        let Some(l) = self.learned.iter_mut().find(|l| l.pattern == pattern) else { return false };
        if !once(&mut l.seen, occurrence) {
            return false;
        }
        l.uses = l.uses.saturating_add(1).min(LEARNED_USES_CAP);
        true
    }

    fn hash_into(&self, h: &mut Hash64) {
        if !self.coined.is_empty() || !self.learned.is_empty() || self.wondering.is_some() {
            h.u8(0x4C).u64(self.coined.len() as u64);
            if let Some((who, word, day)) = &self.wondering {
                h.u32(*who).u64(word_key(word)).u32(*day);
            }
            for c in &self.coined {
                h.u64(c.key).u16(c.parent as u16).u32(c.from).u32(c.day);
                if let Some(entry) = c.entry {
                    h.u8(0xE7).u32(entry);
                }
                // What changes what the resident reads or says is hashed, only when it is not the plain default; the
                // provenance (origin, first exposure, teachers, uses) is rebuilt by replay and is in no hash.
                if c.grounding != Grounding::Mentioned || c.sense.is_some() || c.rival.is_some() {
                    h.u8(0xE8).u8(c.grounding as u8).u32(c.sense.map_or(0, |s| s + 1));
                    if let Some(r) = &c.rival {
                        h.u8(0xE9).u16(r.parent as u16).u32(r.from).u8(r.weighed);
                    }
                }
            }
            h.u64(self.learned.len() as u64);
            for l in &self.learned {
                h.u64(word_key(&l.pattern)).u64(word_key(&l.canonical)).u16(l.uses).u32(l.from).u32(l.day);
            }
        }
        h.u64(self.receptive.len() as u64);
        for c in &self.receptive {
            h.u16(*c as u16);
        }
        h.u64(self.productive.len() as u64);
        for c in &self.productive {
            h.u16(*c as u16);
        }
        h.u64(self.asked.len() as u64);
        for a in &self.asked {
            h.u32(a.speaker).u64(a.word).u32(a.day);
        }
        h.u64(self.context.len() as u64);
        for s in &self.context {
            h.u16(s.concept as u16).u32(s.referent.map_or(0, |r| r + 1)).u8(s.state as u8);
        }
    }
}

/// Feeds every repertoire into a hash. An empty map (the old mode) feeds nothing.
pub fn hash_all(all: &BTreeMap<u32, Repertoire>, h: &mut Hash64) {
    for (who, r) in all {
        h.u32(*who);
        r.hash_into(h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Concept::*;

    #[test]
    fn t41_word_becomes_productive_only_after_grounding() {
        let mut r = Repertoire::new();
        // met before ever heard: the thing does not teach its name
        assert_eq!(r.grounded(Salt, false, false), Gain::None);
        assert!(!r.knows(Salt, false) && !r.says(Salt, false));
        // heard in an understood sentence, many times: understood, never said
        assert_eq!(r.understood(Salt, false), Gain::Receptive);
        for _ in 0..10 {
            assert_eq!(r.understood(Salt, false), Gain::None);
        }
        assert!(r.knows(Salt, false) && !r.says(Salt, false));
        // met with its referent after it was heard: said from now on
        assert_eq!(r.grounded(Salt, false, false), Gain::Productive);
        assert!(r.says(Salt, false));
        assert_eq!(r.grounded(Salt, false, false), Gain::None);
        // a word of the start vocabulary that was understood but not said is grounded the same way
        assert_eq!(r.grounded(Rope, true, false), Gain::Productive);
        // a word already said stays as it is
        assert_eq!(r.grounded(Egg, true, true), Gain::None);
    }

    #[test]
    fn acquired_lists_are_bounded() {
        let mut r = Repertoire::new();
        for c in Concept::ALL {
            r.understood(c, false);
        }
        assert_eq!(r.receptive().len(), MAX_ACQUIRED);
        for c in Concept::ALL {
            r.grounded(c, false, false);
        }
        assert!(r.productive().len() <= MAX_ACQUIRED);
        assert!(r.productive().iter().all(|c| r.receptive().contains(c)));
    }

    #[test]
    fn unknown_word_repair_once_per_speaker_per_day() {
        let mut r = Repertoire::new();
        let w = word_key("What is a zorbleberry?");
        assert!(r.ask(1, w, 5));
        assert!(!r.ask(1, w, 5), "the same speaker, the same word, the same day");
        assert!(r.ask(2, w, 5), "another speaker");
        assert!(r.ask(1, word_key("What is a quixel?"), 5), "another word");
        assert!(r.ask(1, w, 6), "the next day");
        assert!(r.may_ask(1, w, 6) == false && r.may_ask(1, w, 7));
        for i in 0..100 {
            r.ask(i, i.into(), 7);
        }
        assert!(r.asked.len() <= MAX_ASKED);
    }

    #[test]
    fn grounding_states_advance() {
        let mut r = Repertoire::new();
        assert_eq!(r.state_of(Bread), None);
        assert_eq!(r.mention(Bread, Some(7)), Grounding::Mentioned);
        assert_eq!(r.identify(Bread, Some(7)), Grounding::Identified);
        // never goes back
        assert_eq!(r.mention(Bread, Some(7)), Grounding::Identified);
        assert_eq!(r.confirm(Bread, None), Grounding::Confirmed);
        assert_eq!(r.mention(Bread, None), Grounding::Confirmed);
        assert_eq!(r.state_of(Bread), Some(Grounding::Confirmed));
        assert_eq!(r.context().len(), 1);
        // another referent of the same word is another entry; the context is bounded
        assert_eq!(r.mention(Bread, Some(9)), Grounding::Mentioned);
        for c in [Axe, Saw, Hammer, Tool, Wood, Plank, Tree, Forest, Road] {
            r.mention(c, None);
        }
        assert_eq!(r.context().len(), MAX_CONTEXT);
        assert_eq!(r.state_of(Bread), None, "the oldest was dropped");
    }

    #[test]
    fn a_word_taught_with_no_entry_hashes_as_before_and_an_entry_is_kept_and_hashed() {
        let hash = |r: &Repertoire| {
            let mut h = Hash64::new();
            hash_all(&BTreeMap::from([(1, r.clone())]), &mut h);
            h.finish()
        };
        let (mut plain, mut none, mut with) = (Repertoire::new(), Repertoire::new(), Repertoire::new());
        assert_eq!(plain.coin("crossbow", Bow, 7, 3), Gain::Receptive);
        assert_eq!(none.coin_entry("crossbow", Bow, 7, 3, None), Gain::Receptive);
        assert_eq!(with.coin_entry("crossbow", Bow, 7, 3, Some(0xBEEF)), Gain::Receptive);
        assert_eq!(plain.coined()[0].entry, None);
        assert_eq!(hash(&plain), hash(&none), "no entry, no change in the hash");
        assert_ne!(hash(&plain), hash(&with));
        assert_eq!(with.coined_of(word_key("crossbow")).and_then(|c| c.entry), Some(0xBEEF));
        // the same word again with the same parent teaches nothing new, and keeps the entry it has
        assert_eq!(with.coin_entry("Crossbow", Bow, 8, 4, None), Gain::None);
        assert_eq!((with.coined()[0].parent, with.coined()[0].entry, with.coined()[0].from), (Bow, Some(0xBEEF), 8));
        // another parent is not a replacement: the word is disputed and keeps the first sense until it is settled
        assert_eq!(with.coin_entry("Crossbow", Spear, 9, 5, None), Gain::None);
        assert_eq!(with.coined().len(), 1);
        assert_eq!((with.coined()[0].parent, with.coined()[0].entry), (Bow, Some(0xBEEF)));
        assert_eq!(with.coined()[0].rival.as_ref().map(|r| r.parent), Some(Spear));
    }

    #[test]
    fn the_same_history_hashes_the_same_and_an_empty_map_hashes_nothing() {
        let build = || {
            let mut r = Repertoire::new();
            r.understood(Salt, false);
            r.ask(3, word_key("a"), 1);
            r.identify(Salt, Some(2));
            r
        };
        let (mut a, mut b) = (Hash64::new(), Hash64::new());
        hash_all(&BTreeMap::from([(1, build())]), &mut a);
        hash_all(&BTreeMap::from([(1, build())]), &mut b);
        assert_eq!(a.finish(), b.finish());
        let (mut e, z) = (Hash64::new(), Hash64::new());
        hash_all(&BTreeMap::new(), &mut e);
        assert_eq!(e.finish(), z.finish());
    }
}
