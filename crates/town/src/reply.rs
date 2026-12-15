//! What a listener answers to a line they understood: only from what they
//! can know. Every answer is a speech plan (what to mean); the words come from
//! `lingua` with the speaker's own productive vocabulary. A deed is only
//! proposed here; the chat applies it through the ledger or the handling rules
//! when the reply is spoken. See docs/living-world-implementation.md, wave 5.

use kernel::{GameTime, PersonId, PlaceId};
use know::context::{Context, RefKind};
use lingua::english::{
    Act, Analysis, Arg, Certainty, Concept, Content, Det, Register, SpeechPlan, Time, Utterance, Wh,
};
use overmind::ask;
use world::items::Item;
use world::things::{Kind, Owner, ThingId};
use world::Activity;

use crate::handle::{self, Stand};
use crate::project::{self, ProjectId};
use crate::speech::{Ground, Quote};

/// A thing done as the reply is spoken, through the ledger or the handling rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deed {
    Sell { thing: ThingId, qty: u16, coins: u32 },
    Lend { thing: ThingId, until_day: u32 },
    Promise { what: Content, due_day: u32 },
    Support(ProjectId),
    Leave,
}

/// What the chat adds to a reply: whether speech is organic, and every offer still open.
#[derive(Clone, Copy, Debug)]
pub struct Trade<'a> {
    pub organic: bool,
    pub open: &'a [Quote],
    /// How wary the one who answers is of the one asking, 0 to 100 (organic mode; zero otherwise).
    pub suspicion: i32,
}

impl Trade<'_> {
    /// The old mode: nothing but the one quote the ground carries.
    pub const OLD: Trade<'static> = Trade { organic: false, open: &[], suspicion: 0 };
}

/// Coins one measure of grain is asked for (organic mode: grain has no item of its own).
pub const GRAIN_UNIT: u32 = 3;

/// Coins one measure of flour is asked for (organic mode): from someone the seller likes, and from
/// anyone else.
pub const FLOUR_NEIGHBOUR: u32 = 3;
pub const FLOUR_OTHER: u32 = 4;
/// Liking and familiarity from which a seller gives what is asked for nothing.
pub const GIFT_LIKING: i8 = 70;
pub const GIFT_FAMILIAR: u8 = 60;
/// How many a seller offers when the request names no number ("some wheat").
pub const LOT: u32 = 2;
/// The most coins one unit of a needed thing is worth to a buyer who is short of it.
pub const CEILING: u32 = 5;

/// The lowest total a seller takes for an asked total: two thirds, rounded up.
pub fn floor_of(ask: u32) -> u32 {
    (ask * 2).div_ceil(3).max(1)
}

/// How far a seller comes down at one "too much": a fifth of the standing price, at least one
/// coin, and never below the floor.
pub fn lowered(standing: u32, ask: u32) -> u32 {
    standing.saturating_sub((standing / 5).max(1)).max(floor_of(ask)).min(standing)
}

/// The open offers as the language names them, by the id of the thing offered.
pub fn open_offers(open: &[Quote], g: &Ground) -> Vec<lingua::english::OpenOffer> {
    open.iter()
        .filter_map(|q| {
            let t = g.living?.things.get(q.thing)?;
            Some(lingua::english::OpenOffer { id: q.thing.0, item: concept_of(t.kind)?, qty: u32::from(q.qty), coins: q.coins })
        })
        .collect()
}

/// The concept of a kind of thing, when the language has a word for it.
pub fn concept_of(k: Kind) -> Option<Concept> {
    Some(match k {
        Kind::Loaf => Concept::Bread,
        Kind::Stew => Concept::Meal,
        Kind::Axe => Concept::Axe,
        Kind::Saw => Concept::Saw,
        Kind::Hammer => Concept::Hammer,
        Kind::Wood => Concept::Wood,
        Kind::Plank => Concept::Plank,
        Kind::Notebook => Concept::Notebook,
        Kind::Table => Concept::Table,
        Kind::Bowl => Concept::Bowl,
        Kind::Cup => Concept::Cup,
        Kind::Key => Concept::Key,
        Kind::Lamp => Concept::Candle,
        Kind::Basket => Concept::Basket,
        Kind::Grain | Kind::Flour => Concept::Wheat,
        _ => return None,
    })
}

/// The kind a spoken concept means to `me`. In organic mode "wheat" is the flour `me` holds when
/// there is any (the town's staple is spoken of as wheat), else the grain of the old mode.
pub fn kind_for(c: Concept, me: PersonId, g: &Ground, organic: bool) -> Option<Kind> {
    if organic && c == Concept::Wheat && !own_things(g, me, Kind::Flour).is_empty() {
        return Some(Kind::Flour);
    }
    kind_of(c)
}

/// The kind of thing a concept names, when there is one.
pub fn kind_of(c: Concept) -> Option<Kind> {
    [
        Kind::Loaf, Kind::Stew, Kind::Axe, Kind::Saw, Kind::Hammer, Kind::Wood, Kind::Plank, Kind::Notebook,
        Kind::Table, Kind::Bowl, Kind::Cup, Kind::Key, Kind::Lamp, Kind::Basket, Kind::Grain,
    ]
    .into_iter()
    .find(|&k| concept_of(k) == Some(c))
}

pub(crate) fn item_of(k: Kind) -> Option<Item> {
    match k {
        Kind::Loaf => Some(Item::Bread),
        _ => None,
    }
}

