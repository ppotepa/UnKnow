//! Pins the present behaviour of `know` before its memory moves onto claims
//! (lingua.md 13.1, step 3S1p). The golden texts are what `know` did on `main`
//! when they were recorded; a step that moves one is wrong. Nothing here reads
//! the clock, a file or the network, and nothing is floating point: every draw
//! is the game's own `kernel::draw_below`, under a tag of this file.
//!
//! Two runs. The scenario: six holders, forty days of calls for each of three
//! seeds (300 calls a seed, every kind of call in turn), then sixty days of
//! fading. The episode run: records, consolidation, fading and the encoding.
use golden::check;
use kernel::{draw_below, stream, AccountId, GameTime, Hash64, PersonId, PlaceId, SourceId, Unit};
use know::claim::build::{deed, feels, incident};
use know::claim::Claim;
use know::episode::{Cue, Episode, Episodes};
use know::{contradicts_claims, reach, Draw, Heard, Held, Learnt, Minds, Onlooker, Told, Witnessed};
use world::social;
use world::{Deed, Evidence, Feeling, Pos, Ref, Thing, Verb};

const HOLDERS: u32 = 6;
const DAYS: u32 = 40;
const FADE_DAYS: u32 = 60;
const CALLS: u32 = 300;
const SEEDS: [u64; 3] = [1, 2, 3];
/// The tag of this file's draws; the callers pass distinct first arguments.
const TAG: u64 = 0x5049_4E31;

fn p(n: u32) -> PersonId {
    PersonId(n)
}

fn line(out: &mut String, text: String) {
    out.push_str(&text);
    out.push('\n');
}

/// A draw below `n` for a call (`a`) and a slot of it (`b`).
fn pick(seed: u64, a: u64, b: u64, n: u32) -> u32 {
    draw_below(seed, stream::TALK, a, b, TAG, n)
}

/// A deed or a feeling or an incident, drawn for one call of one seed.
fn random_deed(seed: u64, call: u32, day: u32) -> Claim {
    let s = |slot: u64, n: u32| pick(seed, 1000 + u64::from(call), slot, n);
    let actor = s(1, HOLDERS);
    let victim = (actor + 1 + s(2, HOLDERS - 1)) % HOLDERS;
    let place = PlaceId(1 + s(3, 4));
    let (a, v) = (p(actor), Ref::Person(p(victim)));
    match s(4, 5) {
        0 => deed(Verb::Attack, a, v, Thing::None, place, day),
        1 => deed(Verb::Steal, a, v, Thing::Coins(1 + s(5, 20) as u16), place, day),
        2 => deed(Verb::Insult, a, v, Thing::None, place, day),
        3 => feels(a, Feeling::from_code(s(5, 4) as u8), p(victim)),
        _ => incident(s(5, u32::from(social::incident::COUNT)) as u8, place, day),
    }
}

/// What the holder holds, its `k`th belief, or none when it holds nothing.
fn held_claim(m: &Minds, who: PersonId, k: u32) -> Option<Claim> {
    let held = m.held_of(who);
    if held.is_empty() {
        None
    } else {
        Some(held[k as usize % held.len()].claim.clone())
    }
}

/// A person other than `a`, chosen by `k`.
fn other_than(a: PersonId, k: u32) -> PersonId {
    p((a.0 + 1 + k % (HOLDERS - 1)) % HOLDERS)
}

/// Claims as their spelling, joined.
fn spells<'a>(claims: impl IntoIterator<Item = &'a Claim>) -> String {
    claims.into_iter().map(|c| c.spell_view()).collect::<Vec<_>>().join(" ; ")
}

fn ids(list: &[PersonId]) -> String {
    list.iter().map(|p| p.0.to_string()).collect::<Vec<_>>().join(",")
}

fn witnessed(w: &Witnessed) -> String {
    let took = w.took.iter().map(|f| f.spell_view()).collect::<Vec<_>>().join(" ; ");
    format!("seen [{}] newly [{}] took [{took}]", ids(&w.seen), ids(&w.newly))
}

fn told(t: &Told) -> String {
    let clash = t.contradicted.as_ref().map_or_else(|| "-".to_string(), |b| b.claim.spell_view());
    format!("{:?} new {} clash {clash}", t.heard, t.new_belief)
}

