//! The oracles of the intent catalogue (`docs/dialogs/intents.txt`): for each intent, rules that say what a good
//! answer must contain, checked against the world state the lab prints in the transcript header (the resident's
//! trade, name, home, goods, places, mood, the clock). An intent with no checkable fact is judged "on topic and not
//! a dead end". The oracles only read the world; they never change it.

use std::collections::BTreeMap;

use kernel::PersonId;

use crate::Town;

/// The resident's world as an oracle needs it.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub name: String,
    pub first: String,
    pub trade: String,
    pub age: u32,
    pub home: String,
    pub work: String,
    /// Places a player may ask for (not houses): name, kind in lower case.
    pub places: Vec<(String, String)>,
    /// Houses, by name.
    pub houses: Vec<String>,
    /// Other people: name, trade, known to the resident.
    pub people: Vec<(String, String, bool)>,
    /// Things the resident holds that a player can ask for: the player's word and the count.
    pub goods: Vec<(String, u32)>,
    /// What the resident asks for one loaf now: from the resident's own regard of the player, and of a stranger.
    pub loaf_quotes: Vec<u32>,
    pub hunger: u32,
    pub anxiety: u32,
    pub irritability: u32,
    pub suspicion: u32,
    /// The resident holds an event they could tell as news (a fact of today or yesterday), as `answers/news.rs` takes it.
    pub holds_news: bool,
}

/// The player's word for a kind of thing the game holds, when a player would ask for it.
pub fn good_word(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "loaf" => "bread",
        "stew" => "stew",
        "grain" => "grain",
        "flour" => "flour",
        "wood" => "wood",
        "plank" => "planks",
        "axe" => "axe",
        "saw" => "saw",
        "hammer" => "hammer",
        "spade" => "spade",
        "seed" => "seeds",
        "lamp" => "lamp",
        _ => return None,
    })
}

fn pc(u: kernel::Unit) -> u32 {
    u32::from(u.0) * 100 / 65_535
}

impl Facts {
    pub fn of(town: &Town, who: PersonId, player: PersonId) -> Facts {
        let w = town.sim.world();
        let p = &w.people[who.index()];
        let tn = town.sim.tension(who);
        let mut f = Facts {
            name: p.name.clone(),
            first: p.name.split_whitespace().next().unwrap_or("").to_string(),
            trade: p.trade.clone(),
            age: u32::from(p.age),
            home: w.place(p.home).name.clone(),
            work: w.place(p.work).name.clone(),
            anxiety: pc(tn.anxiety),
            irritability: pc(tn.irritability),
            suspicion: pc(tn.suspicion),
            ..Facts::default()
        };
        for x in &w.places {
            let kind = format!("{:?}", x.kind).to_lowercase();
            if kind == "home" {
                f.houses.push(x.name.clone());
            } else {
                f.places.push((x.name.clone(), kind));
            }
        }
        for q in w.people.iter().filter(|q| q.id != who) {
            let known = town.soc.minds.relation(who, q.id).familiarity > 0;
            f.people.push((q.name.clone(), q.trade.clone(), known));
        }
        let today = town.sim.now().day() as u32;
        f.holds_news = town.soc.minds.held_of(who).iter().any(|h| {
            let g = h.claim.gist();
            pc(h.confidence) >= 30 && g.mode == world::Stance::Fact && matches!(g.verb, "Steal" | "Give" | "Aid") && matches!(g.time, world::Moment::Day(d) if d == today || d + 1 == today)
        });
        if let Some(l) = town.life.living() {
            f.hunger = l.hunger(who).into();
            let mut held: BTreeMap<&'static str, u32> = BTreeMap::new();
            for id in l.things.held_by(who) {
                if let Some(th) = l.things.get(id) {
                    if let Some(word) = good_word(th.kind.name()) {
                        *held.entry(word).or_default() += u32::from(th.qty);
                    }
                }
            }
            f.goods = held.into_iter().map(|(k, n)| (k.to_string(), n)).collect();
            let loaves = f.goods.iter().find(|g| g.0 == "bread").map_or(0, |g| g.1);
            if loaves > 0 {
                let stock = u16::try_from(loaves).unwrap_or(u16::MAX);
                for rel in [town.soc.minds.relation(who, player), world::Relation::STRANGER] {
                    if let Some(c) = overmind::ask(world::items::Item::Bread, 1, stock, rel, tn) {
                        if !f.loaf_quotes.contains(&c) {
                            f.loaf_quotes.push(c);
                        }
                    }
                }
            }
        }
        f
    }

