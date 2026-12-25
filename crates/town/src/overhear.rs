//! Overhearing with loss (docs/dialogs/organic.md, packet OA; switch `Organic.overhear`).
//!
//! What a listener who was not the one spoken to keeps of a line. A line heard whole is kept as a
//! claim of lower confidence than a telling; a line with words lost is kept as a partial claim (the
//! facets that went with the lost words are unknown, a rung of the ladder of `lingua::mcl::gist`),
//! its confidence falling with the share of words lost; a name half heard may be taken for a known
//! name that sounds alike, by a draw, which is how a rumour changes. Everything is a fixed-point or
//! integer rule; chance goes through `kernel::draw_below` with a salt of its own.
//!
//! Evidence: a belief taken here is `Evidence::Hearsay` with the speaker as teller and two hops. A
//! kind of its own ("overheard") would shift the numbers of `Evidence` and so the hashes of every
//! run with the switch off, so the kind is kept in the [`Log`] instead (in no hash; the belief is in
//! the listener's mind and in its hash).

use kernel::{draw_below, stream, GameTime, PersonId, Unit};
use know::{Held, Minds};
use lingua::marks::Certainty;
use lingua::speech_plan::{Analysis, Reading};
use world::{Evidence, Person};

use crate::delivery;
use crate::handle::Stand;
use crate::hear::{self, Hearing, Heard};
use crate::sight::Sight;

/// The salt of the draws of a half-heard name.
const SALT_NAME: u64 = 0x4F56_4E4D;
/// The salt of a person's hearing.
const SALT_EAR: u64 = 0x4F56_4541;
/// What a telling's confidence is cut to when it was only overheard, in percent.
pub const OVERHEARD_PCT: i32 = 55;
/// The share of a sound crowd costs: per other body within [`NEAR`] tiles of the listener, and its cap.
const CROWD_STEP: i32 = Unit::ONE.0 as i32 / 32;
const CROWD_CAP: i32 = Unit::ONE.0 as i32 / 8;
/// What work going on around the listener costs.
const WORK_COST: i32 = Unit::ONE.0 as i32 / 25;
/// How near a body must be to add to the noise.
const NEAR: i32 = 3;
/// The best a keen ear adds, and the share of people who add nothing.
const KEEN: u32 = Unit::ONE.0 as u32 / 12;
/// Entries of the log kept.
const KEEP: usize = 64;
/// How many bystanders keep a resident's line, at most: the cost per tick stays small.
pub const PER_LINE: u32 = 3;
/// What waits to be taken into the listeners' memories at most.
const WAITING: usize = 256;

/// What was overheard, how.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Heard whole.
    Clear,
    /// Words were lost: facets of the claim are unknown.
    Partial,
    /// A name was taken for another that sounds alike.
    Misheard,
}

/// One thing overheard, for the probe, the lab and the tests.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub line: u64,
    pub listener: PersonId,
    pub speaker: PersonId,
    pub kind: Kind,
    /// Words lost, in percent of the line.
    pub lost: u8,
    /// The confidence the belief was given.
    pub confidence: Unit,
}

/// The last things overheard, oldest first. In no hash.
#[derive(Clone, Default, Debug)]
pub struct Log {
    entries: Vec<Entry>,
    /// What residents overheard of residents, until the town takes it into their minds.
    waiting: Vec<(PersonId, Held)>,
    /// Residents set where a lab or a test wants them to stand (in no hash, empty in a game).
    placed: Vec<Stand>,
}

