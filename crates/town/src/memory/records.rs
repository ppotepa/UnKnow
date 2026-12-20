//! The records a happening makes: a trade, a loan, a posting, a line of talk, a sight.

use super::*;

pub(super) fn record(kind: Kind, key: &[u8], when: When, n: u16, clarity: u8, ev: Ev, p: &Profile, msg: Message) -> Mem {
    Mem {
        kind,
        fp: fingerprint(kind, when.day, key),
        day: when.day,
        first: when.minute,
        last: when.minute,
        n,
        strength: p.gain[kind as usize],
        clarity: clarity.min(100),
        ev,
        from: None,
        msg,
        why: None,
    }
}

/// The message of a text, or None when the text is not a valid message (never expected of what is built here).
pub(super) fn parsed(text: &str) -> Option<Message> {
    Message::parse(text).ok().filter(|m| m.validate().is_ok())
}

/// A sale: `Sell(agent: seller, theme: the item with its count, recipient: buyer, amount: coins)`. The seller keeps
/// it as `did`, the buyer as `got`. The message is built from MCL text (the gist cannot carry an amount). An item
/// the legend does not know is a plain `Thing`.
pub fn trade(holder: PersonId, other: PersonId, sold_by_holder: bool, item: &str, qty: u16, coins: u32, when: When, p: &Profile) -> Option<Mem> {
    let (seller, buyer) = if sold_by_holder { (holder, other) } else { (other, holder) };
    let text = |item: &str| {
        format!(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 amount:n4 t:past a:done | n1 En P{} | n2 En D {item} x{qty} | n3 En P{} | n4 Nu {coins}c",
            seller.0, buyer.0
        )
    };
    let msg = parsed(&text(item)).or_else(|| parsed(&text("Thing")))?;
    let mut key = other.0.to_le_bytes().to_vec();
    key.extend_from_slice(item.as_bytes());
    let ev = if sold_by_holder { Ev::Did } else { Ev::Got };
    Some(record(Kind::Trade, &key, when, 1, 100, ev, p, msg))
}

/// A successful handover only. The lender and borrower see the same event
/// from opposite sides. A loan and a sale cannot share a daily total.
pub fn loan(holder: PersonId, other: PersonId, lent: bool, item: &str, when: When, p: &Profile) -> Option<Mem> {
    let (lender, borrower) = if lent { (holder, other) } else { (other, holder) };
    let msg = parsed(&format!(
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Lend agent:n1 theme:n2 recipient:n3 t:past a:done | n1 En P{} | n2 En D {item} x1 | n3 En P{}",
        lender.0, borrower.0
    ))?;
    let mut key = other.0.to_le_bytes().to_vec();
    key.extend_from_slice(b"\0Lend\0");
    key.extend_from_slice(item.as_bytes());
    let ev = if lent { Ev::Did } else { Ev::Got };
    Some(record(Kind::Trade, &key, when, 1, 100, ev, p, msg))
}

/// A notice posted: `Post(agent: holder, theme: a notice)`, kept by the one who posted or backed it as `did`.
pub fn posted(holder: PersonId, when: When, p: &Profile) -> Option<Mem> {
    let msg = parsed(&format!(
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Post agent:n1 theme:n2 t:past a:done | n1 En P{} | n2 En D Notice x1",
        holder.0
    ))?;
    Some(record(Kind::Deed, b"\0Post\0Notice", when, 1, 100, Ev::Did, p, msg))
}

/// What a talk was about, when it is known: a kind of thing (a legend name) or a person.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Topic {
    Thing(&'static str),
    Person(PersonId),
}

/// The topic a heard message is about, if it has a real one: the node of its topic role, else its theme when that is
/// a thing (not a time, a quality, a person, a feeling or an event). `None` when the line says nothing of the kind.
pub fn topic_of(m: &Message) -> Option<Topic> {
    use lingua::mcl::legend::{self, Class};
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let thing = |c: lingua::mcl::Concept| {
        let class = legend::get(c)?.class;
        (!matches!(class, Class::Event | Class::Time | Class::Quality | Class::Person | Class::Feeling)).then(|| legend::name_of(c))
    };
    let node = |role: Role| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(id.0 as usize));
    match node(Role::Topic) {
        Some(Node::En(Ent::Desc { concept, .. })) => return thing(*concept).map(Topic::Thing),
        Some(Node::En(Ent::Person(id))) => return Some(Topic::Person(PersonId(*id))),
        _ => {}
    }
    match node(Role::Theme) {
        Some(Node::En(Ent::Desc { concept, .. })) => thing(*concept).map(Topic::Thing),
        _ => None,
    }
}