fn learnt(l: Learnt) -> String {
    match l {
        Learnt::New => "new".to_string(),
        Learnt::Replaced { old } => format!("replaced {}", old.claim.spell_view()),
        Learnt::Merged { old } => format!("merged {}", old.claim.spell_view()),
    }
}

/// The deed a witness saw, as the world holds it.
fn deed_at(c: &Claim) -> Deed {
    Deed::new(c.message().clone(), Pos { x: 0, y: 0 })
}

/// A telling, and what the listener made of it.
fn tell(m: &mut Minds, teller: PersonId, listener: PersonId, c: &Claim, now: GameTime) -> Heard {
    m.tell_held(teller, listener, c, now).heard
}

fn seen(claim: Claim, now: GameTime) -> Held {
    Held { claim, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 }
}

/// The lies of every seed, at the start: one found out by a witness, one by two friends.
fn lies(m: &mut Minds, now: GameTime, out: &mut String) {
    let truth = deed(Verb::Attack, p(1), Ref::Person(p(3)), Thing::None, PlaceId(1), 0);
    let lie = deed(Verb::Attack, p(0), Ref::Person(p(3)), Thing::None, PlaceId(1), 0);
    m.learn_held(p(1), seen(truth.clone(), now));
    line(out, format!("  lie told {:?}", tell(m, p(0), p(2), &lie, now)));
    line(out, format!("  lie refuted by a witness {:?}", tell(m, p(1), p(2), &truth, now)));
    let x = deed(Verb::Steal, p(0), Ref::Person(p(5)), Thing::Coins(5), PlaceId(2), 0);
    let y = deed(Verb::Steal, p(3), Ref::Person(p(5)), Thing::Coins(5), PlaceId(2), 0);
    line(out, format!("  lie to friend {:?}", tell(m, p(0), p(1), &x, now)));
    line(out, format!("  lie to second friend {:?}", tell(m, p(0), p(4), &y, now)));
    line(out, format!("  lie found out by two friends {:?}", tell(m, p(1), p(4), &x, now)));
}

