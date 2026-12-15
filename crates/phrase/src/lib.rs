//! Sentences from meaning: a frame (who did what to whom, with what, where,
//! when, held as so, not so, perhaps, wished or asked) is said by rules. The
//! speaker's act, tone, Wits and tension choose a construction around it, and
//! the seed varies the choice. No finished line is stored for a frame; only
//! skeletons for acts that carry none. The module `sentence` turns one frame
//! into one clause.
#![forbid(unsafe_code)]
use kernel::{draw_below, stream, PersonId, PlaceId, Unit};
use talk::{Act, Tone};
use world::{About, Evidence, Mode, Names, Tension};

mod face;
mod sentence;

use face::{face, Reading};
use know::claim::Claim;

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

pub(crate) const NUMS: [&str; 12] = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
/// Nouns that are not counted, and nouns that do not take a plain -s.
pub(crate) const MASS: [&str; 8] = ["bread", "meat", "ale", "milk", "cheese", "grain", "salt", "honey"];
const IRR: [[&str; 2]; 12] = [["loaf", "loaves"], ["knife", "knives"], ["wolf", "wolves"], ["leaf", "leaves"], ["shelf", "shelves"], ["man", "men"],
    ["woman", "women"], ["child", "children"], ["foot", "feet"], ["tooth", "teeth"], ["sheep", "sheep"], ["potato", "potatoes"]];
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

