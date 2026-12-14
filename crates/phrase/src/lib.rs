//! Sentences from metadata: roles (who, what, to whom, where, when, how the
//! speaker knows) are filled into constructions chosen by act, tone, seed and
//! the speaker's Wits, then ordered, capitalised and punctuated. No finished
//! line is stored for a claim; only skeletons for acts that carry no claim.
#![forbid(unsafe_code)]
use kernel::{draw_below, stream, PersonId, PlaceId, Unit};
use talk::{Act, Tone};
use world::{Claim, Evidence, Tension};

pub trait Names {
    fn person(&self, id: PersonId) -> &str;
    fn place(&self, id: PlaceId) -> &str;
    fn incident(&self, what: u8) -> &str;
}

pub struct Speaker {
    pub id: PersonId,
    pub wits: u8,
    pub warmth: u8,
    pub tension: Tension,
}

pub struct Frame {
    pub act: Act,
    pub tone: Tone,
    pub claim: Option<Claim>,
    pub evidence: Option<Evidence>,
    pub source: Option<PersonId>,
    pub confidence: Unit,
    pub about: Option<PersonId>,
}

/// Word tables. Deeds: past tense, with and without an object, plain then wider.
const DEEDS: [[&str; 4]; 7] = [
    ["beat", "turned violent", "assaulted", "lashed out"],
    ["stole from", "stole", "robbed", "committed a theft"],
    ["saved", "helped out", "rescued", "came to the rescue"],
    ["gave a gift to", "gave a gift", "presented a gift to", "made a gift"],
    ["broke a promise to", "broke a promise", "broke faith with", "broke their word"],
    ["insulted", "was rude", "offended", "gave offence"],
    ["lied to", "lied", "deceived", "told lies"],
];
/// Feelings: (base, third person), plain then wider.
const FEELS: [[&str; 4]; 4] = [
    ["like", "likes", "admire", "admires"],
    ["trust", "trusts", "rely on", "relies on"],
    ["despise", "despises", "scorn", "scorns"],
    ["fear", "fears", "dread", "dreads"],
];
const NUMS: [&str; 9] = ["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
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
        Confirm => &["yes", "that is so", "yes, that is the way of it", "indeed, you have it exactly right"],
        Deny => &["no", "that is not so", "no, that is not how it was", "I must say that you are mistaken"],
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
        Promise => &["I will", "I promise", "I promise you that I will", "you have my word, and I will keep it"],
        Give => &["here", "take this", "here, this is for you", "please accept this from me"],
        Thank => &["thanks", "thank you", "thank you very much", "I am truly grateful to you"],
        Praise => &["good", "well done", "you have done well", "that was very well done of you",
            "good for {a}", "{a} is good", "{a} has done well", "{a} is much to be admired"],
        Tease => &["ha", "is that so, now?", "you are a funny one", "well, you are a funny one, are you not?",
            "{a}, is it?", "so that is {a} for you", "and what would {a} say to that?", "I suppose {a} would find that very funny"],
        Insult => &["fool", "you are a fool", "you are a fool and a bore", "you are a tiresome fool, and I am done with you",
            "{a} is a fool", "{a} is a fool, and so are you", "{a} is a tiresome fool, as everyone knows"],
        Apologise => &["sorry", "I am sorry", "I am sorry for what I did", "I am truly sorry, and I ask you to forgive me"],
        Console => &["there now", "it will pass", "it will pass, you will see", "I am sorry for your trouble, and it will pass"],
        Insist => &["I insist", "I must insist", "I do insist, and I will not be moved", "I will say it again: I insist, and I will not be moved"],
        Threaten => &["careful", "you had better take care", "you had better take care, or you will regret it",
            "I warn you, you will regret this if you do not take care"],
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

struct Cx<'a> {
    f: &'a Frame,
    sp: &'a Speaker,
    li: PersonId,
    today: u32,
    n: &'a dyn Names,
    seed: u64,
    /// 0 clipped, 1 plain, 2 wide; 0 as well under high tension.
    lv: usize,
    tense: bool,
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
fn join(parts: &[&str]) -> String {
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
            Pn::Other => self.n.person(id).into(),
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
            _ => self.n.person(id).into(),
        }
    }

    /// Present-tense verb agreeing with its subject.
    fn agree(&self, who: PersonId, base: &'static str, third: &'static str) -> &'static str {
        if self.pn(who) == Pn::Other {
            third
        } else {
            base
        }
    }

    // Stage: the role "when".
    fn when(&self, day: u32) -> String {
        match self.today.checked_sub(day) {
            Some(0) => "today".into(),
            Some(1) => "yesterday".into(),
            Some(d @ 2..=10) => format!("{} days ago", NUMS[d as usize - 2]),
            Some(d) => format!("{d} days ago"),
            None => format!("on day {day}"),
        }
    }

    // Stage: who did what to whom, with place and time when wanted.
    fn clause(&self, c: &Claim, drop_place: bool, drop_time: bool) -> String {
        let wide = if self.lv == 2 { 2 } else { 0 };
        let (core, place, day) = match *c {
            Claim::Did { who, what, to, place, day } => {
                let row = DEEDS[what as usize];
                let v = match to {
                    Some(o) => format!("{} {}", row[wide], self.obj(o, who)),
                    None => row[wide + 1].to_string(),
                };
                (format!("{} {v}", self.subj(who)), Some(place), Some(day))
            }
            Claim::Feels { who, feeling, toward } => {
                let row = FEELS[feeling as usize];
                let v = self.agree(who, row[wide], row[wide + 1]);
                (format!("{} {v} {}", self.subj(who), self.obj(toward, who)), None, None)
            }
            Claim::Happened { what, place, day } => {
                let inc = self.n.incident(what);
                let s = if wide == 2 { format!("{inc} took place") } else { format!("there was {inc}") };
                (s, Some(place), Some(day))
            }
            Claim::Owes { who, to } => {
                let v = if wide == 2 { self.agree(who, "owe a debt to", "owes a debt to") } else { self.agree(who, "owe", "owes") };
                (format!("{} {v} {}", self.subj(who), self.obj(to, who)), None, None)
            }
        };
        let at = place.filter(|_| !drop_place).map(|p| format!("at {}", self.n.place(p)));
        let time = day.filter(|_| !drop_time).map(|d| self.when(d));
        match (at, time) {
            (a, Some(t)) if self.lv > 0 && self.hedge().is_empty() && self.pick(1, 2) == 1 => format!("{t}, {}", join(&[&core, a.as_deref().unwrap_or("")])),
            (a, t) => join(&[&core, a.as_deref().unwrap_or(""), t.as_deref().unwrap_or("")]),
        }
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

    // Stage: choose a construction for a claim and fill it.
    fn claim_line(&self, c: &Claim) -> (Vec<String>, bool) {
        let act = self.f.act;
        let k = self.pick(2, 3);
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
            return (vec![line], true);
        }
        let ix = match act {
            Act::Gossip => 1,
            Act::Warn => 2,
            Act::Confirm => 3,
            Act::Vouch => 4,
            Act::Insist => 5,
            _ => 0,
        };
        let intro = INTRO[ix][lv];
        let coda = match c {
            Claim::Did { what, .. } if what.wrong() => "though I wish it were otherwise",
            Claim::Did { .. } => "and I am glad of it",
            _ => "whatever anyone may say",
        };
        let comma = |a: &str, b: &str| if b.is_empty() { a.to_string() } else { format!("{a}, {b}") };
        let since_s = cap(&s.since);
        let mut out: Vec<String> = match lv {
            0 => {
                let hed = join(&[h, &cl]);
                if k == 1 && !s.short.is_empty() {
                    vec![format!("{}: {hed}", s.short)]
                } else {
                    vec![hed, cap(&s.short)]
                }
            }
            1 => match k {
                0 if h.is_empty() && !s.lead.is_empty() => vec![format!("{} that {cl}", s.lead)],
                2 => vec![join(&[h, &cl]), since_s],
                _ => vec![comma(&join(&[h, &cl]), &s.tail)],
            },
            _ => match k {
                0 if h.is_empty() => {
                    let lead = if s.since.is_empty() { "as far as I can tell".to_string() } else { format!("since {}", s.since) };
                    vec![format!("{lead}, I can tell you that {cl}")]
                }
                0 => vec![comma(&join(&[h, &cl]), &s.tail)],
                1 if h.is_empty() && !s.lead.is_empty() => vec![format!("{} that {cl}, {coda}", s.lead)],
                1 => vec![comma(&comma(&join(&[h, &cl]), &s.tail), coda)],
                _ => vec![comma(&join(&[h, &cl]), coda), since_s],
            },
        };
        out.retain(|x| !x.is_empty());
        if intro.is_empty() || (lv > 0 && !h.is_empty()) {
            return (out, false);
        }
        if lv == 0 {
            out.insert(0, intro.to_string());
            return (out, true);
        }
        out[0] = format!("{intro}, {}", out[0]);
        (out, true)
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
        let name = about.map(|a| self.n.person(a)).unwrap_or("");
        vec![el[ix].replace("{a}", name).replace("{s}", self.n.person(self.sp.id))]
    }

    // Stage: tone, tension, capitals and marks.
    fn finish(&self, mut ss: Vec<String>, dressed: bool) -> String {
        ss.retain(|s| !s.trim().is_empty());
        if ss.is_empty() {
            ss.push("hm".into());
        }
        let echo = split(&ss[0]).0.split(' ').next_back().unwrap_or("").to_string();
        let l = self.lv;
        let (core, p) = split(&ss[0]);
        let first = match self.f.tone {
            Tone::Warm => format!("{core}, {}{p}", VOC[l]),
            Tone::Firm if !dressed => format!("{}, {core}{p}", FIRM[l]),
            Tone::Sly if !dressed => format!("{}, {core}{p}", SLY[l]),
            _ => ss[0].clone(),
        };
        ss[0] = first;
        if self.tense {
            ss.truncate(2);
            ss.push(format!("{echo}!"));
        }
        let last = ss.len() - 1;
        let firm = self.f.tone == Tone::Firm;
        let done: Vec<String> = ss
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let (t, p) = split(s);
                let p = if p == '.' && firm && i == last { '!' } else { p };
                format!("{}{p}", cap(t))
            })
            .collect();
        done.join(" ")
    }
}

