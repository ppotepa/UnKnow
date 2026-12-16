//! No dead ends (packet OF, switches `ladder` and `repair`; docs/dialogs/organic.md).
//!
//! The ladder is for a question with no ready answer: (1) a partial answer from what the resident holds on
//! the topic (where a named person was last seen), (2) who would know ("Ask the smith."), from the trades of
//! the town, (3) a question back that narrows it ("Do you mean the mayor?"), (4) only then "I don't know.",
//! worded by character. Repair names the trouble: "What is a pen?", "A what?", "Which one?", "Who?", "The
//! bakery, you said?". Nothing is invented: a trade is named only when someone of it lives in the town.
use kernel::{GameTime, PersonId};
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Certainty, Concept, Content, Register, Repair, SpeechPlan, Wh};

use super::me::Me;
use super::Said;
use crate::speech::Ground;

pub struct Lad<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    /// The last line this resident said in this talk.
    pub again: Option<&'a SpeechPlan>,
}

/// The concept the language has for a trade of the town.
pub fn trade_concept(trade: &str) -> Option<Concept> {
    Some(match trade {
        "baker" => Concept::Baker,
        "smith" => Concept::Smith,
        "farmer" => Concept::Farmer,
        "carpenter" => Concept::Builder,
        "warden" => Concept::Guard,
        "stallkeeper" => Concept::Trader,
        "cook" => Concept::Cook,
        "host" => Concept::Host,
        "keeper" => Concept::Keeper,
        "clerk" => Concept::Clerk,
        "acolyte" => Concept::Acolyte,
        _ => return None,
    })
}

/// Goods the language names as a kind of food or ware and the town keeps none of.
const GOODS: [&str; 18] = ["cheese", "butter", "ale", "beer", "wine", "honey", "cake", "pie", "soup", "sugar", "oil", "ham", "sausage", "cider", "jam", "tea", "cream", "fruit"];

/// The trade whose business a thing or a place is.
fn trade_of_topic(c: Concept) -> Option<&'static str> {
    use Concept::*;
    Some(match c {
        Iron | Anvil | Axe | Knife | Spear | Bow | Hammer | Tool | Stone | Fire => "smith",
        Wood | Plank | Saw | Table | Bench | Door | Wall | Roof | Tree | Forest | Workshop | Rope => "carpenter",
        Wheat | Field | Farm | Milk | Egg | Apple | Grain | Seed | Spade | Harvest | Mill => "farmer",
        Bread | Meal | Food | Fish | Meat | Inn | Room | Bed | Hunger => "host",
        Bag | Basket | Candle | Letter | Shop | Salt | Cloth | Paper | Price | Coin => "keeper",
        Shrine | Altar | Guard => "warden",
        _ => return None,
    })
}

const GENERIC: [Concept; 10] =
    [Concept::Person, Concept::Thing, Concept::Place, Concept::Town, Concept::Help, Concept::Work, Concept::Job, Concept::News, Concept::Man, Concept::Woman];

/// What a question is about: a name, and a kind of thing.
fn topic(c: &Content) -> (Option<String>, Option<Concept>) {
    let roles = [&c.agent, &c.patient, &c.thing, &c.owner, &c.place];
    let name = roles.iter().find_map(|a| if let Arg::Name(n) = a { Some(n.clone()) } else { None });
    let kind = roles.iter().find_map(|a| match a {
        Arg::Thing { concept, .. } if !GENERIC.contains(concept) => Some(*concept),
        _ => None,
    });
    (name, kind)
}

fn lives(a: &Lad, trade: &str) -> bool {
    a.g.sim.world().people.iter().any(|p| p.id != a.me && p.trade == trade)
}

/// "I don't know.", worded by character: a reserved one says it shortly, a talker warmly.
fn dont_know(a: &Lad) -> SpeechPlan {
    let reg = match Me::of(a.me, a.asker, a.now, a.g) {
        Some(m) if m.reserved() => Register::Curt,
        Some(m) if m.talkative() && a.reg == Register::Plain => Register::Warm,
        _ => a.reg,
    };
    Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(reg).said()
}

