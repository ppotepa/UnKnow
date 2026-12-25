//! What a person understands and says: the vocabulary, the profile of a speaker, and the language context built from them.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

/// What a person understands and says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Vocab {
    pub(super) knows: Vec<Concept>,
    pub(super) says: Vec<Concept>,
    pub(super) heard: Vec<(Concept, u8)>,
    /// The language profile (6L3): the full speaker unless the person is a newcomer or not a native speaker.
    pub(super) profile: Profile,
}

/// Words outside everyday talk, which a trade or a curious mind adds.
pub(super) fn rare(c: Concept) -> bool {
    use Concept::*;
    matches!(
        c,
        Mayor | Baker | Smith | Builder | Guard | Trader | Cart | Roof | Wall | Rope | Salt | Candle | Letter | Wheat
            | Fish | Egg | Milk | Apple | River | Bridge | Stone | Field | Farm | Workshop | Week | Evening | Fire
            | Cut | Make | Saw | Hammer | Bag | Basket | Knife | Plank | Meet | Open
    )
}

pub(super) fn trade_words(trade: &str, organic: bool) -> &'static [Concept] {
    use Concept::*;
    match trade {
        // Organic mode only: the stranger who sells grain names his goods.
        "trader" if organic => &[Wheat, Cart, Bag, Basket, Salt, Rope, Egg, Milk],
        "smith" => &[Smith, Hammer, Saw, Make, Cut, Stone, Fire, Workshop, Knife],
        "carpenter" => &[Saw, Hammer, Plank, Builder, Workshop, Wall, Roof, Make, Cut, Rope],
        "farmer" => &[Farm, Field, Wheat, Cart, Milk, Egg, Apple, Rope],
        "cook" | "host" => &[Salt, Milk, Egg, Fish, Apple, Candle, Fire, Wheat, Baker],
        "keeper" | "clerk" => &[Shop, Letter, Bag, Basket, Candle, Rope, Trader, Knife, Salt, Week],
        "warden" | "forester" => &[Guard, Rope, Knife, Fire, Cut, Stone],
        _ => &[],
    }
}

/// The person's own stream for slips (6L4): the person's id mixed with the world's seed.
pub(super) fn profile_seed(who: PersonId, g: &Ground) -> u64 {
    draw(g.sim.world().params.seed, stream::TALK, u64::from(who.0), SALT ^ 0x6C3, 0)
}

/// Deterministic personal synonym seed for `who` (`Organic.synonyms`, 9L3/9S5).
pub(super) fn synonym_profile_seed(world_seed: u64, who: PersonId) -> u64 {
    Hash64::new().u64(world_seed).u32(who.0).u64(0x594E_0913).finish().max(1)
}

/// The profile of a native speaker (6L3): the full speaker, except a newcomer, who speaks at B1.
pub(super) fn native_profile(who: PersonId, g: &Ground, synonyms: bool) -> Profile {
    let newcomer = g.sim.world().people.get(who.index()).is_some_and(|p| p.trade == "newcomer");
    let base = if newcomer { Profile::at(Level::B1) } else { Profile::default() };
    let seed = if synonyms {
        synonym_profile_seed(g.sim.world().params.seed, who)
    } else {
        profile_seed(who, g)
    };
    Profile { seed, ..base }
}

/// The profile of a non-native speaker (6L3): A2 to C1, drawn from the seed, the higher the more open the person is.
pub(super) fn learner_profile(who: PersonId, g: &Ground, openness: u32, synonyms: bool) -> Profile {
    let jitter = draw_below(g.sim.world().params.seed, stream::TALK, u64::from(who.0), SALT ^ 0x6C4, 0, 31);
    let score = (openness + jitter).saturating_sub(15).min(99);
    let level = Level::ALL[1 + (score / 25) as usize];
    let seed = if synonyms {
        synonym_profile_seed(g.sim.world().params.seed, who)
    } else {
        profile_seed(who, g)
    };
    Profile { seed, ..Profile::at(level) }
}

