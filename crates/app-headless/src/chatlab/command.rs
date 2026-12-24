//! The commands of the chat lab: one line of text, parsed into what it asks for (docs/lingua.md section 17.1).

use crate::dialogs::play;
use crate::dialogs::scenario::{self, Wait};
use town::features::Organic;
use town::speech::FamilyModes;
use world::items::Item;
use world::things::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leader {
    Calm,
    Neurotic,
    Off,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Say(String),
    /// A line said to nobody in particular (`/open`).
    Open(String),
    /// The request book of the town (`/requests`).
    Requests,
    To { name: String, text: String },
    Whisper(String),
    Wait(Wait),
    Seed(u64),
    Town(bool),
    Lived(u32),
    Profile(String),
    Families(FamilyModes),
    Time(u64),
    Place(Option<String>),
    Cast(String),
    Add { sel: String, at: i32 },
    Remove(String),
    Trait(Vec<(String, u8)>),
    Leader(Leader),
    Switch { name: String, on: bool },
    Mood(Vec<(String, u8)>),
    Hunger(u8),
    Coins { amount: u32, name: Option<String> },
    Believe { good: Kind, amount: u16, name: Option<String> },
    Stock { good: Kind, amount: u16 },
    /// `/offer ITEM COUNT COINS`: the person spoken with wants COUNT of ITEM brought for COINS (a spoken offer of the town's list of work).
    Offer { item: Item, count: u16, coins: u32 },
    Knows { text: String, from: Option<String> },
    Who,
    People,
    Why,
    Memory,
    Mem(Option<String>),
    Focus,
    Status,
    Digest,
    Help,
    Settings,
    Choices(String),
    Undo,
    Reset,
    MemDir(String),
    Save(String),
    Load(String),
    Export(String),
    Compare(String),
    Parse(String),
    Expect(String),
    /// The row of the last line said; with `head`, the names of the columns first.
    Row { head: bool },
    /// The people the last line reached, and how.
    Heard,
    /// `/trouble boar [1-3]` starts the boar trouble, `/trouble end` ends it; the words after the command.
    Trouble(String),
    /// `/request kill-boar NAME [COINS]`: that person posts a request to kill the boar; the words after the command.
    Request(String),
    Lang(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Said, waited or changed now; kept in order in the session: Say, To, Whisper, Wait, Mood, Hunger, Knows, Coins, Believe, Stock, Trouble, Request.
    Live,
    /// Changes how the town is born; a rebuild: Seed, Profile, Time, Place, Cast, Add, Remove, Trait, Leader, Switch.
    Scene,
    /// Changes nothing: Who, People, Why, Memory, Mem, Focus, Status, Digest, Help, Settings, Choices, Parse, Expect, Row, Heard.
    Look,
    /// Works on the session itself: Undo, Reset, MemDir, Save, Load, Export, Compare, Lang.
    Session,
}

impl Command {
    pub fn class(&self) -> Class {
        match self {
            Command::Say(_)
            | Command::Open(_)
            | Command::To { .. }
            | Command::Whisper(_)
            | Command::Wait(_)
            | Command::Mood(_)
            | Command::Hunger(_)
            | Command::Coins { .. }
            | Command::Believe { .. }
            | Command::Stock { .. }
            | Command::Offer { .. }
            | Command::Knows { .. }
            | Command::Trouble(_)
            | Command::Request(_) => Class::Live,
            Command::Seed(_)
            | Command::Town(_)
            | Command::Lived(_)
            | Command::Profile(_)
            | Command::Families(_)
            | Command::Time(_)
            | Command::Place(_)
            | Command::Cast(_)
            | Command::Add { .. }
            | Command::Remove(_)
            | Command::Trait(_)
            | Command::Leader(_)
            | Command::Switch { .. } => Class::Scene,
            Command::Who
            | Command::People
            | Command::Requests
            | Command::Why
            | Command::Memory
            | Command::Mem(_)
            | Command::Focus
            | Command::Digest
            | Command::Status
            | Command::Help
            | Command::Settings
            | Command::Choices(_)
            | Command::Parse(_)
            | Command::Expect(_)
            | Command::Row { .. }
            | Command::Heard => Class::Look,
            Command::Undo
            | Command::Reset
            | Command::MemDir(_)
            | Command::Save(_)
            | Command::Load(_)
            | Command::Export(_)
            | Command::Compare(_)
            | Command::Lang(_) => Class::Session,
        }
    }
}

/// Ok(None) for an empty line or a comment (`#`). A line not starting with `/` is Say (trimmed).
pub fn parse(line: &str) -> Result<Option<Command>, String> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(None);
    }
    let Some(body) = line.strip_prefix('/') else {
        return Ok(Some(Command::Say(line.to_string())));
    };
    let (word, rest) = body.split_once(char::is_whitespace).map_or((body, ""), |(w, r)| (w, r.trim()));
    let cmd = match word.to_ascii_lowercase().as_str() {
        "to" => {
            let (name, text) = rest
                .split_once(char::is_whitespace)
                .map(|(n, t)| (n, t.trim()))
                .filter(|(_, t)| !t.is_empty())
                .ok_or_else(|| usage("to", "write a name, then the text"))?;
            Command::To { name: name.to_string(), text: text.to_string() }
        }
        "open" => Command::Open(required("open", rest)?),
        "whisper" => Command::Whisper(required("whisper", rest)?),
        "wait" => Command::Wait(scenario::wait(rest).map_err(|e| usage("wait", if e.contains("too long") { "that is too long a wait" } else { "" }))?),
        "seed" => Command::Seed(rest.parse().map_err(|_| usage("seed", "write a number"))?),
        "town" => Command::Town(match rest {
            "small" => true,
            "default" => false,
            _ => return Err(usage("town", "write small or default")),
        }),
        "lived" => Command::Lived(scenario::lived(rest).map_err(|_| usage("lived", "write a number of days, at most a year"))?),
        "profile" => Command::Profile(one_word("profile", rest)?),
        "families" => Command::Families(FamilyModes::parse(rest)?),
        "time" => {
            let bad = || usage("time", "write HH:MM or +N HH:MM");
            let (day, clock) = if let Some(later) = rest.strip_prefix('+') {
                let (day, clock) = later.split_once(char::is_whitespace).ok_or_else(bad)?;
                (day.parse::<u32>().map_err(|_| bad())?, clock.trim())
            } else {
                (0, rest)
            };
            Command::Time(u64::from(day) * kernel::GameTime::DAY + scenario::clock(clock).map_err(|_| bad())?)
        },
        "place" => Command::Place(if rest.eq_ignore_ascii_case("any") { None } else { Some(one_word("place", rest)?) }),
        "cast" => Command::Cast(one_word("cast", rest)?),
        "add" => {
            let words: Vec<&str> = rest.split_whitespace().collect();
            match words.as_slice() {
                [sel] => Command::Add { sel: sel.to_string(), at: 1 },
                [sel, at, n] if at.eq_ignore_ascii_case("at") => {
                    let at = n.parse::<i32>().ok().filter(|n| (1..=10).contains(n)).ok_or_else(|| usage("add", "at N is 1 to 10"))?;
                    Command::Add { sel: sel.to_string(), at }
                }
                _ => return Err(usage("add", "write SEL [at N]")),
            }
        }
        "remove" => Command::Remove(one_word("remove", rest)?),
        "trait" => Command::Trait(named_pairs("trait", rest, &play::trait_names())?),
        "leader" => Command::Leader(match rest.to_ascii_lowercase().as_str() {
            "calm" => Leader::Calm,
            "neurotic" => Leader::Neurotic,
            "none" => Leader::Off,
            _ => return Err(usage("leader", "write calm, neurotic or none")),
        }),
        "switch" => {
            let words: Vec<&str> = rest.split_whitespace().collect();
            let [name, state] = words.as_slice() else {
                return Err(usage("switch", "write NAME on or off"));
            };
            let name = name.to_ascii_lowercase();
            let on = match state.to_ascii_lowercase().as_str() {
                "on" => true,
                "off" => false,
                _ => return Err(usage("switch", "write on or off")),
            };
            if name == "all" || name == "none" || name.contains(',') || Organic::parse(&name).is_err() {
                return Err(usage("switch", &format!("one switch of {}", Organic::NAMES.join(", "))));
            }
            Command::Switch { name, on }
        }
        "mood" => Command::Mood(named_pairs("mood", rest, &["anxiety", "irritability", "suspicion"].map(String::from))?),
        "hunger" => Command::Hunger(percent(rest).ok_or_else(|| usage("hunger", "write 0 to 100"))?),
        "coins" => {
            let (amount, name) = number_and_name("coins", rest, 100_000)?;
            Command::Coins { amount, name }
        }
        "believe" => {
            let (word, tail) = rest.split_once(char::is_whitespace).map_or((rest, ""), |(w, t)| (w, t.trim()));
            let good = good_kind("believe", word)?;
            let (count, name) = number_and_name("believe", tail, u32::from(u16::MAX))?;
            // At most 65535 by the check of number_and_name.
            Command::Believe { good, amount: count as u16, name }
        }
        "stock" => {
            let words: Vec<&str> = rest.split_whitespace().collect();
            let [word, count] = words.as_slice() else {
                return Err(usage("stock", "write a good and a number from 0 to 65535"));
            };
            let good = good_kind("stock", word)?;
            let amount = count.parse::<u16>().map_err(|_| usage("stock", "write a number from 0 to 65535"))?;
            Command::Stock { good, amount }
        }
        "offer" => {
            let words: Vec<&str> = rest.split_whitespace().collect();
            let [word, count, coins] = words.as_slice() else {
                return Err(usage("offer", "write an item, a count and the coins it pays"));
            };
            let item = Item::ALL.into_iter().find(|i| i.graph_name().eq_ignore_ascii_case(word)).ok_or_else(|| usage("offer", "write an item of the world, such as Bread"))?;
            let count = count.parse::<u16>().ok().filter(|&n| n > 0).ok_or_else(|| usage("offer", "the count is a number from 1 to 65535"))?;
            let coins = coins.parse::<u32>().map_err(|_| usage("offer", "the coins are a number"))?;
            Command::Offer { item, count, coins }
        }
        "knows" => Command::Knows { text: knows_text(rest)?, from: knows_from(rest)? },
        "who" => bare("who", rest, Command::Who)?,
        "people" => bare("people", rest, Command::People)?,
        "why" => bare("why", rest, Command::Why)?,
        "requests" => bare("requests", rest, Command::Requests)?,
        "digest" => bare("digest", rest, Command::Digest)?,
        "memory" => bare("memory", rest, Command::Memory)?,
        "mem" => Command::Mem(if rest.is_empty() { None } else { Some(one_word("mem", rest)?) }),
        "memdir" => Command::MemDir(required("memdir", rest)?),
        "focus" => bare("focus", rest, Command::Focus)?,
        "status" => bare("status", rest, Command::Status)?,
        "help" => bare("help", rest, Command::Help)?,
        "settings" => bare("settings", rest, Command::Settings)?,
        "choices" => Command::Choices(one_word("choices", rest)?),
        "undo" => bare("undo", rest, Command::Undo)?,
        "reset" => bare("reset", rest, Command::Reset)?,
        "save" => Command::Save(required("save", rest)?),
        "load" => Command::Load(required("load", rest)?),
        "export" => Command::Export(required("export", rest)?),
        "compare" => {
            let inner = required("compare", rest)?;
            let scene_or_live = match parse(&inner) {
                Ok(Some(c)) => {
                    c.class() == Class::Scene
                        || matches!(
                            c,
                            Command::Wait(_) | Command::Mood(_) | Command::Hunger(_) | Command::Coins { .. } | Command::Believe { .. } | Command::Stock { .. } | Command::Offer { .. } | Command::Knows { .. } | Command::Trouble(_) | Command::Request(_)
                        )
                }
                Ok(None) => false,
                Err(e) => return Err(usage("compare", &e)),
            };
            if !scene_or_live {
                return Err(usage("compare", "write a line that changes the scene, or a wait, mood, hunger, coins, believe, stock or knows line"));
            }
            Command::Compare(inner)
        }
        "parse" => Command::Parse(required("parse", rest)?),
        "expect" => Command::Expect(required("expect", rest)?),
        "row" => Command::Row {
            head: match rest {
                "" => false,
                "head" => true,
                _ => return Err(usage("row", "write nothing or head")),
            },
        },
        "heard" => bare("heard", rest, Command::Heard)?,
        "trouble" => {
            let what = required("trouble", rest)?;
            let words: Vec<&str> = what.split_whitespace().collect();
            if !matches!(words[..], ["end"] | ["boar"] | ["boar", "1" | "2" | "3"]) {
                return Err(usage("trouble", "write boar, boar 1 to 3, or end"));
            }
            Command::Trouble(what)
        }
        "request" => {
            let text = required("request", rest)?;
            let words: Vec<&str> = text.split_whitespace().collect();
            let known = match words[..] {
                ["kill-boar", _] => true,
                ["kill-boar", _, coins] => coins.parse::<u16>().is_ok(),
                _ => false,
            };
            if !known {
                return Err(usage("request", "write kill-boar, the resident's name and, if wanted, the coins"));
            }
            Command::Request(text)
        }
        "lang" => Command::Lang(required("lang", rest)?),
        _ => return Err(format!("unknown command /{word}; try /help")),
    };
    Ok(Some(cmd))
}