/// The answer to a question nothing else answered: the first rung of the ladder that holds.
pub fn ladder(a: &Lad, act: Act, c: Option<&Content>) -> SpeechPlan {
    let Some(c) = c else {
        // "Really?" with nothing said before it: what is meant is asked
        return if act == Act::AskIf { Say::bare(Act::Clarify).register(a.reg).said() } else { dont_know(a) };
    };
    let (name, kind) = topic(c);
    // (1) a named person: where they were last seen, as far as it is held
    if let Some(n) = &name {
        let ask = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
        if let Some(p) = super::place::person(&ask, n).filter(|p| p.certainty != Certainty::DontKnow) {
            return p;
        }
    }
    // a place of a trade asked after: the shop of the baker, or that the town has none
    if act == Act::AskWh(Wh::Where) {
        if let Some(concept) = match &c.agent {
            Arg::Thing { concept, .. } => Some(*concept),
            _ => None,
        } {
            if let Some(trade) = ["baker", "smith", "farmer", "carpenter", "warden", "stallkeeper", "cook", "host", "keeper", "clerk", "acolyte"].into_iter().find(|t| trade_concept(t) == Some(concept)) {
                let ask = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
                return super::place::trade_where(&ask, concept, &[trade]);
            }
        }
    }
    // (2) who would know
    if let Some(trade) = kind.and_then(trade_of_topic) {
        let own = a.g.sim.world().people.get(a.me.index()).is_some_and(|p| p.trade == trade);
        if !own && lives(a, trade) {
            if let Some(t) = trade_concept(trade) {
                return Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(Np::The(t)).command().register(a.reg).said();
            }
        }
    }
    // (3) a question back, once: not when the last line said was one
    let asked_back = a.again.is_some_and(|p| matches!(p.utt.act, Act::Clarify | Act::AskIf | Act::AskWh(_)));
    if !asked_back {
        if let Some(k) = kind {
            return Say::new(Act::AskIf, Concept::Want).agent(Np::Addressee).thing(Np::The(k)).register(Register::Plain).said();
        }
        if let Some(n) = name {
            return Say::new(Act::AskIf, Concept::Want).agent(Np::Addressee).thing(Np::Name(n)).register(Register::Plain).said();
        }
    }
    // (4)
    dont_know(a)
}

/// "Who needs a hand?" with nothing held: no one.
pub fn nobody_needs(reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Need).agent(Np::Name("nobody".into())).thing(Np::Bare(Concept::Help)).register(reg).said()
}

/// The word of a span of the line, lower case.
fn word(line: &str, span: (usize, usize)) -> String {
    line.get(span.0..span.1).unwrap_or("").trim().to_lowercase()
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// What was caught of a line with words lost ("..."): "The bakery, you said?"
pub fn half_heard(line: &str) -> Option<String> {
    if !line.contains("...") {
        return None;
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let clean = |w: &str| w.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase();
    let caught = words.windows(2).find(|w| matches!(clean(w[0]).as_str(), "the" | "a" | "an") && clean(w[1]).len() > 2 && !w[1].contains("..."));
    if let Some(w) = caught {
        return Some(format!("{} {}, you said?", cap(&clean(w[0])), clean(w[1])));
    }
    let best = words.iter().map(|w| clean(w)).filter(|w| w.len() > 3).max_by_key(|w| w.len())?;
    Some(format!("{}, you said?", cap(&best)))
}

/// The pronoun of a person in the line, when the reference that could not be settled is one.
fn is_person_ref(line: &str) -> bool {
    line.split(|c: char| !c.is_alphabetic()).any(|w| matches!(w.to_lowercase().as_str(), "he" | "she" | "him" | "her" | "his" | "hers" | "they" | "them"))
}

/// The line a resident says to name the trouble, and whether it is a clause (as `repair_question`): none when
/// there is nothing to name. `have`: the line asks whether the resident has or sells a thing.
pub fn repair(r: Option<&Repair>, line: &str, have: bool, seed: u64) -> Option<(String, bool)> {
    let Some(r) = r else { return half_heard(line).map(|t| (t, true)) };
    match r {
        Repair::UnknownWord(s) | Repair::ClassWord(s) => {
            let w = word(line, *s);
            if w.is_empty() {
                return None;
            }
            // a thing the town does not hold: said plainly
            if have && GOODS.contains(&w.as_str()) {
                return Some((format!("I don't have {w}."), false));
            }
            let asked = lingua::english::repair_question(r, line);
            if asked.starts_with("What is a") {
                return Some((asked, false));
            }
            let before = line.get(..s.0).unwrap_or("").trim_end().to_lowercase();
            if !w.contains(' ') && (before.ends_with(" a") || before.ends_with(" an") || before.ends_with(" the") || before == "a" || before == "the") {
                let art = if before.ends_with("the") { "The" } else if before.ends_with(" an") || before == "an" { "An" } else { "A" };
                let lower = art.to_lowercase();
                return Some((
                    match seed % 3 {
                        0 if art != "The" => format!("What is {lower} {w}?"),
                        0 | 1 => format!("{art} what?"),
                        _ => format!("{art} {w}? What is that?"),
                    },
                    false,
                ));
            }
            Some((format!("What do you mean, {w}?"), false))
        }
        Repair::UnresolvedReferent | Repair::AmbiguousReferent | Repair::WhichOffer(_) => {
            Some((if is_person_ref(line) { "Who?".to_string() } else { "Which one?".to_string() }, true))
        }
        Repair::Ambiguous(q) => Some((q.clone(), true)),
    }
}

/// What a resident says to a line it could not follow, when it has said "Pardon?" already: it asks for the
/// part that is missing.
pub const SHORT_NAMED: [&str; 5] = ["Which part?", "I lost you there.", "Say it another way?", "Which word?", "What do you mean by that?"];