pub(super) fn start_vocab(who: PersonId, g: &Ground, organic: bool, native: bool, synonyms: bool) -> Vocab {
    if native {
        // Native speaker: every concept of the language is understood and said; "unknown" is only about the thing.
        // Every concept of the language, those the reader added since the first 115 included (the town's events for
        // its news, weather, kin: 4S4, 4S5, 4S6).
        let mut says = Concept::every();
        says.sort();
        says.dedup();
        let profile = native_profile(who, g, synonyms);
        return Vocab { knows: says.clone(), says, heard: Vec::new(), profile };
    }
    let seed = g.sim.world().params.seed;
    let person = g.sim.world().people.get(who.index());
    let openness = person.map_or(50, |p| u32::from(p.temperament.openness.0) * 100 / 65_535);
    let mut knows = Vec::new();
    let mut says = Vec::new();
    // every concept of the language is within a learner's reach, as a native's: the first 115 and those added since
    // (like, the kin of 4S4, the weather of 4S5, the news of 4S6); the draws below decide which are known and said
    let mut all = Concept::every();
    all.sort();
    all.dedup();
    // The words of the requests, the week and the beasts (docs/lingua.md 22.15) are the native speaker's: a learner's
    // draws, and every run recorded with them, stay as they were.
    all.retain(|c| *c < Concept::Post);
    for &c in &all {
        let core = !rare(c);
        let trade = person.is_some_and(|p| trade_words(&p.trade, organic).contains(&c));
        let roll = |salt: u64| draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ salt ^ ((c as u64) << 8), 0, 100);
        let extra = person.is_none() || roll(1) < 15 + openness / 4;
        if core || trade || extra {
            knows.push(c);
            if core || trade || roll(2) < 60 {
                says.push(c);
            }
        }
    }
    Vocab { knows, says, heard: Vec::new(), profile: learner_profile(who, g, openness, synonyms) }
}

impl Chat {
    /// Teaches a person words, for a scenario or a test.
    pub fn set_vocab(&mut self, who: PersonId, knows: &[Concept], says: &[Concept]) {
        let norm = |v: &[Concept]| {
            let mut v = v.to_vec();
            v.sort();
            v.dedup();
            v
        };
        self.vocab.insert(who.0, Vocab { knows: norm(knows), says: norm(says), heard: Vec::new(), profile: Profile::default() });
    }

    /// What a person understands and says, as it stands now.
    pub fn words(&mut self, who: PersonId, g: &Ground) -> (Vec<Concept>, Vec<Concept>) {
        let v = self.vocab_of(who, g);
        (v.knows.clone(), v.says.clone())
    }

    pub(super) fn vocab_of(&mut self, who: PersonId, g: &Ground) -> &mut Vocab {
        let organic = self.mode == SpeechMode::Organic;
        let native = self.organic.native_vocab;
        let synonyms = self.organic.synonyms;
        if self.organic.idiolect {
            let seed = g.sim.world().params.seed;
            if let Some(p) = g.sim.world().people.get(who.index()) {
                // The hesitation is not part of how a line is worded: it is drawn once for the turn (`Chat::realize`).
                let mut idiom = crate::idiolect::in_mood(crate::idiolect::profile(seed, who, p), &reply::Mood::of(who, g));
                idiom.opener = 0;
                self.idioms.insert(who.0, idiom);
            }
        }
        let terse = self.organic.idiolect && g.sim.world().people.get(who.index()).is_some_and(|p| crate::idiolect::talk_of(p) == crate::idiolect::Talk::Terse);
        let v = self.vocab.entry(who.0).or_insert_with(|| start_vocab(who, g, organic, native, synonyms));
        if synonyms {
            v.profile.seed = synonym_profile_seed(g.sim.world().params.seed, who);
        }
        if terse {
            v.profile.wordiness = 0;
        }
        v
    }

    /// The words `who` was taught, or made for itself, as kinds of known things (with `learning`; none otherwise), as the
    /// language context takes them: its own entries only, never another's. A line `who` hears is read by these (`lang`); a
    /// name `who` coins is checked against these (`coin_name`) and what it tells of a word comes from these (`answers::coined`).
    /// A word whose senses are in dispute is read as neither, and an alias is a name of a kind: it brings in no item, price,
    /// person, recipe or transaction, for nothing here but the kind is kept.
    pub(super) fn names_of(&self, who: PersonId) -> Vec<(String, Concept)> {
        match self.repertoires.get(&who.0).filter(|_| self.mode == SpeechMode::Organic && self.organic.learning) {
            Some(rep) => rep.settled().map(|c| (c.text.clone(), c.parent)).collect(),
            None => Vec::new(),
        }
    }

