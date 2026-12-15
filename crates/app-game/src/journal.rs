//! The journal: the one door through which a run writes its chronicle.
//!
//! Every event of a run is pushed here and nowhere else. The journal keeps the
//! event now being handled (a key, a move, a deed) as a scope, so that what
//! happens inside it can name it as cause, and it remembers which event reports
//! each deed, incident and quarrel, so that the board can name them later.
//!
//! This file knows only the chronicle and the simulation, so the headless
//! runner can include it too and write the same lines for what it simulates.
//! What the game itself adds lives in `jot.rs`, which writes through here.

use chronicle::{Chronicle, Kind};
use kernel::{EventId, GameTime, PersonId, PlaceId, Unit};
use know::claim::Claim;
use overmind::claim_of;
use sim::{Happening, Sim};
use std::io::Write;
use world::{Frame, Pos, World};

/// The chronicle of a run with what is needed to give each event its causes.
#[derive(Default)]
pub struct Journal {
    book: Chronicle,
    /// False when nothing is kept: every push is then ignored.
    pub on: bool,
    /// Options of the run, spelled for the `RUN` line.
    options: String,
    /// The time and place given to events that do not name their own.
    pub at: GameTime,
    /// The events now being handled, innermost last.
    scope: Vec<EventId>,
    /// Short lower-case names by person id; "you" for the player after them.
    names: Vec<String>,
    /// The event that reported each deed, incident and quarrel of the run.
    pub deeds: Vec<(Frame, EventId)>,
    pub incidents: Vec<(Frame, EventId)>,
    pub quarrels: Vec<((PersonId, PersonId), EventId)>,
    /// The event that put up each board entry, by the entry's id, in rising order.
    pub board: Vec<(u32, EventId)>,
    /// This morning's town line of the snapshot.
    pub snap: Option<EventId>,
    /// The event that tells of the trouble now on the town.
    pub trouble: Option<EventId>,
    /// The latest shock, which people startle at and are hit by.
    pub shock: Option<EventId>,
    /// Stable shock IDs for delayed news, independent of log line numbers.
    shocks: std::collections::BTreeMap<u64, EventId>,
    /// An incident whose shock is still to come.
    incident: Option<EventId>,
    /// The latest evening gathering, which eases people.
    relief: Option<EventId>,
    /// Events the next happening of a kind follows from.
    awaiting: Vec<(&'static str, EventId)>,
    /// The `RUN` line, the cause of last resort.
    root: Option<EventId>,
    /// The event of each report of the town, by its mark, in rising order.
    pub marks: Vec<(u32, EventId)>,
    /// The event of each intent to avoid a place, by who and the place.
    pub avoids: Vec<(PersonId, PlaceId, EventId)>,
    /// The latest time someone stayed away from a place they avoid.
    pub shunned: Option<EventId>,
    /// What townspeople said in their tellings, until the line of the telling is written:
    /// the teller, the listener, the frame as told and the sentence.
    pub spoken: Vec<(PersonId, PersonId, Frame, String)>,
    /// The event of the player's latest line to each person they talked to (packet LIVE).
    pub talks: Vec<(PersonId, EventId)>,
}

impl Journal {
    /// A journal that keeps nothing.
    pub fn off() -> Journal {
        Journal::default()
    }

    /// A journal that keeps every event; `options` goes on the `RUN` line.
    pub fn on(options: &str) -> Journal {
        Journal { on: true, options: options.to_string(), ..Journal::default() }
    }

    /// Writes the `RUN` line for a world and learns its people's names.
    pub fn begin(&mut self, world: &World, now: GameTime) {
        self.names = Vec::with_capacity(world.people.len());
        for p in &world.people {
            let first = p.name.split(' ').next().unwrap_or("someone").to_lowercase();
            // A second person of the same first name is told apart by a number.
            let same = self.names.iter().filter(|n| n.trim_end_matches(|c: char| c.is_ascii_digit()) == first).count();
            self.names.push(if same == 0 { first } else { format!("{first}{}", same + 1) });
        }
        self.at = now;
        let p = &world.params;
        let text = format!("seed:{} size:{} people:{} {}build:{:016x}", p.seed, p.size, p.people, self.options, world.hash());
        self.root = self.push(Kind::Run, None, &text, &[]);
    }

    /// The short name of a person, as the operations spell it.
    pub fn name(&self, who: PersonId) -> String {
        self.names.get(who.index()).cloned().unwrap_or_else(|| if who.index() == self.names.len() { "you".to_string() } else { format!("#{}", who.0) })
    }

