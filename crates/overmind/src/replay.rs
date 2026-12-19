//! Decoding and replaying the versioned policy-input line.

use crate::op::{Bond, Op, Strand};
use crate::record::RecordPhase;
use crate::{Policy, Rules, Situation};
use kernel::{GameTime, PersonId, PlaceId, Unit};
use talk::{read, Act, Lever, Outcome, Reading, Tone, Weight, Move};
use know::{claim::Claim, Held};
use world::{Evidence, Namer, Relation, Sheet, Skill, Temperament, Tension};
use world::items::Item;

const KEYS: [&str; 34] = ["phase", "me", "actor", "target", "act", "tone", "topic", "warmth", "tension", "toward", "met", "honest", "levers", "specificity", "heard_by", "outcome", "about", "bears", "mood", "earshot", "overheard", "heard", "place", "today", "deal", "stock", "wants", "purse", "rank", "view", "weight", "sheet", "traits", "ops"];

/// The one optional key: the one addressed was kept waiting.
const KEPT: &str = "kept";

fn value<'a>(fields: &'a [(&str, &str)], key: &str) -> Option<&'a str> {
    fields.iter().copied().find_map(|(k, v)| (k == key).then_some(v))
}
fn num<T: core::str::FromStr>(v: &str) -> Option<T> { v.parse().ok() }
fn list<T: core::str::FromStr>(v: &str, sep: char, n: usize) -> Option<Vec<T>> {
    let xs = v.split(sep).map(str::parse).collect::<Result<Vec<_>, _>>().ok()?;
    (xs.len() == n).then_some(xs)
}
fn act(v: u8) -> Option<Act> { Act::ALL.get(v as usize).copied() }
fn tone(v: u8) -> Option<Tone> { Some(match v { 0 => Tone::Plain, 1 => Tone::Warm, 2 => Tone::Firm, 3 => Tone::Sly, _ => return None }) }
fn outcome(v: u8) -> Option<Outcome> { Some(match v { 0 => Outcome::Yields, 1 => Outcome::Partly, 2 => Outcome::Holds, 3 => Outcome::Hardens, _ => return None }) }
fn lever(v: i16) -> Option<Option<Lever>> {
    if v == -1 { return Some(None); }
    if v < 0 { return None; }
    let all = [Lever::Reason, Lever::Proof, Lever::Authority, Lever::Liking, Lever::Praise, Lever::Reciprocity, Lever::Pretext, Lever::Bait, Lever::Urgency, Lever::Pressure, Lever::SocialProof, Lever::LocalReference];
    all.get(v as usize).copied().map(Some)
}
fn item(v: u8) -> Option<Item> { Item::ALL.get(v as usize).copied() }
fn skill(v: u8) -> Option<Skill> { Skill::ALL.get(v as usize).copied() }
fn claim(v: &str) -> Option<Claim> { Claim::decode(v) }
fn opt_claim(v: &str) -> Option<Option<Claim>> { if v == "-" { Some(None) } else { claim(v).map(Some) } }
fn relation(v: &str) -> Option<Relation> {
    let p = list::<i16>(v, ',', 3)?;
    Some(Relation { familiarity: u8::try_from(p[0]).ok()?, liking: i8::try_from(p[1]).ok()?, trust: i8::try_from(p[2]).ok()? })
}
fn parse_tension(v: &str) -> Option<Tension> {
    let p = list::<u16>(v, ',', 3)?;
    Some(Tension { anxiety: Unit(p[0]), irritability: Unit(p[1]), suspicion: Unit(p[2]) })
}
pub(crate) fn parse_op(v: &str) -> Option<Op> {
    let p = v.split(',').collect::<Vec<_>>();
    let tag = num::<u8>(p.first()?)?;
    Some(match tag {
        0 if p.len() == 4 => Op::Say { act: act(num(p[1])?)?, tone: tone(num(p[2])?)?, topic: opt_claim(p[3])? },
        1 if p.len() == 4 => Op::Tell { from: PersonId(num(p[1])?), to: PersonId(num(p[2])?), claim: claim(p[3])? },
        2 if p.len() == 4 => Op::Believe { who: PersonId(num(p[1])?), claim: claim(p[2])?, by: num(p[3])? },
        3 if p.len() == 5 => Op::Relate { from: PersonId(num(p[1])?), to: PersonId(num(p[2])?), bond: match num::<u8>(p[3])? { 0 => Bond::Familiarity, 1 => Bond::Liking, 2 => Bond::Trust, _ => return None }, by: num(p[4])? },
        4 if p.len() == 4 => Op::Tense { who: PersonId(num(p[1])?), strand: match num::<u8>(p[2])? { 0 => Strand::Anxiety, 1 => Strand::Irritability, 2 => Strand::Suspicion, _ => return None }, by: num(p[3])? },
        5 if p.len() == 3 => Op::Rumour { claim: claim(p[1])?, by: num(p[2])? },
        6 if p.len() == 3 => Op::Remember { who: PersonId(num(p[1])?), claim: claim(p[2])? },
        7 if p.len() == 1 => Op::End,
        8 if p.len() == 5 => Op::Give { from: PersonId(num(p[1])?), to: PersonId(num(p[2])?), item: item(num(p[3])?)?, n: num(p[4])? },
        9 if p.len() == 4 => Op::Pay { from: PersonId(num(p[1])?), to: PersonId(num(p[2])?), n: num(p[3])? },
        10 if p.len() == 3 => Op::Use { who: PersonId(num(p[1])?), item: item(num(p[2])?)? },
        11 if p.len() == 3 => Op::Practise { who: PersonId(num(p[1])?), skill: skill(num(p[2])?)? },
        12 if p.len() == 3 => Op::Wound { who: PersonId(num(p[1])?), by: num(p[2])? },
        13 if p.len() == 4 => Op::Take { who: PersonId(num(p[1])?), item: item(num(p[2])?)?, n: num(p[3])? },
        14 if p.len() == 5 => Op::Store { from: PersonId(num(p[1])?), item: item(num(p[2])?)?, n: num(p[3])?, at: PlaceId(num(p[4])?) },
        // Written before 3G3, with no place: read as a store into no place, which `apply` refuses.
        14 if p.len() == 4 => Op::Store { from: PersonId(num(p[1])?), item: item(num(p[2])?)?, n: num(p[3])?, at: PlaceId(u32::MAX) },
        _ => return None,
    })
}

