//! Memory with a recall count, an emotional weight, fading by importance and feeling, and a
//! fact kept after its source is forgotten (packet 5S8; docs/overmind.md, "Memory").
//!
//! Two parts, both opt-in and off by default so that no digest moves:
//!
//! * `Lore` belongs to `Minds` (`Minds::enable_lore`). It counts how often a person has
//!   recalled a belief (by telling it), reads an emotional weight from the claim and from what
//!   the town has told it (`Minds::feel`), and lets `Minds::fade` keep a heavy or often
//!   recalled belief that would be dropped. What is kept has lost its teller: it is a rumour
//!   without a source (`Held` with no teller and no via, heard only).
//! * `Book` is one person's store of 256 episodes, each with a recall count; what is recalled
//!   often, felt strongly or salient is the last to blur and the last to go.
use crate::claim::Claim;
use crate::episode::{cue_score, Cue, Episode};
use crate::evidence::{Origin, Origins};
use crate::{Held, Minds};
use kernel::{GameTime, Hash64, PersonId, Unit};
use std::collections::BTreeMap;
use world::{Evidence, Facet};

/// Each recall of a belief weighs this much in its worth.
const RECALL_WORTH: i32 = 20;
/// A belief worth this much is kept as a rumour when its source would have been forgotten.
const KEEP_WORTH: i32 = 60;
/// Each time a belief was kept already, its worth is lower by this much.
const KEPT_COST: i32 = 60;
/// A belief held with less than this confidence is not worth keeping (the rule of `fade`).
const FLOOR_PCT: u8 = 30;
/// The confidence a kept rumour has at most, and at least.
const RUMOUR_MAX_PCT: u8 = 45;
const RUMOUR_MIN_PCT: u8 = 35;

/// What is known of one belief's memory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    /// How many times the holder has recalled it (told it).
    pub recalls: u16,
    /// Emotional weight from the town, 0 to 100, beside the weight the claim itself carries.
    pub feeling: u8,
    /// How many times it was kept after its source was forgotten.
    pub kept: u8,
}

/// The traces of every person's memories, by holder and local memory id.
#[derive(Clone, Debug, Default)]
pub(crate) struct Lore {
    traces: BTreeMap<(u32, u32), Trace>,
    /// How many rumours without a source have arisen.
    made: u32,
}

/// The emotional weight a claim carries by itself, 0 to 100: a deed weighs 20 for each step of its gravity (0 to 4: an insult 20, a theft 60, a blow 80), a
/// feeling between two people a fixed 30.
pub fn claim_weight(c: &Claim) -> u8 {
    if c.is_feeling() {
        30
    } else if c.gist().verb == "Owe" {
        // A debt is remembered as a loss is, though it is no deed.
        HEAVY_FROM
    } else {
        c.gravity().min(5) * 20
    }
}

/// From this weight a claim is never wholly forgotten by the same table that drops the lighter ones.
const NEVER_FROM: u8 = 70;
/// From this weight a belief keeps its teller, and what was seen or done is not worn away.
pub(crate) const HEAVY_FROM: u8 = 40;
/// From this weight a claim stays for the twelve days of news.
const MIDDLE_FROM: u8 = 20;
/// What a claim weighs more for one whom it touches, or their kin.
pub(crate) const NEAR_WEIGHT: u8 = 20;

/// How long a claim stays, in days of age.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stays {
    /// The age from which it blurs, one step every `every` days.
    pub fade_from: u64,
    pub every: u64,
    /// The age after which it is forgotten; never when `None`, and then only when and where blur.
    pub drop_after: Option<u64>,
}

/// The one table of how long a claim of this weight stays.
pub fn stays(weight: u8) -> Stays {
    let (fade_from, every, drop_after) = match weight {
        w if w >= NEVER_FROM => (20, 12, None),
        w if w >= HEAVY_FROM => (20, 12, Some(60)),
        w if w >= MIDDLE_FROM => (4, 2, Some(12)),
        _ => (2, 1, Some(4)),
    };
    Stays { fade_from, every, drop_after }
}