/// The register of an answer to a direct question: no "well," or "just so you know," in front.
fn direct(reg: Register) -> Register {
    if reg == Register::Curt {
        reg
    } else {
        Register::Plain
    }
}

fn plan(act: Act, content: Option<Content>, certainty: Certainty, register: Register) -> SpeechPlan {
    // Everything asserted here answers a question or gives an opinion: said straight.
    let register = if act == Act::Assert { direct(register) } else { register };
    SpeechPlan { utt: Utterance { act, content, cue: None }, certainty, register, emoji: false }
}

fn thing_arg(c: Concept, id: Option<ThingId>) -> Arg {
    Arg::Thing { concept: c, det: Det::The, referent: id.map(|i| i.0) }
}

fn tiles(a: &Stand, b: &Stand) -> i32 {
    (a.tile.x - b.tile.x).abs().max((a.tile.y - b.tile.y).abs())
}

/// How ready `me` is to talk, 0 to 100; steady at 60 while the affect model is off.
pub fn willing(me: PersonId, g: &Ground) -> u8 {
    g.soc.willing_to_talk(me, g.sim.tension(me)).unwrap_or(60)
}

fn register_for(me: PersonId, asker: PersonId, g: &Ground) -> Register {
    let w = willing(me, g);
    let r = g.soc.minds.relation(me, asker);
    let base = base_register(w, r.familiarity, r.liking);
    g.projects.norms().tune_register(me, base, w, r.familiarity)
}

/// A resident wary of the one who asks answers more coolly: warm turns plain, and a strong
/// suspicion turns any register curt.
fn cooler(reg: Register, suspicion: i32) -> Register {
    match (reg, suspicion) {
        (_, s) if s >= 40 => Register::Curt,
        (Register::Warm, s) if s >= 15 => Register::Plain,
        (Register::Plain | Register::Polite, s) if s >= 25 => Register::Curt,
        _ => reg,
    }
}

fn base_register(w: u8, familiarity: u8, liking: i8) -> Register {
    if w < 45 {
        Register::Curt
    } else if w >= 60 && familiarity >= 40 && liking >= 10 {
        Register::Warm
    } else if familiarity < 15 {
        Register::Polite
    } else {
        Register::Plain
    }
}

/// Seconds added by a stirred mind or an empty stomach.
fn slowness(me: PersonId, g: &Ground) -> u32 {
    let stir = g.soc.affect_of(me, g.sim.tension(me)).map_or(0, |a| (a.arousal.0.max(0) * 2 / 65_536) as u32);
    let hungry = g.living.is_some_and(|l| l.hunger(me) > 70) as u32;
    stir + hungry
}

/// The place `me` works at, when they stand inside it now: what the place owns is theirs to
/// quote and sell for as long as they are there.
pub fn workplace(world: &world::World, stands: &[Stand], me: PersonId) -> Option<PlaceId> {
    let at = stands.iter().find(|s| s.who == me)?.place?;
    (world.people.get(me.index())?.work == at).then_some(at)
}

/// True when `t` is the workplace's stock for a resident there: kept in the place's room and
/// owned by the place, or laid out on a surface of the room by someone else who works there.
fn place_stock(l: &crate::living::Living, world: &world::World, work: PlaceId, t: &world::things::Thing) -> bool {
    use world::things::At;
    if !matches!(l.things.root(t.id), At::Room(r, _) if r == work) {
        return false;
    }
    match t.owner {
        Owner::Place(p) => p == work,
        Owner::Person(o) => matches!(t.at, At::On(_)) && world.people.get(o.index()).is_some_and(|p| p.work == work),
        Owner::Nobody => false,
    }
}

/// Who sells a thing when `me` sells it: its owner when that is a coworker, else `me`.
pub fn seller_of_stock(l: &crate::living::Living, thing: ThingId, me: PersonId) -> PersonId {
    match l.things.get(thing) {
        Some(t) if t.at != world::things::At::Held(me) => match t.owner {
            Owner::Person(o) => o,
            _ => me,
        },
        _ => me,
    }
}

/// What `me` holds or owns of a kind, with the quantities, in id order. A resident at their
/// own workplace also counts what the place owns and keeps in its room.
pub fn own_things(g: &Ground, me: PersonId, kind: Kind) -> Vec<(ThingId, u16)> {
    let Some(l) = g.living else { return Vec::new() };
    let work = workplace(g.sim.world(), &g.stands, me);
    l.things
        .ids()
        .into_iter()
        .filter_map(|id| l.things.get(id))
        .filter(|t| {
            t.kind == kind
                && (t.at == world::things::At::Held(me)
                    || t.owner == Owner::Person(me)
                    || work.is_some_and(|w| place_stock(l, g.sim.world(), w, t)))
        })
        .map(|t| (t.id, t.qty))
        .collect()
}

