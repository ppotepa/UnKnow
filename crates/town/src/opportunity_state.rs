//! The state behind the opportunities that no board shows: offers a resident makes in talk out of
//! their own need, who took them, and how they ended. It is hashed (when not empty) with the rest
//! of `Life`. The days of a morning run it: standing offers are renewed, lapsed ones close, a keeper
//! short of a good makes a new one, and an offer nobody took for three days goes to a resident.

use lingua::stock::Stock;
use crate::item_words::ItemWords;
use crate::opportunity::{Channels, Opportunity, OpportunityId, OpportunityStatus, Origin};
use crate::{Life, Note, Source};
use kernel::rng::{draw_below, stream};
use kernel::{CityId, GameTime, Hash64, PersonId, PlaceId, Unit};
use know::Held;
use overmind::Society;
use world::items::{stock_for, Item};
use world::{Activity, Evidence, Stuff, World};

/// The tag of a spoken offer in an opportunity id (`n | 4 << 28`; the board's are 1 to 3).
const SPOKEN_TAG: u32 = 4 << 28;
/// An offer nobody took for this many days goes to a resident, if one will.
pub const IDLE_DAYS: u32 = 3;
/// The offers kept, finished ones going first.
pub const KEPT_OFFERS: usize = 32;
/// The hour of the evening by which a delivery is wanted.
const DUE_HOUR: u64 = 18;
/// Keeps the draw for who takes an offer apart from the town's other draws.
const TAKEN_SALT: u64 = 0x0DD5_0001;

/// One offer made in talk: a keeper short of a good wants it brought.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Spoken {
    /// Its number among the spoken offers, from 1; never reused.
    pub n: u32,
    pub issuer: PersonId,
    /// Where it is to be brought, if it is somewhere.
    pub place: Option<PlaceId>,
    pub item: Item,
    pub count: u16,
    pub reward: u32,
    /// The day it was first spoken of.
    pub day: u32,
    /// Evening of the day it stands for; an open offer is renewed each morning.
    pub deadline: GameTime,
    pub status: OpportunityStatus,
    /// How the player came to hear of it; none until they do.
    pub channels: Channels,
}

impl Spoken {
    /// The id the offer goes by whoever lists it.
    pub fn id(&self) -> OpportunityId {
        OpportunityId(self.n | SPOKEN_TAG)
    }

    /// The offer as the list of opportunities shows it.
    pub fn view(&self, city: CityId) -> Opportunity {
        let tongue = crate::speech::default_tongue();
        let coins = tongue.line(&if self.reward == 1 { Stock::CoinOne } else { Stock::Coins { n: self.reward } });
        let items = self.item.count_words(self.count);
        Opportunity {
            id: self.id(),
            city,
            origin: Origin::Spoken(self.n),
            issuer: self.issuer,
            place: self.place,
            wants: vec![(self.item, self.count)],
            reward: self.reward,
            deadline: Some(self.deadline),
            status: self.status,
            channels: self.channels,
            day: self.day,
            text: tongue.line(&Stock::OfferWanted { items: &items, coins: &coins }),
        }
    }
}

/// Every spoken offer, oldest first.
#[derive(Clone, Default, Debug)]
pub struct Opportunities {
    /// The number of the last offer made.
    last: u32,
    spoken: Vec<Spoken>,
}

fn evening(day: u32) -> GameTime {
    GameTime(u64::from(day) * GameTime::DAY + DUE_HOUR * GameTime::HOUR)
}

impl Opportunities {
    /// True when nothing was ever offered (and so nothing is hashed).
    pub fn is_empty(&self) -> bool {
        self.last == 0 && self.spoken.is_empty()
    }

    /// Every offer kept, oldest first.
    pub fn all(&self) -> &[Spoken] {
        &self.spoken
    }

    fn index(&self, id: OpportunityId) -> Option<usize> {
        if id.0 & !(SPOKEN_TAG - 1) != SPOKEN_TAG {
            return None;
        }
        self.spoken.iter().position(|s| s.id() == id)
    }

