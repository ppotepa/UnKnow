//! The town's voice (packet 4L11): the setting of a speaker (a variant of the greeting, a second word
//! for an item, the part of the day, the name of the person spoken to) and the wording of the bare
//! acts that the town has always said, as data by register. Nothing here changes a fact: only how
//! the speaker words it.

use super::Piece;
use crate::english::{Daypart, Register};
use crate::mcl::legend;
use crate::mcl::{Act, Ent, Message, Node, Role};
use std::cell::RefCell;

/// How a speaker words things that the message leaves open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Setting {
    /// 0 the usual greeting; 1 "greetings"; 2 "hello"; 3 "hey".
    pub greeting: u8,
    /// Odd: the second word of an item that has one (flour, timber).
    pub item: u8,
    /// The part of the day, for greetings and farewells.
    pub daypart: Option<Daypart>,
    /// The name of the person spoken to.
    pub addressee: Option<String>,
    /// The speaker's own turns of phrase (packet OD); all zeros is the plain wording.
    pub idiom: Idiom,
    /// The speaker's language profile (6L3); the default is the full speaker.
    pub profile: crate::mcl::profile::Profile,
}

/// A speaker's idiolect: an index for each of the places where a wording is the speaker's own. Zero is
/// the usual wording everywhere; the wordings are read by the reader (`idiom_wordings_read_back`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Idiom {
    /// A filler before a statement: 0 none, 1 "well", 2 "hm", 3 "um", 4 "er".
    pub opener: u8,
    /// A word for yes (plain and warm speech): 0 "yes", 1 "sure", 2 "of course", 3 "certainly", 4 "agreed".
    pub yes: u8,
    /// A word for no: 0 "no", 1 "nope", 2 "no thanks", 3 "no way", 4 "not really".
    pub no: u8,
    /// A way to thank: 0 "thank you", 1 "thanks", 2 "thanks a lot", 3 "thank you kindly", 4 "many thanks".
    pub thanks: u8,
    /// A way to take leave: 0 "goodbye", 1 "bye", 2 "take care", 3 "farewell", 4 "see you", 5 "so long".
    pub farewell: u8,
    /// 1: the speaker hedges as "I believe" where the plain wording says "I think".
    pub hedge: u8,
}

/// How many wordings each place of an idiom has.
pub const IDIOM_SIZES: [u8; 6] = [5, 5, 5, 5, 6, 2];

const OPENERS: [&str; 5] = ["", "well", "hm", "um", "er"];
const YES: [&str; 5] = ["yes", "sure", "of course", "certainly", "agreed"];
const NO: [&str; 5] = ["no", "nope", "no thanks", "no way", "not really"];
const THANKS: [&str; 5] = ["thank you", "thanks", "thanks a lot", "thank you kindly", "many thanks"];
const FAREWELLS: [&str; 6] = ["goodbye", "bye", "take care", "farewell", "see you", "so long"];

impl Idiom {
    /// The filler said before a statement, if the speaker has one.
    pub fn opener_word(&self) -> Option<&'static str> {
        OPENERS.get(self.opener as usize).copied().filter(|w| !w.is_empty())
    }
}

thread_local! {
    static CURRENT: RefCell<Option<Setting>> = const { RefCell::new(None) };
}

/// The setting of the line being composed, if the speaker has one.
pub(super) fn current() -> Option<Setting> {
    CURRENT.with(|c| c.borrow().clone())
}

/// Runs `f` with `set` as the setting of the line.
pub(super) fn with<T>(set: &Setting, f: impl FnOnce() -> T) -> T {
    let before = CURRENT.with(|c| c.replace(Some(set.clone())));
    let out = f();
    CURRENT.with(|c| *c.borrow_mut() = before);
    out
}

/// The second word of an item, for an odd item variant.
pub(super) fn synonym(c: &'static str) -> Option<&'static str> {
    match c {
        "wheat" => Some("flour"),
        "wood" => Some("timber"),
        _ => None,
    }
}

/// A number as digits with a life as long as the program: a few distinct prices are ever met.
pub(super) fn digits(n: u32) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static TABLE: OnceLock<Mutex<HashMap<u32, &'static str>>> = OnceLock::new();
    let mut t = TABLE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner());
    t.entry(n).or_insert_with(|| Box::leak(n.to_string().into_boxed_str()))
}

/// "on day 60": a day above twelve, in digits.
pub(super) fn day_in_digits(n: u32) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static TABLE: OnceLock<Mutex<HashMap<u32, &'static str>>> = OnceLock::new();
    let mut t = TABLE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner());
    t.entry(n).or_insert_with(|| Box::leak(format!("on day {n}").into_boxed_str()))
}

fn pick(reg: Register, plain: &'static str, warm: &'static str, polite: &'static str, curt: &'static str) -> &'static str {
    match reg {
        Register::Plain => plain,
        Register::Warm => warm,
        Register::Polite => polite,
        Register::Curt => curt,
    }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

fn greeting_for(d: Daypart) -> &'static str {
    match d {
        Daypart::Morning => "good morning",
        Daypart::Day => "good day",
        Daypart::Evening | Daypart::Night => "good evening",
    }
}

fn ev_of(m: &Message) -> Option<(&'static str, &[(Role, crate::mcl::NodeId)])> {
    match m.nodes.first() {
        Some(Node::Ev { attrs, .. }) if attrs.negative => Some(("Not", &[])),
        Some(Node::Ev { concept, roles, .. }) => Some((legend::name_of(*concept), roles)),
        Some(Node::Op { .. }) => Some(("Op", &[])),
        _ => None,
    }
}