impl Lore {
    pub(crate) fn bump(&mut self, who: PersonId, memory: u32) {
        let t = self.traces.entry((who.0, memory)).or_default();
        t.recalls = t.recalls.saturating_add(1);
    }

    pub(crate) fn feel(&mut self, who: PersonId, memory: u32, weight: u8) {
        let t = self.traces.entry((who.0, memory)).or_default();
        t.feeling = t.feeling.max(weight.min(100));
    }

    pub(crate) fn trace(&self, who: PersonId, memory: u32) -> Trace {
        self.traces.get(&(who.0, memory)).copied().unwrap_or_default()
    }

    fn worth(&self, who: PersonId, memory: u32, c: &Claim) -> i32 {
        let t = self.trace(who, memory);
        i32::from(t.recalls) * RECALL_WORTH + i32::from(claim_weight(c).max(t.feeling)) - i32::from(t.kept) * KEPT_COST
    }

    /// A belief `aged` would drop: kept as a rumour when it is worth it, with its source gone.
    pub(crate) fn rescue(&mut self, who: PersonId, memory: u32, h: &Held, now: GameTime) -> Option<Held> {
        if h.evidence >= Evidence::Witnessed || h.confidence < Unit::from_percent(FLOOR_PCT) {
            return None;
        }
        if self.worth(who, memory, &h.claim) < KEEP_WORTH {
            return None;
        }
        let strip = claim_weight(&h.claim) < HEAVY_FROM;
        let sourced = strip && (h.teller.is_some() || h.via.is_some());
        self.traces.entry((who.0, memory)).or_default().kept += 1;
        if sourced {
            self.made += 1;
        }
        let max = Unit::from_percent(RUMOUR_MAX_PCT);
        let min = Unit::from_percent(RUMOUR_MIN_PCT);
        let mut r = h.clone();
        if strip {
            r.teller = None;
            r.via = None;
        }
        r.evidence = Evidence::Hearsay;
        r.hops = r.hops.max(1);
        r.confidence = if r.confidence > max { max } else if r.confidence < min { min } else { r.confidence };
        r.acquired = now;
        Some(r)
    }

    pub(crate) fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.made).u32(self.traces.len() as u32);
        for (&(a, b), t) in &self.traces {
            h.u32(a).u32(b).u16(t.recalls).u8(t.feeling).u8(t.kept);
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.traces.is_empty() && self.made == 0
    }
}

pub(crate) fn unattributed() -> Origins {
    Origins::one(Origin::Unattributed)
}

impl Minds {
    /// Turns the memory model on: recalls are counted, heavy beliefs outlive their source.
    pub fn enable_lore(&mut self) {
        self.lore.get_or_insert_with(Lore::default);
    }

    /// True when the memory model is on.
    pub fn lore_on(&self) -> bool {
        self.lore.is_some()
    }

    /// `who` recalls the belief that holds `c`, as a telling of it does. Nothing when the model
    /// is off or `who` holds nothing of the kind.
    pub fn recalled(&mut self, who: PersonId, c: &Claim) {
        if self.lore.is_none() {
            return;
        }
        if let Some(i) = self.held_index(who, c) {
            let id = self.memories[who.index()][i].id.0;
            if let Some(l) = self.lore.as_mut() { l.bump(who, id); }
        }
    }

    /// The town gives the belief of `who` that holds `c` an emotional weight, 0 to 100.
    pub fn feel(&mut self, who: PersonId, c: &Claim, weight: u8) {
        if self.lore.is_none() {
            return;
        }
        if let Some(i) = self.held_index(who, c) {
            let id = self.memories[who.index()][i].id.0;
            if let Some(l) = self.lore.as_mut() { l.feel(who, id, weight); }
        }
    }

    /// The memory trace of the belief of `who` that holds `c`; none when the model is off.
    pub fn trace_of(&self, who: PersonId, c: &Claim) -> Option<Trace> {
        let l = self.lore.as_ref()?;
        let i = self.held_index(who, c)?;
        Some(l.trace(who, self.memories[who.index()][i].id.0))
    }

    /// The beliefs of `who` that nobody told them: heard, with no teller and no one it came from.
    pub fn rumours_without_source(&self, who: PersonId) -> Vec<&Held> {
        self.held_of(who).iter().filter(|h| h.evidence == Evidence::Hearsay && h.teller.is_none() && h.via.is_none() && h.hops > 0).collect()
    }

