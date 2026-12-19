//! `--player-script all`: a scripted player does every operation at fixed times, day after day, in
//! the living world, and each day's totals are checked against the ledger (packet 3G3, "nothing
//! lost, nothing doubled").
//!
//! The player is the slot after the townsfolk (`soc.goods`, as in the game), with a purse in the
//! ledger. The script does, in order each day: take (the spoils of a kill), buy, give, store, use,
//! sell, eat, equip (counted items, through overmind's operations); then buy, eat, drop, take and
//! give of a physical thing (through the ledger and `town::handle`). The staging is fixed: the same
//! operations at the same times, so two runs are the same run.
//!
//! The balance: at each day's end the total of every item kind and of coins over all holders
//! (everyone's holdings and the common store; every ledger account; every thing, wherever it
//! lies) must equal the previous day's total plus what the entries since say was made, minted,
//! eaten, spoiled or sunk. Any difference is printed with its kind, the day and the last
//! operations.

use town::item_words::{ItemWords, ThingWords};
use kernel::{GameTime, PersonId, PlaceId};
use overmind::{Flow, Moment, Note, Op};
use town::handle::{act, Deed, Done as Handled, Stand};
use town::ledger::{Account, Entry, KINDS};
use town::purse::WHY_WINDOW;
use world::items::Item;
use world::things::{At, Kind as Thing, Owner};
use world::{Pos, Tension};

use crate::{Tally, Town};

/// Coins the player starts with.
const PURSE: u32 = 80;
/// The price of one counted item, either way.
const PRICE: u32 = 2;
/// The price of a physical thing: one coin each.
const THING_PRICE: u32 = 1;

/// The player's kit, given before the first totals are taken: it is where the player starts.
const KIT: [(Item, u16); 5] = [(Item::Draught, 12), (Item::Bread, 6), (Item::Knife, 1), (Item::Jerkin, 1), (Item::Hide, 4)];

/// Every operation of the script.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Take,
    Buy,
    Give,
    Store,
    Use,
    Sell,
    Eat,
    Equip,
    BuyThing,
    EatThing,
    DropThing,
    TakeThing,
    GiveThing,
}

impl Step {
    /// All steps in the order of a day.
    pub const ALL: [Step; 13] = [
        Step::Take,
        Step::Buy,
        Step::Give,
        Step::Store,
        Step::Use,
        Step::Sell,
        Step::Eat,
        Step::Equip,
        Step::BuyThing,
        Step::EatThing,
        Step::DropThing,
        Step::TakeThing,
        Step::GiveThing,
    ];

    /// The hour of the day the step is done.
    fn hour(self) -> u64 {
        7 + Step::ALL.iter().position(|s| *s == self).unwrap_or(0) as u64
    }
}

/// What the whole town holds at one moment.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Totals {
    pub day: u32,
    pub coins: u64,
    /// Counted items over everyone and the common store, indexed by `Item as usize`.
    pub items: [u64; 10],
    /// Things over every place they lie, indexed by position in `KINDS`.
    pub things: [u64; 22],
    /// How many ledger entries there were.
    pub entries: usize,
    pub flow: Flow,
}

impl Totals {
    pub fn of(town: &Town) -> Totals {
        let mut items = [0u64; 10];
        for h in town.soc.goods.iter().chain(std::iter::once(&town.soc.common)) {
            for (i, c) in h.counts.iter().enumerate() {
                items[i] += u64::from(*c);
            }
        }
        let mut things = [0u64; 22];
        let (mut coins, mut entries) = (0u64, 0usize);
        if let Some(l) = town.life.living() {
            for (i, k) in KINDS.iter().enumerate() {
                things[i] = u64::from(l.things.total(*k));
            }
            coins = l.ledger.balance(&l.things).coins_total;
            entries = l.ledger.entries().len();
        }
        Totals { day: (town.sim.now().0 / GameTime::DAY) as u32, coins, items, things, entries, flow: town.soc.flow }
    }
}

/// One difference between what the day ended with and what the entries explain.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Imbalance {
    pub day: u32,
    pub kind: String,
    pub held: i64,
    pub expected: i64,
    pub last: Vec<String>,
}

