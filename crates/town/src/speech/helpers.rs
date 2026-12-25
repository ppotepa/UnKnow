//! Free helpers of the chat: names, quotes, short lines, facing, the part of the day.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

/// Resolves known `Ent::Name` nodes into `Ent::Person` or `Ent::Place` before `Context::ingest_message` (`Organic.focus`).
pub(super) fn resolve_names_for_focus(
    msg: &mut lingua::mcl::Message,
    listener: PersonId,
    speaker: PersonId,
    spoken_by_resident: bool,
    g: &Ground,
) {
    use lingua::mcl::{Ent, Node};
    let world = g.sim.world();
    let known = crate::hear::met(&world.people, &g.soc.minds, listener);
    for i in 0..msg.nodes.len() {
        let Node::En(Ent::Name(k)) = msg.nodes[i] else {
            continue;
        };
        let Some(name) = msg.names.get(usize::from(k)).cloned() else {
            continue;
        };
        if let Some(pl) = world.places.iter().find(|pl| pl.name.eq_ignore_ascii_case(&name)) {
            msg.nodes[i] = Node::En(Ent::Place(pl.id.0));
            continue;
        }
        let person = if spoken_by_resident {
            world
                .people
                .iter()
                .find(|p| {
                    p.id != listener
                        && p.id != speaker
                        && (p.name.eq_ignore_ascii_case(&name)
                            || p.name
                                .split_whitespace()
                                .next()
                                .is_some_and(|f| f.eq_ignore_ascii_case(&name)))
                })
                .map(|p| p.id)
        } else {
            known(&name).filter(|&pid| pid != listener && pid != speaker)
        };
        if let Some(pid) = person {
            msg.nodes[i] = Node::En(Ent::Person(pid.0));
        }
    }
}

/// A line of a trade: a price or a stock said, a price asked, a price taken or called too much.
pub(super) fn trade_line(p: &SpeechPlan) -> bool {
    let clause = p.utt.content.is_some();
    match p.utt.act {
        Act::Assert => crate::line::has_pred(p, &[Concept::Cost, Concept::Have]),
        Act::AskWh(lingua::acts::Wh::HowMuch) => true,
        Act::Accept => !clause,
        Act::Refuse => crate::line::has_pred(p, &[Concept::Buy]),
        _ => false,
    }
}

pub(super) fn concepts_of(c: &Content, out: &mut Vec<Concept>) {
    out.push(c.pred);
    for a in [&c.agent, &c.patient, &c.thing, &c.owner, &c.place] {
        if let Arg::Thing { concept, .. } = a {
            out.push(*concept);
        }
    }
    if let Some(r) = &c.reason {
        concepts_of(r, out);
    }
}

/// The price a plan quotes, as an open offer between two.
pub(super) fn quote_of(plan: &SpeechPlan, me: PersonId, asker: PersonId) -> Option<Quote> {
    let c = plan.utt.content.as_ref()?;
    if plan.utt.act != Act::Assert || c.pred != Concept::Cost || c.neg {
        return None;
    }
    let Arg::Thing { referent: Some(id), .. } = c.thing else { return None };
    Some(Quote { me, asker, thing: ThingId(id), qty: c.qty.unwrap_or(1).min(u32::from(u16::MAX)) as u16, coins: c.coins? })
}

/// `text` with `name` added to its first sentence: "Hello." becomes "Hello, Ada."
pub(super) fn call_by_name(text: &str, name: &str) -> String {
    match text.find(['.', '!', '?']) {
        Some(at) => format!("{}, {name}{}", &text[..at], &text[at..]),
        None => format!("{text}, {name}"),
    }
}

/// The name before the last stop of the text, for a farewell that closes a turn of several parts.
pub(super) fn call_by_name_at_end(text: &str, name: &str) -> String {
    let body = text.trim_end();
    match body.rfind(['.', '!', '?']).filter(|&at| at + 1 == body.len()) {
        Some(at) => format!("{}, {name}{}", &body[..at], &body[at..]),
        None => format!("{body}, {name}"),
    }
}

