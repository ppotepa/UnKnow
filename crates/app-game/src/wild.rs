//! The wild around the town: the boar at its lair and a few squirrels, one
//! strike at a time; the kill carried home past whoever sees it; and the meat
//! given to the common store or to one household.

use town::item_words::ItemWords;
use crate::claims;
use crate::game::Game;
use kernel::rng::stream;
use kernel::{draw_below, EventId, GameTime, PersonId, PlaceId};
use know::Onlooker;
use overmind::{strike, thanks_claim, Beast, Blow, Moment, Op};
use world::items::Item;
use world::things::{Lot, Operation};
use world::{Attribute, Pos, Tension, World};

/// How many squirrels the wild holds.
const SQUIRRELS: u32 = 3;
/// Store units one cut of meat adds to the town's stores.
const STORES_PER_MEAT: u16 = 5;
/// Frames a line at the foot of the screen stays up.
const TOAST_FRAMES: u64 = 240;
/// How far, in steps, a person may see the player carry the kill.
const SEEN_FROM: u32 = 10;
/// The hunger (of 100) from which a person counts as hungry; the same as the town's own line.
const HUNGRY: u8 = 60;

/// A beast in the wild.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Creature {
    pub beast: Beast,
    pub at: Pos,
    /// Where it lives; a beast that runs stays near it.
    pub home: Pos,
    pub alive: bool,
}

/// The beasts of a world: the boar at the lair and squirrels at seeded tiles of
/// the wild away from it. None when the town has no wild.
pub fn place(world: &World) -> Vec<Creature> {
    let Some(lair) = world.lair else { return Vec::new() };
    let mut out = vec![Creature { beast: Beast::Boar, at: lair, home: lair, alive: true }];
    let away: Vec<Pos> = world.wild.iter().copied().filter(|p| p.steps_to(lair) >= 5).collect();
    for k in 0..SQUIRRELS.min(away.len() as u32) {
        let at = away[draw_below(world.params.seed, stream::TERRAIN, 0x5351_5249, k as u64, 0, away.len() as u32) as usize];
        if out.iter().all(|c| c.at != at) {
            out.push(Creature { beast: Beast::Squirrel, at, home: at, alive: true });
        }
    }
    out
}

impl Game {
    /// Moves the player, for a developer's run: "lair" next to the boar, "board"
    /// below the notice board, "store", "tavern", "home", "shrine" or "workshop"
    /// on the step before the door of the first such building, "in:tavern" and the like inside that door, or "x,y" in
    /// tiles. Anything else leaves them be.
    pub fn place_player(&mut self, spec: &str) {
        let world = self.sim.world();
        let building = |name: &str| world.built.iter().find(|b| format!("{:?}", world.place(b.place).kind).eq_ignore_ascii_case(name));
        if let Some(name) = spec.strip_prefix("in:") {
            if let Some(place) = building(name).map(|b| b.place) {
                self.put_in(place);
                self.facing = sim::Facing::Up;
            }
            return;
        }
        let at = match spec {
            "lair" => world.lair.and_then(|l| world.wild.iter().copied().filter(|&p| p != l).min_by_key(|p| (p.steps_to(l), p.y, p.x))),
            "board" => Some(Pos::new(self.board.at.x, self.board.at.y + 1)),
            _ => building(spec).map(|b| b.step).or_else(|| spec.split_once(',').and_then(|(x, y)| Some(Pos::new(x.trim().parse().ok()?, y.trim().parse().ok()?)))),
        };
        if let Some(p) = at.filter(|&p| self.standable(p)) {
            self.stand_on(p);
        }
    }

    /// A live beast within one step of the player.
    pub fn beast_in_reach(&self) -> Option<usize> {
        let here = self.player_tile();
        self.beasts.iter().position(|b| b.alive && b.at.steps_to(here) <= 1 && !self.indoors())
    }

    /// The moment for operations the player or a villager decides alone.
    pub(crate) fn alone(&mut self, who: PersonId, ops: &[Op]) -> Vec<overmind::Done> {
        self.alone_ids(who, ops).0
    }