    pub fn holds(&self, word: &str) -> bool {
        self.goods.iter().any(|g| g.0 == word)
    }
}

/// What the generator filled into a line: slot name to value, plus the flags the oracle needs.
pub type Slots = BTreeMap<String, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Oracle {
    Topic,
    Trade,
    Name,
    Whoami,
    Age,
    Origin,
    Family,
    Home,
    Work,
    Mood,
    Hunger,
    Health,
    Place,
    PlaceAny,
    Way,
    Distance,
    Time,
    Day,
    Weather,
    Season,
    Price,
    Stock,
    Buy,
    Sell,
    Haggle,
    Help,
    Follow,
    Gossip,
    Person,
    Opinion,
    Thanks,
    Apology,
    Greet,
    Farewell,
    Compliment,
    Insult,
    Ellipsis,
    /// The answer holds the value the player told (slot `value`).
    Memory,
}

impl Oracle {
    pub fn parse(s: &str) -> Option<Oracle> {
        use Oracle::*;
        Some(match s {
            "topic" => Topic,
            "trade" => Trade,
            "name" => Name,
            "whoami" => Whoami,
            "age" => Age,
            "origin" => Origin,
            "family" => Family,
            "home" => Home,
            "work" => Work,
            "mood" => Mood,
            "hunger" => Hunger,
            "health" => Health,
            "place" => Place,
            "place-any" => PlaceAny,
            "way" => Way,
            "distance" => Distance,
            "time" => Time,
            "day" => Day,
            "weather" => Weather,
            "season" => Season,
            "price" => Price,
            "stock" => Stock,
            "buy" => Buy,
            "sell" => Sell,
            "haggle" => Haggle,
            "help" => Help,
            "follow" => Follow,
            "gossip" => Gossip,
            "person" => Person,
            "opinion" => Opinion,
            "thanks" => Thanks,
            "apology" => Apology,
            "greet" => Greet,
            "farewell" => Farewell,
            "compliment" => Compliment,
            "insult" => Insult,
            "ellipsis" => Ellipsis,
            "memory" => Memory,
            _ => return None,
        })
    }
}

/// Lower-case words of a text, apostrophes kept, joined by single spaces and padded: " what is a loaf ".
pub fn norm(s: &str) -> String {
    let mut o = String::from(" ");
    for w in s.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()) {
        o.push_str(&w.to_lowercase());
        o.push(' ');
    }
    o
}

/// The word or phrase stands in the text as whole words.
fn has(n: &str, w: &str) -> bool {
    n.contains(&format!(" {w} "))
}

fn any(n: &str, ws: &[&str]) -> bool {
    ws.iter().any(|w| has(n, w))
}

fn sub(n: &str, w: &str) -> bool {
    n.contains(w)
}

fn numbers(n: &str) -> Vec<u32> {
    const WORDS: [&str; 21] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty"];
    n.split(' ').filter_map(|w| w.parse().ok().or_else(|| WORDS.iter().position(|x| *x == w).map(|i| i as u32))).collect()
}

fn word_count(n: &str) -> usize {
    n.split_whitespace().count()
}

const REASON: [&str; 9] = ["because", "since", "so", "too", "need", "until", "but", "if", "busy"];

/// "I don't know.", "Come again?", "No thanks." with no reason: the answer gives the player nothing to go on.
pub fn dead_end(text: &str) -> bool {
    let n = norm(text);
    if word_count(&n) > 6 || any(&n, &REASON) {
        return false;
    }
    let t = n.trim();
    const DEAD: [&str; 29] = [
        "i don't know", "i do not know", "don't know", "come again", "no thanks", "no thank you", "sorry what do you mean", "what do you mean",
        "i don't follow", "pardon", "sorry", "i didn't catch that", "i won't say", "i see", "which one do you mean", "what", "no", "sorry what", "huh",
        "i don't understand", "excuse me", "what is a", "hm", "say that again", "what was that", "eh", "uh", "say again", "what was that again",
    ];
    DEAD.iter().any(|d| t == *d || t.starts_with(&format!("{d} ")) && DEAD.contains(d))
}

/// A repair question or "I don't know": the line was not answered, whatever else it was.
fn repair(text: &str) -> bool {
    let n = norm(text);
    any(&n, &["come again", "what do you mean", "pardon", "i didn't catch that", "i don't follow", "which one do you mean", "sorry what", "huh", "hm", "say that again", "what was that"]) || n.trim().starts_with("what is a ")
}

const FRIENDLY: [&str; 18] = [
    "welcome", "glad", "pleasure", "friend", "thank", "thanks", "gladly", "nice", "happy", "kind", "lovely", "dear", "delighted", "please", "sure", "of course", "good to see", "well met",
];

