//! What a listener answers to a line they understood: only from what they
//!     if let Some(lost) = own.filter(|c| c.pred == Concept::Lose && c.place == Arg::None) {an know. Every answer is a speech plan (what to mean); the words come from
//! `lingua` with the speaker's own productive vocabulary. A deed is only
//! proposed here; the chat applies it through the ledger or the handling rules
//! when the reply is spoken. See docs/overmind.md, wave 5.

use kernel::{Fx, GameTime, PersonId, PlaceId, Unit};
use know::context::{Context, RefKind};
use lingua::english::say::{Np, Say};
use lingua::english::{
    Act, Analysis, Arg, Certainty, Concept, Content, Det, Reading, Register, SpeechPlan, Time, Utterance, Wh,
};
use overmind::affect::Relation;
use overmind::ask;
use world::items::Item;
use world::things::{Kind, Owner, ThingId};
use world::Activity;

use crate::answer::Said;
use crate::answers;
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
    /// Organic: a state the speaker says of themself leads to an offer (`Organic.infer`, `infer.rs`).
    pub infer: bool,
    /// Lying and challenge (`Organic.deceit`, `Organic.presume`, `deceit.rs`, `presume.rs`).
    pub og: crate::deceit::Og<'a>,
    pub open: &'a [Quote],
    /// How wary the one who answers is of the one asking, 0 to 100 (organic mode; zero otherwise).
    pub suspicion: i32,
    /// Whose names the one asking knows (sorted ids); `None` when it is not tracked and every name may be said.
    pub known: Option<&'a [u32]>,
    /// What the one who answers holds of the one asking (a name, a trade, ...): `PlayerFacts::of(me, asker)`.
    pub facts: &'a [crate::player_facts::Fact],
    /// The last line the one who answers said in this talk, as the plan that was worded: what "Repeat that." goes back to.
    pub again: Option<&'a SpeechPlan>,
    /// Packet OF: the ladder for a question with no answer, and repair that names the trouble.
    pub ladder: bool,
    pub repair: bool,
    /// Stage 9 organic flags: wider MCL memory, focus/givenness, and dynamic listening level.
    pub wide_memory: bool,
    pub focus_on: bool,
    pub listening: Option<u8>,
}

impl Trade<'_> {
    /// The old mode: nothing but the one quote the ground carries.
    pub const OLD: Trade<'static> = Trade { organic: false, infer: false, og: crate::deceit::Og::OFF, open: &[], suspicion: 0, known: None, facts: &[], again: None, ladder: false, repair: false, wide_memory: false, focus_on: false, listening: None };
}

/// What a listener says to one line: the plans of the parts, in the order of the sentences
/// answered (one part for most lines), the part that carries the deed, the deed, and the latency.
#[derive(Clone, Debug)]
pub struct Turn {
    pub plans: Vec<SpeechPlan>,
    pub main: usize,
    pub deed: Option<Deed>,
    pub latency: u32,
    /// The fingerprint of the context the reply was decided from; read by 3S9; in no hash.
    pub print: u64,
    /// The answer of each plan, in order: the operation `Say` of MCL beside the plan (3S7b).
    pub said: Vec<Said>,
    /// The lies this turn tells (packet OG); empty with the switch off; in no hash.
    pub lies: Vec<crate::deceit::Lied>,
}

impl Turn {
    /// A turn of `plans`, with its answer made for each (said to nobody in particular: `respond`
    /// sets the record spoken to).
    pub fn of(plans: Vec<SpeechPlan>, main: usize, deed: Option<Deed>, latency: u32) -> Turn {
        let said = plans.iter().map(|p| Said::of(p.clone(), None)).collect();
        Turn { plans, main, deed, latency, print: 0, said, lies: Vec::new() }
    }

    fn one(plan: SpeechPlan, deed: Option<Deed>, latency: u32) -> Turn {
        Turn::of(vec![plan], 0, deed, latency)
    }

    /// The part that carries the reply: the plan of the turn that the deed and the rules work on.
    pub fn plan(&self) -> &SpeechPlan {
        &self.plans[self.main]
    }
}

#[cfg(test)]
thread_local! {
    /// Every turn `respond` returned, with whether a person was faced (tests only).
    static TURNS: std::cell::RefCell<Vec<(Turn, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The number of the record of the person spoken to in the context of a decision: the record of
/// the speaker is 0, and the one faced follows it (3S6 never drops either).
pub const FACING_RECORD: u8 = 1;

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
pub(crate) fn direct(reg: Register) -> Register {
    if reg == Register::Curt {
        reg
    } else {
        Register::Plain
    }
}

fn plan(act: Act, content: Option<Content>, certainty: Certainty, register: Register) -> SpeechPlan {
    // Everything asserted here answers a question or gives an opinion: said straight.
    let register = if act == Act::Assert { direct(register) } else { register };
    // A line that says no event is the native bare line; a clause copied from a reading or from memory is
    // said by `Say`, so that either way the line has its own message (6L5).
    match content {
        None => Say::bare(act),
        Some(c) => Say::of_content(act, &c),
    }
    .certainty(certainty)
    .register(register)
    .plan()
}

/// "the X", with the number of the thing when the town knows it.
fn the(c: Concept, id: Option<ThingId>) -> Np {
    Np::Det(c, Det::The, id.map(|i| i.0))
}

/// A role copied from a reading, as the builder takes it (referents kept); `None` for an empty role.
fn np_of(a: &Arg) -> Option<Np> {
    Some(match a {
        Arg::None => return None,
        Arg::Unknown => Np::Unknown,
        Arg::Speaker => Np::Speaker,
        Arg::Addressee => Np::Addressee,
        Arg::Third(n) => Np::Third(*n),
        Arg::Name(s) => Np::Name(s.clone()),
        Arg::Thing { concept, det, referent } => Np::Det(*concept, *det, *referent),
        Arg::Asked => Np::Asked,
    })
}

fn tiles(a: &Stand, b: &Stand) -> i32 {
    (a.tile.x - b.tile.x).abs().max((a.tile.y - b.tile.y).abs())
}

/// How ready `me` is to talk, 0 to 100; steady at 60 while the affect model is off.
pub fn willing(me: PersonId, g: &Ground) -> u8 {
    g.soc.willing_to_talk(me, g.sim.tension(me)).unwrap_or(60)
}

/// Willingness points per 100 points of liking: a liked asker is easier to talk to, a disliked one harder.
pub const WILL_LIKING: i32 = 20;
/// Points per 100 of dependency on the asker (food, work or coin): one does not turn away a supplier.
pub const WILL_DEPENDENCY: i32 = 15;
/// The most points shared events add, reached at `SHARED_FULL` events lived together.
pub const WILL_SHARED: i32 = 10;
/// Shared events at which `WILL_SHARED` is whole.
pub const SHARED_FULL: i32 = 20;
/// Points taken per 100 of fear of the asker: one afraid of someone avoids them.
pub const WILL_FEAR: i32 = 25;
/// Points taken per 100 of hostility toward the asker.
pub const WILL_HOSTILITY: i32 = 40;
/// Points taken per 100 of resentment toward the asker.
pub const WILL_RESENTMENT: i32 = 30;

fn percent(u: Unit) -> i32 {
    u.0 as i32 * 100 / 65_535
}

fn points(f: Fx) -> i32 {
    f.0 * 100 / 65_536
}

/// What the relation adds to or takes from willingness to talk to its other (overmind.md 7.1).
pub fn relation_shift(r: &Relation) -> i32 {
    points(r.liking) * WILL_LIKING / 100 + percent(r.dependency) * WILL_DEPENDENCY / 100
        + i32::from(r.shared).min(SHARED_FULL) * WILL_SHARED / SHARED_FULL
        - percent(r.fear) * WILL_FEAR / 100
        - percent(r.hostility) * WILL_HOSTILITY / 100
        - percent(r.resentment) * WILL_RESENTMENT / 100
}

/// How ready `me` is to talk to `asker`, 0 to 100: the willingness of the moment moved by what
/// `me` holds toward `asker` (`relation_shift`). As `willing` while the affect model is off.
pub fn willing_toward(me: PersonId, asker: PersonId, g: &Ground) -> u8 {
    let base = i32::from(willing(me, g));
    match g.soc.relation_view(me, asker) {
        Some(r) => (base + relation_shift(&r)).clamp(0, 100) as u8,
        None => base as u8,
    }
}

/// Resentment (percent) from which `me` bears a grudge against the asker.
pub const GRUDGE_RESENTMENT: i32 = 60;
/// Hostility (percent) from which `me` bears a grudge against the asker.
pub const GRUDGE_HOSTILITY: i32 = 50;
/// Suspicion of the asker (0 to 100, `Trade::suspicion`) from which `me` bears a grudge.
pub const GRUDGE_SUSPICION: i32 = 60;
/// Anger or fear (percent) from which `me` is heated and answers shortly.
pub const HEATED_AT: u8 = 60;

/// Whether `me` bears a grudge against `asker` (a request is refused, a question answered curtly)
/// and whether `me` is heated by anger or fear (an answer is short).
pub fn stance(me: PersonId, asker: PersonId, g: &Ground, suspicion: i32) -> (bool, bool) {
    let grudge = suspicion >= GRUDGE_SUSPICION
        || g.soc.relation_view(me, asker).is_some_and(|r| percent(r.resentment) >= GRUDGE_RESENTMENT || percent(r.hostility) >= GRUDGE_HOSTILITY);
    let heated = g.soc.affect_of(me, g.sim.tension(me)).is_some_and(|a| a.percent(overmind::affect::Channel::Anger) >= HEATED_AT || a.percent(overmind::affect::Channel::Fear) >= HEATED_AT);
    (grudge, heated)
}

/// A feeling (percent) from which it shows in the manner: a short line, or a broken one.
pub const MANNER_AT: u8 = 60;
/// Anxiety (percent) from which the speech is broken by itself.
pub const BROKEN_AT: u8 = 80;
/// The points a trait moves the bar by: a short-tempered person (patience 30 or less) is short a
/// little sooner, a talkative one (gossip 70 or more) a little later.
pub const MANNER_TRAIT: u8 = 10;

/// What of a speaker's state shapes how a line is said (docs/overmind.md 7.1, packet 4S10): the
/// feelings that break or shorten speech, a body that is hungry, and the two traits of character
/// that lean the bar. Integers only, read from the state; it never changes what is meant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mood {
    pub anxiety: u8,
    pub fear: u8,
    pub anger: u8,
    pub sadness: u8,
    pub shame: u8,
    pub guilt: u8,
    pub hungry: bool,
    pub patience: u8,
    pub gossip: u8,
}

impl Mood {
    /// A speaker in no state: whole speech (affect off gives this too).
    pub const CALM: Mood = Mood { anxiety: 0, fear: 0, anger: 0, sadness: 0, shame: 0, guilt: 0, hungry: false, patience: 50, gossip: 50 };

    /// The mood of `me` now; calm when the affect model is off.
    pub fn of(me: PersonId, g: &Ground) -> Mood {
        use overmind::affect::Channel;
        let Some(a) = g.soc.affect_of(me, g.sim.tension(me)) else { return Mood::CALM };
        let c = g.sim.world().people.get(me.index()).map_or(world::character::Character::default(), |p| p.character);
        Mood {
            anxiety: a.percent(Channel::Anxiety),
            fear: a.percent(Channel::Fear),
            anger: a.percent(Channel::Anger),
            sadness: a.percent(Channel::Sadness),
            shame: a.percent(Channel::Shame),
            guilt: a.percent(Channel::Guilt),
            hungry: g.living.is_some_and(|l| l.hunger(me) > 70),
            patience: c.patience,
            gossip: c.gossip,
        }
    }

    /// The bar a feeling must reach to shorten speech, moved by the two traits.
    fn bar(&self) -> u8 {
        let mut bar = MANNER_AT;
        if self.patience <= 30 {
            bar -= MANNER_TRAIT;
        }
        if self.gossip >= 70 {
            bar += MANNER_TRAIT;
        }
        bar
    }

    /// The manner of this mood, in `register`: short (brevity is the number of causes, at most 3)
    /// when anxiety, fear, anger, sadness, shame or guilt reach the bar or the body is hungry, and
    /// broken when anxiety is 80 or more, or fear and anxiety are both at the bar. Calm gives the
    /// whole manner.
    pub fn manner(&self, register: Register) -> lingua::mcl::Manner {
        let bar = self.bar();
        let causes = [self.anxiety, self.fear, self.anger, self.sadness, self.shame.max(self.guilt)].iter().filter(|&&v| v >= bar).count() + usize::from(self.hungry);
        let broken = self.anxiety >= BROKEN_AT || (self.fear >= bar && self.anxiety >= bar);
        lingua::mcl::Manner { register: crate::answer::manner_register(register), brevity: causes.min(3) as u8, broken, cut_off: false }
    }
}

/// Patience points per 100 of liking and of obligation to the asker.
pub const PATIENCE_LIKING: i32 = 15;
pub const PATIENCE_OBLIGATION: i32 = 15;
/// Patience points lost per 100 of hostility, of resentment and of fear.
pub const PATIENCE_HOSTILITY: i32 = 30;
pub const PATIENCE_RESENTMENT: i32 = 25;
pub const PATIENCE_FEAR: i32 = 10;
/// Seconds of delay added per 100 of fear: one who fears postpones the answer.
pub const FEAR_DELAY_SECS: i32 = 4;
/// The most seconds patience moves a delay either way: the patient wait for the end of a line.
pub const PATIENCE_SECS: i32 = 2;
/// A line of at least this many words is long enough to be cut into.
pub const LONG_LINE: usize = 6;
/// Below this readiness (0 to 100) to cut in, a listener cuts into a long line.
pub const CUT_IN_BELOW: i32 = 45;
/// Interruption readiness points lost per 100 of hostility and of resentment, and gained per 100 of fear.
pub const CUT_HOSTILITY: i32 = 20;
pub const CUT_RESENTMENT: i32 = 15;
pub const CUT_FEAR: i32 = 30;

/// How `me` paces an answer to `asker`'s line: seconds more or less before it, and whether `me`
/// cuts into the line before it is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    pub delay: i32,
    pub cut_in: bool,
}