    /// Records one event. Missing causes are skipped and at most two are kept;
    /// a kind that may not stand alone falls back on the scope, then on the run.
    pub fn push(&mut self, kind: Kind, place: Option<PlaceId>, text: &str, causes: &[Option<EventId>]) -> Option<EventId> {
        if !self.on {
            return None;
        }
        let mut list: Vec<EventId> = Vec::with_capacity(2);
        for c in causes.iter().flatten() {
            if !list.contains(c) && list.len() < 2 {
                list.push(*c);
            }
        }
        if list.is_empty() && !kind.may_be_root() {
            list.extend(self.cause().or(self.root));
        }
        let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
        Some(self.book.push(kind, self.at, place, &clean, &list))
    }

    /// The event the town's report with this mark was written as, if it was.
    pub fn event_of_mark(&self, mark: u32) -> Option<EventId> {
        self.marks.binary_search_by_key(&mark, |e| e.0).ok().map(|i| self.marks[i].1)
    }

    /// The event now being handled, if any.
    pub fn cause(&self) -> Option<EventId> {
        self.scope.last().copied()
    }

    /// Makes an event the scope of what follows until `close`.
    pub fn open(&mut self, id: Option<EventId>) {
        self.scope.extend(id);
    }

    /// Ends the scope `open` began.
    pub fn close(&mut self, id: Option<EventId>) {
        if id.is_some() {
            self.scope.pop();
        }
    }

    /// The event that gave a person a claim, when the chronicle knows it.
    pub fn source(&self, who: PersonId, claim: &Frame) -> Option<EventId> {
        self.source_claim(who, &claim_of(claim))
    }

    /// `source`, on a claim.
    pub fn source_claim(&self, who: PersonId, claim: &Claim) -> Option<EventId> {
        if !self.on {
            return None;
        }
        self.book.source_claim(who, claim)
    }

    /// Notes that an event gave a person a claim.
    pub fn set_source(&mut self, who: PersonId, claim: &Frame, id: Option<EventId>) {
        if id.is_some() {
            self.set_source_claim(who, &claim_of(claim), id);
        }
    }

    /// `set_source`, on a claim.
    pub fn set_source_claim(&mut self, who: PersonId, claim: &Claim, id: Option<EventId>) {
        if let Some(id) = id {
            self.book.set_source_claim(who, claim, id);
        }
    }

    /// The event that first gave anyone this claim, looking at each person in turn.
    pub fn anyone_source(&self, claim: &Frame) -> Option<EventId> {
        self.anyone_source_claim(&claim_of(claim))
    }

    /// `anyone_source`, on a claim.
    pub fn anyone_source_claim(&self, claim: &Claim) -> Option<EventId> {
        (0..=self.names.len() as u32).filter_map(|p| self.source_claim(PersonId(p), claim)).min()
    }

    /// How many events there are.
    pub fn len(&self) -> usize {
        self.book.len()
    }

    /// The lines from event `n` on.
    pub fn lines_from(&self, n: usize) -> &[String] {
        self.book.lines_from(n)
    }

    /// Both drivers index the same event so tomorrow's board can cite it.
    pub fn timed_happening(&mut self, t: &sim::Timed, sim: &sim::Sim, by: Option<EventId>) -> Option<EventId> {
        self.at = t.at;
        let id = self.happening(&t.what, sim.world(), by)?;
        if let Happening::Incident { kind, at } = t.what {
            let place = town::nearest_place(sim.world(), at, None);
            let code = town::incident_code(sim, kind, place);
            self.incidents.push((world::social::incident(code, place, t.at.day() as u32), id));
        }
        Some(id)
    }

