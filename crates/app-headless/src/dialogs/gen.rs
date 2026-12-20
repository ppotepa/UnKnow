//! The generator of the organic-speech lab: `dialogs --generate --intents FILE --seed S --n N`.
//!
//! From the templates of each intent (`fixtures/dialogs/intents.txt`) it makes N player lines, deterministic for a
//! seed: slots filled from the resident's world, then wraps (one line in five: a group of talk round the line, see
//! `GROUPS`), then noise (lowercase, punctuation, contractions, chat spelling, one-letter typos). The lines are laid out in a context matrix: six residents (other
//! trades, moods, hours) and six thread shapes (opening, follow-up, ellipsis, topic change, the same question
//! twice, memory after the talk, an hour and a day). The result is a list of ordinary scenarios plus, for each
//! line said, the intent and slots its oracle needs.

use crate::sample_rng::Rng;
use super::oracle::{Facts, Oracle, Slots};
use super::play;
use super::scenario::{Edits, Scenario, Sel, Step, Tag, Wait};

/// The game seconds of silence that drop a thread (the lab's gaps suite used 16 minutes).
const GAP: u64 = 16 * 60;
/// Lines said to one resident in one scenario (one town each).
const CHUNK: usize = 6;

#[derive(Clone, Debug)]
pub struct Intent {
    pub id: String,
    pub group: String,
    pub oracle: Oracle,
    pub says: Vec<String>,
    pub follows: Vec<String>,
}

pub fn parse_intents(text: &str) -> Result<Vec<Intent>, String> {
    let mut out: Vec<Intent> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let at = |e: String| format!("line {}: {e}", n + 1);
        let (verb, rest) = line.split_once(char::is_whitespace).map_or((line, ""), |(v, r)| (v, r.trim()));
        match verb {
            "intent" => {
                let mut w = rest.split_whitespace();
                let id = w.next().ok_or_else(|| at("intent needs an id".into()))?.to_string();
                let (mut group, mut oracle) = (String::new(), None);
                for kv in w {
                    match kv.split_once('=') {
                        Some(("group", g)) => group = g.to_string(),
                        Some(("oracle", o)) => oracle = Some(Oracle::parse(o).ok_or_else(|| at(format!("unknown oracle {o:?}")))?),
                        _ => return Err(at(format!("write group=G oracle=O, not {kv:?}"))),
                    }
                }
                let oracle = oracle.ok_or_else(|| at("intent needs oracle=O".into()))?;
                if out.iter().any(|i| i.id == id) {
                    return Err(at(format!("intent {id} twice")));
                }
                out.push(Intent { id, group, oracle, says: Vec::new(), follows: Vec::new() });
            }
            "t" | "f" => {
                let cur = out.last_mut().ok_or_else(|| at(format!("{verb} outside an intent")))?;
                if rest.is_empty() {
                    return Err(at(format!("{verb} needs a line")));
                }
                if verb == "t" { cur.says.push(rest.to_string()) } else { cur.follows.push(rest.to_string()) }
            }
            other => return Err(at(format!("unknown directive {other:?}"))),
        }
    }
    if let Some(i) = out.iter().find(|i| i.says.is_empty()) {
        return Err(format!("intent {} has no template", i.id));
    }
    if out.is_empty() {
        return Err("the catalogue has no intent".into());
    }
    Ok(out)
}

/// A resident of the matrix: who, when, and how they are.
#[derive(Clone, Debug)]
pub struct Variant {
    pub label: &'static str,
    pub trade: &'static str,
    pub time: &'static str,
    pub traits: &'static [(&'static str, u8)],
    pub mood: &'static [(&'static str, u8)],
    pub needs: &'static [(&'static str, u8)],
}