/// Skeletons for acts without a claim, lowest Wits first; `{a}` is the person
/// spoken about, `{s}` the speaker's name. Those with `{a}` are used only when
/// the frame has someone to speak about.
fn skeletons(act: Act) -> &'static [&'static str] {
    use Act::*;
    match act {
        Greet => &["hello", "good day", "good day to you", "it is good to see you"],
        TakeLeave => &["bye", "goodbye", "I must be going", "I must take my leave of you"],
        Introduce => &["{s}", "I am {s}", "my name is {s}", "I do not think we have met; I am {s}",
            "know {a}?", "have you met {a}?", "have you made the acquaintance of {a}?"],
        Ask => &["news?", "what is the news?", "what news is there today?", "would you share the news with me?",
            "{a}?", "what of {a}?", "what do you know of {a}?", "would you tell me what you know of {a}?"],
        Tell => &["listen", "I have something to say", "I have something to tell you", "I think you should hear me out"],
        Confirm => &["yes", "indeed", "yes, you are right", "indeed, you are quite right"],
        Deny => &["no", "no, you are wrong", "no, you are mistaken", "I must say you are mistaken"],
        DontKnow => &["no idea", "I do not know", "I am afraid I cannot say", "I wish I could help, but I cannot say",
            "not {a}", "I do not know {a}", "I know nothing of {a}", "I am afraid I know nothing of {a}"],
        Gossip => &["hear anything?", "have you heard the talk?", "there is talk in the town", "there is talk about, if you care to hear it",
            "{a}, eh?", "have you heard about {a}?", "people are talking about {a}", "there is talk about {a}, if you care to hear it"],
        Warn => &["careful", "be careful", "take care, there is trouble about", "you would do well to be careful",
            "watch {a}", "be careful of {a}", "take care around {a}", "you would do well to be wary of {a}"],
        Vouch => &["trust me", "you can trust me", "you may rely on me", "I give you my word",
            "{a} is good", "you can rely on {a}", "I would vouch for {a} myself", "I will vouch for {a}, and gladly"],
        Request => &["help me", "could you help me?", "could you help me with something?", "I wonder whether you could help me"],
        Offer => &["need help?", "can I help you?", "may I be of help to you?", "is there anything I can do for you?"],
        Accept => &["yes", "very well", "all right, I accept", "I accept, and gladly"],
        Refuse => &["no", "I will not", "I am afraid I cannot", "I must refuse, and I am sorry for it"],
        Promise => &["I will", "I promise", "I promise you I will", "you have my word, and I will keep it"],
        Give => &["gladly", "I give gladly", "I give you what I can", "I give freely, and I ask nothing in return"],
        Thank => &["thanks", "thank you", "thank you very much", "I am truly grateful to you"],
        Praise => &["good", "well done", "you have done well", "you have done very well indeed",
            "good for {a}", "{a} is good", "{a} has done well", "{a} is much to be admired"],
        Tease => &["ha", "do you say so, now?", "you are a funny one", "well, you are a funny one, are you not?",
            "{a}, is it?", "ah, {a}, is it?", "and what would {a} say?", "I suppose {a} would laugh"],
        Insult => &["fool", "you are a fool", "you are a fool and a bore", "you are a tiresome fool, and I am done with you",
            "{a} is a fool", "{a} is a fool, and so are you", "{a} is a tiresome fool, as everyone knows"],
        Apologise => &["sorry", "I am sorry", "I am so sorry", "I am truly sorry, and I ask you to forgive me"],
        Console => &["there now", "all will be well", "all will be well, you will see", "I am sorry you are troubled, and all will be well"],
        Insist => &["I insist", "I must insist", "I do insist, and I will not be moved", "I insist, and I say it again: I will not be moved"],
        Threaten => &["careful", "you had better take care", "you had better take care, or you will be sorry",
            "I warn you, you will be sorry if you do not take care"],
        Invite => &["come", "come with me", "will you come along with me?", "I would be glad if you would join me"],
        AskToJoin => &["can I come?", "may I join you?", "would you mind if I joined you?", "I wonder whether I might join you"],
        Dismiss => &["go", "go away", "be off with you", "I have nothing more to say to you; be off"],
    }
}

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
    n: &'a dyn Names,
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
            Some(d @ 2..=6) => format!("{} days ago", NUMS[d as usize - 1]),
            Some(7..=13) => "a week ago".into(),
            Some(14..=30) => "some weeks ago".into(),
            Some(_) => "long ago".into(),
            None => format!("on day {day}"),
        }
    }

    // Stage: who did what to whom, with place and time when wanted. A time
    // may come first when the frame is a plain statement.
    fn clause(&self, c: &Reading, drop_place: bool, drop_time: bool) -> String {
        let front = self.front && c.mode == Mode::Fact && self.lv > 0 && self.hedge().is_empty() && self.pick(1, 2) == 1;
        let time = match c.time {
            world::When::Day(d) if front && !drop_time => self.when(d),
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
        if matches!(c.mode, Mode::Asks(_) | Mode::AsksIf) {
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
        let coda = match (c.is_deed() && c.mode == Mode::Fact, c.wrong()) {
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
pub fn say(frame: &Utterance, speaker: &Speaker, listener: PersonId, today: u32, names: &dyn Names, seed: u64) -> String {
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

fn plural(name: &str) -> String {
    let (head, rest) = name.find(" of ").map_or((name, ""), |i| name.split_at(i));
    let (pre, w) = head.rfind(' ').map_or(("", head), |i| head.split_at(i + 1));
    let p = if let Some(r) = IRR.iter().find(|r| r[0] == w) {
        r[1].to_string()
    } else if w.ends_with(['s', 'x', 'z']) || w.ends_with("ch") || w.ends_with("sh") {
        format!("{w}es")
    } else if let Some(st) = w.strip_suffix('y').filter(|s| !s.is_empty() && !s.ends_with(['a', 'e', 'i', 'o', 'u'])) {
        format!("{st}ies")
    } else {
        format!("{w}s")
    };
    format!("{pre}{p}{rest}")
}

fn num(n: u32) -> String {
    NUMS.get((n as usize).wrapping_sub(1)).map_or(n.to_string(), |s| s.to_string())
}

fn coins(p: u32) -> String {
    match p {
        0 => "nothing".into(),
        1 => "one coin".into(),
        _ => format!("{} coins", num(p)),
    }
}

/// The thing as a noun phrase: counted ("three loaves"), with an article for one, or definite.
fn noun_phrase(t: &Thing, how: u8) -> String {
    let mass = MASS.iter().any(|m| t.name.ends_with(m));
    let n = t.count as u32;
    let (unit, many) = if mass { ("portion".to_string(), format!("{} of {}", plural("portion"), t.name)) } else { (t.name.to_string(), plural(t.name)) };
    let one = if mass { format!("{unit} of {}", t.name) } else { unit };
    match (how, n) {
        (_, 0) => format!("no {}", if mass { t.name.to_string() } else { many }),
        (2, 1) if mass => format!("the {}", t.name),
        (2, 1) => format!("the {one}"),
        (2, _) => format!("the {}", if mass { t.name.to_string() } else { many }),
        (1, 1) => format!("{} {one}", if mass || !t.name.starts_with(['a', 'e', 'i', 'o', 'u']) { "a" } else { "an" }),
        (_, _) => format!("{} {}", num(n), if n == 1 { one } else { many }),
    }
}

/// One line of trade talk: a thing, how many, perhaps what it costs, said by
/// someone with these Wits and this tension. Acts of trade only; any other act
/// is spoken as an offer.
pub fn say_trade(act: Act, tone: Tone, thing: &Thing, speaker: &Speaker, seed: u64) -> String {
    let lv = level(speaker);
    let pick = |salt: u64, n: u32| draw_below(seed, stream::VOICE, speaker.id.0 as u64, (act as u64) << 8 | tone as u64, salt, n) as usize;
    let (n1, na, nd) = (noun_phrase(thing, 0), noun_phrase(thing, 1), noun_phrase(thing, 2));
    let pr = thing.price.map_or(String::new(), |p| format!("for {}", coins(p)));
    let it = if thing.count == 1 || MASS.iter().any(|m| thing.name.ends_with(m)) { "it" } else { "them" };
    let be = if thing.count == 1 { "is" } else { "are" };
    let sell = if thing.price.is_some() { "sell" } else { "offer" };
    let (k, l) = (pick(1, 3), lv.0);
    let (np, due) = (join(&[&n1, &pr]), thing.price.map_or(String::new(), |p| format!("that will be {}", coins(p))));
    let pay = thing.price.map_or(format!("you will have {n1}"), |p| format!("I will pay {} for {n1}", coins(p)));
    // (sentences, opened, closed)
    let o = |s: String| (vec![s], false, false);
    let op = |s: String| (vec![s], true, false);
    let cl = |s: String| (vec![s], false, true);
    let jd = |due: &str, line: String| if due.is_empty() { vec![line] } else { vec![line, due.to_string()] };
    let (ss, opened, closed) = match (act, l) {
        (Act::Request, 0) => o(format!("I want {np}")),
        (Act::Request, 1) => o([format!("I would like {np}"), format!("can I buy {np}?"), format!("could you sell me {np}?")][k].clone()),
        (Act::Request, _) => [op(format!("if you are willing to sell, I would like to buy {np}")), cl(format!("I would like to buy {np}, if you can spare {it}"))][k % 2].clone(),
        (Act::Accept, 0) => op(format!("yes, {np}")),
        (Act::Accept, 1) => [op(format!("very well, {np} it is")), o(format!("I accept {np}")), op(format!("agreed, {np}"))][k].clone(),
        (Act::Accept, _) if k == 0 && thing.price.is_some() => cl(format!("I accept {np}, if that is your price")),
        (Act::Accept, _) => [cl(format!("I accept {np}, and gladly")), cl(format!("I accept {np}, and I am glad of it"))][k % 2].clone(),
        (Act::Refuse, 0) => op(format!("no, not {np}")),
        (Act::Refuse, 1) => o([format!("I cannot agree to {np}"), format!("I will not agree to {np}"), format!("{np} will not do")][k].clone()),
        (Act::Refuse, _) => [cl(format!("I cannot agree to {np}, although I wish I could")), op(format!("although I would like to oblige you, I cannot agree to {np}"))][k % 2].clone(),
        (Act::Give, 0) => (jd(&due, format!("here, {na}")), true, false),
        (Act::Give, 1) => (jd(&due, [format!("here {be} {na}"), format!("take {n1}"), format!("I give you {na}")][k].clone()), false, false),
        (Act::Give, _) => (jd(&due, [format!("here {be} {na}, and I hope {it} serves you well"), format!("please take {na}, and use {it} well")][k % 2].clone()), false, true),
        (Act::Thank, 0) => o(format!("thanks for {nd}")),
        (Act::Thank, 1) => o([format!("thank you for {nd}"), format!("many thanks for {nd}"), format!("I thank you for {nd}")][k].clone()),
        (Act::Thank, _) => cl([format!("thank you very much for {nd}, and I am truly grateful"), format!("I am truly grateful to you for {nd}")][k % 2].clone()),
        (Act::Promise, 0) => o(pay),
        (Act::Promise, 1) => [o(format!("I promise that {pay}")), cl(format!("{pay}, I promise")), op(format!("you have my word: {pay}"))][k].clone(),
        (Act::Promise, _) => [cl(format!("I promise that {pay}, and I will keep my word")), op(format!("you have my word that {pay}"))][k % 2].clone(),
        (_, 0) => o(format!("{np}?")),
        (_, 1) => o([format!("I can {sell} you {np}"), format!("you can have {np}"), format!("{np}, if you want {it}")][k].clone()),
        (_, _) => [op(format!("if you are interested, I can {sell} you {np}")), cl(format!("I can {sell} you {np}, if you would like {it}"))][k % 2].clone(),
    };
    dress(ss, (opened, closed), tone, lv)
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
pub fn heed(h: &Heed, speaker: PersonId, names: &dyn Names, seed: u64) -> String {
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
pub fn notice(n: &Notice, today: u32, names: &dyn Names, seed: u64) -> String {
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
pub fn plain(c: &Claim, today: u32, names: &dyn Names) -> String {
    let f = &face(c);
    let frame = Utterance { act: Act::Tell, tone: Tone::Plain, claim: Some(c.clone()), evidence: None, source: None, confidence: Unit::ONE, about: None };
    let sp = Speaker { id: BOARD, wits: 5, warmth: 5, tension: Tension::default() };
    let cx = Cx { f: &frame, sp: &sp, li: PersonId(u32::MAX), today, n: names, seed: 0, lv: 1, front: false };
    let line = cx.sentence(f, false, false);
    let (core, mark) = split(&line);
    format!("{}{mark}", cap(core))
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Frame;
    use kernel::PlaceId;
    use std::collections::BTreeSet;
    use world::social::{deed, feels};
    use world::{beast, Feeling, Ref, Role, Thing as Stuff, Verb, When, Where};

    struct N;
    const P: [&str; 8] = ["Tom", "Anna", "Edda", "Boris", "Mira", "Joss", "Olga", "Finn"];
    const L: [&str; 5] = ["the well", "the tavern", "the mill", "the square", "the store"];
    impl Names for N {
        fn person(&self, id: PersonId) -> String { P[id.index() % 8].into() }
        fn place(&self, id: PlaceId) -> String { L[id.index() % 5].into() }
        fn kind(&self, k: u8) -> String { world::kind_word(k).into() }
        fn beast(&self, b: u8) -> String { beast::word(b).into() }
        fn item(&self, i: u8) -> String { ["knife", "bread"][i as usize % 2].into() }
        fn feeling(&self, f: u8) -> String { Feeling::from_code(f).word().into() }
    }

    fn sp(wits: u8) -> Speaker { Speaker { id: PersonId(0), wits, warmth: 5, tension: Tension::default() } }
    fn plain_of(f: &Frame, today: u32, names: &dyn Names) -> String { plain(&Claim::from_frame(f), today, names) }
    fn did(who: u32, to: Option<u32>) -> Frame { deed(Verb::Steal, PersonId(who), to.map_or(Ref::Unknown, |t| Ref::Person(PersonId(t))), Stuff::None, PlaceId(0), 8) }
    fn fr(act: Act, claim: Option<Frame>) -> Utterance {
        Utterance { act, tone: Tone::Plain, claim: claim.as_ref().map(Claim::from_frame), evidence: Some(Evidence::Witnessed), source: None, confidence: Unit::ONE, about: Some(PersonId(3)) }
    }

    #[test]
    fn the_town_question_names_who_is_heeded_and_who_speaks_for_the_town() {
        let h = Heed { first: PersonId(2), second: Some(PersonId(3)), office: Some(PersonId(4)), doubt: true };
        for seed in 0..4 {
            let s = heed(&h, PersonId(1), &N, seed);
            assert!(s.contains("Edda") && s.contains("Boris") && s.contains("Mira speaks for the town") && s.ends_with("Not that I would."), "{s}");
        }
        let me = heed(&Heed { first: PersonId(1), second: None, office: Some(PersonId(1)), doubt: false }, PersonId(1), &N, 0);
        assert_eq!(me, "Folk here come to me, mostly. I speak for the town as well.");
        assert!(greet_up("Edda", 3).contains("Edda"));
    }

    #[test]
    fn every_act_ends_in_punctuation() {
        for wits in [2, 5, 9] {
            for tone in [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly] {
                for act in Act::ALL {
                    for claim in [None, Some(did(3, Some(1)))] {
                        let mut f = fr(act, claim);
                        f.tone = tone;
                        let s = say(&f, &sp(wits), PersonId(1), 10, &N, 7);
                        assert!(s.chars().next().unwrap().is_uppercase(), "{s}");
                        assert!(s.ends_with(['.', '!', '?']), "{act:?}: {s}");
                    }
                }
            }
        }
    }

    #[test]
    fn i_and_you_replace_speaker_and_listener() {
        let f = fr(Act::Tell, Some(did(0, Some(1))));
        for seed in 0..12 {
            let s = say(&f, &sp(5), PersonId(1), 10, &N, seed);
            assert!(s.contains("I stole from you"), "{s}");
            assert!(!s.contains("Tom") && !s.contains("Anna"), "{s}");
        }
        let f = Utterance { claim: Some(Claim::from_frame(&feels(PersonId(0), Feeling::Trust, PersonId(2)))), ..fr(Act::Tell, None) };
        assert!(say(&f, &sp(5), PersonId(1), 10, &N, 1).contains("I trust Edda"));
        let f = Utterance { claim: Some(Claim::from_frame(&feels(PersonId(2), Feeling::Trust, PersonId(1)))), ..f };
        assert!(say(&f, &sp(5), PersonId(1), 10, &N, 1).contains("Edda trusts you"));
    }

    #[test]
    fn wits_levels_differ() {
        let f = fr(Act::Tell, Some(did(2, Some(3))));
        let lines: BTreeSet<String> = [2, 5, 9].iter().map(|&w| say(&f, &sp(w), PersonId(1), 10, &N, 4)).collect();
        assert_eq!(lines.len(), 3);
        let g = fr(Act::Greet, None);
        let lines: BTreeSet<String> = [2, 5, 9].iter().map(|&w| say(&g, &sp(w), PersonId(1), 10, &N, 4)).collect();
        assert_eq!(lines.len(), 3);
    }

    #[test]
    fn seeds_give_different_constructions() {
        let f = fr(Act::Tell, Some(did(2, Some(3))));
        for w in [2, 5, 9] {
            let lines: BTreeSet<String> = (0..20).map(|s| say(&f, &sp(w), PersonId(1), 10, &N, s)).collect();
            assert!(lines.len() >= 2, "wits {w}");
        }
        assert_eq!(say(&f, &sp(5), PersonId(1), 10, &N, 3), say(&f, &sp(5), PersonId(1), 10, &N, 3));
    }

    #[test]
    fn no_place_without_a_place() {
        for act in Act::ALL {
            for c in [None, Some(feels(PersonId(2), Feeling::Fear, PersonId(3)))] {
                for seed in 0..6 {
                    let s = say(&fr(act, c), &sp(5), PersonId(1), 10, &N, seed);
                    assert!(L.iter().all(|l| !s.contains(l)), "{s}");
                }
            }
        }
    }

    #[test]
    fn two_hundred_frames_are_mostly_distinct() {
        let acts = [Act::Tell, Act::Gossip, Act::Warn, Act::Confirm, Act::Vouch, Act::Ask, Act::Deny, Act::Insist];
        let kinds = [Verb::Attack, Verb::Steal, Verb::Rescue, Verb::Give, Verb::BreakPromise, Verb::Insult, Verb::Lie, Verb::Kill];
        let evs = [None, Some(Evidence::Hearsay), Some(Evidence::Told), Some(Evidence::Witnessed), Some(Evidence::Own)];
        let mut set = BTreeSet::new();
        for i in 0..200u32 {
            let to = if kinds[i as usize % 8] == Verb::Kill { Ref::Beast(beast::BOAR) } else if i % 3 != 0 { Ref::Person(PersonId(i % 7)) } else { Ref::Unknown };
            let claim = deed(kinds[i as usize % 8], PersonId(i % 5 + 2), to, Stuff::None, PlaceId(i / 3), 10 - i % 9);
            let f = Utterance { evidence: evs[i as usize % 5], source: (i % 2 == 0).then_some(PersonId(i % 4 + 1)), confidence: Unit((i * 331 % 65535) as u16), ..fr(acts[i as usize % 8], Some(claim)) };
            set.insert(say(&f, &sp([2, 5, 9][i as usize % 3]), PersonId(1), 10, &N, i as u64));
        }
        assert!(set.len() >= 120, "{}", set.len());
    }

    #[test]
    fn tension_shortens_and_repeats() {
        let f = fr(Act::Tell, Some(did(2, Some(3))));
        let calm = say(&f, &sp(9), PersonId(1), 10, &N, 1);
        let mut s = sp(9);
        s.tension.anxiety = Unit::ONE;
        let tense = say(&f, &s, PersonId(1), 10, &N, 1);
        assert!(tense.len() < calm.len() && tense.ends_with('!'), "{tense}");
    }
    fn words(s: &str) -> Vec<String> { s.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect() }
    const TONES: [Tone; 4] = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];

    #[test]
    fn one_opener_and_one_closer_per_sentence() {
        let ops: Vec<&str> = HEDGE.iter().flatten().chain(INTRO.iter().flatten()).chain(&FIRM).chain(&SLY).copied().filter(|o| !o.is_empty()).collect();
        let closers = ["though i wish it were otherwise", "and i am glad of it", "whatever anyone may say", "as i saw for myself", "as i know first-hand", "or so they say", "as i was told"];
        for (wits, tone, act, seed) in (0..3).flat_map(|w| (0..4).flat_map(move |t| Act::ALL.into_iter().flat_map(move |a| (0..5).map(move |s| (w, t, a, s))))) {
            let conf = [60000, 30000, 10000][seed as usize % 3];
            let f = Utterance { tone: TONES[tone], confidence: Unit(conf), evidence: [Some(Evidence::Hearsay), Some(Evidence::Witnessed), None][seed as usize % 3], ..fr(act, Some(did(3, Some(1)))) };
            let line = say(&f, &sp([2, 5, 9][wits]), PersonId(1), 10, &N, seed);
            for sent in line.split(['.', '!', '?']) {
                let (mut t, mut n) = (sent.trim().to_lowercase(), 0);
                while let Some(o) = ops.iter().find(|o| t.starts_with(&o.to_lowercase())) {
                    t = t[o.len()..].trim_start_matches([',', ' ', ':']).to_string();
                    n += 1;
                }
                assert!(n <= 1, "{n} openers: {line}");
                let c = closers.iter().filter(|c| t.contains(*c)).count() + VOC.iter().any(|v| t.ends_with(&format!(", {v}"))) as usize;
                assert!(c <= 1, "{c} closers: {line}");
            }
        }
    }

    #[test]
    fn nothing_points_at_nothing() {
        for (act, tone, wits, about) in Act::ALL.into_iter().flat_map(|a| (0..4).flat_map(move |t| [2, 5, 9].into_iter().flat_map(move |w| [None, Some(PersonId(3))].map(move |b| (a, t, w, b))))) {
            let f = Utterance { tone: TONES[tone], about, ..fr(act, None) };
            for seed in 0..4 {
                let s = say(&f, &sp(wits), PersonId(1), 10, &N, seed);
                assert!(words(&s).iter().all(|w| !["this", "that", "here"].contains(&w.as_str())), "{act:?}: {s}");
            }
        }
    }

    #[test]
    fn when_reads_by_distance() {
        for (d, w) in [(0, "today"), (1, "yesterday"), (3, "three days ago"), (9, "a week ago"), (20, "some weeks ago"), (45, "long ago")] {
            let c = deed(Verb::Steal, PersonId(2), Ref::Unknown, Stuff::None, PlaceId(0), 100 - d);
            for seed in 0..6 {
                let s = say(&fr(Act::Tell, Some(c)), &sp(5), PersonId(1), 100, &N, seed).to_lowercase();
                assert!(s.contains(w), "{w}: {s}");
            }
        }
    }

    #[test]
    fn every_act_uses_the_claim() {
        let c = deed(Verb::Rescue, PersonId(1), Ref::Person(PersonId(3)), Stuff::None, PlaceId(0), 8);
        for act in Act::ALL {
            for wits in [2, 5, 9] {
                for seed in 0..4 {
                    let s = say(&fr(act, Some(c)), &sp(wits), PersonId(1), 10, &N, seed);
                    assert!(s.contains("Boris"), "{act:?}: {s}");
                    if act == Act::Praise && wits == 5 {
                        assert!(s.contains("It was good of you to save Boris"), "{s}");
                    }
                }
            }
        }
    }
    fn th(name: &str, count: u16, price: Option<u32>) -> Thing<'_> { Thing { name, count, price } }

    #[test]
    fn trade_numbers_and_plurals() {
        for seed in 0..9 {
            let l = |t: &Thing| say_trade(Act::Offer, Tone::Plain, t, &sp(5), seed).to_lowercase();
            assert!(l(&th("loaf", 1, Some(2))).contains("one loaf for two coins"));
            assert!(l(&th("loaf", 3, Some(6))).contains("three loaves for six coins"));
            assert!(l(&th("knife", 2, Some(1))).contains("two knives for one coin"));
            assert!(l(&th("bread", 3, Some(0))).contains("three portions of bread for nothing"));
            let free = l(&th("loaf", 2, None));
            assert!(free.contains("two loaves") && !free.contains("coin") && !free.contains("for"), "{free}");
        }
        for (a, b) in [("pair of boots", "pairs of boots"), ("berry", "berries"), ("key", "keys"), ("brush", "brushes"), ("calming draught", "calming draughts"), ("man", "men")] {
            assert_eq!(plural(a), b);
        }
    }

    #[test]
    fn trade_lines_are_well_formed_and_shaped_by_wits() {
        let acts = [Act::Offer, Act::Request, Act::Accept, Act::Refuse, Act::Give, Act::Thank, Act::Promise, Act::Greet];
        for (act, tone, wits, count) in acts.into_iter().flat_map(|a| TONES.into_iter().flat_map(move |t| [2, 5, 9].into_iter().flat_map(move |w| [1, 3].map(move |c| (a, t, w, c))))) {
            let priced = Some(2 * count as u32);
            for seed in 0..6 {
                let s = say_trade(act, tone, &th("loaf", count, priced), &sp(wits), seed);
                assert!(s.chars().next().unwrap().is_uppercase() && s.ends_with(['.', '!', '?']), "{s}");
                assert!(s.contains(if count == 1 { "loaf" } else { "loave" }), "{s}");
                assert!(!say_trade(act, tone, &th("loaf", count, None), &sp(wits), seed).contains("coin"));
            }
        }
        let t = th("loaf", 1, Some(2));
        let lines: BTreeSet<String> = [2, 5, 9].iter().map(|&w| say_trade(Act::Offer, Tone::Plain, &t, &sp(w), 4)).collect();
        assert_eq!(lines.len(), 3);
        let mut tense = sp(9);
        tense.tension.irritability = Unit::ONE;
        assert!(say_trade(Act::Offer, Tone::Plain, &t, &tense, 1).len() < say_trade(Act::Offer, Tone::Plain, &t, &sp(9), 1).len());
        assert_eq!(say_trade(Act::Give, Tone::Warm, &t, &sp(5), 3), say_trade(Act::Give, Tone::Warm, &t, &sp(5), 3));
    }

    #[test]
    fn samples() {
        for i in 0..18u32 {
            let c = [did(2, Some(3)), feels(PersonId(2), Feeling::Fear, PersonId(0)), deed(Verb::Rescue, PersonId(1), Ref::Person(PersonId(3)), Stuff::None, PlaceId(2), 3)][i as usize % 3];
            let acts = [Act::Tell, Act::Gossip, Act::Praise, Act::Warn, Act::Apologise, Act::Tease];
            let f = Utterance { tone: TONES[i as usize % 4], source: Some(PersonId(4)), confidence: Unit([60000, 30000][i as usize % 2]), ..fr(acts[i as usize % 6], Some(c)) };
            let w = [2, 5, 9][i as usize / 6];
            println!("wits {w}: {}", say(&f, &sp(w), PersonId(1), 10, &N, i as u64));
        }
        let goods = [th("loaf", 1, Some(2)), th("loaf", 3, Some(6)), th("pair of boots", 2, Some(12)), th("bread", 2, None)];
        for i in 0..12usize {
            let act = [Act::Offer, Act::Request, Act::Accept, Act::Refuse, Act::Give, Act::Thank, Act::Promise][i % 7];
            println!("trade wits {}: {}", [2, 5, 9][i / 4], say_trade(act, TONES[i % 4], &goods[i % 4], &sp([2, 5, 9][i / 4]), i as u64));
        }
    }

    #[test]
    fn the_board_names_everyone_and_ends_each_line() {
        let hunt = deed(Verb::Kill, PersonId(1), Ref::Beast(beast::BOAR), Stuff::None, PlaceId(2), 9);
        let all = [
            Notice::Trouble { place: PlaceId(2), since: 7 },
            Notice::fact(&Claim::from_frame(&hunt)),
            Notice::talk(&Claim::from_frame(&did(2, Some(3)))),
            Notice::Quarrel { a: PersonId(4), b: PersonId(5), day: 9 },
            Notice::Price { item: "loaf of bread", place: PlaceId(3), before: 2, now: 3 },
            Notice::Stores { days: 4 },
            Notice::Hours { place: PlaceId(3), open: 9, close: 17 },
            Notice::Quiet { day: 9 },
            Notice::Folk { count: 16 },
        ];
        for (i, n) in all.iter().enumerate() {
            let line = notice(n, 10, &N, i as u64);
            println!("{line}");
            assert!(line.ends_with('.') && line.len() < 90, "{line}");
            assert!(!words(&line).iter().any(|w| w == "i" || w == "you" || w == "me"), "{line}");
        }
        assert!(notice(&all[1], 10, &N, 0).contains("Anna killed the boar at the mill"));
        assert_eq!(notice(&all[4], 10, &N, 0), "A loaf of bread costs three coins at the square, up from two.");
    }

    #[test]
    fn a_hunt_is_praised_as_a_good_deed() {
        let hunt = deed(Verb::Kill, PersonId(1), Ref::Beast(beast::BOAR), Stuff::None, PlaceId(2), 9);
        let line = say(&Utterance { tone: Tone::Plain, ..fr(Act::Praise, Some(hunt)) }, &sp(5), PersonId(1), 10, &N, 3);
        assert!(line.contains("good of you to kill the boar"), "{line}");
    }

    const EDDA: PersonId = PersonId(2);
    const STORE: PlaceId = PlaceId(4);

    #[test]
    fn frames_of_every_detail_and_mode_read_as_sentences() {
        let farmer = world::kind_code("farmer");
        let attacked = Frame::new(Verb::Attack).patient(Ref::Someone).at(Where::Outside).on(When::Lately);
        assert_eq!(plain_of(&attacked, 10, &N), "Someone was attacked outside the town, not long ago.");
        let stole = Frame::new(Verb::Steal).agent(Ref::Kind(farmer)).patient(Ref::Person(EDDA)).thing(Stuff::Item(1)).at(Where::At(STORE)).on(When::Day(9));
        assert_eq!(plain_of(&stole, 10, &N), "A farmer stole bread from Edda at the store yesterday.");
        let kill = Frame::new(Verb::Kill).agent(Ref::Someone).patient(Ref::Beast(beast::BOAR));
        assert_eq!(plain_of(&kill.mode(Mode::Wants(Ref::Person(EDDA))), 10, &N), "Edda wants someone to kill the boar.");
        let who = Frame::new(Verb::Attack).patient(Ref::Person(EDDA)).mode(Mode::Asks(Role::Agent));
        assert_eq!(plain_of(&who, 10, &N), "Who attacked Edda?");
        assert_eq!(plain_of(&stole.mode(Mode::Not), 10, &N), "A farmer did not steal bread from Edda at the store yesterday.");
        assert_eq!(plain_of(&stole.mode(Mode::AsksIf), 10, &N), "Did a farmer steal bread from Edda at the store yesterday?");
        assert_eq!(plain_of(&stole.mode(Mode::Asks(Role::Thing)), 10, &N), "What did a farmer steal from Edda at the store yesterday?");
        assert_eq!(plain_of(&stole.mode(Mode::Asks(Role::Place)), 10, &N), "Where did a farmer steal bread from Edda yesterday?");
        assert_eq!(plain_of(&stole.mode(Mode::Maybe), 10, &N), "Perhaps a farmer stole bread from Edda at the store yesterday.");
        let fear = feels(EDDA, Feeling::Fear, PersonId(0));
        assert_eq!(plain_of(&fear.mode(Mode::Asks(Role::Thing)), 10, &N), "How does Edda feel about Tom?");
        assert_eq!(plain_of(&fear.mode(Mode::Not), 10, &N), "Edda does not fear Tom.");
        let ruin = world::social::incident(world::social::incident::BOAR, PlaceId(2), 10);
        assert_eq!(plain_of(&ruin, 10, &N), "The boar ruined the fields at the mill today.");
        assert_eq!(plain_of(&world::social::incident(world::social::incident::THEFT, STORE, 8), 10, &N), "Someone stole something at the store two days ago.");
    }

    #[test]
    fn every_verb_in_every_mode_at_every_detail_is_well_formed() {
        let modes = [Mode::Fact, Mode::Not, Mode::Maybe, Mode::Wants(Ref::Person(EDDA)), Mode::AsksIf, Mode::Asks(Role::Agent), Mode::Asks(Role::Patient), Mode::Asks(Role::Thing), Mode::Asks(Role::Place), Mode::Asks(Role::Time)];
        let mut seen = BTreeSet::new();
        for verb in Verb::ALL {
            let mut f = Frame::new(verb).agent(Ref::Person(PersonId(0))).at(Where::At(STORE)).on(When::Day(7));
            if verb.takes(Role::Patient) {
                f = f.patient(Ref::Person(PersonId(3)));
            }
            if verb.takes(Role::Thing) {
                f = f.thing(if verb == Verb::Feel { Stuff::Feeling(1) } else { Stuff::Item(0) });
            }
            for steps in 0..12u32 {
                let order = [Role::Time, Role::Agent, Role::Place, Role::Patient, Role::Thing];
                let blurred = (0..steps).fold(f, |g, k| g.blur(order[k as usize % 5], &|_| 9, 10));
                for mode in modes {
                    if let Mode::Asks(r) = mode {
                        if !verb.takes(r) {
                            continue;
                        }
                    }
                    let line = plain_of(&blurred.mode(mode), 10, &N);
                    assert!(line.chars().next().unwrap().is_uppercase(), "{line}");
                    let mark = if matches!(mode, Mode::Asks(_) | Mode::AsksIf) { '?' } else { '.' };
                    assert!(line.ends_with(mark) && !line.contains("  ") && !line.contains(" ,"), "{line}");
                    for w in ["unknown", "None", "kind", "place 4"] {
                        assert!(!line.contains(w), "{line}");
                    }
                    seen.insert(line);
                }
            }
        }
        assert!(seen.len() > 1500, "{}", seen.len());
    }

    #[test]
    fn the_speaker_still_shapes_the_words_of_a_frame() {
        let f = Frame::new(Verb::Attack).agent(Ref::Beast(beast::BOAR)).patient(Ref::Person(EDDA)).at(Where::Near(PlaceId(2))).on(When::Lately);
        let lines: BTreeSet<String> = [2, 5, 9].iter().flat_map(|&w| (0..6).map(move |s| (w, s))).map(|(w, s)| say(&fr(Act::Tell, Some(f)), &sp(w), PersonId(1), 10, &N, s)).collect();
        assert!(lines.len() >= 6, "{lines:?}");
        assert!(lines.iter().all(|l| l.contains("Edda") && l.contains("boar")), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("assaulted")) && lines.iter().any(|l| l.contains("attacked")), "{lines:?}");
        let q = say(&fr(Act::Ask, Some(f.mode(Mode::Asks(Role::Agent)))), &sp(5), PersonId(1), 10, &N, 1);
        assert_eq!(q, "Who attacked Edda near the mill, not long ago?");
    }

    #[test]
    fn frame_samples() {
        let farmer = world::kind_code("farmer");
        let samples = [
            Frame::new(Verb::Flee).agent(Ref::Person(EDDA)).patient(Ref::Beast(beast::BOAR)).at(Where::Wild(2)),
            Frame::new(Verb::Owe).agent(Ref::Person(PersonId(3))).patient(Ref::Person(EDDA)).thing(Stuff::Coins(5)),
            Frame::new(Verb::Need).agent(Ref::Town).thing(Stuff::Help),
            Frame::new(Verb::Give).agent(Ref::Person(PersonId(0))).patient(Ref::Town).thing(Stuff::Item(1)).on(When::Day(9)),
            Frame::new(Verb::Lie).agent(Ref::Kind(farmer)).patient(Ref::Person(PersonId(1))).on(When::About(5)),
            Frame::new(Verb::Dwell).agent(Ref::Person(EDDA)).at(Where::At(PlaceId(1))),
            Frame::new(Verb::Quarrel).agent(Ref::Someone).patient(Ref::Someone).at(Where::At(PlaceId(0))).on(When::Day(9)),
        ];
        for f in samples {
            for mode in [Mode::Fact, Mode::Not, Mode::AsksIf, Mode::Asks(Role::Agent)] {
                println!("{}", plain_of(&f.mode(mode), 10, &N));
            }
        }
    }
}