/// The slash commands with their arguments as shown, and a one-line help, for `/help`.
pub const HELP: &[(&str, &str, &str)] = &[
    ("/to", "NAME TEXT", "says TEXT to that person of the cast"),
    ("/open", "TEXT", "says TEXT to nobody in particular, as a plain line typed in the game"),
    ("/whisper", "TEXT", "whispers TEXT"),
    ("/wait", "30m | 2h | 1d | next day", "lets game time pass"),
    ("/seed", "N", "the seed of the town; rebuilds"),
    ("/town", "small | default", "the size of the town: the game's (44 tiles, 16 people) or the lab's; rebuilds"),
    ("/lived", "DAYS", "how long the town lived before the visitor came (60 in the game, 0 here); rebuilds"),
    ("/profile", "NAME", "the profile the town runs; rebuilds"),
    ("/time", "[+N] HH:MM", "advance to the first line, optionally N days later; rebuilds"),
    ("/families", "FAMILY=MODE,...", "set the answer modes selected, observe or legacy; rebuilds"),
    ("/place", "WORD", "where they are met (any clears); rebuilds"),
    ("/cast", "SEL", "the person spoken with; rebuilds"),
    ("/add", "SEL [at N]", "a person standing by, N tiles away (1 to 10); rebuilds"),
    ("/remove", "NAME", "takes a person away; rebuilds"),
    ("/trait", "NAME=V ...", "temperament or character, 0 to 100, from birth; rebuilds"),
    ("/leader", "calm | neurotic | none", "the leader; rebuilds"),
    ("/switch", "NAME on | off", "an organic speech switch; rebuilds"),
    ("/mood", "NAME=V ...", "anxiety, irritability or suspicion, 0 to 100, from now on"),
    ("/hunger", "V", "hunger, 0 to 100, from now on"),
    ("/coins", "N [NAME]", "the purse of the person spoken with (or NAME) becomes N coins, through the ledger; from now on"),
    ("/believe", "GOOD N [NAME]", "the workplace of the person (or NAME) is believed to hold N of GOOD (Loaf, Flour...); the stock stays; from now on"),
    ("/stock", "GOOD N", "the true stock of GOOD at the workplace of the person spoken with becomes N, through the ledger; from now on"),
    ("/offer", "ITEM N COINS", "the person spoken with offers COINS for N of ITEM, as a piece of work on the town's list; from now on"),
    ("/knows", "\"TEXT\" [from SEL]", "SEL (the visitor when left out) says TEXT to the person"),
    ("/who", "", "looks; changes nothing"),
    ("/people", "", "looks; changes nothing"),
    ("/requests", "", "the request book: id, wish, author, backers with shares, reward, open or done"),
    ("/why", "", "looks; changes nothing"),
    ("/memory", "", "looks; changes nothing"),
    ("/mem", "[NAME]", "the records of the memory of the person (or NAME), newest last; changes nothing"),
    ("/parse", "TEXT", "how the chart reads TEXT: classes, construction, verdict, message; changes nothing"),
    ("/expect", "TEXT", "the classes that may follow TEXT; changes nothing"),
    ("/row", "[head]", "the row of the last line said, tab separated (head: the names of the columns first); changes nothing"),
    ("/heard", "", "the people the last line reached, and how; changes nothing"),
    ("/trouble", "boar [1-3] | end", "starts the boar trouble, or ends it as a kill does; from now on"),
    ("/request", "kill-boar NAME [COINS]", "NAME knows of the boar and posts the request, 13 coins when left out; from now on"),
    ("/lang", "DIR", "reads the grammar texts DIR has (grammar, turns, questions, complex) from now on"),
    ("/memdir", "DIR", "writes the memory of each person with records to DIR/ID-NAME.mem, and the rows of the lines said to DIR/rows.tsv, after every line"),
    ("/focus", "", "looks; changes nothing"),
    ("/status", "", "looks; changes nothing"),
    ("/digest", "", "reports the simulation tick, world hash and town hash"),
    ("/undo", "", "drops the last line of the session"),
    ("/reset", "", "drops all lines of the session"),
    ("/save", "FILE", "writes the session to a file"),
    ("/load", "FILE", "replaces the session with a file's lines"),
    ("/export", "FILE", "writes a scenario of the dialogs format"),
    ("/compare", "LINE", "plays the session again with LINE added and shows the replies that differ"),
    ("/help", "", "lists the commands"),
    ("/settings", "", "lists the settings"),
    ("/choices", "NAME", "lists the choices of a setting"),
];

