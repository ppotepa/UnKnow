//! Local memories and stories that can be recalled during an ordinary talk.
//! Hearing preserves the telling without adding factual evidence to `Minds`.

use kernel::{draw_below, stream, GameTime, Hash64, PersonId, PlaceId};
use know::Minds;
use world::{PlaceKind, World};

const SALT: u64 = 0x5441_4C45;
const AUDIENCE: usize = 6;
const MAX_HOPS: u8 = 2;
const REST: u64 = 3 * GameTime::HOUR;
const OCCASION: u64 = 5 * GameTime::MINUTE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Story {
    Coat,
    Bowl,
    Loaf,
    Knocks,
    Guide,
    Door,
}

impl Story {
    const ALL: [Self; 6] = [Self::Coat, Self::Bowl, Self::Loaf, Self::Knocks, Self::Guide, Self::Door];

    fn place_kind(self) -> PlaceKind {
        match self {
            Self::Coat => PlaceKind::Square,
            Self::Bowl => PlaceKind::Home,
            Self::Loaf => PlaceKind::Store,
            Self::Knocks => PlaceKind::Workshop,
            Self::Guide => PlaceKind::Well,
            Self::Door => PlaceKind::Tavern,
        }
    }
}

/// A heard telling. The origin remembers the initial version and the parent
/// is the person the current teller heard it from, when they received it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Retelling {
    pub from: PersonId,
    pub to: PersonId,
    pub origin: PersonId,
    pub parent: Option<PersonId>,
    pub cue: Option<PlaceId>,
    pub origin_at: GameTime,
    pub at: GameTime,
    story: Story,
    guarded: bool,
}

impl Retelling {
    /// What the speaker says, including how they know it where appropriate.
    pub fn words(&self, world: &World) -> String {
        let place = self.cue.and_then(|id| world.places.get(id.index())).map(|p| p.name.as_str());
        let at = place.map_or_else(|| "hereabouts".to_string(), |name| format!("by {name}"));
        let player = self.from.index() == world.people.len();
        let line = match self.story {
            Story::Coat if self.parent.is_none() => format!("I remember lending a coat {at}. The borrower brought it back with a better patch than I put on it."),
            Story::Coat => format!("A borrowed coat came back with a new patch {at}, they say. That's a fair way to pay a debt."),
            Story::Bowl if player => "There's a family here that puts out another bowl at first snow, in case someone comes hungry.".into(),
            Story::Bowl => "At first snow, we put out another bowl. My folk say you can always ask who's hungry after you've set the table.".into(),
            Story::Loaf => "Keep this between us. I used to leave a heel of bread on the old wall. It was always gone by morning.".into(),
            Story::Knocks if self.parent.is_none() => format!("I heard three knocks {at} before dawn once. I couldn't see what made them."),
            Story::Knocks if self.guarded => format!("Three knocks {at}, so the story goes. A loose shutter could make a noise like that."),
            Story::Knocks if player => format!("There's a story of three knocks {at} before dawn."),
            Story::Knocks => format!("Somebody heard three knocks {at} before dawn. My aunt would have set out a bowl at the first one."),
            Story::Guide if self.guarded => format!("They say an animal led a lost walker back {at}. Perhaps they both knew the same path."),
            Story::Guide => format!("There's a story of a little beast that walked just ahead of a lost traveller until they came back {at}. I like that one."),
            Story::Door => "Someone told me a family shut the door on a stranger in the rain. The next winter the same family left a lamp out for walkers.".into(),
        };
        match self.parent.and_then(|id| world.people.get(id.index())) {
            Some(p) => format!("{} told me this. {line}", p.name.split_whitespace().next().unwrap_or(&p.name)),
            None => line,
        }
    }

    fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.from.0).u32(self.to.0).u32(self.origin.0);
        h.u64(self.parent.map_or(u64::MAX, |p| u64::from(p.0))).u64(self.cue.map_or(u64::MAX, |p| u64::from(p.0)));
        h.u64(self.origin_at.0).u64(self.at.0).u8(self.story as u8).u8(u8::from(self.guarded));
    }
}