    /// Writes what the simulation reported on its own as a `WORLD` line, or a
    /// `GO` for someone entering or leaving a place, with the event it follows
    /// from; `by` is an event the game knows it follows from.
    pub fn happening(&mut self, h: &Happening, world: &World, by: Option<EventId>) -> Option<EventId> {
        if !self.on { return None; }
        let n = |p: PersonId| self.name(p);
        let (text, place, cause) = match *h {
            Happening::Talk { a, b, heated: false } => (format!("talk {} {}", n(a), n(b)), None, None),
            Happening::Departed { who, place } => return self.push(Kind::Go, Some(place), &format!("{} out:p{}", n(who), place.0), &[by]),
            Happening::Arrived { who, place } => return self.push(Kind::Go, Some(place), &format!("{} in:p{}", n(who), place.0), &[by]),
            Happening::Talk { a, b, heated: true } => (format!("quarrel {} {}", n(a), n(b)), None, None),
            Happening::Startle { who } => (format!("startle {}", n(who)), None, self.shock),
            Happening::Incident { kind, at } => (format!("incident {} at:{},{}", shock_word(kind), at.x, at.y), Some(nearest(world, at)), self.trouble.filter(|_| world.lair.is_some() && kind == sim::ShockKind::Fright)),
            Happening::News { from, to, incident } => (format!("news {} {} incident:{incident}", n(from), n(to)), None, self.shocks.get(&incident).copied()),
            Happening::Strain { rising } => (format!("strain {}", if rising { "rising" } else { "easing" }), None, self.trouble),
            Happening::Tidings { rising } => (format!("tidings {}", if rising { "good" } else { "bad" }), None, None),
            Happening::Shock { kind, at, strength, incident } => (format!("shock {} at:{},{} strength:{} incident:{incident}", shock_word(kind), at.x, at.y, pct(strength)), Some(nearest(world, at)), self.incident.take()),
            Happening::Hit { who, kind, gain } => (format!("hit {} {} +{}", n(who), shock_word(kind), pct(gain)), None, self.shock),
            Happening::Relief { place, count, mood } => (format!("relief p{} eased:{count} mood:{}", place.0, mood as u8), Some(place), None),
            Happening::Eased { who, place } => (format!("eased {} at:p{}", n(who), place.0), Some(place), self.relief),
            Happening::TroubleBegan { lair, severity, .. } => (format!("trouble began boar lair:{},{} sev:{severity}", lair.x, lair.y), None, None),
            Happening::TroubleEnded { .. } => ("trouble ended boar".to_string(), None, None),
            Happening::Stores { before, after, why } => {
                let cause = match why {
                    sim::StoresWhy::Trouble => self.trouble,
                    sim::StoresWhy::Unworked => self.shunned.or(self.avoids.last().map(|a| a.2)),
                    _ => None,
                };
                (format!("stores {before}>{after} why:{}", stores_word(why)), None, cause)
            }
            Happening::DayTurned { day } => (format!("day {day}"), None, None),
            Happening::Attacked { who, beast, at, hurt } => {
                let fate = if hurt > 0 { format!("hurt:{hurt}") } else { "got-away".to_string() };
                (format!("attack {} {} at:{},{} {fate}", world::beast::word(beast), n(who), at.x, at.y), Some(nearest(world, at)), self.trouble)
            }
            Happening::Shunned { who, place } => (format!("shun {} p{}", n(who), place.0), Some(place), self.avoided(who, place)),
        };
        let id = self.push(Kind::World, place, &text, &[by, cause]);
        match *h {
            Happening::Incident { .. } => self.incident = id,
            Happening::Shock { incident, .. } => {
                self.shock = id;
                if let Some(id) = id {
                    self.shocks.insert(incident, id);
                }
            }
            Happening::Relief { .. } => self.relief = id,
            Happening::TroubleBegan { .. } => self.trouble = id,
            Happening::Shunned { .. } => self.shunned = id,
            Happening::Talk { a, b, heated: true } => self.quarrels.push(((a, b), id.unwrap_or(EventId(0)))),
            _ => {}
        }
        id
    }

    /// Notes an event that the next happening of a kind follows from, such as
    /// a key that frightened the square, or a hunt that ended the trouble.
    pub fn awaits(&mut self, what: &'static str, id: Option<EventId>) {
        if let Some(id) = id {
            self.awaiting.retain(|(w, _)| *w != what);
            self.awaiting.push((what, id));
        }
    }

    /// Takes the event awaited for a kind of happening, if any.
    pub fn awaited(&mut self, what: &'static str) -> Option<EventId> {
        let i = self.awaiting.iter().position(|(w, _)| *w == what)?;
        Some(self.awaiting.remove(i).1)
    }

    /// The first line of a snapshot: the state of the town as the simulation holds it.
    pub fn town_line(sim: &Sim) -> String {
        let m = sim.mood();
        let s = sim.strain();
        let trouble = sim.trouble().map_or("-".to_string(), |t| format!("boar(sev{})", t.severity));
        format!(
            "mood:{}/{}/{} strain:{}/{}/{} stores:{} trouble:{}",
            pct(m.anxiety), pct(m.irritability), pct(m.suspicion), pct(s.anxiety), pct(s.irritability), pct(s.suspicion), sim.stores(), trouble
        )
    }

    /// The line of a snapshot for one person as the simulation holds them: where they are and their tension.
    pub fn body_line(&self, sim: &Sim, who: PersonId) -> String {
        let b = sim.bodies()[who.index()];
        let at = b.inside.map_or_else(|| format!("out:{},{}", b.x.div_euclid(256), b.y.div_euclid(256)), |p| format!("in:p{}", p.0));
        let t = sim.tension(who);
        format!("{} {} tension:{}/{}/{}", self.name(who), at, pct(t.anxiety), pct(t.irritability), pct(t.suspicion))
    }

