//! What `pin.rs` and `rules_diff.rs` share: the data they build and the way they drive the
//! society. Each file keeps its own tests and its own reading of the golden texts; nothing here
//! decides an expected value except the golden names the callers pass to `check`.
#![allow(dead_code)]

pub use golden::check;
pub use kernel::{draw_below, stream, AccountId, GameTime, PersonId, PlaceId, SourceId, Unit};
pub use know::claim::Claim;
pub use overmind::*;
pub use talk::{read, Act, Move, Outcome, Talk, Tone, Weight};
pub use world::items::Item;
pub use know::claim::build::{asks_feeling, deed, feels};
pub use know::Held;
pub use world::{Evidence, Feeling, Namer, Who, Facet, Sheet, Skill, Temperament, Tension, Stuff};

pub const SEEDS: [u64; 3] = [1, 2, 3];
pub const PEOPLE: u32 = 6;
pub const DAYS: u32 = 40;
/// The tag of this file's draws.
pub const TAG: u64 = 0x4F56_4D31;
pub const TONES: [Tone; 4] = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];
pub const OUTCOMES: [Outcome; 4] = [Outcome::Yields, Outcome::Partly, Outcome::Holds, Outcome::Hardens];

pub struct Pin;

impl Namer for Pin {
    fn person(&self, p: PersonId) -> String {
        format!("person{}", p.0)
    }
    fn place(&self, p: PlaceId) -> String {
        format!("place{}", p.0)
    }
    fn kind(&self, k: u8) -> String {
        format!("kind{k}")
    }
    fn beast(&self, b: u8) -> String {
        format!("beast{b}")
    }
    fn item(&self, i: u8) -> String {
        format!("item{i}")
    }
    fn feeling(&self, f: u8) -> String {
        format!("feeling{f}")
    }
}

pub fn p(n: u32) -> PersonId {
    PersonId(n)
}


/// The days (counted from 1) whose exchanges are written whole; the others by a digest.
pub const WHOLE_DAYS: [u32; 5] = [1, 2, 10, 20, 40];

/// A Hash64 of a text: any change to it fails the golden, and the head names where.
pub fn digest(text: &str) -> u64 {
    let mut h = kernel::Hash64::new();
    h.bytes(text.as_bytes());
    h.finish()
}

/// One entry of a golden: the whole text, or one line with the hashes after it and a digest of the whole text.
pub fn flush(out: &mut String, head: &str, body: &str, whole: bool, tail: &str) {
    if whole {
        line(out, head.to_string());
        out.push_str(body);
    } else {
        line(out, format!("{head} {tail} digest {:016x}", digest(&format!("{head}\n{body}"))));
    }
}

/// What a deed of this verb takes, as the game's own past draws it.
pub fn thing_for(verb: &str, n: u32) -> Stuff {
    match verb {
        "Steal" => Stuff::Coins(2 + n as u16),
        "Give" => Stuff::Item(Item::Bread as u8),
        _ => Stuff::None,
    }
}
pub fn line(out: &mut String, text: String) {
    out.push_str(&text);
    out.push('\n');
}

pub fn pick(seed: u64, a: u64, b: u64, n: u32) -> u32 {
    draw_below(seed, stream::TALK, a, b, TAG, n)
}

pub fn persona(seed: u64, i: u32) -> Persona {
    let s = |slot: u64, n: u32| pick(seed, 10 + u64::from(i), slot, n);
    let attrs = [1 + s(1, 10) as u8, 1 + s(2, 10) as u8, 1 + s(3, 10) as u8, 1 + s(4, 10) as u8, 1 + s(5, 10) as u8, 1 + s(6, 10) as u8, 1 + s(7, 10) as u8];
    let marked = [Skill::ALL[s(8, 6) as usize], Skill::ALL[(s(8, 6) as usize + 1 + s(9, 5) as usize) % 6], Skill::ALL[(s(8, 6) as usize + 3) % 6]];
    let u = |slot: u64| Unit::from_percent(s(slot, 101) as u8);
    Persona { sheet: Sheet::new(attrs, marked), temperament: Temperament { openness: u(10), discipline: u(11), sociability: u(12), warmth: u(13), neuroticism: u(14) } }
}

pub fn society(seed: u64, n: u32) -> Society {
    let mut soc = Society::new((0..n).map(|i| persona(seed, i)).collect());
    soc.stores = vec![PlaceId(0)];
    for i in 0..n as usize {
        soc.goods[i].coins = 5 + pick(seed, 90, i as u64, 40);
        soc.goods[i].add(Item::Bread, 1 + pick(seed, 91, i as u64, 3) as u16);
        soc.goods[i].add(Item::Meat, pick(seed, 92, i as u64, 3) as u16);
    }
    soc
}

pub fn seen(claim: &Claim, now: GameTime) -> Held {
    Held { claim: claim.clone(), confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 }
}