/// How patient `me` is with `asker`, 0 to 100 (steady at 70 with affect off).
pub fn patience_toward(me: PersonId, asker: PersonId, g: &Ground) -> i32 {
    let base = g.soc.patience(me, g.sim.tension(me)).map_or(70, i32::from);
    let Some(r) = g.soc.relation_view(me, asker) else { return base };
    (base + points(r.liking) * PATIENCE_LIKING / 100 + points(r.obligation) * PATIENCE_OBLIGATION / 100
        - percent(r.hostility) * PATIENCE_HOSTILITY / 100
        - percent(r.resentment) * PATIENCE_RESENTMENT / 100
        - percent(r.fear) * PATIENCE_FEAR / 100)
        .clamp(0, 100)
}

/// The pace of `me`'s answer to a line of `words` words from `asker` (overmind.md 7.1): a patient
/// listener waits out the line, an impatient one answers at once, one who fears postpones, and
/// one who is ready to cut in (anger, frustration, hostility, resentment) does so on a long line.
pub fn pace(me: PersonId, asker: PersonId, g: &Ground, words: usize) -> Pace {
    let Some(a) = g.soc.affect_of(me, g.sim.tension(me)) else { return Pace { delay: 0, cut_in: false } };
    let r = g.soc.relation_view(me, asker).unwrap_or_else(Relation::stranger);
    let patience = patience_toward(me, asker, g);
    let delay = (patience - 50) * PATIENCE_SECS / 50 + percent(r.fear) * FEAR_DELAY_SECS / 100;
    let ready = i32::from(a.interrupt_threshold()) - percent(r.hostility) * CUT_HOSTILITY / 100 - percent(r.resentment) * CUT_RESENTMENT / 100
        + percent(r.fear) * CUT_FEAR / 100;
    Pace { delay, cut_in: words >= LONG_LINE && ready < CUT_IN_BELOW }
}

fn register_for(me: PersonId, asker: PersonId, g: &Ground) -> Register {
    let w = willing_toward(me, asker, g);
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
    use world::things::{At, Lot, Operation};
    let Some(t) = l.things.get(thing).copied() else { return false };
    let (Owner::Place(place), Some(work)) = (t.owner, workplace(world, stands, me)) else { return false };
    if place != work || !matches!(l.things.root(thing), At::Room(r, _) if r == work) || qty == 0 || qty > t.qty {
        return false;
    }
    // The lot is checked first, by the one validator, as a take by the seller where they stand.
    let Some(stand) = stands.iter().copied().find(|s| s.who == me) else { return false };
    if handle::vet(world, &l.things, stand, &[], Operation::Take(Lot::Thing(thing, qty))).is_err() {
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

/// How many sentences of one line a turn answers.
pub const PARTS: usize = 3;

/// The most plans a turn holds, as many as the realizer words (`lingua::english::realize_many` takes
/// three): every answered sentence keeps its main plan, and the extra plans of a part (a next step
/// after an acknowledgement) fill what is left up to this many, earlier parts first.
pub const PLAN_CAP: usize = 3;

/// Answers a line `me` understood (or did not), as a turn of one plan or more, an optional deed
/// and a latency in game seconds. `ctx.owner` is the asker. `None` is silence.
/// `bias` is what the net adds to the willingness (zero without one).
///
/// In organic mode a line of several sentences is answered sentence by sentence, up to `PARTS`, in
/// the order said ("Hello. The bread costs 2 coins."); a sentence nothing can be said to is passed
/// over. An understood statement from the player is met with a reaction, never with silence.
pub fn respond(me: PersonId, heard: &Analysis, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    // The context of this decision, built and fingerprinted; the decision does not read it yet (3S6).
    let print = {
        let facing = ctx.owner.filter(|&a| a != me);
        let mut quotes = tr.open.to_vec();
        if let Some(q) = g.quote.filter(|q| !quotes.contains(q)) {
            quotes.push(q);
        }
        let suspicion = |o: PersonId| if Some(o) == facing { tr.suspicion } else { 0 };
        let input = crate::context::Input::of_ground(g, me, now, facing, crate::context::readings_of(heard), &quotes, &suspicion);
        crate::context::decide(&input)
    };
    let to = ctx.owner.filter(|&a| a != me).map(|_| FACING_RECORD);
    // A lie told in this decision is carried by the turn (packet OG); with the switch off nothing is collected.
    let told = std::cell::RefCell::new(Vec::new());
    let wrapped = Trade { og: crate::deceit::Og { out: tr.og.deceit.then_some(&told), ..tr.og }, ..*tr };
    let mut turn = respond_inner(me, heard, ctx, g, now, bias, &wrapped);
    if let Some(t) = turn.as_mut() {
        t.lies = told.into_inner();
        t.print = print;
        t.said = t.plans.iter().map(|p| Said::of(p.clone(), to)).collect();
        #[cfg(test)]
        TURNS.with(|c| c.borrow_mut().push((t.clone(), to.is_some())));
    }
    turn
}

fn respond_inner(me: PersonId, heard: &Analysis, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    if tr.organic && heard.sentences.len() >= 2 {
        let mut parts: Vec<Turn> = Vec::new();
        for r in heard.sentences.iter().take(PARTS) {
            let Some(part) = reply_to(me, heard, Some(r), false, ctx, g, now, bias, tr) else { continue };
            // One deed to a turn: a part that would do a second thing is left unsaid.
            if part.deed.is_some() && parts.iter().any(|p| p.deed.is_some()) {
                continue;
            }
            parts.push(part);
        }
        // Every sentence answered keeps its main plan; the extra plans of a part (a next step after
        // an acknowledgement) are dropped, last first, when the turn would pass `PLAN_CAP`.
        let mut spare = PLAN_CAP.saturating_sub(parts.len());
        let mut turn = Turn::of(Vec::new(), 0, None, 0);
        let mut carries = None;
        for part in parts {
            if part.deed.is_some() {
                carries = Some(turn.plans.len() + part.main);
                turn.deed = part.deed.clone();
            }
            turn.latency = turn.latency.max(part.latency);
            for (i, p) in part.plans.into_iter().enumerate() {
                if i <= part.main {
                    turn.plans.push(p);
                } else if spare > 0 {
                    spare -= 1;
                    turn.plans.push(p);
                }
            }
        }
        turn.main = carries.filter(|&i| i < turn.plans.len()).or_else(|| turn.plans.iter().position(|p| p.utt.act != Act::Greet)).unwrap_or(0);
        return (!turn.plans.is_empty()).then_some(turn);
    }
    reply_to(me, heard, heard.readings.first(), true, ctx, g, now, bias, tr)
}

/// The answer to one reading: the plan of `respond_one`, or for a statement of the player's that
/// the rules above leave unanswered, a reaction.
#[allow(clippy::too_many_arguments)]
fn reply_to(me: PersonId, heard: &Analysis, reading: Option<&Reading>, whole: bool, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    let said = respond_one(me, heard, reading, whole, ctx, g, now, bias, tr);
    if said.is_some() || !tr.organic {
        return said.map(|(p, d, l)| Turn::one(p, d, l));
    }
    let asker = ctx.owner.filter(|&a| a != me)?;
    let r = reading.filter(|r| r.utt.act == Act::Assert && r.confidence >= 50)?;
    let clear = !whole || (heard.unknown.is_empty() && heard.unsupported.is_none() && heard.missing.is_empty() && !heard.ambiguous_ref);
    let unknown = r.utt.content.as_ref().is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown));
    if !clear || unknown {
        return None;
    }
    let low_listening = tr.listening.is_some_and(|l| l < 30);
    let reg = if low_listening { Register::Curt } else { cooler(register_for(me, asker, g), tr.suspicion) };
    if tr.listening.is_some_and(|l| l >= 60) {
        if let Some(doubt_plan) = crate::listening::doubt_reply(me, asker, r, tr.listening.unwrap_or(100), tr.wide_memory, g, now, reg) {
            return Some(Turn::one(doubt_plan, None, 2 + slowness(me, g)));
        }
    }
    // A reaction is for the player only: residents do not acknowledge one another's statements.
    if asker.index() < g.sim.bodies().len() {
        return None;
    }
    if tr.wide_memory {
        let (msg, _) = lingua::english::speech::heard(r);
        let asks_tool = msg.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Tool"));
        if asks_tool {
            if let Some(p) = answers::combine::reply(me, asker, r, ctx, g, now, direct(reg)) {
                return Some(Turn::one(p, None, 3 + slowness(me, g)));
            }
        }
    }
    let w = (i16::from(willing_toward(me, asker, g)) + i16::from(bias) - tr.suspicion.clamp(0, 100) as i16 / 2).clamp(0, 100) as u8;
    let keeper = workplace(g.sim.world(), &g.stands, me).is_some_and(|p| g.stands.iter().any(|s| s.who == asker && s.place == Some(p)));
    let (grudge, heated) = stance(me, asker, g, tr.suspicion);
    // Never silence for an understood statement: one unwilling, with a grudge, heated or barely listening answers curtly.
    if (w < 25 && !keeper) || grudge || heated || low_listening {
        return Some(Turn::one(understood(Register::Curt), None, 2 + slowness(me, g)));
    }
    Some(react(me, asker, r.utt.content.as_ref(), ctx, g, reg, 2 + slowness(me, g), tr))
}