/// Whether a talk's message has a topic role.
pub(super) fn has_topic(m: &Message) -> bool {
    matches!(m.nodes.first(), Some(Node::Ev { roles, .. }) if roles.iter().any(|(r, _)| *r == Role::Topic))
}

/// A talk with `other`: `Talk(agent: holder, recipient: other)`, with a topic role only when the talk had a real
/// topic (never a blurred node).
pub fn talk(holder: PersonId, other: PersonId, topic: Option<Topic>, when: When, p: &Profile) -> Option<Mem> {
    let (role, node) = match topic {
        Some(Topic::Thing(name)) => (" topic:n3", format!(" | n3 En D {name}")),
        Some(Topic::Person(who)) => (" topic:n3", format!(" | n3 En P{}", who.0)),
        None => ("", String::new()),
    };
    let text = format!(
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2{role} t:past a:done | n1 En P{} | n2 En P{}{node}",
        holder.0, other.0
    );
    Some(record(Kind::Talk, &other.0.to_le_bytes(), when, 1, 100, Ev::Did, p, parsed(&text)?))
}

/// A line the holder heard from `speaker`, as the reader made a message of it. The message is given the two as its
/// speaker and addressee; one the text form cannot carry back is not kept.
pub fn heard(holder: PersonId, speaker: PersonId, heard: &Message, clarity: u8, when: When, p: &Profile) -> Option<Mem> {
    let mut msg = heard.clone();
    msg.speaker = Ent::Person(speaker.0);
    msg.addressee = Ent::Person(holder.0);
    let msg = msg.canonical();
    let back = Message::parse(&msg.spell()).ok()?;
    if back != msg {
        return None;
    }
    // What is saved must load again, and a saved line is read back only if it validates.
    msg.validate().ok()?;
    let mut key = speaker.0.to_le_bytes().to_vec();
    key.extend_from_slice(&holder.0.to_le_bytes());
    key.extend_from_slice(&msg.to_bytes());
    Some(record(Kind::Move, &key, when, 1, clarity, Ev::Heard, p, msg))
}

/// A message with its speaker and addressee, and the nodes that stand for them, bound to the world's ids, in the
/// canonical form; none when the text form cannot carry it back.
pub(crate) fn bound(m: &Message, speaker: PersonId, addressee: PersonId) -> Option<Message> {
    let mut msg = m.clone();
    msg.speaker = Ent::Person(speaker.0);
    msg.addressee = Ent::Person(addressee.0);
    for node in &mut msg.nodes {
        if let Node::En(e) = node {
            match e {
                Ent::Speaker => *e = Ent::Person(speaker.0),
                Ent::Addressee => *e = Ent::Person(addressee.0),
                _ => {}
            }
        }
    }
    let msg = msg.canonical();
    let back = Message::parse(&msg.spell()).ok()?;
    msg.validate().ok()?;
    (back == msg).then_some(msg)
}

/// A line the holder said to `listener`, as the meaning the speech made of it (a `Move` the holder did). A line that
/// states no event (a greeting, thanks) is not kept; one the text form cannot carry back is not kept either.
pub fn said(holder: PersonId, listener: PersonId, said: &Message, when: When, p: &Profile) -> Option<Mem> {
    if !matches!(said.nodes.first(), Some(Node::Ev { .. })) {
        return None;
    }
    let msg = bound(said, holder, listener)?;
    let mut key = b"said\0".to_vec();
    key.extend_from_slice(&listener.0.to_le_bytes());
    key.extend_from_slice(&holder.0.to_le_bytes());
    key.extend_from_slice(&msg.to_bytes());
    Some(record(Kind::Move, &key, when, 1, 100, Ev::Did, p, msg))
}

