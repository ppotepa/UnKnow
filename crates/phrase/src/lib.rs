//! Sentences from meaning: a frame (who did what to whom, with what, where,
//! when, held as so, not so, perhaps, wished or asked) is said by rules. The
//! speaker's act, tone, Wits and tension choose a construction around it, and
//! the seed varies the choice. No finished line is stored for a frame; only
//! skeletons for acts that carry none. The module `sentence` turns one frame
//! into one clause.
#![forbid(unsafe_code)]
use kernel::{draw_below, stream, PersonId, PlaceId, Unit};
use talk::{Act, Tone};
use world::{About, Evidence, Stance, Namer, Tension};

mod face;
mod sentence;

use face::{face, Reading};
use know::claim::Claim;

mod wording;
use self::wording::skeletons;
use self::wording::noun_phrase;
pub use self::wording::say_trade;

pub struct Speaker {
    pub id: PersonId,
    pub wits: u8,
    pub warmth: u8,
    pub tension: Tension,
}

/// What is said: an act in a tone, perhaps about a frame, with how the
/// speaker came by it and how sure they are.
pub struct Utterance {
    pub act: Act,
    pub tone: Tone,
    pub claim: Option<Claim>,
    pub evidence: Option<Evidence>,
    pub source: Option<PersonId>,
    pub confidence: Unit,
    pub about: Option<PersonId>,
}

/// Nouns that are not counted, and nouns that do not take a plain -s.
pub(crate) const MASS: [&str; 8] = ["bread", "meat", "ale", "milk", "cheese", "grain", "salt", "honey"];
const HEDGE: [[&str; 2]; 3] = [
    ["maybe", "maybe"],
    ["I am not sure, but", "I think"],
    ["although I cannot be certain,", "if I am not mistaken,"],
];
const INTRO: [[&str; 3]; 6] = [
    ["", "", ""],
    ["hear this", "between us", "keep this to yourself"],
    ["careful", "be careful", "take care"],
    ["yes", "yes, it is so", "it is so, indeed"],
    ["trust me", "you can trust me", "I can vouch for this"],
    ["believe me", "I insist", "I must insist upon this"],
];
const VOC: [&str; 3] = ["friend", "my friend", "my dear friend"];
const FIRM: [&str; 3] = ["look", "mark me", "mark my words"];
const SLY: [&str; 3] = ["heh", "well now", "ah, well now"];

fn takes_claim(act: Act) -> bool {
    use Act::*;
    matches!(act, Tell | Gossip | Warn | Confirm | Deny | Insist | Vouch | Ask)
}

#[derive(Clone, Copy, PartialEq)]
enum Pn {
    I,
    You,
    Other,
}

struct Src {
    lead: String,
    tail: String,
    since: String,
    short: String,
}

pub(crate) struct Cx<'a> {
    f: &'a Utterance,
    sp: &'a Speaker,
    li: PersonId,
    today: u32,
    n: &'a dyn Namer,
    seed: u64,
    /// 0 clipped, 1 plain, 2 wide; 0 as well under high tension.
    lv: usize,
    /// True when a time may come first in a clause.
    front: bool,
}

struct Built {
    ss: Vec<String>,
    /// An opener (intro, hedge or lead) stands at the start of the first sentence.
    opened: bool,
    /// A closer (source tail or coda) stands at the end of the first sentence.
    closed: bool,
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Text without its closing mark, and that mark (a full stop when none).
fn split(s: &str) -> (&str, char) {
    match s.chars().last() {
        Some(p) if matches!(p, '.' | '!' | '?') => (&s[..s.len() - 1], p),
        _ => (s, '.'),
    }
}

/// Joins the non-empty parts with a space.
pub(crate) fn join(parts: &[&str]) -> String {
    parts.iter().filter(|p| !p.is_empty()).copied().collect::<Vec<_>>().join(" ")
}

impl Cx<'_> {
    fn pick(&self, salt: u64, n: u32) -> usize {
        let a = self.sp.id.0 as u64 | (self.li.0 as u64) << 32;
        let b = (self.f.act as u64) << 8 | self.f.tone as u64;
        draw_below(self.seed, stream::VOICE, a, b, salt, n) as usize
    }

