//! Overhearing with loss (docs/overmind.md#talk-and-answers, packet OA; switch `Organic.overhear`).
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
use lingua::english::{Analysis, Certainty};
use world::{Evidence, Person};

use crate::delivery;
use crate::handle::Stand;
use crate::hear::{self, Hearing, Heard};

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

/// The noise at a listener beyond the old nothing: other bodies near them talking, and work going on
/// where they stand. At most a quarter of a line's strength, so that the one next to the speaker still
/// hears whole.
pub fn noise(listener: &Stand, speaker: PersonId, awake: &[Stand], at_work: bool) -> Unit {
    let near = awake
        .iter()
        .filter(|s| s.who != listener.who && s.who != speaker && s.place == listener.place)
        .filter(|s| (s.tile.x - listener.tile.x).abs().max((s.tile.y - listener.tile.y).abs()) <= NEAR)
        .count() as i32;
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
/// reader's analysis of what they perceived; `read` reads another wording. None: nothing to keep (the
/// line is no claim, or too little of it came through) and the reason is only worth a `Kept::Refused`.
pub fn keep(log: &mut Log, l: &Line, first: &Analysis, read: &dyn Fn(&str) -> Analysis) -> Result<Heard, &'static str> {
    let words = l.heard.split_whitespace().count().max(1);
    let gaps = l.heard.split_whitespace().filter(|w| *w == "...").count();
    let lost = (gaps * 100 / words) as u8;
    let said = mishear(l);
    let known = hear::met(l.people, l.minds, l.listener);
    let h = Hearing { listener: l.listener, speaker: l.speaker, trust: l.trust, now: l.now, known: &known, likely: None };
    let text = said.as_deref().unwrap_or(l.heard);
    let reading = if said.is_none() && clear(first) {
        Some(first.clone())
    } else {
        variants(text).iter().map(|t| read(t)).find(clear)
    };
    let Some(reading) = reading else { return Err("lost") };
    let r = reading.readings.first().ok_or("lost")?;
    if r.certainty == Certainty::DontKnow {
        return Err("dont_know");
    }
    let mut heard = hear::normalise(r, &h).map_err(|e| e.reason)?;
    // A claim that has lost both who and what says nothing.
    let g = *heard.held.claim.gist();
    let said_of = [g.agent != world::Who::Unknown, g.patient != world::Who::Unknown, g.thing != world::Stuff::None];
    if gaps > 0 && !said_of.iter().any(|&b| b) {
        return Err("lost");
    }
    let held = &mut heard.held;
    let cut = i32::from(held.confidence.0) * OVERHEARD_PCT / 100 * (100 - i32::from(lost)) / 100;
    held.confidence = Unit(cut.clamp(i32::from(Unit::from_percent(5).0), i32::from(Unit::from_percent(95).0)) as u16);
    held.evidence = Evidence::Hearsay;
    held.teller = Some(l.speaker);
    held.via = None;
    held.hops = 2;
    heard.via_said = None;
    let kind = if said.is_some() {
        Kind::Misheard
    } else if gaps > 0 {
        Kind::Partial
    } else {
        Kind::Clear
    };
    log.push(Entry { line: l.id, listener: l.listener, speaker: l.speaker, kind, lost, confidence: heard.held.confidence });
    Ok(heard)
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
mod tests {
    use super::*;
    use crate::features::Organic;
    use crate::organic::SpeechMode;
    use crate::project::Projects;
    use crate::speech::{Chat, Ground, Utter, Volume};
    use lingua::english::{Engine, LanguageContext, LanguageEngine};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::Activity;
    use world::{Params, Pos, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    /// A town at noon, three residents awake who know one another, the player and a line said by the player.
    struct Scene {
        sim: Sim,
        soc: Society,
        projects: Projects,
        /// The one spoken to, the bystander, and the two the line is about.
        a: PersonId,
        b: PersonId,
        c: PersonId,
        d: PersonId,
        player: PersonId,
        chat: Chat,
        next: u64,
    }

    impl Scene {
        fn new(seed: u64, on: bool) -> Scene {
            let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
            let mut sim = Sim::new(world);
            sim.advance(6 * 3600);
            let mut soc = Society::from_world(sim.world(), persona(), sim.now());
            let awake: Vec<PersonId> = (0..16u32).map(PersonId).filter(|p| sim.bodies()[p.index()].activity != Activity::Sleep).collect();
            assert!(awake.len() >= 4, "enough awake at noon");
            let (a, b, c, d) = (awake[0], awake[1], awake[2], awake[3]);
            for (x, y) in [(b, c), (b, d), (a, c), (a, d)] {
                soc.minds.adjust(x, y, 60, 0, 0);
            }
            let mut chat = Chat::new();
            chat.set_mode(SpeechMode::Organic);
            chat.set_organic(Organic { overhear: on, ..Organic::default() });
            let player = PersonId(sim.world().people.len() as u32);
            Scene { sim, soc, projects: Projects::new(), a, b, c, d, player, chat, next: 1 }
        }

        fn first(&self, who: PersonId) -> String {
            self.sim.world().people[who.index()].name.split_whitespace().next().unwrap().to_string()
        }

        /// Everyone in one room: `a` at the origin, `b` one tile off, the player `at` tiles from `b` on the far side;
        /// the rest are far away in another room.
        fn say(&mut self, text: &str, volume: Volume, to: Option<PersonId>, at: i32) -> Vec<(PersonId, Held)> {
            let room = Some(kernel::PlaceId(0));
            let mut stands = crate::speech::resident_stands(&self.sim);
            for s in stands.iter_mut() {
                s.place = Some(kernel::PlaceId(1));
                s.tile = Pos::new(40, 40);
            }
            stands[self.a.index()] = Stand { who: self.a, place: room, tile: Pos::new(10, 10) };
            stands[self.b.index()] = Stand { who: self.b, place: room, tile: Pos::new(11, 10) };
            let from = Stand { who: self.player, place: room, tile: Pos::new(11 + at, 10) };
            stands.push(from);
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands, quote: None, requests: &[] };
            let id = self.next;
            self.next += 1;
            let u = Utter { id, speaker: self.player, from, text: text.to_string(), volume, to };
            let now = self.sim.now();
            self.chat.say_with(u, now, &g, None);
            let heard = self.chat.take_heard();
            heard.into_iter().map(|(w, h)| (w, h.held)).collect()
        }
    }

    impl Scene {
        /// Residents awake at the start, in order.
        fn awake(&self) -> Vec<PersonId> {
            (0..16u32).map(PersonId).filter(|p| self.sim.bodies()[p.index()].activity != Activity::Sleep).collect()
        }

        /// The resident `a` says a line aloud (to `to`); `near` stand in the same room within a few tiles,
        /// everyone else is far. Returns what residents kept of it.
        fn resident_line(&mut self, text: &str, to: Option<PersonId>, near: &[PersonId]) -> Vec<(PersonId, Held)> {
            let room = Some(kernel::PlaceId(0));
            let mut stands = crate::speech::resident_stands(&self.sim);
            for s in stands.iter_mut() {
                s.place = Some(kernel::PlaceId(1));
                s.tile = Pos::new(40, 40);
            }
            let from = Stand { who: self.a, place: room, tile: Pos::new(10, 10) };
            stands[self.a.index()] = from;
            for (i, n) in near.iter().enumerate() {
                stands[n.index()] = Stand { who: *n, place: room, tile: Pos::new(11 + (i as i32 % 3), 10 + (i as i32 / 3)) };
            }
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands, quote: None, requests: &[] };
            let id = self.next;
            self.next += 1;
            let u = Utter { id, speaker: self.a, from, text: text.to_string(), volume: Volume::Say, to };
            let now = self.sim.now();
            self.chat.say_with(u, now, &g, None);
            self.chat.overheard.take_waiting()
        }
    }

    #[test]
    fn a_bystander_keeps_what_a_resident_says_to_another_resident_and_with_the_switch_off_nothing() {
        for on in [false, true] {
            let mut s = Scene::new(3, on);
            let (b, c) = (s.b, s.c);
            let text = line(&s);
            let kept = s.resident_line(&text, Some(c), &[b, c]);
            if on {
                let (_, held) = kept.iter().find(|(w, _)| *w == b).expect("the bystander keeps it");
                assert_eq!(held.evidence, Evidence::Hearsay);
                assert_eq!(held.teller, Some(s.a), "the resident is the source");
                println!("resident line overheard: confidence {}", held.confidence.0);
                assert!(held.confidence.0 < Unit::from_percent(70).0, "lower than a telling");
                assert!(!kept.iter().any(|(w, _)| *w == c), "the one spoken to is not a bystander");
                assert_eq!(s.chat.overheard.entries().last().map(|e| (e.listener, e.speaker)), Some((b, s.a)));
            } else {
                assert!(kept.is_empty(), "off: residents keep nothing of each other");
                assert!(s.chat.overheard.entries().is_empty());
            }
        }
    }

    #[test]
    fn a_resident_line_is_kept_by_a_few_bystanders_at_most() {
        let mut s = Scene::new(3, true);
        let awake = s.awake();
        let near: Vec<PersonId> = awake.iter().copied().filter(|p| *p != s.a).take(7).collect();
        assert!(near.len() >= 5, "enough people awake");
        let text = line(&s);
        let kept = s.resident_line(&text, None, &near);
        assert!(!kept.is_empty() && kept.len() <= crate::overhear::PER_LINE as usize, "{}", kept.len());
    }

    #[test]
    fn a_rumour_spreads_a_bystander_who_overheard_it_holds_it_with_the_resident_as_source() {
        let mut s = Scene::new(3, true);
        let (b, c) = (s.b, s.c);
        let text = line(&s);
        let kept = s.resident_line(&text, Some(c), &[b, c]);
        let (_, held) = kept.into_iter().find(|(w, _)| *w == b).expect("kept");
        let now = s.sim.now();
        s.soc.minds.hear_held(b, held.clone(), now);
        let mine = s.soc.minds.all_held(b).into_iter().find(|h| h.claim == held.claim).expect("held in the bystander's mind");
        assert_eq!((mine.evidence, mine.teller), (Evidence::Hearsay, Some(s.a)));
    }

    #[test]
    fn a_group_member_who_is_not_the_addressee_overhears_in_organic_mode() {
        let held_by = |on: bool| {
            let mut s = Scene::new(3, on);
            let (a, b) = (s.a, s.b);
            // b is in talk with the player first: engaged, so b attends to the player's later lines
            s.say("Hello.", Volume::Say, Some(b), 1);
            let text = line(&s);
            let kept = s.say(&text, Volume::Say, Some(a), 1);
            let of_b = kept.into_iter().find(|(w, _)| *w == b).map(|(_, h)| h);
            (of_b, s.chat.overheard.entries().to_vec())
        };
        let (off, log_off) = held_by(false);
        let (on, log_on) = held_by(true);
        assert!(log_off.is_empty());
        println!("group member off {off:?}\n on {on:?}");
        let on = on.expect("the member keeps what was said to another");
        assert_eq!(on.evidence, Evidence::Hearsay, "overheard, not told");
        assert_eq!(log_on.last().map(|e| e.kind), Some(Kind::Clear));
        if let Some(off) = off {
            assert!(on.confidence.0 < off.confidence.0, "a telling to another weighs less than one to the member");
        }
    }

    fn line(s: &Scene) -> String {
        format!("{} gave {} the bread yesterday.", s.first(s.c), s.first(s.d))
    }

    #[test]
    fn a_line_heard_whole_by_a_bystander_keeps_its_claim_below_a_telling() {
        let mut s = Scene::new(3, true);
        let (a, b) = (s.a, s.b);
        let text = line(&s);
        let kept = s.say(&text, Volume::Say, Some(a), 1);
        let told = kept.iter().find(|(w, _)| *w == a).map(|(_, h)| h.clone()).expect("the addressee keeps it");
        let over = kept.iter().find(|(w, _)| *w == b).map(|(_, h)| h.clone()).expect("the bystander keeps it too");
        assert_eq!(told.evidence, Evidence::Told);
        assert_eq!(over.evidence, Evidence::Hearsay);
        assert_eq!(over.teller, Some(s.player));
        assert_eq!(over.claim, told.claim, "the same claim");
        assert!(over.confidence.0 < told.confidence.0, "{:?} < {:?}", over.confidence, told.confidence);
        let e = s.chat.overheard.entries().last().copied().unwrap();
        assert_eq!((e.listener, e.kind, e.lost), (b, Kind::Clear, 0));
    }

    #[test]
    fn with_the_switch_off_the_bystander_keeps_nothing() {
        let mut s = Scene::new(3, false);
        let (a, b) = (s.a, s.b);
        let text = line(&s);
        let kept = s.say(&text, Volume::Say, Some(a), 1);
        assert!(kept.iter().any(|(w, _)| *w == a));
        assert!(!kept.iter().any(|(w, _)| *w == b));
        assert!(s.chat.overheard.entries().is_empty());
        assert_eq!(s.chat.kept_of(b), None);
    }

    #[test]
    fn a_whisper_to_someone_keeps_nothing_for_others() {
        let mut s = Scene::new(3, true);
        let (a, b) = (s.a, s.b);
        let text = line(&s);
        let kept = s.say(&text, Volume::Whisper, Some(a), 0);
        assert!(kept.iter().any(|(w, _)| *w == a), "the one whispered to keeps it");
        assert!(!kept.iter().any(|(w, _)| *w == b), "a bystander within reach does not");
        assert_eq!(s.chat.kept_of(b), None);
        assert!(s.chat.overheard.entries().is_empty());
    }

    #[test]
    fn a_line_from_afar_keeps_a_partial_claim_and_the_same_seed_loses_the_same_words() {
        let run = |seed: u64| {
            let mut out = Vec::new();
            for at in 4..=6 {
                let mut s = Scene::new(seed, true);
                let b = s.b;
                let text = line(&s);
                let kept = s.say(&text, Volume::Say, None, at);
                let held = kept.into_iter().find(|(w, _)| *w == b).map(|(_, h)| h);
                out.push((at, held.map(|h| (h.claim.gist().agent, h.claim.gist().patient, h.confidence.0)), s.chat.overheard.entries().to_vec()));
            }
            out
        };
        let one: Vec<_> = (3..9).flat_map(run).collect();
        assert_eq!(one, (3..9).flat_map(run).collect::<Vec<_>>(), "the same seed, the same loss");
        let partial = one.iter().flat_map(|(_, _, e)| e.iter()).filter(|e| e.kind != Kind::Clear).count();
        for (at, held, es) in &one {
            println!("AFAR at {at}: held {held:?} log {:?}", es.iter().map(|e| (e.listener.0, e.kind, e.lost, e.confidence.0)).collect::<Vec<_>>());
        }
        assert!(partial > 0, "some distance gives a partial or misheard claim");
        // the farther the fewer words: confidence never rises with the loss
        for (_, held, es) in &one {
            if let (Some((_, _, c)), Some(e)) = (held, es.last()) {
                if e.lost > 0 {
                    assert!(*c < OVERHEARD_PCT as u16 * 655, "{c}");
                }
            }
        }
    }

    #[test]
    fn a_blurred_line_keeps_the_facets_that_came_through_and_the_rest_unknown() {
        let s = Scene::new(3, true);
        let (b, c) = (s.b, s.c);
        let name = s.first(c);
        let read = |t: &str| Engine.analyze(t, &LanguageContext::everything());
        let (other, text) = (s.first(s.d), format!("{name} gave {} ... yesterday.", s.first(s.d)));
        let _ = other;
        let mut log = Log::default();
        let l = Line { id: 9, seed: 3, listener: b, speaker: s.player, heard: &text, clarity: Unit(20_000), trust: 0, now: s.sim.now(), people: &s.sim.world().people, minds: &s.soc.minds };
        let got = keep(&mut log, &l, &read(&text), &read);
        println!("{text:?} -> {got:?}");
        let heard = got.expect("a partial claim");
        let g = *heard.held.claim.gist();
        assert_eq!(g.agent, world::Who::Person(c));
        assert_eq!(g.patient, world::Who::Person(s.d), "who was given to came through");
        assert_eq!(g.thing, world::Stuff::None, "what was given went with the lost word");
        let whole = Unit::from_percent(70).0 as i32 * OVERHEARD_PCT / 100;
        assert!(i32::from(heard.held.confidence.0) < whole, "lower than a whole overhearing");
        assert_eq!(log.entries()[0].kind, Kind::Partial);
        // a line of nothing but gaps says nothing and is not kept
        let nothing = "Vamon gave ... ... yesterday.";
        let l = Line { heard: nothing, ..l };
        assert!(keep(&mut log, &l, &read(nothing), &read).is_err());
    }

    #[test]
    fn a_name_half_heard_may_be_taken_for_one_that_sounds_alike() {
        let mut s = Scene::new(3, true);
        let (b, c, d) = (s.b, s.c, s.d);
        // two known names within two letters of each other
        let mut people = s.sim.world().people.clone();
        let first = |p: &mut world::Person, n: &str| p.name = n.to_string();
        first(&mut people[c.index()], "Bran Aldo");
        first(&mut people[d.index()], "Bram Orlo");
        s.soc.minds.adjust(b, c, 60, 0, 0);
        s.soc.minds.adjust(b, d, 60, 0, 0);
        let read = |t: &str| Engine.analyze(t, &LanguageContext::everything());
        let text = "Bran gave Bram the bread yesterday.";
        let mut taken = [0u32; 2];
        for id in 1..200u64 {
            let mut log = Log::default();
            let l = Line { id, seed: 3, listener: b, speaker: s.player, heard: text, clarity: Unit(16_000), trust: 0, now: s.sim.now(), people: &people, minds: &s.soc.minds };
            if let Ok(h) = keep(&mut log, &l, &read(text), &read) {
                if log.entries()[0].kind == Kind::Misheard {
                    assert!(log.entries()[0].confidence.0 > 0);
                    taken[0] += 1;
                    let g = h.held.claim.gist();
                    // a rumour changed: the claim names two people but not the ones said
                    assert!(matches!(g.agent, world::Who::Person(_)));
                } else {
                    taken[1] += 1;
                }
            }
        }
        println!("misheard {} of {}", taken[0], taken[0] + taken[1]);
        assert!(taken[0] > 0 && taken[1] > 0, "{taken:?}: sometimes, not always");
        // a clear line is never taken for another name
        let mut log = Log::default();
        let l = Line { id: 1, seed: 3, listener: b, speaker: s.player, heard: text, clarity: Unit::ONE, trust: 0, now: s.sim.now(), people: &people, minds: &s.soc.minds };
        keep(&mut log, &l, &read(text), &read).unwrap();
        assert_eq!(log.entries()[0].kind, Kind::Clear);
    }

    #[test]
    fn crowd_and_work_cost_clarity_and_ears_differ_by_person() {
        let at = |who: u32, x: i32| Stand { who: PersonId(who), place: Some(kernel::PlaceId(0)), tile: Pos::new(x, 0) };
        let listener = at(1, 0);
        let alone = noise(&listener, PersonId(0), &[at(0, 3), listener], false);
        let crowd: Vec<Stand> = (2..12).map(|w| at(w, 1)).chain([at(0, 3), listener]).collect();
        let busy = noise(&listener, PersonId(0), &crowd, false);
        let working = noise(&listener, PersonId(0), &crowd, true);
        assert_eq!(alone, Unit::ZERO);
        assert!(busy > alone && working > busy);
        assert!(working.0 <= Unit::ONE.0 / 4, "never more than a quarter");
        let ears: std::collections::BTreeSet<u16> = (0..30).map(|p| ear(5, PersonId(p)).0).collect();
        assert!(ears.len() > 3 && ear(5, PersonId(2)) == ear(5, PersonId(2)));
        assert!(ears.iter().all(|e| u32::from(*e) <= KEEN));
    }
}
