//! `--speech-metrics`: measures of speech, so that later waves can show they improve on the old
//! talk. Read-only: nothing here touches the simulation, so the state hash does not change.
//!
//! Residents' lines come from two places. The legacy talk of the town (`Happening::Talk`,
//! `News`, `Startle`) has no text in the town core: the game words it with the rule voice, so the
//! driver words each happening with the same voice (a stand-in with the same tables, not the
//! game's own salt). The chat with a visitor (`--script`) is read from the stage log.
//! Printed numbers are per-mille integers, so that runs diff stably.

use kernel::{draw, stream, GameTime, PersonId};
use sim::Happening;
use voice::{Cue, Occasion, RuleVoice};

/// How the line came to be said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Path {
    LegacyTalk,
    Voice,
    Chat,
    /// A line of the organic speech system, read from the chat's emissions.
    Organic,
}

/// One line said by a resident.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Line {
    pub day: u64,
    pub speaker: u32,
    pub listener: Option<u32>,
    pub text: String,
    pub path: Path,
    /// Whether the line has a traceable motive (every legacy and voice line has none).
    pub motive: bool,
    /// How many listeners it reached, where known.
    pub deliveries: Option<u32>,
}

/// What became of one question of the visitor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    Content,
    Clarify,
    None,
}

/// Collects the legacy lines while the town runs.
pub struct Collector {
    pub lines: Vec<Line>,
    /// The game second the collector was turned on at.
    pub start: u64,
    /// The bonds of the townsfolk at that moment, for the closing `bonds` line.
    pub bonds: Option<Bonds>,
    /// Organic speech runs: the lines are the chat's emissions, and the legacy talk happenings,
    /// which have no words in this mode, are not counted.
    pub organic: bool,
    /// How many emissions of the chat have been taken so far (its monotonic total).
    taken: u64,
}

impl Collector {
    /// A collector that counts days from `now`.
    pub fn from(now: GameTime) -> Collector {
        Collector { lines: Vec::new(), start: now.0, bonds: None, organic: false, taken: 0 }
    }

    /// A collector for an organic run: it takes the residents' emissions instead of the legacy talk.
    pub fn organic_from(now: GameTime, chat: &town::speech::Chat) -> Collector {
        Collector { organic: true, taken: chat.totals().0, ..Collector::from(now) }
    }

    /// Takes the residents' emissions made since the last call (call it every minute: the chat keeps
    /// only its last 256). Read-only.
    pub fn emissions(&mut self, chat: &town::speech::Chat, people: u32) {
        if !self.organic {
            return;
        }
        let (total, _) = chat.totals();
        let kept = chat.emissions();
        let new = total.saturating_sub(self.taken).min(kept.len() as u64) as usize;
        for e in &kept[kept.len() - new..] {
            if e.speaker.0 >= people {
                continue;
            }
            let listener = match e.target {
                town::organic::SpeechTarget::Person(p) => Some(p.0),
                _ => None,
            };
            self.lines.push(Line { day: e.at.day(), speaker: e.speaker.0, listener, text: e.surface.clone(), path: Path::Organic, motive: e.motive.is_some(), deliveries: None });
        }
        self.taken = total;
    }

    /// Words one happening as the old talk would and keeps it. Reads the town, changes nothing.
    pub fn happening(&mut self, at: GameTime, what: &Happening, sim: &sim::Sim) {
        if self.organic {
            return;
        }
        let (speaker, other, occasion, path) = match *what {
            Happening::Talk { a, b, heated } => (a, Some(b), if heated { Occasion::Quarrel } else { Occasion::Chat }, Path::LegacyTalk),
            Happening::News { from, to, .. } => (from, Some(to), Occasion::Rumour, Path::Voice),
            Happening::Startle { who } => (who, None, Occasion::Startled, Path::Voice),
            _ => return,
        };
        let world = sim.world();
        let cue = Cue {
            speaker: world.person(speaker),
            tension: sim.tension(speaker),
            activity: sim.bodies()[speaker.index()].activity,
            occasion,
            hour: at.hour(),
            mood: sim.mood(),
            town: &world.name,
            other: other.map(|o| world.person(o)),
            salt: draw(world.params.seed, stream::VOICE, speaker.index() as u64, self.lines.len() as u64, at.0),
        };
        let text = RuleVoice.line_named(&cue).0;
        self.lines.push(Line { day: at.day(), speaker: speaker.0, listener: other.map(|o: PersonId| o.0), text, path, motive: false, deliveries: None });
    }
}

