#![cfg(feature = "old-tests")]
//! Step 3S2c: the policy on claims gives the same operations as the old policy on frames.
//! This is `pin.rs` run again with a policy that decides with the old code (`rules_old`,
//! the file as it was before 3S2c) and with `Rules`, asserts the two lists equal, and
//! returns them; the golden texts of the pin must still hold.
//! Step 3S2c: the policy on claims gives the same operations as the old policy on frames.
//! This is `pin.rs` run again with a policy that decides with the old code (`rules_old`,
//! the file as it was before 3S2c) and with `Rules`, asserts the two lists equal, and
//! returns them; the golden texts of the pin must still hold.
use know::fx::FrameForms;
use golden::check;
use kernel::{draw_below, stream, AccountId, GameTime, PersonId, PlaceId, SourceId, Unit};
use know::claim::Claim;
use overmind::*;
use talk::{read, Act, Move, Outcome, Talk, Tone, Weight};
use world::items::Item;
use world::social::{asks_feeling, deed, feels, About};
use know::fx::Belief;
use world::{Evidence, Feeling, Frame, Mode, Names, Ref, Role, Sheet, Skill, Temperament, Tension, Thing, Verb};

const SEEDS: [u64; 3] = [1, 2, 3];
const PEOPLE: u32 = 6;
const DAYS: u32 = 40;
/// The tag of this file's draws.
const TAG: u64 = 0x4F56_4D31;
const TONES: [Tone; 4] = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];
const OUTCOMES: [Outcome; 4] = [Outcome::Yields, Outcome::Partly, Outcome::Holds, Outcome::Hardens];

struct Pin;