    /// Like `alone`, with the event of each operation in the chronicle; each
    /// is caused by the event now being handled.
    pub(crate) fn alone_ids(&mut self, who: PersonId, ops: &[Op]) -> (Vec<overmind::Done>, Vec<Option<EventId>>) {
        let n = self.sim.bodies().len();
        let mut tension: Vec<Tension> = (0..n as u32).map(|i| self.sim.tension(PersonId(i))).collect();
        tension.push(self.player_tension);
        let mut m = Moment { now: self.sim.now(), seed: self.sim.world().params.seed, mood: self.sim.mood(), place: self.place_here(), tension: &mut tension, near: &[], deal: None };
        let done = self.soc.alone(who, ops, &mut m);
        for (i, &t) in tension.iter().take(n).enumerate() {
            if t != self.sim.tension(PersonId(i as u32)) {
                self.sim.set_tension(PersonId(i as u32), t);
            }
        }
        self.player_tension = tension[n];
        let names = crate::converse::Names { style: crate::converse::Style::Menu, ..self.names() };
        let lines: Vec<String> = done.iter().map(|d| d.spell(&names)).collect();
        self.log.extend(lines);
        let cause = self.journal.cause();
        let ids = self.jot_done(&done, [cause, None]);
        (done, ids)
    }

    pub(crate) fn say_toast(&mut self, text: String) {
        self.note_line_claim(crate::lines::Thread::Here, crate::lines::Source::Saw, None, text.clone(), None);
        self.toast = Some((text, self.age + TOAST_FRAMES));
    }

    /// The player strikes a beast once: from Body, the weapon in hand and the armour worn.
    pub fn strike(&mut self, i: usize) {
        let Some(c) = self.beasts.get(i).copied().filter(|c| c.alive) else { return };
        let held = self.soc.goods[self.player.index()];
        let attack = held.wielded.map_or(0, |w| w.effect().attack);
        let guard = held.worn.map_or(0, |a| a.effect().guard);
        let body = self.soc.people[self.player.index()].sheet.attribute(Attribute::Body);
        let salt = self.sim.now().0 ^ (self.strikes as u64 + 1) << 40;
        self.strikes += 1;
        let blow = strike(c.beast, body, attack, guard, self.sim.world().params.seed, salt);
        let result = match blow {
            Blow::Killed => "killed".to_string(),
            Blow::Fled => "fled".to_string(),
            Blow::Wounded(by) => format!("wounded:{by}"),
        };
        let beast = if c.beast == Beast::Boar { "boar" } else { "squirrel" };
        let cause = self.journal.cause();
        let deed = self.jot_deed_claim(None, &format!("you strike {beast} {result} at:{},{} health:{}", c.at.x, c.at.y, self.soc.health[self.player.index()]), cause);
        self.journal.open(deed);
        self.struck = Some((i, blow, self.anim));
        self.pointer.combat.record(i, blow, self.anim);
        self.struck(i, c, blow);
        self.journal.close(deed);
    }

    /// What follows a strike: the spoils or the wound, a fall, a kill, a beast that runs.
    fn struck(&mut self, i: usize, c: Creature, blow: Blow) {
        let health = self.soc.health[self.player.index()];
        self.alone(self.player, &blow.ops(self.player, c.beast));
        if matches!(blow, Blow::Wounded(by) if by >= health) {
            self.soc.health[self.player.index()] = 0;
            self.fall();
            return;
        }
        let name = c.beast.name();
        let text = match blow {
            Blow::Killed => {
                self.beasts[i].alive = false;
                if c.beast == Beast::Boar {
                    self.boar_killed(c.at);
                }
                let spoils: Vec<String> = c.beast.spoils().iter().map(|&(item, n)| item.count_words(n)).collect();
                format!("You strike {name}. It falls. You take {}.", spoils.join(" and "))
            }
            Blow::Fled => {
                self.flee(i);
                format!("You strike at {name}, but it runs off.")
            }
            Blow::Wounded(by) => format!("{} gores you: health -{by}.", capital(name)),
        };
        self.say_toast(text);
    }

    /// A beast that got away runs to another tile of the wild near its home.
    fn flee(&mut self, i: usize) {
        let world = self.sim.world();
        let c = self.beasts[i];
        let here = self.player_tile();
        let spots: Vec<Pos> = world.wild.iter().copied().filter(|p| p.steps_to(c.home) <= 6 && p.steps_to(here) >= 3 && free_of_beasts(&self.beasts, i, *p)).collect();
        if !spots.is_empty() {
            let k = draw_below(world.params.seed, stream::TERRAIN, 0x464C_4545, i as u64, self.strikes as u64, spots.len() as u32);
            self.beasts[i].at = spots[k as usize];
        }
    }