    fn pn(&self, id: PersonId) -> Pn {
        if id == self.sp.id {
            Pn::I
        } else if id == self.li {
            Pn::You
        } else {
            Pn::Other
        }
    }

    fn subj(&self, id: PersonId) -> String {
        match self.pn(id) {
            Pn::I => "I".into(),
            Pn::You => "you".into(),
            Pn::Other => self.n.person(id),
        }
    }

    /// The object form; reflexive when it is the subject again.
    fn obj(&self, id: PersonId, subject: PersonId) -> String {
        match (self.pn(id), id == subject) {
            (Pn::I, true) => "myself".into(),
            (Pn::You, true) => "yourself".into(),
            (Pn::Other, true) => "themself".into(),
            (Pn::I, _) => "me".into(),
            (Pn::You, _) => "you".into(),
            _ => self.n.person(id),
        }
    }

    // Stage: the role "when".
    fn when(&self, day: u32) -> String {
        match self.today.checked_sub(day) {
            Some(0) => "today".into(),
            Some(1) => "yesterday".into(),
            Some(d @ 2..=6) => format!("{} days ago", num(d)),
            Some(7..=13) => "a week ago".into(),
            Some(14..=30) => "some weeks ago".into(),
            Some(_) => "long ago".into(),
            None => format!("on day {}", u64::from(day) + 1),
        }
    }

    // Stage: who did what to whom, with place and time when wanted. A time
    // may come first when the frame is a plain statement.
    fn clause(&self, c: &Reading, drop_place: bool, drop_time: bool) -> String {
        let front = self.front && c.mode == Stance::Fact && self.lv > 0 && self.hedge().is_empty() && self.pick(1, 2) == 1;
        let time = match c.time {
            world::Moment::Day(d) if front && !drop_time => self.when(d),
            _ => String::new(),
        };
        if time.is_empty() {
            return self.sentence(c, drop_place, drop_time);
        }
        format!("{time}, {}", self.sentence(c, drop_place, true))
    }

    // Stage: how the speaker knows.
    fn src(&self) -> Src {
        let who = self.f.source.filter(|&s| s != self.sp.id).map(|s| self.subj(s));
        let (lead, tail, since, short): (String, String, String, String) = match (self.f.evidence, who) {
            (None, _) => Default::default(),
            (Some(Evidence::Witnessed), _) => ("I saw".into(), "as I saw for myself".into(), "I saw it myself".into(), "saw it".into()),
            (Some(Evidence::Own), _) => ("I know first-hand".into(), "as I know first-hand".into(), "I know it first-hand".into(), "know it".into()),
            (Some(Evidence::Told), Some(n)) => (format!("{n} told me"), format!("as {n} told me"), format!("{n} told me"), format!("{n} said so")),
            (Some(Evidence::Told), None) => ("I was told".into(), "as I was told".into(), "I was told".into(), "was told".into()),
            (Some(Evidence::Hearsay), Some(n)) => (format!("I heard from {n}"), format!("or so I heard from {n}"), format!("I only heard it from {n}"), format!("heard it from {n}")),
            (Some(Evidence::Hearsay), None) => ("they say".into(), "or so they say".into(), "it is only talk".into(), "just talk".into()),
            (Some(Evidence::Opinion), Some(n)) => (format!("{n} thinks"), format!("or so {n} thinks"), format!("it is only what {n} thinks"), format!("{n} thinks so")),
            (Some(Evidence::Opinion), None) => ("some think".into(), "or so some think".into(), "it is only an opinion".into(), "an opinion".into()),
        };
        Src { lead, tail, since, short }
    }