impl Imbalance {
    pub fn line(&self) -> String {
        format!("IMBALANCE day {} {}: holds {} but the entries explain {} (off by {}); last operations: {}", self.day, self.kind, self.held, self.expected, self.held - self.expected, self.last.join(" | "))
    }
}

/// The scripted player and the record of what it did.
pub struct Player {
    pub who: PersonId,
    /// Where the player stands for the things it handles: a place, a tile.
    stand: Stand,
    pub log: Vec<String>,
    pub imbalances: Vec<Imbalance>,
    pub prev: Totals,
    /// Per day: (day, coins, bread, loaf things).
    pub days: Vec<(u32, u64, u64, u64)>,
}

fn stamp(t: GameTime) -> String {
    format!("d{} {:02}:{:02}", t.day(), t.hour(), t.minute())
}

impl Player {
    /// Puts the player in the town: a purse in the ledger and a kit in the holdings. Call it once,
    /// before the first day, with the living world on.
    pub fn open(town: &mut Town) -> Player {
        let who = PersonId(town.sim.world().people.len() as u32);
        let place = town.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).or_else(|| town.sim.world().places.first()).map(|p| (p.id, p.entry)).unwrap_or((PlaceId(0), Pos::new(0, 0)));
        let stand = Stand { who, place: Some(place.0), tile: place.1 };
        // The society's coins are taken into the ledger first, so the visitor's purse is minted
        // into an account that already is the one purse.
        settle(town);
        town.life.set_visitors(vec![stand], PURSE);
        for (item, n) in KIT {
            town.soc.goods[who.index()].add(item, n);
        }
        settle(town);
        let prev = Totals::of(town);
        Player { who, stand, log: Vec::new(), imbalances: Vec::new(), prev, days: Vec::new() }
    }

    fn note(&mut self, town: &Town, s: String) {
        self.log.push(format!("[{}] {s}", stamp(town.sim.now())));
    }

    /// The last operations, for a report.
    fn last(&self) -> Vec<String> {
        self.log.iter().rev().take(6).rev().cloned().collect()
    }

    /// A resident who holds `item`, the lowest id first; the player is never one.
    fn holder(&self, town: &Town, item: Item, n: u16) -> Option<PersonId> {
        (0..self.who.0).map(PersonId).find(|p| town.soc.goods[p.index()].count(item) >= n)
    }

    /// An item the player may sell, and a resident to buy it (with the coins for it).
    fn buyer(&self, town: &Town, coins: u32) -> Option<PersonId> {
        (0..self.who.0).map(PersonId).find(|p| town.soc.goods[p.index()].coins >= coins)
    }

    /// Runs one operation of counted items through overmind, for `by`.
    fn apply_alone(town: &mut Town, by: PersonId, ops: &[Op]) -> Vec<overmind::Done> {
        let n = town.sim.bodies().len();
        let mut tension: Vec<Tension> = (0..n as u32).map(|i| town.sim.tension(PersonId(i))).collect();
        tension.push(Tension::ZERO);
        let mut m = Moment { now: town.sim.now(), seed: town.sim.world().params.seed, mood: town.sim.mood(), place: PlaceId(0), tension: &mut tension, near: &[], deal: None };
        town.soc.alone(by, ops, &mut m)
    }

    fn alone(town: &mut Town, by: PersonId, ops: &[Op]) -> Vec<Note> {
        Self::apply_alone(town, by, ops).iter().map(|d| d.note).collect()
    }

    /// Does one step on day `day`. Returns the line it wrote (what moved, or why nothing did).
    pub fn step(&mut self, town: &mut Town, step: Step, day: u32) -> String {
        let me = self.who;
        let line = match step {
            Step::Take => {
                let notes = Self::alone(town, me, &[Op::Take { who: me, item: Item::Meat, n: 2 }, Op::Take { who: me, item: Item::Hide, n: 1 }]);
                format!("take 2 meat and 1 hide from the land: {notes:?}")
            }
            Step::Buy => {
                let found = [Item::Bread, Item::Draught, Item::Tonic].into_iter().find_map(|i| self.holder(town, i, 1).map(|r| (r, i)));
                match found {
                    Some((r, item)) if town.soc.goods[me.index()].coins >= PRICE => {
                        let a = Self::alone(town, r, &[Op::Give { from: r, to: me, item, n: 1 }]);
                        let b = Self::alone(town, me, &[Op::Pay { from: me, to: r, n: PRICE }]);
                        settle(town);
                        format!("buy 1 {} from person {} for {PRICE}: {a:?} {b:?}", item.name(), r.0)
                    }
                    _ => "buy: nobody has a loaf, a draught or a tonic to sell, or no coins".to_string(),
                }
            }
            Step::Give => {
                let r = PersonId(0);
                let done = Self::apply_alone(town, me, &[Op::Give { from: me, to: r, item: Item::Meat, n: 1 }]);
                town.life.observe_gift(&done[0], &town.sim, &town.soc);
                let a = [done[0].note];
                format!("give 1 meat to person {}: {a:?}", r.0)
            }
            Step::Store => {
                let at = town.soc.stores.first().copied().unwrap_or(PlaceId(0));
                let a = Self::alone(town, me, &[Op::Store { from: me, item: Item::Meat, n: 1, at }]);
                format!("store 1 meat: {a:?}")
            }
            Step::Use => {
                let a = Self::alone(town, me, &[Op::Use { who: me, item: Item::Draught }]);
                format!("use 1 draught: {a:?}")
            }
            Step::Sell => match self.buyer(town, PRICE) {
                Some(r) => {
                    let a = Self::alone(town, me, &[Op::Give { from: me, to: r, item: Item::Hide, n: 1 }]);
                    if a[0] == Note::Done {
                        town.life.note_delivery(me, r, town::concepts::mcl_of_item(Item::Hide), town.sim.now());
                    }
                    let b = Self::alone(town, r, &[Op::Pay { from: r, to: me, n: PRICE }]);
                    settle(town);
                    format!("sell 1 hide to person {} for {PRICE}: {a:?} {b:?}", r.0)
                }
                None => "sell: nobody has the coins".to_string(),
            },
            Step::Eat => {
                let a = Self::alone(town, me, &[Op::Use { who: me, item: Item::Bread }]);
                format!("eat 1 bread: {a:?}")
            }
            Step::Equip => {
                let item = if day.is_multiple_of(2) { Item::Knife } else { Item::Jerkin };
                let a = Self::alone(town, me, &[Op::Use { who: me, item }]);
                format!("equip {}: {a:?}", item.name())
            }
            Step::BuyThing => self.buy_thing(town),
            Step::EatThing => {
                let Some(l) = town.life.living_mut() else { return "no living world".into() };
                let food = l.things.held_by(me).into_iter().find(|id| l.things.get(*id).is_some_and(|t| t.kind.info().food));
                match food {
                    Some(id) => {
                        let r = l.ledger.eat(town.sim.world(), &mut l.things, me, id);
                        format!("eat 1 thing {}: {r:?}", id.0)
                    }
                    None => "eat thing: none held".to_string(),
                }
            }
            Step::DropThing => {
                let stand = self.stand;
                let Some(l) = town.life.living_mut() else { return "no living world".into() };
                match l.things.held_by(me).first().copied() {
                    Some(id) => {
                        let r = act(town.sim.world(), &mut l.things, &stand, &[], &Deed::Put(id, At::Room(stand.place.unwrap_or(PlaceId(0)), stand.tile)));
                        format!("drop thing {}: {}", id.0, handled(&r))
                    }
                    None => "drop: none held".to_string(),
                }
            }
            Step::TakeThing => {
                let stand = self.stand;
                let Some(l) = town.life.living_mut() else { return "no living world".into() };
                let here = l.things.at_tile(stand.place, stand.tile);
                let pick = here.into_iter().find(|id| l.things.get(*id).is_some_and(|t| t.owner == Owner::Person(me) && t.at == At::Room(stand.place.unwrap_or(PlaceId(0)), stand.tile)));
                match pick {
                    Some(id) => {
                        let qty = l.things.get(id).map_or(1, |t| t.qty);
                        let r = act(town.sim.world(), &mut l.things, &stand, &[], &Deed::Take(id, qty));
                        format!("take thing {}: {}", id.0, handled(&r))
                    }
                    None => "take thing: none lies here".to_string(),
                }
            }
            Step::GiveThing => {
                let stand = self.stand;
                let r = PersonId(0);
                let near = Stand { who: r, place: stand.place, tile: stand.tile };
                let Some(l) = town.life.living_mut() else { return "no living world".into() };
                match l.things.held_by(me).first().copied() {
                    Some(id) => {
                        let res = act(town.sim.world(), &mut l.things, &stand, &[near], &Deed::Give(id, r));
                        if let Ok(Handled::Moved { id, .. }) = &res {
                            if let Some(item) = l.things.get(*id).map(|t| town::concepts::mcl_of_thing(t.kind)) {
                                town.life.note_delivery(me, r, item, town.sim.now());
                            }
                        }
                        format!("give thing {} to person {}: {}", id.0, r.0, handled(&res))
                    }
                    None => "give thing: none held".to_string(),
                }
            }
        };
        self.note(town, line.clone());
        line
    }

    /// Buys up to two of the first food thing a resident owns.
    fn buy_thing(&mut self, town: &mut Town) -> String {
        let me = self.who;
        let people = self.who.0;
        let world = town.sim.world();
        let Some(l) = town.life.living_mut() else { return "no living world".into() };
        let found = l.things.ids().into_iter().find_map(|id| {
            let t = l.things.get(id)?;
            match t.owner {
                Owner::Person(r) if r.0 < people && t.kind.info().food => Some((r, id)),
                _ => None,
            }
        });
        let Some((r, id)) = found else { return "buy thing: nobody holds food".to_string() };
        let qty = l.things.get(id).map_or(1, |t| t.qty).min(2);
        let res = l.ledger.sell(world, &mut l.things, id, qty, r, me, THING_PRICE * u32::from(qty), WHY_WINDOW);
        format!("buy {qty} of thing {} from person {}: {res:?}", id.0, r.0)
    }

    /// Checks the day's totals against the entries, records the day and moves the baseline.
    pub fn close_day(&mut self, town: &Town) {
        let now = Totals::of(town);
        let bad = self.compare(town, &now);
        let loaves: u64 = Totals::of(town).things[KINDS.iter().position(|k| *k == Thing::Loaf).unwrap_or(0)];
        self.days.push((now.day, now.coins, now.items[Item::Bread as usize], loaves));
        self.imbalances.extend(bad);
        if let Some(l) = town.life.living() {
            if let Err(e) = l.reconcile() {
                let imb = Imbalance { day: now.day, kind: "ledger reconcile".into(), held: 0, expected: 0, last: vec![e] };
                self.imbalances.push(imb);
            }
        }
        self.prev = now;
    }

    /// What `now` differs by from `prev` plus the entries between them, kind by kind.
    pub fn compare(&self, town: &Town, now: &Totals) -> Vec<Imbalance> {
        let mut bad = Vec::new();
        let day = now.day;
        let mut coins = 0i64;
        let mut things = [0i64; 22];
        if let Some(l) = town.life.living() {
            for e in &l.ledger.entries()[self.prev.entries.min(l.ledger.entries().len())..] {
                match e {
                    Entry::Init { coins: c, .. } | Entry::Mint { coins: c, .. } => coins += i64::from(*c),
                    Entry::Sink { coins: c, .. } => coins -= i64::from(*c),
                    Entry::Made { inputs, outputs, .. } => {
                        for &(k, n) in inputs {
                            things[idx(k)] -= i64::from(n);
                        }
                        for &(k, n) in outputs {
                            things[idx(k)] += i64::from(n);
                        }
                    }
                    Entry::Felled { wood, .. } => things[idx(Thing::Wood)] += i64::from(*wood),
                    Entry::Import { kind, qty, .. } => things[idx(*kind)] += i64::from(*qty),
                    Entry::Eaten { kind, qty, .. } | Entry::Spoiled { kind, qty } => things[idx(*kind)] -= i64::from(*qty),
                    Entry::Pay { .. } | Entry::Moved { .. } => {}
                }
            }
        }
        let mut one = |kind: String, held: i64, expected: i64| {
            if held != expected {
                bad.push(Imbalance { day, kind, held, expected, last: self.last() });
            }
        };
        one("coins".into(), now.coins as i64, self.prev.coins as i64 + coins);
        for (i, k) in KINDS.iter().enumerate() {
            one(format!("thing {}", k.name()), now.things[i] as i64, self.prev.things[i] as i64 + things[i]);
        }
        for item in Item::ALL {
            let i = item as usize;
            let made = (now.flow.made[i] - self.prev.flow.made[i]) as i64;
            let used = (now.flow.used[i] - self.prev.flow.used[i]) as i64;
            one(format!("item {}", item.name()), now.items[i] as i64, self.prev.items[i] as i64 + made - used);
        }
        // Mirror: the holdings' coins are the ledger's person accounts at the end of a day.
        if let Some(l) = town.life.living() {
            let held: i64 = town.soc.goods.iter().map(|h| i64::from(h.coins)).sum();
            let accounts: i64 = (0..town.soc.goods.len() as u32).map(|i| i64::from(l.ledger.coins(Account::Person(PersonId(i))))).sum();
            one("coins in holdings against ledger accounts".into(), held, accounts);
        }
        bad
    }
}