/// A question of the visitor and its fate.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Asked {
    pub text: String,
    pub answer: Answer,
}

/// Whether a visitor's line is a question.
pub fn is_question(text: &str) -> bool {
    let t = text.trim().to_lowercase();
    if t.ends_with('?') {
        return true;
    }
    let first = t.split_whitespace().next().unwrap_or("");
    ["who", "what", "where", "when", "why", "how", "do", "does", "is", "are", "can", "have", "any"].contains(&first)
}

/// Whether a reply is the clarify reply.
pub fn is_clarify(text: &str) -> bool {
    text.to_lowercase().contains("what do you mean")
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(s);
    s.replace("\\\"", "\"").replace("\\\\", "\\")
}

/// Reads the stage log of a script run: the residents' replies as lines, and the visitor's
/// questions with what answered them. Log shapes (see `chat_script`): `[HH:MM:SS] visitor Say:
/// "text"`, `[HH:MM:SS] Name (Act): "text"`, then `    Name: Reach heard "text"` per listener.
/// `day0` is the day the stage opened on; the log has only the time of day, so a day turns when
/// the time goes back.
pub fn read_stage(log: &[String], names: &[String], day0: u64) -> (Vec<Line>, Vec<Asked>) {
    let (mut lines, mut asked): (Vec<Line>, Vec<Asked>) = (Vec::new(), Vec::new());
    let (mut day, mut last) = (day0, 0u32);
    // The question the next reply answers, and whether the last printed line was a resident's.
    let (mut pending, mut after_reply) = (None::<usize>, false);
    for entry in log {
        if let Some(delivery) = entry.strip_prefix("    ") {
            if after_reply && delivery.contains(" heard ") {
                if let Some(d) = lines.last_mut().and_then(|l| l.deliveries.as_mut()) {
                    *d += 1;
                }
            }
            continue;
        }
        let Some(rest) = entry.strip_prefix('[') else { continue };
        let Some((stamp, rest)) = rest.split_once("] ") else { continue };
        let secs = stamp.split(':').try_fold(0u32, |a, p| p.parse::<u32>().ok().map(|v| a * 60 + v));
        let Some(secs) = secs else { continue };
        if secs < last {
            day += 1;
        }
        last = secs;
        let Some((who, text)) = rest.split_once(": ") else { continue };
        let text = unquote(text);
        after_reply = false;
        if who.starts_with("visitor ") {
            pending = if is_question(&text) {
                asked.push(Asked { text, answer: Answer::None });
                Some(asked.len() - 1)
            } else {
                None
            };
            continue;
        }
        let name = who.rsplit_once(" (").map_or(who, |p| p.0);
        let Some(speaker) = names.iter().position(|n| n == name) else { continue };
        after_reply = true;
        let motive = pending.is_some();
        if let Some(q) = pending.take() {
            asked[q].answer = if is_clarify(&text) { Answer::Clarify } else { Answer::Content };
        }
        lines.push(Line { day, speaker: speaker as u32, listener: None, text, path: Path::Chat, motive, deliveries: Some(0) });
    }
    (lines, asked)
}

/// The measures, as per-mille integers.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Measures {
    /// Whether the lines are organic emissions (adds the lines of that mode to the print).
    pub organic: bool,
    pub lines: u64,
    pub mean_per_resident_day_pm: u64,
    pub max_per_resident_day: u64,
    pub repeat_pm: u64,
    pub distinct_pm: u64,
    /// Distinct (speaker, text) pairs: what one resident said, counted once however often.
    pub distinct_speaker_pm: u64,
    pub no_motive_pm: u64,
    pub questions: u64,
    pub answered_pm: u64,
    pub clarify_pm: u64,
    pub unanswered_pm: u64,
    pub deliveries_per_utterance_pm: u64,
    pub known_deliveries: u64,
}

fn pm(n: u64, d: u64) -> u64 {
    (n * 1000).checked_div(d).unwrap_or(0)
}

/// How many days an exact repeat counts back.
pub const REPEAT_DAYS: u64 = 7;