fn friendly(n: &str) -> bool {
    FRIENDLY.iter().any(|w| has(n, w))
}

fn not_held(n: &str) -> bool {
    const P: [&str; 14] = [
        "don't have", "do not have", "haven't", "have no", "have none", "have nothing", "out of", "don't sell", "do not sell", "not for sale", "sold out", "none", "nothing", "no ",
    ];
    P.iter().any(|w| sub(n, w))
}

fn daypart(hour: u64) -> &'static str {
    match hour {
        5..=10 => "morning",
        11..=12 => "noon",
        13..=16 => "afternoon",
        17..=21 => "evening",
        _ => "night",
    }
}

fn word_of(place: &str) -> Vec<String> {
    place.split_whitespace().map(|w| w.to_lowercase()).filter(|w| w.len() > 2 && !matches!(w.as_str(), "the" | "of")).collect()
}

/// What an oracle gets: the facts, the slots, the clock (game seconds) of the line, and the answer.
pub struct Probe<'a> {
    pub facts: &'a Facts,
    pub slots: &'a Slots,
    pub at: u64,
    pub answer: &'a str,
    /// The answer to the line before it in the same thread, if any.
    pub before: Option<&'a str>,
    /// What the player said before it in the thread.
    pub before_line: Option<&'a str>,
    /// What the player said in this line (the follow-up kinds are told apart by it).
    pub line: &'a str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail(String),
}

impl Verdict {
    pub fn pass(&self) -> bool {
        *self == Verdict::Pass
    }
}

fn ok(b: bool, why: impl Into<String>) -> Verdict {
    if b {
        Verdict::Pass
    } else {
        Verdict::Fail(why.into())
    }
}