fn idx(k: Thing) -> usize {
    KINDS.iter().position(|x| *x == k).unwrap_or(0)
}

fn handled(r: &Result<Handled, town::handle::Why>) -> String {
    match r {
        Ok(d) => format!("{d:?}"),
        Err(w) => format!("refused {w:?}"),
    }
}

/// Settles the holdings' coins into the ledger, as the game does after a trade.
fn settle(town: &mut Town) {
    town.life.one_purse(&mut town.soc);
}

/// Lets time pass to `target` game seconds.
fn flow(town: &mut Town, target: u64) {
    let mut tally = Tally::default();
    while town.sim.now().0 < target {
        let left = target - town.sim.now().0;
        town.advance(left.min(60) as u32, &mut tally).expect("advance without a file");
    }
}

/// Runs `days` days of the script from the town's start, checking each day. Returns the player.
pub fn run_days(town: &mut Town, days: u32, echo: bool) -> Player {
    let mut p = Player::open(town);
    let start = town.sim.now().day();
    for d in 0..u64::from(days) {
        let midnight = (start + d) * GameTime::DAY;
        for step in Step::ALL {
            flow(town, midnight + step.hour() * GameTime::HOUR);
            let line = p.step(town, step, d as u32);
            if echo {
                println!("[{}] {line}", stamp(town.sim.now()));
            }
        }
        // The day ends at the next midnight plus a minute, so the night's work has settled.
        flow(town, midnight + GameTime::DAY);
        p.close_day(town);
    }
    p
}