impl Log {
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Sets where some residents stand, over their bodies (the dialogue lab's bystander).
    pub fn place(&mut self, stands: Vec<Stand>) {
        self.placed = stands;
    }

    pub fn placed(&self) -> &[Stand] {
        &self.placed
    }

    /// A resident kept this of a line of another resident.
    pub fn hold(&mut self, who: PersonId, held: Held) {
        if self.waiting.len() < WAITING {
            self.waiting.push((who, held));
        }
    }

    /// What was overheard since the last call; drained.
    pub fn take_waiting(&mut self) -> Vec<(PersonId, Held)> {
        std::mem::take(&mut self.waiting)
    }

    fn push(&mut self, e: Entry) {
        self.entries.push(e);
        if self.entries.len() > KEEP {
            self.entries.remove(0);
        }
    }
}

/// The noise at a listener beyond the old nothing: other bodies near them talking, in sight of them (a crowd behind a
/// wall is no noise), and work going on where they stand. At most a quarter of a line's strength, so that the one next to
/// the speaker still hears whole.
pub fn noise(listener: &Stand, speaker: PersonId, awake: &Sight, at_work: bool) -> Unit {
    let near = awake.stands.iter().filter(|s| s.who != listener.who && s.who != speaker && awake.together(s, listener, NEAR)).count() as i32;
    let n = (near * CROWD_STEP).min(CROWD_CAP) + if at_work { WORK_COST } else { 0 };
    Unit(n as u16)
}

/// How well one person hears, fixed for them by the seed: a third hear no better than the line allows,
/// the rest a little better.
pub fn ear(seed: u64, who: PersonId) -> Unit {
    if draw_below(seed, stream::TALK, u64::from(who.0), SALT_EAR, 0, 3) == 0 {
        return Unit::ZERO;
    }
    Unit(draw_below(seed, stream::TALK, u64::from(who.0), SALT_EAR, 1, KEEN + 1) as u16)
}

/// What a bystander's line is made of, and who hears it.
pub struct Line<'a> {
    pub id: u64,
    pub seed: u64,
    pub listener: PersonId,
    pub speaker: PersonId,
    /// What the listener perceived (lost words are "...").
    pub heard: &'a str,
    /// The clarity at the listener.
    pub clarity: Unit,
    pub trust: i8,
    pub now: GameTime,
    pub people: &'a [Person],
    pub places: &'a [world::Place],
    pub minds: &'a Minds,
}

fn clear(a: &Analysis) -> bool {
    a.readings.first().is_some_and(|r| r.confidence >= 50) && a.unknown.is_empty() && a.class_only.is_empty() && a.unsupported.is_none()
}

/// The words of a line read through its gaps: as it is, with neighbouring gaps made one, with a lost
/// word's article dropped. The first that the reader takes is the reading.
fn variants(text: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut one: Vec<&str> = Vec::new();
    for w in &words {
        if *w == "..." && one.last() == Some(&"...") {
            continue;
        }
        one.push(w);
    }
    let articles = ["a", "an", "the", "my", "your", "his", "her", "their", "some"];
    let mut bare: Vec<&str> = Vec::new();
    for (i, w) in one.iter().enumerate() {
        if articles.contains(&w.to_lowercase().as_str()) && one.get(i + 1) == Some(&"...") {
            continue;
        }
        bare.push(w);
    }
    // a preposition whose object was lost says nothing more
    let preps = ["from", "to", "at", "in", "on", "for", "with", "by", "of"];
    let mut cut: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < bare.len() {
        if preps.contains(&bare[i].to_lowercase().as_str()) && bare.get(i + 1) == Some(&"...") {
            i += 2;
            continue;
        }
        cut.push(bare[i]);
        i += 1;
    }
    // a lost thing is "something": the reader gives that an unknown thing
    let thing = |v: &[&str]| v.iter().map(|w| if *w == "..." { "something" } else { *w }).collect::<Vec<_>>().join(" ");
    let mut out = vec![text.to_string(), one.join(" "), bare.join(" "), cut.join(" "), thing(&one), thing(&bare), thing(&cut)];
    out.dedup();
    out
}

fn strip(w: &str) -> (&str, &str) {
    let end = w.trim_end_matches(|c: char| !c.is_alphanumeric());
    (end, &w[end.len()..])
}