#[allow(clippy::too_many_arguments)]
fn respond_one(
    me: PersonId,
    heard: &Analysis,
    reading: Option<&Reading>,
    whole: bool,
    ctx: &mut Context,
    g: &Ground,
    now: GameTime,
    bias: i8,
    tr: &Trade,
) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let asker = ctx.owner.filter(|&a| a != me)?;
    let wary = tr.suspicion.clamp(0, 100) as i16;
    let w = (i16::from(willing_toward(me, asker, g)) + i16::from(bias) - wary / 2).clamp(0, 100) as u8;
    let (grudge, heated) = stance(me, asker, g, tr.suspicion);
    let low_listening = tr.listening.is_some_and(|l| l < 30);
    // A grudge, high-arousal anger or fear, or low listening (< 30) makes the answer short (register Curt).
    let reg = if grudge || heated || low_listening { Register::Curt } else { cooler(register_for(me, asker, g), tr.suspicion) };
    let slow = slowness(me, g);
    let today = now.day() as u32;
    let rel = g.soc.minds.relation(me, asker);
    // A line of several sentences is read by parts: what is unclear in another sentence does not unsettle this one.
    // The reader puts the place sought by "Where can I find the smith?" in the patient and reports the thing missing:
    // for that question of the place, the missing thing is no gap.
    let finds = tr.organic && reading.is_some_and(|r| answers::place::asks(r.utt.act, r.utt.content.as_ref()));
    let missing = |m: &[lingua::english::Role]| m.is_empty() || (finds && m.iter().all(|r| *r == lingua::english::Role::Thing));
    let clear = reading.is_some_and(|r| r.confidence >= 50)
        && (!whole
            || (heard.unknown.is_empty() && heard.unsupported.is_none() && missing(&heard.missing) && !heard.ambiguous_ref))
        && (whole
            || !reading.and_then(|r| r.utt.content.as_ref()).is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown)));
    // A reading that rests on a word known only by its class, or that has a role of no known thing, never
    // leads to a reply that commits (an acceptance, a refusal, a promise, a fact): it is asked about.
    let committing = |a: Act| matches!(a, Act::Assert | Act::Request | Act::Offer | Act::Propose | Act::Promise | Act::Accept | Act::Refuse | Act::Exclaim | Act::Warn);
    let guessed = reading.is_some_and(|r| {
        let unknown_role = r.utt.content.as_ref().is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown));
        (whole && !heard.class_only.is_empty() && lingua::english::rests_on_class(r.utt.act)) || (unknown_role && committing(r.utt.act))
    });
    let clear = clear && !guessed;
    ctx.mention(RefKind::Person(asker));
    // A keeper in their own shop, with the asker standing there, is addressed: they always answer.
    let keeper = tr.organic && workplace(g.sim.world(), &g.stands, me).is_some_and(|p| g.stands.iter().any(|s| s.who == asker && s.place == Some(p)));
    if tr.listening.is_some_and(|l| l < 50) && !heard.unknown.is_empty() {
        if w < 25 && !keeper {
            return None;
        }
        return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow));
    }
    if !clear {
        // Of several sentences, one that cannot be read is passed over: the others are answered.
        if !whole || (w < 25 && !keeper) {
            return None;
        }
        return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow));
    }
    let utt = &reading?.utt;
    let c = utt.content.as_ref();
    let sure = |act, content| plan(act, content, Certainty::Sure, reg);
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    // Packet OF: a question with no ready answer climbs the ladder (answers/fallback.rs); off, it is "I don't know."
    let no_answer = |old: SpeechPlan| if tr.ladder { answers::fallback::ladder(&answers::fallback::Lad { me, asker, now, reg, g, again: tr.again }, utt.act, c) } else { old };
    match utt.act {
        // A grudge refuses what is asked or offered, outright and curtly. The refusal is an answer: a keeper at
        // the counter who bears a grudge still says it to the face of the one who stands there.
        Act::Request | Act::Offer | Act::Propose if grudge => Some((plan(Act::Refuse, None, Certainty::Sure, Register::Curt), None, 2 + slow)),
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
        // Organic: thanks is met with "You're welcome", an apology with "No harm done", and "How are you?"
        // is answered from the person's needs and mood.
        Act::Thank if tr.organic => Some((welcome(reg), None, 1 + slow)),
        Act::Apologize if tr.organic => Some((forgive(reg), None, 1 + slow)),
        // Organic: the talk about the talk, "Repeat that.", "Are you sure?": from the last line said (answers/talk.rs).
        _ if tr.organic && answers::talk::asks(utt.act, c) && answers::talk::reply_with(&answers::talk::Ask { me, asker, now, reg, g, again: tr.again }, utt.act, c, tr.ladder).is_some() => {
            let ask = answers::talk::Ask { me, asker, now, reg, g, again: tr.again };
            Some((answers::talk::reply_with(&ask, utt.act, c, tr.ladder)?, None, 2 + slow))
        }
        // Organic: requests and commands decided from the state of the one asked, with a reason (answers/requests.rs).
        Act::Request if tr.organic && answers::requests::asks(utt.act, c) => {
            let ask = answers::requests::Ask { me, asker, now, reg: direct(reg), g, willing: w };
            let (said, deed) = answers::requests::reply(&ask, utt.act, c?)?;
            Some((said, deed, 3 + slow))
        }
        Act::AskWh(Wh::What)
            if tr.organic && c.is_some_and(|c| c.pred == Concept::Be && c.agent == Arg::Addressee && c.quality.is_some() && c.thing == Arg::None) =>
        {
            if w < 25 {
                return None;
            }
            Some((how_i_am(me, g, now, reg), None, 2 + slow))
        }
        // Organic: where a place or a person is, where to sleep or eat, what this place is called: from what the
        // listener knows (answers/place.rs); the other families of questions get their own arms beside it.
        Act::AskWh(Wh::Where | Wh::What) | Act::AskIf if tr.organic && answers::place::asks(utt.act, c) => {
            let ask = answers::place::Ask { me, asker, now, reg, g };
            if tr.wide_memory && answers::place::reply(&ask, utt.act, c?).is_none_or(|p| p.certainty == Certainty::DontKnow) {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    return Some((p, None, 3 + slow));
                }
            }
            let mut said = answers::place::reply_with(&ask, utt.act, c?, tr.ladder)?;
            said.register = direct(reg);
            Some((said, None, 3 + slow))
        }
        // Organic: who someone is, whether they are known, what is thought of them (answers/people.rs).
        Act::AskWh(Wh::Who) | Act::AskIf | Act::Request if tr.organic && answers::people::asks(utt.act, c) => {
            let ask = answers::people::Ask { me, asker, now, reg, g };
            if tr.wide_memory && answers::people::reply(&ask, utt.act, c?).is_none_or(|p| p.certainty == Certainty::DontKnow) {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    return Some((p, None, 3 + slow));
                }
            }
            let mut said = answers::people::reply_with(&ask, utt.act, c?, tr.ladder.then_some(tr.again))?;
            said.register = direct(reg);
            Some((said, None, 3 + slow))
        }
        // Organic: the time, the day, whether it is late, the season and the weather, from what the world models (answers/time.rs).
        Act::AskWh(Wh::What | Wh::When) | Act::AskIf if tr.organic && answers::time::asks(utt.act, c) => {
            let ask = answers::time::Ask { now, reg };
            let mut said = answers::time::reply_in(g.sim.world().params.seed, &ask, utt.act, c?)?;
            said.register = direct(reg);
            Some((said, None, 3 + slow))
        }
        // Organic: the one asked, about themselves: trade, home, workplace, kin (answers/own.rs).
        Act::AskWh(Wh::What | Wh::Where | Wh::HowMuch | Wh::Why) | Act::AskIf if tr.organic && answers::own::asks(utt.act, c) => {
            let ask = answers::own::Ask { me, asker, now, reg, g };
            let mut said = answers::own::reply(&ask, utt.act, c?)?;
            said.register = direct(reg);
            Some((said, None, 3 + slow))
        }
        // Organic: what happened, who needs help, what there is to do: from what the listener holds (answers/news.rs).
        Act::AskWh(Wh::What | Wh::Who) | Act::AskIf if tr.organic && answers::news::asks(utt.act, c) => {
            let ask = answers::news::Ask { me, asker, now, reg, g };
            let mut said = answers::news::reply(&ask, utt.act, c?)?;
            if tr.ladder && said.certainty == Certainty::DontKnow && c.is_some_and(|c| c.pred == Concept::Need) {
                said = answers::fallback::nobody_needs(reg);
            }
            said.register = direct(reg);
            Some((said, None, 3 + slow))
        }
        // "What is my name?": from what the asker told this resident (PlayerFacts or wide memory), never invented.
        Act::AskWh(Wh::What | Wh::Who) if tr.organic && c.is_some_and(|c| c.pred == Concept::Name && c.owner == Arg::Speaker) => {
            if tr.wide_memory {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    return Some((p, None, 2 + slow));
                }
            }
            Some((told_name(tr.facts, reg, dont_know), None, 2 + slow))
        }
        // "Do you know my name?" / "Do you remember my name?": the name the asker told, if held (the name is the thing).
        Act::AskIf if tr.organic && c.is_some_and(|c| matches!(c.pred, Concept::Know | Concept::Remember) && c.agent == Arg::Addressee && matches!(c.thing, Arg::Thing { concept: Concept::Name, .. })) => {
            if tr.wide_memory {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    return Some((p, None, 2 + slow));
                }
            }
            Some((told_name(tr.facts, reg, dont_know), None, 2 + slow))
        }
        // "What do I do for a living?": the trade the asker told.
        Act::AskWh(Wh::What) if tr.organic && c.is_some_and(|c| c.pred == Concept::Do && c.agent == Arg::Speaker && c.thing == Arg::Asked) => {
            if tr.wide_memory {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    return Some((p, None, 2 + slow));
                }
            }
            Some((told_trade(tr.facts, reg, dont_know), None, 2 + slow))
        }
        Act::Thank | Act::Apologize => Some((sure(Act::Accept, None), None, 1 + slow)),
        Act::AskWh(Wh::What | Wh::Who) if c.is_some_and(|c| c.pred == Concept::Name && c.owner == Arg::Addressee) => {
            let who = g.sim.world().people.get(me.index())?;
            let sociable = u32::from(who.temperament.sociability.0) * 100 / 65_535 >= 35;
            if w >= 45 && (rel.familiarity >= 10 || sociable) {
                let said = Say::new(Act::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(who.name.clone())).register(direct(reg));
                Some((answers::Said::said(said), None, 2 + slow))
            } else {
                Some((plan(Act::Refuse, None, Certainty::Sure, Register::Curt), None, 2 + slow))
            }
        }
        Act::AskWh(Wh::Whose) => whose(me, c?, ctx, g, reg, slow),
        Act::AskIf if c.is_some_and(|c| c.pred == Concept::Have) => have(me, asker, now, c?, ctx, g, reg, slow, tr),
        Act::AskWh(Wh::HowMuch) | Act::Request
            if c.is_some_and(|c| matches!(c.pred, Concept::Cost | Concept::Buy | Concept::Give | Concept::Take) || (c.pred == Concept::Sell && c.agent == Arg::Addressee && matches!(c.thing, Arg::Thing { concept, .. } if kind_for(concept, me, g, tr.organic).is_some()))) =>
        {
            // "How much would you give me for a hide?": the asker offers to sell (packets OG): what the resident would pay.
            if tr.og.on() && utt.act == Act::AskWh(Wh::HowMuch) {
                if let Some(said) = sell_offer(me, c?, g, now, reg, slow) {
                    return Some(said);
                }
            }
            price(me, asker, c?, ctx, g, reg, slow, tr)
        }
        Act::Promise if c.is_some_and(|c| c.pred == Concept::Take) => {
            let wanted = c.and_then(|c| c.qty);
            if tr.organic && open_quote(g, me, asker).is_none() {
                return unquoted(me, asker, c?, ctx, g, reg, slow, tr);
            }
            // "I'll take the cheaper one": the reader has named the thing, and its price is the one open
            let named = c.and_then(|c| match c.thing {
                Arg::Thing { referent: Some(r), .. } => tr.open.iter().find(|q| q.thing.0 == r && q.me == me && q.asker == asker).copied(),
                _ => None,
            });
            match named {
                Some(q) if g.quote != Some(q) => buy(me, asker, wanted, ctx, &g.with_quote(Some(q)), reg, slow, tr),
                _ => buy(me, asker, wanted, ctx, g, reg, slow, tr),
            }
        }
        // "Here you are." or "Yes" with no price open (the deal is done, or none was asked): a word to the
        // player, never silence; the villagers do not thank one another.
        // Packet OF: "Yes." or "No." to the question back of the ladder is its answer, never "I see.".
        Act::Accept | Act::Refuse if tr.ladder && c.is_none() && answers::fallback::asked_question_back(tr.again) && open_quote(g, me, asker).is_none() => {
            let lad = answers::fallback::Lad { me, asker, now, reg, g, again: tr.again };
            Some((answers::fallback::answer_back(&lad, utt.act == Act::Accept)?, None, 2 + slow))
        }
        Act::Accept => buy(me, asker, None, ctx, g, reg, slow, tr).or_else(|| {
            // "Here you are." closes a deal, and is thanked; an "Ok." with nothing open is a short acknowledgement, or no word.
            let dealt = tr.again.is_some_and(|p| {
                matches!(p.utt.act, Act::Accept | Act::Offer | Act::Thank)
                    || crate::line::has_pred(p, &[Concept::Sell, Concept::Cost, Concept::Give, Concept::Bring, Concept::Lend, Concept::Pay])
            });
            if tr.organic && !dealt {
                let ask = answers::talk::Ask { me, asker, now, reg, g, again: tr.again };
                return answers::talk::acknowledge(&ask, false).map(|p| (p, None, 1 + slow));
            }
            (asker.index() >= g.sim.bodies().len()).then(|| (sure(Act::Thank, None), None, 2 + slow))
        }),
        Act::Refuse if tr.organic && c.is_none() && open_quote(g, me, asker).is_none() => {
            let ask = answers::talk::Ask { me, asker, now, reg, g, again: tr.again };
            answers::talk::acknowledge(&ask, true).map(|p| (p, None, 1 + slow))
        }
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
        // "Lend me ten coins.": a refusal that says why (what is held is the ledger's, not invented).
        Act::Request if c.is_some_and(|c| c.pred == Concept::Lend && c.coins.is_some()) => {
            Some((lend_refusal(me, c?, g, reg), None, 3 + slow))
        }
        Act::Request if c.is_some_and(|c| c.pred == Concept::Borrow || (c.pred == Concept::Lend && c.coins.is_none() && matches!(c.thing, Arg::Thing { .. }))) => borrow(me, asker, c?, ctx, g, reg, slow, today),
        Act::Propose if c.is_some_and(|c| c.pred == Concept::Build) => road(me, c?, g, reg, slow),
        Act::Promise if c.is_some_and(|c| c.agent == Arg::Speaker && matches!(c.pred, Concept::Bring | Concept::Give)) => {
            let k = c?.clone();
            let due = day_of(&k.time, today);
            Some((sure(Act::Thank, None), Some(Deed::Promise { what: k, due_day: due }), 3 + slow))
        }
        Act::AskWh(Wh::What) if c.is_some_and(|c| c.pred == Concept::Build && c.patient == Arg::Asked) => {
            Some((status(me, c?, g, reg), None, 3 + slow))
        }
        // Organic: a yes-or-no question about what the listener was told is answered from their memory (lingua.md
        // 13.7, section 4); nothing held that covers it is "I don't know", as before.
        Act::AskIf if tr.organic => {
            let known = crate::hear::met(&g.sim.world().people, &g.soc.minds, me);
            let h = crate::hear::Hearing { listener: me, speaker: asker, trust: rel.trust, now, known: &known };
            if let Some((content, certainty)) = reading.and_then(|r| crate::hear::recall_plan(r, &h, &g.soc.minds)) {
                return Some((plan(Act::Assert, Some(content), certainty, reg), None, 3 + slow));
            }
            if tr.wide_memory {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    return Some((p, None, 3 + slow));
                }
            }
            Some((no_answer(dont_know(reg)), None, 3 + slow))
        }
        Act::AskWh(_) | Act::AskIf => {
            if tr.wide_memory {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    return Some((p, None, 3 + slow));
                }
            }
            Some((no_answer(dont_know(reg)), None, 3 + slow))
        }
        // Organic: a request to bring a thing is answered with an offer, a gift or the reason it cannot be met.
        Act::Request if tr.organic && c.is_some_and(|c| c.pred == Concept::Bring && c.patient == Arg::Speaker) => bring(me, asker, c?, ctx, g, reg, slow, tr),
        // Organic: a price said to one who is short of the thing is taken or called too much; what another says it holds
        // is taken in, and a buyer asks its price. An understood statement is never answered with "Pardon?".
        Act::Assert if tr.organic && c.is_some_and(|c| c.pred == Concept::Cost && c.coins.is_some()) => weigh_price(me, c?, g, now, reg, slow),
        Act::Assert if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && !c.neg) => ask_price(me, c?, g, now, reg, slow),
        // "Can I have bread?": a request to have a thing is the buyer's question of the price (as "Give me bread.").
        Act::Request if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && matches!(c.thing, Arg::Thing { .. })) => {
            price(me, asker, c?, ctx, g, reg, slow, tr)
        }
        // A request that parsed but nothing grounds is refused with the reason the hour or the body gives; with none, the
        // resident says they did not understand it (F5c step 3): nothing is refused for no reason.
        Act::Request if tr.organic && w >= 25 => {
            let ask = answers::requests::Ask { me, asker, now, reg: direct(reg), g, willing: w };
            match c.and_then(|c| answers::requests::generic_refusal(&ask, c)) {
                Some(p) => Some((p, None, 3 + slow)),
                // A request to part with goods is refused as before; any other that nothing grounds is not understood.
                None if c.is_some_and(|c| matches!(c.pred, Concept::Sell | Concept::Lend | Concept::Give)) => Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)),
                None => Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 3 + slow)),
            }
        }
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
    let mut say = Say::new(Act::Assert, Concept::Own).thing(the(concept, Some(id)));
    match t.owner {
        Owner::Person(p) if p == me => say = say.agent(Np::Speaker),
        Owner::Person(p) if household(g, me, p) => {
            let name = g.sim.world().people.get(p.index())?.name.clone();
            say = say.agent(Np::Name(name));
        }
        // Whose a thing is, is not shown to anyone outside the owner's household.
        _ => return Some((unsure(reg), None, 3 + slow)),
    }
    Some((answers::Said::said(say.register(direct(reg))), None, 3 + slow))
}

