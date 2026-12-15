//! The record: what a mind was given, in one line, and what it returned.

use crate::op::{act_word, item_word, spell_claim, Op};
use crate::society::Situation;
use kernel::{PersonId, Unit};
use know::claim::Claim;
use talk::Act;
use world::{Evidence, Names, Relation};

fn pct(u: Unit) -> u32 {
    u.0 as u32 * 100 / 65535
}

impl Situation {
    /// One line holding every field `Rules::decide` reads and nothing else, as
    /// `name:value` tokens in a fixed order; names through `n`, as the operations do.
    pub fn spell(&self, n: &dyn Names) -> String {
        let name = |p: PersonId| n.person(p).split_whitespace().collect::<Vec<_>>().join("-").to_lowercase();
        // Naming each field keeps this honest: a new field does not compile until it is
        // either spelled or set aside here.
        let Situation { me, sheet: _, temperament, tension, toward, met, view: _, mv, reading, weight: _, outcome, about, bears, mood, earshot, overheard, heard, place, today, deal, stock, wants, purse, rank, kept } = self;
        let claim = |c: &world::Frame| spell_claim(&Claim::from_frame(c), n);
        let rel = |r: &Relation| format!("{}/{}/{}", r.familiarity, r.liking, r.trust);
        let tone = match mv.tone { talk::Tone::Plain => "plain", talk::Tone::Warm => "warm", talk::Tone::Firm => "firm", talk::Tone::Sly => "sly" };
        let levers = reading.levers.iter().map(|l| l.map_or("-".to_string(), |v| format!("{}", v as u8))).collect::<Vec<_>>().join(",");
        let mut t = vec![format!("SIT {}", name(*me)), format!("ids:me={} actor={} target={}", me.0, mv.actor.0, mv.target.0), format!("warmth:{}", pct(temperament.warmth))];
        t.push(format!("tension:{}/{}/{}", pct(tension.anxiety), pct(tension.irritability), pct(tension.suspicion)));
        t.push(format!("standing({}):{}", name(mv.actor), rank));
        t.push(format!("toward({}):{}:{}", name(mv.actor), toward.liking, toward.trust));
        t.push(format!("met:{}", *met as u8));
        t.push(format!("move:{}", act_word(mv.act)));
        t.push(format!("tone:{} levers:{}", tone, levers));
        t.push(format!("from:{} to:{}", name(mv.actor), name(mv.target)));
        t.push(mv.topic.as_ref().map_or("topic:-".to_string(), |c| format!("topic:{}", claim(c.view()))));
        t.push(heard.map_or("heard:-".to_string(), |c| format!("heard:{}", claim(&c))));
        t.push(format!("honest:{} outcome:{}", reading.honest as u8, format!("{outcome:?}").to_lowercase()));
        t.push(about.map_or("about:-".to_string(), |(p, r)| format!("about({}):{}", name(p), rel(&r))));
        for b in bears {
            let e = match b.evidence {
                Evidence::Hearsay => "hearsay",
                Evidence::Told => "told",
                Evidence::Witnessed => "witnessed",
                Evidence::Own => "own",
            };
            t.push(format!("bears:{}@{}", claim(b.claim.view()), e));
        }
        t.push(format!("mood:{} earshot:{} overheard:{}", pct(mood.level()), earshot.len(), *overheard as u8));
        t.push(format!("at:p{} d{}", place.0, today));
        t.push(deal.map_or("deal:-".to_string(), |d| format!("deal:{}>{} {} {} {}c", name(d.seller), name(d.buyer), item_word(d.item), d.count, d.coins)));
        t.push(format!("stock:{} wants:{} purse:{}", stock, *wants as u8, purse));
        // Spelled only when set, so that every record written before it stays the same.
        if *kept {
            t.push("kept:1".to_string());
        }
        t.join(" ")
    }
}

/// One block of text: the situation, then each operation chosen, one to a line.
/// What a mind is given and what it returns.
pub fn record(s: &Situation, ops: &[Op], n: &dyn Names) -> String {
    let mut out = s.spell(n);
    for op in ops {
        out.push_str("\n  ");
        out.push_str(&op.spell(n));
    }
    out.push('\n');
    out
}

/// Which policy entry point consumed the situation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecordPhase {
    Decide,
    React(Option<Act>),
}

/// A token of version 2 (the message's text in hex), or with `legacy` the frame's of version 1,
/// which only the reader of a `P1` line uses to check that it writes back what it read.
fn raw_claim_as(c: world::Frame, legacy: bool) -> String {
    let claim = Claim::from_frame(&c);
    if legacy { claim.encode_v1() } else { claim.encode() }
}

fn raw_frame_as(f: Option<world::Frame>, legacy: bool) -> String {
    f.map_or_else(|| "-".into(), |frame| raw_claim_as(frame, legacy))
}

pub(crate) fn raw_op(op: Op) -> String {
    raw_op_as(op, false)
}