    /// The boar is dead: the trouble ends, the player knows their deed, and
    /// anyone near enough in the wild sees it.
    fn boar_killed(&mut self, at: Pos) {
        let now = self.sim.now();
        self.sim.end_trouble();
        self.ended = Some(now.day() as u32);
        let claim = self.boar_kill_claim();
        let deed = claims::deed_of(&claim, at);
        let onlookers = self.onlookers(at, true);
        let seed = self.sim.world().params.seed;
        let dark = !(6..21).contains(&now.hour());
        let event = self.jot_deed_claim(Some(&claim), &format!("at:{},{}", at.x, at.y), self.journal.cause());
        self.journal.awaits("ended", event);
        let w = self.soc.minds.witness_held(&deed, &onlookers, dark, seed, now);
        self.jot_seen(event, &w);
        self.carrying = Some((deed, now.plus(12 * GameTime::HOUR)));
    }

    /// People outdoors within sight of a tile, in the wild or out of it.
    fn onlookers(&self, at: Pos, wild: bool) -> Vec<Onlooker> {
        let world = self.sim.world();
        (0..self.player.0)
            .map(PersonId)
            .filter(|&p| self.sim.bodies()[p.index()].inside().is_none())
            .map(|p| (p, self.tile_of(p)))
            .filter(|&(_, t)| t.steps_to(at) <= SEEN_FROM && world.in_wild(t) == wild)
            .map(|(p, t)| Onlooker { who: p, steps: t.steps_to(at), senses: self.soc.people[p.index()].sheet.attribute(Attribute::Senses), busy: self.sim.bodies()[p.index()].moving })
            .collect()
    }

    /// While the player carries the kill through the town, whoever sees them witnesses the deed.
    pub(crate) fn carry_home(&mut self) {
        let Some((deed, until)) = self.carrying.clone().filter(|_| !self.indoors()) else { return };
        let now = self.sim.now();
        if now >= until {
            self.carrying = None;
            return;
        }
        let here = self.player_tile();
        if self.sim.world().in_wild(here) {
            return;
        }
        let onlookers = self.onlookers(here, false);
        let claim = claims::of_deed(&deed);
        let fresh: Vec<Onlooker> = onlookers.into_iter().filter(|o| self.soc.minds.held(o.who, &claim).is_none()).collect();
        if fresh.is_empty() {
            return;
        }
        let seed = self.sim.world().params.seed;
        let dark = !(6..21).contains(&now.hour());
        let w = self.soc.minds.witness_held(&deed, &fresh, dark, seed, now);
        let event = self.deed_event_claim(&claim);
        let seen = self.jot_seen(event, &w);
        if !w.seen.is_empty() {
            let by = 4 * w.seen.len().min(5) as i8;
            let before = self.soc.town.strength_of(&claim);
            let after = self.soc.town.add_claim(&claim, by);
            let cause = seen.last().and_then(|s| s.1).or(event);
            self.jot_rumour_claim(&claim, by, before, after, cause);
        }
    }

    /// The members of a person's household, the person first; only the person when they live alone.
    pub fn household(&self, who: PersonId) -> Vec<PersonId> {
        let mut out = vec![who];
        for g in self.sim.groups().iter().filter(|g| g.kind == sim::GroupKind::Household && g.members.contains(&who)) {
            out.extend(g.members.iter().copied().filter(|&m| m != who));
        }
        out
    }

    /// The player gives one cut of meat to a person; their household warms to the player.
    pub fn give_meat(&mut self, who: PersonId) -> bool {
        self.give_meat_checked(who).is_ok()
    }

    /// `give_meat`, with the reason when the cut did not change hands (the game reports it to the chat's receipt).
    pub fn give_meat_checked(&mut self, who: PersonId) -> Result<(), town::speech::MeatRefusal> {
        use town::speech::MeatRefusal;
        let taker = [self.stand_of(who)];
        if !self.permitted(&Operation::Give(Lot::Count(Item::Meat, 1), who), &taker) {
            return Err(MeatRefusal::NoPermission);
        }
        let (done, ids) = self.alone_ids(self.player, &[Op::Give { from: self.player, to: who, item: Item::Meat, n: 1 }]);
        if done[0].note != overmind::Note::Done {
            return Err(MeatRefusal::NotDone);
        }
        self.life.observe_gift(&done[0], &self.sim, &self.soc);
        let gift = claims::meat_given(self.player, Some(who), self.place_here(), self.sim.now().day() as u32);
        let event = self.jot_deed_claim(Some(&gift), "meat:1", ids[0]);
        self.journal.open(event);
        for m in self.household(who) {
            // `overmind::thanks_claim` is not exported; the gift's view is the frame `thanks` takes.
            self.alone(m, &thanks_claim(m, self.player, &gift, m == who));
        }
        self.journal.close(event);
        let name = self.names().short(who);
        self.say_toast(format!("You give {name} a cut of meat. Their household will remember it."));
        Ok(())
    }