#[allow(clippy::too_many_arguments)]
fn have(me: PersonId, asker: PersonId, now: GameTime, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let organic = tr.organic;
    let Arg::Thing { concept, .. } = c.thing else { return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow)) };
    let Some(kind) = kind_for(concept, me, g, organic) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    if g.living.is_none() {
        return Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, 3 + slow));
    }
    let mine = own_things(g, me, kind);
    if let Some(p) = crate::deceit::lie(me, asker, now, g, &tr.og, kind, concept, &mine, reg) {
        return Some((p, None, 3 + slow));
    }
    let stock: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let mut say = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept));
    if let Some(&(id, _)) = mine.first() {
        ctx.mention(RefKind::Thing(id.0));
        say = say.thing(Np::Det(concept, Det::Bare, Some(id.0))).qty(stock);
    } else {
        say = say.no();
    }
    Some((say.register(direct(reg)).plan(), None, 3 + slow))
}

/// The thing a price is asked of: named, or the last thing spoken of.
fn priced(me: PersonId, c: &Content, ctx: &Context, g: &Ground, organic: bool, focus_on: bool) -> Option<(ThingId, Kind, Concept)> {
    let l = g.living?;
    let by_id = |id: u32| l.things.get(ThingId(id)).map(|t| (t.id, t.kind));
    let (id, kind) = match &c.thing {
        Arg::Thing { referent: Some(id), .. } => by_id(*id)?,
        Arg::Thing { concept, .. } => {
            let kind = kind_for(*concept, me, g, organic)?;
            (own_things(g, me, kind).first()?.0, kind)
        }
        _ if focus_on => match ctx.resolve_scored(know::context::RefFilter::ThingOrKind) {
            know::context::Resolve::One(RefKind::Thing(id)) => by_id(id)?,
            know::context::Resolve::One(RefKind::Kind(kc)) => {
                let kind = *crate::concepts::things_of_mcl(kc)
                    .iter()
                    .find(|&&k| !own_things(g, me, k).is_empty())?;
                (own_things(g, me, kind).first()?.0, kind)
            }
            know::context::Resolve::Ambiguous(_) => return None,
            _ => match ctx.resolve(Some(false)) {
                know::context::Resolve::One(RefKind::Thing(id)) => by_id(id)?,
                _ => return None,
            },
        },
        _ => match ctx.resolve(Some(false)) {
            know::context::Resolve::One(RefKind::Thing(id)) => by_id(id)?,
            _ => return None,
        },
    };
    Some((id, kind, concept_of(kind)?))
}