/// `usage: /NAME ARGS`, then `: REASON` when there is one.
fn usage(name: &str, reason: &str) -> String {
    let args = HELP.iter().find(|h| h.0 == format!("/{name}")).map_or("", |h| h.1);
    let mut s = format!("usage: /{name} {args}").trim_end().to_string();
    if !reason.is_empty() {
        s.push_str(": ");
        s.push_str(reason);
    }
    s
}

fn required(name: &str, rest: &str) -> Result<String, String> {
    if rest.is_empty() { Err(usage(name, "")) } else { Ok(rest.to_string()) }
}

fn one_word(name: &str, rest: &str) -> Result<String, String> {
    match rest.split_whitespace().collect::<Vec<_>>().as_slice() {
        [word] => Ok(word.to_string()),
        _ => Err(usage(name, "")),
    }
}

fn bare(name: &str, rest: &str, cmd: Command) -> Result<Command, String> {
    if rest.is_empty() { Ok(cmd) } else { Err(usage(name, "takes no arguments")) }
}

fn percent(rest: &str) -> Option<u8> {
    rest.parse::<u8>().ok().filter(|v| *v <= 100)
}

/// `N [NAME]`: a number from 0 to `max`, and the name of a person when one is given.
fn number_and_name(name: &str, rest: &str, max: u32) -> Result<(u32, Option<String>), String> {
    let words: Vec<&str> = rest.split_whitespace().collect();
    let (count, who) = match words.as_slice() {
        [count] => (*count, None),
        [count, who] => (*count, Some(who.to_string())),
        _ => return Err(usage(name, &format!("write a number from 0 to {max}"))),
    };
    let n = count.parse::<u32>().ok().filter(|n| *n <= max).ok_or_else(|| usage(name, &format!("write a number from 0 to {max}")))?;
    Ok((n, who))
}