#[derive(Clone, Copy, Debug)]
struct Holder {
    who: PersonId,
    parent: Option<PersonId>,
    hops: u8,
}

#[derive(Clone, Debug)]
struct Tale {
    story: Story,
    origin: PersonId,
    origin_at: GameTime,
    cue: Option<PlaceId>,
    audience: Vec<Holder>,
}

/// The locality's bounded stock of stories and who has heard each one.
#[derive(Clone, Debug)]
pub struct Tales {
    seed: u64,
    tales: Vec<Tale>,
    homes: Vec<PlaceId>,
    warmth: Vec<u8>,
    guarded: Vec<bool>,
    last_spoke: Vec<Option<GameTime>>,
    latest: Vec<Option<Retelling>>,
}

impl Tales {
    pub fn new(world: &World, now: GameTime) -> Self {
        let seed = world.params.seed;
        let residents = world.people.len();
        let mut tales = Vec::new();
        if residents != 0 {
            for story in Story::ALL {
                let key = story as u64;
                let origin = &world.people[draw_below(seed, stream::GENESIS, SALT, key, 0, residents as u32) as usize];
                let candidates = || world.places.iter().filter(|p| p.kind == story.place_kind());
                let count = candidates().count();
                let cue = if story == Story::Bowl {
                    world.places.get(origin.home.index()).map(|p| p.id)
                } else if count > 0 {
                    let pick = draw_below(seed, stream::GENESIS, SALT, key, 1, count as u32) as usize;
                    candidates().nth(pick).map(|p| p.id)
                } else {
                    world.places.first().map(|p| p.id)
                };
                let age = u64::from(2 + draw_below(seed, stream::GENESIS, SALT, key, 2, 20));
                tales.push(Tale {
                    story, origin: origin.id, origin_at: GameTime(now.0.saturating_sub(age * GameTime::DAY)), cue,
                    audience: vec![Holder { who: origin.id, parent: None, hops: 0 }],
                });
            }
        }
        Self {
            seed, tales,
            homes: world.people.iter().map(|p| p.home).collect(),
            warmth: world.people.iter().map(|p| (u32::from(p.temperament.warmth.0) * 100 / 65535) as u8).collect(),
            guarded: world.people.iter().map(|p| p.temperament.openness < kernel::Unit::HALF).collect(),
            last_spoke: vec![None; residents],
            latest: vec![None; residents + 1],
        }
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        h.u64(self.seed).u32(self.tales.len() as u32);
        for tale in &self.tales {
            h.u8(tale.story as u8).u32(tale.origin.0).u64(tale.origin_at.0).u64(tale.cue.map_or(u64::MAX, |p| u64::from(p.0)));
            h.u32(tale.audience.len() as u32);
            for member in &tale.audience {
                h.u32(member.who.0).u64(member.parent.map_or(u64::MAX, |p| u64::from(p.0))).u8(member.hops);
            }
        }
        h.u32(self.homes.len() as u32);
        for (i, home) in self.homes.iter().enumerate() {
            h.u32(home.0).u8(self.warmth[i]).u8(u8::from(self.guarded[i]));
            if let Some(last) = self.last_spoke[i] { h.u8(1).u64(last.0); } else { h.u8(0); }
        }
        for heard in &self.latest {
            if let Some(heard) = heard { h.u8(1); heard.hash_into(h); } else { h.u8(0); }
        }
    }

    /// The last telling this listener actually heard.
    pub fn heard(&self, who: PersonId) -> Option<Retelling> {
        self.latest.get(who.index()).copied().flatten()
    }

    /// Whether the player can share their latest heard tale with this resident.
    pub fn can_pass(&self, player: PersonId, to: PersonId) -> bool {
        self.passable(player, to).is_some()
    }