    /// The player gives a loaf of bread to a person; their household warms to the player. The
    /// person thanks them in a line, as the hungry do. The first gift is written in the journal.
    pub fn give_bread(&mut self, who: PersonId) -> bool {
        let taker = [self.stand_of(who)];
        if !self.permitted(&Operation::Give(Lot::Count(Item::Bread, 1), who), &taker) {
            return false;
        }
        let (done, ids) = self.alone_ids(self.player, &[Op::Give { from: self.player, to: who, item: Item::Bread, n: 1 }]);
        if done[0].note != overmind::Note::Done {
            return false;
        }
        self.life.observe_gift(&done[0], &self.sim, &self.soc);
        let gift = claims::item_given(self.player, Some(who), self.place_here(), self.sim.now().day() as u32, Item::Bread);
        let event = self.jot_deed_claim(Some(&gift), "bread:1", ids[0]);
        self.journal.open(event);
        for m in self.household(who) {
            self.alone(m, &thanks_claim(m, self.player, &gift, m == who));
        }
        self.journal.close(event);
        let name = self.known.short_label(self.sim.world(), who);
        let hungry = self.life.living().is_some_and(|l| l.hunger(who) >= HUNGRY);
        let thanks = if hungry { "Thank you, I was hungry." } else { "Thank you, that is kind of you." };
        self.thank(who, thanks);
        self.say_toast(format!("You give {name} a loaf of bread."));
        if self.diary.iter().all(|l| !l.starts_with("You gave")) {
            self.diary.push(format!("You gave {name} a loaf."));
        }
        true
    }

    /// The player gives a hide, wood or herbs: the same as bread (`give_bread`): the same permission
    /// and hand-over, and the gift's claim carries the item as its thing (`claims::item_given`), so
    /// that a request "bring a hide" is settled by handing one to the author.
    pub fn give_item(&mut self, who: PersonId, item: Item, noun: &str) -> bool {
        let taker = [self.stand_of(who)];
        if !self.permitted(&Operation::Give(Lot::Count(item, 1), who), &taker) {
            return false;
        }
        let (done, ids) = self.alone_ids(self.player, &[Op::Give { from: self.player, to: who, item, n: 1 }]);
        if done[0].note != overmind::Note::Done {
            return false;
        }
        self.life.observe_gift(&done[0], &self.sim, &self.soc);
        let gift = claims::item_given(self.player, Some(who), self.place_here(), self.sim.now().day() as u32, item);
        let event = self.jot_deed_claim(Some(&gift), &format!("{}:1", format!("{item:?}").to_lowercase()), ids[0]);
        self.journal.open(event);
        for m in self.household(who) {
            self.alone(m, &thanks_claim(m, self.player, &gift, m == who));
        }
        self.journal.close(event);
        let name = self.known.short_label(self.sim.world(), who);
        self.thank(who, "Thank you, that is kind of you.");
        self.say_toast(format!("You give {name} {noun}."));
        true
    }

    pub fn give_hide(&mut self, who: PersonId) -> bool {
        self.give_item(who, Item::Hide, "a hide")
    }

    pub fn give_wood(&mut self, who: PersonId) -> bool {
        self.give_item(who, Item::Wood, "wood")
    }

    pub fn give_herbs(&mut self, who: PersonId) -> bool {
        self.give_item(who, Item::Herbs, "herbs")
    }


    /// Meat sold to a keeper warms their household a little.
    pub fn sold_meat(&mut self, keeper: PersonId) {
        for m in self.household(keeper) {
            self.alone(m, &[Op::Relate { from: m, to: self.player, bond: overmind::Bond::Liking, by: 2 }]);
        }
    }