/// Builds one line of English for the frame, from the speaker to the listener.
pub fn say(frame: &Frame, speaker: &Speaker, listener: PersonId, today: u32, names: &dyn Names, seed: u64) -> String {
    let t = &speaker.tension;
    let tense = t.anxiety.0.max(t.irritability.0).max(t.suspicion.0) >= 45000;
    let lv = if tense { 0 } else { match speaker.wits {
        0..=3 => 0,
        4..=7 => 1,
        _ => 2,
    } };
    let cx = Cx { f: frame, sp: speaker, li: listener, today, n: names, seed, lv, tense };
    let (ss, dressed) = match frame.claim {
        Some(c) if takes_claim(frame.act) => cx.claim_line(&c),
        _ => (cx.plain_line(), false),
    };
    cx.finish(ss, dressed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::PlaceId;
    use std::collections::BTreeSet;
    use world::{DeedKind, Feeling};

    struct N;
    const P: [&str; 8] = ["Tom", "Anna", "Edda", "Boris", "Mira", "Joss", "Olga", "Finn"];
    const L: [&str; 4] = ["the well", "the tavern", "the mill", "the square"];
    impl Names for N {
        fn person(&self, id: PersonId) -> &str {
            P[id.index() % 8]
        }
        fn place(&self, id: PlaceId) -> &str {
            L[id.index() % 4]
        }
        fn incident(&self, what: u8) -> &str {
            ["a fire", "a brawl"][what as usize % 2]
        }
    }

    fn sp(wits: u8) -> Speaker {
        Speaker { id: PersonId(0), wits, warmth: 5, tension: Tension::default() }
    }
    fn did(who: u32, to: Option<u32>) -> Claim {
        Claim::Did { who: PersonId(who), what: DeedKind::Theft, to: to.map(PersonId), place: PlaceId(0), day: 8 }
    }
    fn fr(act: Act, claim: Option<Claim>) -> Frame {
        Frame { act, tone: Tone::Plain, claim, evidence: Some(Evidence::Witnessed), source: None, confidence: Unit::ONE, about: Some(PersonId(3)) }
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
        let f = Frame { claim: Some(Claim::Feels { who: PersonId(0), feeling: Feeling::Trust, toward: PersonId(2) }), ..fr(Act::Tell, None) };
        assert!(say(&f, &sp(5), PersonId(1), 10, &N, 1).contains("I trust Edda"));
        let f = Frame { claim: Some(Claim::Feels { who: PersonId(2), feeling: Feeling::Trust, toward: PersonId(1) }), ..f };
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
            for c in [None, Some(Claim::Feels { who: PersonId(2), feeling: Feeling::Fear, toward: PersonId(3) })] {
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
        let kinds = [DeedKind::Beating, DeedKind::Theft, DeedKind::Rescue, DeedKind::Gift, DeedKind::BrokenPromise, DeedKind::Insult, DeedKind::Lie];
        let evs = [None, Some(Evidence::Hearsay), Some(Evidence::Told), Some(Evidence::Witnessed), Some(Evidence::Own)];
        let mut set = BTreeSet::new();
        for i in 0..200u32 {
            let claim = Claim::Did { who: PersonId(i % 5 + 2), what: kinds[i as usize % 7], to: (i % 3 != 0).then_some(PersonId(i % 7)), place: PlaceId(i / 3), day: 10 - i % 9 };
            let f = Frame { evidence: evs[i as usize % 5], source: (i % 2 == 0).then_some(PersonId(i % 4 + 1)), confidence: Unit((i * 331 % 65535) as u16), ..fr(acts[i as usize % 8], Some(claim)) };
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

    #[test]
    fn samples() {
        let acts = [Act::Tell, Act::Gossip, Act::Warn, Act::Confirm, Act::Deny, Act::Ask, Act::Greet, Act::Praise, Act::Refuse, Act::Vouch];
        let tones = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];
        for i in 0..30u32 {
            let kinds = [DeedKind::Beating, DeedKind::Theft, DeedKind::Rescue, DeedKind::Lie, DeedKind::Gift];
            let claim = match i % 4 {
                0 => did(2, Some(3)),
                1 => Claim::Feels { who: PersonId(2), feeling: Feeling::Fear, toward: PersonId(0) },
                2 => Claim::Happened { what: 0, place: PlaceId(1), day: 9 },
                _ => Claim::Did { who: PersonId(0), what: kinds[i as usize % 5], to: None, place: PlaceId(2), day: 3 },
            };
            let f = Frame {
                tone: tones[i as usize % 4],
                evidence: [Some(Evidence::Told), Some(Evidence::Hearsay), Some(Evidence::Witnessed), None][i as usize % 4],
                source: Some(PersonId(4)),
                confidence: Unit([60000, 30000, 10000][i as usize % 3]),
                ..fr(acts[i as usize % 10], Some(claim))
            };
            let w = [2, 5, 9][i as usize % 3];
            println!("wits {w}: {}", say(&f, &sp(w), PersonId(1), 10, &N, i as u64));
        }
    }
}