/// Decodes exactly one P2 policy record (a P1 line, written before 4L1a with the frame's token, is
/// refused since 4L1h3: the frame's spelling is not read any more). Unknown versions, missing/duplicate fields,
/// malformed values and duplicate lines fail closed.
pub fn decode_record_phase(record: &str) -> Option<(Situation, RecordPhase, Vec<Op>)> {
    let mut lines = record.lines().filter(|line| line.starts_with("P1|") || line.starts_with("P2|"));
    let line = lines.next()?;
    if line.starts_with("P1|") { return None; }
    if lines.next().is_some() { return None; }
    let mut fields = Vec::new();
    for part in line.split('|').skip(1) {
        let (k, v) = part.split_once('=')?;
        if !(KEYS.contains(&k) || k == KEPT) || fields.iter().any(|(old, _)| *old == k) { return None; }
        fields.push((k, v));
    }
    // `kept` is written only when set (packet LIVE), so it may be missing.
    let kept = match value(&fields, KEPT) { None => false, Some("1") => true, Some(_) => return None };
    if fields.len() != KEYS.len() + kept as usize || KEYS.iter().any(|k| value(&fields, k).is_none()) { return None; }
    let get = |k| value(&fields, k);
    let phase = match get("phase")? {
        "decide" => RecordPhase::Decide,
        v if v.starts_with("react:") => { let r: i16 = num(&v[6..])?; RecordPhase::React(if r == -1 { None } else if r >= 0 { Some(act(u8::try_from(r).ok()?)?) } else { return None }) },
        _ => return None,
    };
    let ids = ["me", "actor", "target"].map(|k| num::<u32>(get(k).unwrap_or("")));
    let [Some(me), Some(actor), Some(target)] = ids else { return None };
    let sheet_parts = get("sheet")?.split(';').collect::<Vec<_>>();
    if sheet_parts.len() != 3 { return None; }
    let attrs = list::<u8>(sheet_parts[0], ',', 7)?;
    let skills = list::<u8>(sheet_parts[1], ',', 6)?;
    let practice = list::<u8>(sheet_parts[2], ',', 6)?;
    let traits = list::<u16>(get("traits")?, ',', 5)?;
    let tension = parse_tension(get("tension")?)?;
    let mood = parse_tension(get("mood")?)?;
    let towards = relation(get("toward")?)?;
    let levers = list::<i16>(get("levers")?, ',', 2)?;
    let about = if get("about")? == "-" { None } else {
        let (id, rel) = get("about")?.split_once(',')?;
        let rel = relation(rel)?;
        Some((PersonId(num(id)?), rel))
    };
    let mut bears = Vec::new();
    if !get("bears")?.is_empty() {
        for encoded in get("bears")?.split(';') {
            let p = encoded.split(',').collect::<Vec<_>>();
            if p.len() != 8 { return None; }
            let acquired: u64 = num(p[6])?;
            bears.push(Held { claim: claim(p[0])?, confidence: Unit(num(p[1])?), evidence: match num::<u8>(p[2])? { 0 => Evidence::Hearsay, 1 => Evidence::Told, 2 => Evidence::Witnessed, 3 => Evidence::Own, 4 => Evidence::Opinion, _ => return None }, teller: optional_id(p[3])?, via: optional_id(p[4])?, hops: num(p[5])?, acquired: GameTime(acquired), worn: num(p[7])? });
        }
    }
    let earshot = if get("earshot")?.is_empty() { Vec::new() } else { get("earshot")?.split(',').map(|x| num::<u32>(x).map(PersonId)).collect::<Option<Vec<_>>>()? };
    let deal = if get("deal")? == "-" { None } else {
        let d = list::<u64>(get("deal")?, ',', 5)?;
        Some(crate::Deal { seller: PersonId(u32::try_from(d[0]).ok()?), buyer: PersonId(u32::try_from(d[1]).ok()?), item: item(u8::try_from(d[2]).ok()?)?, count: u16::try_from(d[3]).ok()?, coins: u32::try_from(d[4]).ok()? })
    };
    let weight = list::<u16>(get("weight")?, ',', 2)?;
    let reply_ops = if get("ops")?.is_empty() { Vec::new() } else { get("ops")?.split(';').map(parse_op).collect::<Option<Vec<_>>>()? };
    let levers = [lever(levers[0])?, lever(levers[1])?];
    let s = Situation {
        me: PersonId(me), sheet: Sheet { attributes: attrs.try_into().ok()?, skills: skills.try_into().ok()?, practice: practice.try_into().ok()? },
        temperament: Temperament { warmth: Unit(traits[4]), openness: Unit(traits[0]), discipline: Unit(traits[1]), sociability: Unit(traits[2]), neuroticism: Unit(traits[3]) }, tension,
        toward: towards, met: parse_bool(get("met")?)?, view: num(get("view")?)?,
        mv: Move { actor: PersonId(actor), target: PersonId(target), act: act(num(get("act")?)?)?, tone: tone(num(get("tone")?)?)?, topic: opt_claim(get("topic")?)? },
        reading: Reading { levers, specificity: num(get("specificity")?)?, honest: parse_bool(get("honest")?)?, heard_by: num(get("heard_by")?)? },
        weight: Weight { power: weight[0], resistance: weight[1] }, outcome: outcome(num(get("outcome")?)?)?, about, bears, mood, earshot,
        overheard: parse_bool(get("overheard")?)?, heard: opt_claim(get("heard")?)?, place: PlaceId(num(get("place")?)?), today: num(get("today")?)?, deal,
        stock: num(get("stock")?)?, wants: parse_bool(get("wants")?)?, purse: num(get("purse")?)?, rank: num(get("rank")?)?,
        kept,
    };
    if num::<u16>(get("warmth")?)? != s.temperament.warmth.0 || !valid_situation(&s, phase) { return None; }
    // Re-encoding rejects noncanonical numbers, duplicated semantic fields that
    // disagree, and any value normalization that would change the record.
    let canonical = crate::record::record_phase(&s, &CanonicalNames, &reply_ops, phase);
    let canonical_line = canonical.lines().find(|candidate| candidate.starts_with("P2|"))?;
    if canonical_line != line { return None; }
    Some((s, phase, reply_ops))
}

