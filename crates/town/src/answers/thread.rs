//! Packet OT: a line that leans on the one before it, answered from the thread (switch `Organic.repair`).
//!
//! - "And you?" after the player told something of themself ("I am well.", "My name is Ada.", "I am a
//!   baker.") is the same question about the resident: the resident answers as if asked it.
//! - "Why?", "How come?" after a refusal gives the reason the refusal carried; after news, its source (seen, or told
//!   by whom); after a state of the resident's, the cause the world holds (own.rs); nothing held is not invented.
//! - "And then?", "What else?", "Go on." after news gives the next thing the resident holds, or says it knows
//!   nothing more.
//! - "Really?", "Is that so?" after news confirms it with its source.
//!
//! What the resident last said is `Trade::again`; what the player said before is `Trade::before`; the news is held
//! as `news.rs` has it. The reader gives no reading of "And then?" and the same reading to "And you?" and "How are
//! you?", so the line is told by its words (`tail`).
use kernel::{GameTime, PersonId};
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Certainty, Concept, Content, Quality, Reading, Register, SpeechPlan, Utterance, Wh};
use lingua::mcl::{Ent, Source};

use super::{news, own, Said};
use crate::speech::Ground;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// "And you?", "What about you?"
    AndYou,
    /// "Why?", "How come?", "Why is that?"
    Why,
    /// "And then?", "What else?", "Go on."
    More,
    /// "Really?", "Is that so?"
    Really,
}

/// The sentences of a line, each as lower-case words.
fn segments(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut flush = |cur: &mut String| {
        let t = cur.trim();
        if !t.is_empty() {
            out.push(t.to_string());
        }
        cur.clear();
    };
    for c in line.chars() {
        if matches!(c, '.' | '?' | '!') {
            flush(&mut cur);
        } else if c.is_alphanumeric() || c == '\'' {
            cur.extend(c.to_lowercase());
        } else if !cur.ends_with(' ') {
            cur.push(' ');
        }
    }
    flush(&mut cur);
    out
}

fn kind_of(segment: &str) -> Option<Kind> {
    const FILLERS: [&str; 9] = ["oh ", "well ", "hm ", "hmm ", "um ", "uh ", "ah ", "so ", "ok "];
    let mut s = segment;
    while let Some(rest) = FILLERS.iter().find_map(|f| s.strip_prefix(f)) {
        s = rest;
    }
    Some(match s {
        "and you" | "and u" | "and yourself" | "what about you" | "how about you" | "and what about you" | "and how about you" | "what about yourself" => Kind::AndYou,
        "why" | "why is that" | "why is that so" | "why so" | "why not" | "how come" | "how so" | "and why" | "but why" | "why is it" | "why though" | "why then" | "but how come" | "why is it so" => Kind::Why,
        "and then" | "what else" | "and what else" | "anything else" | "go on" | "then what" | "what next" | "what happened next" | "tell me more" | "and after that" | "what then"
        | "is there more" | "anything more" | "and what then" | "continue" | "what else is there" => Kind::More,
        "really" | "is that so" | "is that true" | "really really" | "truly" | "is it true" | "seriously" | "oh really" | "you don't say" | "no way" => Kind::Really,
        _ => return None,
    })
}

/// What the last sentence of the line is, when the line is one of the follow-ups above and the reader read the
/// sentences it has (a line whose other sentences gave no reading is not told apart).
pub fn tail(line: &str, read: usize) -> Option<Kind> {
    let seg = segments(line);
    if seg.len() != read.max(1) {
        return None;
    }
    kind_of(seg.last()?)
}

pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    /// What the resident said last in this talk.
    pub again: Option<&'a SpeechPlan>,
}

impl Ask<'_> {
    fn news(&self) -> news::Ask<'_> {
        news::Ask { me: self.me, asker: self.asker, now: self.now, reg: self.reg, g: self.g }
    }
}

fn state(q: Quality) -> bool {
    matches!(q, Quality::Hungry | Quality::Tired | Quality::Sad | Quality::Angry | Quality::Afraid | Quality::Ill | Quality::Hurt | Quality::Busy)
}