pub const VARIANTS: [Variant; 6] = [
    Variant { label: "keeper 10:00", trade: "keeper", time: "10:00", traits: &[], mood: &[], needs: &[] },
    Variant { label: "warm host 08:00", trade: "host", time: "08:00", traits: &[("warmth", 90), ("sociability", 90)], mood: &[], needs: &[] },
    Variant { label: "irritable smith 14:00", trade: "smith", time: "14:00", traits: &[("warmth", 15)], mood: &[("irritability", 90), ("anxiety", 60)], needs: &[] },
    Variant { label: "wary farmer 17:00", trade: "farmer", time: "17:00", traits: &[("sociability", 10), ("warmth", 20), ("neuroticism", 80)], mood: &[("suspicion", 80)], needs: &[] },
    Variant { label: "stern warden 19:00", trade: "warden", time: "19:00", traits: &[("discipline", 95)], mood: &[], needs: &[] },
    Variant { label: "hungry cook 12:00", trade: "cook", time: "12:00", traits: &[], mood: &[], needs: &[("hunger", 90)] },
];

fn clock(w: &str) -> u64 {
    let (h, m) = w.split_once(':').unwrap_or(("10", "0"));
    h.parse::<u64>().unwrap_or(10) * 3600 + m.parse::<u64>().unwrap_or(0) * 60
}

fn scenario_of(name: String, v: &Variant, offset: u64, steps: Vec<Step>) -> Scenario {
    let own = |a: &[(&str, u8)]| a.iter().map(|(k, n)| (k.to_string(), *n)).collect::<Vec<_>>();
    Scenario {
        name,
        category: "gen".into(),
        seed: 1,
        small: false,
        profile: None,
        sel: Sel::Role(v.trade.into()),
        place: None,
        time: (clock(v.time) + offset) % 86_400,
        edits: Edits { traits: own(v.traits), mood: own(v.mood), needs: own(v.needs) },
        bystanders: Vec::new(),
        steps,
    }
}

/// What the oracle needs to know about a line that was said.
#[derive(Clone, Debug)]
pub struct Meta {
    /// Index into the catalogue; `usize::MAX` for the player's telling of a fact in a memory scenario.
    pub intent: usize,
    /// open, follow, ellipsis, change, twice, tell, memory-same, memory-1h, memory-day.
    pub kind: &'static str,
    pub oracle: Oracle,
    pub slots: Slots,
    /// The say before it in the same thread (an index among the says of the scenario).
    pub prev: Option<usize>,
    pub noise: String,
    /// The group of the wrap the line was made with (one of `GROUPS`), or none for a bare line.
    pub group: Option<&'static str>,
    /// The line before the wrap and the noise: the bare line the wrap was put round.
    pub base: String,
}

#[derive(Clone, Debug)]
pub struct GenScenario {
    pub scenario: Scenario,
    pub variant: usize,
    /// One per `Step::Say`, in order.
    pub metas: Vec<Meta>,
}

pub struct Generated {
    pub intents: Vec<Intent>,
    pub facts: Vec<Facts>,
    pub scenarios: Vec<GenScenario>,
}

const ABSENT_PLACES: [&str; 6] = ["castle", "harbour", "lighthouse", "library", "bank", "windmill"];
const ABSENT_GOODS: [&str; 6] = ["cheese", "apples", "ale", "wine", "fish", "candles"];
const ELLIPSES: [&str; 8] = ["And you?", "Why?", "Really?", "What about it?", "And then?", "How so?", "Is that so?", "Go on."];

fn fill(t: &str, f: &Facts, rng: &mut Rng, avoid_good: Option<&str>) -> (String, Slots) {
    let mut slots = Slots::new();
    let mut out = String::new();
    let mut rest = t;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let Some(j) = rest[i..].find('}') else { break };
        let key = &rest[i + 1..i + j];
        let value = match key {
            "place" => f.places.get(rng.below(f.places.len())).map(|p| p.0.clone()).unwrap_or_default(),
            "absent_place" => {
                let free: Vec<&str> = ABSENT_PLACES.iter().copied().filter(|a| !f.places.iter().any(|p| p.0.to_lowercase().contains(a) || p.1 == *a)).collect();
                free.get(rng.below(free.len())).copied().unwrap_or("castle").to_string()
            }
            "person" => f.people.get(rng.below(f.people.len())).map(|p| p.0.clone()).unwrap_or_default(),
            "good" => {
                let held: Vec<&String> = f.goods.iter().map(|g| &g.0).filter(|g| Some(g.as_str()) != avoid_good).collect();
                let absent: Vec<&str> = ABSENT_GOODS.iter().copied().filter(|g| Some(*g) != avoid_good).collect();
                if !held.is_empty() && rng.chance(60) { held[rng.below(held.len())].clone() } else { absent[rng.below(absent.len())].to_string() }
            }
            other => format!("{{{other}}}"),
        };
        if matches!(key, "place" | "absent_place" | "person" | "good") {
            slots.insert(key.to_string(), value.clone());
        }
        out.push_str(&value);
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    (out, slots)
}