/// What the holder decided toward `other` and why: `decided` is the meaning of the part that was said (a refusal, a
/// choice), `why` the reason as a message. Both are kept with the world's ids; one the text form cannot carry back is
/// not kept at all.
pub fn decision(holder: PersonId, other: PersonId, decided: &Message, why: &Message, when: When, p: &Profile) -> Option<Mem> {
    let msg = bound(decided, holder, other)?;
    let why = bound(why, holder, other)?;
    let mut key = other.0.to_le_bytes().to_vec();
    key.extend_from_slice(&msg.to_bytes());
    let mut mem = record(Kind::Decision, &key, when, 1, 100, Ev::Did, p, msg);
    mem.why = Some(why);
    Some(mem)
}

/// `other` in sight of the holder: `See(agent: holder, theme: other, place: where `other` is)`, no place outdoors.
/// `arrival` is whether `other` was out of sight a minute ago (a repeat adds one to `n` only then).
pub fn sight(holder: PersonId, other: PersonId, place: Option<PlaceId>, distance: i32, arrival: bool, when: When, p: &Profile) -> Option<Mem> {
    let (role, node) = match place {
        Some(l) => (" place:n3", format!(" | n3 En L{}", l.0)),
        None => ("", String::new()),
    };
    let text = format!(
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:Saw | n0 Ev See agent:n1 theme:n2{role} t:past a:done | n1 En P{} | n2 En P{}{node}",
        holder.0, other.0
    );
    let mut key = other.0.to_le_bytes().to_vec();
    key.extend_from_slice(&place.map_or(OUTDOORS, |l| l.0).to_le_bytes());
    let clarity = (100 - 10 * distance.clamp(0, 100)).clamp(30, 100) as u8;
    Some(record(Kind::Sight, &key, when, u16::from(arrival), clarity, Ev::Saw, p, parsed(&text)?))
}

/// The count of the theme and the coins of a sale's message.
pub fn amounts(m: &Message) -> (u16, u32) {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return (0, 0) };
    let (mut count, mut coins) = (0, 0);
    for (role, id) in roles {
        match (role, m.nodes.get(id.0 as usize)) {
            (Role::Theme, Some(Node::En(Ent::Desc { count: c, .. }))) => count = c.unwrap_or(1),
            (Role::Amount, Some(Node::Nu { n, coins: true })) => coins = *n,
            _ => {}
        }
    }
    (count, coins)
}

/// A sale's message with the quantity and the coins of another added.
pub(super) fn trade_sum(old: &Message, new: &Message) -> Message {
    let (add_count, add_coins) = amounts(new);
    let mut m = old.clone();
    let Some(Node::Ev { roles, .. }) = m.nodes.first().cloned() else { return m };
    for (role, id) in roles {
        match (role, m.nodes.get_mut(id.0 as usize)) {
            (Role::Theme, Some(Node::En(Ent::Desc { count, .. }))) => *count = Some(count.unwrap_or(1).saturating_add(add_count)),
            (Role::Amount, Some(Node::Nu { n, coins: true })) => *n = n.saturating_add(add_coins),
            _ => {}
        }
    }
    m.canonical()
}

/// How a promise to the holder ended, kept as one record of its own at settlement. The record is keyed by the promise's
/// id, its two people and its due day, and it is dated at the end of the due day, so the same promise gives the same
/// record however late it is settled. A promise kept is the handover the holder got (`Give`, `got`); a promise broken is
/// the holder's own sight that it did not come (`BreakPromise` of that handover, `saw`). The item is the promised
/// concept: no quantity is kept, since the promise holds none. `None` when the item cannot be described in a message.
pub fn outcome(holder: PersonId, speaker: PersonId, promise: u32, item: lingua::mcl::Concept, due_day: u32, kept: bool, p: &Profile) -> Option<Mem> {
    let name = lingua::mcl::legend::name_of(item);
    let (text, ev) = if kept {
        (format!(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past a:done | n1 En P{} | n2 En D {name} | n3 En P{}",
            speaker.0, holder.0
        ), Ev::Got)
    } else {
        (format!(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev BreakPromise agent:n1 recipient:n2 topic:n3 t:past a:done | n1 En P{} | n2 En P{} | n3 Ev Give agent:n1 theme:n4 recipient:n2 t:fut | n4 En D {name}",
            speaker.0, holder.0
        ), Ev::Saw)
    };
    let mut key = b"promise\0".to_vec();
    for part in [promise, speaker.0, holder.0, due_day] {
        key.extend_from_slice(&part.to_le_bytes());
    }
    Some(record(Kind::Deed, &key, When { day: due_day, minute: 1439 }, 1, 100, ev, p, parsed(&text)?))
}