/// A sale of goods the place owns, by a resident working there and standing inside: the goods go
/// to the buyer and the coins to the place's own account, not to the worker. All or nothing.
#[allow(clippy::too_many_arguments)]
pub fn sell_from_place(l: &mut crate::living::Living, world: &world::World, stands: &[Stand], thing: ThingId, qty: u16, me: PersonId, buyer: PersonId, coins: u32, why: u32) -> bool {
    use crate::ledger::Account;
    use world::things::At;
    let Some(t) = l.things.get(thing).copied() else { return false };
    let (Owner::Place(place), Some(work)) = (t.owner, workplace(world, stands, me)) else { return false };
    if place != work || !matches!(l.things.root(thing), At::Room(r, _) if r == work) || qty == 0 || qty > t.qty {
        return false;
    }
    let (from, to) = (Account::Person(buyer), Account::Place(place));
    if l.ledger.coins(from) < coins {
        return false;
    }
    let snap = l.things.clone();
    let moved = if qty == t.qty { l.things.move_to(thing, At::Held(buyer)).map(|_| thing) } else { l.things.split(thing, qty, At::Held(buyer)) };
    let ok = moved.and_then(|id| l.things.set_owner(id, Owner::Person(buyer))).is_ok() && l.ledger.pay(from, to, coins, why).is_ok();
    if !ok {
        l.things = snap;
    }
    ok
}

fn household(g: &Ground, a: PersonId, b: PersonId) -> bool {
    let w = g.sim.world();
    match (w.people.get(a.index()), w.people.get(b.index())) {
        (Some(x), Some(y)) => x.home == y.home,
        _ => false,
    }
}

fn day_of(t: &Time, today: u32) -> u32 {
    match t {
        Time::Today | Time::Now => today,
        Time::Day(d) => *d,
        Time::Until(inner) => day_of(inner, today),
        _ => today + 1,
    }
}

/// True when `me` has own work pressing: a pledge to a project still open.
pub fn pledged(me: PersonId, g: &Ground) -> bool {
    g.projects.list().iter().any(|p| !matches!(p.state, project::State::Done | project::State::Abandoned(_)) && p.pledges.iter().any(|pl| pl.who == me))
}

fn needs_tool(me: PersonId, kind: Kind, g: &Ground) -> bool {
    if kind == Kind::Axe && crate::living::axe_holder(g.sim.world()) == Some(me) {
        return true;
    }
    g.projects.list().iter().any(|p| {
        !matches!(p.state, project::State::Done | project::State::Abandoned(_))
            && p.pledges.iter().any(|pl| pl.who == me)
    })
}