pub fn told_belief(claim: &Claim, by: PersonId, now: GameTime, percent: u8) -> Held {
    Held { claim: claim.clone(), confidence: Unit::from_percent(percent), evidence: Evidence::Told, teller: Some(by), via: None, hops: 1, acquired: now, worn: 0 }
}

pub fn spell(f: Option<&Claim>) -> String {
    f.map_or_else(|| "-".to_string(), |c| c.spell_view())
}

pub fn ids(list: &[PersonId]) -> String {
    list.iter().map(|p| p.0.to_string()).collect::<Vec<_>>().join(",")
}

pub fn told_text(t: &know::Told) -> String {
    let clash = t.contradicted.as_ref().map_or_else(|| "-".to_string(), |b| b.claim.spell_view());
    format!("{:?} new {} clash {clash}", t.heard, t.new_belief)
}

pub fn done_text(d: &Done) -> String {
    let change = d.change.map_or_else(|| "-".to_string(), |c| format!("{}>{}", c.before, c.after));
    let told = d.told.as_ref().map_or_else(|| "-".to_string(), told_text);
    format!("{} | {} | {}", d.spell(&Pin), change, told)
}

pub fn op_lines(out: &mut String, label: &str, ops: &[Op]) {
    for op in ops {
        line(out, format!("  {label} {}", op.spell(&Pin)));
    }
}

pub fn reply_of(done: &[Done]) -> Option<Act> {
    done.iter().find_map(|d| match (&d.op, d.note) {
        (Op::Say { act, .. }, Note::Done) => Some(*act),
        _ => None,
    })
}

/// A record of a decision, whole, and whether its replay gives the operations back.
pub fn recorded(out: &mut String, s: &Situation, ops: &[Op], phase: RecordPhase) {
    let text = record_phase(s, &Pin, ops, phase);
    let replay = match replay_record_phase(&text) {
        Some(again) => (again == ops).to_string(),
        None => "none".to_string(),
    };
    let cause = if replay != "none" { String::new() } else if s.reading.heard_by as usize != s.earshot.len() { " heard_by!=earshot".to_string() } else { " other".to_string() };
    let key = format!("{replay} {}{cause}", if matches!(phase, RecordPhase::Decide) { "decide" } else { "react" });
    if replay == "none" {
        REFUSED.with(|r| r.set(r.get() + 1));
    }
    TALLY.with(|t| *t.borrow_mut().entry(key).or_insert(0) += 1);
    out.push_str(&text);
    line(out, format!("  replay {replay}"));
}