    /// Share the latest heard tale, retaining its original source and cue.
    /// Physical presence and the listener's availability come from the caller.
    pub fn pass(&mut self, player: PersonId, to: PersonId, now: GameTime) -> Option<Retelling> {
        let (i, heard, hops) = self.passable(player, to)?;
        if now < heard.at { return None; }
        let telling = Retelling { from: player, to, parent: Some(heard.from), at: now, ..heard };
        self.record_telling(i, telling, hops);
        Some(telling)
    }

    fn passable(&self, player: PersonId, to: PersonId) -> Option<(usize, Retelling, u8)> {
        if player.index() != self.homes.len() || to.index() >= self.homes.len() { return None; }
        let heard = self.heard(player)?;
        if heard.story == Story::Loaf { return None; }
        let (i, tale) = self.tales.iter().enumerate().find(|(_, tale)| tale.story == heard.story)?;
        let holder = tale.audience.iter().find(|h| h.who == player && h.parent == Some(heard.from))?;
        if holder.hops >= MAX_HOPS || tale.audience.len() >= AUDIENCE || tale.audience.iter().any(|h| h.who == to) {
            return None;
        }
        Some((i, heard, holder.hops))
    }

    fn record_telling(&mut self, i: usize, telling: Retelling, prior_hops: u8) {
        self.tales[i].audience.push(Holder { who: telling.to, parent: Some(telling.from), hops: prior_hops + 1 });
        self.latest[telling.to.index()] = Some(telling);
    }