/// `--player-script all`: runs the script for `days` days and prints the balance. Returns whether
/// every day balanced.
pub fn run(town: &mut Town, days: u32) -> bool {
    let p = run_days(town, days, false);
    let mut ok = p.imbalances.is_empty();
    println!("player script: {days} days, {} operations, {} days checked", p.log.len(), p.days.len());
    for line in p.log.iter().take(Step::ALL.len() * 2) {
        println!("{line}");
    }
    for (day, coins, bread, loaves) in &p.days {
        println!("day {day:>3}: coins {coins} bread {bread} loaves {loaves}");
    }
    for i in &p.imbalances {
        println!("{}", i.line());
    }
    if let Some(l) = town.life.living() {
        if let Err(e) = l.reconcile() {
            println!("ledger reconcile: {e}");
            ok = false;
        }
    }
    println!("player script: {}", if ok { "the totals balance" } else { "the totals DO NOT balance" });
    println!("state hash {:016x}", town.hash());
    ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Journal;
    use world::Params;

    fn living(seed: u64) -> Town {
        let mut t = Town::new(&Params { seed, ..Params::default() }, Journal::off(), None);
        t.enable_living();
        t
    }

    /// A town with the player in it and what a step needs: person 0 holds bread and a draught.
    fn staged() -> (Town, Player) {
        let mut t = living(1);
        t.soc.goods[0].add(Item::Bread, 2);
        t.soc.goods[0].coins = t.soc.goods[0].coins.max(10);
        let p = Player::open(&mut t);
        (t, p)
    }

    fn mine(t: &Town, p: &Player, i: Item) -> u16 {
        t.soc.goods[p.who.index()].count(i)
    }

    fn coins_of(t: &Town, who: PersonId) -> u32 {
        t.life.living().map_or(0, |l| l.ledger.coins(Account::Person(who)))
    }

    #[test]
    fn take_makes_what_it_says_and_the_flow_counts_it() {
        let (mut t, mut p) = staged();
        let (meat, hide) = (mine(&t, &p, Item::Meat), mine(&t, &p, Item::Hide));
        p.step(&mut t, Step::Take, 0);
        assert_eq!((mine(&t, &p, Item::Meat), mine(&t, &p, Item::Hide)), (meat + 2, hide + 1));
        assert_eq!((t.soc.flow.made[Item::Meat as usize], t.soc.flow.made[Item::Hide as usize]), (2, 1));
    }

    #[test]
    fn buy_moves_one_item_and_the_coins_through_one_pay() {
        let (mut t, mut p) = staged();
        let (r, entries) = (PersonId(0), t.life.living().unwrap().ledger.entries().len());
        let (bread, rbread, mine_c, r_c) = (mine(&t, &p, Item::Bread), t.soc.goods[0].count(Item::Bread), coins_of(&t, p.who), coins_of(&t, r));
        p.step(&mut t, Step::Buy, 0);
        assert_eq!(mine(&t, &p, Item::Bread), bread + 1);
        assert_eq!(t.soc.goods[0].count(Item::Bread), rbread - 1);
        assert_eq!((coins_of(&t, p.who), coins_of(&t, r)), (mine_c - PRICE, r_c + PRICE));
        let new = &t.life.living().unwrap().ledger.entries()[entries..];
        assert!(new.iter().any(|e| matches!(e, Entry::Pay { coins, .. } if *coins == PRICE)), "{new:?}");
        assert!(!new.iter().any(|e| matches!(e, Entry::Mint { .. } | Entry::Sink { .. })), "a payment is one Pay, not a mint and a sink: {new:?}");
    }

    #[test]
    fn give_moves_one_meat_to_the_receiver() {
        let (mut t, mut p) = staged();
        t.soc.goods[p.who.index()].add(Item::Meat, 1);
        let r = t.soc.goods[0].count(Item::Meat);
        p.step(&mut t, Step::Give, 0);
        assert_eq!((mine(&t, &p, Item::Meat), t.soc.goods[0].count(Item::Meat)), (0, r + 1));
    }

    #[test]
    fn store_moves_one_meat_to_the_common_store() {
        let (mut t, mut p) = staged();
        t.soc.goods[p.who.index()].add(Item::Meat, 2);
        let c = t.soc.common.count(Item::Meat);
        p.step(&mut t, Step::Store, 0);
        assert_eq!((mine(&t, &p, Item::Meat), t.soc.common.count(Item::Meat)), (1, c + 1));
    }

    #[test]
    fn use_and_eat_take_one_and_the_flow_counts_it() {
        let (mut t, mut p) = staged();
        let (d, b) = (mine(&t, &p, Item::Draught), mine(&t, &p, Item::Bread));
        p.step(&mut t, Step::Use, 0);
        p.step(&mut t, Step::Eat, 0);
        assert_eq!((mine(&t, &p, Item::Draught), mine(&t, &p, Item::Bread)), (d - 1, b - 1));
        assert_eq!((t.soc.flow.used[Item::Draught as usize], t.soc.flow.used[Item::Bread as usize]), (1, 1));
    }

    #[test]
    fn sell_moves_one_hide_out_and_the_coins_in() {
        let (mut t, mut p) = staged();
        let (h, rh, c) = (mine(&t, &p, Item::Hide), t.soc.goods[0].count(Item::Hide), coins_of(&t, p.who));
        p.step(&mut t, Step::Sell, 0);
        assert_eq!((mine(&t, &p, Item::Hide), t.soc.goods[0].count(Item::Hide), coins_of(&t, p.who)), (h - 1, rh + 1, c + PRICE));
    }

    #[test]
    fn equip_puts_a_weapon_in_hand_and_the_second_use_puts_it_down() {
        let (mut t, mut p) = staged();
        let held = mine(&t, &p, Item::Knife);
        p.step(&mut t, Step::Equip, 0);
        assert_eq!(t.soc.goods[p.who.index()].wielded, Some(Item::Knife));
        p.step(&mut t, Step::Equip, 0);
        assert_eq!(t.soc.goods[p.who.index()].wielded, None);
        assert_eq!(mine(&t, &p, Item::Knife), held, "equipping moves nothing");
    }

    #[test]
    fn the_things_of_a_day_move_exactly_what_they_say() {
        let (mut t, mut p) = staged();
        let total = |t: &Town| KINDS.iter().map(|k| t.life.living().unwrap().things.total(*k)).sum::<u32>();
        let before = total(&t);
        let c = coins_of(&t, p.who);
        let line = p.step(&mut t, Step::BuyThing, 0);
        assert!(line.contains("Ok(())"), "{line}");
        let held: u32 = t.life.living().unwrap().things.held_by(p.who).iter().map(|id| u32::from(t.life.living().unwrap().things.get(*id).unwrap().qty)).sum();
        assert!((1..=2).contains(&held), "bought {held}");
        assert_eq!(coins_of(&t, p.who), c - held * THING_PRICE);
        assert_eq!(total(&t), before, "a purchase moves a thing, it makes none");
        p.step(&mut t, Step::EatThing, 0);
        assert_eq!(total(&t), before - 1, "one thing eaten");
        let kept = t.life.living().unwrap().things.held_by(p.who);
        if kept.is_empty() {
            return;
        }
        p.step(&mut t, Step::DropThing, 0);
        assert!(t.life.living().unwrap().things.held_by(p.who).is_empty(), "dropped");
        p.step(&mut t, Step::TakeThing, 0);
        assert_eq!(t.life.living().unwrap().things.held_by(p.who), kept, "taken back");
        p.step(&mut t, Step::GiveThing, 0);
        assert!(t.life.living().unwrap().things.held_by(p.who).is_empty());
        assert!(t.life.living().unwrap().things.held_by(PersonId(0)).contains(&kept[0]));
        assert_eq!(total(&t), before - 1);
    }

    #[test]
    fn a_made_up_item_a_made_up_thing_and_a_made_up_coin_are_each_found() {
        let (mut t, mut p) = staged();
        t.soc.goods[1].add(Item::Meat, 3);
        t.soc.goods[1].coins += 5;
        let id = t.life.living_mut().unwrap().things.spawn(Thing::Loaf, At::Tile(Pos::new(1, 1)), 2, Owner::Nobody).unwrap();
        let _ = id;
        p.close_day(&t);
        let kinds: Vec<&str> = p.imbalances.iter().map(|i| i.kind.as_str()).collect();
        assert!(kinds.contains(&format!("item {}", Item::Meat.name()).as_str()), "{kinds:?}");
        assert!(kinds.contains(&"thing loaf"), "{kinds:?}");
        assert!(kinds.contains(&"coins in holdings against ledger accounts"), "{kinds:?}");
        assert!(p.imbalances.iter().all(|i| i.day == p.prev.day), "each names its day");
    }

    fn balance(seed: u64, days: u32) {
        let mut t = living(seed);
        let p = run_days(&mut t, days, false);
        assert!(p.imbalances.is_empty(), "seed {seed}: {}", p.imbalances.iter().map(Imbalance::line).collect::<Vec<_>>().join("\n"));
        assert_eq!(p.days.len(), days as usize);
        // The script did something every day: the log holds every step of every day.
        assert_eq!(p.log.len(), days as usize * Step::ALL.len());
    }

    #[test]
    fn the_totals_balance_over_5_days_on_5_seeds() {
        for seed in 1..=5 {
            balance(seed, 5);
        }
    }

    #[test]
    fn the_totals_balance_over_30_days_on_5_seeds() {
        for seed in 1..=5 {
            balance(seed, 30);
        }
    }

    /// Packet 8G1: lost or duplicated items over the seed suite's fifty seeds, 5 days each. The
    /// same runs also bound "slower runs": a generous wall-clock budget (60 s, debug build) that
    /// only a gross slowdown breaks; the measured time is printed with the test's output.
    #[test]
    fn the_totals_balance_over_5_days_on_seeds_1_to_50() {
        let began = std::time::Instant::now();
        for seed in 1..=50 {
            balance(seed, 5);
        }
        let took = began.elapsed();
        println!("50 seeds, 5 days each: {} ms", took.as_millis());
        assert!(took < std::time::Duration::from_secs(60), "50 seeds of 5 days took {} ms", took.as_millis());
    }

    #[test]
    fn the_same_seed_gives_the_same_run() {
        let (mut a, mut b) = (living(2), living(2));
        run_days(&mut a, 3, false);
        run_days(&mut b, 3, false);
        assert_eq!(a.hash(), b.hash());
    }
}
