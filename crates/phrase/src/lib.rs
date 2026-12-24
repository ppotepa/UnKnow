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
mod announce;
mod style;
use self::style::{dress, level, HEDGE, INTRO};
pub use self::announce::{heed, notice, plain, Heed, Notice};
use self::wording::skeletons;
pub use self::wording::{say_counter, say_trade, say_work, Work};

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
            None => format!("on {}", coming(day, self.today)),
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
    let p = lingua::tongues::english().noun(w, lingua::voice::NounForm::Plural);
    format!("{pre}{p}{rest}")
}

/// A day still to come: its day of the week for the six after today, "Friday week" for the seven after those, else the weeks.
pub fn coming(day: u32, today: u32) -> String {
    let name = kernel::GameTime(u64::from(day) * kernel::GameTime::DAY).weekday().name();
    match day.saturating_sub(today) {
        0..=6 => name.into(),
        7..=13 => format!("{name} week"),
        ahead => format!("{name} in {} weeks", num(ahead / 7)),
    }
}

fn num(n: u32) -> String {
    if n == 0 { n.to_string() } else { lingua::tongues::english().number(n) }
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


#[cfg(test)]
mod tests;
#[cfg(test)]
mod style_tests;