fn optional_id(v: &str) -> Option<Option<PersonId>> { if v == "-1" { Some(None) } else { num(v).map(|id| Some(PersonId(id))) } }
fn parse_bool(v: &str) -> Option<bool> { match v { "0" => Some(false), "1" => Some(true), _ => None } }

fn valid_relation(r: Relation) -> bool { r.familiarity <= 100 && (-100..=100).contains(&r.liking) && (-100..=100).contains(&r.trust) }
/// A speaker's own record (`React`) carries no earshot list: `reading.heard_by` is the exchange's
/// count of those who overheard, which the one addressed was given, and the speaker's situation is
/// built without the list (the policy was given none). The count and the list must agree only in
/// a `Decide` record; a `React` record must hold no list.
fn valid_situation(s: &Situation, phase: RecordPhase) -> bool {
    if s.mv.actor == s.mv.target || s.rank > 100 || !(-50..=50).contains(&s.view) || !valid_relation(s.toward) ||
        s.about.is_some_and(|(_, r)| !valid_relation(r)) || s.bears.len() > 6 || s.earshot.len() > u8::MAX as usize ||
        (matches!(phase, RecordPhase::Decide) && s.reading.heard_by as usize != s.earshot.len().min(u8::MAX as usize)) ||
        (matches!(phase, RecordPhase::React(_)) && !s.earshot.is_empty()) ||
        s.sheet.attributes.iter().any(|a| !(1..=10).contains(a)) || s.sheet.skills.iter().any(|v| *v > 100) ||
        s.sheet.practice.iter().any(|v| *v > 14) || s.earshot.contains(&s.mv.actor) || s.earshot.contains(&s.mv.target) { return false; }
    if let Some(deal) = s.deal {
        if s.mv.act != Act::Offer || deal.seller == deal.buyer || deal.count == 0 ||
            !((s.mv.actor == deal.seller && s.mv.target == deal.buyer) || (s.mv.actor == deal.buyer && s.mv.target == deal.seller)) { return false; }
    }
    let expected = read(&s.mv, !s.reading.honest, s.reading.heard_by);
    if expected.levers != s.reading.levers || expected.specificity != s.reading.specificity { return false; }
    match phase {
        RecordPhase::Decide if s.overheard => s.me != s.mv.actor && s.me != s.mv.target,
        RecordPhase::Decide => s.me == s.mv.target,
        RecordPhase::React(_) => s.me == s.mv.actor && !s.overheard,
    }
}