    /// How many beliefs lost their source and were kept anyway since the model was turned on.
    pub fn rumours_made(&self) -> u32 {
        self.lore.as_ref().map_or(0, |l| l.made)
    }
}

// ---- episodes ----

/// How many episodes a person keeps in all.
pub const BOOK_CAP: usize = 256;
/// An episode of at least this worth does not blur.
const SET_AT: i32 = 128;
/// An episode starts to blur after this many days.
const BLUR_FROM: u32 = 3;
const BLUR_ORDER: [Facet; 5] = [Facet::Place, Facet::Thing, Facet::Time, Facet::Patient, Facet::Agent];

/// One episode and how often it was recalled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub episode: Episode,
    pub recalls: u16,
}

impl Entry {
    /// The emotional weight of the episode, 0 to 48: its valence, which runs from -3 to 3.
    pub fn feeling(&self) -> i32 {
        i32::from(self.episode.valence).abs().min(3) * 16
    }

    /// What it is worth keeping: salience, recalls and feeling together.
    pub fn worth(&self) -> i32 {
        i32::from(self.episode.salience) + i32::from(self.recalls) * 16 + self.feeling()
    }
}

/// One person's episodes: 256, the least worth first to go, recalls counted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    entries: Vec<Entry>,
    last_fade: u32,
}

impl Book {
    pub fn new() -> Book {
        Book::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Stores an event; one with an id already held replaces it and keeps its recall count.
    /// When 256 are held, the one worth least goes (ties: the older, then the lower id).
    pub fn record(&mut self, e: Episode) {
        if let Some(slot) = self.entries.iter_mut().find(|x| x.episode.id == e.id) {
            slot.episode = e;
            return;
        }
        if self.entries.len() >= BOOK_CAP {
            let worst = (0..self.entries.len()).min_by_key(|&k| {
                let x = &self.entries[k];
                (x.worth(), x.episode.day, x.episode.minute, x.episode.id)
            });
            if let Some(w) = worst {
                self.entries.remove(w);
            }
        }
        self.entries.push(Entry { episode: e, recalls: 0 });
    }

    /// The best `n` episodes for a cue (as `Episodes::recall`, with a little for each earlier
    /// recall). Each one returned counts one more recall.
    pub fn recall(&mut self, cue: &Cue, n: usize) -> Vec<Episode> {
        let mut scored: Vec<(i32, usize)> = Vec::new();
        for (k, x) in self.entries.iter().enumerate() {
            if let Some(s) = cue_score(cue, &x.episode) {
                scored.push((s + i32::from(x.recalls.min(8)), k));
            }
        }
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(self.entries[a.1].episode.id.cmp(&self.entries[b.1].episode.id)));
        scored.truncate(n);
        let mut out = Vec::new();
        for (_, k) in scored {
            self.entries[k].recalls = self.entries[k].recalls.saturating_add(1);
            out.push(self.entries[k].episode.clone());
        }
        out
    }

    /// Old episodes blur one role for each day that passes, unless they are worth 128 or more
    /// (salient, often recalled or felt strongly). Calling it twice for one day does nothing more.
    pub fn fade(&mut self, today: u32) {
        if today <= self.last_fade {
            return;
        }
        self.last_fade = today;
        for x in &mut self.entries {
            if x.worth() >= SET_AT || today.saturating_sub(x.episode.day) < BLUR_FROM {
                continue;
            }
            for role in BLUR_ORDER {
                let f = x.episode.frame.blur(role, &|_| 0, today);
                if f.specificity() < x.episode.frame.specificity() {
                    x.episode.frame = f;
                    break;
                }
            }
        }
    }

    pub fn digest(&self, h: &mut Hash64) {
        h.u32(self.last_fade).u32(self.entries.len() as u32);
        for x in &self.entries {
            h.u64(x.episode.id).u32(x.episode.day).u16(x.episode.minute).u8(x.episode.salience).u8(x.episode.valence as u8).u16(x.recalls);
            x.episode.frame.hash_into(h);
        }
    }
}