/// Computes the measures of a list of resident lines over `days` days among `people` residents.
pub fn measure(lines: &[Line], asked: &[Asked], people: u64, days: u64) -> Measures {
    let n = lines.len() as u64;
    let mut per_day: std::collections::BTreeMap<(u32, u64), u64> = std::collections::BTreeMap::new();
    for l in lines {
        *per_day.entry((l.speaker, l.day)).or_default() += 1;
    }
    // A repeat: the same speaker said the same text before, at most REPEAT_DAYS days earlier.
    let mut last: std::collections::BTreeMap<(u32, &str), u64> = std::collections::BTreeMap::new();
    let mut ordered: Vec<&Line> = lines.iter().collect();
    ordered.sort_by_key(|l| l.day);
    let mut repeats = 0;
    for l in ordered {
        if let Some(&d) = last.get(&(l.speaker, l.text.as_str())) {
            if l.day - d <= REPEAT_DAYS {
                repeats += 1;
            }
        }
        last.insert((l.speaker, l.text.as_str()), l.day);
    }
    let distinct = lines.iter().map(|l| l.text.as_str()).collect::<std::collections::BTreeSet<_>>().len() as u64;
    let known: Vec<u32> = lines.iter().filter_map(|l| l.deliveries).collect();
    let q = asked.len() as u64;
    let count = |a: Answer| asked.iter().filter(|x| x.answer == a).count() as u64;
    Measures {
        organic: lines.iter().any(|l| l.path == Path::Organic),
        lines: n,
        mean_per_resident_day_pm: pm(n, people * days),
        max_per_resident_day: per_day.values().copied().max().unwrap_or(0),
        repeat_pm: pm(repeats, n),
        distinct_pm: pm(distinct, n),
        distinct_speaker_pm: pm(lines.iter().map(|l| (l.speaker, l.text.as_str())).collect::<std::collections::BTreeSet<_>>().len() as u64, n),
        no_motive_pm: pm(lines.iter().filter(|l| !l.motive).count() as u64, n),
        questions: q,
        answered_pm: pm(count(Answer::Content), q),
        clarify_pm: pm(count(Answer::Clarify), q),
        unanswered_pm: pm(count(Answer::None), q),
        deliveries_per_utterance_pm: pm(known.iter().map(|d| *d as u64).sum(), known.len() as u64),
        known_deliveries: known.len() as u64,
    }
}

impl Measures {
    /// The printed lines, one per measure group, `speech-metrics key=value ...`.
    pub fn print(&self, people: u64, days: u64) {
        println!("speech-metrics residents={people} days={days} lines={}", self.lines);
        println!("speech-metrics lines_per_resident_day_mean_pm={} lines_per_resident_day_max={}", self.mean_per_resident_day_pm, self.max_per_resident_day);
        println!("speech-metrics exact_repeat_7d_pm={}", self.repeat_pm);
        println!("speech-metrics distinct_pm={}", self.distinct_pm);
        if self.organic {
            println!("speech-metrics distinct_by_speaker_pm={}", self.distinct_speaker_pm);
        }
        println!("speech-metrics no_motive_pm={}", self.no_motive_pm);
        println!("speech-metrics chat_questions={} answered_content_pm={} answered_clarify_pm={} unanswered_pm={}", self.questions, self.answered_pm, self.clarify_pm, self.unanswered_pm);
        println!("speech-metrics deliveries_per_utterance_mean_pm={} utterances_with_known_deliveries={}", self.deliveries_per_utterance_pm, self.known_deliveries);
    }
}

/// The same run as `chat_script::run`, then the metrics of the town and the chat.
pub fn run_script(town: &mut crate::Town, path: &str) -> std::io::Result<()> {
    let names: Vec<String> = town.sim.world().people.iter().map(|p| p.name.clone()).collect();
    // The whole script is read and shifted before the visitor is placed, as in `chat_script::run`.
    let base = town.sim.now().day() * kernel::GameTime::DAY;
    let cmds = crate::chat_script::parse_script_at(&std::fs::read_to_string(path)?, &names, path, base)?;
    let mut stage = crate::chat_script::Stage::open(town, path, true);
    for cmd in cmds {
        stage.apply(town, &cmd);
    }
    stage.finish(town);
    report(town, Some(&stage));
    Ok(())
}