    /// Consider one resident's optional contribution to an ordinary encounter.
    /// Position and availability are resolved by the caller.
    pub fn meet(&mut self, from: PersonId, to: PersonId, cue: Option<PlaceId>, now: GameTime, minds: &Minds) -> Option<Retelling> {
        let from_index = from.index();
        let home = self.homes.get(from_index)?;
        if from == to || to.index() >= self.latest.len() || self.last_spoke[from_index].is_some_and(|last| now.since(last) < REST) {
            return None;
        }
        let family = self.homes.get(to.index()) == Some(home);
        let kin = minds.kin_of(from).contains(&to);
        let relation = minds.relation(from, to);
        let acquainted = relation.familiarity >= 16;
        let safe = relation.trust >= 45 && relation.familiarity >= 24;
        let warmth = self.warmth[from_index] as u32;
        let mut best = None;
        for (i, tale) in self.tales.iter().enumerate() {
            let Some(holder) = tale.audience.iter().find(|h| h.who == from).copied() else { continue };
            if holder.hops >= MAX_HOPS || tale.audience.len() >= AUDIENCE || tale.audience.iter().any(|h| h.who == to) {
                continue;
            }
            let matches_cue = cue.is_some() && cue == tale.cue;
            if !matches_cue && !family && !acquainted { continue; }
            match tale.story {
                Story::Loaf if holder.hops != 0 || !safe => continue,
                Story::Bowl if !family && !kin && !safe => continue,
                _ if relation.trust < -30 => continue,
                _ => {}
            }

            let roll = draw_below(self.seed, stream::TALK, u64::from(from.0) ^ (tale.story as u64) << 32, u64::from(to.0), (now.0 / OCCASION) ^ SALT, 100);
            let interest = if matches_cue { 30 } else { 4 };
            let company = if family || kin { 12 } else { 0 };
            let chance = interest + company + warmth / 5 + u32::from(relation.familiarity) / 5;
            if roll >= chance { continue; }
            let key = (matches_cue, chance - roll);
            if best.is_none_or(|(old, _, _)| key > old) { best = Some((key, i, holder)); }
        }
        let (_, i, holder) = best?;
        let tale = &self.tales[i];
        let telling = Retelling {
            from, to, origin: tale.origin, parent: holder.parent, cue: tale.cue, origin_at: tale.origin_at,
            at: now, story: tale.story, guarded: self.guarded[from_index],
        };
        self.record_telling(i, telling, holder.hops);
        self.last_spoke[from_index] = Some(now);
        Some(telling)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Params;

    const NOW: GameTime = GameTime(60 * GameTime::DAY);

    fn world() -> World { genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }) }

    fn one_story(world: &World, story: Story) -> Tales {
        let mut tales = Tales::new(world, NOW);
        tales.tales.retain(|t| t.story == story);
        tales
    }

    fn hash(tales: &Tales) -> u64 {
        let mut h = Hash64::new();
        tales.hash_into(&mut h);
        h.finish()
    }

    fn hear(tales: &mut Tales, from: PersonId, to: PersonId, cue: Option<PlaceId>, start: GameTime, minds: &Minds) -> Retelling {
        (0..100).find_map(|i| tales.meet(from, to, cue, start.plus(i * OCCASION), minds)).expect("the teller shares on a suitable occasion")
    }

    #[test]
    fn recalled_tales_relay_original_cue_without_looping_or_creating_evidence() {
        let world = world();
        let mut tales = one_story(&world, Story::Knocks);
        let mut replay = tales.clone();
        let minds = Minds::new(world.people.len() + 1);
        let knowledge = minds.hash();
        let origin = tales.tales[0].origin;
        let cue = tales.tales[0].cue;
        let b = PersonId((origin.0 + 1) % world.people.len() as u32);
        let c = PersonId((origin.0 + 2) % world.people.len() as u32);
        let d = PersonId(world.people.len() as u32);
        let first = hear(&mut tales, origin, b, cue, NOW, &minds);
        let next = hear(&mut tales, b, c, cue, first.at, &minds);
        assert_eq!(first, hear(&mut replay, origin, b, cue, NOW, &minds));
        assert_eq!(next, hear(&mut replay, b, c, cue, first.at, &minds));
        assert_eq!(hash(&tales), hash(&replay));
        assert_eq!(minds.hash(), knowledge);
        assert_eq!((next.origin, next.parent, next.cue, next.origin_at), (origin, Some(origin), cue, first.origin_at));
        assert_eq!(tales.heard(c), Some(next));
        assert!(first.words(&world).contains("three knocks"));

        let afterwards = next.at.plus(REST);
        let before = hash(&tales);
        assert!(tales.meet(b, origin, cue, afterwards, &minds).is_none());
        assert!(tales.meet(c, d, cue, afterwards, &minds).is_none());
        assert_eq!(hash(&tales), before);
    }

    #[test]
    fn a_private_story_needs_trust_and_stays_with_its_audience() {
        let world = world();
        let mut tales = one_story(&world, Story::Loaf);
        let origin = tales.tales[0].origin;
        let cue = tales.tales[0].cue;
        let player = PersonId(world.people.len() as u32);
        let other = PersonId((origin.0 + 1) % world.people.len() as u32);
        let mut minds = Minds::new(world.people.len() + 1);
        let before = hash(&tales);
        for i in 0..100 {
            assert!(tales.meet(origin, player, cue, NOW.plus(i * OCCASION), &minds).is_none());
        }
        assert_eq!(hash(&tales), before);
        minds.adjust(origin, player, 50, 0, 60);
        let heard = hear(&mut tales, origin, player, cue, NOW, &minds);
        assert_eq!(tales.heard(player), Some(heard));
        assert!(heard.words(&world).starts_with("Keep this between us."));
        assert!(tales.meet(player, other, cue, heard.at.plus(REST), &minds).is_none());
        let before = hash(&tales);
        assert!(!tales.can_pass(player, other));
        assert_eq!(tales.pass(player, other, heard.at.plus(REST)), None);
        assert_eq!(hash(&tales), before);
    }

    #[test]
    fn the_player_can_pass_a_heard_story_with_its_original_source() {
        let world = world();
        let mut tales = one_story(&world, Story::Knocks);
        let origin = tales.tales[0].origin;
        let cue = tales.tales[0].cue;
        let player = PersonId(world.people.len() as u32);
        let next = PersonId((origin.0 + 1) % world.people.len() as u32);
        let minds = Minds::new(world.people.len() + 1);
        let knowledge = minds.hash();
        assert!(!tales.can_pass(player, next));
        let first = hear(&mut tales, origin, player, cue, NOW.plus(GameTime::HOUR), &minds);
        assert!(tales.can_pass(player, next));
        assert!(!tales.can_pass(player, origin));
        assert!(!tales.can_pass(origin, next));
        assert!(!tales.can_pass(player, player));
        assert_eq!(tales.pass(player, next, NOW), None);

        let relay = tales.pass(player, next, first.at.plus(GameTime::MINUTE)).unwrap();
        assert_eq!((relay.from, relay.to, relay.parent), (player, next, Some(origin)));
        assert_eq!((relay.origin, relay.cue, relay.origin_at), (first.origin, first.cue, first.origin_at));
        assert_eq!(tales.heard(player), Some(first));
        assert_eq!(tales.heard(next), Some(relay));
        assert!(!tales.can_pass(player, next));
        assert_eq!(tales.pass(player, next, relay.at), None);
        assert_eq!(minds.hash(), knowledge);
    }

    #[test]
    fn a_player_hearing_the_last_permitted_relay_cannot_pass_it_again() {
        let world = world();
        let mut tales = one_story(&world, Story::Knocks);
        let origin = tales.tales[0].origin;
        let cue = tales.tales[0].cue;
        let first = PersonId((origin.0 + 1) % world.people.len() as u32);
        let fresh = PersonId((origin.0 + 2) % world.people.len() as u32);
        let player = PersonId(world.people.len() as u32);
        let minds = Minds::new(world.people.len() + 1);
        let original = hear(&mut tales, origin, first, cue, NOW, &minds);
        let heard = hear(&mut tales, first, player, cue, original.at, &minds);
        assert_eq!(tales.heard(player), Some(heard));
        assert!(!tales.can_pass(player, fresh));
        assert_eq!(tales.pass(player, fresh, heard.at), None);
    }

    #[test]
    fn a_teller_cools_down_and_the_audience_is_bounded() {
        let world = world();
        let mut tales = one_story(&world, Story::Guide);
        let minds = Minds::new(world.people.len() + 1);
        let origin = tales.tales[0].origin;
        let cue = tales.tales[0].cue;
        let mut listeners = world.people.iter().map(|p| p.id).filter(|&p| p != origin);
        let first = hear(&mut tales, origin, listeners.next().unwrap(), cue, NOW, &minds);
        let second = listeners.next().unwrap();
        let before = hash(&tales);
        assert!(tales.meet(origin, second, cue, first.at.plus(REST - 1), &minds).is_none());
        assert_eq!(hash(&tales), before);
        let mut last = hear(&mut tales, origin, second, cue, first.at.plus(REST), &minds).at;
        for listener in listeners.by_ref().take(AUDIENCE - 3) {
            last = hear(&mut tales, origin, listener, cue, last.plus(REST), &minds).at;
        }
        assert_eq!(tales.tales[0].audience.len(), AUDIENCE);
        assert!(tales.meet(origin, listeners.next().unwrap(), cue, last.plus(REST), &minds).is_none());
    }

    #[test]
    fn absent_residents_and_places_leave_safe_optional_tales() {
        let mut world = world();
        world.people.truncate(1);
        world.places.clear();
        let player = PersonId(1);
        let minds = Minds::new(2);
        let mut tales = Tales::new(&world, NOW);
        assert!(tales.tales.iter().all(|t| t.cue.is_none()));
        assert!(tales.meet(PersonId(0), player, None, NOW, &minds).is_none());
        assert!(tales.meet(PersonId(2), player, None, NOW, &minds).is_none());
        world.people.clear();
        let mut empty = Tales::new(&world, NOW);
        assert!(empty.meet(PersonId(0), player, None, NOW, &minds).is_none());
        assert!(empty.heard(PersonId(0)).is_none());
    }
}