/// Answers a line `me` understood (or did not), as one plan, an optional deed
/// and a latency in game seconds. `ctx.owner` is the asker. `None` is silence.
/// `bias` is what the net adds to the willingness (zero without one).
pub fn respond(
    me: PersonId,
    heard: &Analysis,
    ctx: &mut Context,
    g: &Ground,
    now: GameTime,
    bias: i8,
    tr: &Trade,
) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let asker = ctx.owner.filter(|&a| a != me)?;
    let wary = tr.suspicion.clamp(0, 100) as i16;
    let w = (i16::from(willing(me, g)) + i16::from(bias) - wary / 2).clamp(0, 100) as u8;
    let reg = cooler(register_for(me, asker, g), tr.suspicion);
    let slow = slowness(me, g);
    let today = now.day() as u32;
    let rel = g.soc.minds.relation(me, asker);
    let reading = heard.readings.first();
    let clear = reading.is_some_and(|r| r.confidence >= 50)
        && heard.unknown.is_empty()
        && heard.unsupported.is_none()
        && heard.missing.is_empty()
        && !heard.ambiguous_ref;
    ctx.mention(RefKind::Person(asker));
    // A keeper in their own shop, with the asker standing there, is addressed: they always answer.
    let keeper = tr.organic && workplace(g.sim.world(), &g.stands, me).is_some_and(|p| g.stands.iter().any(|s| s.who == asker && s.place == Some(p)));
    if !clear {
        if w < 25 && !keeper {
            return None;
        }
        return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow));
    }
    let utt = &reading?.utt;
    let c = utt.content.as_ref();
    let sure = |act, content| plan(act, content, Certainty::Sure, reg);
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    match utt.act {
        Act::Greet => {
            if w < 25 {
                return None;
            }
            // A plain greeting is "hello" or "good day", by a draw from who, whom and when.
            let draw = (u64::from(me.0) * 31 + u64::from(asker.0) * 17 + now.0 / 3600) % 2;
            let greet_reg = if reg == Register::Plain && draw == 1 { Register::Polite } else { reg };
            let mut p = plan(Act::Greet, None, Certainty::Sure, greet_reg);
            p.emoji = utt.cue.is_some() && reg == Register::Warm;
            Some((p, None, 1 + slow))
        }
        Act::Farewell => Some((sure(Act::Farewell, None), Some(Deed::Leave), 1 + slow)),
        Act::Thank | Act::Apologize => Some((sure(Act::Accept, None), None, 1 + slow)),
        Act::AskWh(Wh::What | Wh::Who) if c.is_some_and(|c| c.pred == Concept::Name && c.owner == Arg::Addressee) => {
            let who = g.sim.world().people.get(me.index())?;
            let sociable = u32::from(who.temperament.sociability.0) * 100 / 65_535 >= 35;
            if w >= 45 && (rel.familiarity >= 10 || sociable) {
                let mut k = Content::new(Concept::Name);
                k.owner = Arg::Speaker;
                k.thing = Arg::Name(who.name.clone());
                Some((sure(Act::Assert, Some(k)), None, 2 + slow))
            } else {
                Some((plan(Act::Refuse, None, Certainty::Sure, Register::Curt), None, 2 + slow))
            }
        }
        Act::AskWh(Wh::Whose) => whose(me, c?, ctx, g, reg, slow),
        Act::AskIf if c.is_some_and(|c| c.pred == Concept::Have) => have(me, c?, ctx, g, reg, slow, tr.organic),
        Act::AskWh(Wh::HowMuch) | Act::Request
            if c.is_some_and(|c| matches!(c.pred, Concept::Cost | Concept::Buy | Concept::Give | Concept::Take)) =>
        {
            price(me, asker, c?, ctx, g, reg, slow, tr)
        }
        Act::Promise if c.is_some_and(|c| c.pred == Concept::Take) => {
            let wanted = c.and_then(|c| c.qty);
            if tr.organic && open_quote(g, me, asker).is_none() {
                return unquoted(me, asker, c?, ctx, g, reg, slow, tr);
            }
            buy(me, asker, wanted, ctx, g, reg, slow, tr)
        }
        Act::Accept => buy(me, asker, None, ctx, g, reg, slow, tr),
        // "Too much": the seller comes down by a bounded step, or holds. Nothing changes hands.
        Act::Refuse if c.is_some_and(|c| c.pred == Concept::Buy) && open_quote(g, me, asker).is_some() => {
            come_down(me, asker, ctx, g, reg, slow, tr)
        }
        // "How about four": taken at or above the floor, else met halfway or held.
        Act::Propose if c.is_some_and(|c| c.pred == Concept::Pay && c.coins.is_some()) && open_quote(g, me, asker).is_some() => {
            counter(me, asker, c?.coins?, ctx, g, reg, slow, tr)
        }
        // "How much wheat do you have?": the believed quantity, never the world's.
        Act::AskWh(Wh::HowMuch) if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Addressee) => {
            stock_answer(me, c?, ctx, g, now, reg, slow)
        }
        Act::Request if c.is_some_and(|c| c.pred == Concept::Borrow) => borrow(me, asker, c?, ctx, g, reg, slow, today),
        Act::Propose if c.is_some_and(|c| c.pred == Concept::Build) => road(me, c?, g, reg, slow),
        Act::Promise if c.is_some_and(|c| c.agent == Arg::Speaker && matches!(c.pred, Concept::Bring | Concept::Give)) => {
            let k = c?.clone();
            let due = day_of(&k.time, today);
            Some((sure(Act::Thank, None), Some(Deed::Promise { what: k, due_day: due }), 3 + slow))
        }
        Act::AskWh(Wh::What) if c.is_some_and(|c| c.pred == Concept::Build && c.patient == Arg::Asked) => {
            Some((status(me, c?, g, reg), None, 3 + slow))
        }
        Act::AskWh(_) | Act::AskIf => Some((dont_know(reg), None, 3 + slow)),
        // Organic: a request to bring a thing is answered with an offer, a gift or the reason it cannot be met.
        Act::Request if tr.organic && c.is_some_and(|c| c.pred == Concept::Bring && c.patient == Arg::Speaker) => bring(me, asker, c?, ctx, g, reg, slow, tr),
        // Organic: a price said to one who is short of the thing is taken or called too much; what another says it holds
        // is taken in, and a buyer asks its price. An understood statement is never answered with "Pardon?".
        Act::Assert if tr.organic && c.is_some_and(|c| c.pred == Concept::Cost && c.coins.is_some()) => weigh_price(me, c?, g, now, reg, slow),
        Act::Assert if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && !c.neg) => ask_price(me, c?, g, now, reg, slow),
        // A request that parsed but nothing grounds is refused, not misheard.
        Act::Request if w >= 25 => Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)),
        Act::Assert if c.is_some_and(|c| c.pred == Concept::Name) => Some((sure(Act::Greet, None), None, 2 + slow)),
        Act::Assert | Act::Exclaim | Act::Warn if tr.organic => None,
        Act::Assert | Act::Exclaim | Act::Warn | Act::Offer | Act::Request | Act::Propose | Act::Promise | Act::Clarify | Act::Refuse => {
            if w < 25 {
                None
            } else {
                Some((sure(Act::Clarify, None), None, 2 + slow))
            }
        }
    }
}

/// The things of a kind `me` sees, in id order.
fn seen_of(me: PersonId, kind: Kind, g: &Ground) -> Vec<ThingId> {
    let (Some(l), Some(s)) = (g.living, g.stands.iter().find(|s| s.who == me)) else { return Vec::new() };
    let others: Vec<Stand> = g.stands.iter().filter(|o| o.who != me).copied().collect();
    handle::visible(&l.things, s, &others)
        .into_iter()
        .filter(|(id, _)| l.things.get(*id).is_some_and(|t| t.kind == kind))
        .map(|(id, _)| id)
        .collect()
}

fn whose(me: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let unsure = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    let Arg::Thing { concept, .. } = c.agent else { return Some((unsure(reg), None, 3 + slow)) };
    let found = kind_of(concept).and_then(|k| seen_of(me, k, g).first().copied());
    let (Some(id), Some(l)) = (found, g.living) else { return Some((unsure(reg), None, 3 + slow)) };
    ctx.mention(RefKind::Thing(id.0));
    let t = l.things.get(id)?;
    let mut k = Content::new(Concept::Own);
    k.thing = thing_arg(concept, Some(id));
    match t.owner {
        Owner::Person(p) if p == me => k.agent = Arg::Speaker,
        Owner::Person(p) if household(g, me, p) => {
            let name = g.sim.world().people.get(p.index())?.name.clone();
            k.agent = Arg::Name(name);
        }
        // Whose a thing is, is not shown to anyone outside the owner's household.
        _ => return Some((unsure(reg), None, 3 + slow)),
    }
    Some((plan(Act::Assert, Some(k), Certainty::Sure, reg), None, 3 + slow))
}