fn role_ent(m: &Message, roles: &[(Role, crate::mcl::NodeId)], r: Role) -> Option<Ent> {
    let id = roles.iter().find(|(k, _)| *k == r)?.1;
    match m.nodes.get(id.0 as usize) {
        Some(Node::En(e)) => Some(e.clone()),
        _ => None,
    }
}

/// The line of a bare act in the voice, as a sentence with its mark: none when the voice has
/// nothing of its own for the message.
pub(super) fn bare(m: &Message, reg: Register, set: &Setting) -> Option<Piece> {
    let mark = |s: &str, bang: bool| Piece::Text(format!("{}{}", cap(s), if bang { '!' } else { '.' }));
    let warm = reg == Register::Warm;
    let ev = ev_of(m);
    let text = |s: &'static str| Some(Piece::Text(s.to_string()));
    match (m.act, ev.as_ref()) {
        (Act::Greet, Some(("Meet", roles))) if role_ent(m, roles, Role::Agent) == Some(Ent::Speaker) => {
            Some(mark(pick(reg, "nice to meet you", "nice to meet you", "pleased to meet you", "nice to meet you"), warm))
        }
        (Act::Greet, Some(("See", roles))) if role_ent(m, roles, Role::Agent) == Some(Ent::Speaker) => {
            Some(mark(pick(reg, "long time no see", "good to see you", "nice to see you", "long time no see"), warm))
        }
        (Act::Greet, None) => {
            let name = set.addressee.as_deref();
            let form = match set.greeting {
                1 => Some("greetings"),
                2 => Some("hello"),
                3 => Some("hey"),
                _ => None,
            };
            let with_name = |w: &str| match name {
                Some(n) => format!("{w}, {n}"),
                None => w.to_string(),
            };
            Some(match reg {
                Register::Curt => mark("hi", false),
                _ if form.is_some() => {
                    let w = form.unwrap_or("hello");
                    if warm { mark(&with_name(w), true) } else { mark(w, false) }
                }
                Register::Warm => mark(&with_name(set.daypart.map_or("hello", greeting_for)), true),
                _ if set.daypart.is_some() => mark(set.daypart.map_or("hello", greeting_for), false),
                Register::Polite => mark("good day", false),
                _ => mark("hello", false),
            })
        }
        (Act::Farewell, None) => Some(mark(
            match reg {
                Register::Curt => "bye",
                _ if set.daypart == Some(Daypart::Night) => "good night",
                Register::Polite => match set.idiom.farewell {
                    // A polite leave-taking keeps to the courteous words of the speaker's own.
                    f @ (2 | 3 | 5) => FAREWELLS[f as usize],
                    1 | 4 => "goodbye",
                    _ => "farewell",
                },
                Register::Plain | Register::Warm if set.idiom.farewell != 0 => FAREWELLS.get(set.idiom.farewell as usize).copied().unwrap_or("goodbye"),
                _ => "goodbye",
            },
            warm,
        )),
        (Act::Thank, None) if set.idiom.thanks != 0 && matches!(reg, Register::Plain | Register::Warm) => {
            Some(mark(THANKS.get(set.idiom.thanks as usize).copied().unwrap_or("thank you"), warm))
        }
        (Act::Thank, None) if matches!(set.idiom.thanks, 3 | 4) && reg == Register::Polite => {
            Some(mark(THANKS[set.idiom.thanks as usize], false))
        }
        (Act::Thank, None) => Some(mark(pick(reg, "thank you", "thank you so much", "thank you very much", "thanks"), warm)),
        (Act::Apologise, None) => Some(mark(pick(reg, "sorry", "I am so sorry", "I am very sorry", "sorry"), false)),
        (Act::Accept, Some(("Sell", roles))) if role_ent(m, roles, Role::Agent) == Some(Ent::Speaker) => {
            Some(mark(pick(reg, "done", "here you are", "here you are", "done"), false))
        }
        (Act::Accept, None) if reg == Register::Plain && set.idiom.yes != 0 => Some(mark(YES.get(set.idiom.yes as usize).copied().unwrap_or("yes"), false)),
        (Act::Accept, None) => Some(mark(pick(reg, "yes", "yes, gladly", "yes of course", "ok"), false)),
        (Act::Refuse, None) if reg == Register::Plain && set.idiom.no != 0 => Some(mark(NO.get(set.idiom.no as usize).copied().unwrap_or("no"), false)),
        (Act::Refuse, None) if reg == Register::Polite && set.idiom.no != 0 => {
            Some(mark(["no thanks", "no thanks", "no thank you", "no thank you", "no thanks"][set.idiom.no as usize % 5], false))
        }
        (Act::Refuse, None) => Some(mark(pick(reg, "no", "no thank you", "no thanks", "no"), false)),
        (Act::Clarify, None) => {
            let w = pick(reg, "what do you mean", "pardon", "sorry, what do you mean", "what");
            Some(Piece::Text(format!("{}?", cap(w))))
        }
        (Act::Exclaim, Some(("Aid", roles)))
            if role_ent(m, roles, Role::Agent) == Some(Ent::Speaker) && role_ent(m, roles, Role::Recipient) == Some(Ent::Addressee) =>
        {
            Some(mark(pick(reg, "you are welcome", "my pleasure", "you are very welcome", "no problem"), warm))
        }
        (Act::Exclaim, None) => text("Oh!"),
        _ => None,
    }
}