    // Stage: how sure the speaker is. Empty when sure.
    fn hedge(&self) -> &'static str {
        let c = self.f.confidence.0;
        let kind = if c < 26000 { 0 } else if c < 49000 { 1 } else { return "" };
        HEDGE[self.lv][kind]
    }

    // Stage: an act that does not assert the claim: the claim is what it is about.
    fn other_line(&self, c: &Reading) -> Built {
        let (cl, lv) = (self.clause(c, false, false), self.lv);
        let (inf, act) = (self.infinitive(c), self.f.act);
        let t = |a: &str, b: &str, d: &str| [a, b, d][lv].replace("{c}", &cl);
        let one = |line: String, closed: bool| Built { ss: vec![line], opened: false, closed };
        match (act, inf) {
            (Act::Praise, Some((w, v, bad))) => {
                let adj = if bad { "wrong" } else { "good" };
                let line = [format!("{adj} of {w} to {v}"), format!("it was {adj} of {w} to {v}"), format!("it was truly {adj} of {w} to {v}, and I say so plainly")];
                one(line[lv].clone(), lv == 2)
            }
            (Act::Praise, None) => one(t("glad: {c}", "I am glad that {c}", "I am very glad indeed that {c}"), false),
            (Act::Tease, _) => one(t("{c}, ha", "so {c}, is it?", "so I am to believe that {c}, am I?"), false),
            (Act::Insult, _) => one(t("fool to think {c}", "you are a fool to think that {c}", "you are a tiresome fool to think that {c}"), false),
            (Act::Apologise, _) => one(t("sorry that {c}", "I am sorry that {c}", "I am truly sorry that {c}, and I ask you to forgive me"), lv == 2),
            (Act::Console, _) => one(t("pity that {c}", "it is a pity that {c}", "it is a great pity that {c}, but it will pass"), lv == 2),
            (Act::Threaten, _) => one(t("I know: {c}", "I know that {c}, so take care", "I know that {c}, and you will regret it if you do not take care"), lv > 0),
            (Act::DontKnow, _) => one(t("no idea if {c}", "I do not know whether {c}", "I am afraid I cannot say whether {c}"), false),
            _ => {
                let (h, s) = (self.hedge(), self.src());
                let tail = if lv == 0 { "" } else { &s.tail };
                let said = join(&[h, &cl]);
                Built { ss: vec![self.plain_line().remove(0), if tail.is_empty() { said } else { format!("{said}, {tail}") }], opened: true, closed: false }
            }
        }
    }

    // Stage: choose a construction for a frame and fill it. A question says
    // itself, whatever the act.
    fn claim_line(&self, c: &Reading) -> Built {
        let act = self.f.act;
        if matches!(c.mode, Stance::Asks(_) | Stance::AsksIf) {
            let q = self.clause(c, false, false);
            let line = if self.lv == 2 { format!("tell me, {q}") } else { q };
            return Built { ss: vec![line], opened: self.lv == 2, closed: false };
        }
        if !takes_claim(act) {
            return self.other_line(c);
        }
        let mut k = self.pick(2, 3);
        let cl = self.clause(c, self.lv == 0 && k == 1, self.lv == 0 && k == 0);
        let (s, h) = (self.src(), self.hedge());
        let lv = self.lv;
        if act == Act::Deny || act == Act::Ask {
            let q = if act == Act::Ask { "is it true that" } else { "it is not true that" };
            let line = match lv {
                0 if act == Act::Ask => format!("{cl}?"),
                0 => format!("not true: {cl}"),
                1 if act == Act::Ask => format!("{q} {cl}?"),
                1 => format!("no, {q} {cl}"),
                _ if act == Act::Ask => format!("might I ask whether it is true that {cl}?"),
                _ => format!("I must say plainly that {q} {cl}"),
            };
            return Built { ss: vec![line], opened: act == Act::Deny, closed: false };
        }
        let ix = match act {
            Act::Gossip => 1,
            Act::Warn => 2,
            Act::Confirm => 3,
            Act::Vouch => 4,
            Act::Insist => 5,
            _ => 0,
        };
        // One opener only: a hedge outranks the intro, and so does a "since ..." lead.
        let intro = if h.is_empty() { INTRO[ix][lv] } else { "" };
        if lv == 2 && k == 0 && h.is_empty() && !intro.is_empty() {
            k = 1;
        }
        let coda = match (c.is_deed() && c.mode == Stance::Fact, c.wrong()) {
            (true, true) => "though I wish it were otherwise",
            (true, false) => "and I am glad of it",
            _ => "whatever anyone may say",
        };
        // One closer only: the source tail, else the coda.
        let tag = if s.tail.is_empty() { coda } else { &s.tail };
        let comma = |a: &str, b: &str| if b.is_empty() { a.to_string() } else { format!("{a}, {b}") };
        let since_s = cap(&s.since);
        let hed = join(&[h, &cl]);
        let mut opened = !h.is_empty();
        let (mut out, mut closed): (Vec<String>, bool) = match lv {
            0 if k == 1 && !s.short.is_empty() => (vec![format!("{}: {hed}", s.short)], false),
            0 => (vec![hed, cap(&s.short)], false),
            1 => match k {
                0 if h.is_empty() && !s.lead.is_empty() => (vec![format!("{} that {cl}", s.lead)], false),
                2 => (vec![hed, since_s], false),
                _ => (vec![comma(&hed, &s.tail)], !s.tail.is_empty()),
            },
            _ => match k {
                0 if h.is_empty() => {
                    opened = true;
                    let lead = if s.since.is_empty() { "as far as I can tell".to_string() } else { format!("since {}", s.since) };
                    (vec![format!("{lead}, I can tell you that {cl}")], false)
                }
                0 => (vec![comma(&hed, &s.tail)], !s.tail.is_empty()),
                1 if h.is_empty() && !s.lead.is_empty() => (vec![format!("{} that {cl}, {coda}", s.lead)], true),
                1 => (vec![comma(&hed, tag)], true),
                _ => (vec![comma(&hed, coda), since_s], true),
            },
        };
        out.retain(|x| !x.is_empty());
        if !intro.is_empty() {
            if lv == 0 {
                out.insert(0, intro.to_string());
                closed = false;
            } else {
                out[0] = format!("{intro}, {}", out[0]);
            }
            opened = true;
        }
        Built { ss: out, opened, closed }
    }
    // Stage: choose a skeleton for an act without a claim.
    fn plain_line(&self) -> Vec<String> {
        let about = self.f.about.filter(|&p| p != self.sp.id && p != self.li);
        let all = skeletons(self.f.act);
        let mut el: Vec<&str> = all.iter().copied().filter(|s| s.contains("{a}") == about.is_some()).collect();
        if el.is_empty() {
            el = all.iter().copied().filter(|s| !s.contains("{a}")).collect();
        }
        let k = el.len();
        let ix = match self.lv {
            0 => 0,
            2 => k - 1,
            _ if k > 2 => 1 + self.pick(3, k as u32 - 2),
            _ => k - 1,
        };
        let name = about.map(|a| self.n.person(a)).unwrap_or_default();
        vec![el[ix].replace("{a}", &name).replace("{s}", &self.n.person(self.sp.id))]
    }
}