impl Names for Pin {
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

fn p(n: u32) -> PersonId {
    PersonId(n)
}


/// The days (counted from 1) whose exchanges are written whole; the others by a digest.
const WHOLE_DAYS: [u32; 5] = [1, 2, 10, 20, 40];

/// A Hash64 of a text: any change to it fails the golden, and the head names where.
fn digest(text: &str) -> u64 {
    let mut h = kernel::Hash64::new();
    h.bytes(text.as_bytes());
    h.finish()
}

/// One entry of a golden: the whole text, or one line with the hashes after it and a digest of the whole text.
fn flush(out: &mut String, head: &str, body: &str, whole: bool, tail: &str) {
    if whole {
        line(out, head.to_string());
        out.push_str(body);
    } else {
        line(out, format!("{head} {tail} digest {:016x}", digest(&format!("{head}\n{body}"))));
    }
}

/// What a deed of this verb takes, as the game's own past draws it.
fn thing_for(verb: Verb, n: u32) -> Thing {
    match verb {
        Verb::Steal => Thing::Coins(2 + n as u16),
        Verb::Give => Thing::Item(Item::Bread as u8),
        _ => Thing::None,
    }
}
fn line(out: &mut String, text: String) {
    out.push_str(&text);
    out.push('\n');
}

fn pick(seed: u64, a: u64, b: u64, n: u32) -> u32 {
    draw_below(seed, stream::TALK, a, b, TAG, n)
}

fn persona(seed: u64, i: u32) -> Persona {
    let s = |slot: u64, n: u32| pick(seed, 10 + u64::from(i), slot, n);
    let attrs = [1 + s(1, 10) as u8, 1 + s(2, 10) as u8, 1 + s(3, 10) as u8, 1 + s(4, 10) as u8, 1 + s(5, 10) as u8, 1 + s(6, 10) as u8, 1 + s(7, 10) as u8];
    let marked = [Skill::ALL[s(8, 6) as usize], Skill::ALL[(s(8, 6) as usize + 1 + s(9, 5) as usize) % 6], Skill::ALL[(s(8, 6) as usize + 3) % 6]];
    let u = |slot: u64| Unit::from_percent(s(slot, 101) as u8);
    Persona { sheet: Sheet::new(attrs, marked), temperament: Temperament { openness: u(10), discipline: u(11), sociability: u(12), warmth: u(13), neuroticism: u(14) } }
}

fn society(seed: u64, n: u32) -> Society {
    let mut soc = Society::new((0..n).map(|i| persona(seed, i)).collect());
    for i in 0..n as usize {
        soc.goods[i].coins = 5 + pick(seed, 90, i as u64, 40);
        soc.goods[i].add(Item::Bread, 1 + pick(seed, 91, i as u64, 3) as u16);
        soc.goods[i].add(Item::Meat, pick(seed, 92, i as u64, 3) as u16);
    }
    soc
}

fn seen(claim: Frame, now: GameTime) -> Belief {
    Belief { claim, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 }
}

fn told_belief(claim: Frame, by: PersonId, now: GameTime, percent: u8) -> Belief {
    Belief { claim, confidence: Unit::from_percent(percent), evidence: Evidence::Told, teller: Some(by), via: None, hops: 1, acquired: now, worn: 0 }
}

fn spell(f: Option<Frame>) -> String {
    f.map_or_else(|| "-".to_string(), |f| f.spell())
}

fn ids(list: &[PersonId]) -> String {
    list.iter().map(|p| p.0.to_string()).collect::<Vec<_>>().join(",")
}

fn told_text(t: &know::Told) -> String {
    let clash = t.contradicted.as_ref().map_or_else(|| "-".to_string(), |b| b.claim.view().spell());
    format!("{:?} new {} clash {clash}", t.heard, t.new_belief)
}

fn done_text(d: &Done) -> String {
    let change = d.change.map_or_else(|| "-".to_string(), |c| format!("{}>{}", c.before, c.after));
    let told = d.told.as_ref().map_or_else(|| "-".to_string(), told_text);
    format!("{} | {} | {}", d.spell(&Pin), change, told)
}

fn op_lines(out: &mut String, label: &str, ops: &[Op]) {
    for op in ops {
        line(out, format!("  {label} {}", op.spell(&Pin)));
    }
}

fn reply_of(done: &[Done]) -> Option<Act> {
    done.iter().find_map(|d| match (&d.op, d.note) {
        (Op::Say { act, .. }, Note::Done) => Some(*act),
        _ => None,
    })
}

/// A record of a decision, whole, and whether its replay gives the operations back.
fn recorded(out: &mut String, s: &Situation, ops: &[Op], phase: RecordPhase) {
    let text = record_phase(s, &Pin, ops, phase);
    let replay = match replay_record_phase(&text) {
        Some(again) => (again == ops).to_string(),
        None => "none".to_string(),
    };
    let cause = if replay != "none" { String::new() } else if s.reading.heard_by as usize != s.earshot.len() { " heard_by!=earshot".to_string() } else { " other".to_string() };
    let key = format!("{replay} {}{cause}", if matches!(phase, RecordPhase::Decide) { "decide" } else { "react" });
    TALLY.with(|t| *t.borrow_mut().entry(key).or_insert(0) += 1);
    out.push_str(&text);
    line(out, format!("  replay {replay}"));
}

thread_local! {
    /// How the replay of every record of the running test came out, by result, phase and cause.
    static TALLY: std::cell::RefCell<std::collections::BTreeMap<String, u32>> = const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

/// The tally of the replays so far, as lines of the golden; empties it.
fn tally(out: &mut String) {
    for (k, n) in TALLY.with(|t| std::mem::take(&mut *t.borrow_mut())) {
        line(out, format!("replay tally {k}: {n}"));
    }
}

/// The fixed facts a moment needs, carried by the caller.
fn moment<'a>(now: GameTime, seed: u64, place: u32, mood: Tension, tension: &'a mut [Tension], near: &'a [(PersonId, u32)], deal: Option<Deal>) -> Moment<'a> {
    Moment { now, seed, mood, place: PlaceId(place), tension, near, deal }
}

/// Writes one exchange: the move, its outcome, every operation carried out, every record, and the hashes after.
fn describe(out: &mut String, ex: &Exchange, soc: &Society) {
    let m = &ex.mv;
    line(out, format!("  move {} {:?} {}>{} topic {}", m.act.name(), m.tone, m.actor.0, m.target.0, spell(m.topic.as_ref().map(|c| *c.view()))));
    line(out, format!("  outcome {:?} ended {} earshot [{}] weight {}/{} honest {} specificity {} heard_by {}", ex.outcome, ex.ended, ids(&ex.earshot), ex.weight.power, ex.weight.resistance, ex.reading.honest, ex.reading.specificity, ex.reading.heard_by));
    let reply = ex.reply().map_or_else(|| "-".to_string(), |(a, t, f)| format!("{} {t:?} {}", a.name(), spell(f.map(|c| *c.view()))));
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
fn topic_of(variant: u32, held: Frame, fresh: Frame, other: PersonId) -> Option<Frame> {
    match variant {
        0 => None,
        1 => Some(fresh),
        2 => held.doer().map(|a| feels(a, Feeling::from_code(1), held.done_to().unwrap_or(other))),
        3 => held.doer().map(|a| asks_feeling(a, held.done_to().unwrap_or(other))),
        4 => Some(held.mode(Mode::Not)),
        5 => Some(held),
        6 => Some(held.patient(Ref::Person(other))),
        7 => Some(held.patient(Ref::Someone).thing(Thing::None)),
        _ => Some(held.mode(Mode::Asks(Role::Agent))),
    }
}

/// What the world drives: `calls` calls on `soc`, each an exchange, with a fresh deed now and then.
fn drive(soc: &mut Society, seed: u64, people: u32, calls: u32, out: &mut String) {
    let mut tension = vec![Tension::ZERO; people as usize];
    let mut talk = Talk::new();
    let mut rules = Both;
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
        let verb = Verb::ALL_DEEDS[s(4, Verb::ALL_DEEDS.len() as u32) as usize];
        let fresh = deed(verb, actor, Ref::Person(victim), thing_for(verb, s(5, 9)), PlaceId(1 + s(6, 4)), day);
        if call % 4 == 0 {
            soc.minds.learn(actor, seen(fresh, now));
            soc.minds.learn(who(7), seen(fresh, now));
            soc.town.add(fresh, 10 + s(8, 40) as i8);
        }
        if call % 4 == 1 {
            soc.minds.learn(target, told_belief(fresh, actor, now, 40 + s(9, 50) as u8));
        }
        let held_list = soc.minds.beliefs(target);
        let held = if held_list.is_empty() { fresh } else { held_list[s(10, held_list.len() as u32) as usize].claim };
        let act = Act::ALL[(call as usize * 5 + seed as usize * 7) % Act::ALL.len()];
        let topic = topic_of(s(11, 9), held, fresh, who(12));
        let near: Vec<(PersonId, u32)> = (0..people).map(p).filter(|q| *q != actor && *q != target).filter(|_| s(13, 3) != 0).map(|q| (q, 1 + pick(seed, 5000 + u64::from(call), u64::from(q.0), 10))).collect();
        let deal = (act == Act::Offer).then_some(Deal { seller: actor, buyer: target, item: Item::Bread, count: 1, coins: 2 + s(14, 5) });
        let mv = Move { actor, target, act, tone: TONES[s(15, 4) as usize], topic: topic.as_ref().map(know::claim::Claim::from_frame) };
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

trait DeedVerbs {
    const ALL_DEEDS: [Verb; 6];
}

impl DeedVerbs for Verb {
    const ALL_DEEDS: [Verb; 6] = [Verb::Attack, Verb::Steal, Verb::Rescue, Verb::Give, Verb::BreakPromise, Verb::Insult];
}

fn scenario(seed: u64) {
    let mut out = String::new();
    let mut soc = society(seed, PEOPLE);
    soc.minds.adjust(p(0), p(1), 30, 40, 30);
    soc.minds.adjust(p(1), p(0), 30, 20, 10);
    soc.minds.adjust(p(2), p(3), 20, -40, -30);
    drive(&mut soc, seed, PEOPLE, DAYS, &mut out);
    check(&format!("overmind-pin-scenario-{seed}"), &out);
}

#[test]
fn the_scenario_of_the_first_seed() {
    scenario(SEEDS[0]);
}

#[test]
fn the_scenario_of_the_second_seed() {
    scenario(SEEDS[1]);
}

#[test]
fn the_scenario_of_the_third_seed() {
    scenario(SEEDS[2]);
}

/// Every act against every kind of topic, with the outcome and the tone turning, decided, applied and reacted to.
#[test]
fn every_act_against_every_topic() {
    let mut out = String::new();
    let seed = 7;
    let now = GameTime(12 * GameTime::DAY + 12 * GameTime::HOUR);
    let (a, v) = (p(2), Ref::Person(p(3)));
    let held = deed(Verb::Steal, a, v, Thing::Coins(5), PlaceId(2), 11);
    let fresh = deed(Verb::Attack, p(4), Ref::Person(p(5)), Thing::None, PlaceId(1), 12);
    let mut base = society(seed, PEOPLE);
    base.minds.learn(p(1), seen(held, now));
    base.minds.learn(p(1), told_belief(fresh, p(4), now, 60));
    base.minds.learn(p(0), told_belief(held, p(2), now, 55));
    base.minds.adjust(p(1), p(0), 20, 25, 15);
    base.town.add(held, 40);
    base.town.add(fresh, 15);
    let mut i = 0u32;
    for act in Act::ALL {
        for variant in 0..9u32 {
            let mut body = String::new();
            let outcome = OUTCOMES[(i % 4) as usize];
            let tone = TONES[((i / 4) % 4) as usize];
            let topic = topic_of(variant, held, fresh, p(5));
            let mv = Move { actor: p(0), target: p(1), act, tone, topic: topic.as_ref().map(know::claim::Claim::from_frame) };
            let weight = Weight { power: 10 + (i % 7) as u16, resistance: 5 };
            let mut soc = base.clone();
            let mut tension = vec![Tension::ZERO; PEOPLE as usize];
            let deal = (act == Act::Offer).then_some(Deal { seller: p(0), buyer: p(1), item: Item::Bread, count: 1, coins: 3 });
            let near = [(p(4), 2u32)];
            let m = moment(now, seed, 2, Tension::ZERO, &mut tension, &near, deal);
            m.tension[1] = Tension { anxiety: Unit::from_percent((i % 5 * 10) as u8), irritability: Unit::from_percent((i % 3 * 15) as u8), suspicion: Unit::from_percent((i % 7 * 8) as u8) };
            let s = soc.situation(p(1), mv.clone(), read(&mv, variant == 4, 0), weight, outcome, &m);
            let mut rules = Both;
            let ops = Policy::decide(&mut rules, &s);
            recorded(&mut body, &s, &ops, RecordPhase::Decide);
            let done = {
                let mut book = soc.book(m.tension);
                apply(&ops, &s, &mut book, now)
            };
            for d in &done {
                line(&mut body, format!("  done {}", done_text(d)));
            }
            let reply = reply_of(&done);
            let mut own = soc.situation(p(0), mv.clone(), read(&mv, variant == 4, 0), weight, outcome, &m);
            own.overheard = false;
            let react = Policy::react(&mut rules, &own, reply);
            recorded(&mut body, &own, &react, RecordPhase::React(reply));
            let done_own = {
                let mut book = soc.book(m.tension);
                apply(&react, &own, &mut book, now)
            };
            for d in &done_own {
                line(&mut body, format!("  own {}", done_text(d)));
            }
            line(&mut body, format!("  hash society {:016x} town {:016x}", soc.hash(), soc.town.hash()));
            let tail = format!("society {:016x} town {:016x}", soc.hash(), soc.town.hash());
            flush(&mut out, &format!("act {} variant {variant} outcome {outcome:?} tone {tone:?}", act.name()), &body, i < 9, &tail);
            i += 1;
        }
    }
    tally(&mut out);
    check("overmind-pin-matrix", &out);
}

/// The worlds of `genesis`: what `from_world` made, the deeds of `past`, and exchanges on it.
#[test]
fn the_societies_of_generated_worlds() {
    let mut out = String::new();
    for seed in SEEDS {
        let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
        let now = GameTime(40 * GameTime::DAY + 12 * GameTime::HOUR);
        let player = persona(seed, 99);
        let mut soc = Society::from_world(&world, player, now);
        let n = soc.people.len() as u32;
        line(&mut out, format!("world seed {seed} people {n} world {:016x}", world.hash()));
        line(&mut out, format!("from_world society {:016x} minds {:016x} town {:016x} rumours {}", soc.hash(), soc.minds.hash(), soc.town.hash(), soc.town.rumours().len()));
        for i in 0..n {
            line(&mut out, format!("  person {i} holds {} coins {} health {} trade {}", soc.minds.beliefs(p(i)).len(), soc.goods[i as usize].coins, soc.health[i as usize], soc.trades.get(i as usize).map_or("-", |t| t.as_str())));
        }
        for r in soc.town.rumours() {
            line(&mut out, format!("  rumour {} {}", r.strength, r.claim.view().spell()));
        }
        let roots: Vec<Roots> = world.people.iter().map(|q| Roots { home: q.home, work: q.work }).collect();
        let mut minds = know::Minds::new(roots.len());
        for d in past(&roots, &mut minds, seed, now) {
            line(&mut out, format!("  past {} at {},{}", know::claim::Claim::of(d.claim()).spell_view(), d.at.x, d.at.y));
        }
        line(&mut out, format!("past minds {:016x}", minds.hash()));
        for i in 0..n.min(8) {
            for j in 0..n.min(8) {
                if i != j {
                    let (r, met) = soc.standing(p(i), p(j));
                    line(&mut out, format!("  standing {i}>{j} {}/{}/{} met {met} view {}", r.familiarity, r.liking, r.trust, soc.town.view(p(j))));
                }
            }
        }
        drive(&mut soc, seed, n, 24, &mut out);
    }
    check("overmind-pin-world", &out);
}

/// Overheard moves at the edge of earshot, and the reach of a voice.
#[test]
fn moves_overheard_at_the_edge_of_earshot() {
    let mut out = String::new();
    for senses in [2u8, 5, 9] {
        for steps in 0..=11u32 {
            let reaches: String = (0..4u64).map(|salt| if hears(5, p(3), steps, senses, salt) { 'y' } else { 'n' }).collect();
            line(&mut out, format!("hears senses {senses} steps {steps} {reaches}"));
        }
    }
    let now = GameTime(9 * GameTime::DAY + 12 * GameTime::HOUR);
    let (a, v) = (p(0), Ref::Person(p(1)));
    let whole = deed(Verb::Steal, a, v, Thing::Coins(6), PlaceId(2), 8);
    let mut soc = society(3, PEOPLE);
    soc.minds.learn(p(0), seen(whole, now));
    for steps in 0..=10u32 {
        for senses_of in [p(2), p(3)] {
            let caught = group_catch(&soc, &whole, senses_of, steps, now, 5, steps as u64);
            line(&mut out, format!("group_catch who {} steps {steps} {}", senses_of.0, spell(caught)));
        }
    }
    let near = [(p(2), 1u32), (p(3), 3), (p(4), 6), (p(5), 9)];
    for seed in SEEDS {
        for round in 0..10u32 {
            let mut soc = society(seed, PEOPLE);
            soc.minds.learn(p(0), seen(whole, now));
            let mut tension = vec![Tension::ZERO; PEOPLE as usize];
            let mut talk = Talk::new();
            let mv = Move { actor: p(0), target: p(1), act: if round % 2 == 0 { Act::Tell } else { Act::Gossip }, tone: Tone::Plain, topic: Some(know::claim::Claim::from_frame(&whole)) };
            let mut m = moment(GameTime(now.0 + u64::from(round) * 17), seed * 100 + u64::from(round), 2, Tension::ZERO, &mut tension, &near, None);
            let mut body = String::new();
            match soc.exchange(&mut Both, &mut talk, mv, &mut m) {
                Some(ex) => {
                    for (who, _) in &ex.heard {
                        let heard = ex.log.iter().find(|(s, _)| s.me == *who && s.overheard).and_then(|(s, _)| s.heard.clone());
                        line(&mut body, format!("  overheard by {} {}", who.0, spell(heard.map(|c| *c.view()))));
                    }
                    describe(&mut body, &ex, &soc);
                }
                None => line(&mut body, "  none".to_string()),
            }
            let tail = format!("society {:016x} town {:016x}", soc.hash(), soc.town.hash());
            flush(&mut out, &format!("edge seed {seed} round {round}"), &body, round == 0, &tail);
        }
    }
    tally(&mut out);
    check("overmind-pin-edge", &out);
}

#[test]
fn the_group_functions() {
    let mut out = String::new();
    let half = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: half, discipline: half, sociability: half, warmth: half, neuroticism: half } };
    let day = 4;
    let claim = |actor: Ref, thing: Thing| deed(Verb::Steal, p(0), actor, thing, PlaceId(2), day);
    let now = GameTime(day as u64 * GameTime::DAY);
    let account = AccountId(11);
    let original = claim(Ref::Person(p(2)), Thing::Coins(8));
    let vague = claim(Ref::Someone, Thing::None);
    let blurred = claim(Ref::Person(p(2)), Thing::None);
    let rival = claim(Ref::Person(p(3)), Thing::Coins(8));

    let mut soc = Society::new(vec![persona; 4]);
    soc.minds.absorb_account(p(0), seen(original, now), account, SourceId(7));
    soc.minds.learn(p(1), seen(rival, now));
    for (label, from, to, orig, heard) in [
        ("held with account", p(0), p(1), original, original),
        ("same again", p(0), p(1), original, original),
        ("blurred", p(0), p(2), original, blurred),
        ("not held", p(2), p(1), original, original),
        ("to self", p(0), p(0), original, original),
        ("out of range", p(0), p(9), original, original),
        ("does not fit", p(0), p(3), original, rival),
    ] {
        let r = group_hear(&mut soc, from, to, orig, heard, now);
        line(&mut out, format!("group_hear {label}: {}", r.as_ref().map_or_else(|| "none".to_string(), told_text)));
        line(&mut out, format!("  minds {:016x} account of 1 {:?} of 2 {:?}", soc.minds.hash(), soc.minds.account_of(p(1), &original), soc.minds.account_of(p(2), &original)));
    }
    // Corroboration: one witness repeated, then an independent one.
    let mut soc = Society::new(vec![persona; 4]);
    let account = AccountId(18);
    soc.minds.absorb_account(p(0), seen(original, now), account, SourceId(20));
    soc.minds.absorb_account(p(3), seen(original, now), account, SourceId(21));
    let confidence = |soc: &Society| soc.minds.holds_account(p(2), &original, account).map(|b| b.confidence.0);
    for (label, from, to) in [("first to relay", p(0), p(1)), ("first to listener", p(0), p(2)), ("relay repeats", p(1), p(2)), ("other witness", p(3), p(2))] {
        let r = group_hear(&mut soc, from, to, original, original, GameTime(now.0 + u64::from(from.0)));
        line(&mut out, format!("corroborate {label}: {} confidence {:?}", r.as_ref().map_or_else(|| "none".to_string(), told_text), confidence(&soc)));
    }
    // Correction, with an account and without.
    let mut soc = Society::new(vec![persona; 4]);
    let account = AccountId(12);
    soc.minds.absorb_account(p(1), seen(original, now), account, SourceId(8));
    soc.minds.learn(p(2), seen(original, now));
    soc.minds.learn(p(3), told_belief(original, p(1), now, 70));
    let not_a_deed = feels(p(0), Feeling::from_code(1), p(1));
    let undated = Frame::new(Verb::Steal).agent(Ref::Person(p(0))).patient(Ref::Someone);
    for (label, listener, report, acct) in [
        ("vague with account", p(1), vague, Some(account)),
        ("vague without listener", p(2), vague, Some(account)),
        ("vague without account", p(2), vague, None),
        ("vague told only", p(3), vague, None),
        ("rival", p(1), rival, Some(account)),
        ("rival without account", p(2), rival, None),
        ("same", p(1), original, Some(account)),
        ("negated", p(1), vague.mode(Mode::Not), Some(account)),
        ("not a deed", p(1), not_a_deed, Some(account)),
        ("undated without account", p(2), undated, None),
        ("no such listener", p(9), vague, Some(account)),
        ("other verb", p(1), deed(Verb::Attack, p(0), Ref::Someone, Thing::None, PlaceId(2), day), Some(account)),
    ] {
        line(&mut out, format!("group_correction {label}: {}", spell(group_correction(&soc, listener, report, acct))));
    }
    check("overmind-pin-group", &out);
}

#[test]
fn the_town_the_hunt_the_thanks_and_what_is_done_alone() {
    let mut out = String::new();
    // Town: gather from minds, add, view.
    let now = GameTime(5 * GameTime::DAY);
    let mut soc = society(4, PEOPLE);
    let bad = deed(Verb::Attack, p(2), Ref::Person(p(3)), Thing::None, PlaceId(1), 3);
    let good = deed(Verb::Rescue, p(2), Ref::Person(p(4)), Thing::None, PlaceId(1), 4);
    let private = deed(Verb::Steal, p(5), Ref::Person(p(0)), Thing::Coins(2), PlaceId(3), 4);
    for (who, f) in [(0, bad), (1, bad), (3, bad), (1, good), (4, good), (5, private)] {
        soc.minds.learn(p(who), seen(f, now));
    }
    let mut town = Town::gather(&soc.minds, PEOPLE as usize);
    line(&mut out, format!("gather rumours {} hash {:016x}", town.rumours().len(), town.hash()));
    for r in town.rumours() {
        line(&mut out, format!("  rumour {} {}", r.strength, r.claim.view().spell()));
    }
    for (label, f, by) in [("raise bad", bad, 30i8), ("raise bad past the top", bad, 100), ("lower good", good, -20), ("lower good to nothing", good, -100), ("add private", private, 12), ("lower unknown", deed(Verb::Insult, p(1), Ref::Person(p(0)), Thing::None, PlaceId(1), 1), -5), ("add new", deed(Verb::Insult, p(1), Ref::Person(p(0)), Thing::None, PlaceId(1), 1), 25)] {
        let strength = town.add(f, by);
        line(&mut out, format!("add {label} -> {strength} strength {} hash {:016x}", town.strength(&f), town.hash()));
    }
    for i in 0..PEOPLE {
        line(&mut out, format!("view {i} {}", town.view(p(i))));
    }
    line(&mut out, format!("known_false bad {} private {}", soc.known_false(&bad), soc.known_false(&private)));
    let temper = |openness: u8| Temperament { openness: Unit::from_percent(openness), discipline: Unit::HALF, sociability: Unit::HALF, warmth: Unit::HALF, neuroticism: Unit::HALF };
    for (view, open) in [(-50i8, 0u8), (-20, 50), (0, 50), (30, 100), (50, 20)] {
        let r = impression(view, &temper(open));
        line(&mut out, format!("impression view {view} open {open} {}/{}/{}", r.familiarity, r.liking, r.trust));
    }

    // The hunt.
    for beast in [Beast::Boar, Beast::Squirrel] {
        for body in [1u8, 5, 10] {
            for (attack, guard) in [(0u8, 0u8), (3, 2), (6, 5)] {
                let mut tally = [0u32; 3];
                let mut wounds = Vec::new();
                for salt in 0..40u64 {
                    match strike(beast, body, attack, guard, 7, salt) {
                        Blow::Killed => tally[0] += 1,
                        Blow::Fled => tally[1] += 1,
                        Blow::Wounded(h) => {
                            tally[2] += 1;
                            wounds.push(h.to_string());
                        }
                    }
                }
                line(&mut out, format!("strike {} body {body} attack {attack} guard {guard} killed {} fled {} wounded {} [{}]", beast.name(), tally[0], tally[1], tally[2], wounds.join(",")));
            }
        }
    }
    for beast in [Beast::Boar, Beast::Squirrel] {
        for blow in [Blow::Killed, Blow::Fled, Blow::Wounded(9)] {
            let ops = blow.ops(p(0), beast);
            line(&mut out, format!("blow {blow:?} {}", beast.name()));
            op_lines(&mut out, "op", &ops);
        }
    }

    // Thanks.
    for to_me in [true, false] {
        line(&mut out, format!("thanks to_me {to_me}"));
        op_lines(&mut out, "op", &thanks(p(1), p(2), good, to_me));
    }

    // What a person decides alone.
    let mut soc = society(5, PEOPLE);
    soc.minds.learn(p(1), seen(bad, now));
    let mut tension = vec![Tension { anxiety: Unit::from_percent(60), irritability: Unit::from_percent(30), suspicion: Unit::from_percent(20) }; PEOPLE as usize];
    let ops = [
        Op::Use { who: p(1), item: Item::Bread },
        Op::Use { who: p(1), item: Item::Knife },
        Op::Practise { who: p(1), skill: Skill::Speak },
        Op::Pay { from: p(1), to: p(2), n: 4 },
        Op::Pay { from: p(1), to: p(2), n: 4000 },
        Op::Give { from: p(1), to: p(2), item: Item::Bread, n: 1 },
        Op::Give { from: p(1), to: p(2), item: Item::Hide, n: 3 },
        Op::Take { who: p(1), item: Item::Meat, n: 4 },
        Op::Store { from: p(1), item: Item::Meat, n: 2 },
        Op::Wound { who: p(1), by: 12 },
        Op::believe(p(1), &Claim::from_frame(&bad), -15),
        Op::Relate { from: p(1), to: p(2), bond: Bond::Trust, by: 40 },
        Op::Tense { who: p(1), strand: Strand::Anxiety, by: -9 },
        Op::rumour(&Claim::from_frame(&bad), 8),
        Op::remember(p(1), &Claim::from_frame(&good)),
        Op::tell(p(1), p(2), &Claim::from_frame(&bad)),
        Op::tell(p(1), p(2), &Claim::from_frame(&private)),
        Op::End,
    ];
    let near = [];
    let mut m = moment(now, 3, 1, Tension::ZERO, &mut tension, &near, None);
    let done = soc.alone(p(1), &ops, &mut m);
    for d in &done {
        line(&mut out, format!("alone {}", done_text(d)));
    }
    line(&mut out, format!("alone hash society {:016x} town {:016x} coins {} health {}", soc.hash(), soc.town.hash(), soc.goods[1].coins, soc.health[1]));
    check("overmind-pin-small", &out);
}

mod rules_old {
    #![allow(dead_code, unused_imports)]
    use know::fx::FrameForms;

    use know::claim::Claim;
    use overmind::{ask, bid, give_way, Bond, Deal, Op, Policy, Situation, Strand, DISTRUST};
    use kernel::{PersonId, Unit};
    use know::contradicts;
    use talk::{Act, Outcome, Tone};
    use world::social::{deed, feels};
    use know::fx::Belief;
    use world::{About, Evidence, Feeling, Frame, Ref, Relation, Skill, Thing, Verb};

    /// The hand-written policy.
    #[derive(Clone, Copy, Default, Debug)]
    pub struct RulesOld;

    impl Policy for RulesOld {
        fn decide(&mut self, s: &Situation) -> Vec<Op> {
            if s.overheard {
                return overhear(s);
            }
            let mut ops = Vec::new();
            meet(s, &mut ops);
            if kept_waiting(s) {
                ops.push(say(Act::Refuse, Tone::Firm, None));
                ops.push(rel(s, Bond::Liking, -2));
                return ops;
            }
            match s.mv.act {
                Act::Greet | Act::Introduce => greet(s, &mut ops),
                Act::TakeLeave | Act::Dismiss => {
                    ops.push(say(Act::TakeLeave, tone(s), None));
                    ops.push(Op::End);
                }
                // Asking what is new costs nothing to answer; only a suspicious mind keeps it back.
                Act::Ask if s.mv.topic.is_none() => answer(s, won(s.outcome) || pct(s.tension.suspicion) < 40, &mut ops),
                // A question that only holds is still answered by a mind that is not suspicious.
                Act::Ask => answer(s, won(s.outcome) || (s.outcome == Outcome::Holds && pct(s.tension.suspicion) < 40), &mut ops),
                Act::Tell | Act::Gossip | Act::Warn | Act::Confirm | Act::Vouch => hear(s, &mut ops),
                Act::Praise | Act::Tease | Act::Insult | Act::Apologise | Act::Console => regard(s, &mut ops),
                Act::Insist | Act::Threaten => press(s, &mut ops),
                Act::Offer if s.deal.is_some() => trade(s, s.deal.unwrap(), &mut ops),
                _ => ops.push(say(Act::DontKnow, tone(s), None)),
            }
            // Holding out against a move trains a person's grit.
            let contact = matches!(s.mv.act, Act::Greet | Act::Introduce | Act::TakeLeave);
            if matches!(s.outcome, Outcome::Holds | Outcome::Hardens) && s.deal.is_none() && !contact {
                ops.push(Op::Practise { who: s.me, skill: Skill::Grit });
            }
            ops
        }
    }

    /// The reason "kept waiting" (packet LIVE): the speaker let me stand past my ease, I do not
    /// like them well, and the move is not a greeting, a farewell, an apology or a bargain. I
    /// will not take it up.
    fn kept_waiting(s: &Situation) -> bool {
        s.kept && s.deal.is_none() && s.toward.liking < 30
            && !matches!(s.mv.act, Act::Greet | Act::Introduce | Act::TakeLeave | Act::Dismiss | Act::Apologise)
    }

    /// A percentage of a unit, 0 to 100.
    fn pct(u: Unit) -> i32 {
        u.0 as i32 * 100 / 65535
    }

    fn won(o: Outcome) -> bool {
        matches!(o, Outcome::Yields | Outcome::Partly)
    }

    fn say(act: Act, tone: Tone, topic: Option<Frame>) -> Op {
        Op::say(act, tone, topic.as_ref().map(Claim::from_frame).as_ref())
    }

    fn rel(s: &Situation, bond: Bond, by: i32) -> Op {
        Op::Relate { from: s.me, to: s.mv.actor, bond, by: by.clamp(-20, 20) as i8 }
    }

    fn tense(s: &Situation, strand: Strand, by: i32) -> Op {
        Op::Tense { who: s.me, strand, by: by.clamp(-15, 15) as i8 }
    }

    /// How I sound: firm when irritable or cold toward the speaker, warm when fond, plain otherwise.
    fn tone(s: &Situation) -> Tone {
        if pct(s.tension.irritability) >= 45 || s.toward.liking <= -20 {
            Tone::Firm
        } else if s.toward.liking >= 20 || (s.met && pct(s.temperament.warmth) >= 65) {
            Tone::Warm
        } else {
            Tone::Plain
        }
    }

    /// Every exchange makes the speaker a little more familiar. A stranger is
    /// first met with the town's view of them, as my temperament takes it.
    fn meet(s: &Situation, ops: &mut Vec<Op>) {
        if !s.met {
            if s.toward.liking != 0 {
                ops.push(rel(s, Bond::Liking, s.toward.liking as i32));
            }
            if s.toward.trust != 0 {
                ops.push(rel(s, Bond::Trust, s.toward.trust as i32));
            }
        }
        ops.push(rel(s, Bond::Familiarity, 3));
    }

    fn greet(s: &Situation, ops: &mut Vec<Op>) {
        ops.push(say(Act::Greet, tone(s), None));
        if !s.met && pct(s.tension.suspicion) >= 35 {
            ops.push(tense(s, Strand::Suspicion, 2));
        }
    }

    /// The feeling a relation shows, if it shows one.
    fn feeling(r: Relation) -> Option<Feeling> {
        if r.liking >= 25 {
            Some(Feeling::Liking)
        } else if r.liking <= -25 || r.trust <= -25 {
            Some(Feeling::Contempt)
        } else if r.trust >= 25 {
            Some(Feeling::Trust)
        } else {
            None
        }
    }

    /// I pass a frame on to the speaker and say so.
    fn reveal(s: &Situation, act: Act, claim: Frame, ops: &mut Vec<Op>) {
        ops.push(say(act, tone(s), Some(claim)));
        ops.push(Op::tell(s.me, s.mv.actor, &Claim::from_frame(&claim)));
    }

    /// True for a harmful deed done by `me`.
    fn own_wrong(me: PersonId, c: &Frame) -> bool {
        c.doer() == Some(me) && c.is_deed() && c.wrong()
    }

    /// True when what I hold says what was asked, with as much detail or more.
    fn says(held: &Frame, asked: &Frame) -> bool {
        held == asked || held.covers(asked)
    }

    /// What I hold, as the frames of the old rules read it.
    fn bears(s: &Situation) -> Vec<Belief> {
        s.bears.iter().map(Belief::from).collect()
    }

    /// The strongest deed I know of that the person did or underwent.
    fn deed_about(s: &Situation, p: PersonId) -> Option<Frame> {
        bears(s).iter().map(|b| b.claim).find(|c| c.is_deed() && c.involves(p))
    }

    /// A question: what is new, how I feel about someone, or whether a claim is true.
    fn answer(s: &Situation, willing: bool, ops: &mut Vec<Op>) {
        if !willing {
            let edgy = pct(s.tension.irritability).max(pct(s.tension.suspicion)) >= 35;
            let hard = s.outcome == Outcome::Hardens && edgy;
            ops.push(say(if hard { Act::Refuse } else { Act::DontKnow }, if hard { Tone::Firm } else { tone(s) }, None));
            if hard {
                ops.push(tense(s, Strand::Suspicion, 3));
            }
            return;
        }
        match topic_of(s) {
            // Nobody offers up their own wrongs as news.
            None => match bears(s).iter().find(|b| !own_wrong(s.me, &b.claim)) {
                Some(b) => reveal(s, Act::Tell, b.claim, ops),
                None => ops.push(say(Act::DontKnow, tone(s), None)),
            },
            Some(c) if c.verb == Verb::Feel && c.doer() == Some(s.me) => {
                let Some((p, r)) = s.about else { return };
                let felt = if r.familiarity > 0 { feeling(r) } else { None };
                let deed = deed_about(s, p);
                match felt {
                    Some(f) => reveal(s, Act::Tell, feels(s.me, f, p), ops),
                    None if deed.is_none() => ops.push(say(Act::DontKnow, tone(s), None)),
                    None => {}
                }
                // Fully won over, or with no feeling to give, I add what I know they did.
                if let Some(d) = deed.filter(|_| felt.is_none() || s.outcome == Outcome::Yields) {
                    reveal(s, Act::Gossip, d, ops);
                }
            }
            Some(c) => {
                if bears(s).iter().any(|b| says(&b.claim, &c)) {
                    reveal(s, Act::Confirm, c, ops);
                } else if let Some(b) = bears(s).iter().find(|b| contradicts(&b.claim, &c)) {
                    ops.push(say(Act::Deny, tone(s), Some(b.claim)));
                    ops.push(Op::tell(s.me, s.mv.actor, &Claim::from_frame(&b.claim)));
                } else {
                    ops.push(say(Act::DontKnow, tone(s), None));
                }
            }
        }
    }

    fn topic_of(s: &Situation) -> Option<Frame> {
        s.mv.topic.as_ref().map(|c| *c.view())
    }

    fn place_day(s: &Situation, c: &Frame) -> (kernel::PlaceId, u32) {
        (c.spot().unwrap_or(s.place), s.today)
    }

    /// The speaker tells me something. What I saw wins over what I am told.
    fn hear(s: &Situation, ops: &mut Vec<Op>) {
        let Some(c) = topic_of(s) else {
            ops.push(say(Act::DontKnow, tone(s), None));
            return;
        };
        // A boar seen alive belies a claimed kill only when the kill did not happen:
        // the morning's sighting does not refute a true kill made that afternoon.
        let shown_false = |b: &Belief| contradicts(&b.claim, &c) || (!s.reading.honest && b.claim.belies(&c));
        if let Some(seen) = bears(s).iter().find(|b| shown_false(b) && b.evidence >= Evidence::Witnessed) {
            let (place, day) = place_day(s, &c);
            ops.push(say(Act::Deny, Tone::Firm, Some(seen.claim)));
            ops.push(rel(s, Bond::Trust, -15));
            ops.push(rel(s, Bond::Liking, -5));
            ops.push(Op::remember(s.me, &Claim::from_frame(&deed(Verb::Lie, s.mv.actor, Ref::Person(s.me), Thing::None, place, day))));
            ops.push(Op::tell(s.me, s.mv.actor, &Claim::from_frame(&seen.claim)));
            return;
        }
        let knew = bears(s).iter().any(|b| says(&b.claim, &c));
        match s.outcome {
            Outcome::Yields => {
                ops.push(Op::tell(s.mv.actor, s.me, &Claim::from_frame(&c)));
                ops.push(Op::believe(s.me, &Claim::from_frame(&c), 10 + lean(s)));
                ops.push(Op::rumour(&Claim::from_frame(&c), 6 + s.rank as i8 / 20));
                ops.push(rel(s, Bond::Trust, 3));
                if !knew {
                    judge(s, c, ops);
                }
                ops.push(say(if knew { Act::Confirm } else { Act::Thank }, tone(s), if knew { Some(c) } else { None }));
            }
            Outcome::Partly => {
                ops.push(Op::tell(s.mv.actor, s.me, &Claim::from_frame(&c)));
                if lean(s) != 0 {
                    ops.push(Op::believe(s.me, &Claim::from_frame(&c), lean(s)));
                }
                ops.push(Op::rumour(&Claim::from_frame(&c), 3 + s.rank as i8 / 25));
                ops.push(say(Act::Accept, tone(s), None));
            }
            Outcome::Holds => {
                ops.push(Op::tell(s.mv.actor, s.me, &Claim::from_frame(&c)));
                ops.push(Op::believe(s.me, &Claim::from_frame(&c), -20));
                ops.push(say(Act::DontKnow, tone(s), None));
            }
            Outcome::Hardens => {
                ops.push(rel(s, Bond::Trust, -4));
                ops.push(tense(s, Strand::Irritability, 3));
                ops.push(say(Act::Deny, Tone::Firm, None));
            }
        }
        // A word for a stranger counts as much as the voucher stands, and as I trust them.
        if let (Act::Vouch, Some((p, r)), true) = (s.mv.act, s.about, won(s.outcome)) {
            if r.familiarity == 0 && p != s.me && p != s.mv.actor {
                let by = vouch_gain(s.rank, s.toward.trust);
                ops.push(Op::Relate { from: s.me, to: p, bond: Bond::Trust, by });
                ops.push(Op::Relate { from: s.me, to: p, bond: Bond::Liking, by: 2 });
            }
        }
        if s.mv.act == Act::Warn && won(s.outcome) {
            ops.push(tense(s, Strand::Anxiety, 5));
        }
    }

    fn vouch_gain(rank: u8, trust_in_voucher: i8) -> i8 {
        ((2 + rank as i32 / 10) * (50 + trust_in_voucher.max(0) as i32) / 100).clamp(1, 20) as i8
    }

    /// How far the speaker's standing moves belief: from -10 for the lowest to +10 for the highest.
    fn lean(s: &Situation) -> i8 {
        ((s.rank as i32 - 50) / 5) as i8
    }

    /// A deed the town comes to know of someone else shifts my trust in them: worse
    /// for a wrong, better for a kindness, more when a high-standing teller says it.
    fn judge(s: &Situation, c: Frame, ops: &mut Vec<Op>) {
        if let (true, Some(who)) = (c.is_deed(), c.doer()) {
            if who != s.me && who != s.mv.actor {
                let weight = c.gravity() as i32 * (100 + s.rank as i32) / 100;
                let by = if c.wrong() { -weight * 2 } else { weight };
                ops.push(Op::Relate { from: s.me, to: who, bond: Bond::Trust, by: by.clamp(-20, 20) as i8 });
            }
        }
    }

    /// Praise, teasing, insult, apology or comfort.
    fn regard(s: &Situation, ops: &mut Vec<Op>) {
        let warmth = pct(s.temperament.warmth);
        let w = won(s.outcome);
        match s.mv.act {
            Act::Praise if w => {
                ops.push(rel(s, Bond::Liking, 2 + warmth / 10));
                ops.push(tense(s, Strand::Anxiety, -3));
                ops.push(say(Act::Thank, tone(s), None));
            }
            Act::Praise if s.outcome == Outcome::Holds => {
                ops.push(rel(s, Bond::Liking, 1));
                ops.push(say(Act::Thank, Tone::Plain, None));
            }
            Act::Praise => {
                ops.push(rel(s, Bond::Trust, -5));
                ops.push(tense(s, Strand::Suspicion, 4));
                ops.push(say(Act::Dismiss, Tone::Firm, None));
            }
            Act::Tease if w => {
                ops.push(rel(s, Bond::Liking, 3));
                ops.push(say(Act::Tease, Tone::Warm, None));
            }
            Act::Tease => {
                ops.push(rel(s, Bond::Liking, -3));
                ops.push(tense(s, Strand::Irritability, 5));
                ops.push(say(Act::Dismiss, Tone::Firm, None));
            }
            Act::Insult => insulted(s, ops),
            Act::Apologise if w => {
                ops.push(rel(s, Bond::Liking, 4));
                ops.push(tense(s, Strand::Irritability, -6));
                ops.push(say(Act::Accept, tone(s), None));
            }
            Act::Console if w => {
                ops.push(rel(s, Bond::Liking, 3));
                ops.push(tense(s, Strand::Anxiety, -8));
                ops.push(say(Act::Thank, tone(s), None));
            }
            _ => {
                ops.push(rel(s, Bond::Liking, -1));
                ops.push(say(Act::Refuse, Tone::Firm, None));
            }
        }
    }

    /// An insult is remembered as a deed, said about, and answered in kind by the irritable.
    fn insulted(s: &Situation, ops: &mut Vec<Op>) {
        let insult = deed(Verb::Insult, s.mv.actor, Ref::Person(s.me), Thing::None, s.place, s.today);
        ops.push(rel(s, Bond::Liking, -(8 + (100 - pct(s.temperament.warmth)) / 15)));
        ops.push(tense(s, Strand::Irritability, 8));
        ops.push(Op::remember(s.me, &Claim::from_frame(&insult)));
        if !s.earshot.is_empty() {
            ops.push(Op::rumour(&Claim::from_frame(&insult), 4));
        }
        if s.outcome == Outcome::Hardens || pct(s.tension.irritability) >= 45 {
            ops.push(say(Act::Insult, Tone::Firm, None));
            ops.push(Op::End);
        } else {
            ops.push(say(Act::Dismiss, Tone::Firm, None));
        }
    }

    /// Pressure hardens a tense mind and wears on a calm one.
    fn press(s: &Situation, ops: &mut Vec<Op>) {
        let level = pct(s.tension.level());
        let threat = s.mv.act == Act::Threaten;
        ops.push(tense(s, Strand::Irritability, 4 + level / 10 + if threat { 4 } else { 0 }));
        if threat {
            ops.push(tense(s, Strand::Anxiety, 6));
        }
        let hard = s.outcome == Outcome::Hardens || (level >= 45 && s.outcome != Outcome::Yields);
        if hard {
            ops.push(rel(s, Bond::Trust, -8));
            ops.push(rel(s, Bond::Liking, -6));
            ops.push(tense(s, Strand::Suspicion, 5));
            ops.push(say(Act::Refuse, Tone::Firm, None));
            ops.push(Op::End);
            return;
        }
        if !won(s.outcome) {
            ops.push(rel(s, Bond::Liking, -3));
            ops.push(say(Act::Refuse, Tone::Firm, None));
            return;
        }
        ops.push(rel(s, Bond::Trust, -3));
        if threat {
            ops.push(Op::remember(s.me, &Claim::from_frame(&feels(s.me, Feeling::Fear, s.mv.actor))));
        }
        if s.mv.topic.is_some() {
            answer(s, true, ops);
        } else {
            ops.push(say(Act::Accept, Tone::Plain, None));
        }
    }

    /// Someone near overheard the move: they come to know the speaker a little and
    /// take away what they caught of what was said, or what it showed.
    fn overhear(s: &Situation) -> Vec<Op> {
        let mut ops = vec![rel(s, Bond::Familiarity, 1)];
        let (speaker, target) = (s.mv.actor, s.mv.target);
        match (s.mv.act, s.heard.clone()) {
            (Act::Tell | Act::Gossip | Act::Warn | Act::Confirm | Act::Vouch, Some(c)) => {
                ops.push(Op::tell(speaker, s.me, &c));
                if s.toward.trust < 0 {
                    ops.push(Op::believe(s.me, &c, -15));
                }
            }
            (Act::Praise, _) => ops.push(Op::remember(s.me, &Claim::from_frame(&feels(speaker, Feeling::Liking, target)))),
            (Act::Insult | Act::Threaten, _) => {
                ops.push(Op::remember(s.me, &Claim::from_frame(&feels(speaker, Feeling::Contempt, target))));
                ops.push(rel(s, Bond::Liking, -4));
            }
            (Act::Insist, _) => ops.push(rel(s, Bond::Liking, -2)),
            _ => {}
        }
        ops
    }

    /// A bargain put to me. I deal only with someone I trust enough, and at my
    /// price, which a good contest moves the other's way only so far.
    fn trade(s: &Situation, d: Deal, ops: &mut Vec<Op>) {
        let selling = d.seller == s.me;
        let fair = if selling { ask(d.item, d.count, s.stock, s.toward, s.mood) } else { bid(d.item, d.count, s.stock, s.wants, s.toward, s.mood) };
        let Some(fair) = fair else {
            let wary = s.toward.trust <= DISTRUST;
            ops.push(say(Act::Refuse, if wary { Tone::Firm } else { tone(s) }, None));
            if wary {
                ops.push(tense(s, Strand::Suspicion, 2));
            }
            return;
        };
        let (coins, fair, give) = (d.coins as u64, fair as u64, give_way(s.outcome) as u64);
        let fits = if selling { coins * 100 >= fair * give } else { coins * give <= fair * 100 && s.purse as u64 >= coins };
        if !fits {
            ops.push(say(Act::Refuse, tone(s), None));
            if s.outcome == Outcome::Hardens {
                ops.push(rel(s, Bond::Liking, -2));
            }
            return;
        }
        ops.push(Op::Give { from: d.seller, to: d.buyer, item: d.item, n: d.count });
        ops.push(Op::Pay { from: d.buyer, to: d.seller, n: d.coins });
        ops.push(rel(s, Bond::Liking, 1));
        ops.push(say(Act::Accept, tone(s), None));
    }

    /// The speaker's side of an exchange: a move that worked trains the skills it
    /// drew on; a hard answer rattles, a ready one settles.
    pub fn aftermath(s: &Situation, reply: Option<Act>) -> Vec<Op> {
        let mut ops = Vec::new();
        if won(s.outcome) {
            for lever in s.reading.levers.iter().flatten() {
                let skill = if s.reading.honest { lever.skill() } else { Skill::Guile };
                ops.push(Op::Practise { who: s.me, skill });
            }
        }
        // What rattles is the answer: a refusal, an insult, a dismissal, or a hard denial.
        let hard = s.outcome == Outcome::Hardens;
        if matches!(reply, Some(Act::Refuse | Act::Insult | Act::Dismiss)) || (hard && reply == Some(Act::Deny)) {
            let sharp = if reply == Some(Act::Insult) { 6 } else { 3 };
            ops.push(Op::Tense { who: s.me, strand: Strand::Irritability, by: sharp });
            ops.push(Op::Tense { who: s.me, strand: Strand::Anxiety, by: 2 });
        } else if s.outcome == Outcome::Yields {
            ops.push(Op::Tense { who: s.me, strand: Strand::Anxiety, by: -2 });
        }
        ops
    }

}

/// Decides with both policies and fails when they differ; `react` is the shared default.
#[derive(Clone, Copy, Default)]
struct Both;

impl Policy for Both {
    fn decide(&mut self, s: &Situation) -> Vec<Op> {
        let old = Policy::decide(&mut rules_old::RulesOld, s);
        let new = Policy::decide(&mut Rules, s);
        assert_eq!(old, new, "Rules::decide moved on {:?}", s.mv);
        new
    }
}