const CONTRACT: [(&str, &str); 12] = [
    (" do not ", " don't "), (" does not ", " doesn't "), ("What is ", "What's "), (" is not ", " isn't "), ("I am ", "I'm "), ("you are ", "you're "),
    ("You are ", "You're "), (" cannot ", " can't "), ("Do you not ", "Don't you "), (" it is ", " it's "), ("I will ", "I'll "), ("That is ", "That's "),
];
const CHAT: [(&str, &str); 9] = [("you", "u"), ("are", "r"), ("please", "pls"), ("thanks", "thx"), ("Thanks", "thx"), ("because", "cuz"), ("What", "wat"), ("your", "ur"), ("Please", "plz")];

/// The eight groups of wraps, in the order the invariance table lists them. A wrapped line carries the name of its group.
pub const GROUPS: [&str; 8] = ["opening", "greeting", "address", "ending", "again-tag", "middle", "often", "several"];
const OPENINGS: &[&str] = &[
    "So ", "So, ", "Well, ", "Oh, ", "And ", "Okay, ", "Right, ", "Tell me, ", "By the way, ", "I mean, ", "Listen, ", "Just curious, ", "Can I ask you something, ", "Hmm, ", "Alright, so ",
];
const HELLOS: &[&str] = &["Hey, ", "Hello, ", "Hi there, ", "Good morning, "];
const ENDINGS: &[&str] = &[" then", ", then", " exactly", ", eh", ", huh", ", if I may ask", ", by the way", " anyway", ", if you don't mind me asking", ", tell me"];
const QUESTION_WORDS: &[&str] = &["what", "who", "where", "when", "why", "how", "which"];
const AUXILIARIES: &[&str] = &["do", "does", "did", "is", "are", "was", "were", "can", "could", "will", "would", "have", "has"];
const PRONOUNS: &[&str] = &["i", "you", "he", "she", "it", "we", "they", "me", "him", "her", "us", "them", "this", "that"];

/// The vocative of a resident: the name they are called by, or "friend" when the lab does not know it.
pub fn vocative(f: &Facts) -> &str {
    if f.first.is_empty() { "friend" } else { &f.first }
}

/// The line without its end mark, and the mark ("" when there is none).
fn split_mark(b: &str) -> (&str, &str) {
    let t = b.trim_end();
    if t.ends_with(['?', '.', '!']) { (&t[..t.len() - 1], &t[t.len() - 1..]) } else { (t, "") }
}

/// The line with its first letter lower-cased, as a line said in the middle of a talk; a line that starts with "I" stays.
fn lower_first(b: &str) -> String {
    if b.split(|c: char| !c.is_alphabetic()).next() == Some("I") {
        return b.to_string();
    }
    let mut c = b.chars();
    match c.next() {
        Some(h) => format!("{}{}", h.to_lowercase(), c.as_str()),
        None => String::new(),
    }
}

/// The words with `w` put in at `at`, and the end mark put back.
fn with_word(words: &[&str], at: usize, w: &str, mark: &str) -> String {
    let mut out: Vec<&str> = words[..at].to_vec();
    out.push(w);
    out.extend_from_slice(&words[at..]);
    format!("{}{mark}", out.join(" "))
}