/// The wits level (0 clipped, 1 plain, 2 wide) and whether tension shortens.
fn level(sp: &Speaker) -> (usize, bool) {
    let t = &sp.tension;
    let tense = t.anxiety.0.max(t.irritability.0).max(t.suspicion.0) >= 45000;
    (if tense { 0 } else { [0, 0, 0, 0, 1, 1, 1, 1, 2][(sp.wits as usize).min(8)] }, tense)
}

/// Stage: tone, tension, capitals and marks. A tone adds one opener or one
/// closer, and only where the sentence has none yet.
fn dress(mut ss: Vec<String>, b: (bool, bool), tone: Tone, (l, tense): (usize, bool)) -> String {
    let (opened, closed) = b;
    ss.retain(|s| !s.trim().is_empty());
    if ss.is_empty() {
        ss.push("hm".into());
    }
    let echo = split(&ss[0]).0.split(' ').next_back().unwrap_or("").to_string();
    let (core, p) = split(&ss[0]);
    ss[0] = match tone {
        Tone::Warm if !closed => format!("{core}, {}{p}", VOC[l]),
        Tone::Warm if !opened => format!("{}, {core}{p}", VOC[l]),
        Tone::Firm if !opened => format!("{}, {core}{p}", FIRM[l]),
        Tone::Sly if !opened => format!("{}, {core}{p}", SLY[l]),
        _ => ss[0].clone(),
    };
    if tense {
        ss.truncate(2);
        ss.push(format!("{echo}!"));
    }
    let last = ss.len() - 1;
    let done: Vec<String> = ss
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let (t, p) = split(s);
            let p = if p == '.' && tone == Tone::Firm && i == last { '!' } else { p };
            format!("{}{p}", cap(t))
        })
        .collect();
    done.join(" ")
}