/// One call of the scenario. The kind is the call number mod 10: witnessing at
/// the reach, at the edge and in the dark; a telling; a telling that is
/// reported; a worn telling; corroboration; an account; knowing less; learning.
fn act(m: &mut Minds, seed: u64, call: u32, day: u32, now: GameTime, out: &mut String) {
    let s = |slot: u64, n: u32| pick(seed, 2000 + u64::from(call), slot, n);
    let who = |slot: u64| p(s(slot, HOLDERS));
    let fresh = random_deed(seed, call, day);
    match call % 10 {
        k @ 0..=2 => {
            let dark = k == 2;
            let senses = 1 + s(20, 4) as u8;
            let base = reach(senses, dark, false);
            let steps = match k {
                0 => base,
                1 => base + 1 + s(22, 3),
                _ => base + s(22, 2),
            };
            let ons: Vec<Onlooker> = (0..3).map(|j| Onlooker { who: who(30 + j), steps, senses, busy: s(23 + j, 4) == 0 }).collect();
            let w = m.witness_held(&deed_at(&fresh), &ons, dark, seed, now);
            line(out, format!("  call {call} witness dark {dark} steps {steps} {}", witnessed(&w)));
        }
        3 => {
            let teller = who(40);
            let listener = other_than(teller, s(41, 5));
            let claim = held_claim(m, teller, s(42, 64)).unwrap_or_else(|| fresh.clone());
            line(out, format!("  call {call} tell {:?}", tell(m, teller, listener, &claim, now)));
        }
        4 => {
            let teller = who(40);
            let listener = other_than(teller, s(41, 5));
            let claim = held_claim(m, teller, s(42, 64)).unwrap_or_else(|| fresh.clone());
            let result = m.tell_held(teller, listener, &claim, now);
            line(out, format!("  call {call} tell_reported {}", told(&result)));
        }
        5 => {
            let teller = who(40);
            let listener = other_than(teller, s(41, 5));
            let intact = held_claim(m, teller, s(42, 64)).unwrap_or_else(|| fresh.clone());
            let d = Draw { seed, who: teller, salt: u64::from(day) };
            let spoken = m.worn_in_telling_claim(&intact, s(43, 10) as u8, d, day);
            let result = m.retell_held(teller, listener, &intact, &spoken, now);
            line(out, format!("  call {call} retell spoken {} {}", spoken.spell_view(), told(&result)));
        }
        6 => {
            let w1 = who(50);
            let w2 = other_than(w1, s(51, 5));
            let mut listener = other_than(w2, s(52, 4));
            if listener == w1 {
                listener = other_than(w2, s(52, 4) + 1);
            }
            let ons = [Onlooker { who: w1, steps: 0, senses: 3, busy: false }, Onlooker { who: w2, steps: 0, senses: 3, busy: false }];
            let w = m.witness_held(&deed_at(&fresh), &ons, false, seed, now);
            let a = tell(m, w1, listener, &fresh, now);
            let b = tell(m, w2, listener, &fresh, now);
            line(out, format!("  call {call} corroborate {} {a:?} {b:?}", witnessed(&w)));
        }
        7 => {
            let holder = who(60);
            let account = AccountId(10_000 + call);
            let belief = Held {
                claim: fresh.clone(),
                confidence: Unit::from_percent(50 + s(61, 40) as u8),
                evidence: Evidence::Told,
                teller: Some(other_than(holder, 0)),
                via: None,
                hops: 1,
                acquired: now,
                worn: 0,
            };
            let got = m.absorb_account_held(holder, belief, account, SourceId(20_000 + call));
            let ons = [Onlooker { who: other_than(holder, 1), steps: 0, senses: 2, busy: false }];
            let w = m.witness_account_held(&deed_at(&fresh), &ons, false, seed, now, account);
            let held = m.held_account(holder, &fresh, account).map(|b| b.confidence.0);
            let has_seen = m.has_seen_claim(holder, &fresh);
            let owner = m.account_of_claim(holder, &fresh);
            line(out, format!("  call {call} account {} {} has_seen {has_seen} account_of {owner:?} holds_account {held:?}", learnt(got), witnessed(&w)));
        }
        8 => {
            let d = Draw { seed, who: who(70), salt: u64::from(call) };
            let lowered = m.lower_claim(&fresh, s(71, 4), d, day);
            let muffled = m.muffled_claim(&fresh, s(72, 5), s(73, 6) as u8, d, day);
            line(out, format!("  call {call} lower {} muffled {}", lowered.spell_view(), muffled.spell_view()));
        }
        _ => {
            let holder = who(80);
            let learn = (call / 10).is_multiple_of(2);
            let belief = Held {
                claim: fresh.clone(),
                confidence: Unit::from_percent(40 + s(81, 50) as u8),
                evidence: Evidence::Hearsay,
                teller: Some(other_than(holder, 2)),
                via: None,
                hops: 2,
                acquired: now,
                worn: 0,
            };
            let contrary = contradicts_claims(&fresh, &random_deed(seed, call + 1, day));
            let got = if learn { m.learn_held(holder, belief) } else { m.absorb_held(holder, belief) };
            line(out, format!("  call {call} {} {} contradicts_next {contrary}", if learn { "learn" } else { "absorb" }, learnt(got)));
        }
    }
}

/// The hash of every memory, every day; and, when asked, what each holder
/// believes, in their order.
fn record(m: &Minds, seed: u64, day: u32, beliefs: bool, out: &mut String) {
    line(out, format!("seed {seed} day {day} hash {:016x}", m.hash()));
    if !beliefs {
        return;
    }
    for i in 0..HOLDERS {
        line(out, format!("  holder {i}: {}", spells(m.held_of(p(i)).iter().map(|h| &h.claim))));
    }
}