fn is_thing_in_focus(c: &Content, id: ThingId, concept: Concept, ctx: &Context) -> bool {
    use know::context::Givenness;
    if matches!(c.thing, Arg::Third(2) | Arg::None | Arg::Thing { referent: Some(_), .. }) {
        return true;
    }
    if ctx.turn < 2 {
        return false;
    }
    let mcl_c = concept.mcl();
    if ctx.givenness(RefKind::Thing(id.0)) == Givenness::InFocus
        || ctx.givenness(RefKind::Kind(mcl_c)) == Givenness::InFocus
    {
        return true;
    }
    let has_self = ctx
        .referents()
        .iter()
        .any(|r| r.kind == RefKind::Thing(id.0) && ctx.turn.saturating_sub(r.turn) <= 1);
    let has_other_recent = ctx.referents().iter().any(|r| {
        ctx.turn.saturating_sub(r.turn) <= 2
            && match r.kind {
                RefKind::Thing(other) => other != id.0,
                RefKind::Kind(kc) => {
                    kc != mcl_c
                        && matches!(
                            lingua::mcl::legend::get(kc).map(|e| e.class),
                            Some(
                                lingua::mcl::legend::Class::Thing
                                    | lingua::mcl::legend::Class::Material
                                    | lingua::mcl::legend::Class::Animal
                            )
                        )
                }
                RefKind::Person(_) | RefKind::Place(_) => false,
            }
    });
    has_self && !has_other_recent
}

#[allow(clippy::too_many_arguments)]
fn price(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let dk = |reg| Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, 3 + slow));
    let Some((id, kind, concept)) = priced(me, c, ctx, g, tr.organic, tr.focus_on) else {
        // A thing the language names and a seller who holds none: "I don't have bread.", as `have` says it.
        if let Arg::Thing { concept, referent: None, .. } = c.thing {
            if let Some(kind) = kind_for(concept, me, g, tr.organic) {
                if g.living.is_some() && own_things(g, me, kind).is_empty() {
                    return Some((no_have(concept, reg), None, 3 + slow));
                }
            }
        }
        // A thing the town keeps no stock of ("water"): the seller says they have none, not that they do not know.
        if let Arg::Thing { concept, referent: None, .. } = c.thing {
            if tr.organic && g.living.is_some() && kind_for(concept, me, g, tr.organic).is_none() && concept != Concept::Thing && !(c.pred == Concept::Buy && c.agent == Arg::Addressee) {
                return Some((no_have(concept, reg), None, 3 + slow));
            }
        }
        return dk(reg);
    };
    // Packet OG: a request that rests on what the asker could not know is challenged; an asker may be lied to.
    if tr.og.on() && g.quote.is_none_or(|q| !(q.me == me && q.asker == asker)) {
        let now = g.sim.now();
        let named = !matches!(c.thing, Arg::Thing { referent: None, .. });
        if let Some(p) = crate::presume::challenge(me, asker, now, g, &tr.og, id, kind, concept, named, reg) {
            return Some((p, None, 3 + slow));
        }
        if let Some(p) = crate::deceit::lie(me, asker, now, g, &tr.og, kind, concept, &own_things(g, me, kind), reg) {
            return Some((p, None, 4 + slow));
        }
    }
    let stock: u32 = own_things(g, me, kind).iter().map(|m| u32::from(m.1)).sum();
    let count = c.qty.unwrap_or(1).clamp(1, 99) as u16;
    let in_focus = tr.focus_on && count == 1 && is_thing_in_focus(c, id, concept, ctx);
    ctx.mention(RefKind::Thing(id.0));
    let quote = ask_for(kind, count, stock, me, asker, g, tr);
    let Some(coins) = quote else {
        let said = Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).thing(the(concept, Some(id))).no().register(direct(reg)).plan();
        return Some((said, None, 4 + slow));
    };
    Some((cost_plan_with(concept, id, count, coins, reg, in_focus), None, 4 + slow))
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
    cost_plan_with(concept, thing, qty, coins, reg, false)
}

fn cost_plan_with(concept: Concept, thing: ThingId, qty: u16, coins: u32, reg: Register, as_it: bool) -> SpeechPlan {
    let item_np = if as_it && qty == 1 {
        Np::It(concept, thing.0)
    } else {
        the(concept, Some(thing))
    };
    Say::new(Act::Assert, Concept::Cost).thing(item_np).coins(coins).qty_if((qty > 1).then_some(u32::from(qty))).register(direct(reg)).plan()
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
            let said = if tr.organic {
                Say::new(Act::Accept, Concept::Sell).agent(Np::Speaker).thing(the(concept, Some(q.thing))).register(reg).plan()
            } else {
                plan(Act::Accept, None, Certainty::Sure, reg)
            };
            Some((said, Some(Deed::Sell { thing: q.thing, qty: q.qty, coins: price }), 2 + slow))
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
    let held = |certainty| {
        let s = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).certainty(certainty).register(direct(reg));
        if n > 0 { s.qty(n as u32) } else { s.no() }.plan()
    };
    let mut said = held(Certainty::Sure);
    let view = SpeakerView { minds: &g.soc.minds, who: me, now };
    match admit(&said, Some(Claim { key, value: Some(n) }), &view, &Intent::Sincere) {
        Admission::Refused(_) => dk(),
        adm => {
            // A figure told by a source not to be trusted is held as heard, not asserted.
            said = held(crate::admit::held_certainty(&said, &adm, &g.soc.minds, me));
            ctx.mention(RefKind::Person(me));
            Some((said, None, 3 + slow))
        }
    }
}

/// "I'll take two loaves" with no price open: a keeper who has none says so, one who does not
/// sell it says that, and one who sells it names the price first.
#[allow(clippy::too_many_arguments)]
fn unquoted(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else {
        return Some((Say::new(Act::Clarify, Concept::Be).thing(Np::Asked).register(reg).plan(), None, 2 + slow));
    };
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
    let sell = |act| Say::new(act, Concept::Sell).agent(Np::Speaker).thing(the(concept, Some(q.thing))).register(reg);
    // The count the buyer names, at the unit price of the quote; coins move once, for the lot.
    let n = if tr.organic { wanted.map_or(q.qty, |w| w.clamp(1, 99) as u16) } else { q.qty };
    let total = if n == q.qty { q.coins } else { q.coins / u32::from(q.qty.max(1)) * u32::from(n) };
    match now_price {
        None => {
            Some((sell(Act::Refuse).no().plan(), None, 3 + slow))
        }
        // A price the seller came down to stands (organic mode), if it is within the floor and the ask.
        Some(p) if if tr.organic { q.coins > p || q.coins < floor_of(p) } else { p != q.coins } => {
            Some((cost_plan(concept, q.thing, q.qty, p, reg), None, 3 + slow))
        }
        // "I only have two": the seller holds fewer than the buyer names.
        Some(_) if tr.organic && t.qty < n => {
            Some((Say::new(Act::Refuse, Concept::Have).agent(Np::Speaker).qty(u32::from(t.qty)).register(reg).plan(), None, 3 + slow))
        }
        Some(_) if l.ledger.coins(crate::ledger::Account::Person(asker)) < total => {
            Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow))
        }
        // The seller closes the deal ("Here you are."), never repeating the buyer's acceptance.
        Some(_) if tr.organic => {
            Some((sell(Act::Accept).plan(), Some(Deed::Sell { thing: q.thing, qty: n, coins: total }), 2 + slow))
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
    let lend = Say::new(Act::Refuse, Concept::Lend).agent(Np::Speaker).patient(Np::Addressee).thing(Np::Det(concept, Det::The, mine.first().map(|m| m.0 .0))).register(reg);
    let held = g.living.and_then(|l| mine.iter().find(|m| l.things.get(m.0).is_some_and(|t| t.at == world::things::At::Held(me))).copied());
    let Some((id, _)) = held else {
        return Some((no_have(concept, reg), None, 3 + slow));
    };
    ctx.mention(RefKind::Thing(id.0));
    let r = g.soc.minds.relation(me, asker);
    let trust = i32::from(r.trust) + i32::from(r.liking) / 2 + i32::from(r.familiarity) / 2 + g.projects.norms().loan_trust(me, asker, r.familiarity < 15) + promise_trust(g.soc, me, asker);
    let refuse = || {
        Some((lend.plan(), None, late))
    };
    if needs_tool(me, kind, g) {
        return refuse();
    }
    if trust < 20 {
        return refuse();
    }
    let (Some(me_at), Some(asker_at)) = (g.stands.iter().find(|s| s.who == me), g.stands.iter().find(|s| s.who == asker)) else { return None };
    if me_at.place != asker_at.place || tiles(me_at, asker_at) > 1 {
        return Some((Say::new(Act::Request, Concept::Come).agent(Np::Addressee).register(reg).plan(), None, late));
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

/// "I won't lend you 10 coins because I have N coins": the refusal of a loan of coins, with the real purse as the reason.
fn lend_refusal(me: PersonId, c: &Content, g: &Ground, reg: Register) -> SpeechPlan {
    let held = g.living.map_or(0, |l| l.ledger.coins(crate::ledger::Account::Person(me)));
    Say::new(Act::Refuse, Concept::Lend)
        .agent(Np::Speaker)
        .patient(Np::Addressee)
        .coins(c.coins.unwrap_or(0))
        .because(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).coins(held))
        .register(reg)
        .plan()
}

/// "I don't have one": a plain no for a thing of a kind nobody here keeps.
fn no_have(concept: Concept, reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).no().register(direct(reg)).plan()
}