    /// The offer with this id, if it is one and is still kept.
    pub fn get(&self, id: OpportunityId) -> Option<&Spoken> {
        self.index(id).map(|k| &self.spoken[k])
    }

    /// The open offer this person has made of this good, if any.
    pub fn open_of(&self, issuer: PersonId, item: Item) -> Option<&Spoken> {
        self.spoken.iter().find(|s| s.issuer == issuer && s.item == item && s.status == OpportunityStatus::Open)
    }

    /// A resident wants `count` of `item` brought for `reward` coins. None when they have an open
    /// offer of the same good already.
    pub fn offer(&mut self, issuer: PersonId, place: Option<PlaceId>, item: Item, count: u16, reward: u32, day: u32) -> Option<OpportunityId> {
        if count == 0 || self.open_of(issuer, item).is_some() {
            return None;
        }
        self.last += 1;
        let s = Spoken { n: self.last, issuer, place, item, count, reward, day, deadline: evening(day), status: OpportunityStatus::Open, channels: Channels::default() };
        let id = s.id();
        self.spoken.push(s);
        while self.spoken.len() > KEPT_OFFERS {
            let finished = self.spoken.iter().position(|s| !matches!(s.status, OpportunityStatus::Open | OpportunityStatus::Taken(_)));
            let k = finished.or_else(|| self.spoken.iter().position(|s| s.status == OpportunityStatus::Open)).unwrap_or(0);
            self.spoken.remove(k);
        }
        Some(id)
    }

    /// The player heard of the offer from `by`: from the issuer is `SPOKEN`, from anyone else `RUMOUR`.
    /// False when there is no such offer.
    pub fn told(&mut self, id: OpportunityId, by: PersonId) -> bool {
        let Some(k) = self.index(id) else { return false };
        let bit = if self.spoken[k].issuer == by { Channels::SPOKEN } else { Channels::RUMOUR };
        self.spoken[k].channels = self.spoken[k].channels.with(bit);
        true
    }

    /// The player takes an open offer up. False when it is not open.
    pub fn take(&mut self, id: OpportunityId, player: PersonId) -> bool {
        match self.index(id) {
            Some(k) if self.spoken[k].status == OpportunityStatus::Open => {
                self.spoken[k].status = OpportunityStatus::Taken(player);
                true
            }
            _ => false,
        }
    }

    /// The offer taken up is done. False when it was not taken.
    pub fn finish(&mut self, id: OpportunityId) -> bool {
        match self.index(id) {
            Some(k) if matches!(self.spoken[k].status, OpportunityStatus::Taken(_)) => {
                self.spoken[k].status = OpportunityStatus::Done;
                true
            }
            _ => false,
        }
    }

    /// The offers the player has heard of, as opportunities, by id.
    pub fn projected(&self, city: CityId) -> Vec<Opportunity> {
        self.spoken.iter().filter(|s| s.channels.0 != 0).map(|s| s.view(city)).collect()
    }

    /// Feeds every offer into a hash, in order.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.last).u64(self.spoken.len() as u64);
        for s in &self.spoken {
            h.u32(s.n).u32(s.issuer.0).u32(s.place.map_or(u32::MAX, |p| p.0)).u8(s.item as u8).u16(s.count);
            h.u32(s.reward).u32(s.day).u64(s.deadline.0).u8(s.channels.0);
            match s.status {
                OpportunityStatus::Open => { h.u8(0); }
                OpportunityStatus::Taken(p) => { h.u8(1).u32(p.0); }
                OpportunityStatus::Done => { h.u8(2); }
                OpportunityStatus::Lapsed => { h.u8(3); }
                OpportunityStatus::TakenByOther(p) => { h.u8(4).u32(p.0); }
            }
        }
    }
}

/// What a keeper pays for the bringing of `count` of `item`: a quarter of its worth, at least 2 coins.
pub fn delivery_reward(item: Item, count: u16) -> u32 {
    (item.base() * u32::from(count) / 4).max(2)
}