    pub(super) fn lang(&mut self, listener: PersonId, speaker: PersonId, g: &Ground) -> LanguageContext {
        let (knows, says) = {
            let v = self.vocab_of(listener, g);
            (v.knows.clone(), v.says.clone())
        };
        let current = self.conv_of(listener, speaker).filter(|&i| !self.convs[i].closed);
        let (mut refs, last, mut mentions) = match current {
            Some(i) => (self.convs[i].refs.clone(), self.convs[i].last.clone(), self.convs[i].mentions.clone()),
            None => (Vec::new(), None, Vec::new()),
        };
        if self.organic.focus {
            if let Some(i) = current {
                let fctx = &self.convs[i].ctx;
                if let know::context::Resolve::One(RefKind::Place(plid)) = fctx.resolve_scored(know::context::RefFilter::Place) {
                    if let Some(pl) = g.sim.world().places.get(plid.index()) {
                        let pc = match pl.kind {
                            world::PlaceKind::Home => Concept::Home,
                            world::PlaceKind::Farm => Concept::Farm,
                            world::PlaceKind::Workshop => Concept::Workshop,
                            world::PlaceKind::Store => Concept::Shop,
                            world::PlaceKind::Tavern => Concept::Inn,
                            world::PlaceKind::Shrine => Concept::Shrine,
                            world::PlaceKind::Square => Concept::Square,
                            world::PlaceKind::Well => Concept::Well,
                        };
                        refs.retain(|r| !(!r.person && r.id == plid.0 && r.concept == pc));
                        refs.push(Referent { id: plid.0, concept: pc, person: false, name: Some(pl.name.clone()) });
                    }
                }
                if let know::context::Resolve::One(RefKind::Thing(tid)) = fctx.resolve_scored(know::context::RefFilter::SpecificThing) {
                    if let Some(tc) = g.living.and_then(|l| l.things.get(ThingId(tid))).and_then(|t| reply::concept_of(t.kind)) {
                        refs.retain(|r| !(!r.person && r.id == tid));
                        refs.push(Referent { id: tid, concept: tc, person: false, name: None });
                    }
                }
                // The person the talk is of is who "he", "she" and "them" mean.
                if let know::context::Resolve::One(RefKind::Person(pid)) = fctx.resolve_scored(know::context::RefFilter::Person) {
                    if let Some(name) = g.name(pid).filter(|_| pid != listener && pid != speaker) {
                        refs.retain(|r| !(r.person && r.name.as_deref() == Some(name.as_str())));
                        refs.push(Referent { id: pid.0, concept: Concept::Person, person: true, name: Some(name) });
                    }
                }
            }
        }
        // A talk that reopens within the day takes up the topics of the last one.
        if self.organic.episodes && mentions.is_empty() {
            if let Some(m) = self.episodes.recent_topics(listener, speaker, g.sim.now()) {
                mentions = m.to_vec();
            }
        }
        // A priced ware is what "it" may mean only while wares are still what the talk last spoke of: once a later line
        // names another thing (a boar), the pronoun is that thing's.
        let thing = |m: &&lingua::mentions::Mention| m.kind == lingua::mentions::Kind::Thing;
        let newest = mentions.iter().filter(thing).map(|m| m.ago).min();
        if newest.is_some_and(|n| !mentions.iter().filter(thing).any(|m| m.ago == n && reply::kind_of(m.concept).is_some())) {
            refs.retain(|r| r.person || reply::kind_of(r.concept).is_none());
        }
        // Where the line is said, for "here": the place the listener stands in (only while the memory is on).
        let here = if self.organic.memory { g.stands.iter().find(|s| s.who == listener).and_then(|s| s.place).map(|l| l.0) } else { None };
        // What the listener was taught of the language (with `learning`): ways of asking, and words that are kinds of known things.
        // The listener's own entries are what a line is read by; the speaker's are what it words itself with (`names_of`).
        let (learned, coined) = match self.repertoires.get(&listener.0).filter(|_| self.mode == SpeechMode::Organic && self.organic.learning) {
            Some(rep) => (rep.learned_rules(), self.names_of(listener)),
            None => (Vec::new(), Vec::new()),
        };
        LanguageContext { knows, says, referents: refs, last, mentions, speaker_name: g.name(speaker), addressee_name: g.name(listener), daypart: Some(daypart(g.sim.now())), here, learned, coined }
    }
}