/// How the road goes, said from the town's project state by one who knows of it, in lines the composer words
/// from their own message (6L8; the old realizer's status idiom is gone): "I don't know of a road.", "The road
/// has not been started.", "The road has 12 of its 40 tiles.", "The road is ready.", "The road is not ready,
/// because they don't have a hammer."
fn status(me: PersonId, c: &Content, g: &Ground, reg: Register) -> SpeechPlan {
    let kind = match &c.thing {
        Arg::Thing { concept, .. } => *concept,
        _ => Concept::Road,
    };
    let seen = g.projects.list().iter().rev().find(|p| {
        let involved = p.proposer == me || p.pledges.iter().any(|pl| pl.who == me);
        involved || matches!(p.state, project::State::Working | project::State::Done | project::State::Stalled(_))
    });
    let Some(p) = seen else {
        return Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::A(kind)).no().register(direct(reg)).plan();
    };
    let (done, all) = (p.done as u32, p.plan.len() as u32);
    let ready = || Say::new(Act::Assert, Concept::Be).agent(Np::The(kind)).quality(lingua::english::Quality::Ready);
    let say = if let project::State::Stalled(why) = p.state {
        let mut r = Say::new(Act::Assert, Concept::Have).agent(Np::They).no();
        if let project::Stall::NoTool(t) = why {
            if let Some(cn) = concept_of(t) {
                r = r.thing(Np::A(cn));
            }
        }
        ready().no().because(r)
    } else if all > 0 && done >= all {
        ready()
    } else if done == 0 {
        Say::new(Act::Assert, Concept::Start)
            .agent(Np::Unknown)
            .thing(Np::The(kind))
            .verb_group(Some(lingua::mcl::Tense::Now), Some(lingua::mcl::Aspect::Done), lingua::mcl::Modality::None)
            .no()
    } else {
        Say::new(Act::Assert, Concept::Have).agent(Np::The(kind)).thing(Np::Name(format!("{done} of its {all} tiles")))
    };
    say.register(direct(reg)).plan()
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
    let mut road = Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).register(direct(reg));
    if let Some(n) = np_of(&c.thing) {
        road = road.thing(n);
    }
    // An opinion carries its reason: whether they walk the route themselves.
    let walks = |neg: bool| {
        let mut r = Say::new(Act::Assert, Concept::Go).agent(Np::Speaker).negated(neg);
        if let Some(n) = np_of(&c.place) {
            r = r.place(n);
        }
        r
    };
    let Some(need) = needs.first() else {
        return Some((road.no().because(walks(true)).plan(), None, late));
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
            Some((road.because(walks(false)).plan(), None, late))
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
    // Packet OG: a dishonest resident may put off or deny one it dislikes who asks for a scarce thing.
    if let Some(p) = crate::deceit::lie(me, asker, g.sim.now(), g, &tr.og, kind, concept, &mine, reg) {
        return Some((p, None, 3 + slow));
    }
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
        let said = Say::new(Act::Refuse, Concept::Buy).agent(Np::Speaker).thing(Np::The(concept_of(kind)?)).register(reg).plan();
        return Some((said, None, 3 + slow));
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
    let n = lacking.min(c.qty.unwrap_or(lacking)).max(1);
    Some((Say::new(Act::AskWh(Wh::HowMuch), Concept::Cost).thing(Np::Bare(concept)).qty_if((n > 1).then_some(n)).register(reg).plan(), None, 3 + slow))
}


/// "You are welcome": the answer to thanks, warmer or shorter by the register.
fn welcome(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::HelpV).agent(Np::Speaker).patient(Np::Addressee).register(reg).plan()
}

/// "No harm done": the answer to an apology.
fn forgive(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(Np::Dummy).quality(lingua::english::Quality::Fine).register(reg).plan()
}

/// How `me` is, said from what is true of them now: an empty stomach first, then the late hour,
/// then a troubled mind; else well.
/// The fact of `kind` the asker told and that is held (30 per cent or more), the newest.
fn held(facts: &[crate::player_facts::Fact], kind: crate::player_facts::Kind) -> Option<&crate::player_facts::Fact> {
    facts.iter().filter(|f| f.said.kind == kind && f.percent >= 30).max_by_key(|f| f.acquired)
}

/// "Your name is Ada.", from the name the asker told; "I don't know." when none was told.
fn told_name(facts: &[crate::player_facts::Fact], reg: Register, dk: impl Fn(Register) -> SpeechPlan) -> SpeechPlan {
    match held(facts, crate::player_facts::Kind::Name) {
        Some(f) => answers::Said::said(Say::new(Act::Assert, Concept::Name).owner(Np::Addressee).thing(Np::Name(f.said.text.clone())).register(direct(reg))),
        None => dk(reg),
    }
}

/// "You are a cook.", from the trade the asker told; "I don't know." when none was told.
fn told_trade(facts: &[crate::player_facts::Fact], reg: Register, dk: impl Fn(Register) -> SpeechPlan) -> SpeechPlan {
    match held(facts, crate::player_facts::Kind::Trade).and_then(|f| f.said.concept) {
        Some(trade) => answers::Said::said(Say::new(Act::Assert, Concept::Be).agent(Np::Addressee).thing(Np::A(trade)).register(direct(reg))),
        None => dk(reg),
    }
}

fn how_i_am(me: PersonId, g: &Ground, now: GameTime, reg: Register) -> SpeechPlan {
    let hour = (now.0 % GameTime::DAY) / GameTime::HOUR;
    let reg = direct(reg);
    let want = |c: Concept| Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(c)).register(reg).plan();
    if g.living.is_some_and(|l| l.hunger(me) > 70) {
        want(Concept::Eat)
    } else if !(5..22).contains(&hour) {
        want(Concept::Sleep)
    } else if g.sim.tension(me).anxiety.0 >= 32_768 {
        Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(Concept::Help)).register(reg).plan()
    } else {
        let quality = if reg == Register::Curt { lingua::english::Quality::Fine } else { lingua::english::Quality::Well };
        Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(quality).register(reg).plan()
    }
}

/// The concept of a person's trade, when the language has a word for it.
fn trade_concept(trade: &str) -> Option<Concept> {
    Some(match trade {
        "smith" => Concept::Smith,
        "farmer" => Concept::Farmer,
        "carpenter" => Concept::Builder,
        "cook" => Concept::Cook,
        "warden" => Concept::Guard,
        "keeper" => Concept::Trader,
        _ => return None,
    })
}

/// A person as the player may be told of them: by name when the player knows it, else by trade.
fn person_arg(g: &Ground, tr: &Trade, who: PersonId) -> Option<Np> {
    let p = g.sim.world().people.get(who.index())?;
    if tr.known.is_none_or(|k| k.binary_search(&who.0).is_ok()) {
        return Some(Np::Name(p.name.clone()));
    }
    Some(Np::The(trade_concept(&p.trade)?))
}

/// Who, as the world stands, needs a hand: the one who stays at a place while the other worker keeps
/// away from it, as the board's work section says, else the one who proposed a road still open.
fn needs_a_hand(me: PersonId, asker: PersonId, g: &Ground, tr: &Trade) -> Option<Np> {
    let world = g.sim.world();
    let short = world.people.iter().find_map(|p| {
        let stays = world.people.iter().find(|o| o.work == p.work && o.id != p.id && o.id != me && !g.sim.avoids(o.id, p.work))?;
        (p.id != asker && g.sim.avoids(p.id, p.work)).then_some(stays.id)
    });
    let who = short.or_else(|| {
        g.projects
            .list()
            .iter()
            .find(|pr| !matches!(pr.state, project::State::Done | project::State::Abandoned(_)) && pr.proposer != me && pr.proposer != asker)
            .map(|pr| pr.proposer)
    })?;
    person_arg(g, tr, who)
}

/// A work-seeker is sent on: to one who needs a hand, else to one who may know of work.
pub(crate) fn work_step(me: PersonId, asker: PersonId, g: &Ground, tr: &Trade, reg: Register) -> Option<SpeechPlan> {
    if let Some(who) = needs_a_hand(me, asker, g, tr) {
        return Some(Say::new(Act::Assert, Concept::Need).agent(who).thing(Np::Bare(Concept::Help)).register(direct(reg)).plan());
    }
    let world = g.sim.world();
    let farmer = world.people.iter().find(|p| p.id != me && p.id != asker && trade_concept(&p.trade) == Some(Concept::Farmer))?;
    let who = person_arg(g, tr, farmer.id)?;
    Some(Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(who).register(reg).plan())
}