fn have(me: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, organic: bool) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow)) };
    let Some(kind) = kind_for(concept, me, g, organic) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    if g.living.is_none() {
        return Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, 3 + slow));
    }
    let mine = own_things(g, me, kind);
    let stock: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let mut k = Content::new(Concept::Have);
    k.agent = Arg::Speaker;
    k.thing = Arg::Thing { concept, det: Det::Bare, referent: None };
    if let Some(&(id, _)) = mine.first() {
        ctx.mention(RefKind::Thing(id.0));
        k.thing = Arg::Thing { concept, det: Det::Bare, referent: Some(id.0) };
        k.qty = Some(stock);
    } else {
        k.neg = true;
    }
    Some((plan(Act::Assert, Some(k), Certainty::Sure, reg), None, 3 + slow))
}

/// The thing a price is asked of: named, or the last thing spoken of.
fn priced(me: PersonId, c: &Content, ctx: &Context, g: &Ground, organic: bool) -> Option<(ThingId, Kind, Concept)> {
    let l = g.living?;
    let by_id = |id: u32| l.things.get(ThingId(id)).map(|t| (t.id, t.kind));
    let (id, kind) = match &c.thing {
        Arg::Thing { referent: Some(id), .. } => by_id(*id)?,
        Arg::Thing { concept, .. } => {
            let kind = kind_for(*concept, me, g, organic)?;
            (own_things(g, me, kind).first()?.0, kind)
        }
        _ => match ctx.resolve(Some(false)) {
            know::context::Resolve::One(RefKind::Thing(id)) => by_id(id)?,
            _ => return None,
        },
    };
    Some((id, kind, concept_of(kind)?))
}

#[allow(clippy::too_many_arguments)]
fn price(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let dk = |reg| Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, 3 + slow));
    let Some((id, kind, concept)) = priced(me, c, ctx, g, tr.organic) else { return dk(reg) };
    let stock: u32 = own_things(g, me, kind).iter().map(|m| u32::from(m.1)).sum();
    let count = c.qty.unwrap_or(1).clamp(1, 99) as u16;
    ctx.mention(RefKind::Thing(id.0));
    let quote = ask_for(kind, count, stock, me, asker, g, tr);
    let Some(coins) = quote else {
        let mut k = Content::new(Concept::Sell);
        k.agent = Arg::Speaker;
        k.thing = thing_arg(concept, Some(id));
        k.neg = true;
        return Some((plan(Act::Assert, Some(k), Certainty::Sure, reg), None, 4 + slow));
    };
    let mut k = Content::new(Concept::Cost);
    k.thing = thing_arg(concept, Some(id));
    k.coins = Some(coins);
    if count > 1 {
        k.qty = Some(u32::from(count));
    }
    Some((plan(Act::Assert, Some(k), Certainty::Sure, reg), None, 4 + slow))
}

/// The total a seller asks for `count` of a kind: the trade rule for what has an item, a flat
/// unit price for grain in organic mode, and nothing for what is not for sale.
fn ask_for(kind: Kind, count: u16, stock: u32, me: PersonId, asker: PersonId, g: &Ground, tr: &Trade) -> Option<u32> {
    let have = u16::try_from(stock).unwrap_or(u16::MAX);
    match item_of(kind) {
        Some(item) => ask(item, count, have, g.soc.minds.relation(me, asker), g.sim.tension(me)),
        None if tr.organic && kind == Kind::Grain && count > 0 && have >= count => Some(GRAIN_UNIT * u32::from(count)),
        None if tr.organic && kind == Kind::Flour && count > 0 && have >= count => {
            let unit = if g.soc.minds.relation(me, asker).liking >= 10 { FLOUR_NEIGHBOUR } else { FLOUR_OTHER };
            Some(unit * u32::from(count))
        }
        None => None,
    }
}

/// The price now open between the two, when it is the seller's own.
fn open_quote(g: &Ground, me: PersonId, asker: PersonId) -> Option<Quote> {
    g.quote.filter(|q| q.me == me && q.asker == asker)
}

fn cost_plan(concept: Concept, thing: ThingId, qty: u16, coins: u32, reg: Register) -> SpeechPlan {
    let mut c = Content::new(Concept::Cost);
    c.thing = thing_arg(concept, Some(thing));
    c.coins = Some(coins);
    if qty > 1 {
        c.qty = Some(u32::from(qty));
    }
    plan(Act::Assert, Some(c), Certainty::Sure, reg)
}

/// What the seller asks now for the open offer, with the thing's kind and word.
fn standing(me: PersonId, asker: PersonId, q: &Quote, g: &Ground, tr: &Trade) -> Option<(Kind, Concept, Option<u32>)> {
    let t = g.living?.things.get(q.thing)?;
    let stock: u32 = own_things(g, me, t.kind).iter().map(|m| u32::from(m.1)).sum();
    Some((t.kind, concept_of(t.kind)?, ask_for(t.kind, q.qty, stock, me, asker, g, tr)))
}

/// "Too much": the rule is one fifth of the standing price off (at least a coin), never below
/// two thirds of what the seller asks for it now. At the floor the seller holds and says so.
fn come_down(me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let q = open_quote(g, me, asker)?;
    let (_, concept, ask_now) = standing(me, asker, &q, g, tr)?;
    ctx.mention(RefKind::Thing(q.thing.0));
    let Some(ask_now) = ask_now else { return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)) };
    let coins = lowered(q.coins, ask_now);
    Some((cost_plan(concept, q.thing, q.qty, coins, reg), None, 4 + slow))
}