fn scenario(seed: u64, out: &mut String) {
    let mut m = Minds::new(HOLDERS as usize);
    m.set_kinds(&[0, 1, 0, 1, 2, 2]);
    m.set_kin(p(0), vec![p(1)]);
    m.set_kin(p(3), vec![p(4)]);
    for i in 0..HOLDERS {
        for j in 0..HOLDERS {
            if i != j {
                let a = 900 + u64::from(i * HOLDERS + j);
                let familiarity = pick(seed, a, 1, 20) as i16;
                let liking = pick(seed, a, 2, 61) as i16 - 30;
                let trust = pick(seed, a, 3, 61) as i16 - 30;
                m.adjust(p(i), p(j), familiarity, liking, trust);
            }
        }
    }
    lies(&mut m, GameTime(0), out);
    for day in 0..DAYS {
        let first = day * CALLS / DAYS;
        let last = (day + 1) * CALLS / DAYS;
        for call in first..last {
            let now = GameTime(u64::from(day) * GameTime::DAY + u64::from(call % 24) * GameTime::HOUR);
            act(&mut m, seed, call, day, now, out);
        }
        record(&m, seed, day, day == DAYS - 1, out);
        let changed = m.fade(GameTime(u64::from(day) * GameTime::DAY + 23 * GameTime::HOUR)).len();
        line(out, format!("  fade day {day}: {changed} changed"));
    }
    for day in DAYS..DAYS + FADE_DAYS {
        let now = GameTime(u64::from(day) * GameTime::DAY + 23 * GameTime::HOUR);
        let changed = m.fade(now).len();
        line(out, format!("seed {seed} day {day} hash {:016x} faded {changed}", m.hash()));
    }
    record(&m, seed, DAYS + FADE_DAYS, true, out);
}

#[test]
fn scenario_is_pinned() {
    let mut text = String::new();
    for seed in SEEDS {
        scenario(seed, &mut text);
    }
    check("know-pin-scenario", &text);
}

/// Sixteen episodes a holder, recorded on their days, consolidated every fifth
/// day and faded daily for sixty days; then encoded and read back.
fn episodes(seed: u64, out: &mut String) {
    const PER: u32 = 16;
    for h in 0..HOLDERS {
        let mut mine: Vec<(u32, Episode)> = (0..PER)
            .map(|k| {
                let id = u64::from(h * 100 + k);
                let s = |slot: u64, n: u32| pick(seed, 5000 + id, slot, n);
                let day = s(1, 60);
                let other = (h + 1 + s(2, HOLDERS - 1)) % HOLDERS;
                let claim = random_deed(seed, 5000 + id as u32, day);
                let causes = if k > 0 { vec![id - 1] } else { Vec::new() };
                let e = Episode {
                    id,
                    who: vec![p(h), p(other)],
                    place: PlaceId(1 + s(4, 4)),
                    day,
                    minute: s(5, 1440) as u16,
                    frame: claim,
                    salience: s(6, 256) as u8,
                    valence: s(7, 7) as i8 - 3,
                    causes,
                    firsthand: s(8, 2) == 1,
                };
                (day, e)
            })
            .collect();
        mine.sort_by_key(|(d, e)| (*d, e.id));
        let mut eps = Episodes::new();
        for day in 0..60u32 {
            for (_, e) in mine.iter().filter(|(d, _)| *d == day) {
                eps.record(e.clone());
            }
            if day % 5 == 4 {
                let moved = eps.consolidate(day);
                line(out, format!("seed {seed} holder {h} day {day} consolidated {moved} len {:?}", eps.len()));
            }
            eps.fade(day);
        }
        let mut buf = Vec::new();
        eps.encode(&mut buf);
        assert_eq!(Episodes::decode(&buf), Some(eps.clone()), "the encoding reads back");
        let mut digest = Hash64::new();
        eps.digest(&mut digest);
        let cue = Cue { who: Some(p(h)), place: Some(PlaceId(2)), frame: Some(deed(Verb::Attack, p(0), Ref::Person(p(3)), Thing::None, PlaceId(1), 30)), day: 60 };
        let recalled: Vec<u64> = eps.recall(&cue, 3).iter().map(|e| e.id).collect();
        let (recent, kept) = eps.len();
        let hex: String = buf.iter().map(|b| format!("{b:02x}")).collect();
        line(out, format!("seed {seed} holder {h} recent {recent} kept {kept} digest {:016x} recall {recalled:?}", digest.finish()));
        line(out, format!("  encode {hex}"));
    }
}

#[test]
fn episodes_are_pinned() {
    let mut text = String::new();
    for seed in SEEDS {
        episodes(seed, &mut text);
    }
    check("know-pin-episodes", &text);
}
