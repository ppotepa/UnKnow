//! `--pairs PATH` (packet 7L6): training pairs written at the end of each simulated day. Read-only:
//! nothing here reads or changes the town, so a run with and without it has the same hash, and the
//! option is off by default.
//!
//! Each line is one pair, five tab-separated fields. The first two are the pair, MCL and text; the
//! other three say what the reader made of the text.
//!
//! - `composer MCL TEXT STATUS READING`: a message of the seeded generator (the attributes, the
//!   fillers and the acts of the gate, with joins), said by the composer in a seeded setting and
//!   register, then read back by the reader. `STATUS` is `read` (the same message back), `content`
//!   (the same but for the head's certainty and source) or `unread` (another message, or no reading):
//!   an unread text is written and marked, never dropped. `READING` is the MCL the reader gives back,
//!   or `none`.
//! - `typed READING LINE STATUS REPAIR`: a line of the typed-line log (`docs/chat-english-baseline.tsv`,
//!   each line written once per run, on day `index mod days + 1`) with the MCL of its first reading
//!   (`none` when it has none), `reading` or `none`, and the repair it needs (`-` when none):
//!   `unknown:WORD`, `class:WORD`, `referent`, `ambiguous-referent`, `which-offer` or `ambiguous`.
//!
//! Each day holds [`PER_DAY`] composer lines. The generator is seeded by the run's seed and the day,
//! so the same seed and days give the same file.

use crate::sample_rng::Rng;
use std::fs::File;
use std::io::{self, BufWriter, Write};

use lingua::english::speech::heard as reading_to_mcl;
use lingua::voice::Style;
use lingua::english::constructions::say_set;
use lingua::voice::{nobody, Setting};
use lingua::marks::{Daypart, Register};
use lingua::speech_plan::{LanguageContext, Repair};
use lingua::english::{repair, Engine, LanguageEngine};
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{Act, Aspect, Attrs, Certainty, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense};

/// Composer lines written each day.
pub const PER_DAY: usize = 20;

/// The typed-line log: the lines the reader was measured on, with the readings and repairs of the time.
const TYPED: &str = include_str!("../../../docs/chat-english-baseline.tsv");

/// Whether a composed text reads back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// The same message back.
    Read,
    /// The same but for the head's certainty and source.
    Content,
    /// Another message, or no reading at all.
    Unread,
}

impl Status {
    fn word(self) -> &'static str {
        match self {
            Status::Read => "read",
            Status::Content => "content",
            Status::Unread => "unread",
        }
    }
}

/// One composer pair: the message, the text said for it, and the message read back.
#[derive(Clone, Debug)]
pub struct Pair {
    pub msg: Message,
    pub text: String,
    pub status: Status,
    pub reading: Option<Message>,
}

/// The counts of a day, or of a run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub composer: usize,
    pub read: usize,
    pub content: usize,
    pub unread: usize,
    /// Messages the composer has no words for, counted and not written.
    pub gaps: usize,
    pub typed: usize,
    pub typed_with_reading: usize,
}

impl Counts {
    fn add(&mut self, o: Counts) {
        self.composer += o.composer;
        self.read += o.read;
        self.content += o.content;
        self.unread += o.unread;
        self.gaps += o.gaps;
        self.typed += o.typed;
        self.typed_with_reading += o.typed_with_reading;
    }
}

/// The file being written and the counts so far.
pub struct PairsLog {
    out: BufWriter<File>,
    seed: u64,
    days: u32,
    typed: Vec<String>,
    counts: Counts,
}

impl PairsLog {
    /// Creates the file; an existing file is refused.
    pub fn create(path: &str, seed: u64, days: u32) -> io::Result<PairsLog> {
        Ok(PairsLog { out: BufWriter::new(File::create_new(path)?), seed, days, typed: typed_lines(), counts: Counts::default() })
    }