/// Letters between two words, at most 3 (more is another name).
fn edits(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.to_lowercase().chars().collect(), b.to_lowercase().chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut prev = row[0];
        row[0] = i;
        for j in 1..=b.len() {
            let cur = row[j];
            row[j] = (prev + usize::from(a[i - 1] != b[j - 1])).min(row[j] + 1).min(row[j - 1] + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

/// The first names of the people the listener has met, in the order of the people.
fn met_names<'a>(l: &Line<'a>) -> Vec<&'a str> {
    l.people
        .iter()
        .enumerate()
        .filter(|(i, _)| PersonId(*i as u32) != l.listener && l.minds.relation(l.listener, PersonId(*i as u32)).familiarity > 0)
        .filter_map(|(_, p)| p.name.split_whitespace().next())
        .collect()
}

/// A name that survived a faint line may be heard as another that sounds alike: the chance is the
/// line's word loss, halved, and the name taken is drawn from the known names within two letters.
fn mishear(l: &Line) -> Option<String> {
    let p = delivery::word_loss(l.clarity) / 2;
    if p == 0 {
        return None;
    }
    let names = met_names(l);
    let mut changed = false;
    let words: Vec<String> = l
        .heard
        .split_whitespace()
        .enumerate()
        .map(|(i, w)| {
            let (core, tail) = strip(w);
            if !names.contains(&core) {
                return w.to_string();
            }
            let alike: Vec<&str> = names.iter().copied().filter(|n| *n != core && n.len() >= 3 && edits(n, core) <= 2).collect();
            if alike.is_empty() || draw_below(l.seed, stream::TALK, l.id, SALT_NAME ^ (u64::from(l.listener.0) << 20) ^ i as u64, 0, 65_536) >= p {
                return w.to_string();
            }
            let k = draw_below(l.seed, stream::TALK, l.id, SALT_NAME ^ 1 ^ (u64::from(l.listener.0) << 20) ^ i as u64, 1, alike.len() as u32) as usize;
            changed = true;
            format!("{}{}", alike[k], tail)
        })
        .collect();
    changed.then(|| words.join(" "))
}

/// What a listener keeps of a line that was not told to them (or came with words lost). `first` is the
/// reader's analysis of what they perceived; `read` reads another wording. Err: nothing to keep (the
/// line is no claim, or too little of it came through) and the reason is only worth a `Kept::Refused`.
/// Ok: every claim kept, in the order said, never empty.
/// A listener of narrow memory: a statement of stock ("I have no bread.") is no claim for it, as in `hear::normalise`.
pub fn keep(log: &mut Log, l: &Line, first: &Analysis, read: &dyn Fn(&str) -> Analysis) -> Result<Vec<Heard>, &'static str> {
    keep_wide(log, l, first, read, false)
}

/// `keep` for a listener whose memory is `wide` (`Organic::wide_memory`): what a wide listener keeps of a line is what
/// `hear::normalise_with` takes wide, so a statement of stock said where a third stands is overheard too.
pub fn keep_wide(log: &mut Log, l: &Line, first: &Analysis, read: &dyn Fn(&str) -> Analysis, wide: bool) -> Result<Vec<Heard>, &'static str> {
    let words = l.heard.split_whitespace().count().max(1);
    let gaps = l.heard.split_whitespace().filter(|w| *w == "...").count();
    let lost = (gaps * 100 / words) as u8;
    let said = mishear(l);
    let known = hear::met(l.people, l.minds, l.listener);
    let h = Hearing { listener: l.listener, speaker: l.speaker, trust: l.trust, now: l.now, known: &known, places: l.places, likely: None };
    let text = said.as_deref().unwrap_or(l.heard);
    let takes = |a: &Analysis| a.readings.first().is_some_and(|r| clause_claim(r, &h, l.speaker, gaps, lost, wide).is_ok());
    let reading = if said.is_none() && clear(first) && (gaps == 0 || takes(first)) {
        Some(first.clone())
    } else {
        // Of the clear readings through the gaps, the first that makes a claim ("something" for a lost thing), else the first.
        // Read one by one: a reading is dear, and what comes after the one taken is not asked for.
        let mut first = None;
        let taken = variants(text).iter().map(|t| read(t)).filter(clear).find_map(|a| {
            if takes(&a) {
                return Some(a);
            }
            first.get_or_insert(a);
            None
        });
        taken.or(first)
    };
    let Some(reading) = reading else { return Err("lost") };
    // Every clause of the line is kept in the order said (as hear_player keeps a line of the player); a line of
    // one clause is its first reading, as before.
    let parts: Vec<&Reading> = if reading.sentences.len() > 1 { reading.sentences.iter().collect() } else { reading.readings.first().into_iter().collect() };
    let kind = if said.is_some() {
        Kind::Misheard
    } else if gaps > 0 {
        Kind::Partial
    } else {
        Kind::Clear
    };
    let mut stored: Vec<Heard> = Vec::new();
    let mut refused: Option<&'static str> = None;
    for part in parts {
        match clause_claim(part, &h, l.speaker, gaps, lost, wide) {
            // The same claim said twice in one line is kept once.
            Ok(heard) if stored.iter().all(|s| s.held.claim != heard.held.claim) => {
                log.push(Entry { line: l.id, listener: l.listener, speaker: l.speaker, kind, lost, confidence: heard.held.confidence });
                stored.push(heard);
            }
            Ok(_) => {}
            // A clause that is no claim is refused on its own, with its reason; the others are still kept.
            Err(reason) => {
                if refused.is_none() {
                    refused = Some(reason);
                }
            }
        }
    }
    if stored.is_empty() {
        return Err(refused.unwrap_or("lost"));
    }
    Ok(stored)
}