/// "How about four": at or above the floor the seller says yes at that price (the sale is the
/// deed of this reply, stock and coins checked together); below it they meet halfway, never
/// under the floor, or hold at their own price.
#[allow(clippy::too_many_arguments)]
fn counter(me: PersonId, asker: PersonId, offered: u32, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let q = open_quote(g, me, asker)?;
    let l = g.living?;
    let (kind, concept, ask_now) = standing(me, asker, &q, g, tr)?;
    ctx.mention(RefKind::Thing(q.thing.0));
    let Some(ask_now) = ask_now else { return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)) };
    let floor = floor_of(ask_now);
    if offered >= floor {
        let price = offered.min(q.coins).max(floor);
        let stocked = l.things.get(q.thing).is_some_and(|t| t.qty >= q.qty) && own_things(g, me, kind).iter().any(|m| m.0 == q.thing);
        let funds = l.ledger.coins(crate::ledger::Account::Person(asker)) >= price;
        return if stocked && funds {
            let mut k = Content::new(Concept::Sell);
            k.agent = Arg::Speaker;
            k.thing = thing_arg(concept, Some(q.thing));
            let said = if tr.organic { Some(k) } else { None };
            Some((plan(Act::Accept, said, Certainty::Sure, reg), Some(Deed::Sell { thing: q.thing, qty: q.qty, coins: price }), 2 + slow))
        } else {
            Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow))
        };
    }
    let half = (offered + q.coins).div_ceil(2);
    let coins = half.max(floor).min(q.coins);
    Some((cost_plan(concept, q.thing, q.qty, coins, reg), None, 4 + slow))
}

/// "How much wheat do you have?": what the resident believes it holds, said even when the belief
/// is old; nothing believed, "I don't know". The line goes through admission first.
fn stock_answer(me: PersonId, c: &Content, ctx: &mut Context, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    use crate::admit::{admit, stock_key, Admission, Claim, Intent, SpeakerView};
    let dk = || Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, 3 + slow));
    let Arg::Thing { concept, .. } = c.thing else { return dk() };
    let Some(kind) = kind_for(concept, me, g, true) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    let key = stock_key(kind, me.0);
    let Some(n) = g.soc.minds.state(me, key, now).and_then(|v| v.value) else { return dk() };
    let mut k = Content::new(Concept::Have);
    k.agent = Arg::Speaker;
    k.thing = Arg::Thing { concept, det: Det::Bare, referent: None };
    if n > 0 {
        k.qty = Some(n as u32);
    } else {
        k.neg = true;
    }
    let mut said = plan(Act::Assert, Some(k), Certainty::Sure, reg);
    let view = SpeakerView { minds: &g.soc.minds, who: me, now };
    match admit(&said, Some(Claim { key, value: Some(n) }), &view, &Intent::Sincere) {
        Admission::Refused(_) => dk(),
        adm => {
            // A figure told by a source not to be trusted is held as heard, not asserted.
            said.certainty = crate::admit::held_certainty(&said, &adm, &g.soc.minds, me);
            ctx.mention(RefKind::Person(me));
            Some((said, None, 3 + slow))
        }
    }
}

/// "I'll take two loaves" with no price open: a keeper who has none says so, one who does not
/// sell it says that, and one who sells it names the price first.
#[allow(clippy::too_many_arguments)]
fn unquoted(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let Some(kind) = kind_for(concept, me, g, true) else {
        return Some((no_have(concept, reg), None, 3 + slow));
    };
    if own_things(g, me, kind).is_empty() {
        return Some((no_have(concept, reg), None, 3 + slow));
    }
    price(me, asker, c, ctx, g, reg, slow, tr)
}

/// "I'll take it" or "yes" after a price: the sale, if the price still stands. `wanted` is the
/// count the buyer names ("two loaves"); the unit price of the quote is kept.
#[allow(clippy::too_many_arguments)]
fn buy(me: PersonId, asker: PersonId, wanted: Option<u32>, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Some(q) = g.quote.filter(|q| q.me == me && q.asker == asker) else {
        // "Yes" to nothing asked of them: nothing to say.
        return None;
    };
    let l = g.living?;
    let t = l.things.get(q.thing)?;
    let stock: u32 = own_things(g, me, t.kind).iter().map(|m| u32::from(m.1)).sum();
    let now_price = ask_for(t.kind, q.qty, stock, me, asker, g, tr);
    ctx.mention(RefKind::Thing(q.thing.0));
    let concept = concept_of(t.kind)?;
    let mut k = Content::new(Concept::Sell);
    k.agent = Arg::Speaker;
    k.thing = thing_arg(concept, Some(q.thing));
    // The count the buyer names, at the unit price of the quote; coins move once, for the lot.
    let n = if tr.organic { wanted.map_or(q.qty, |w| w.clamp(1, 99) as u16) } else { q.qty };
    let total = if n == q.qty { q.coins } else { q.coins / u32::from(q.qty.max(1)) * u32::from(n) };
    match now_price {
        None => {
            k.neg = true;
            Some((plan(Act::Refuse, Some(k), Certainty::Sure, reg), None, 3 + slow))
        }
        // A price the seller came down to stands (organic mode), if it is within the floor and the ask.
        Some(p) if if tr.organic { q.coins > p || q.coins < floor_of(p) } else { p != q.coins } => {
            Some((cost_plan(concept, q.thing, q.qty, p, reg), None, 3 + slow))
        }
        // "I only have two": the seller holds fewer than the buyer names.
        Some(_) if tr.organic && t.qty < n => {
            let mut h = Content::new(Concept::Have);
            h.agent = Arg::Speaker;
            h.qty = Some(u32::from(t.qty));
            Some((plan(Act::Refuse, Some(h), Certainty::Sure, reg), None, 3 + slow))
        }
        Some(_) if l.ledger.coins(crate::ledger::Account::Person(asker)) < total => {
            Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow))
        }
        // The seller closes the deal ("Here you are."), never repeating the buyer's acceptance.
        Some(_) if tr.organic => {
            k.neg = false;
            Some((plan(Act::Accept, Some(k), Certainty::Sure, reg), Some(Deed::Sell { thing: q.thing, qty: n, coins: total }), 2 + slow))
        }
        Some(_) => Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Sell { thing: q.thing, qty: q.qty, coins: q.coins }), 2 + slow)),
    }
}