fn trade(c: Concept) -> bool {
    matches!(c, Concept::Baker | Concept::Smith | Concept::Farmer | Concept::Builder | Concept::Guard | Concept::Trader | Concept::Cook)
}

fn asking(act: Act, k: Content) -> Reading {
    Reading { utt: Utterance { act, content: Some(k), cue: None }, confidence: 92, certainty: Certainty::Sure }
}

/// The question that turns what the player told of themself back on the one asked: "I am well." is "How are you?",
/// "My name is Ada." is "What is your name?". None when the thing told has no such question.
pub fn echo(told: &Utterance) -> Option<Reading> {
    if told.act != Act::Assert {
        return None;
    }
    let c = told.content.as_ref().filter(|c| !c.neg)?;
    let about = |pred: Concept| {
        let mut k = Content::new(pred);
        k.agent = Arg::Addressee;
        k
    };
    let origin = || {
        let mut k = about(Concept::Come);
        k.place = Arg::Asked;
        asking(Act::AskWh(Wh::Where), k)
    };
    match c.pred {
        Concept::Be if c.agent == Arg::Speaker => match (c.quality, &c.thing, &c.patient) {
            (Some(Quality::Well | Quality::Good | Quality::Fine | Quality::Happy), _, _) => {
                let mut k = about(Concept::Be);
                k.quality = Some(Quality::Fine);
                Some(asking(Act::AskWh(Wh::What), k))
            }
            (Some(q), _, _) if state(q) => {
                let mut k = about(Concept::Be);
                k.quality = Some(q);
                Some(asking(Act::AskIf, k))
            }
            (None, Arg::Thing { concept, .. }, _) if trade(*concept) => {
                let mut k = about(Concept::Do);
                k.thing = Arg::Asked;
                Some(asking(Act::AskWh(Wh::What), k))
            }
            (None, _, Arg::Name(_)) => Some(origin()),
            _ => None,
        },
        Concept::Name if c.owner == Arg::Speaker => {
            let mut k = Content::new(Concept::Name);
            k.owner = Arg::Addressee;
            k.thing = Arg::Asked;
            Some(asking(Act::AskWh(Wh::What), k))
        }
        Concept::Live if c.agent == Arg::Speaker => {
            let mut k = about(Concept::Live);
            k.place = Arg::Asked;
            Some(asking(Act::AskWh(Wh::Where), k))
        }
        Concept::WorkV if c.agent == Arg::Speaker => {
            let mut k = about(Concept::WorkV);
            k.place = Arg::Asked;
            Some(asking(Act::AskWh(Wh::Where), k))
        }
        Concept::Come if c.agent == Arg::Speaker => Some(origin()),
        _ => None,
    }
}

/// How the resident has a thing they told: "I saw that ...", "Bran told me that ...", "They say that ...". The
/// thing told is the clause as held; a deed of their own is `own` and has no source to give.
fn source_of(a: &Ask, last: &SpeechPlan, yes_for_own: bool) -> Option<SpeechPlan> {
    let (items, at) = news::locate(&a.news(), last)?;
    let it = items.into_iter().nth(at)?;
    if it.own {
        return yes_for_own.then(|| Say::bare(Act::Accept).register(a.reg).said());
    }
    let mut plan = it.say.certainty(Certainty::Sure).register(a.reg).said();
    let m = plan.utt.content.as_mut()?.frame.as_mut()?.message.as_mut()?;
    m.source = match (it.evidence, it.teller) {
        (world::Evidence::Own | world::Evidence::Witnessed, _) => Source::Saw,
        (world::Evidence::Told | world::Evidence::Hearsay, Some(t)) if t == a.asker => Source::Told(Ent::Addressee),
        (world::Evidence::Told | world::Evidence::Hearsay, Some(t)) => {
            let name = a.g.sim.world().people.get(t.index())?.name.clone();
            m.names.push(name);
            Source::Told(Ent::Name(u8::try_from(m.names.len() - 1).ok()?))
        }
        (world::Evidence::Told | world::Evidence::Hearsay, None) => Source::Rumour,
    };
    Some(plan)
}