/// Builds one line of English for the utterance, from the speaker to the listener.
pub fn say(frame: &Utterance, speaker: &Speaker, listener: PersonId, today: u32, names: &dyn Namer, seed: u64) -> String {
    let (lv, tense) = level(speaker);
    let cx = Cx { f: frame, sp: speaker, li: listener, today, n: names, seed, lv, front: true };
    let b = match &frame.claim {
        Some(c) => cx.claim_line(&face(c)),
        None => Built { ss: cx.plain_line(), opened: false, closed: false },
    };
    dress(b.ss, (b.opened, b.closed), frame.tone, (lv, tense))
}

/// What is traded: a singular name ("loaf", "pair of boots", "bread"), how many, and the price in coins for all of them.
pub struct Thing<'a> { pub name: &'a str, pub count: u16, pub price: Option<u32> }

/// Pluralises the head of an English noun phrase, preserving its complement.
pub fn plural(name: &str) -> String {
    let (head, rest) = name.find(" of ").map_or((name, ""), |i| name.split_at(i));
    let (pre, w) = head.rfind(' ').map_or(("", head), |i| head.split_at(i + 1));
    let p = lingua::english::morph::noun_form(w, lingua::english::morph::NForm::Plural);
    format!("{pre}{p}{rest}")
}

fn num(n: u32) -> String {
    if n == 0 { n.to_string() } else { lingua::english::say_number(n) }
}

fn coins(p: u32) -> String {
    match p {
        0 => "nothing".into(),
        1 => "one coin".into(),
        _ => format!("{} coins", num(p)),
    }
}

fn trade_mass(name: &str) -> bool {
    !name.contains(" of ") && name.split_whitespace().last().is_some_and(|head| MASS.contains(&head))
}

/// A greeting by name to someone who stands higher than the speaker.
pub fn greet_up(to: &str, seed: u64) -> String {
    const UP: [&str; 4] = ["Good day to you, {n}.", "Well met, {n}. I hope you keep well.", "{n}! A good day to you.", "Your health, {n}."];
    UP[draw_below(seed, stream::VOICE, 0x4752_4545, 0, 0, 4) as usize].replace("{n}", to)
}

/// Who people listen to, as one person sees it: the first and second by
/// standing, who speaks for the town, and whether the speaker doubts the first.
pub struct Heed {
    pub first: PersonId,
    pub second: Option<PersonId>,
    pub office: Option<PersonId>,
    pub doubt: bool,
}

