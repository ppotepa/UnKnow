# CONTRACTS: the interface the coordinator fixes up front (B0)

Checked against: `world::items::{Item, Holdings, wanted_by}` (10 items; `Holdings{coins:u32, counts:[u16;10], wielded, worn}`), `overmind::trade::{Deal{seller,buyer,item,count:u16,coins:u32}, ask, bid, give_way, DISTRUST}`, `town::board::{Section{News,Work,Requests,Goods}, Source{Town,Warning(u32),Request(u32),Hands(PlaceId,PersonId),Help(PersonId,u32),Sells(PlaceId),Lacks(PlaceId,Item)}, Note{id,section,source,claim,text,read,author:Option<PersonId>,backers,reward:u16,day}}`, `town::commitment::{Offer,Ledger,Asset,Condition,Status,Error,Resolution}`, `town::request::Request`, `town::shift::{Shift,Job}`, `app_game::converse::{Conversation{who,stage,deal,trade,request,...}, Stage{Group,Act,Topic,Tone,Over,Wares,Bid,Terms}, Pick, Item{label,pick}}`, `app_game::pointer::{Act{Look,Chat,Do(Action)}, Menu{goal,at,rows:Vec<(Act,bool)>}}`, `world::capabilities::{Object,Action,actions,rule}` (objects only), `pane::Painter::bits(x,y,rows:&[u8],scale,color)` (1 bit per pixel rows), `pane::icon(seed,word)->[u8;8]` (today's procedural mark).
Names here are the contract. The agent that owns a file may add fields, never remove or rename; a needed change goes in the report.

## C1. Interaction capabilities (S, `town/src/interaction.rs`) - G01, G10
```rust
/// What one person may be asked or offered, by kind. Objects keep `world::capabilities::Action`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum InteractionKind { Talk, Inspect, BrowseWares, Trade, AskForWork, OfferItem, AskDirections, KnownInfo }
// Reserved for the next round (do not add yet): Reserve, Borrow, OfferService, RequestService, ReportIncident.

/// One row of a person's menu.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Available { pub kind: InteractionKind, pub enabled: bool, pub why_not: Option<&'static str>, /** wares, jobs: a number shown beside the row */ pub count: u16 }

/// How much of a thing the player may be told, from least to most private.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Visibility { Observable, Public, Disclosed, Private }

/// The rows for `target`, in menu order, from what is true now. Pure.
pub fn available(sim: &sim::Sim, soc: &overmind::Society, board: &crate::Board, life: &crate::Life, player: kernel::PersonId, target: kernel::PersonId) -> Vec<Available>;
```
Order of rows: Talk, BrowseWares, Trade, AskForWork, OfferItem, Inspect, AskDirections, KnownInfo. A row is listed only when the kind exists for this person at all (a person with no goods and no trade has no BrowseWares/Trade); `enabled=false` with a `why_not` when it exists but cannot be done now (shut shop, distrusted: `overmind::trade::DISTRUST`, no hand needed).

## C2. Public offer (S, `town/src/commerce.rs`) - G04
```rust
/// One line of what a keeper puts before a customer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OfferLine { pub item: world::items::Item, pub shown: u16, pub price: Option<u32> /* ask for one; None = will not deal */ }
/// The public offer: only what the keeper would sell. Stock held back (see `reserved`) is not shown and not sold.
pub fn public_offer(soc: &overmind::Society, sim: &sim::Sim, keeper: kernel::PersonId, customer: kernel::PersonId) -> Vec<OfferLine>;
/// Units of `item` the keeper keeps for their own use. Today: 0 for all but food of a keeper with a household, then 1. Integer, deterministic.
pub fn reserved(soc: &overmind::Society, keeper: kernel::PersonId, item: world::items::Item) -> u16;
/// The coins the keeper would pay the customer for one of the customer's items, if any.
pub fn buy_line(soc: &overmind::Society, sim: &sim::Sim, keeper: kernel::PersonId, customer: kernel::PersonId, item: world::items::Item) -> Option<u32>;
```
`app_game::shop::wares()` must stop iterating `soc.goods[keeper].items()` and use `public_offer`/`buy_line` (G, wave 2).

## C3. Lots, haggling, settlement (S, `overmind/src/trade.rs`) - G05, G06, G18
```rust
/// One or more kinds of goods changing hands, with one total price. Max 4 lines, no repeated item, counts > 0.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Lot { pub seller: PersonId, pub buyer: PersonId, pub lines: Vec<(Item, u16)>, pub coins: u32, /** goods the buyer gives in part payment (barter), may be empty */ pub swap: Vec<(Item, u16)> }
/// The keeper's asking price for a lot: the sum of `ask` per line, less the lot discount (3 to 4 units 95%, 5 or more 90%, integer). None if any line is refused.
pub fn ask_lot(lines: &[(Item, u16)], held: &Holdings, toward: Relation, mood: Tension) -> Option<u32>;
/// The bid for a lot the keeper buys (sum of `bid`, no discount). None if any line is refused.
pub fn bid_lot(lines: &[(Item, u16)], held: &Holdings, wanted: &dyn Fn(Item) -> bool, toward: Relation, mood: Tension) -> Option<u32>;
/// A haggle in progress. `ask` is what the keeper wants now; `floor` is the lowest they will take (ask * give_way / 100 of the first ask, from the contest's outcome); `patience` falls by one at each refused or countered offer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Haggle { pub ask: u32, pub floor: u32, pub patience: u8 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reply { Accept(u32), Counter(u32), Refuse }
impl Haggle {
    /// Starts at `ask` for a seller. `give_way_pct` comes from `give_way(outcome)`; `patience` from the keeper's temperament (3 to 6).
    pub fn new(ask: u32, give_way_pct: u32, patience: u8) -> Haggle;
    /// The keeper answers an offer of `offer` coins for the whole lot. offer >= ask: Accept(offer.min(ask)). offer < floor: Counter(midpoint of ask and floor, rounded up, never below floor) while patience > 0, else Refuse. floor <= offer < ask: Counter(max(floor, (offer+ask+1)/2)) until offer >= that counter, then Accept(offer). Always lowers `ask` to the counter. Patience -1 per call that does not accept.
    pub fn respond(&mut self, offer: u32) -> Reply;
}
/// Why a lot cannot be settled.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal { SellerLacks(Item), BuyerLacksCoins, BuyerLacksSwap(Item), Empty }
/// Checks every line against both holdings before moving anything; then moves goods and coins at once, or changes nothing.
pub fn settle_lot(lot: &Lot, seller: &mut Holdings, buyer: &mut Holdings) -> Result<(), Refusal>;
```
Executing a lot in the live game must go through the existing exchange path that executes a `Deal` (the Moment's `deal`, `exchange_kept`, `life.one_purse`) so the ledger stays whole. `settle_lot` is the pure check and the unit-tested rule. S finds the executor and says how a Lot is run there; G calls it.

## C4. Opportunity (S, `town/src/opportunity.rs`) - G07, G08, G09, G23
```rust
/// A city of the world. One city today; ids are never reused.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)] pub struct CityId(pub u16);   // kernel
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)] pub struct OpportunityId(pub u32);
/// Where the work came from in today's engine. One id however it was heard of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin { Task(u32) /* leader's task */, Request(u32), Shift /* the winter hand */, Spoken(u32) /* an offer made in talk, wave 2 */ }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OpportunityStatus { Open, Taken(PersonId), Done, Lapsed, TakenByOther(PersonId) }
/// Bits of the ways the player may have heard of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)] pub struct Channels(pub u8);   // BOARD 1, SPOKEN 2, RUMOUR 4, DIRECT 8
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Opportunity {
    pub id: OpportunityId, pub city: CityId, pub origin: Origin, pub issuer: PersonId,
    /// Where the work is done, if it is somewhere.
    pub place: Option<PlaceId>,
    /// What the issuer asks to be brought or made, if it is goods.
    pub wants: Vec<(Item, u16)>,
    pub reward: u32,
    pub deadline: Option<GameTime>,
    pub status: OpportunityStatus,
    pub channels: Channels,
    /// Day posted or first spoken of.
    pub day: u32,
    /// The words of the paper or the offer, as the board shows them.
    pub text: String,
}
/// Wave 1: every open or recent opportunity today's engine knows, projected from the board notes, requests, leader tasks and the winter shift. No new state, nothing hashed. Order: by id.
pub fn listed(sim: &sim::Sim, soc: &overmind::Society, board: &crate::Board, life: &crate::Life, city: CityId) -> Vec<Opportunity>;
/// The id a board note stands for (stable across ticks): `OpportunityId` from Source: Request(n) -> n | 1<<28, Warning(task mark) -> task | 2<<28, Hands(place, _) -> place.0 | 3<<28.
pub fn id_of(note: &crate::board::Note) -> Option<OpportunityId>;
/// One acceptance for every origin. Delegates to the three existing paths (task, request, shift) in `app_game` today; wave 2 moves their common checks here.
pub fn can_accept(op: &Opportunity, player: PersonId) -> Result<(), &'static str>;
```
Wave 2 (S4) adds `Opportunities` state (spoken offers, taken-by-other, history) with `hash_into`, a field of `Life`.

## C5. IconId (G, `pane/src/icons.rs`) - G02, G03
```rust
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IconId { GoldCoin, Job, Trade, Request, Rumour, Inventory, Location, Reputation, Time, Warning, Unknown, Notice, Talk, Inspect, Heart, Lock, Check, Item(world::items::Item), Profession(u8) }
/// A drawn icon: up to two 1-bit layers (rim then fill, each with its own ink slot), 8, 12 or 16 pixels square.
pub struct Glyph { pub size: u8, pub rim: &'static [u8], pub fill: &'static [u8] }
pub fn glyph(id: IconId, size: u8) -> Glyph;                       // size snaps to 8, 12, 16
pub fn draw(p: &mut Painter, id: IconId, x: i32, y: i32, size: u8, scale: i32, rim: u8, fill: u8);
/// The coin and its amount, the one way money is drawn anywhere: "[coin] 12".
pub fn draw_money(p: &mut Painter, font: &Font, x: i32, y: i32, coins: u32, ink: u8) -> i32;  // returns the width used
```
Hand-drawn bit tables (no seeds, no noise). `Profession(u8)` indexes `PROFESSIONS: [&str; N]` of the trade words the game uses (find them from `world::items::stock_for` and the genesis trades).

## C6. Trade view-model (G, `app-game/src/trade_screen.rs`) - G05
```rust
/// What the trade window draws; built from the game each frame, no logic of its own.
pub struct TradeView { pub keeper: PersonId, pub keeper_name: String, pub keeper_role: String, pub purse: u32, pub keeper_purse_known: bool,
    pub theirs: Vec<Slot>, pub mine: Vec<Slot>, pub cart_buy: Vec<(Item,u16)>, pub cart_sell: Vec<(Item,u16)>,
    pub total: u32, pub offer: u32, pub can_pay: bool, pub reply: String, pub last: Option<String> }
pub struct Slot { pub item: Item, pub count: u16, pub price: Option<u32>, pub chosen: bool }
```

## C7. Spoken surface (L) - G06, G09
Intents are existing `town`/`lingua` types; L adds no new public type except in its own crates. The bridge from a typed line to the shared state is: line -> intent -> `Conversation.deal`/`Conversation.stage` (and, for work, the Opportunity acceptance) -> the same `Pick`s the menu uses. A utterance that the menu can do must have a typed form, and the reverse.