/// A hungry player is told where the bread is and, when `me` sells it, its price.
fn food_step(me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Vec<SpeechPlan> {
    let world = g.sim.world();
    let Some(inn) = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id) else { return Vec::new() };
    let Some(l) = g.living else { return Vec::new() };
    let in_stock = l.things.ids().into_iter().filter_map(|id| l.things.get(id)).any(|t| {
        t.kind == Kind::Loaf && t.qty > 0 && matches!(l.things.root(t.id), world::things::At::Room(r, _) if r == inn)
    });
    if !in_stock {
        return Vec::new();
    }
    let mut out = vec![Say::new(Act::Assert, Concept::Have).agent(Np::The(Concept::Inn)).thing(Np::Bare(Concept::Bread)).register(direct(reg)).plan()];
    let mut ask = Content::new(Concept::Cost);
    ask.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
    if !own_things(g, me, Kind::Loaf).is_empty() {
        if let Some((p, _, _)) = price(me, asker, &ask, ctx, g, reg, slow, tr) {
            out.push(p);
        }
    }
    out
}

/// "I am sorry to hear that." (`Bad`) or "I am glad." (`Good`): the acknowledgement of a feeling.
fn acknowledge(quality: lingua::english::Quality, reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(Np::Dummy).quality(quality).register(reg).plan()
}

/// "I see.": the acknowledgement of a plain statement.
fn understood(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::See).agent(Np::Speaker).thing(Np::Dummy).register(reg).plan()
}

/// What is said to an understood statement of the player's: an acknowledgement, and where the world
/// offers a next step, one clause more. Never silence.
#[allow(clippy::too_many_arguments)]
fn react(me: PersonId, asker: PersonId, c: Option<&Content>, ctx: &mut Context, g: &Ground, reg: Register, latency: u32, tr: &Trade) -> Turn {
    // A statement is acknowledged, never accepted (the acceptance answers a request): a loss or a harm
    // to the speaker is met with sympathy, a liking or a good thing with gladness, any other fact with "I see".
    use lingua::english::Quality;
    if let Some(c) = c {
        if let Some((p, d, l)) = meet_wish(me, asker, c, ctx, g, reg, latency, tr) {
            return Turn::one(p, d, l);
        }
    }
    let own = c.filter(|c| c.agent == Arg::Speaker && !c.neg);
    // Agreement with the listener ("You are right.") is answered in kind.
    let agreed = c.is_some_and(|c| c.pred == Concept::Be && c.quality == Some(Quality::Right) && !c.neg);
    let lead = if agreed {
        plan(Act::Accept, None, Certainty::Sure, reg)
    } else if own.is_some_and(|c| c.pred == Concept::Lose || (c.pred == Concept::Be && c.quality == Some(Quality::Bad))) {
        acknowledge(Quality::Bad, reg)
    } else if own.is_some_and(|c| c.pred == Concept::Like || (c.pred == Concept::Be && c.quality == Some(Quality::Good))) {
        acknowledge(Quality::Good, reg)
    } else {
        understood(reg)
    };
    let mut plans = vec![lead];
    // Where the thing was lost is asked, when the speaker did not say.
    if let Some(lost) = own.filter(|c| c.pred == Concept::Lose && c.place == Arg::None) {
        if let Arg::Thing { concept, .. } = lost.thing {
            plans.push(Say::new(Act::AskWh(Wh::Where), Concept::Be).agent(Np::Det(concept, Det::Your, None)).owner(Np::Addressee).place(Np::Asked).register(reg).plan());
        }
    }
    if let Some(c) = c.filter(|c| c.agent == Arg::Speaker && !c.neg && matches!(c.pred, Concept::Need | Concept::Want | Concept::Look | Concept::Find)) {
        let thing = match &c.thing {
            Arg::Thing { concept, .. } => Some(*concept),
            _ => None,
        };
        match thing {
            Some(Concept::Work | Concept::Job) => plans.extend(work_step(me, asker, g, tr, reg)),
            Some(Concept::Bread | Concept::Food | Concept::Meal) => plans.extend(food_step(me, asker, ctx, g, reg, latency, tr)),
            _ => {}
        }
    }
    plans.truncate(PARTS);
    Turn::of(plans, 0, None, latency)
}

/// "What do you need?": the open question to one whose want or need cannot be met from here.
pub(crate) fn ask_need(reg: Register) -> SpeechPlan {
    Say::new(Act::AskWh(Wh::What), Concept::Need).agent(Np::Addressee).thing(Np::Asked).register(reg).plan()
}

fn is_thing(a: &Arg, concept: Concept) -> bool {
    matches!(a, Arg::Thing { concept: c, .. } if *c == concept)
}

/// A need of rest or sleep, alone ("I need to rest") or joined to a feeling ("I am tired and I need to rest").
fn needs_rest(c: &Content) -> bool {
    let own = |k: &Content| k.agent == Arg::Speaker && !k.neg && k.pred == Concept::Need && (is_thing(&k.place, Concept::Rest) || is_thing(&k.thing, Concept::Rest) || is_thing(&k.thing, Concept::Sleep));
    own(c) || c.link.as_ref().is_some_and(|l| l.others.iter().any(own))
}

/// What ten coins buy of what the seller keeps for sale: the most that the coins reach (one, with its price, when
/// they reach none). The kind is the open quote's, else loaves.
fn budget(me: PersonId, asker: PersonId, coins: u32, g: &Ground, reg: Register, tr: &Trade) -> Option<SpeechPlan> {
    let kind = g.quote.filter(|q| q.me == me && q.asker == asker).and_then(|q| g.living?.things.get(q.thing).map(|t| t.kind)).unwrap_or(Kind::Loaf);
    let concept = concept_of(kind)?;
    let mine = own_things(g, me, kind);
    let (id, _) = *mine.first()?;
    let stock: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let n = (1..=stock.min(99) as u16).rev().find(|&n| ask_for(kind, n, stock, me, asker, g, tr).is_some_and(|p| p <= coins)).unwrap_or(1);
    let total = ask_for(kind, n, stock, me, asker, g, tr)?;
    Some(cost_plan(concept, id, n, total, reg))
}

/// A wish, a need or a claim the listener can meet is met: "I'd like two loaves" is a purchase (the price, as a
/// request for it is), "I have ten coins" is answered with what they buy, a need of rest is pointed to the inn,
/// "someone said you could help me" and news of a place are asked after. What cannot be met here is not
/// invented: None, and the plain acknowledgement stands.
#[allow(clippy::too_many_arguments)]
fn meet_wish(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, latency: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let slow = latency.saturating_sub(2);
    // "I'd like to buy two loaves": the thing wanted is the patient, and the thing is the act of buying.
    if c.pred == Concept::Want && c.agent == Arg::Speaker && !c.neg && is_thing(&c.thing, Concept::Buy) && matches!(c.patient, Arg::Thing { .. }) {
        let mut k = Content::new(Concept::Buy);
        k.thing = c.patient.clone();
        k.qty = c.qty;
        return unquoted(me, asker, &k, ctx, g, reg, slow, tr);
    }
    // "I only have ten coins on me."
    if c.pred == Concept::Have && c.agent == Arg::Speaker && !c.neg && c.thing == Arg::None {
        let coins = c.coins?;
        return budget(me, asker, coins, g, reg, tr).map(|p| (p, None, latency + 2));
    }
    // "I'm tired and I need to rest.": where one can sleep, as the answer to "Where can I sleep?" gives it.
    if needs_rest(c) {
        let mut k = Content::new(Concept::Sleep);
        k.agent = Arg::Speaker;
        k.place = Arg::Asked;
        let ask = answers::place::Ask { me, asker, now: g.sim.now(), reg, g };
        let said = answers::place::reply(&ask, Act::AskWh(Wh::Where), &k).filter(|p| p.certainty != Certainty::DontKnow);
        let mut said = said.unwrap_or_else(|| ask_need(reg));
        said.register = direct(reg);
        return Some((said, None, latency + 1));
    }
    // "Today I am exhausted.": the state is a need, and what the resident knows of is offered (`infer.rs`).
    if tr.infer {
        if let Some(mut said) = crate::infer::meet(me, asker, c, g, reg, tr) {
            said.register = direct(reg);
            return Some((said, None, latency + 1));
        }
    }
    // "The man who sold me this bread said you could help me.": what is needed is asked.
    if c.pred == Concept::HelpV && c.agent == Arg::Addressee && c.patient == Arg::Speaker && !c.neg {
        return Some((ask_need(direct(reg)), None, latency));
    }
    // "I heard there was some trouble at the farm.": told from what is held about that place, else "I don't know."
    if c.pred == Concept::Be && is_thing(&c.agent, Concept::Trouble) && matches!(c.place, Arg::Thing { .. }) {
        let ask = answers::news::Ask { me, asker, now: g.sim.now(), reg, g };
        let held = answers::news::tell(&ask, answers::news::Want::News);
        let about = held.utt.content.as_ref().is_some_and(|k| k.place == c.place);
        let mut said = if about { held } else { plan(Act::Assert, None, Certainty::DontKnow, reg) };
        said.register = direct(reg);
        return Some((said, None, latency + 1));
    }
    None
}

#[cfg(test)]
mod said_tests {
    use super::*;
    use crate::{Board, Ctx, Life};
    use kernel::Unit;
    use lingua::mcl::Operation;
    use overmind::Persona;
    use sim::Sim;
    use world::{Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    /// A town of 16 run for days with organic speech; every turn `respond` gave is kept.
    fn run(seed: u64, days: u32) -> Vec<(Turn, bool)> {
        TURNS.with(|c| c.borrow_mut().clear());
        let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
        let mut board = Board::on_square(&world);
        let mut sim = Sim::new(world);
        let mut soc = overmind::Society::from_world(sim.world(), persona(), sim.now());
        soc.enable_affect();
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        for _ in 0..days * 24 * 60 {
            sim.advance(60);
            let mut timed = Vec::new();
            sim.drain_timed(&mut timed);
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            for t in &timed {
                life.happening(t, None, &mut cx);
            }
            life.tick(&mut cx);
            if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
                life.morning(&mut cx);
            }
            life.take();
        }
        TURNS.with(|c| c.borrow().clone())
    }

    #[test]
    fn a_reply_carries_one_said_per_plan() {
        let turns = run(1, 6);
        assert!(!turns.is_empty());
        for (t, _) in &turns {
            assert_eq!(t.said.len(), t.plans.len());
            for (s, p) in t.said.iter().zip(&t.plans) {
                assert_eq!(&s.plan, p);
            }
        }
    }

    #[test]
    fn main_is_unchanged() {
        let t = Turn::of(vec![plan(Act::Greet, None, Certainty::Sure, Register::Plain), plan(Act::Accept, None, Certainty::Sure, Register::Plain)], 1, None, 3);
        assert_eq!((t.main, t.latency, t.print, t.said.len()), (1, 3, 0, 2));
        assert_eq!(t.plan().utt.act, Act::Accept);
    }