/// Part (percent) of a relation from which it counts in the `relations` line.
const RELATION_AT: u8 = 50;

/// What the run uses (packet 7S6): the speech acts of the lines said, the intents made, the acts
/// of carrying them out and the operations written to the report. Every slot is printed, with
/// zero for those the run never uses, so that the unused ones show.
fn usage_lines(town: &crate::Town, c: town::speech::Counters) {
    let speech: Vec<String> = lingua::acts::Act::ALL.iter().zip(c.acts.iter()).map(|(a, n)| format!("{a:?}={n}")).collect();
    let used = c.acts.iter().filter(|n| **n > 0).count();
    println!("usage speech_acts used={used} of {} slots: {}", c.acts.len(), speech.join(" "));
    let u = town.life.usage();
    let intents: Vec<String> = town::Kind::ALL.iter().map(|k| format!("{}={}", k.word(), u.get(&format!("intent {}", k.word())))).collect();
    let used = town::Kind::ALL.iter().filter(|k| u.get(&format!("intent {}", k.word())) > 0).count();
    println!("usage intents used={used} of {}: {}", town::KINDS, intents.join(" "));
    for (prefix, label) in [("act ", "acts"), ("op ", "ops")] {
        let seen = u.with_prefix(prefix);
        let listed: Vec<String> = seen.iter().map(|(name, n)| format!("{name}={n}")).collect();
        println!("usage {label} used={} names: {}", seen.len(), listed.join(" "));
    }
    println!("usage deeds sales={} loans={} promises={} supports={}", c.sales, c.loans, c.promises, c.supports);
    // The living world's own changes, counted by the kind of their ledger entry (the trades, meals, making and felling of the
    // day, which no intent names).
    if let Some(l) = town.life.living() {
        let mut names: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
        for e in l.ledger.entries() {
            *names.entry(format!("{e:?}").chars().take_while(|c| c.is_alphanumeric()).collect()).or_default() += 1;
        }
        let listed: Vec<String> = names.iter().map(|(n, k)| format!("{n}={k}")).collect();
        println!("usage ledger used={} names: {}", names.len(), listed.join(" "));
    }
}

/// How the townsfolk hold each other: the liking of every ordered pair, by (from, to).
pub struct Bonds(Vec<i32>);

impl Bonds {
    pub fn of(town: &crate::Town) -> Bonds {
        let folk = town.sim.bodies().len() as u32;
        let pairs = (0..folk).flat_map(|a| (0..folk).filter(move |&b| a != b).map(move |b| (a, b)));
        Bonds(pairs.map(|(a, b)| i32::from(town.soc.minds.relation(kernel::PersonId(a), kernel::PersonId(b)).liking)).collect())
    }

    /// `bonds pairs=<n> liking_start=<sum> liking_end=<sum> warmer=<n> colder=<n> worst=<n>`: the sums over all pairs, how many
    /// moved by 5 or more, and the largest fall.
    fn line_against(&self, end: &Bonds) -> String {
        let moved: Vec<i32> = self.0.iter().zip(&end.0).map(|(a, b)| b - a).collect();
        format!("bonds pairs={} liking_start={} liking_end={} warmer={} colder={} worst={}", moved.len(), self.0.iter().sum::<i32>(),
            end.0.iter().sum::<i32>(), moved.iter().filter(|&&d| d >= 5).count(), moved.iter().filter(|&&d| d <= -5).count(), moved.iter().min().unwrap_or(&0))
    }
}

/// `relations hostile_pairs=<n> fearful_pairs=<n> resentful_pairs=<n>`: how many ordered pairs
/// (from, to) among the townsfolk hold hostility, fear or resentment at 50 percent or more.
/// Zero each while the affect model is off.
pub fn relations_line(town: &crate::Town) -> String {
    let folk = town.sim.bodies().len() as u32;
    let at = kernel::Unit::from_percent(RELATION_AT);
    let (mut hostile, mut fearful, mut resentful) = (0u32, 0u32, 0u32);
    for a in 0..folk {
        for b in 0..folk {
            if a == b { continue }
            let Some(r) = town.soc.relation_view(kernel::PersonId(a), kernel::PersonId(b)) else { continue };
            hostile += u32::from(r.hostility >= at);
            fearful += u32::from(r.fear >= at);
            resentful += u32::from(r.resentment >= at);
        }
    }
    format!("relations hostile_pairs={hostile} fearful_pairs={fearful} resentful_pairs={resentful}")
}