    /// The end of the run: the final state hash.
    pub fn end(&mut self, hash: u64) {
        let text = format!("hash:{hash:016x} events:{}", self.len() + 1);
        self.push(Kind::End, None, &text, &[]);
    }
}

/// Spoken words as the chronicle carries them: one token-safe run of text in quotes,
/// as ` said:"..."`. Quotes and the word that ends a line's causes are made harmless,
/// so that `chronicle::parse` still reads the line.
pub fn quoted(words: &str) -> String {
    let plain = words.replace('"', "'").replace("because:", "because");
    format!(" said:\"{}\"", plain.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// A part of tension in percent, as the lines give it.
pub fn pct(u: Unit) -> u32 {
    u.0 as u32 * 100 / 65535
}

/// Why the stores moved, in one word.
pub fn stores_word(w: sim::StoresWhy) -> &'static str {
    match w {
        sim::StoresWhy::Trouble => "trouble",
        sim::StoresWhy::Regrowth => "regrowth",
        sim::StoresWhy::Gift => "gift",
        sim::StoresWhy::Unworked => "unworked",
    }
}

/// A shock's kind in one word.
pub fn shock_word(k: sim::ShockKind) -> &'static str {
    match k {
        sim::ShockKind::Fright => "fright",
        sim::ShockKind::Insult => "insult",
        sim::ShockKind::Theft => "theft",
    }
}

/// The place whose door is nearest a tile, ties by id.
pub fn nearest(world: &World, at: Pos) -> PlaceId {
    world.places.iter().min_by_key(|p| (p.entry.steps_to(at), p.id.0)).map_or(PlaceId(0), |p| p.id)
}

/// The file a run's chronicle goes to, written through a buffer.
pub struct LogFile {
    out: std::io::BufWriter<std::fs::File>,
    /// Lines of the chronicle already written.
    written: usize,
    /// The game minute of the last flush.
    minute: u64,
    /// Reference mode for comparing streamed and retained files.
    pub retain: bool,
}

/// Reject a shared output before opening the chronicle for truncation.
pub fn separate_outputs(log: Option<&str>, record: Option<&str>) -> std::io::Result<()> {
    let (Some(log), Some(record)) = (log, record) else { return Ok(()) };
    let resolve = |path: &str| std::fs::canonicalize(path).or_else(|_| std::path::absolute(path));
    let a = resolve(log)?;
    let b = resolve(record)?;
    if a == b || (cfg!(windows) && a.as_os_str().eq_ignore_ascii_case(b.as_os_str())) {
        return Err(std::io::Error::other("use separate chronicle and decision paths"));
    }
    Ok(())
}

impl LogFile {
    /// An explicitly requested file must be writable.
    pub fn create(path: &str) -> std::io::Result<LogFile> {
        if let Some(dir) = std::path::Path::new(path).parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)?;
        }
        let file = std::fs::File::create(path)?;
        Ok(LogFile { out: std::io::BufWriter::new(file), written: 0, minute: 0, retain: false })
    }

    /// The default path of a run's chronicle: `logs/<date>_<time>_seed<N>.log`,
    /// from the wall clock in UTC. Only the name carries the clock.
    pub fn default_path(seed: u64) -> String {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let (y, m, d) = civil(secs / 86_400);
        let t = secs % 86_400;
        format!("logs/{y:04}-{m:02}-{d:02}_{:02}{:02}{:02}_seed{seed}.log", t / 3600, t / 60 % 60, t % 60)
    }

    /// Bound live log latency and release only successfully written records.
    pub fn keep(&mut self, journal: &mut Journal, now: GameTime) -> std::io::Result<()> {
        let minute = now.0 / GameTime::MINUTE;
        if self.minute != minute || journal.len() - self.written >= 256 {
            self.finish(journal)?;
            self.minute = minute;
        }
        Ok(())
    }

    /// The offline path checks batch size at each simulated minute.
    pub fn batch(&mut self, journal: &mut Journal) -> std::io::Result<()> {
        if journal.len() - self.written >= 256 {
            self.finish(journal)?;
        }
        Ok(())
    }

    pub fn finish(&mut self, journal: &mut Journal) -> std::io::Result<()> {
        write_batch(&mut self.out, journal, &mut self.written, self.retain)
    }
}

/// On failure the caller aborts the export. Never retry a partially written batch.
fn write_batch(out: &mut impl Write, journal: &mut Journal, written: &mut usize, retain: bool) -> std::io::Result<()> {
    for line in journal.lines_from(*written) {
        writeln!(out, "{line}")?;
    }
    out.flush()?;
    *written = journal.len();
    if !retain { journal.book.discard_through(*written); }
    Ok(())
}