/// One clause of a line as the listener keeps it: its claim, under the line's loss and doubt, as a line of one
/// clause is kept. Refused when the clause is no claim, is unsure, or has lost both who and what.
fn clause_claim(part: &Reading, h: &Hearing, speaker: PersonId, gaps: usize, lost: u8, wide: bool) -> Result<Heard, &'static str> {
    if part.certainty == Certainty::DontKnow {
        return Err("dont_know");
    }
    // A line with words lost is read through its gaps, each filled with "something" or "someone": what such a reading holds beyond
    // who did what to whom, where and when is the filler's guess, not what was said. It is kept only as far as the town's own
    // reading of a claim goes, never wide.
    let mut heard = hear::normalise_with(part, h, wide && gaps == 0, 100).map_err(|e| e.reason)?;
    // A claim that has lost both who and what says nothing.
    let g = *heard.held.claim.gist();
    let said_of = [g.agent != world::Who::Unknown, g.patient != world::Who::Unknown, g.thing != world::Stuff::None];
    // A gift or a sale with neither what nor to whom says nothing, though who did it came through.
    let handed = g.verb == "Give" || g.verb == "Sell" || g.verb == "Lend";
    if gaps > 0 && (!said_of.iter().any(|&b| b) || (handed && !said_of[1] && !said_of[2])) {
        return Err("lost");
    }
    // A stock is said with its sign and its amount ("no bread", "three loaves"), the very words a gap may have swallowed: the line
    // heard with a gap is never read as a stock, since the missing "no" or the missing number would be made up.
    if gaps > 0 && says_stock(&heard.held.claim) {
        return Err("lost");
    }
    let held = &mut heard.held;
    let cut = i32::from(held.confidence.0) * OVERHEARD_PCT / 100 * (100 - i32::from(lost)) / 100;
    held.confidence = Unit(cut.clamp(i32::from(Unit::from_percent(5).0), i32::from(Unit::from_percent(95).0)) as u16);
    held.evidence = Evidence::Hearsay;
    held.teller = Some(speaker);
    held.via = None;
    held.hops = 2;
    heard.via_said = None;
    Ok(heard)
}

/// Whether a claim says what someone has or lacks (an event of `Have`): its sign and its amount are what a lost word may carry.
fn says_stock(c: &know::claim::Claim) -> bool {
    matches!(c.message().nodes.first(), Some(lingua::mcl::Node::Ev { concept, .. }) if *concept == lingua::concepts::Concept::Have.mcl())
}

/// What a member of a group keeps of a telling that was not theirs: the claim as caught, at a lower
/// confidence than the addressee's, by how much of it came through. None when nothing came through.
pub fn keep_claim(log: &mut Log, told: &Held, caught: &know::claim::Claim, listener: PersonId, speaker: PersonId, now: GameTime, line: u64) -> Option<Held> {
    let (all, got) = (told.claim.specificity().max(1), caught.specificity());
    if got == 0 {
        return None;
    }
    let share = u32::from(got.min(all)) * 100 / u32::from(all);
    let c = i32::from(told.confidence.0) * OVERHEARD_PCT / 100 * share as i32 / 100;
    let held = Held {
        claim: caught.clone(),
        confidence: Unit(c.clamp(i32::from(Unit::from_percent(5).0), i32::from(Unit::from_percent(95).0)) as u16),
        evidence: Evidence::Hearsay,
        teller: Some(speaker),
        via: None,
        hops: 2,
        acquired: now,
        worn: 0,
    };
    let kind = if share < 100 { Kind::Partial } else { Kind::Clear };
    log.push(Entry { line, listener, speaker, kind, lost: (100 - share) as u8, confidence: held.confidence });
    Some(held)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod loss_tests;