/// The answer to "who do people listen to here?" from `speaker`.
pub fn heed(h: &Heed, speaker: PersonId, names: &dyn Namer, seed: u64) -> String {
    let n = |p: PersonId| if p == speaker { "me".to_string() } else { names.person(p) };
    let k = draw_below(seed, stream::VOICE, 0x4845_4544, 0, 0, 2) as usize;
    let mut out = match (h.first == speaker, h.second) {
        (true, Some(b)) => format!("{} Folk here come to me, mostly; after me, to {}.", ["Well,", "If I may say so,"][k], n(b)),
        (true, None) => "Folk here come to me, mostly.".to_string(),
        (false, Some(b)) => [format!("Most here listen to {}, and after that to {}.", n(h.first), n(b)), format!("Ask anyone: {} has the town's ear, then {}.", n(h.first), n(b))][k].clone(),
        (false, None) => format!("Most here listen to {}.", n(h.first)),
    };
    match h.office {
        Some(o) if o == h.first => out.push_str([" They speak for the town as well.", " I speak for the town as well."][(o == speaker) as usize]),
        Some(o) if o == speaker => out.push_str(" I speak for the town, but that is not the same thing."),
        Some(o) => out.push_str(&format!(" {} speaks for the town, but that is not the same thing.", n(o))),
        None => {}
    }
    if h.doubt {
        out.push_str(" Not that I would.");
    }
    out
}

/// One entry of a notice board, as facts. `notice` words it. The board speaks
/// to nobody in particular: every person is named, none is "I" or "you".
#[derive(Clone, PartialEq, Eq)]
pub enum Notice {
    /// The town's trouble: a boar ruining the fields by a place, since a day.
    Trouble { place: PlaceId, since: u32 },
    /// A frame the board states as fact: a deed or an incident.
    Fact(Box<Claim>),
    /// A frame the town's talk holds strongly, given as talk.
    Talk(Box<Claim>),
    /// Two people quarrelled on a day.
    Quarrel { a: PersonId, b: PersonId, day: u32 },
    /// The price of one of an item at a place moved between yesterday and today.
    Price { item: &'static str, place: PlaceId, before: u32, now: u32 },
    /// What the town's common stores hold, in days of food.
    Stores { days: u16 },
    /// A place keeps these opening hours.
    Hours { place: PlaceId, open: u8, close: u8 },
    /// Nothing out of the ordinary happened on a day.
    Quiet { day: u32 },
    /// How many people live in the town.
    Folk { count: u16 },
}

/// Printed as it was when it held a frame: a claim shows its view, so every text that digests a
/// board note keeps its bytes (the view goes with 4L1h, and the pins are re-recorded then).
impl std::fmt::Debug for Notice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Notice::Trouble { place, since } => f.debug_struct("Trouble").field("place", place).field("since", since).finish(),
            Notice::Fact(c) => f.debug_tuple("Fact").field(c).finish(),
            Notice::Talk(c) => f.debug_tuple("Talk").field(c).finish(),
            Notice::Quarrel { a, b, day } => f.debug_struct("Quarrel").field("a", a).field("b", b).field("day", day).finish(),
            Notice::Price { item, place, before, now } => f.debug_struct("Price").field("item", item).field("place", place).field("before", before).field("now", now).finish(),
            Notice::Stores { days } => f.debug_struct("Stores").field("days", days).finish(),
            Notice::Hours { place, open, close } => f.debug_struct("Hours").field("place", place).field("open", open).field("close", close).finish(),
            Notice::Quiet { day } => f.debug_struct("Quiet").field("day", day).finish(),
            Notice::Folk { count } => f.debug_struct("Folk").field("count", count).finish(),
        }
    }
}

impl Notice {
    /// `Notice::Fact` of a claim.
    pub fn fact(c: &Claim) -> Notice {
        Notice::Fact(Box::new(c.clone()))
    }