#[allow(clippy::too_many_arguments)]
fn borrow(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, today: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let late = 6 + slow;
    let Arg::Thing { concept, .. } = c.thing else { return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow)) };
    let Some(kind) = kind_of(concept) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    let mine = own_things(g, me, kind);
    let mut k = Content::new(Concept::Lend);
    k.agent = Arg::Speaker;
    k.patient = Arg::Addressee;
    k.thing = Arg::Thing { concept, det: Det::The, referent: mine.first().map(|m| m.0 .0) };
    let held = g.living.and_then(|l| mine.iter().find(|m| l.things.get(m.0).is_some_and(|t| t.at == world::things::At::Held(me))).copied());
    let Some((id, _)) = held else {
        let mut h = Content::new(Concept::Have);
        h.agent = Arg::Speaker;
        h.thing = Arg::Thing { concept, det: Det::Bare, referent: None };
        h.neg = true;
        return Some((plan(Act::Assert, Some(h), Certainty::Sure, reg), None, 3 + slow));
    };
    ctx.mention(RefKind::Thing(id.0));
    let r = g.soc.minds.relation(me, asker);
    let trust = i32::from(r.trust) + i32::from(r.liking) / 2 + i32::from(r.familiarity) / 2 + g.projects.norms().loan_trust(me, asker, r.familiarity < 15) + promise_trust(g.soc, me, asker);
    let refuse = || {
        Some((plan(Act::Refuse, Some(k.clone()), Certainty::Sure, reg), None, late))
    };
    if needs_tool(me, kind, g) {
        return refuse();
    }
    if trust < 20 {
        return refuse();
    }
    let (Some(me_at), Some(asker_at)) = (g.stands.iter().find(|s| s.who == me), g.stands.iter().find(|s| s.who == asker)) else { return None };
    if me_at.place != asker_at.place || tiles(me_at, asker_at) > 1 {
        let mut come = Content::new(Concept::Come);
        come.agent = Arg::Addressee;
        return Some((plan(Act::Request, Some(come), Certainty::Sure, reg), None, late));
    }
    let until_day = day_of(&c.time, today);
    Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Lend { thing: id, until_day }), late))
}

/// What `me` has seen of `asker`'s word kept or broken, as points on the willingness to lend: from -20
/// (always broken) to +20 (always kept), nothing without evidence.
pub(crate) fn promise_trust(soc: &overmind::Society, me: PersonId, asker: PersonId) -> i32 {
    let (mean, _) = soc.minds.trust(me, asker, know::other::TrustDomain::Promise).estimate();
    (i64::from(mean.0 - 32768) * 40 / 65536) as i32
}

/// "I don't have one": a plain no for a thing of a kind nobody here keeps.
fn no_have(concept: Concept, reg: Register) -> SpeechPlan {
    let mut h = Content::new(Concept::Have);
    h.agent = Arg::Speaker;
    h.thing = Arg::Thing { concept, det: Det::Bare, referent: None };
    h.neg = true;
    plan(Act::Assert, Some(h), Certainty::Sure, reg)
}

/// How the road goes, said from the town's project state by one who knows of it.
fn status(me: PersonId, c: &Content, g: &Ground, reg: Register) -> SpeechPlan {
    let mut k = Content::new(Concept::Build);
    k.patient = Arg::Asked;
    k.thing = c.thing.clone();
    let seen = g.projects.list().iter().rev().find(|p| {
        let involved = p.proposer == me || p.pledges.iter().any(|pl| pl.who == me);
        involved || matches!(p.state, project::State::Working | project::State::Done | project::State::Stalled(_))
    });
    let Some(p) = seen else {
        k.neg = true;
        return plan(Act::Assert, Some(k), Certainty::Sure, reg);
    };
    k.qty = Some(p.done as u32);
    k.coins = Some(p.plan.len() as u32);
    if let project::State::Stalled(why) = p.state {
        let mut r = Content::new(Concept::Have);
        if let project::Stall::NoTool(t) = why {
            if let Some(cn) = concept_of(t) {
                r.thing = Arg::Thing { concept: cn, det: Det::Bare, referent: None };
            }
        }
        k.reason = Some(Box::new(r));
    }
    plan(Act::Assert, Some(k), Certainty::Sure, reg)
}