/// "Why?": the reason the last line carried, the source of the news it told, or the cause of a state the world holds.
pub fn why(a: &Ask) -> Option<SpeechPlan> {
    let last = a.again?;
    let c = last.utt.content.as_ref()?;
    if let Some(r) = c.reason.as_deref() {
        // "I have 39 coins." said alone is not "I have something for 39 coins.": the coins are what is had.
        let said = match (r.pred, &r.thing, r.coins) {
            (Concept::Have, Arg::None, Some(n)) => Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Coin)).qty(n),
            _ => Say::of_content(Act::Assert, r),
        };
        return Some(said.register(a.reg).said());
    }
    if last.utt.act == Act::Assert {
        if let Some(p) = source_of(a, last, false) {
            return Some(p);
        }
    }
    if c.pred == Concept::Be && c.agent == Arg::Speaker && !c.neg {
        if let Some(q) = c.quality.filter(|q| state(*q)) {
            let mut k = Content::new(Concept::Be);
            k.agent = Arg::Addressee;
            k.quality = Some(q);
            let ask = own::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
            let said = own::reply(&ask, Act::AskWh(Wh::Why), &k)?;
            return said.utt.content.as_ref().is_some_and(|c| c.reason.is_some()).then_some(said);
        }
    }
    None
}

fn nothing_more(reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::Name("nothing more".into())).register(reg).said()
}

/// "And then?": the next thing held after the one told, or that there is nothing more.
pub fn more(a: &Ask) -> Option<SpeechPlan> {
    let last = a.again?;
    if last.certainty == Certainty::DontKnow {
        return Some(nothing_more(a.reg));
    }
    let c = last.utt.content.as_ref()?;
    if c.pred == Concept::Know && c.thing == Arg::Name("nothing more".into()) {
        return Some(nothing_more(a.reg));
    }
    let (items, at) = news::locate(&a.news(), last)?;
    Some(items.into_iter().nth(at + 1).map_or_else(|| nothing_more(a.reg), |i| i.plan))
}

/// "Really?": the news confirmed with where it is from.
pub fn really(a: &Ask) -> Option<SpeechPlan> {
    let last = a.again?;
    if last.utt.act != Act::Assert {
        return None;
    }
    source_of(a, last, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tail_of_a_line_is_told_by_its_words() {
        assert_eq!(tail("And you?", 1), Some(Kind::AndYou));
        assert_eq!(tail("I am well. And you?", 2), Some(Kind::AndYou));
        assert_eq!(tail("and then", 0), Some(Kind::More));
        assert_eq!(tail("Oh, really?", 1), Some(Kind::Really));
        assert_eq!(tail("How come?", 1), Some(Kind::Why));
        assert_eq!(tail("Why is that?", 1), Some(Kind::Why));
        assert_eq!(tail("What else?", 0), Some(Kind::More));
        // a line whose first sentence gave no reading is not told apart
        assert_eq!(tail("Thanks. And then?", 1), None);
        assert_eq!(tail("Why is the sky blue?", 1), None);
    }

    #[test]
    fn what_the_player_told_comes_back_as_a_question() {
        let told = |line: &str| {
            let a = lingua::english::LanguageEngine::analyze(&lingua::english::Engine, line, &lingua::english::LanguageContext::everything());
            a.readings.first().map(|r| r.utt.clone()).unwrap()
        };
        let q = |line: &str| echo(&told(line)).map(|r| format!("{:?} {:?}", r.utt.act, r.utt.content.map(|c| c.pred)));
        assert_eq!(q("I am well."), Some("AskWh(What) Some(Be)".to_string()));
        assert_eq!(q("My name is Ada."), Some("AskWh(What) Some(Name)".to_string()));
        assert_eq!(q("I am a baker."), Some("AskWh(What) Some(Do)".to_string()));
        assert_eq!(q("I am tired."), Some("AskIf Some(Be)".to_string()));
        assert_eq!(q("I come from the north."), Some("AskWh(Where) Some(Come)".to_string()));
        assert_eq!(q("The bread is ready."), None);
    }
}