    /// `Notice::Talk` of a claim.
    pub fn talk(c: &Claim) -> Notice {
        Notice::Talk(Box::new(c.clone()))
    }

    /// The claim of a `Fact` or a `Talk`; none for the other kinds.
    pub fn claim(&self) -> Option<&Claim> {
        match self {
            Notice::Fact(c) | Notice::Talk(c) => Some(c),
            _ => None,
        }
    }
}

impl Utterance {
    /// This utterance about a claim.
    pub fn with_claim(mut self, c: &Claim) -> Utterance {
        self.claim = Some(c.clone());
        self
    }

    /// The claim this utterance is about, if any.
    pub fn claim_of(&self) -> Option<&Claim> {
        self.claim.as_ref()
    }
}

/// Nobody: the board's voice, which is neither speaker nor listener of any line.
const BOARD: PersonId = PersonId(u32::MAX - 1);

/// One line for the notice board, in plain words that fit one or two rows.
pub fn notice(n: &Notice, today: u32, names: &dyn Namer, seed: u64) -> String {
    let frame = Utterance { act: Act::Tell, tone: Tone::Plain, claim: None, evidence: None, source: None, confidence: Unit::ONE, about: None };
    let sp = Speaker { id: BOARD, wits: 5, warmth: 5, tension: Tension::default() };
    let cx = Cx { f: &frame, sp: &sp, li: PersonId(u32::MAX), today, n: names, seed, lv: 1, front: true };
    let k = draw_below(seed, stream::VOICE, 0x4E4F_5449, 0, today as u64, 2);
    let line = match n {
        &Notice::Trouble { place, since } => {
            let when = cx.when(since);
            [format!("A boar is ruining the fields by {}. It was first seen {when}", names.place(place)),
             format!("Beware: a boar is loose in the fields by {}, first seen {when}", names.place(place))][k as usize].clone()
        }
        Notice::Fact(c) => cx.clause(&face(c), false, false),
        Notice::Talk(c) => format!("{}: {}", ["It is said", "Talk in the town has it"][k as usize], cx.clause(&face(c), false, false)),
        &Notice::Quarrel { a, b, day } => format!("{} and {} quarrelled {}", names.person(a), names.person(b), cx.when(day)),
        &Notice::Price { item, place, before, now } => {
            let (way, article) = (if now > before { "up" } else { "down" }, if item.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" });
            format!("{article} {item} costs {} at {}, {way} from {}", coins(now), names.place(place), num(before))
        }
        &Notice::Stores { days } => match days {
            0 => "The common stores are empty".to_string(),
            1 => "The common stores hold food for one more day".to_string(),
            d => format!("The common stores hold food for about {} days", num(d as u32)),
        },
        &Notice::Hours { place, open, close } => format!("{} is open from {open}:00 to {close}:00", names.place(place)),
        &Notice::Quiet { day } => format!("Nothing out of the ordinary was reported {}", cx.when(day)),
        &Notice::Folk { count } => format!("{} people live in the town", num(count as u32)),
    };
    format!("{}.", cap(split(&line).0))
}

/// A claim said plainly by nobody in particular, as one sentence: "Someone
/// was attacked outside the town, not long ago." Every mode and every level
/// of detail; a question ends in a question mark.
pub fn plain(c: &Claim, today: u32, names: &dyn Namer) -> String {
    let f = &face(c);
    let frame = Utterance { act: Act::Tell, tone: Tone::Plain, claim: Some(c.clone()), evidence: None, source: None, confidence: Unit::ONE, about: None };
    let sp = Speaker { id: BOARD, wits: 5, warmth: 5, tension: Tension::default() };
    let cx = Cx { f: &frame, sp: &sp, li: PersonId(u32::MAX), today, n: names, seed: 0, lv: 1, front: false };
    let line = cx.sentence(f, false, false);
    let (core, mark) = split(&line);
    format!("{}{mark}", cap(core))
}

#[cfg(test)]
mod tests;