/// The lines a group makes of a base line, none when the group does not fit it. `who` is the vocative. The base keeps its
/// capitals where the form keeps the line whole; the forms that begin the line in the middle take it lower-cased.
pub fn forms(group: &str, base: &str, who: &str) -> Vec<String> {
    let (nomark, mark) = split_mark(base);
    let b0 = lower_first(base);
    let b0n = lower_first(nomark);
    let words: Vec<&str> = nomark.split_whitespace().collect();
    let lower = |i: usize| words.get(i).map_or(String::new(), |w| w.to_lowercase());
    match group {
        "opening" => OPENINGS.iter().map(|o| format!("{o}{b0}")).collect(),
        "greeting" => {
            let mut v: Vec<String> = HELLOS.iter().map(|h| format!("{h}{b0}")).collect();
            v.push(format!("Hey! {base}"));
            v
        }
        "address" => vec![
            format!("{who}, {b0}"),
            format!("{nomark}, {who}{mark}"),
            format!("{nomark}, friend{mark}"),
            format!("Friend, {b0}"),
            format!("{nomark} mate{mark}"),
        ],
        "ending" => ENDINGS.iter().map(|e| format!("{nomark}{e}{mark}")).collect(),
        "again-tag" => vec![format!("{nomark} again{mark}"), format!("{nomark}, right{mark}")],
        "middle" => {
            let question = words.len() >= 3 && QUESTION_WORDS.contains(&lower(0).as_str()) && AUXILIARIES.contains(&lower(1).as_str()) && PRONOUNS.contains(&lower(2).as_str());
            if !question {
                return Vec::new();
            }
            let mut v: Vec<String> = ["actually", "really", "exactly", "just"].iter().map(|a| with_word(&words, 3, a, mark)).collect();
            v.push(with_word(&words, 1, "exactly", mark));
            v
        }
        "often" => {
            let Some(i) = words.windows(2).position(|p| p[0].eq_ignore_ascii_case("do") && p[1].eq_ignore_ascii_case("you")) else { return Vec::new() };
            if base.to_lowercase().contains("how often") {
                return Vec::new();
            }
            let mut v: Vec<String> = ["usually", "normally", "typically"].iter().map(|a| with_word(&words, i + 2, a, mark)).collect();
            v.push(format!("{nomark} every day{mark}"));
            v.push(format!("{nomark} most days{mark}"));
            v.push(format!("Usually, {b0}"));
            v
        }
        "several" => vec![format!("So, {who}, {b0n} then{mark}"), format!("Hey friend, {b0n} exactly{mark}"), format!("Well, {b0n}, mate{mark}")],
        _ => Vec::new(),
    }
}

/// A wrap of a line, chosen by the rng: its group and the wrapped line. The groups that fit the line are counted first.
pub fn wrap(base: &str, who: &str, rng: &mut Rng) -> (&'static str, String) {
    let fit: Vec<&'static str> = GROUPS.iter().copied().filter(|g| !forms(g, base, who).is_empty()).collect();
    let group = fit[rng.below(fit.len())];
    let all = forms(group, base, who);
    (group, all[rng.below(all.len())].clone())
}

fn typo(w: &str, rng: &mut Rng) -> String {
    let c: Vec<char> = w.chars().collect();
    let i = 1 + rng.below(c.len() - 2);
    let mut o = c.clone();
    match rng.below(4) {
        0 => o.swap(i, i + 1),
        1 => {
            o.remove(i);
        }
        2 => o.insert(i, c[i]),
        _ => o[i] = if c[i] == 'e' { 'a' } else { 'e' },
    }
    o.into_iter().collect()
}