fn raw_op_as(op: Op, legacy: bool) -> String {
    let raw_frame = |f| raw_frame_as(f, legacy);
    let raw_claim = |c| raw_claim_as(c, legacy);
    match op {
        Op::Say { act, tone, topic } => format!("0,{},{},{}", act as u8, tone as u8, raw_frame(topic)),
        Op::Tell { from, to, claim } => format!("1,{},{},{}", from.0, to.0, raw_claim(claim)),
        Op::Believe { who, claim, by } => format!("2,{},{},{}", who.0, raw_claim(claim), by),
        Op::Relate { from, to, bond, by } => format!("3,{},{},{},{}", from.0, to.0, bond as u8, by),
        Op::Tense { who, strand, by } => format!("4,{},{},{}", who.0, strand as u8, by),
        Op::Rumour { claim, by } => format!("5,{},{}", raw_claim(claim), by),
        Op::Remember { who, claim } => format!("6,{},{}", who.0, raw_claim(claim)),
        Op::End => "7".into(),
        Op::Give { from, to, item, n } => format!("8,{},{},{},{}", from.0, to.0, item as u8, n),
        Op::Pay { from, to, n } => format!("9,{},{},{}", from.0, to.0, n),
        Op::Use { who, item } => format!("10,{},{}", who.0, item as u8),
        Op::Practise { who, skill } => format!("11,{},{}", who.0, skill as u8),
        Op::Wound { who, by } => format!("12,{},{}", who.0, by),
        Op::Take { who, item, n } => format!("13,{},{},{}", who.0, item as u8, n),
        Op::Store { from, item, n } => format!("14,{},{},{}", from.0, item as u8, n),
    }
}

/// Records the legacy readable block plus a versioned, name-independent policy input.
/// The `P1` line uses raw integers and stable IDs; percentages and names above remain for readers.
pub fn record_phase(s: &Situation, n: &dyn Names, ops: &[Op], phase: RecordPhase) -> String {
    record_phase_as(s, n, ops, phase, false)
}

/// The record of `record_phase`, as `P2` (tokens of version 2), or with `legacy` as the `P1` line
/// of before 4L1a (tokens of version 1), which the reader writes to check a `P1` line it reads.
pub(crate) fn record_phase_as(s: &Situation, n: &dyn Names, ops: &[Op], phase: RecordPhase, legacy: bool) -> String {
    let mut out = record(s, ops, n);
    let phase_key = match phase {
        RecordPhase::Decide => "decide".to_string(),
        RecordPhase::React(reply) => format!("react:{}", reply.map_or(-1i16, |a| a as i16)),
    };
    let rel = |r: Relation| format!("{},{},{}", r.familiarity, r.liking, r.trust);
    let t = s.temperament;
    let tension = s.tension;
    let mood = s.mood;
    let frame = |f| raw_frame_as(f, legacy);
    let tag = if legacy { "P1" } else { "P2" };
    use std::fmt::Write as _;
    let _ = write!(out, "{tag}|phase={phase_key}|me={}|actor={}|target={}|act={}|tone={}|topic={}|warmth={}|tension={},{},{}|toward={}|met={}|honest={}|levers={},{}|specificity={}|heard_by={}|outcome={}|about=", s.me.0, s.mv.actor.0, s.mv.target.0, s.mv.act as u8, s.mv.tone as u8, frame(s.mv.topic.as_ref().map(|c| *c.view())), t.warmth.0, tension.anxiety.0, tension.irritability.0, tension.suspicion.0, rel(s.toward), s.met as u8, s.reading.honest as u8, s.reading.levers[0].map_or(-1i16, |l| l as i16), s.reading.levers[1].map_or(-1i16, |l| l as i16), s.reading.specificity, s.reading.heard_by, s.outcome as u8);
    match s.about { Some((p, r)) => { let _ = write!(out, "{},{}", p.0, rel(r)); }, None => out.push('-') }
    let _ = write!(out, "|bears=");
    for (i, b) in s.bears.iter().enumerate() {
        if i > 0 { out.push(';'); }
        let _ = write!(out, "{},{},{},{},{},{},{},{}", frame(Some(*b.claim.view())), b.confidence.0, b.evidence as u8, b.teller.map_or(-1i64, |p| p.0 as i64), b.via.map_or(-1i64, |p| p.0 as i64), b.hops, b.acquired.0, b.worn);
    }
    let _ = write!(out, "|mood={},{},{}|earshot={}|overheard={}|heard={}|place={}|today={}|deal=", mood.anxiety.0, mood.irritability.0, mood.suspicion.0, s.earshot.iter().map(|p| p.0.to_string()).collect::<Vec<_>>().join(","), s.overheard as u8, frame(s.heard), s.place.0, s.today);
    match s.deal { Some(d) => { let _ = write!(out, "{},{},{},{},{}", d.seller.0, d.buyer.0, d.item as u8, d.count, d.coins); }, None => out.push('-') }
    let _ = write!(out, "|stock={}|wants={}|purse={}|rank={}|view={}|weight={},{}|sheet={},{},{},{},{},{},{};{},{},{},{},{},{};{},{},{},{},{},{}|traits={},{},{},{},{}", s.stock, s.wants as u8, s.purse, s.rank, s.view, s.weight.power, s.weight.resistance,
        s.sheet.attributes[0], s.sheet.attributes[1], s.sheet.attributes[2], s.sheet.attributes[3], s.sheet.attributes[4], s.sheet.attributes[5], s.sheet.attributes[6],
        s.sheet.skills[0], s.sheet.skills[1], s.sheet.skills[2], s.sheet.skills[3], s.sheet.skills[4], s.sheet.skills[5],
        s.sheet.practice[0], s.sheet.practice[1], s.sheet.practice[2], s.sheet.practice[3], s.sheet.practice[4], s.sheet.practice[5],
        t.openness.0, t.discipline.0, t.sociability.0, t.neuroticism.0, t.warmth.0);
    if s.kept {
        out.push_str("|kept=1");
    }
    let _ = write!(out, "|ops={}", ops.iter().copied().map(|o| raw_op_as(o, legacy)).collect::<Vec<_>>().join(";"));
    out.push('\n');
    out
}