/// The calendar date of a day counted from 1970-01-01.
fn civil(days: u64) -> (i64, u32, u32) {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + (m <= 2) as i64;
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_waits_for_both_write_and_flush() {
        struct Broken { on_flush: bool, accepted: bool }
        impl Write for Broken {
            fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
                if self.on_flush { return Ok(data.len()); }
                if self.accepted { return Err(std::io::Error::other("disk full")); }
                self.accepted = true;
                Ok(1.min(data.len()))
            }
            fn flush(&mut self) -> std::io::Result<()> { Err(std::io::Error::other("flush failed")) }
        }
        let mut j = Journal::on("test");
        j.push(Kind::Run, None, "start", &[]);
        let mut written = 0;
        for on_flush in [false, true] {
            let mut out = Broken { on_flush, accepted: false };
            assert!(write_batch(&mut out, &mut j, &mut written, false).is_err());
            assert_eq!(written, 0);
            assert_eq!(j.lines_from(0).len(), 1);
        }
        let mut fresh = Vec::new();
        write_batch(&mut fresh, &mut j, &mut written, false).unwrap();
        assert_eq!(written, 1);
        assert!(j.lines_from(0).is_empty());
        j.end(42);
        write_batch(&mut fresh, &mut j, &mut written, false).unwrap();
        assert_eq!(written, 2);
        let text = String::from_utf8(fresh).unwrap();
        assert!(chronicle::Log::read(&text).unwrap().check_complete().is_empty());
    }

    // ---- 3G1b: the twins on claims against the old frame code, kept here as the oracle ----

    use crate::scribe::{heard_word, LogNames};
    use know::Told;
    use overmind::spell_frame;
    use town::{Act, Cause, Report, Section, What};
    use world::social::{self, incident};
    use world::{About, Evidence, Feeling, Ref, Thing, Verb, When, Where};

    fn old_said(j: &Journal, f: &Frame) -> String {
        spell_frame(f, &LogNames { journal: j })
    }

    fn old_learnt(j: &mut Journal, who: PersonId, claim: &Frame, whole: Option<Frame>, how: &str, place: Option<PlaceId>, causes: &[Option<EventId>]) -> Option<EventId> {
        let text = format!("{} {} {how}", j.name(who), old_said(j, claim));
        let id = j.push(Kind::Learnt, place, &text, causes);
        j.set_source(who, claim, id);
        if let Some(w) = whole.filter(|w| w != claim) {
            j.set_source(who, &w, id);
        }
        id
    }

    fn old_tell(j: &mut Journal, teller: PersonId, listener: PersonId, claim: &Frame, told: Told, whole: Option<Frame>, place: Option<PlaceId>, causes: [Option<EventId>; 2]) -> Option<EventId> {
        let said = j.spoken.iter().position(|s| s.0 == teller && s.1 == listener && s.2 == *claim).map_or(String::new(), |i| quoted(&j.spoken.remove(i).3));
        let text = format!("{} {} tell plain {} heard:{}{said}", j.name(teller), j.name(listener), old_said(j, claim), heard_word(told.heard));
        let source = causes[1].or_else(|| j.source(teller, claim));
        let id = j.push(Kind::Move, place, &text, &[causes[0], source]);
        match told.heard {
            know::Heard::Refuted { liar } => {
                old_refuted(j, listener, claim, liar, told.contradicted.map(|b| b.claim), place, id);
            }
            _ if told.new_belief => {
                let how = format!("from:{}{}", j.name(teller), if told.heard == know::Heard::Doubted { " doubted" } else { "" });
                old_learnt(j, listener, claim, whole, &how, place, &[id]);
            }
            _ => {}
        }
        id
    }

    fn old_refuted(j: &mut Journal, who: PersonId, claim: &Frame, liar: PersonId, held: Option<Frame>, place: Option<PlaceId>, cause: Option<EventId>) -> Option<EventId> {
        let held_word = held.map_or("-".to_string(), |h| old_said(j, &h));
        let text = format!("{} {} liar:{} held:{}", j.name(who), old_said(j, claim), j.name(liar), held_word);
        let source = held.and_then(|h| j.source(who, &h));
        j.push(Kind::Refuted, place, &text, &[cause, source])
    }

    fn old_rumour(j: &mut Journal, claim: &Frame, by: i8, before: u8, after: u8, cause: Option<EventId>) -> Option<EventId> {
        let text = format!("RUMOUR {} {by:+} [{before}>{after}]", old_said(j, claim));
        j.push(Kind::Op, None, &text, &[cause])
    }

    fn old_deed_event(j: &Journal, claim: &Frame) -> Option<EventId> {
        j.deeds.iter().rev().find(|(c, _)| c == claim || c.covers(claim)).map(|&(_, e)| e)
    }

    fn old_claim_cause(j: &Journal, c: &Frame, trouble: bool) -> Option<EventId> {
        if let Some(e) = old_deed_event(j, c) {
            return Some(e);
        }
        if let Some(&(_, e)) = j.incidents.iter().rev().find(|(i, _)| i == c) {
            return Some(e);
        }
        if let (Some(Feeling::Contempt), Some(who), Some(toward)) = (c.feeling(), c.doer(), c.done_to()) {
            if let Some(&(_, e)) = j.quarrels.iter().rev().find(|(q, _)| *q == (who, toward)) {
                return Some(e);
            }
        }
        if c.verb == Verb::Ruin && matches!(c.agent, Ref::Beast(_)) && j.trouble.is_some() && trouble {
            return j.trouble;
        }
        j.anyone_source(c).or(j.snap)
    }

    fn old_resolve(j: &Journal, c: Cause, trouble: bool) -> Option<EventId> {
        match c {
            Cause::None => None,
            Cause::Event(id) => Some(id),
            Cause::Mark(m) => j.marks.binary_search_by_key(&m, |e| e.0).ok().map(|i| j.marks[i].1),
            Cause::Source(who, f) => j.source(who, &f),
            Cause::Claim(f) => old_claim_cause(j, &f, trouble),
            Cause::Snap => j.snap,
            Cause::Trouble => j.trouble.or(j.snap),
            Cause::Board(id) => j.entry_event(id),
            Cause::Talk(who) => j.talked(who),
        }
    }

    /// The old `write_report` for the kinds of report that carry a frame, and the ones beside them
    /// that the new one reads no claim for (they are written by the same code, copied).
    fn old_write_reports(j: &mut Journal, list: &[Report], trouble: bool) {
        for r in list {
            let causes = [old_resolve(j, r.because[0], trouble), old_resolve(j, r.because[1], trouble)];
            let n = |j: &Journal, p: PersonId| j.name(p);
            let id = match &r.what {
                What::Learnt { who, claim, whole, how } => old_learnt(j, *who, claim, *whole, how, r.place, &causes),
                What::Seen { who, took, new } => {
                    let text = format!("{} {}{}", n(j, *who), old_said(j, took), if *new { "" } else { " knew" });
                    let id = j.push(Kind::Seen, r.place, &text, &causes);
                    if *new {
                        j.set_source(*who, took, id);
                    }
                    id
                }
                What::Paper { from, to, claim, told } => old_tell(j, *from, *to, claim, *told, None, r.place, causes),
                What::Told { from, to, claim, told, whole } => old_tell(j, *from, *to, claim, *told, *whole, r.place, causes),
                What::Rumour { claim, by, before, after } => old_rumour(j, claim, *by, *before, *after, causes[0]),
                What::Faded { who, was, now } => {
                    let now_word = now.map_or("-".to_string(), |f| old_said(j, &f));
                    let text = format!("{} {now_word} was:{}", n(j, *who), old_said(j, was));
                    let id = j.push(Kind::Faded, None, &text, &causes);
                    if let Some(f) = now {
                        j.set_source(*who, f, id);
                    }
                    id
                }
                What::Entry { id, section, claim, author, backers, reward, text } => {
                    let about = claim.map_or("-".to_string(), |c| old_said(j, &c));
                    let by = author.map_or(String::new(), |a| format!(" by:{}", n(j, a)));
                    let with = if backers.is_empty() { String::new() } else { format!(" with:{}", backers.iter().map(|&b| n(j, b)).collect::<Vec<_>>().join(",")) };
                    let pay = if *reward > 0 { format!(" reward:{reward}") } else { String::new() };
                    let line = format!("e{id} {} about:{about}{by}{with}{pay} says:{text}", section.word());
                    let cause = if causes[0].is_none() && claim.is_none() { [j.snap, None] } else { causes };
                    let event = j.push(Kind::Board, r.place, &line, &cause);
                    if let Some(e) = event {
                        j.board.push((*id, e));
                    }
                    event
                }
                What::Deed { who, claim, text } => {
                    let id = j.push(Kind::Deed, r.place, &format!("{} {text}", n(j, *who)), &causes);
                    if let (Some(c), Some(e)) = (claim, id) {
                        j.deeds.push((*c, e));
                        j.set_source(*who, c, id);
                    }
                    id
                }
                What::GroupTold { from, to, claim, told, .. } => old_tell(j, *from, *to, claim, *told, None, r.place, causes),
                // The reports with no frame are written by code this step did not change; they go
                // through the new writer on both sides of the test, so they are not part of it.
                _ => continue,
            };
            if let Some(id) = id {
                j.marks.push((r.mark, id));
            }
        }
    }

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 33) as usize) % n
        }
    }

    /// Deeds, blurred deeds, feelings, incidents, the ruin of a beast and the question of a feeling.
    fn pool() -> Vec<Frame> {
        let mut out = Vec::new();
        let verbs = [Verb::Kill, Verb::Give, Verb::Steal, Verb::Insult, Verb::Rescue];
        for (i, &v) in verbs.iter().enumerate() {
            for who in 0..3u32 {
                for day in 0..2u32 {
                    let to = if i % 2 == 0 { Ref::Person(PersonId((who + 1) % 3)) } else { Ref::Beast(world::beast::BOAR) };
                    let f = social::deed(v, PersonId(who), to, Thing::None, PlaceId(who % 2), day);
                    out.push(f);
                    out.push(Frame { place: Where::Unknown, ..f });
                    out.push(Frame { time: When::Unknown, place: Where::Unknown, ..f });
                }
            }
        }
        for a in 0..3u32 {
            for b in 0..3u32 {
                if a != b {
                    out.push(social::feels(PersonId(a), Feeling::Contempt, PersonId(b)));
                    out.push(social::feels(PersonId(a), Feeling::Liking, PersonId(b)));
                    out.push(social::asks_feeling(PersonId(a), PersonId(b)));
                }
            }
        }
        for code in [incident::FRIGHT, incident::QUARREL, incident::THEFT, incident::BOAR] {
            for day in 0..2u32 {
                out.push(social::incident(code, PlaceId(1), day));
            }
        }
        for day in 0..3u32 {
            out.push(Frame::new(Verb::Ruin).agent(Ref::Beast(world::beast::BOAR)).thing(Thing::Fields).on(When::Day(day)));
        }
        out
    }

    fn journal_of_three() -> Journal {
        let mut j = Journal::on("t");
        j.names = vec!["edda".into(), "bram".into(), "cas".into()];
        j.at = GameTime(100);
        j.root = j.push(Kind::Run, None, "run", &[]);
        j
    }

    #[test]
    fn the_twins_on_claims_equal_the_frame_forms_over_400_calls() {
        let fs = pool();
        let mut rng = Lcg(7);
        // `old` is driven by the old code, `new` by the twins and `door` by the frame forms.
        let (mut old, mut new, mut door) = (journal_of_three(), journal_of_three(), journal_of_three());
        let mut mark = 0u32;
        for step in 0..400 {
            let f = fs[rng.next(fs.len())];
            let g = fs[rng.next(fs.len())];
            let (a, b) = (PersonId(rng.next(3) as u32), PersonId(rng.next(3) as u32));
            let trouble = rng.next(2) == 0;
            let c = claim_of(&f);
            let told = Told {
                heard: match rng.next(4) {
                    0 => know::Heard::New,
                    1 => know::Heard::Known,
                    2 => know::Heard::Doubted,
                    _ => know::Heard::Refuted { liar: a },
                },
                new_belief: rng.next(2) == 0,
                contradicted: (rng.next(2) == 0).then_some(world::Belief { claim: g, confidence: kernel::Unit::from_percent(60), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: GameTime(5), worn: 0 }),
            };
            let whole = (rng.next(2) == 0).then_some(g);
            let wholec = whole.as_ref().map(claim_of);
            let (place, cause) = ((rng.next(2) == 0).then_some(PlaceId(1)), (rng.next(2) == 0).then_some(EventId(0)));
            match rng.next(9) {
                0 => {
                    let id = old.push(Kind::Op, None, "tick", &[]);
                    new.push(Kind::Op, None, "tick", &[]);
                    door.push(Kind::Op, None, "tick", &[]);
                    old.set_source(a, &f, id);
                    new.set_source_claim(a, &c, id);
                    door.set_source(a, &f, id);
                }
                1 => {
                    let causes = [cause, None];
                    old_learnt(&mut old, a, &f, whole, "saw", place, &causes);
                    new.learnt_claim(a, &c, wholec.as_ref(), "saw", place, &causes);
                    door.learnt(a, &f, whole, "saw", place, &causes);
                }
                2 => {
                    let causes = [cause, rng.next(2).checked_sub(1).map(|_| EventId(0))];
                    old_tell(&mut old, a, b, &f, told, whole, place, causes);
                    new.tell_claim(a, b, &c, told, wholec.as_ref(), place, causes);
                    door.tell(a, b, &f, told, whole, place, causes);
                }
                3 => {
                    old_refuted(&mut old, a, &f, b, whole, place, cause);
                    new.refuted_claim(a, &c, b, wholec.as_ref(), place, cause);
                    door.refuted(a, &f, b, whole, place, cause);
                }
                4 => {
                    old_rumour(&mut old, &f, 3, 10, 13, cause);
                    new.rumour_claim(&c, 3, 10, 13, cause);
                    door.rumour(&f, 3, 10, 13, cause);
                }
                5 => {
                    // A deed, an incident, a quarrel and a trouble reported by an event.
                    let id = old.push(Kind::Deed, None, "deed", &[]);
                    new.push(Kind::Deed, None, "deed", &[]);
                    door.push(Kind::Deed, None, "deed", &[]);
                    let id = id.unwrap();
                    let which = rng.next(4);
                    for j in [&mut old, &mut new, &mut door] {
                        match which {
                            0 => j.deeds.push((f, id)),
                            1 => j.incidents.push((f, id)),
                            2 => j.quarrels.push(((a, b), id)),
                            _ => {
                                j.trouble = Some(id);
                                j.snap = Some(id);
                            }
                        }
                    }
                }
                6 => {
                    for j in [&mut old, &mut new, &mut door] {
                        j.spoken.push((a, b, f, "some words".to_string()));
                    }
                }
                7 => {
                    // A batch of reports of every kind that carries a frame, old and new.
                    mark += 1;
                    let kinds = vec![
                        What::Learnt { who: a, claim: f, whole, how: "from:board".into() },
                        What::Seen { who: b, took: g, new: step % 2 == 0 },
                        What::Told { from: a, to: b, claim: f, told, whole },
                        What::Paper { from: b, to: a, claim: g, told },
                        What::Rumour { claim: f, by: -2, before: 9, after: 7 },
                        What::Faded { who: a, was: f, now: whole },
                        What::Entry { id: mark, section: Section::News, claim: whole, author: Some(a), backers: vec![b], reward: 4, text: "word".into() },
                        What::Deed { who: b, claim: Some(g), text: "struck".into() },
                        What::Deed { who: b, claim: None, text: "struck".into() },
                        What::GroupTold { id: 1, from: a, to: b, claim: g, told, private: false, primary: true },
                    ];
                    let list: Vec<Report> = kinds
                        .into_iter()
                        .enumerate()
                        .map(|(i, what)| Report {
                            mark: mark * 20 + i as u32,
                            place,
                            what,
                            because: [if i % 3 == 0 { Cause::Claim(g) } else { Cause::Source(a, f) }, if i % 4 == 0 { Cause::Event(EventId(0)) } else { Cause::Claim(f) }],
                        })
                        .collect();
                    old_write_reports(&mut old, &list, trouble);
                    new.write_reports(&list, trouble);
                    // The three agree on the lines, the marks and what they remember.
                    assert_eq!(old.lines_from(0), new.lines_from(0), "step {step}");
                    door.write_reports(&list, trouble);
                }
                _ => {
                    let id = old.push(Kind::Op, None, "x", &[]);
                    new.push(Kind::Op, None, "x", &[]);
                    door.push(Kind::Op, None, "x", &[]);
                    for j in [&mut old, &mut new, &mut door] {
                        j.trouble = id;
                    }
                }
            }
            // The queries agree after every call.
            let (qf, qg) = (fs[rng.next(fs.len())], fs[rng.next(fs.len())]);
            for q in [qf, qg, f, g] {
                let qc = claim_of(&q);
                for who in 0..4u32 {
                    let who = PersonId(who);
                    assert_eq!(old.source(who, &q), new.source_claim(who, &qc), "step {step}");
                    assert_eq!(old.source(who, &q), door.source(who, &q));
                }
                assert_eq!(old.anyone_source(&q), new.anyone_source_claim(&qc));
                assert_eq!(old_deed_event(&old, &q), new.deed_event_claim(&qc), "step {step}: {q:?}");
                assert_eq!(old_deed_event(&old, &q), door.deed_event(&q));
                for t in [false, true] {
                    assert_eq!(old_claim_cause(&old, &q, t), new.claim_cause_claim(&qc, t), "step {step}: {q:?}");
                    assert_eq!(old_claim_cause(&old, &q, t), door.claim_cause(&q, t));
                }
                assert_eq!(old_said(&old, &q), new.said_claim(&qc));
                assert_eq!(old_said(&old, &q), door.said(&q));
            }
        }
        // 400 calls later the three journals hold the same.
        assert_eq!(old.lines_from(0), new.lines_from(0));
        assert_eq!(old.lines_from(0), door.lines_from(0));
        assert!(old.lines_from(0).len() > 400);
        for (x, y) in [(&old, &new), (&old, &door)] {
            assert_eq!(x.deeds, y.deeds);
            assert_eq!(x.incidents, y.incidents);
            assert_eq!(x.spoken, y.spoken);
            assert_eq!(x.marks, y.marks);
            assert_eq!(x.board, y.board);
            assert_eq!(x.trouble, y.trouble);
        }
    }

    #[test]
    fn the_report_kinds_without_a_frame_are_written_the_same() {
        let mut j = journal_of_three();
        let list = vec![
            Report { mark: 1, place: None, what: What::Tale { from: PersonId(0), to: PersonId(1), origin: PersonId(2), words: "a \"tale\"".into() }, because: [Cause::None; 2] },
            Report { mark: 2, place: None, what: What::Down { id: 3, why: "old" }, because: [Cause::Snap, Cause::None] },
            Report { mark: 3, place: None, what: What::Read { who: PersonId(1), entries: 4 }, because: [Cause::None; 2] },
            Report { mark: 4, place: None, what: What::Act(Act::Seek { who: PersonId(0), to: PersonId(1) }), because: [Cause::None; 2] },
            Report { mark: 5, place: None, what: What::Op { op: overmind::Op::End, before: 0, after: 1 }, because: [Cause::None; 2] },
        ];
        j.write_reports(&list, false);
        let lines = j.lines_from(0).to_vec();
        assert!(lines.iter().any(|l| l.contains("TALE edda bram origin:cas")), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("down e3 why:old")));
        assert!(lines.iter().any(|l| l.contains("SEEK edda bram")));
        assert_eq!(j.marks.len(), 5);
    }

    #[test]
    fn dates_are_counted_from_1970() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(20_801), (2026, 12, 14));
    }
}