/// Noise, deterministic by `rng`; returns the line and the list of what was done. `wrapped`: the line already has a wrap
/// (the please-tail is for bare questions only).
pub fn noisy(line: &str, protect: &[String], wrapped: bool, rng: &mut Rng) -> (String, String) {
    let mut s = line.to_string();
    let mut done: Vec<&str> = Vec::new();
    if rng.chance(45) {
        let before = s.clone();
        for (a, b) in CONTRACT {
            let padded = format!(" {s}");
            s = padded.replacen(a, b, 1).trim_start().to_string();
        }
        if s != before {
            done.push("contraction");
        }
    }
    if wrapped {
        done.push("wrap");
    } else if s.ends_with('?') && rng.chance(10) {
        s = format!("{}, please?", s.trim_end_matches('?'));
        done.push("please");
    }
    if rng.chance(12) {
        let words: Vec<String> = s.split(' ').map(|w| {
            let bare = w.trim_matches(|c: char| !c.is_alphanumeric());
            match CHAT.iter().find(|(a, _)| *a == bare) {
                Some((_, b)) => w.replacen(bare, b, 1),
                None => w.to_string(),
            }
        }).collect();
        let t = words.join(" ");
        if t != s {
            s = t;
            done.push("chat");
        }
    }
    if rng.chance(15) {
        let words: Vec<&str> = s.split(' ').collect();
        let ok: Vec<usize> = (0..words.len())
            .filter(|&i| {
                let b = words[i].trim_matches(|c: char| !c.is_alphabetic());
                b.chars().count() >= 4 && b.chars().all(|c| c.is_alphabetic()) && !protect.iter().any(|p| p.to_lowercase().split_whitespace().any(|x| x == b.to_lowercase()))
            })
            .collect();
        if !ok.is_empty() {
            let i = ok[rng.below(ok.len())];
            let b = words[i].trim_matches(|c: char| !c.is_alphabetic()).to_string();
            let t = typo(&b, rng);
            let replaced: Vec<String> = words.iter().enumerate().map(|(k, w)| if k == i { w.replacen(&b, &t, 1) } else { w.to_string() }).collect();
            s = replaced.join(" ");
            done.push("typo");
        }
    }
    let r = rng.below(100);
    if r < 25 {
        s = s.trim_end_matches(['.', '?', '!']).to_string();
        done.push("no-punct");
    } else if r < 35 {
        if let Some(p) = s.chars().last().filter(|c| matches!(c, '?' | '!')) {
            s.push(p);
            done.push("double-punct");
        }
    } else if r < 40 {
        s = format!("{}...", s.trim_end_matches(['.', '?', '!']));
        done.push("dots");
    }
    if rng.chance(30) {
        s = s.to_lowercase();
        done.push("lower");
    }
    (s, done.join("+"))
}

struct Line {
    intent: usize,
    text: String,
    slots: Slots,
    noise: String,
    follow: bool,
    group: Option<&'static str>,
    base: String,
}