/// A kind of thing by its `Debug` name, in any case: `Loaf`, `flour`, `Wood`.
fn good_kind(name: &str, word: &str) -> Result<Kind, String> {
    const KINDS: [Kind; 22] = [
        Kind::Table,
        Kind::Shelf,
        Kind::Counter,
        Kind::Barrel,
        Kind::Chest,
        Kind::Basket,
        Kind::Bowl,
        Kind::Cup,
        Kind::Loaf,
        Kind::Stew,
        Kind::Grain,
        Kind::Flour,
        Kind::Seed,
        Kind::Wood,
        Kind::Plank,
        Kind::Axe,
        Kind::Saw,
        Kind::Hammer,
        Kind::Spade,
        Kind::Notebook,
        Kind::Key,
        Kind::Lamp,
    ];
    KINDS
        .into_iter()
        .find(|k| format!("{k:?}").eq_ignore_ascii_case(word))
        .ok_or_else(|| usage(name, &format!("unknown good {word:?}; write a kind of thing such as Loaf, Flour, Grain or Wood")))
}

/// `name=V ...` for the names allowed; the names are lowercased by `scenario::pairs`.
fn named_pairs(name: &str, rest: &str, allowed: &[String]) -> Result<Vec<(String, u8)>, String> {
    if rest.is_empty() {
        return Err(usage(name, ""));
    }
    let list = scenario::pairs(rest, name).map_err(|e| usage(name, &e))?;
    for (key, _) in &list {
        if !allowed.iter().any(|a| a.eq_ignore_ascii_case(key)) {
            return Err(usage(name, &format!("unknown {name} {key}; use {}", allowed.join(", "))));
        }
    }
    Ok(list)
}

fn knows_usage() -> String {
    usage("knows", "write \"TEXT\" [from SEL]")
}

/// The text between the first and the last double quote of `"TEXT" [from SEL]`.
fn knows_text(rest: &str) -> Result<String, String> {
    let inner = rest.strip_prefix('"').ok_or_else(knows_usage)?;
    let close = inner.rfind('"').ok_or_else(knows_usage)?;
    let text = inner[..close].trim();
    if text.is_empty() {
        return Err(knows_usage());
    }
    Ok(text.to_string())
}

/// The SEL after the closing quote of `"TEXT" from SEL`; None when there is no `from`.
fn knows_from(rest: &str) -> Result<Option<String>, String> {
    let inner = rest.strip_prefix('"').ok_or_else(knows_usage)?;
    let close = inner.rfind('"').ok_or_else(knows_usage)?;
    let tail: Vec<&str> = inner[close + 1..].split_whitespace().collect();
    match tail.as_slice() {
        [] => Ok(None),
        [from, sel] if from.eq_ignore_ascii_case("from") => Ok(Some(sel.to_string())),
        _ => Err(knows_usage()),
    }
}

#[cfg(test)]
mod tests;
