//! `Rules`: the hand-written policy. Each kind of move has one short function;
//! the outcome of the contest and the listener's state choose the operations.

use crate::op::{Bond, Op, Strand};
use crate::society::Situation;
use crate::standing::vouch_gain;
use crate::trade::{ask, bid, give_way, Deal, DISTRUST};
use crate::Policy;
use kernel::{PersonId, Unit};
use know::contradicts;
use talk::{Act, Outcome, Tone};
use world::social::{deed, feels};
use world::{About, Belief, Evidence, Feeling, Frame, Ref, Relation, Skill, Thing, Verb};

/// The hand-written policy.
#[derive(Clone, Copy, Default, Debug)]
pub struct Rules;

impl Policy for Rules {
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
    Op::Say { act, tone, topic }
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
    ops.push(Op::Tell { from: s.me, to: s.mv.actor, claim });
}

/// True for a harmful deed done by `me`.
fn own_wrong(me: PersonId, c: &Frame) -> bool {
    c.doer() == Some(me) && c.is_deed() && c.wrong()
}

/// True when what I hold says what was asked, with as much detail or more.
fn says(held: &Frame, asked: &Frame) -> bool {
    held == asked || held.covers(asked)
}

/// The strongest deed I know of that the person did or underwent.
fn deed_about(s: &Situation, p: PersonId) -> Option<Frame> {
    s.bears.iter().map(|b| b.claim).find(|c| c.is_deed() && c.involves(p))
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
    match s.mv.topic {
        // Nobody offers up their own wrongs as news.
        None => match s.bears.iter().find(|b| !own_wrong(s.me, &b.claim)) {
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
            if s.bears.iter().any(|b| says(&b.claim, &c)) {
                reveal(s, Act::Confirm, c, ops);
            } else if let Some(b) = s.bears.iter().find(|b| contradicts(&b.claim, &c)) {
                ops.push(say(Act::Deny, tone(s), Some(b.claim)));
                ops.push(Op::Tell { from: s.me, to: s.mv.actor, claim: b.claim });
            } else {
                ops.push(say(Act::DontKnow, tone(s), None));
            }
        }
    }
}

fn place_day(s: &Situation, c: &Frame) -> (kernel::PlaceId, u32) {
    (c.spot().unwrap_or(s.place), s.today)
}

/// The speaker tells me something. What I saw wins over what I am told.
fn hear(s: &Situation, ops: &mut Vec<Op>) {
    let Some(c) = s.mv.topic else {
        ops.push(say(Act::DontKnow, tone(s), None));
        return;
    };
    // A boar seen alive belies a claimed kill only when the kill did not happen:
    // the morning's sighting does not refute a true kill made that afternoon.
    let shown_false = |b: &Belief| contradicts(&b.claim, &c) || (!s.reading.honest && b.claim.belies(&c));
    if let Some(seen) = s.bears.iter().find(|b| shown_false(b) && b.evidence >= Evidence::Witnessed) {
        let (place, day) = place_day(s, &c);
        ops.push(say(Act::Deny, Tone::Firm, Some(seen.claim)));
        ops.push(rel(s, Bond::Trust, -15));
        ops.push(rel(s, Bond::Liking, -5));
        ops.push(Op::Remember { who: s.me, claim: deed(Verb::Lie, s.mv.actor, Ref::Person(s.me), Thing::None, place, day) });
        ops.push(Op::Tell { from: s.me, to: s.mv.actor, claim: seen.claim });
        return;
    }
    let knew = s.bears.iter().any(|b| says(&b.claim, &c));
    match s.outcome {
        Outcome::Yields => {
            ops.push(Op::Tell { from: s.mv.actor, to: s.me, claim: c });
            ops.push(Op::Believe { who: s.me, claim: c, by: 10 + lean(s) });
            ops.push(Op::Rumour { claim: c, by: 6 + s.rank as i8 / 20 });
            ops.push(rel(s, Bond::Trust, 3));
            if !knew {
                judge(s, c, ops);
            }
            ops.push(say(if knew { Act::Confirm } else { Act::Thank }, tone(s), if knew { Some(c) } else { None }));
        }
        Outcome::Partly => {
            ops.push(Op::Tell { from: s.mv.actor, to: s.me, claim: c });
            if lean(s) != 0 {
                ops.push(Op::Believe { who: s.me, claim: c, by: lean(s) });
            }
            ops.push(Op::Rumour { claim: c, by: 3 + s.rank as i8 / 25 });
            ops.push(say(Act::Accept, tone(s), None));
        }
        Outcome::Holds => {
            ops.push(Op::Tell { from: s.mv.actor, to: s.me, claim: c });
            ops.push(Op::Believe { who: s.me, claim: c, by: -20 });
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
    ops.push(Op::Remember { who: s.me, claim: insult });
    if !s.earshot.is_empty() {
        ops.push(Op::Rumour { claim: insult, by: 4 });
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
        ops.push(Op::Remember { who: s.me, claim: feels(s.me, Feeling::Fear, s.mv.actor) });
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
    match (s.mv.act, s.heard) {
        (Act::Tell | Act::Gossip | Act::Warn | Act::Confirm | Act::Vouch, Some(c)) => {
            ops.push(Op::Tell { from: speaker, to: s.me, claim: c });
            if s.toward.trust < 0 {
                ops.push(Op::Believe { who: s.me, claim: c, by: -15 });
            }
        }
        (Act::Praise, _) => ops.push(Op::Remember { who: s.me, claim: feels(speaker, Feeling::Liking, target) }),
        (Act::Insult | Act::Threaten, _) => {
            ops.push(Op::Remember { who: s.me, claim: feels(speaker, Feeling::Contempt, target) });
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