    /// Writes the pairs of `day` (1-based).
    pub fn append(&mut self, day: u32) -> io::Result<()> {
        let c = write_day(&mut self.out, self.seed, day, self.days, &self.typed)?;
        self.counts.add(c);
        Ok(())
    }

    /// Flushes the file and prints the counts of the run.
    pub fn finish(mut self) -> io::Result<()> {
        self.out.flush()?;
        let c = self.counts;
        println!(
            "pairs seed {} days {}: composer {} (read {}, content {}, unread {}, gaps {}); typed {} ({} with a reading)",
            self.seed, self.days, c.composer, c.read, c.content, c.unread, c.gaps, c.typed, c.typed_with_reading
        );
        Ok(())
    }
}

/// The typed lines of the log, in file order (the header and blank lines left out).
pub fn typed_lines() -> Vec<String> {
    TYPED.lines().skip(1).filter_map(|l| l.split('\t').nth(1)).map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect()
}

fn day_rng(seed: u64, day: u32) -> Rng {
    Rng(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ u64::from(day).wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

fn concepts_of(class: Class) -> Vec<Concept> {
    (0..legend::CONCEPTS.len() as u16).map(Concept).filter(|c| legend::entry(*c).class == class).collect()
}

/// A filler for a role: an entity, a description or a number, drawn from the pool of the role.
fn filler(role: Role, rng: &mut Rng) -> Node {
    let desc = |c: Concept, given: bool, count: Option<u16>| Node::En(Ent::Desc { concept: c, count, qualities: vec![], of: None, given });
    let pick = |rng: &mut Rng, class: Class| {
        let cs = concepts_of(class);
        cs[rng.below(cs.len())]
    };
    match role {
        Role::Beneficiary | Role::Side | Role::Agent | Role::Patient | Role::Recipient | Role::Source => match rng.below(6) {
            0 => Node::En(Ent::Speaker),
            1 => Node::En(Ent::Addressee),
            2 => Node::En(Ent::Person(1)),
            3 => Node::En(Ent::Person(2)),
            4 => desc(pick(rng, Class::Person), true, None),
            _ => desc(pick(rng, Class::Person), false, None),
        },
        Role::Theme | Role::Instrument | Role::Topic | Role::Cause | Role::Purpose => match rng.below(5) {
            0 => desc(pick(rng, Class::Thing), false, None),
            1 => desc(pick(rng, Class::Thing), true, None),
            2 => desc(pick(rng, Class::Thing), false, Some(2)),
            3 => Node::En(Ent::Thing(1)),
            _ => desc(pick(rng, Class::Material), false, None),
        },
        Role::Place | Role::Goal => match rng.below(3) {
            0 => desc(pick(rng, Class::Place), true, None),
            1 => Node::En(Ent::Place(1)),
            _ => Node::En(Ent::Unknown),
        },
        Role::Time | Role::Until => desc(pick(rng, Class::Time), false, None),
        Role::Quality => {
            if rng.below(2) == 0 {
                desc(pick(rng, Class::Quality), false, None)
            } else {
                desc(pick(rng, Class::Feeling), false, None)
            }
        }
        Role::Amount => Node::Nu { n: 2 + rng.below(3) as u32, coins: rng.below(2) == 0 },
    }
}

/// Attributes drawn from the gate's sets: tense, aspect, negation and modality.
fn attrs(rng: &mut Rng) -> Attrs {
    let tense = [None, Some((Tense::Now, None)), Some((Tense::Past, None)), Some((Tense::Future, None))][rng.below(4)];
    let aspect = [None, Some(Aspect::State), Some(Aspect::Ongoing), Some(Aspect::Done), Some(Aspect::Habit)][rng.below(5)];
    let modality = [Modality::None, Modality::Can, Modality::Must, Modality::Should, Modality::May, Modality::Intend][rng.below(6)];
    Attrs { tense, aspect, negative: rng.below(3) == 0, modality }
}

/// One event with the roles its signature needs, root first; the leaves follow with ids from 1.
fn event_nodes(rng: &mut Rng) -> Option<Vec<Node>> {
    let events = concepts_of(Class::Event);
    let concept = events[rng.below(events.len())];
    let sig = legend::signature(concept);
    let mut roles = Vec::new();
    let mut leaves = Vec::new();
    for alt in &sig.needs {
        let role = *alt.first()?;
        if role == Role::Topic {
            return None;
        }
        leaves.push(filler(role, rng));
        roles.push((role, NodeId(leaves.len() as u8)));
    }
    let mut nodes = vec![Node::Ev { concept, roles, attrs: attrs(rng) }];
    nodes.extend(leaves);
    Some(nodes)
}

/// Moves the node ids of an event's nodes by `base`, as they sit later in a larger table.
fn shift(nodes: Vec<Node>, base: u8) -> Vec<Node> {
    nodes
        .into_iter()
        .map(|n| match n {
            Node::Ev { concept, roles, attrs } => Node::Ev { concept, roles: roles.into_iter().map(|(r, id)| (r, NodeId(id.0 + base))).collect(), attrs },
            other => other,
        })
        .collect()
}

/// Two events joined by an operator.
fn joined(rng: &mut Rng) -> Option<Vec<Node>> {
    let op = [Op::And, Op::Or, Op::Because, Op::Before, Op::After][rng.below(5)];
    let a = event_nodes(rng)?;
    let b = event_nodes(rng)?;
    let base_b = 1 + a.len() as u8;
    let mut nodes = vec![Node::Op { op, args: vec![NodeId(1), NodeId(base_b)] }];
    nodes.extend(shift(a, 1));
    nodes.extend(shift(b, base_b));
    Some(nodes)
}

/// A message of the generator: an act, and one event or two joined ones.
fn generate(rng: &mut Rng) -> Option<Message> {
    let acts: Vec<Act> = Act::ALL.iter().copied().filter(|a| *a != Act::NotUnderstood).collect();
    let act = acts[rng.below(acts.len())];
    let nodes = if rng.below(4) == 0 { joined(rng)? } else { event_nodes(rng)? };
    let certainty = [Certainty::Sure, Certainty::Sure, Certainty::Think, Certainty::Heard, Certainty::Guess, Certainty::DontKnow][rng.below(6)];
    let source = if rng.below(4) == 0 { Source::Saw } else { Source::None };
    let mut m = Message { act, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty, source, nodes, names: vec![] };
    if act == Act::AskWh {
        if let Some(i) = m.nodes.iter().position(|n| matches!(n, Node::En(_))) {
            m.nodes[i] = Node::En(Ent::Asked);
        }
    }
    Some(m)
}

fn setting(rng: &mut Rng) -> Setting {
    Setting {
        // 0 is the usual greeting of the part of the day; 1 and on number the greetings of the package.
        greeting: rng.below(lingua::voice::GREETINGS.len() + 1) as u8,
        item: rng.below(2) as u8,
        daypart: [None, Some(Daypart::Morning), Some(Daypart::Day), Some(Daypart::Evening)][rng.below(4)],
        addressee: if rng.below(2) == 0 { None } else { Some("Ana".to_string()) },
        idiom: Default::default(),
        profile: Default::default(),
        here: None,
    }
}

fn register(rng: &mut Rng) -> Register {
    [Register::Plain, Register::Warm, Register::Curt, Register::Polite][rng.below(4)]
}

/// The message with its certainty and source set aside.
fn content_only(m: &Message) -> Message {
    Message { certainty: Certainty::Sure, source: Source::None, ..m.clone() }
}

/// Whether two messages cover each other.
fn same(x: &Message, y: &Message) -> bool {
    x.covers(y) && y.covers(x)
}

/// The status of a text against the message said for it, by the reader's first reading.
pub fn fate(msg: &Message, text: &str, cx: &LanguageContext) -> (Status, Option<Message>) {
    let canon = msg.canonical();
    let Some(r) = Engine.analyze(text, cx).readings.into_iter().next() else { return (Status::Unread, None) };
    let (back, _) = reading_to_mcl(&r);
    let status = if back.act == canon.act && same(&canon, &back) {
        Status::Read
    } else if back.act == canon.act && same(&content_only(&canon), &content_only(&back)) {
        Status::Content
    } else {
        Status::Unread
    };
    (status, Some(back))
}

/// The composer pairs of a day: [`PER_DAY`] messages the composer has words for, and the number
/// of messages it has none for.
pub fn composer_pairs(seed: u64, day: u32) -> (Vec<Pair>, usize) {
    let cx = LanguageContext::everything();
    let mut rng = day_rng(seed, day);
    let (mut out, mut gaps, mut tries) = (Vec::new(), 0, 0);
    while out.len() < PER_DAY && tries < PER_DAY * 10 {
        tries += 1;
        let Some(msg) = generate(&mut rng) else { continue };
        if msg.validate().is_err() {
            continue;
        }
        let set = setting(&mut rng);
        let reg = register(&mut rng);
        let style = Style { contract: rng.below(2) == 0 };
        let who = lingua::voice::Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &nobody };
        let text = match say_set(&msg, &who, style, reg, &set) {
            Ok(t) => t,
            Err(_) => {
                gaps += 1;
                continue;
            }
        };
        let (status, reading) = fate(&msg, &text, &cx);
        out.push(Pair { msg, text, status, reading });
    }
    (out, gaps)
}

fn tab_free(s: &str) -> String {
    s.chars().map(|c| if matches!(c, '\t' | '\n' | '\r') { ' ' } else { c }).collect()
}

/// The repair a typed line needs before its reading can be used, as one word.
fn repair_word(r: &Repair, line: &str) -> String {
    let span = |(s, e): (usize, usize)| line.get(s..e).unwrap_or("?").to_string();
    match r {
        Repair::UnknownWord(s) => format!("unknown:{}", span(*s)),
        Repair::ClassWord(s) => format!("class:{}", span(*s)),
        Repair::UnresolvedReferent => "referent".to_string(),
        Repair::AmbiguousReferent => "ambiguous-referent".to_string(),
        Repair::WhichOffer(_) => "which-offer".to_string(),
        Repair::Ambiguous(_) => "ambiguous".to_string(),
    }
}

/// The typed lines of a day: index `i` of the log goes on day `i mod days + 1`.
fn typed_rows(typed: &[String], day: u32, days: u32, counts: &mut Counts) -> Vec<String> {
    let cx = LanguageContext::everything();
    let mut out = Vec::new();
    for (i, line) in typed.iter().enumerate() {
        if (i as u32) % days.max(1) != day - 1 {
            continue;
        }
        let a = Engine.analyze(line, &cx);
        let fixed = repair(&a, &[]).map_or_else(|| "-".to_string(), |r| repair_word(&r, line));
        let (mcl, status) = match a.readings.first() {
            Some(r) => {
                counts.typed_with_reading += 1;
                (tab_free(&reading_to_mcl(r).0.spell()), "reading")
            }
            None => ("none".to_string(), "none"),
        };
        counts.typed += 1;
        out.push(format!("typed\t{mcl}\t{}\t{status}\t{fixed}", tab_free(line)));
    }
    out
}

/// Writes the pairs of one day to `out` and returns their counts.
pub fn write_day(out: &mut impl Write, seed: u64, day: u32, days: u32, typed: &[String]) -> io::Result<Counts> {
    let mut counts = Counts::default();
    let (pairs, gaps) = composer_pairs(seed, day);
    counts.gaps = gaps;
    for p in &pairs {
        counts.composer += 1;
        match p.status {
            Status::Read => counts.read += 1,
            Status::Content => counts.content += 1,
            Status::Unread => counts.unread += 1,
        }
        let reading = p.reading.as_ref().map_or_else(|| "none".to_string(), |r| tab_free(&r.spell()));
        writeln!(out, "composer\t{}\t{}\t{}\t{reading}", tab_free(&p.msg.canonical().spell()), tab_free(&p.text), p.status.word())?;
    }
    for row in typed_rows(typed, day, days, &mut counts) {
        writeln!(out, "{row}")?;
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(seed: u64, days: u32) -> Vec<u8> {
        let typed = typed_lines();
        let mut out = Vec::new();
        for day in 1..=days {
            write_day(&mut out, seed, day, days, &typed).unwrap();
        }
        out
    }


    mod slow {
        use super::*;

        #[test]
        fn the_same_seed_gives_the_same_file() {
            let mut files = golden::par(vec![3u64, 3, 4], |seed| bytes(seed, 4));
            let c = files.pop().unwrap();
            let b = files.pop().unwrap();
            let a = files.pop().unwrap();
            assert_eq!(a, b);
            assert_ne!(a, c, "another seed gives other pairs");
            assert!(!a.is_empty());
        }

        /// Two arms that differ only in the length of the run have different opportunity windows for the typed lines, but the
        /// composer pairs of a day are the same: the window is diagnosis of where a typed line falls, not earned evidence.
        #[test]
        fn the_opportunity_window_moves_the_typed_lines_and_never_the_composer_pairs() {
            // Every assertion here reads the first day alone, so each window writes that day once; the two are written at
            // once (decision 309).
            let mut days_one = golden::par(vec![2u32, 5], |days| {
                let mut out = Vec::new();
                write_day(&mut out, 3, 1, days, &typed_lines()).unwrap();
                String::from_utf8(out).unwrap()
            });
            let long_day = days_one.pop().unwrap();
            let short_day = days_one.pop().unwrap();
            let composer = |day: &str| -> Vec<String> { day.lines().filter(|l| l.starts_with("composer\t")).take(PER_DAY).map(str::to_string).collect() };
            let (short, long) = (composer(&short_day), composer(&long_day));
            assert_eq!(short.len(), PER_DAY, "the first day holds its composer lines");
            assert_eq!(short, long, "the first day's composer pairs do not depend on the run's length");
            let typed = |day: &str| day.lines().filter(|l| l.starts_with("typed\t")).count();
            let (two, five) = (typed(&short_day), typed(&long_day));
            assert!(two > 0 && five > 0, "both windows hold typed lines on day 1: {two} {five}");
            assert!(two > five, "a shorter run puts more typed lines on each day: {two} against {five}");
        }

        #[test]
        fn every_typed_line_is_written_once_over_the_run() {
            let typed = typed_lines();
            assert!(typed.len() > 100, "the typed-line log is read: {}", typed.len());
            let days = 7;
            let mut total = Counts::default();
            let mut sink = Vec::new();
            let typed_ref = &typed;
            for (counts, part) in golden::par((1..=days).collect::<Vec<u32>>(), |day| {
                let mut part = Vec::new();
                let counts = write_day(&mut part, 1, day, days, typed_ref).unwrap();
                (counts, part)
            }) {
                total.add(counts);
                sink.extend_from_slice(&part);
            }
            assert_eq!(total.typed, typed.len());
            // A typed line is written once: its row is in the file once and only once.
            let text = String::from_utf8(sink).unwrap();
            let typed_rows = text.lines().filter(|l| l.starts_with("typed\t")).count();
            assert_eq!(typed_rows, typed.len());
        }

        #[test]
        fn every_composed_text_reads_back_or_is_marked() {
            let cx = LanguageContext::everything();
            let (pairs, _) = composer_pairs(1, 1);
            assert_eq!(pairs.len(), PER_DAY, "the day holds its lines");
            for p in &pairs {
                // The status is recomputed from the message and the text, not taken from the pair.
                let (status, _) = fate(&p.msg, &p.text, &cx);
                assert_eq!(status, p.status, "{:?}", p.text);
                match p.status {
                    Status::Read | Status::Content => assert!(p.reading.is_some(), "a text that reads back has a reading: {:?}", p.text),
                    Status::Unread => {}
                }
            }
        }
    }
}
