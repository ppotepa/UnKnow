//! The scenario file of the dialogue lab: plain text, one suite per file (`docs/dialogs/`).
//!
//! Lines before the first `scenario` set defaults for every scenario of the suite. Directives, one a line:
//!
//! ```text
//! suite NAME                  (header only) the suite's name; the file name when absent
//! scenario NAME               starts a scenario; `category WORD` names its group (default: the name up to the first dash)
//! seed N                      the world seed
//! profile P                   the profile the town runs (default dev-talk); `dialogs --profile` overrides it
//! resident role baker         who is spoken to: the first person of that trade (`elder`: the oldest person) ...
//! resident id 7               ... or a person by number (`resident name Elna`: by full name or first word)
//! place tavern                where they are met: a place kind or a name; searched for within two days (default: wherever they are)
//! time 10:00                  the clock time of the first line on the first day (default 10:00)
//! trait warmth=90 gossip=10   overrides: temperament (openness discipline sociability warmth neuroticism) and character traits, 0 to 100
//! mood anxiety=40             overrides: tension of the resident, anxiety irritability suspicion, 0 to 100
//! need hunger=80              overrides: hunger, 0 to 100
//! say TEXT                    the player's line
//! follow TEXT                 a line meant as a follow-up that needs the thread (indicator a applies)
//! tell TEXT                   a line that tells the resident something about the player (indicator c applies)
//! wait 30m | 2h | 1d | next day
//! trouble boar [1-3]          the boar trouble starts (severity 2 when left out); `trouble end` ends it
//! request kill-boar [COINS]   the resident posts a request to kill the boar (13 coins when left out)
//! purse N                     the player's purse becomes N coins
//! bystander role smith at 3   a third person (one or two): the first of that trade, or `bystander id 7`, `at N` tiles from the resident (default 1)
//! whisper TEXT                the player whispers to the resident
//! between TEXT                the resident says TEXT aloud to the first bystander (two residents talk)
//! ask1 TEXT | ask2 TEXT       the player's line, addressed to the first or the second bystander
//! ```
//!
//! `#` starts a comment line. `end` closes a scenario (optional).

use std::str::FromStr;