    #[test]
    fn to_is_the_facing_record() {
        let turns = run(2, 6);
        let mut faced = 0;
        for (t, has) in &turns {
            for s in &t.said {
                let Operation::Say { to, .. } = &s.op else { panic!("not a Say") };
                assert_eq!(*to, has.then_some(FACING_RECORD));
                faced += usize::from(*has);
            }
        }
        assert!(faced > 0, "no reply faced anyone");
    }
}

#[cfg(test)]
mod sell_tests {
    use super::*;
    use crate::ledger::Account;
    use crate::living::Living;
    use kernel::hash::Hash64;
    use world::things::{At, Kind, Lot, Operation, Reason, Things};
    use world::{Params, Pos};

    fn dig(t: &Things) -> u64 {
        let mut h = Hash64::new();
        t.digest(&mut h);
        h.finish()
    }

    /// A worker standing in the room of their own workplace, and a buyer with coins.
    fn fixture() -> (world::World, Living, PersonId, PersonId, PlaceId, Pos) {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let l = Living::seed(&world, 1);
        let me = PersonId(0);
        let inn = world.people[me.index()].work;
        (world, l, me, PersonId(1), inn, Pos::new(2, 2))
    }

    #[test]
    fn sell_from_place_refuses_stock_of_another_place() {
        let (world, mut l, _keeper, buyer, inn, tile) = fixture();
        // Someone who does not work at the inn, standing in its room beside the inn's barrel.
        let other = (0..world.people.len() as u32).map(PersonId).find(|p| world.people[p.index()].work != inn).unwrap();
        let stands = [Stand { who: other, place: Some(inn), tile }];
        let barrel = l.things.spawn(Kind::Barrel, At::Room(inn, tile), 1, Owner::Place(inn)).unwrap();
        let grain = l.things.spawn(Kind::Grain, At::In(barrel), 2, Owner::Place(inn)).unwrap();
        l.things.set_open(barrel, false).unwrap();
        l.ledger.open(Account::Person(buyer), 10);
        let purse = (l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn)));
        let before = dig(&l.things);
        assert_eq!(handle::vet(&world, &l.things, stands[0], &[], Operation::Take(Lot::Thing(grain, 2))), Err(Reason::NotYours));
        assert!(!sell_from_place(&mut l, &world, &stands, grain, 2, other, buyer, 2, 0));
        assert_eq!(dig(&l.things), before);
        assert_eq!((l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn))), purse);
        assert_eq!(l.things.get(grain).map(|t| t.owner), Some(Owner::Place(inn)));
    }

    #[test]
    fn sell_from_place_sells_an_item_on_the_counter_in_reach() {
        let (world, mut l, me, buyer, inn, tile) = fixture();
        let stands = [Stand { who: me, place: Some(inn), tile }];
        let table = l.things.spawn(Kind::Table, At::Room(inn, tile), 1, Owner::Place(inn)).unwrap();
        let loaf = l.things.spawn(Kind::Loaf, At::On(table), 1, Owner::Place(inn)).unwrap();
        l.ledger.open(Account::Person(buyer), 10);
        let (purse, till) = (l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn)));
        assert!(sell_from_place(&mut l, &world, &stands, loaf, 1, me, buyer, 2, 0));
        assert_eq!((l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn))), (purse - 2, till + 2));
        assert_eq!(l.things.get(loaf).map(|t| t.owner), Some(Owner::Person(buyer)));
    }
}

#[cfg(test)]
mod wish_tests {
    use super::*;
    use lingua::english::{Engine, LanguageContext, LanguageEngine};

    fn content(line: &str) -> Content {
        let a = Engine.analyze(line, &LanguageContext::everything());
        a.readings.first().and_then(|r| r.utt.content.clone()).unwrap_or_else(|| panic!("no reading of {line:?}"))
    }

    #[test]
    fn a_need_of_rest_is_found_alone_or_joined() {
        assert!(needs_rest(&content("I'm tired and I need to rest.")));
        assert!(!needs_rest(&content("I only have ten coins on me.")));
    }

    #[test]
    fn a_wish_to_buy_has_the_shape_the_purchase_path_takes() {
        let c = content("I'd like to buy two loaves, please.");
        assert!(c.pred == Concept::Want && is_thing(&c.thing, Concept::Buy) && is_thing(&c.patient, Concept::Bread) && c.qty == Some(2));
        let h = content("The man who sold me this bread said you could help me.");
        assert!(h.pred == Concept::HelpV && h.agent == Arg::Addressee && h.patient == Arg::Speaker);
    }
}

#[cfg(test)]
mod manner_tests {
    use super::*;
    use lingua::english::Certainty;
    use lingua::mcl::Operation;

    fn say(act: Act, k: Content) -> SpeechPlan {
        lingua::english::say::Say::of_content(act, &k).plan()
    }

    fn bread(pred: Concept) -> Content {
        let mut c = Content::new(pred);
        c.agent = Arg::Speaker;
        c.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
        c
    }

    fn ready() -> Content {
        let mut c = Content::new(Concept::Be);
        c.agent = Arg::Thing { concept: Concept::Bread, det: Det::The, referent: None };
        c.quality = Some(lingua::english::Quality::Ready);
        c
    }

    fn plans() -> Vec<SpeechPlan> {
        vec![say(Act::Assert, bread(Concept::Need)), say(Act::Assert, ready())]
    }

    const RATTLED: Mood = Mood { anxiety: 85, fear: 70, ..Mood::CALM };
    const LOW: Mood = Mood { sadness: 70, ..Mood::CALM };

    #[test]
    fn a_calm_speaker_is_whole_and_says_what_was_said_before() {
        let m = Mood::CALM.manner(Register::Plain);
        assert_eq!((m.brevity, m.broken, m.cut_off), (0, false, false));
        for p in plans() {
            assert_eq!(Said::of(p, None).in_manner(m).mannered(), None, "a whole manner leaves the text to the realizer");
        }
    }

    #[test]
    fn the_same_answer_from_a_calm_and_a_rattled_person_differs_in_manner_only() {
        for p in plans() {
            let calm = Said::of(p.clone(), Some(1)).in_manner(Mood::CALM.manner(p.register));
            let rattled = Said::of(p.clone(), Some(1)).in_manner(RATTLED.manner(p.register));
            let (Operation::Say { message: a, to: ta, delay: da, manner: ma }, Operation::Say { message: b, to: tb, delay: db, manner: mb }) = (&calm.op, &rattled.op) else { panic!() };
            // The content is the same bytes; only the manner differs.
            assert_eq!(a.to_bytes(), b.to_bytes());
            assert_eq!((ta, da, &calm.plan, &calm.lost), (tb, db, &rattled.plan, &rattled.lost));
            assert_ne!(ma, mb);
            assert_eq!(ma.register, mb.register);
            // The wording differs, and it is the whole line in the rattled form: broken restarts.
            let whole = lingua::english::manner::say_manner(
                a,
                &lingua::english::constructions::Who { speaker: &lingua::mcl::Ent::Speaker, addressee: &lingua::mcl::Ent::Addressee, sex: &|_| None, name: &lingua::english::constructions::nobody },
                lingua::english::compose::Style { contract: true },
                *ma,
            )
            .unwrap();
            let broken = rattled.mannered().expect("a rattled speaker has a mannered text");
            assert_ne!(whole, broken);
            assert!(broken.contains(" - "), "{broken}");
            // It says the same: dropping the stammered first word leaves the whole line (the reader
            // does not read a restart yet, 5L10, so the words are compared, not the reading).
            let (_, rest) = broken.split_once(" - ").unwrap();
            assert_eq!(rest.to_lowercase(), whole.to_lowercase(), "{whole} / {broken}");
        }
    }

    #[test]
    fn brevity_and_breaking_follow_the_feelings() {
        let m = |mood: Mood| mood.manner(Register::Plain);
        assert_eq!((m(LOW).brevity, m(LOW).broken), (1, false));
        assert_eq!((m(RATTLED).brevity, m(RATTLED).broken), (2, true));
        assert_eq!((m(Mood { hungry: true, ..Mood::CALM }).brevity, m(Mood::CALM).brevity), (1, 0));
        assert!(m(Mood { fear: 60, anxiety: 60, ..Mood::CALM }).broken);
        assert!(!m(Mood { fear: 60, ..Mood::CALM }).broken);
        let all = Mood { anxiety: 59, fear: 100, anger: 100, sadness: 100, shame: 100, hungry: true, ..Mood::CALM };
        assert_eq!(m(all).brevity, 3);
        let short_lines: Vec<String> = plans().into_iter().filter_map(|p| Said::of(p, None).in_manner(m(LOW)).mannered()).collect();
        assert_eq!(short_lines.len(), 2);
    }

    #[test]
    fn character_leans_the_bar() {
        let edge = Mood { anger: 55, ..Mood::CALM };
        assert_eq!(edge.manner(Register::Plain).brevity, 0);
        assert_eq!(Mood { patience: 20, ..edge }.manner(Register::Plain).brevity, 1, "the short-tempered are short sooner");
        let sad = Mood { sadness: 65, ..Mood::CALM };
        assert_eq!(sad.manner(Register::Plain).brevity, 1);
        assert_eq!(Mood { gossip: 80, ..sad }.manner(Register::Plain).brevity, 0, "the talkative say the whole of it");
    }
}

/// "How much would you give me for a hide?": the asker offers a thing for sale. The resident says what it
/// would pay (up to `CEILING` a unit, from the coins it has, for a thing it is short of), or that it does not
/// buy such things; never that it has none (packet OG, switches on only).
fn sell_offer(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return None };
    if !(c.pred == Concept::Give && c.agent == Arg::Addressee && c.patient == Arg::Speaker && c.coins.is_none()) {
        return None;
    }
    let funds = g.living.map_or(0, |l| l.ledger.coins(crate::ledger::Account::Person(me)));
    let wanted = crate::motive::needed_kind(me, concept, g, now).is_some();
    let reg = direct(reg);
    if wanted && funds > 0 {
        let pay = funds.min(CEILING);
        let said = Say::new(Act::Assert, Concept::Pay).agent(Np::Speaker).patient(Np::Addressee).coins(pay).register(reg).plan();
        return Some((said, None, 4 + slow));
    }
    let said = Say::new(Act::Assert, Concept::Buy).agent(Np::Speaker).thing(Np::Bare(concept)).no().register(reg).plan();
    Some((said, None, 3 + slow))
}