/// True when a resident has an hour of the day that is their own (a talk or an errand in their routine).
fn has_free_time(p: &world::Person) -> bool {
    p.routine.iter().any(|s| matches!(s.activity, Activity::Social | Activity::Errand))
}

impl Life {
    /// The spoken offers and how they stand.
    pub fn opportunities(&self) -> &Opportunities {
        &self.opps
    }

    /// The spoken offers, to mark as heard of, taken or done.
    pub fn opportunities_mut(&mut self) -> &mut Opportunities {
        &mut self.opps
    }

    /// The player takes up a spoken offer, if the shared checks allow it (`opportunity::can_accept_at`).
    pub fn accept_spoken(&mut self, id: OpportunityId, player: PersonId, now: GameTime) -> Result<(), &'static str> {
        let op = self.opps.get(id).ok_or(crate::opportunity::refusal(Stock::RefuseGone))?.view(CityId::default());
        crate::opportunity::can_accept_at(&op, player, now)?;
        if self.opps.take(id, player) {
            Ok(())
        } else {
            Err(crate::opportunity::refusal(Stock::RefuseTaken))
        }
    }

    /// The morning of the offers: see `opps_day`. Called once a day from the town's morning.
    pub(crate) fn opportunities_day(&mut self, cx: &mut crate::Ctx) {
        let now = cx.sim.now();
        self.opps_day(now, cx.sim.world(), cx.soc, &cx.board.notes);
    }

    /// Closes offers whose good has come in, renews the standing ones to this evening, hands one
    /// offer untaken for `IDLE_DAYS` to a resident of the matching trade with time of their own (one
    /// a day, by a draw of the seed), and then lets each keeper short of a good, with the coins, make
    /// an offer. The issuer remembers who took theirs.
    pub(crate) fn opps_day(&mut self, now: GameTime, world: &World, soc: &mut Society, notes: &[Note]) {
        let day = now.day() as u32;
        for s in &mut self.opps.spoken {
            if s.status == OpportunityStatus::Open {
                if soc.goods.get(s.issuer.index()).is_some_and(|g| g.count(s.item) >= s.count) {
                    s.status = OpportunityStatus::Lapsed;
                } else {
                    s.deadline = evening(day);
                }
            }
        }
        let due = self.opps.spoken.iter().position(|s| s.status == OpportunityStatus::Open && day >= s.day + IDLE_DAYS);
        if let Some(k) = due {
            let (n, issuer, item) = (self.opps.spoken[k].n, self.opps.spoken[k].issuer, self.opps.spoken[k].item);
            let ready: Vec<PersonId> = world
                .people
                .iter()
                .filter(|p| p.id != issuer && stock_for(&p.trade).iter().any(|&(i, _)| i == item) && has_free_time(p))
                .map(|p| p.id)
                .collect();
            if !ready.is_empty() {
                let who = ready[draw_below(self.seed, stream::TALK, u64::from(n), u64::from(day), TAKEN_SALT, ready.len() as u32) as usize];
                self.opps.spoken[k].status = OpportunityStatus::TakenByOther(who);
                let claim = crate::claims::offered_on(who, issuer, Stuff::Item(item as u8), day);
                let held = Held { claim, confidence: Unit::from_percent(90), evidence: Evidence::Told, teller: Some(who), via: None, hops: 0, acquired: now, worn: 0 };
                soc.minds.learn_held(issuer, held);
            }
        }
        for note in notes {
            let (Source::Lacks(place, item), Some(issuer)) = (note.source.clone(), note.author) else { continue };
            let reward = delivery_reward(item, 2);
            if soc.goods.get(issuer.index()).is_some_and(|g| g.coins >= reward) {
                self.opps.offer(issuer, Some(place), item, 2, reward, day);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commerce::fixture::town;
    use world::items::Holdings;

    const KEEPER: PersonId = PersonId(1);
    const PLAYER: PersonId = PersonId(0);

    fn lacks_note(issuer: PersonId, place: PlaceId, item: Item) -> Note {
        Note { id: 1, section: crate::Section::Goods, source: Source::Lacks(place, item), claim: None, text: "Wanted".to_string(), read: false, author: Some(issuer), backers: Vec::new(), reward: 0, day: 0 }
    }

    fn morning(day: u32) -> GameTime {
        GameTime(u64::from(day) * GameTime::DAY + 7 * GameTime::HOUR)
    }

    #[test]
    fn a_keeper_short_of_a_good_offers_a_delivery_job() {
        let mut t = town();
        t.soc.goods[KEEPER.index()] = Holdings { coins: 50, ..Holdings::default() };
        let notes = [lacks_note(KEEPER, PlaceId(2), Item::Bread)];
        t.life.opps_day(morning(0), t.sim.world(), &mut t.soc, &notes);
        let offers = t.life.opportunities().all();
        assert_eq!(offers.len(), 1);
        let s = &offers[0];
        assert_eq!((s.issuer, s.item, s.count, s.status), (KEEPER, Item::Bread, 2, OpportunityStatus::Open));
        assert_eq!(s.reward, delivery_reward(Item::Bread, 2));
        assert_eq!(s.deadline, GameTime(18 * GameTime::HOUR));
        // The same lack the next morning is the same offer, and a keeper without the coins offers nothing.
        t.life.opps_day(morning(1), t.sim.world(), &mut t.soc, &notes);
        assert_eq!(t.life.opportunities().all().len(), 1);
        t.soc.goods[KEEPER.index()].coins = 0;
        t.life.opps_day(morning(1), t.sim.world(), &mut t.soc, &[lacks_note(KEEPER, PlaceId(2), Item::Hide)]);
        assert_eq!(t.life.opportunities().all().len(), 1);
    }

    #[test]
    fn an_untaken_job_is_taken_by_a_resident_on_the_third_day() {
        let mut t = town();
        t.soc.goods[KEEPER.index()] = Holdings::default();
        t.life.opps.offer(KEEPER, None, Item::Bread, 2, 3, 0);
        for day in 1..IDLE_DAYS {
            t.life.opps_day(morning(day), t.sim.world(), &mut t.soc, &[]);
            assert_eq!(t.life.opportunities().all()[0].status, OpportunityStatus::Open, "day {day}");
        }
        t.life.opps_day(morning(IDLE_DAYS), t.sim.world(), &mut t.soc, &[]);
        let OpportunityStatus::TakenByOther(who) = t.life.opportunities().all()[0].status else { panic!("not taken on the third day") };
        let person = t.sim.world().person(who);
        assert!(stock_for(&person.trade).iter().any(|&(i, _)| i == Item::Bread), "{} is a {}", person.name, person.trade);
        assert_ne!(who, KEEPER);
        assert!(who.index() < t.sim.world().people.len(), "a resident, not the player (who is last)");
    }

    #[test]
    fn the_issuer_remembers_who_did_it() {
        let mut t = town();
        t.soc.goods[KEEPER.index()] = Holdings::default();
        t.life.opps.offer(KEEPER, None, Item::Bread, 2, 3, 0);
        t.life.opps_day(morning(IDLE_DAYS), t.sim.world(), &mut t.soc, &[]);
        let OpportunityStatus::TakenByOther(who) = t.life.opportunities().all()[0].status else { panic!("not taken") };
        let claim = crate::claims::offered_on(who, KEEPER, Stuff::Item(Item::Bread as u8), IDLE_DAYS);
        assert!(t.soc.minds.held(KEEPER, &claim).is_some(), "the issuer holds no memory of {who:?}");
    }

    #[test]
    fn an_offer_closes_when_the_good_comes_in() {
        let mut t = town();
        t.soc.goods[KEEPER.index()] = Holdings::default();
        t.life.opps.offer(KEEPER, None, Item::Bread, 2, 3, 0);
        t.soc.goods[KEEPER.index()].add(Item::Bread, 2);
        t.life.opps_day(morning(1), t.sim.world(), &mut t.soc, &[]);
        assert_eq!(t.life.opportunities().all()[0].status, OpportunityStatus::Lapsed);
    }

    #[test]
    fn who_told_the_player_decides_the_channel_and_unheard_offers_are_not_listed() {
        let mut t = town();
        let id = t.life.opps.offer(KEEPER, None, Item::Bread, 2, 3, 0).unwrap();
        assert!(t.life.opportunities().projected(CityId::default()).is_empty());
        assert!(t.life.opps.told(id, KEEPER));
        let heard = t.life.opportunities().projected(CityId::default());
        assert_eq!(heard.len(), 1);
        assert!(heard[0].channels.has(Channels::SPOKEN) && !heard[0].channels.has(Channels::RUMOUR));
        assert!(t.life.opps.told(id, PersonId(5)));
        let heard = t.life.opportunities().projected(CityId::default());
        assert!(heard[0].channels.has(Channels::SPOKEN) && heard[0].channels.has(Channels::RUMOUR));
        assert_eq!(heard[0].origin, Origin::Spoken(1));
        assert!(!t.life.opps.told(OpportunityId(1 << 28 | 1), KEEPER), "a board id is not a spoken offer");
    }

    #[test]
    fn a_spoken_offer_is_taken_once_and_not_after_its_evening() {
        let mut t = town();
        let id = t.life.opps.offer(KEEPER, None, Item::Bread, 2, 3, 0).unwrap();
        assert_eq!(t.life.accept_spoken(id, PLAYER, GameTime(19 * GameTime::HOUR)), Err("It is too late for that."));
        assert_eq!(t.life.accept_spoken(id, PLAYER, GameTime(9 * GameTime::HOUR)), Ok(()));
        assert_eq!(t.life.accept_spoken(id, PLAYER, GameTime(9 * GameTime::HOUR)), Err("You have taken this up already."));
        assert!(t.life.opps.finish(id));
        assert_eq!(t.life.opportunities().get(id).map(|s| s.status), Some(OpportunityStatus::Done));
    }

    #[test]
    fn the_offers_kept_are_bounded_and_finished_ones_go_first() {
        let mut o = Opportunities::default();
        let first = o.offer(KEEPER, None, Item::Bread, 1, 2, 0).unwrap();
        o.take(first, PLAYER);
        for k in 0..KEPT_OFFERS as u32 {
            o.offer(PersonId(10 + k), None, Item::Hide, 1, 2, 0);
        }
        assert_eq!(o.all().len(), KEPT_OFFERS);
        assert!(o.get(first).is_some(), "a job in hand is kept");
    }

    #[test]
    fn new_state_is_in_the_domain_hash_and_equal_across_two_runs() {
        let (mut a, mut b, c) = (town(), town(), town());
        assert_eq!(a.life.hash(), c.life.hash(), "an empty state adds nothing to the hash");
        a.life.opps.offer(KEEPER, None, Item::Bread, 2, 3, 0);
        assert_ne!(a.life.hash(), c.life.hash());
        b.life.opps.offer(KEEPER, None, Item::Bread, 2, 3, 0);
        assert_eq!(a.life.hash(), b.life.hash());
        let id = a.life.opps.get(OpportunityId(1 | SPOKEN_TAG)).unwrap().id();
        a.life.opps.told(id, KEEPER);
        assert_ne!(a.life.hash(), b.life.hash(), "the way it was heard of is hashed");
        let (mut x, mut y) = (town(), town());
        x.life.trades.record(crate::commerce::TradeRecord { day: 1, keeper: KEEPER, customer: PLAYER, lines: vec![(Item::Bread, 1)], coins: 2 });
        assert_ne!(x.life.hash(), y.life.hash());
        y.life.trades.record(crate::commerce::TradeRecord { day: 1, keeper: KEEPER, customer: PLAYER, lines: vec![(Item::Bread, 1)], coins: 2 });
        assert_eq!(x.life.hash(), y.life.hash());
    }
}