use kernel::GameTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sel {
    Role(String),
    Id(u32),
    /// Full name or first word, in lower case.
    Name(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Plain,
    Follow,
    Tell,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    Secs(u64),
    NextDay,
}

/// Who a line of a scenario with a bystander is aimed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    /// The player whispers to the resident.
    Whisper,
    /// The resident speaks to the first bystander.
    Between,
    /// The player speaks to the bystander of that number (0 first).
    Ask(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Say(String, Tag),
    Aimed(Aim, String),
    Wait(Wait),
    /// The boar trouble starts at a severity, or ends.
    Trouble(Option<u8>),
    /// The resident posts a request to kill the boar for this many coins.
    Request(u16),
    /// The player's purse becomes this many coins.
    Purse(u32),
}

/// A third person beside the player and the resident.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bystander {
    pub sel: Sel,
    /// Tiles from the resident.
    pub at: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Edits {
    pub traits: Vec<(String, u8)>,
    pub mood: Vec<(String, u8)>,
    pub needs: Vec<(String, u8)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scenario {
    pub name: String,
    pub category: String,
    pub seed: u64,
    /// The town of the game's size (`town small`: 44 tiles, 16 people) instead of the lab's (96, 30).
    pub small: bool,
    /// Days the town lived before the visitor came (`lived 60`, as the game starts).
    pub lived: u32,
    pub profile: Option<String>,
    pub sel: Sel,
    pub place: Option<String>,
    /// Seconds into the day of the first line.
    pub time: u64,
    pub edits: Edits,
    pub bystanders: Vec<Bystander>,
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug)]
pub struct Suite {
    pub name: String,
    pub scenarios: Vec<Scenario>,
}

/// Days lived before the visitor comes: 0 to a year.
pub(crate) fn lived(rest: &str) -> Result<u32, String> {
    rest.parse().ok().filter(|&d| u64::from(d) <= sim::YEAR).ok_or_else(|| format!("bad lived {rest:?}; write a number of days from 0 to {}", sim::YEAR))
}

fn defaults() -> Scenario {
    Scenario { name: String::new(), category: String::new(), seed: 1, small: false, lived: 0, profile: None, sel: Sel::Role("baker".into()), place: None, time: 10 * 3600, edits: Edits::default(), bystanders: Vec::new(), steps: Vec::new() }
}

pub(crate) fn pairs(rest: &str, what: &str) -> Result<Vec<(String, u8)>, String> {
    rest.split_whitespace()
        .map(|w| {
            let (k, v) = w.split_once('=').ok_or_else(|| format!("{what}: write name=number, not {w:?}"))?;
            let v = u8::from_str(v).ok().filter(|v| *v <= 100).ok_or_else(|| format!("{what}: {v:?} is not a number from 0 to 100"))?;
            Ok((k.to_lowercase(), v))
        })
        .collect()
}

pub(crate) fn clock(w: &str) -> Result<u64, String> {
    let (h, m) = w.split_once(':').ok_or_else(|| format!("bad time {w:?}; write HH:MM"))?;
    let (h, m): (u64, u64) = (h.parse().map_err(|_| format!("bad time {w:?}"))?, m.parse().map_err(|_| format!("bad time {w:?}"))?);
    if h < 24 && m < 60 { Ok(h * 3600 + m * 60) } else { Err(format!("bad time {w:?}")) }
}

pub(crate) fn wait(rest: &str) -> Result<Wait, String> {
    let r = rest.trim().to_lowercase();
    if r == "next day" || r == "tomorrow" {
        return Ok(Wait::NextDay);
    }
    let (n, unit) = r.split_at(r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len()));
    let n: u64 = n.parse().map_err(|_| format!("bad wait {rest:?}; write 30m, 2h, 1d or next day"))?;
    let per = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => GameTime::DAY,
        _ => return Err(format!("bad wait {rest:?}; write 30m, 2h, 1d or next day")),
    };
    n.checked_mul(per).map(Wait::Secs).ok_or_else(|| format!("wait {rest:?} is too long"))
}

/// Why a wait has no end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WaitError {
    /// The end is past the last second a clock can hold.
    TooLong,
}

impl std::fmt::Display for WaitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WaitError::TooLong => f.write_str("that wait ends beyond the last second the clock can count; nothing was waited"),
        }
    }
}

/// The game second a wait that starts at `now` ends at, with checked arithmetic. `time_of_day` is the second of
/// the day `next day` ends at (the scenario's time); only the part of it within a day counts. One function for
/// the parser's users, the scenario lab and ChatLab, so that the answer and the action cannot diverge.
pub(crate) fn wait_end(now: GameTime, w: &Wait, time_of_day: u64) -> Result<GameTime, WaitError> {
    let end = match w {
        Wait::Secs(s) => now.0.checked_add(*s),
        Wait::NextDay => (now.0 / GameTime::DAY).checked_add(1).and_then(|d| d.checked_mul(GameTime::DAY)).and_then(|t| t.checked_add(time_of_day % GameTime::DAY)),
    };
    end.map(GameTime).ok_or(WaitError::TooLong)
}