/// A line of the catalogue, filled; one in five is wrapped in a group of talk, then the noise goes over it.
fn make_line(intents: &[Intent], intent: usize, follow: Option<&Slots>, f: &Facts, rng: &mut Rng) -> Line {
    let it = &intents[intent];
    let pool = if follow.is_some() { &it.follows } else { &it.says };
    let t = &pool[rng.below(pool.len())];
    let avoid = follow.and_then(|s| s.get("good")).map(String::as_str);
    let (base, mut slots) = fill(t, f, rng, avoid);
    if let Some(prev) = follow {
        // A follow-up that names no slot keeps the one before it, so that the oracle still has its subject.
        for (k, v) in prev {
            slots.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    let who = vocative(f);
    let mut protect: Vec<String> = slots.values().cloned().collect();
    protect.push(who.to_string());
    let (group, wrapped) = if rng.chance(20) {
        let (g, w) = wrap(&base, who, rng);
        (Some(g), w)
    } else {
        (None, base.clone())
    };
    let (text, noise) = noisy(&wrapped, &protect, group.is_some(), rng);
    Line { intent, text, slots, noise, follow: follow.is_some(), group, base }
}

/// Plans the whole run. Returns the scenarios in a fixed order.
pub fn generate(intents: Vec<Intent>, seed: u64, n: usize, profile: &str) -> Result<Generated, String> {
    let facts = VARIANTS.iter().map(|v| facts_of(v, profile)).collect::<Result<Vec<_>, _>>()?;
    let mut rng = Rng(seed ^ 0xD1A1_0605);
    // The units of each variant: a unit is one thread of one to two lines.
    struct Unit {
        lines: Vec<(Line, &'static str)>,
    }
    let mut per: Vec<Vec<Unit>> = (0..VARIANTS.len()).map(|_| Vec::new()).collect();
    let count = intents.len();
    for i in 0..n {
        let vi = (i / count + i) % VARIANTS.len();
        let it = i % count;
        let f = &facts[vi];
        let first = make_line(&intents, it, None, f, &mut rng);
        let roll = rng.below(10);
        let unit = match roll {
            5 | 9 if !intents[it].follows.is_empty() => {
                let second = make_line(&intents, it, Some(&first.slots), f, &mut rng);
                vec![(first, "open"), (second, "follow")]
            }
            5 | 6 => {
                let e = ELLIPSES[rng.below(ELLIPSES.len())];
                let slots = first.slots.clone();
                let extra = Line { intent: it, text: e.to_string(), slots, noise: "ellipsis".into(), follow: true, group: None, base: e.to_string() };
                vec![(first, "open"), (extra, "ellipsis")]
            }
            7 => {
                let other = (it + 1 + rng.below(count - 1)) % count;
                let second = make_line(&intents, other, None, f, &mut rng);
                vec![(first, "open"), (second, "change")]
            }
            8 => {
                let again = Line { intent: it, text: first.text.clone(), slots: first.slots.clone(), noise: first.noise.clone(), follow: false, group: first.group, base: first.base.clone() };
                vec![(first, "open"), (again, "twice")]
            }
            _ => vec![(first, "open")],
        };
        per[vi].push(Unit { lines: unit });
    }
    let mut scenarios = Vec::new();
    for (vi, units) in per.into_iter().enumerate() {
        let v = &VARIANTS[vi];
        let mut chunk: Vec<Unit> = Vec::new();
        let mut said = 0;
        let flush = |chunk: &mut Vec<Unit>, scenarios: &mut Vec<GenScenario>| {
            if chunk.is_empty() {
                return;
            }
            let idx = scenarios.len();
            let mut steps = Vec::new();
            let mut metas: Vec<Meta> = Vec::new();
            for (k, u) in chunk.drain(..).enumerate() {
                if k > 0 {
                    steps.push(Step::Wait(Wait::Secs(GAP)));
                }
                let mut before: Option<usize> = None;
                for (l, kind) in u.lines {
                    let tag = if l.follow || kind == "follow" || kind == "ellipsis" { Tag::Follow } else { Tag::Plain };
                    steps.push(Step::Say(l.text.clone(), tag));
                    metas.push(Meta { intent: l.intent, kind, oracle: if kind == "ellipsis" { Oracle::Ellipsis } else { intents[l.intent].oracle }, slots: l.slots, prev: before, noise: l.noise, group: l.group, base: l.base });
                    before = Some(metas.len() - 1);
                }
            }
            let offset = 2 * 3600 * (idx as u64 % 3);
            scenarios.push(GenScenario { scenario: scenario_of(format!("g{idx:03}-{}", v.trade), v, offset, steps), variant: vi, metas });
        };
        for u in units {
            said += u.lines.len();
            chunk.push(u);
            if said >= CHUNK {
                flush(&mut chunk, &mut scenarios);
                said = 0;
            }
        }
        flush(&mut chunk, &mut scenarios);
    }
    memory_scenarios(&mut scenarios);
    // Names are unique across variants: number them again in order.
    for (i, s) in scenarios.iter_mut().enumerate() {
        let mem = s.scenario.name.starts_with("mem");
        s.scenario.name = format!("{}{i:03}-{}", if mem { "mem" } else { "g" }, VARIANTS[s.variant].trade);
    }
    Ok(Generated { intents, facts, scenarios })
}

/// The memory threads: the player tells a name, a trade or an origin, then is asked back in the same talk, an hour later and the next day.
fn memory_scenarios(out: &mut Vec<GenScenario>) {
    let cases: [(&str, &str, &str, &str); 3] = [
        ("name", "Ada", "My name is Ada.", "What is my name?"),
        ("trade", "tailor", "I am a tailor.", "What do I do for a living?"),
        ("origin", "Brightwater", "I come from Brightwater.", "Where am I from?"),
    ];
    for (vi, v) in VARIANTS.iter().enumerate() {
        for (k, (fact, value, tell, ask)) in cases.iter().enumerate() {
            let steps = vec![
                Step::Say(tell.to_string(), Tag::Tell),
                Step::Say(ask.to_string(), Tag::Follow),
                Step::Wait(Wait::Secs(3600)),
                Step::Say(ask.to_string(), Tag::Plain),
                Step::Wait(Wait::NextDay),
                Step::Say(ask.to_string(), Tag::Plain),
            ];
            let mut slots = Slots::new();
            slots.insert("value".into(), value.to_string());
            slots.insert("fact".into(), fact.to_string());
            let m = |kind: &'static str, oracle: Oracle, prev: Option<usize>, base: String| Meta { intent: usize::MAX, kind, oracle, slots: slots.clone(), prev, noise: String::new(), group: None, base };
            let metas = vec![m("tell", Oracle::Topic, None, tell.to_string()), m("memory-same", Oracle::Memory, Some(0), ask.to_string()), m("memory-1h", Oracle::Memory, None, ask.to_string()), m("memory-day", Oracle::Memory, None, ask.to_string())];
            out.push(GenScenario { scenario: scenario_of(format!("mem{k}"), v, 0, steps), variant: vi, metas });
        }
    }
}

/// The resident of a variant as an oracle sees them at the first line, read from a town built for the purpose.
pub fn facts_of(v: &Variant, profile: &str) -> Result<Facts, String> {
    let sc = scenario_of("preview".into(), v, 0, vec![Step::Say("Hello.".into(), Tag::Plain)]);
    let r = play::setup(&sc, profile)?;
    Ok(Facts::of(&r.town, r.who, r.visitor))
}

/// A base line of the invariance measure: a bare line of the catalogue, with its resident, and one wrap per group that fits it.
#[derive(Clone, Debug)]
pub struct Base {
    pub intent: usize,
    pub variant: usize,
    pub text: String,
    pub slots: Slots,
    pub wraps: Vec<(&'static str, String)>,
}

/// The base lines of a sample: `n` lines of the catalogue, filled from the residents' worlds; the same for a seed.
pub fn invariance_sample(intents: &[Intent], facts: &[Facts], seed: u64, n: usize) -> Vec<Base> {
    let mut rng = Rng(seed ^ 0x1A7A_0B0E);
    let count = intents.len();
    let mut out = Vec::new();
    for i in 0..n {
        let it = i % count;
        let vi = (i / count + i) % VARIANTS.len();
        let pool = &intents[it].says;
        let (text, slots) = fill(&pool[rng.below(pool.len())], &facts[vi], &mut rng, None);
        let who = vocative(&facts[vi]);
        let mut wraps = Vec::new();
        for g in GROUPS {
            let all = forms(g, &text, who);
            if !all.is_empty() {
                wraps.push((g, all[rng.below(all.len())].clone()));
            }
        }
        out.push(Base { intent: it, variant: vi, text, slots, wraps });
    }
    out
}

/// The scenarios of the invariance measure, in order: for each base line the bare line, then each of its wraps. Each is a
/// talk of one line with the base's resident, seed and hour, so two of them never share a talk. Returns the scenarios and,
/// for each, the number of its base and its group ("base" for the bare line).
pub fn invariance_scenarios(samples: &[Base]) -> (Vec<Scenario>, Vec<(usize, &'static str)>) {
    let (mut scenarios, mut who) = (Vec::new(), Vec::new());
    for (b, s) in samples.iter().enumerate() {
        let v = &VARIANTS[s.variant];
        let mut talk: Vec<(&'static str, String)> = vec![("base", s.text.clone())];
        talk.extend(s.wraps.iter().map(|(g, t)| (*g, t.clone())));
        for (g, text) in talk {
            scenarios.push(scenario_of(format!("inv{b:03}-{g}"), v, 0, vec![Step::Say(text, Tag::Plain)]));
            who.push((b, g));
        }
    }
    (scenarios, who)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "intent job group=identity oracle=trade\nt What is your job?\nt What do you do?\nf And how long?\nintent price group=commerce oracle=price\nt How much is {good}?\n";

    #[test]
    fn the_catalogue_reads_and_noise_is_deterministic() {
        let v = parse_intents(TEXT).unwrap();
        assert_eq!((v.len(), v[0].says.len(), v[0].follows.len(), v[1].oracle), (2, 2, 1, Oracle::Price));
        assert!(parse_intents("intent x oracle=bogus\nt hi\n").is_err() && parse_intents("intent x oracle=topic\n").is_err());
        let a: Vec<(String, String)> = (0..20).map(|i| noisy("What is your name, please?", &[], false, &mut Rng(i as u64))).collect();
        let b: Vec<(String, String)> = (0..20).map(|i| noisy("What is your name, please?", &[], false, &mut Rng(i as u64))).collect();
        assert_eq!(a, b);
        assert!(a.iter().any(|x| x.0 != "What is your name, please?"), "some noise happens");
    }

    #[test]
    fn the_wraps_fit_their_base_and_the_vocative_is_the_name() {
        let base = "What do you do?";
        assert_eq!(forms("opening", base, "Alta")[0], "So what do you do?");
        assert_eq!(forms("address", base, "Alta")[0], "Alta, what do you do?");
        assert_eq!(forms("address", base, "friend")[0], "friend, what do you do?");
        assert_eq!(forms("ending", "Who is it?", "Alta")[0], "Who is it then?");
        assert_eq!(forms("middle", base, "Alta").len(), 5);
        assert!(forms("middle", base, "Alta").contains(&"What do you actually do?".to_string()));
        assert!(forms("middle", base, "Alta").contains(&"What exactly do you do?".to_string()));
        assert!(forms("often", base, "Alta").contains(&"What do you usually do?".to_string()));
        assert!(forms("often", "How often do you feed the hens?", "Alta").is_empty());
        assert!(forms("middle", "Where is the smith?", "Alta").is_empty());
        assert_eq!(lower_first("I am a baker."), "I am a baker.");
        assert_eq!(lower_first("Do you have bread?"), "do you have bread?");
    }

    #[test]
    fn a_wrap_is_chosen_by_the_rng_and_names_its_group() {
        let base = "Do you have bread?";
        let (g1, t1) = wrap(base, "Alta", &mut Rng(9));
        let (g2, t2) = wrap(base, "Alta", &mut Rng(9));
        assert_eq!((g1, &t1), (g2, &t2));
        assert!(GROUPS.contains(&g1) && forms(g1, base, "Alta").contains(&t1));
    }

    #[test]
    fn the_invariance_sample_is_the_same_for_a_seed_and_each_base_has_its_wraps() {
        let intents = parse_intents(TEXT).unwrap();
        let facts: Vec<Facts> = VARIANTS.iter().map(|_| Facts { first: "Rosa".into(), ..Facts::default() }).collect();
        let (a, b) = (invariance_sample(&intents, &facts, 4, 6), invariance_sample(&intents, &facts, 4, 6));
        let texts = |s: &[Base]| s.iter().map(|x| (x.text.clone(), x.wraps.clone())).collect::<Vec<_>>();
        assert_eq!(texts(&a), texts(&b));
        assert!(a.iter().all(|s| s.wraps.len() >= 6 && s.wraps.iter().all(|(_, t)| !t.is_empty())));
        let (scenarios, who) = invariance_scenarios(&a);
        assert_eq!((scenarios.len(), who[0]), (a.iter().map(|s| s.wraps.len() + 1).sum::<usize>(), (0, "base")));
    }

    #[test]
    fn slots_are_filled_from_the_world() {
        let f = Facts { places: vec![("Sarner Goods".into(), "store".into())], goods: vec![("bread".into(), 2)], people: vec![("Tom Ash".into(), "smith".into(), true)], ..Facts::default() };
        let mut r = Rng(3);
        let (t, s) = fill("Where is {place}? Know {person}? {good}?", &f, &mut r, None);
        assert!(t.starts_with("Where is Sarner Goods? Know Tom Ash?") && s.len() == 3, "{t}");
    }
}