pub(super) const SHORT_LINES: [&str; 6] = ["I didn't catch that.", "Say that again?", "Sorry?", "Come again?", "I don't follow.", "Hm?"];

/// What is said to a line that cannot be read once the question for it was asked: a short line, by a
/// draw keyed by the seed and the line.
pub(super) fn short_line(tongue: &dyn Tongue, seed: u64, line: u64, named: bool) -> String {
    if named {
        // the short lines when the trouble is named (switch `repair`): the part that was lost is asked for
        let lines = tongue.short_named();
        return lines[draw_below(seed, stream::TALK, line, SHORT_SALT, 0, lines.len() as u32) as usize].to_string();
    }
    SHORT_LINES[draw_below(seed, stream::TALK, line, SHORT_SALT, 0, SHORT_LINES.len() as u32) as usize].to_string()
}

pub(super) const SHORT_SALT: u64 = 0x5348_4F52;

/// The words `me` is about to say, kept from repeating its last short line: when the draw of [`short_line`] gives that line
/// again, the next of the list is said. Words that are no short line are left as they are and forget nothing. With the trouble
/// not named (switch `repair` off) nothing changes and nothing is kept.
#[allow(dead_code)] // the caller joins it in `Chat::speak`
pub(super) fn not_twice(manner: &mut super::conv::Manner, me: PersonId, tongue: &dyn Tongue, named: bool, said: String) -> String {
    if !named {
        return said;
    }
    let lines = tongue.short_named();
    let Some(mut at) = lines.iter().position(|line| *line == said) else { return said };
    match manner.short.iter_mut().find(|row| row.0 == me) {
        Some(row) => {
            if row.1 == at {
                at = (at + 1) % lines.len();
            }
            row.1 = at;
        }
        None => manner.short.push((me, at)),
    }
    lines[at].to_string()
}

/// Whether one standing at `at` and looking `facing` has `to` in front of them (the same spot counts): by tiles in
/// the open, by the exact position on a floor of a building, where a counter is less than a tile across.
pub(super) fn faces_toward(facing: sim::Facing, at: &Stand, to: &Stand) -> bool {
    let (dx, dy) = match at.place {
        None => (to.tile().x - at.tile().x, to.tile().y - at.tile().y),
        Some(_) => (to.x - at.x, to.y - at.y),
    };
    match facing {
        sim::Facing::Right => dx > 0 || (dx == 0 && dy == 0),
        sim::Facing::Left => dx < 0 || (dx == 0 && dy == 0),
        sim::Facing::Down => dy > 0 || (dx == 0 && dy == 0),
        sim::Facing::Up => dy < 0 || (dx == 0 && dy == 0),
    }
}

/// The name a line gives for its own speaker ("My name is Ada", "I'm Ada", "Call me Ada").
pub(super) fn given_name(r: Option<&Utterance>) -> Option<String> {
    let r = r.filter(|r| r.act == Act::Assert)?;
    let c = r.content.as_ref().filter(|c| c.pred == Concept::Name && c.owner == Arg::Speaker)?;
    let Arg::Name(n) = &c.thing else { return None };
    let n = n.trim();
    let ok = !n.is_empty() && n.chars().count() <= 24 && n.chars().all(|ch| ch.is_alphabetic() || matches!(ch, '\'' | '-' | ' '));
    ok.then(|| n.to_string())
}

/// The part of the day a greeting or a farewell is worded for.
pub(super) fn daypart(now: GameTime) -> lingua::marks::Daypart {
    use lingua::marks::Daypart;
    match (now.0 % GameTime::DAY) / GameTime::HOUR {
        5..=10 => Daypart::Morning,
        11..=16 => Daypart::Day,
        17..=20 => Daypart::Evening,
        _ => Daypart::Night,
    }
}