/// Reads a suite file. `fallback` names the suite when the file has no `suite` line.
pub fn parse_suite(fallback: &str, text: &str) -> Result<Suite, String> {
    let mut name = fallback.to_string();
    let mut base = defaults();
    let mut cur: Option<Scenario> = None;
    let mut done: Vec<Scenario> = Vec::new();
    let finish = |cur: &mut Option<Scenario>, done: &mut Vec<Scenario>| -> Result<(), String> {
        if let Some(s) = cur.take() {
            if !s.steps.iter().any(|x| matches!(x, Step::Say(..) | Step::Aimed(..))) {
                return Err(format!("scenario {}: no line is said", s.name));
            }
            if done.iter().any(|d| d.name == s.name) {
                return Err(format!("scenario {} appears twice", s.name));
            }
            done.push(s);
        }
        Ok(())
    };
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let at = |e: String| format!("line {}: {e}", n + 1);
        let (verb, rest) = line.split_once(char::is_whitespace).map_or((line, ""), |(v, r)| (v, r.trim()));
        let target: &mut Scenario = cur.as_mut().unwrap_or(&mut base);
        match verb {
            "suite" => name = rest.to_string(),
            "scenario" => {
                finish(&mut cur, &mut done).map_err(at)?;
                if rest.is_empty() {
                    return Err(at("scenario needs a name".into()));
                }
                let mut s = base.clone();
                s.name = rest.to_string();
                s.category = rest.split('-').next().unwrap_or(rest).to_string();
                cur = Some(s);
            }
            "end" => finish(&mut cur, &mut done).map_err(at)?,
            "category" => target.category = rest.to_string(),
            "seed" => target.seed = rest.parse().map_err(|_| at(format!("bad seed {rest:?}")))?,
            "town" => {
                target.small = match rest {
                    "small" => true,
                    "default" | "lab" => false,
                    _ => return Err(at(format!("bad town {rest:?}; write small or default"))),
                }
            }
            "lived" => target.lived = lived(rest).map_err(at)?,
            "profile" => target.profile = Some(rest.to_string()),
            "resident" => {
                let (kind, who) = rest.split_once(char::is_whitespace).ok_or_else(|| at("write resident role NAME or resident id N".into()))?;
                target.sel = match kind {
                    "role" => Sel::Role(who.trim().to_lowercase()),
                    "id" => Sel::Id(who.trim().parse().map_err(|_| at(format!("bad id {who:?}")))?),
                    "name" => Sel::Name(who.trim().to_lowercase()),
                    _ => return Err(at("write resident role NAME or resident id N".into())),
                };
            }
            "place" => target.place = Some(rest.to_lowercase()).filter(|p| p != "any"),
            "time" => target.time = clock(rest).map_err(at)?,
            "trait" => target.edits.traits.extend(pairs(rest, "trait").map_err(at)?),
            "mood" => target.edits.mood.extend(pairs(rest, "mood").map_err(at)?),
            "need" => target.edits.needs.extend(pairs(rest, "need").map_err(at)?),
            "bystander" => {
                let (kind, rest2) = rest.split_once(char::is_whitespace).ok_or_else(|| at("write bystander role NAME [at N] or bystander id N [at N]".into()))?;
                let (who, dist) = match rest2.split_once(" at ") {
                    Some((w, d)) => (w.trim(), d.trim().parse::<i32>().ok().filter(|d| (0..=14).contains(d)).ok_or_else(|| at(format!("bad distance {d:?}; write a number of tiles from 0 to 14")))?),
                    None => (rest2.trim(), 1),
                };
                let sel = match kind {
                    "role" => Sel::Role(who.to_lowercase()),
                    "id" => Sel::Id(who.parse().map_err(|_| at(format!("bad id {who:?}")))?),
                    "name" => Sel::Name(who.to_lowercase()),
                    _ => return Err(at("write bystander role NAME [at N] or bystander id N [at N]".into())),
                };
                if target.bystanders.len() >= 2 {
                    return Err(at("at most two bystanders".into()));
                }
                target.bystanders.push(Bystander { sel, at: dist });
            }
            "whisper" | "between" | "ask1" | "ask2" => {
                let Some(s) = cur.as_mut() else { return Err(at(format!("{verb} outside a scenario"))) };
                if rest.is_empty() {
                    return Err(at(format!("{verb} needs a line")));
                }
                let aim = match verb {
                    "whisper" => Aim::Whisper,
                    "between" => Aim::Between,
                    "ask1" => Aim::Ask(0),
                    _ => Aim::Ask(1),
                };
                if !matches!(aim, Aim::Whisper) && s.bystanders.len() < if aim == Aim::Ask(1) { 2 } else { 1 } {
                    return Err(at(format!("{verb} needs a bystander line before it")));
                }
                s.steps.push(Step::Aimed(aim, rest.to_string()));
            }
            "trouble" | "request" | "purse" => {
                let Some(s) = cur.as_mut() else { return Err(at(format!("{verb} outside a scenario"))) };
                let bad = || at(format!("bad {verb} line {rest:?}"));
                let words: Vec<&str> = rest.split_whitespace().collect();
                s.steps.push(match (verb, &words[..]) {
                    ("trouble", ["boar"]) => Step::Trouble(Some(2)),
                    ("trouble", ["boar", n]) => Step::Trouble(Some(n.parse().ok().filter(|n| (1..=3).contains(n)).ok_or_else(bad)?)),
                    ("trouble", ["end"]) => Step::Trouble(None),
                    ("request", ["kill-boar"]) => Step::Request(13),
                    ("request", ["kill-boar", coins]) => Step::Request(coins.parse().map_err(|_| bad())?),
                    ("purse", [coins]) => Step::Purse(coins.parse().map_err(|_| bad())?),
                    _ => return Err(bad()),
                });
            }
            "say" | "follow" | "tell" | "wait" => {
                let Some(s) = cur.as_mut() else { return Err(at(format!("{verb} outside a scenario"))) };
                s.steps.push(match verb {
                    "wait" => Step::Wait(wait(rest).map_err(at)?),
                    _ if rest.is_empty() => return Err(at(format!("{verb} needs a line"))),
                    "say" => Step::Say(rest.to_string(), Tag::Plain),
                    "follow" => Step::Say(rest.to_string(), Tag::Follow),
                    _ => Step::Say(rest.to_string(), Tag::Tell),
                });
            }
            other => return Err(at(format!("unknown directive {other:?}"))),
        }
    }
    finish(&mut cur, &mut done)?;
    if done.is_empty() {
        return Err("the suite has no scenario".into());
    }
    Ok(Suite { name, scenarios: done })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_is_read_with_checked_units() {
        let day = GameTime::DAY;
        assert_eq!(wait("30m"), Ok(Wait::Secs(1800)));
        assert_eq!(wait(" Next Day "), Ok(Wait::NextDay));
        assert_eq!(wait("18446744073709551615s"), Ok(Wait::Secs(u64::MAX)));
        // The last count of each unit that fits, and the one after it.
        for (unit, per) in [("m", 60), ("h", 3600), ("d", day)] {
            let last = u64::MAX / per;
            assert_eq!(wait(&format!("{last}{unit}")), Ok(Wait::Secs(last * per)), "{unit}");
            let e = wait(&format!("{}{unit}", last + 1)).unwrap_err();
            assert!(e.contains("too long"), "{unit}: {e}");
        }
        assert!(wait("18446744073709551616s").unwrap_err().contains("bad wait"), "not even a u64");
        assert!(wait("5x").unwrap_err().contains("bad wait"));
    }

    #[test]
    fn the_end_of_a_wait_is_checked_and_crosses_midnight() {
        let day = GameTime::DAY;
        let t = GameTime;
        assert_eq!(wait_end(t(100), &Wait::Secs(50), 0), Ok(t(150)));
        assert_eq!(wait_end(t(day - 10), &Wait::Secs(20), 0), Ok(t(day + 10)), "across midnight");
        assert_eq!(wait_end(t(u64::MAX - 5), &Wait::Secs(5), 0), Ok(t(u64::MAX)), "the exact last second");
        assert_eq!(wait_end(t(u64::MAX - 5), &Wait::Secs(6), 0), Err(WaitError::TooLong));
        assert_eq!(wait_end(t(1), &Wait::Secs(u64::MAX), 0), Err(WaitError::TooLong), "u64::MAX seconds after the start");
        assert_eq!(wait_end(t(0), &Wait::Secs(u64::MAX), 0), Ok(t(u64::MAX)));
        // Next day: the next midnight plus the time of day, whatever hour it is now.
        assert_eq!(wait_end(t(day - 10), &Wait::NextDay, 3600), Ok(t(day + 3600)));
        assert_eq!(wait_end(t(day + 5), &Wait::NextDay, 3600), Ok(t(2 * day + 3600)));
        assert_eq!(wait_end(t(5), &Wait::NextDay, day + 7), Ok(t(day + 7)), "only the time of day counts");
        let last_day = u64::MAX / day;
        assert_eq!(wait_end(t(last_day * day), &Wait::NextDay, 0), Err(WaitError::TooLong));
        assert_eq!(wait_end(t((last_day - 1) * day + 9), &Wait::NextDay, 0), Ok(t(last_day * day)));
        assert_eq!(wait_end(t((last_day - 1) * day), &Wait::NextDay, u64::MAX), Ok(t(u64::MAX)), "the last second of the last day");
    }

    #[test]
    fn the_scenario_lab_refuses_a_wait_without_an_end_before_it_flows() {
        let suite = parse_suite("x", "scenario a\nresident role keeper\nsay Hello.\nwait 18446744073709551615s\nsay Again.\n").unwrap();
        let e = crate::dialogs::play::play(&suite.scenarios[0], "dev-talk").unwrap_err();
        assert!(e.starts_with("wait: ") && e.contains("nothing was waited"), "{e}");
        let ok = parse_suite("x", "scenario a\nresident role keeper\nsay Hello.\nwait 5m\n").unwrap();
        let played = crate::dialogs::play::play(&ok.scenarios[0], "dev-talk").unwrap();
        assert_eq!(played.turns.len(), 2, "the same scenario with a wait that fits plays whole");
    }

    #[test]
    fn a_suite_reads_defaults_overrides_and_steps() {
        let t = "suite s\nseed 4\nprofile dev-talk\n\nscenario greet-1\nresident id 3\ntime 09:30\ntrait warmth=90\nsay Hello.\nwait 30m\nfollow And you?\nscenario trade-1\ncategory shop\nsay How much is bread?\nwait next day\ntell I am a smith.\n";
        let s = parse_suite("x", t).unwrap();
        assert_eq!((s.name.as_str(), s.scenarios.len()), ("s", 2));
        let g = &s.scenarios[0];
        assert_eq!((g.seed, g.sel.clone(), g.time, g.category.as_str()), (4, Sel::Id(3), 9 * 3600 + 1800, "greet"));
        assert_eq!(g.steps, vec![Step::Say("Hello.".into(), Tag::Plain), Step::Wait(Wait::Secs(1800)), Step::Say("And you?".into(), Tag::Follow)]);
        let t = &s.scenarios[1];
        assert_eq!((t.category.as_str(), t.sel.clone(), t.edits.traits.len()), ("shop", Sel::Role("baker".into()), 0));
        assert_eq!(t.steps[1], Step::Wait(Wait::NextDay));
        assert!(parse_suite("x", "scenario a\nwait 5m\n").unwrap_err().contains("no line is said"));
        let b = parse_suite("x", "scenario a\nbystander role cook at 3\nbystander id 4\nwhisper Hi.\nbetween Hello.\nask2 What?\n").unwrap();
        let a = &b.scenarios[0];
        assert_eq!(a.bystanders, vec![Bystander { sel: Sel::Role("cook".into()), at: 3 }, Bystander { sel: Sel::Id(4), at: 1 }]);
        assert_eq!(a.steps, vec![Step::Aimed(Aim::Whisper, "Hi.".into()), Step::Aimed(Aim::Between, "Hello.".into()), Step::Aimed(Aim::Ask(1), "What?".into())]);
        assert!(parse_suite("x", "scenario a\nask1 Hi.\n").unwrap_err().contains("needs a bystander"));
        assert!(parse_suite("x", "scenario a\nbystander role cook at 40\nsay Hi.\n").unwrap_err().contains("bad distance"));
        assert!(parse_suite("x", "scenario a\nsay hi\nbogus x\n").unwrap_err().contains("line 3"));
    }
}