    /// The player gives all their meat to the town's common store at a place:
    /// the stores grow, and the keeper and whoever sees it remember the gift.
    pub fn store_meat(&mut self, place: PlaceId) -> bool {
        let n = self.soc.goods[self.player.index()].count(Item::Meat);
        if !self.permitted(&Operation::Store(Lot::Count(Item::Meat, n), place), &[]) {
            return false;
        }
        let (done, ids) = self.alone_ids(self.player, &[Op::Store { from: self.player, item: Item::Meat, n, at: place }]);
        if done[0].note != overmind::Note::Done {
            return false;
        }
        self.journal.awaits("stores", ids[0]);
        self.sim.add_stores(n * STORES_PER_MEAT);
        let now = self.sim.now();
        let claim = claims::meat_given(self.player, None, place, now.day() as u32);
        let deed = claims::deed_of(&claim, self.player_tile());
        let event = self.jot_deed_claim(Some(&claim), &format!("meat:{n} to:stores"), ids[0]);
        let onlookers = self.onlookers(self.player_tile(), false);
        let seed = self.sim.world().params.seed;
        let w = self.soc.minds.witness_held(&deed, &onlookers, false, seed, now);
        let witnessed = self.jot_seen(event, &w);
        let mut seen = w.seen;
        if let Some(k) = self.keeper(crate::game::Target::Store(place)) {
            seen.push(k);
        }
        seen.sort();
        seen.dedup();
        for p in seen {
            let cause = witnessed.iter().find(|s| s.0 == p).and_then(|s| s.1).or(event);
            self.journal.open(cause);
            self.alone(p, &thanks_claim(p, self.player, &claim, false));
            self.journal.close(cause);
        }
        self.say_toast(format!("You give {} to the common store.", Item::Meat.count_words(n)));
        true
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// Moves the squirrels about their clearings: every ten game minutes each live
/// one hops to a wild tile within two steps of its home, chosen by the seed. `seconds` is what the town just lived.
pub fn roam(g: &mut Game, seconds: u32) {
    let now = g.sim.now();
    if now.0 % (10 * GameTime::MINUTE) >= u64::from(seconds) {
        return;
    }
    let world = g.sim.world();
    for i in 0..g.beasts.len() {
        let c = g.beasts[i];
        if !c.alive || c.beast != overmind::Beast::Squirrel {
            continue;
        }
        // A squirrel keeps to a free tile: not one another live beast (or the player) stands on.
        let here = g.player_tile();
        let near: Vec<Pos> = world.wild.iter().copied().filter(|&p| p.steps_to(c.home) <= 2 && p != here && free_of_beasts(&g.beasts, i, p)).collect();
        if !near.is_empty() {
            g.beasts[i].at = near[draw_below(world.params.seed, stream::TERRAIN, 0x524F_414D, i as u64, now.0 / 600, near.len() as u32) as usize];
        }
    }
}

/// True when no live beast but `me` stands on `p`.
pub(crate) fn free_of_beasts(beasts: &[crate::wild::Creature], me: usize, p: Pos) -> bool {
    beasts.iter().enumerate().all(|(k, b)| k == me || !b.alive || b.at != p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shop::refusal;
    use world::things::Reason;
    use world::{Params, PlaceKind};

    /// The demo town at noon.
    fn noon() -> Game {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        g.sim.advance(6 * 3600);
        g
    }

    #[test]
    fn beasts_never_share_a_tile() {
        let mut g = noon();
        let apart = |g: &Game| {
            let live: Vec<Pos> = g.beasts.iter().filter(|b| b.alive).map(|b| b.at).collect();
            live.iter().enumerate().all(|(i, a)| live.iter().skip(i + 1).all(|b| a != b))
        };
        assert!(apart(&g), "as placed");
        for round in 0..200 {
            g.strikes = round;
            for i in 0..g.beasts.len() {
                g.flee(i);
                assert!(apart(&g), "round {round}: beast {i} fled onto another");
            }
        }
    }

    #[test]
    fn give_meat_refuses_out_of_reach_with_a_word() {
        let mut g = noon();
        let who = (0..16).map(PersonId).find(|&p| g.sim.bodies()[p.index()].inside().is_none()).expect("someone outdoors");
        let them = g.tile_of(who);
        let size = g.sim.world().map.size();
        let far = (0..size).flat_map(|y| (0..size).map(move |x| Pos::new(x, y))).find(|&t| g.standable(t) && t.steps_to(them) >= 3).expect("a free tile three steps off");
        g.place_player(&format!("{},{}", far.x, far.y));
        let me = g.player.index();
        g.soc.goods[me].add(Item::Meat, 1);
        assert!(!g.give_meat(who));
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some(refusal(Reason::NoTaker)));
        assert_eq!(g.soc.goods[me].count(Item::Meat), 1);
    }

    #[test]
    fn store_meat_with_no_meat_is_refused_before_the_operation() {
        let mut g = noon();
        let store = g.sim.world().places.iter().find(|p| p.kind == PlaceKind::Store).map(|p| p.id).expect("a store");
        g.place_player("store");
        let before = g.hash();
        assert!(!g.store_meat(store));
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some(refusal(Reason::TooFew)));
        assert_eq!(g.hash(), before);
    }
}