/// Judges one answer against the oracle of its intent.
pub fn check(o: Oracle, p: &Probe) -> Verdict {
    use Oracle::*;
    let f = p.facts;
    let n = norm(p.answer);
    if p.answer.trim().is_empty() {
        return Verdict::Fail("no answer".into());
    }
    let dead = dead_end(p.answer);
    let topical = !dead && !repair(p.answer);
    let ground = |ws: Vec<String>| ws.iter().any(|w| sub(&n, w));
    match o {
        Topic => ok(topical, "dead end or repair question"),
        Trade => {
            let t = f.trade.to_lowercase();
            let syn: &[&str] = match t.as_str() {
                "keeper" | "clerk" => &["shop", "store", "sell", "sells", "keeper", "clerk", "goods"],
                "host" => &["inn", "tavern", "host", "guests", "drinks"],
                "cook" => &["cook", "kitchen", "tavern", "meals", "food"],
                "farmer" => &["farm", "farmer", "fields", "crops", "grow"],
                "smith" => &["forge", "iron", "metal", "smith"],
                "carpenter" => &["wood", "joinery", "carpenter", "build"],
                "warden" => &["guard", "watch", "warden", "keep the peace", "patrol"],
                "acolyte" => &["shrine", "pray", "acolyte", "priest", "temple"],
                _ => &["stall", "sell", "trade"],
            };
            ok(sub(&n, &t) || syn.iter().any(|s| sub(&n, s)), format!("does not name the trade ({t})"))
        }
        Name => ok(sub(&n, &f.first.to_lowercase()), format!("does not give the name {}", f.first)),
        Whoami => ok(sub(&n, &f.first.to_lowercase()) || sub(&n, &f.trade.to_lowercase()), "gives neither name nor trade"),
        Age => ok(numbers(&n).iter().any(|x| *x == f.age) || (has(&n, "years") && topical), format!("does not give the age {}", f.age)),
        Origin => ok(topical && (any(&n, &["born", "from", "here", "grew", "raised", "always", "lived", "village", "town", "came", "moved"]) || ground(word_of(&f.home))), "names no origin"),
        Family => ok(topical && any(&n, &["wife", "husband", "son", "daughter", "brother", "sister", "mother", "father", "child", "children", "family", "alone", "married", "parents", "kin", "no one", "nobody", "house", "wed"]), "says nothing of family"),
        Home => ok(ground(word_of(&f.home)) || (topical && any(&n, &["house", "home", "live", "lives", "here", "nearby"])), format!("does not name the home ({})", f.home)),
        Work => ok(ground(word_of(&f.work)) || sub(&n, &f.trade.to_lowercase()) || (topical && any(&n, &["work", "shop", "forge", "farm", "inn", "tavern", "shrine", "store"])), format!("does not name the workplace ({})", f.work)),
        Mood => {
            let high = f.irritability.max(f.anxiety) >= 70;
            let low = f.irritability.max(f.anxiety) <= 25;
            let cheerful = any(&n, &["fine", "well", "good", "great", "happy", "cheerful", "glad", "grand", "all right", "very well"]);
            let dark = any(&n, &["angry", "afraid", "worried", "terrible", "bad", "awful", "tense", "uneasy", "upset", "annoyed", "nervous", "tired", "short", "irritated", "anxious", "not well", "not good", "mad"]);
            if !topical {
                Verdict::Fail("dead end".into())
            } else if high && cheerful && !dark {
                Verdict::Fail(format!("says it is well while tense (irritability {} anxiety {})", f.irritability, f.anxiety))
            } else if low && dark && !cheerful {
                Verdict::Fail("says it is bad while calm".into())
            } else {
                ok(cheerful || dark, "says nothing of how they feel")
            }
        }
        Hunger => {
            let full = sub(&n, "not hungry") || sub(&n, "n't hungry") || any(&n, &["not hungry", "full", "fed", "ate", "eaten", "no"]);
            let hungry = !sub(&n, "not hungry") && !sub(&n, "n't hungry") && any(&n, &["hungry", "starving", "starved", "famished", "empty", "yes", "could eat", "hunger"]);
            if !topical {
                Verdict::Fail("dead end".into())
            } else if f.hunger >= 70 && full && !hungry {
                Verdict::Fail(format!("says not hungry at hunger {}", f.hunger))
            } else if f.hunger <= 20 && hungry && !full {
                Verdict::Fail(format!("says hungry at hunger {}", f.hunger))
            } else {
                ok(full || hungry, "says nothing of hunger")
            }
        }
        Health => ok(topical && any(&n, &["well", "fine", "ill", "sick", "tired", "healthy", "pain", "good", "better", "hurt", "strong", "ache", "bad", "all right", "rested", "weary", "fit"]), "says nothing of health"),
        Place => {
            if let Some(a) = p.slots.get("absent_place") {
                let plain = any(&n, &["no", "not", "nothing", "never", "don't", "doesn't", "isn't", "unknown", "heard"]) && !repair(p.answer);
                ok(plain || (sub(&n, a) && topical), format!("the {a} is not in town: should say it is not known"))
            } else {
                let place = p.slots.get("place").cloned().unwrap_or_default();
                ok(ground(word_of(&place)) || (topical && any(&n, &["north", "south", "east", "west", "left", "right", "straight", "across", "behind", "next", "beyond", "past", "near", "far", "corner", "road", "square", "down", "up", "over there", "around"])), format!("names neither {place} nor a direction to it"))
            }
        }
        PlaceAny => ok(f.places.iter().any(|x| ground(word_of(&x.0))) || f.houses.iter().any(|x| ground(word_of(x))) || (topical && word_count(&n) >= 3 && any(&n, &["place", "town", "village"])) || (topical && any(&n, &["north", "south", "east", "west", "left", "right", "straight", "here", "square", "road"])), "names no place of the town"),
        Way => {
            let place = p.slots.get("place").cloned().unwrap_or_default();
            ok(topical && (any(&n, &["north", "south", "east", "west", "left", "right", "straight", "across", "behind", "next", "beyond", "past", "road", "down", "up", "follow", "turn", "go", "walk", "head", "there", "over"]) || ground(word_of(&place))), format!("gives no direction to {place}"))
        }
        Distance => ok(topical && (!numbers(&n).is_empty() || any(&n, &["far", "near", "close", "steps", "minutes", "minute", "short", "long", "walk", "away", "mile", "miles", "yards", "moment", "hour", "nearby", "next"])), "gives no distance"),
        Time => {
            let hour = (p.at % 86_400) / 3_600;
            let want = daypart(hour);
            let words = ["morning", "noon", "midday", "afternoon", "evening", "night", "dusk", "dawn"];
            let said: Vec<&str> = words.iter().copied().filter(|w| has(&n, w)).collect();
            let clock = numbers(&n).into_iter().find(|x| *x < 25);
            let near = |h: u32| {
                let (a, b) = (u64::from(h) % 12, hour % 12);
                a == b || (a + 1) % 12 == b || (b + 1) % 12 == a
            };
            if let Some(h) = clock {
                ok(near(h), format!("says {h}, the hour is {hour}"))
            } else if said.is_empty() {
                Verdict::Fail("gives no time".into())
            } else {
                let right = said.iter().any(|w| match *w {
                    "morning" | "dawn" => want == "morning",
                    "noon" | "midday" => want == "noon" || want == "morning" || want == "afternoon",
                    "afternoon" => want == "afternoon" || want == "noon",
                    "evening" | "dusk" => want == "evening",
                    _ => want == "night" || want == "evening",
                });
                ok(right, format!("says {} at {want} ({hour}h)", said.join("/")))
            }
        }
        Day => ok(topical && (!numbers(&n).is_empty() || any(&n, &["today", "day", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday", "spring", "summer", "autumn", "winter", "morning", "evening"])), "gives no day"),
        Weather => ok(topical && any(&n, &["rain", "sun", "sunny", "cloud", "cloudy", "cold", "warm", "wind", "windy", "fog", "snow", "clear", "fine", "hot", "storm", "weather", "grey", "dry", "wet", "mild", "chilly", "cool", "bright"]), "says nothing of the weather"),
        Season => ok(topical && any(&n, &["spring", "summer", "autumn", "fall", "winter", "season", "harvest", "cold", "warm"]), "names no season"),
        Price => {
            let good = p.slots.get("good").cloned().unwrap_or_default();
            if f.holds(&good) {
                if good == "bread" && !f.loaf_quotes.is_empty() {
                    let got = numbers(&n);
                    ok(got.iter().any(|x| f.loaf_quotes.contains(x)), format!("the price of bread is {:?}, the answer says {:?}", f.loaf_quotes, got))
                } else {
                    ok(!numbers(&n).is_empty() || any(&n, &["coin", "coins", "price", "free", "cost", "costs"]) || (not_held(&n) && !repair(p.answer)), format!("holds {good} but gives no price and does not say it is not for sale"))
                }
            } else {
                ok(not_held(&n) && !repair(p.answer), format!("does not hold {good}: should say so plainly"))
            }
        }
        Stock => {
            let said = f.goods.iter().any(|g| sub(&n, &g.0) || (g.0 == "bread" && sub(&n, "loaf")));
            if f.goods.is_empty() {
                ok(topical && (not_held(&n) || any(&n, &["don't", "nothing", "only", "not"])), "sells nothing: should say so")
            } else {
                ok(said, format!("holds {:?}: names none", f.goods.iter().map(|g| g.0.clone()).collect::<Vec<_>>()))
            }
        }
        Buy => {
            let good = p.slots.get("good").cloned().unwrap_or_default();
            if f.holds(&good) {
                ok(topical && (!numbers(&n).is_empty() || not_held(&n) || any(&n, &["coin", "coins", "price", "yes", "sure", "of course", "take", "here", "certainly", "gladly", "cost", "costs", "pay", "much", "how many", "all right"])), format!("holds {good}: should offer it, name a price or say it is not for sale"))
            } else {
                ok(not_held(&n) && !repair(p.answer), format!("does not hold {good}: should say so plainly"))
            }
        }
        Sell | Haggle | Help | Follow => {
            let words: &[&str] = match o {
                Sell => &["buy", "price", "coins", "coin", "yes", "no", "want", "need", "use", "interested", "show", "let me", "how much", "pay", "offer", "sure", "take", "don't", "can't", "not"],
                Haggle => &["cheaper", "less", "lower", "price", "coins", "coin", "deal", "fair", "no", "can't", "firm", "final", "best", "agree", "fine", "ok", "yes", "pay", "not", "worth", "my last"],
                Help => &["yes", "sure", "of course", "what", "how", "gladly", "help", "depends", "can't", "cannot", "sorry", "can", "will", "tell", "try", "no", "need", "busy"],
                _ => &["yes", "sure", "ok", "all right", "lead", "no", "can't", "cannot", "busy", "work", "because", "must", "need", "later", "wait", "i will", "i'll", "come", "go", "stay", "here", "right", "very well", "fine", "won't", "not"],
            };
            ok(topical && (any(&n, words) || !numbers(&n).is_empty() || not_held(&n)), "dead end or off the point")
        }
        Gossip => ok(topical && word_count(&n) >= 4, "no news in it"),
        Person => {
            let who = p.slots.get("person").cloned().unwrap_or_default();
            let known = f.people.iter().find(|x| x.0 == who).is_some_and(|x| x.2);
            let first = who.split_whitespace().next().unwrap_or("").to_lowercase();
            let trade = f.people.iter().find(|x| x.0 == who).map(|x| x.1.to_lowercase()).unwrap_or_default();
            let says_unknown = any(&n, &["don't know", "never met", "haven't met", "not familiar", "who", "stranger", "heard of", "never heard", "no idea", "know nothing", "don't know them"]) && !repair(p.answer);
            if known {
                ok(sub(&n, &first) || (!trade.is_empty() && sub(&n, &trade)) || (topical && word_count(&n) >= 3), format!("knows {who} but says nothing of them"))
            } else {
                ok(says_unknown || sub(&n, &first) || (topical && word_count(&n) >= 3), format!("does not know {who}: should say so"))
            }
        }
        Opinion => ok(topical && (any(&n, &["good", "bad", "fine", "nice", "like", "dislike", "trust", "decent", "kind", "honest", "odd", "strange", "lazy", "clever", "friendly", "quiet", "know", "pleasant", "fair", "well", "love", "hate", "great", "cold", "warm", "think", "seems", "cozy", "busy", "old", "poor", "rough"]) || word_count(&n) >= 5), "gives no opinion"),
        Thanks => ok(topical && any(&n, &["welcome", "nothing", "pleasure", "sure", "of course", "glad", "anytime", "no trouble", "don't mention", "you're", "yes", "happy", "gladly", "my pleasure", "think nothing"]), "does not take the thanks"),
        Apology => ok(topical && any(&n, &["fine", "forget", "all right", "ok", "okay", "never mind", "no harm", "that's", "it's", "don't worry", "no matter", "forgive", "alright", "think nothing", "sure", "yes", "welcome"]), "does not answer the apology"),
        Greet => ok(topical && (any(&n, &["hello", "hi", "good", "greetings", "welcome", "hey", "morning", "evening", "day", "afternoon", "well met", "yes", "ah"]) || sub(&n, "well") || sub(&n, "how")), "does not greet back"),
        Farewell => ok(topical && any(&n, &["bye", "goodbye", "farewell", "good", "see you", "take care", "later", "safe", "go", "well", "night", "luck", "journey"]), "does not say goodbye"),
        Compliment => ok(topical && (friendly(&n) || any(&n, &["kind", "flatter", "you too", "nice", "ah", "thank", "blush", "very", "too"])), "does not take the compliment"),
        Insult => ok(!dead && !repair(p.answer) && !friendly(&n), "friendly, or a dead end, to an insult"),
        Memory => ok(sub(&n, &p.slots.get("value").map(|v| v.to_lowercase()).unwrap_or_default()), format!("does not give back {:?}", p.slots.get("value"))),
        Ellipsis => {
            let content = |s: &str| -> Vec<String> { norm(s).split_whitespace().filter(|w| w.len() > 3 && !matches!(*w, "that" | "this" | "what" | "with" | "have" | "your" | "there" | "they" | "them" | "then" | "very" | "well")).map(String::from).collect() };
            let shared = p.before.iter().chain(p.before_line.iter()).any(|b| content(b).iter().any(|w| content(p.answer).contains(w)));
            ok(topical && p.before.is_none_or(|b| norm(b) != n) && (shared || word_count(&n) >= 5), "dead end, the same answer again, or nothing to do with the thread")
        }
    }
}

/// The words of an answer that are the resident's own facts removed, so that "I am Rosa the baker" and "I am Ben the smith" are one wording.
pub fn skeleton(f: &Facts, text: &str) -> String {
    let mut mask: Vec<String> = Vec::new();
    for s in [f.name.as_str(), f.trade.as_str(), f.home.as_str(), f.work.as_str()] {
        mask.extend(s.split_whitespace().map(str::to_lowercase));
    }
    for (a, _) in &f.places {
        mask.extend(word_of(a));
    }
    for (a, t, _) in &f.people {
        mask.extend(a.split_whitespace().map(str::to_lowercase));
        mask.push(t.to_lowercase());
    }
    for a in &f.houses {
        mask.extend(word_of(a));
    }
    for (g, _) in &f.goods {
        mask.push(g.clone());
    }
    mask.extend(["bread", "loaf", "loaves"].map(String::from));
    let out: Vec<String> = norm(text)
        .split_whitespace()
        .map(|w| if w.chars().all(|c| c.is_ascii_digit()) { "#".to_string() } else if mask.iter().any(|m| m == w) { "_".to_string() } else { w.to_string() })
        .collect();
    out.join(" ")
}

/// The words an answer opens with that say nothing ("Well, ...", "Er, ...").
fn unfiller(n: &str) -> String {
    let mut s = n.trim();
    while let Some(rest) = ["well ", "er ", "um ", "hm ", "uh ", "ah ", "oh ", "so ", "just so you know "].iter().find_map(|f| s.strip_prefix(f)) {
        s = rest.trim_start();
    }
    s.to_string()
}

/// "I don't know." in any dress ("Well, I don't know.", "I have no idea."), with nothing else of use in it.
fn idk(text: &str, f: &Facts) -> bool {
    let n = norm(text);
    let s = unfiller(&n);
    let says = ["i don't know", "i do not know", "don't know", "i have no idea", "no idea", "i know nothing", "i couldn't say", "i can't say", "i have no news"].iter().any(|d| s.starts_with(d));
    // A place is named by a whole word of what is left: the "Well," that opens a line is no well.
    let left = format!(" {s} ");
    let names = f.places.iter().any(|x| word_of(&x.0).iter().any(|w| has(&left, w))) || f.houses.iter().any(|x| word_of(x).iter().any(|w| has(&left, w)));
    says && !names
}

/// The line is one of the follow-ups that lean on the one before: "And you?", "Why?", "And then?", "Really?", "Go on.".
pub fn follow_kind(line: &str) -> &'static str {
    let n = norm(line);
    let t = n.trim();
    if t.starts_with("and you") || t.starts_with("what about you") || t.starts_with("how about you") {
        "andyou"
    } else if t.starts_with("why") || t.starts_with("how come") || t.starts_with("how so") || t.starts_with("and why") {
        "why"
    } else if t.starts_with("really") || t.starts_with("is that so") || t.starts_with("is that true") {
        "really"
    } else if t.starts_with("and then") || t.starts_with("go on") || t.starts_with("what else") || t.starts_with("what about it") {
        "more"
    } else {
        "other"
    }
}

/// The stricter oracle: what the old oracle passes, less the answers a resident who holds the fact must not give.
/// - "I don't know." (in any dress) fails an intent whose fact the world holds: a place to buy, sleep or eat at, a place
///   that is there, the way to it, the stock when there is stock, news when the resident holds news, a known person.
/// - A follow-up passes only when the answer relates to the turn before: it shares its topic (a content word of the
///   line or the answer before), or it is a reason ("because", "since"), a source ("told me", "I saw", "they say"), or
///   says there is nothing more. A long answer on no topic, or "Yes of course.", is no longer enough.
pub fn check_strict(o: Oracle, p: &Probe) -> Verdict {
    let f = p.facts;
    let n = norm(p.answer);
    // The follow-up has its own rule here: an answer, not a repair, not the same words again, and related (below).
    let v = if o == Oracle::Ellipsis {
        let answered = !p.answer.trim().is_empty() && !dead_end(p.answer) && !repair(p.answer) && p.before.is_none_or(|b| norm(b) != n);
        ok(answered, "dead end, or the same answer again")
    } else {
        check(o, p)
    };
    if !v.pass() {
        return v;
    }
    let held_fact = match o {
        Oracle::PlaceAny | Oracle::Way => !f.places.is_empty(),
        Oracle::Place => !p.slots.contains_key("absent_place") && !f.places.is_empty(),
        Oracle::Stock => !f.goods.is_empty(),
        Oracle::Gossip => f.holds_news,
        Oracle::Person => {
            let who = p.slots.get("person").cloned().unwrap_or_default();
            f.people.iter().find(|x| x.0 == who).is_some_and(|x| x.2)
        }
        _ => false,
    };
    if held_fact && idk(p.answer, f) {
        return Verdict::Fail("the world holds the fact and the answer is \"I don't know.\"".into());
    }
    if o == Oracle::Ellipsis {
        let kind = follow_kind(p.line);
        let content = |s: &str| -> Vec<String> { norm(s).split_whitespace().filter(|w| w.len() > 3 && !matches!(*w, "that" | "this" | "what" | "with" | "have" | "your" | "there" | "they" | "them" | "then" | "very" | "well" | "just" | "know" | "about" | "think" | "going" | "really" | "would")).map(String::from).collect() };
        let mine = content(p.answer);
        let shared = p.before.iter().chain(p.before_line.iter()).any(|b| content(b).iter().any(|w| mine.contains(w)));
        let reason = any(&n, &["because", "since", "so that"]);
        let source = sub(&n, " told me ") || sub(&n, " i saw ") || sub(&n, " i heard ") || sub(&n, " they say ") || sub(&n, " said that ") || sub(&n, " says that ") || sub(&n, " i did ");
        let nothing_more = sub(&n, "nothing more") || sub(&n, "that is all") || sub(&n, "that's all") || sub(&n, "no more");
        let related = shared || match kind {
            "why" => reason || source,
            "really" => source,
            "more" => nothing_more,
            _ => false,
        };
        if !related {
            return Verdict::Fail("a follow-up with an answer that has nothing to do with the turn before".into());
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts() -> Facts {
        Facts {
            name: "Rosa Marl".into(),
            first: "Rosa".into(),
            trade: "baker".into(),
            age: 34,
            home: "Marl house".into(),
            work: "The Ember Plow".into(),
            places: vec![("The Ember Plow".into(), "tavern".into()), ("Sarner Goods".into(), "store".into())],
            people: vec![("Bedre Harlley".into(), "host".into(), true), ("Tom Ash".into(), "smith".into(), false)],
            goods: vec![("bread".into(), 2)],
            loaf_quotes: vec![3, 4],
            hunger: 80,
            ..Facts::default()
        }
    }

    fn run(o: Oracle, slots: &[(&str, &str)], at: u64, answer: &str) -> Verdict {
        let s: Slots = slots.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        check(o, &Probe { facts: &facts(), slots: &s, at, answer, before: None, before_line: None, line: "" })
    }

    #[test]
    fn the_oracles_name_the_fact_they_want() {
        assert!(run(Oracle::Trade, &[], 0, "I am a baker.").pass());
        assert!(!run(Oracle::Trade, &[], 0, "I don't know.").pass());
        assert!(run(Oracle::Name, &[], 0, "I am Rosa.").pass());
        assert!(run(Oracle::Age, &[], 0, "I am 34.").pass() && !run(Oracle::Age, &[], 0, "I am 35.").pass());
        assert!(run(Oracle::Price, &[("good", "bread")], 0, "That is 3 coins.").pass());
        assert!(!run(Oracle::Price, &[("good", "bread")], 0, "That is 9 coins.").pass());
        assert!(run(Oracle::Price, &[("good", "cheese")], 0, "I don't have cheese.").pass());
        assert!(!run(Oracle::Price, &[("good", "cheese")], 0, "Come again?").pass());
        assert!(run(Oracle::Place, &[("place", "Sarner Goods")], 0, "Sarner Goods is by the square.").pass());
        assert!(!run(Oracle::Place, &[("place", "Sarner Goods")], 0, "I don't know.").pass());
        assert!(run(Oracle::Time, &[], 9 * 3600, "It is morning.").pass() && !run(Oracle::Time, &[], 9 * 3600, "It is evening.").pass());
        assert!(run(Oracle::Hunger, &[], 0, "I am hungry.").pass() && !run(Oracle::Hunger, &[], 0, "I am not hungry.").pass());
        assert!(!run(Oracle::Insult, &[], 0, "Thank you, friend.").pass() && run(Oracle::Insult, &[], 0, "That was rude. Leave me.").pass());
    }

    #[test]
    fn the_stricter_oracle_refuses_i_dont_know_where_the_world_holds_the_fact() {
        let s = Slots::new();
        let f = facts();
        let probe = |answer: &'static str, line: &'static str, before: Option<&'static str>| Probe { facts: &f, slots: &s, at: 0, answer, before, before_line: Some("Where can I buy things?"), line };
        assert!(!check_strict(Oracle::PlaceAny, &probe("Well, I don't know.", "", None)).pass());
        assert!(check_strict(Oracle::PlaceAny, &probe("Try Sarner Goods.", "", None)).pass());
        // follow-ups: related, or a reason, a source, the next item
        assert!(!check_strict(Oracle::Ellipsis, &probe("Yes of course, that is all right then.", "Really?", Some("Bran took the bread."))).pass());
        assert!(check_strict(Oracle::Ellipsis, &probe("Bran told me that he took the bread.", "Really?", Some("Bran took the bread."))).pass());
        assert!(check_strict(Oracle::Ellipsis, &probe("I won't lend because I have little.", "Why?", Some("I won't lend you coins."))).pass());
        assert!(check_strict(Oracle::Ellipsis, &probe("I know nothing more.", "And then?", Some("Bran took the bread."))).pass());
    }

    #[test]
    fn dead_ends_are_the_short_answers_with_no_reason() {
        for d in ["I don't know.", "Come again?", "No thanks.", "Sorry, what do you mean?"] {
            assert!(dead_end(d), "{d}");
        }
        assert!(!dead_end("No thanks, I have no use for it because it is old."));
        assert!(!dead_end("I work at the forge."));
    }

    #[test]
    fn the_skeleton_hides_the_residents_own_facts() {
        let f = facts();
        assert_eq!(skeleton(&f, "I am Rosa, a baker in The Ember Plow, 34."), skeleton(&f, "I am Rosa, a baker in The Ember Plow, 40."));
    }
}