/// Prints the metrics of a finished run. `stage` is the script run's log, when there was one.
pub fn report(town: &crate::Town, stage: Option<&crate::chat_script::Stage>) {
    let people = town.sim.world().people.len() as u64;
    let names: Vec<String> = town.sim.world().people.iter().map(|p| p.name.clone()).collect();
    let mut lines = town.metrics.as_ref().map(|c| c.lines.clone()).unwrap_or_default();
    let mut asked = Vec::new();
    if let Some(s) = stage {
        let (chat, q) = read_stage(&s.log, &names, s.day_start / GameTime::DAY);
        lines.extend(chat);
        asked = q;
    }
    let start = town.metrics.as_ref().map_or(0, |c| c.start);
    let span = town.sim.now().0.saturating_sub(start);
    let days = (span / GameTime::DAY + u64::from(!span.is_multiple_of(GameTime::DAY))).max(1);
    measure(&lines, &asked, people, days).print(people, days);
    println!("{}", relations_line(town));
    if let Some(start) = town.metrics.as_ref().and_then(|c| c.bonds.as_ref()) {
        println!("{}", start.line_against(&Bonds::of(town)));
    }
    if town.life.speech_mode() == town::organic::SpeechMode::Organic {
        let t = town.life.chat().motives().tally();
        println!("speech-metrics organic_lines={} with_motive={} motive_share_pm={} silent={} deferred={} refused={}", t.lines, t.motived, pm(u64::from(t.motived), u64::from(t.lines)), t.silent, t.deferred, t.refused);
        let c = town.life.chat().counters();
        println!("speech-metrics replies={} refusals={} curt={} cut_in={}", c.replies, c.refusals, c.curt, c.cut_in);
        if town.life.organic().deceit {
            let l = town.life.lies();
            println!("speech-metrics lies={} found_out={} deny={} understate={} put_off={}", l.len(), l.iter().filter(|x| x.found.is_some()).count(), l.iter().filter(|x| x.how == town::deceit::How::Deny).count(), l.iter().filter(|x| x.how == town::deceit::How::Understate).count(), l.iter().filter(|x| x.how == town::deceit::How::PutOff).count());
        }
        // The share by what the candidate was; lines that came by the reply path have no candidate.
        let said: u32 = t.by_class.iter().sum();
        let mut kinds: Vec<String> = town::motive::Class::ALL.iter().map(|c| format!("{}:{}", c.word(), pm(u64::from(t.by_class[*c as usize]), u64::from(t.lines)))).collect();
        kinds.push(format!("reply:{}", pm(u64::from(t.lines.saturating_sub(said)), u64::from(t.lines))));
        println!("speech-metrics kind_share_pm={}", kinds.join(","));
        usage_lines(town, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(day: u64, speaker: u32, text: &str, motive: bool) -> Line {
        Line { day, speaker, listener: None, text: text.into(), path: Path::LegacyTalk, motive, deliveries: None }
    }

    #[test]
    fn repeats_count_within_seven_days_and_not_beyond() {
        let lines = [line(0, 1, "Fine day.", false), line(7, 1, "Fine day.", false), line(15, 1, "Fine day.", false), line(1, 2, "Fine day.", false)];
        let m = measure(&lines, &[], 3, 16);
        // Day 7 repeats day 0 (7 days apart); day 15 is 8 after day 7, so it does not; speaker 2 is new.
        assert_eq!(m.repeat_pm, 250);
        assert_eq!(m.distinct_pm, 250);
        assert_eq!(m.max_per_resident_day, 1);
        assert_eq!(m.mean_per_resident_day_pm, 4 * 1000 / (3 * 16));
    }

    #[test]
    fn distinct_and_motive_shares_and_busiest_day() {
        let mut chat = line(0, 0, "Two coins.", true);
        chat.path = Path::Chat;
        chat.deliveries = Some(2);
        let mut other = line(0, 0, "Hello.", true);
        other.deliveries = Some(1);
        let lines = [chat, other, line(0, 0, "Hm, hm.", false), line(0, 0, "Hm, hm.", false)];
        let m = measure(&lines, &[], 1, 1);
        assert_eq!((m.distinct_pm, m.no_motive_pm, m.max_per_resident_day), (750, 500, 4));
        assert_eq!((m.deliveries_per_utterance_pm, m.known_deliveries), (1500, 2));
        assert_eq!(measure(&[], &[], 1, 1), Measures::default());
    }

    #[test]
    fn the_stage_log_gives_replies_questions_and_deliveries() {
        let names = vec!["Ada Fen".to_string(), "Bo Rye".to_string()];
        let log: Vec<String> = [
            "script x: the visitor (person 2) stands at The Inn",
            "[08:00:00] visitor Say: \"Good day.\"",
            "    Ada Fen: Responding heard \"Good day.\"",
            "[08:00:03] Ada Fen (Greet): \"Good day.\"",
            "    Bo Rye: Heard heard \"Good day.\"",
            "[08:01:00] visitor Say: \"How much is the bread?\"",
            "[08:01:04] Ada Fen (Tell): \"Two coins.\"",
            "[08:02:00] visitor Say: \"Do you have any moonstone?\"",
            "[08:02:04] Bo Rye (Ask): \"Sorry, what do you mean?\"",
            "[08:03:00] visitor Say: \"Where is the mill?\"",
            "[07:30:00] visitor Say: \"Good morning.\"",
            "[07:30:05] Ada Fen (Greet): \"Good morning.\"",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let (lines, asked) = read_stage(&log, &names, 0);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0].deliveries, Some(1));
        assert!(!lines[0].motive && lines[1].motive && lines[2].motive);
        assert_eq!(lines[3].day, 1);
        let answers: Vec<Answer> = asked.iter().map(|a| a.answer).collect();
        assert_eq!(answers, [Answer::Content, Answer::Clarify, Answer::None]);
        let m = measure(&lines, &asked, 2, 2);
        assert_eq!((m.questions, m.answered_pm, m.clarify_pm, m.unanswered_pm), (3, 333, 333, 333));
        // "Good day." twice in one speaker's own lines is not an exact repeat of a different speaker.
        assert_eq!(m.repeat_pm, 0);
    }

    #[test]
    fn the_option_leaves_the_state_hash_unchanged_and_sees_lines() {
        let run = |on: bool| {
            let mut town = crate::Town::new(&world::Params { seed: 202, ..world::Params::default() }, crate::journal::Journal::off(), None);
            if on { town.enable_metrics(); }
            town.run_days(3);
            let seen = town.metrics.as_ref().map_or(0, |c| c.lines.len());
            (town.hash(), seen)
        };
        let (off, none) = run(false);
        let (on, seen) = run(true);
        assert_eq!(off, on);
        assert_eq!(none, 0);
        assert!(seen > 0, "the old talk should be visible to the driver");
    }

    #[test]
    fn questions_and_clarify_replies_are_told() {
        assert!(is_question("How much?") && is_question("what is your name") && !is_question("Good day."));
        assert!(is_clarify("Sorry, what do you mean?") && !is_clarify("Two coins."));
    }

    #[test]
    fn organic_runs_are_measured_from_the_emissions_and_the_hash_is_unchanged() {
        let run = |on: bool| {
            let mut town = crate::Town::new(&world::Params { seed: 202, ..world::Params::default() }, crate::journal::Journal::off(), None);
            town.enable_living();
            town.enable_organic_speech();
            if on { town.enable_metrics(); }
            town.run_days(1);
            let lines = town.metrics.as_ref().map(|c| c.lines.clone()).unwrap_or_default();
            let said = town.life.chat().totals().0;
            (town.hash(), lines, said)
        };
        let (off, none, _) = run(false);
        let (on, lines, said) = run(true);
        assert_eq!(off, on);
        assert!(none.is_empty());
        assert!(!lines.is_empty() && lines.iter().all(|l| l.path == Path::Organic && l.motive), "the organic lines have motives");
        // Every resident emission was taken: the legacy talk is not counted beside it.
        assert_eq!(lines.len() as u64, said);
        let m = measure(&lines, &[], 30, 1);
        assert_eq!(m.no_motive_pm, 0);
        assert!(m.distinct_speaker_pm >= m.distinct_pm);
    }
}