struct CanonicalNames;
impl Namer for CanonicalNames {
    fn person(&self, p: PersonId) -> String { format!("person{}", p.0) }
    fn place(&self, p: PlaceId) -> String { format!("place{}", p.0) }
    fn kind(&self, k: u8) -> String { format!("kind{k}") }
    fn beast(&self, b: u8) -> String { format!("beast{b}") }
    fn item(&self, i: u8) -> String { format!("item{i}") }
    fn feeling(&self, f: u8) -> String { format!("feeling{f}") }
}

/// Re-runs the recorded policy phase and returns its operations only when they match
/// the archived operations byte-for-byte at the typed operation level.
pub fn replay_record_phase(record: &str) -> Option<Vec<Op>> {
    let (s, phase, expected) = decode_record_phase(record)?;
    let mut rules = Rules;
    let actual = match phase { RecordPhase::Decide => rules.decide(&s), RecordPhase::React(reply) => rules.react(&s, reply) };
    (actual == expected).then_some(actual)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lever_tags_match_the_policy_enum_order() {
        let all = [Lever::Reason, Lever::Proof, Lever::Authority, Lever::Liking, Lever::Praise, Lever::Reciprocity, Lever::Pretext, Lever::Bait, Lever::Urgency, Lever::Pressure, Lever::SocialProof, Lever::LocalReference];
        for (i, expected) in all.into_iter().enumerate() {
            assert_eq!(lever(i as i16), Some(Some(expected)));
        }
        assert_eq!(lever(-1), Some(None));
        assert_eq!(lever(-2), None);
        assert_eq!(lever(12), None);
    }
}
