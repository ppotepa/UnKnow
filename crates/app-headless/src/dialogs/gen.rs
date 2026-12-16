//! The generator of the organic-speech lab: `dialogs --generate --intents FILE --seed S --n N`.
//!
//! From the templates of each intent (`docs/dialogs/intents.txt`) it makes N player lines, deterministic for a
//! seed: slots filled from the resident's world, then noise (lowercase, punctuation, contractions, chat spelling,
//! one-letter typos, politeness wrappers). The lines are laid out in a context matrix: six residents (other
//! trades, moods, hours) and six thread shapes (opening, follow-up, ellipsis, topic change, the same question
//! twice, memory after the talk, an hour and a day). The result is a list of ordinary scenarios plus, for each
//! line said, the intent and slots its oracle needs.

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

pub struct Rng(pub u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }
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
const WRAPS: [&str; 6] = ["Excuse me, ", "Sorry to bother you, ", "Hey, ", "Um, ", "Hi, ", "Pardon me, "];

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

/// Noise, deterministic by `rng`; returns the line and the list of what was done.
pub fn noisy(line: &str, protect: &[String], rng: &mut Rng) -> (String, String) {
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
    if rng.chance(20) {
        let w = WRAPS[rng.below(WRAPS.len())];
        let mut c = s.chars();
        let head = c.next().map(|x| x.to_lowercase().to_string()).unwrap_or_default();
        s = format!("{w}{head}{}", c.as_str());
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
}

fn make_line(intents: &[Intent], intent: usize, follow: Option<&Slots>, f: &Facts, rng: &mut Rng) -> Line {
    let it = &intents[intent];
    let pool = if follow.is_some() { &it.follows } else { &it.says };
    let t = &pool[rng.below(pool.len())];
    let avoid = follow.and_then(|s| s.get("good")).map(String::as_str);
    let (text, mut slots) = fill(t, f, rng, avoid);
    if let Some(prev) = follow {
        // A follow-up that names no slot keeps the one before it, so that the oracle still has its subject.
        for (k, v) in prev {
            slots.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    let protect: Vec<String> = slots.values().cloned().collect();
    let (text, noise) = noisy(&text, &protect, rng);
    Line { intent, text, slots, noise, follow: follow.is_some() }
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
                let extra = Line { intent: it, text: e.to_string(), slots, noise: "ellipsis".into(), follow: true };
                vec![(first, "open"), (extra, "ellipsis")]
            }
            7 => {
                let other = (it + 1 + rng.below(count - 1)) % count;
                let second = make_line(&intents, other, None, f, &mut rng);
                vec![(first, "open"), (second, "change")]
            }
            8 => {
                let again = Line { intent: it, text: first.text.clone(), slots: first.slots.clone(), noise: first.noise.clone(), follow: false };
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
                    metas.push(Meta { intent: l.intent, kind, oracle: if kind == "ellipsis" { Oracle::Ellipsis } else { intents[l.intent].oracle }, slots: l.slots, prev: before, noise: l.noise });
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
            let m = |kind: &'static str, oracle: Oracle, prev: Option<usize>| Meta { intent: usize::MAX, kind, oracle, slots: slots.clone(), prev, noise: String::new() };
            let metas = vec![m("tell", Oracle::Topic, None), m("memory-same", Oracle::Memory, Some(0)), m("memory-1h", Oracle::Memory, None), m("memory-day", Oracle::Memory, None)];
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

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "intent job group=identity oracle=trade\nt What is your job?\nt What do you do?\nf And how long?\nintent price group=commerce oracle=price\nt How much is {good}?\n";

    #[test]
    fn the_catalogue_reads_and_noise_is_deterministic() {
        let v = parse_intents(TEXT).unwrap();
        assert_eq!((v.len(), v[0].says.len(), v[0].follows.len(), v[1].oracle), (2, 2, 1, Oracle::Price));
        assert!(parse_intents("intent x oracle=bogus\nt hi\n").is_err() && parse_intents("intent x oracle=topic\n").is_err());
        let a: Vec<(String, String)> = (0..20).map(|_| ()).enumerate().map(|(i, _)| noisy("What is your name, please?", &[], &mut Rng(i as u64))).collect();
        let b: Vec<(String, String)> = (0..20).map(|_| ()).enumerate().map(|(i, _)| noisy("What is your name, please?", &[], &mut Rng(i as u64))).collect();
        assert_eq!(a, b);
        assert!(a.iter().any(|x| x.0 != "What is your name, please?"), "some noise happens");
    }

    #[test]
    fn slots_are_filled_from_the_world() {
        let f = Facts { places: vec![("Sarner Goods".into(), "store".into())], goods: vec![("bread".into(), 2)], people: vec![("Tom Ash".into(), "smith".into(), true)], ..Facts::default() };
        let mut r = Rng(3);
        let (t, s) = fill("Where is {place}? Know {person}? {good}?", &f, &mut r, None);
        assert!(t.starts_with("Where is Sarner Goods? Know Tom Ash?") && s.len() == 3, "{t}");
    }
}