fn road(me: PersonId, c: &Content, g: &Ground, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let late = 6 + slow;
    let Some(l) = g.living else { return Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, late)) };
    let world = g.sim.world();
    let p = world.people.get(me.index())?;
    let entry = |id: kernel::PlaceId| world.places.get(id.index()).map(|x| x.entry);
    let trips: Vec<(world::Pos, world::Pos)> =
        if p.home != p.work { entry(p.home).zip(entry(p.work)).into_iter().collect() } else { Vec::new() };
    let needs = project::Projects::needs(&l.terrain, &trips);
    let mut road = Content::new(Concept::Need);
    road.agent = Arg::Speaker;
    road.thing = c.thing.clone();
    // An opinion carries its reason: whether they walk the route themselves.
    let walks = |neg: bool| {
        let mut r = Content::new(Concept::Go);
        r.agent = Arg::Speaker;
        r.place = c.place.clone();
        r.neg = neg;
        Box::new(r)
    };
    let Some(need) = needs.first() else {
        road.neg = true;
        road.reason = Some(walks(true));
        return Some((plan(Act::Assert, Some(road), Certainty::Sure, reg), None, late));
    };
    let same = |a: world::Pos, b: world::Pos| (a, b) == (need.from, need.to) || (a, b) == (need.to, need.from);
    let open = g.projects.list().iter().find(|pr| {
        let project::Kind::Road { from, to } = pr.kind;
        same(from, to) && !matches!(pr.state, project::State::Done | project::State::Abandoned(_))
    });
    match open {
        Some(_) if !g.projects.norms().cooperates(me) => Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, late)),
        Some(pr) => Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Support(pr.id)), late)),
        None => {
            // Agreeing is not pledging: they say they need it, and why.
            road.reason = Some(walks(false));
            Some((plan(Act::Assert, Some(road), Certainty::Sure, direct(reg)), None, late))
        }
    }
}

/// True when the body of a person is asleep.
pub fn asleep(g: &Ground, who: PersonId) -> bool {
    g.sim.bodies().get(who.index()).is_some_and(|b| b.activity == Activity::Sleep)
}

/// "Can you bring me some wheat?" (organic mode): the one asked answers by what they hold.
/// Nothing held: they say so (the reason). Held, and the asker is liked and known well
/// (`GIFT_LIKING`, `GIFT_FAMILIAR`): they give it. Otherwise they offer a lot at the trade rule's
/// price (`ask_for`), and the sale happens only when the asker accepts it.
#[allow(clippy::too_many_arguments)]
fn bring(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow)) };
    let Some(kind) = kind_for(concept, me, g, tr.organic) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    let l = g.living?;
    let mine = own_things(g, me, kind);
    let Some(&(id, lot)) = mine.iter().max_by_key(|m| (m.1, std::cmp::Reverse(m.0 .0))) else {
        return Some((no_have(concept, reg), None, 3 + slow));
    };
    let stock: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let count = c.qty.unwrap_or(LOT).clamp(1, u32::from(lot)) as u16;
    ctx.mention(RefKind::Thing(id.0));
    let rel = g.soc.minds.relation(me, asker);
    if rel.liking >= GIFT_LIKING && rel.familiarity >= GIFT_FAMILIAR && l.things.get(id).is_some_and(|t| t.qty >= count) {
        return Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Sell { thing: id, qty: count, coins: 0 }), 3 + slow));
    }
    match ask_for(kind, count, stock, me, asker, g, tr) {
        Some(coins) => Some((cost_plan(concept, id, count, coins, reg), None, 4 + slow)),
        None => Some((no_have(concept, reg), None, 3 + slow)),
    }
}

/// A price said to the one who is short of the thing (organic mode): taken when it is within
/// `CEILING` a unit and the coins are there, called too much when it is not, refused when the
/// coins are not. A price for a thing one has no use for is not answered.
#[allow(clippy::too_many_arguments)]
fn weigh_price(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let kind = match crate::motive::needed_kind(me, concept, g, now) {
        Some((kind, _)) => kind,
        None => crate::motive::hungry_for(me, concept, g)?,
    };
    let (coins, qty) = (c.coins?, c.qty.unwrap_or(1));
    let funds = g.living?.ledger.coins(crate::ledger::Account::Person(me));
    if coins > CEILING * qty {
        let mut k = Content::new(Concept::Buy);
        k.agent = Arg::Speaker;
        k.thing = Arg::Thing { concept: concept_of(kind)?, det: Det::The, referent: None };
        return Some((plan(Act::Refuse, Some(k), Certainty::Sure, reg), None, 3 + slow));
    }
    if funds < coins {
        return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow));
    }
    Some((plan(Act::Accept, None, Certainty::Sure, reg), None, 2 + slow))
}

/// Told what another holds (organic mode): one who is short of it asks the price of the amount
/// they lack; anyone else takes it in and says nothing.
fn ask_price(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let (_, lacking) = crate::motive::needed_kind(me, concept, g, now)?;
    let mut k = Content::new(Concept::Cost);
    k.thing = Arg::Thing { concept, det: Det::Bare, referent: None };
    let n = lacking.min(c.qty.unwrap_or(lacking)).max(1);
    k.qty = (n > 1).then_some(n);
    Some((plan(Act::AskWh(Wh::HowMuch), Some(k), Certainty::Sure, reg), None, 3 + slow))
}