thread_local! {
    /// How many records of the running test the replay refused.
    pub static REFUSED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// How the replay of every record of the running test came out, by result, phase and cause.
    pub static TALLY: std::cell::RefCell<std::collections::BTreeMap<String, u32>> = const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

/// The tally of the replays so far, as lines of the golden; empties it.
pub fn tally(out: &mut String) {
    for (k, n) in TALLY.with(|t| std::mem::take(&mut *t.borrow_mut())) {
        line(out, format!("replay tally {k}: {n}"));
    }
}

/// The fixed facts a moment needs, carried by the caller.
pub fn moment<'a>(now: GameTime, seed: u64, place: u32, mood: Tension, tension: &'a mut [Tension], near: &'a [(PersonId, u32)], deal: Option<Deal>) -> Moment<'a> {
    Moment { now, seed, mood, place: PlaceId(place), tension, near, deal }
}

/// Writes one exchange: the move, its outcome, every operation carried out, every record, and the hashes after.
pub fn describe(out: &mut String, ex: &Exchange, soc: &Society) {
    let m = &ex.mv;
    line(out, format!("  move {} {:?} {}>{} topic {}", m.act.name(), m.tone, m.actor.0, m.target.0, spell(m.topic.as_ref())));
    line(out, format!("  outcome {:?} ended {} earshot [{}] weight {}/{} honest {} specificity {} heard_by {}", ex.outcome, ex.ended, ids(&ex.earshot), ex.weight.power, ex.weight.resistance, ex.reading.honest, ex.reading.specificity, ex.reading.heard_by));
    let reply = ex.reply().map_or_else(|| "-".to_string(), |(a, t, f)| format!("{} {t:?} {}", a.name(), spell(f.as_ref())));
    line(out, format!("  reply {reply}"));
    for d in &ex.done {
        line(out, format!("  done {}", done_text(d)));
    }
    for (who, list) in &ex.heard {
        for d in list {
            line(out, format!("  heard by {} {}", who.0, done_text(d)));
        }
    }
    for d in &ex.own {
        line(out, format!("  own {}", done_text(d)));
    }
    let reply_act = reply_of(&ex.done);
    for (i, (s, ops)) in ex.log.iter().enumerate() {
        let phase = if i + 1 == ex.log.len() { RecordPhase::React(reply_act) } else { RecordPhase::Decide };
        recorded(out, s, ops, phase);
    }
    line(out, format!("  hash society {:016x} town {:016x}", soc.hash(), soc.town.hash()));
}

/// A topic of one of nine kinds, made from a deed the listener holds.
pub fn topic_of(variant: u32, held: Claim, fresh: Claim, other: PersonId) -> Option<Claim> {
    match variant {
        0 => None,
        1 => Some(fresh),
        2 => held.doer().map(|a| feels(a, Feeling::from_code(1), held.done_to().unwrap_or(other))),
        3 => held.doer().map(|a| asks_feeling(a, held.done_to().unwrap_or(other))),
        4 => Some(held.not()),
        5 => Some(held),
        6 => Some(held.patient(Who::Person(other))),
        7 => Some(held.patient(Who::Someone).thing(Stuff::None)),
        _ => Some(held.asks(Facet::Agent)),
    }
}

/// What the world drives: `calls` calls on `soc`, each an exchange, with a fresh deed now and then.
pub fn drive(soc: &mut Society, seed: u64, people: u32, calls: u32, out: &mut String) {
    let mut tension = vec![Tension::ZERO; people as usize];
    let mut talk = Talk::new();
    let mut rules = Rules;
    for call in 0..calls {
        let day = call;
        let now = GameTime(u64::from(day) * GameTime::DAY + 12 * GameTime::HOUR);
        let s = |slot: u64, n: u32| pick(seed, 1000 + u64::from(call), slot, n);
        let who = |slot: u64| p(s(slot, people));
        let actor = who(1);
        let target = p((actor.0 + 1 + s(2, people - 1)) % people);
        let other = p((target.0 + 1 + s(3, people - 1)) % people);
        // Something happens now and then, and two people saw it.
        let victim = other;
        let verb = ALL_DEEDS[s(4, ALL_DEEDS.len() as u32) as usize];
        let fresh = deed(verb, actor, Who::Person(victim), thing_for(verb, s(5, 9)), PlaceId(1 + s(6, 4)), day);
        if call % 4 == 0 {
            soc.minds.learn_held(actor, seen(&fresh, now));
            soc.minds.learn_held(who(7), seen(&fresh, now));
            soc.town.add_claim(&fresh, 10 + s(8, 40) as i8);
        }
        if call % 4 == 1 {
            soc.minds.learn_held(target, told_belief(&fresh, actor, now, 40 + s(9, 50) as u8));
        }
        let held_list = soc.minds.held_of(target);
        let held = if held_list.is_empty() { fresh.clone() } else { held_list[s(10, held_list.len() as u32) as usize].claim.clone() };
        let act = Act::ALL[(call as usize * 5 + seed as usize * 7) % Act::ALL.len()];
        let topic = topic_of(s(11, 9), held, fresh, who(12));
        let near: Vec<(PersonId, u32)> = (0..people).map(p).filter(|q| *q != actor && *q != target).filter(|_| s(13, 3) != 0).map(|q| (q, 1 + pick(seed, 5000 + u64::from(call), u64::from(q.0), 10))).collect();
        let deal = (act == Act::Offer).then_some(Deal { seller: actor, buyer: target, item: Item::Bread, count: 1, coins: 2 + s(14, 5) });
        let mv = Move { actor, target, act, tone: TONES[s(15, 4) as usize], topic: topic.clone() };
        let mood = Tension { anxiety: Unit::from_percent(s(16, 40) as u8), irritability: Unit::from_percent(s(17, 40) as u8), suspicion: Unit::from_percent(s(18, 40) as u8) };
        if call % 4 == 0 {
            talk = Talk::new();
        }
        let mut m = moment(now, seed.wrapping_add(u64::from(call)), 1 + s(19, 3), mood, &mut tension, &near, deal);
        let mut body = String::new();
        match soc.exchange(&mut rules, &mut talk, mv, &mut m) {
            Some(ex) => describe(&mut body, &ex, soc),
            None => line(&mut body, "  none".to_string()),
        }
        let tail = format!("society {:016x} town {:016x}", soc.hash(), soc.town.hash());
        flush(out, &format!("call {call} day {day} seed {seed}"), &body, WHOLE_DAYS.contains(&(day + 1)), &tail);
    }
    tally(out);
    line(out, format!("end society {:016x} minds {:016x} town {:016x} rumours {}", soc.hash(), soc.minds.hash(), soc.town.hash(), soc.town.rumours().len()));
}

pub const ALL_DEEDS: [&str; 6] = ["Attack", "Steal", "Aid", "Give", "BreakPromise", "Insult"];

pub fn scenario(seed: u64) {
    let mut out = String::new();
    let mut soc = society(seed, PEOPLE);
    soc.minds.adjust(p(0), p(1), 30, 40, 30);
    soc.minds.adjust(p(1), p(0), 30, 20, 10);
    soc.minds.adjust(p(2), p(3), 20, -40, -30);
    drive(&mut soc, seed, PEOPLE, DAYS, &mut out);
    check(&format!("overmind-pin-scenario-{seed}"), &out);
}
