use super::*;
use crate::handle::Stand;
use crate::organic::SpeechTarget;
use crate::speech::{Spoken, Utter, Volume};
use crate::{Board, Ctx, Life};
use kernel::{PlaceId, Unit};
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use sim::Sim;

struct Town {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
    host: PersonId,
    player: PersonId,
}

/// A town of `seed` with the inn's host at work and the player at the host's counter, organic speech.
fn counter(seed: u64) -> Town {
    let h = Unit::HALF;
    let persona = Persona {
        sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
        temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
    };
    let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
    let board = Board::on_square(&world);
    let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
    let inn = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").id;
    let host = crate::living::seller_of(&world, &jobs, inn).expect("a host");
    let player = PersonId(world.people.len() as u32);
    let mut sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.set_living(&sim);
    life.one_purse(&mut soc);
    life.set_speech_mode(crate::organic::SpeechMode::Organic);
    for _ in 0..(24 * 60) {
        if sim.bodies()[host.index()].inside == Some(inn) {
            break;
        }
        sim.advance(60);
    }
    let mut t = Town { sim, soc, board, life, host, player };
    t.stand_by(host);
    t
}

impl Town {
    /// The player two tiles from `who`, where `who` stands now.
    fn stand_by(&mut self, who: PersonId) {
        let at = crate::speech::resident_stands(&self.sim)[who.index()];
        self.life.set_visitors(vec![Stand { who: self.player, place: at.place, tile: world::Pos::new(at.tile.x + 2, at.tile.y) }], 0);
    }

    /// Lets `seconds` pass and returns what was said, with the speaker and the one it was said to.
    fn pass(&mut self, seconds: u32) -> Vec<Spoken> {
        let mut out = Vec::new();
        for _ in 0..seconds {
            self.sim.advance(1);
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.tick(&mut cx);
            out.extend(self.life.take_speech().into_iter().map(|s| s.0));
        }
        out
    }

    /// The player says `text` to `to`, and what is said to the player within the wait.
    fn say_to(&mut self, to: PersonId, text: &str) -> Vec<Spoken> {
        let id = self.life.chat.fresh_id();
        let from = self.life.chat().visitors()[0];
        let u = Utter { id, speaker: self.player, from, text: text.to_string(), volume: Volume::Say, to: Some(to) };
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        self.life.say(u, &mut cx);
        let player = self.player;
        self.pass(14).into_iter().filter(|s| s.utter.to == Some(player)).collect()
    }

    /// What was said to the player, by whom, among the last emissions.
    fn to_player(&self) -> Vec<(u32, String)> {
        let me = self.player;
        self.life.chat().emissions().iter().filter(|e| e.target == SpeechTarget::Person(me)).map(|e| (e.speaker.0, e.surface.clone())).collect()
    }

    fn held(&self, who: PersonId) -> Vec<Fact> {
        self.life.chat().facts().of(who, self.player).to_vec()
    }
}

fn read_of(text: &str) -> Vec<Said> {
    let a = tongue().analyze(text, &LanguageContext::everything());
    read(a.readings.first().expect("a reading"), None)
}

#[test]
fn the_reader_reads_each_kind() {
    let one = |t: &str| {
        let v = read_of(t);
        assert_eq!(v.len(), 1, "{t}: {v:?}");
        v[0].clone()
    };
    assert_eq!((one("I am a smith.").kind, one("I am a smith.").concept), (Kind::Trade, Some(Concept::Smith)));
    assert_eq!(one("I come from Oakfield.").text, "Oakfield");
    assert_eq!(one("I live in Oakfield.").kind, Kind::Origin);
    assert_eq!(one("My home is Oakfield.").kind, Kind::Origin);
    assert_eq!((one("I need work.").kind, one("I need work.").concept), (Kind::Need, Some(Concept::Work)));
    let p = one("I promise to bring bread tomorrow.");
    assert_eq!((p.kind, p.pred, p.concept, p.time), (Kind::Promise, Some(Concept::Bring), Some(Concept::Bread), Time::Tomorrow));
    // What the reader does not read: a fragment, and a question. ("I am from Oakfield." is read as an origin now, K1.)
    for t in ["A smith.", "Oakfield.", "Where are you from?"] {
        let a = tongue().analyze(t, &LanguageContext::everything());
        assert!(a.readings.first().is_none_or(|r| read(r, None).is_empty()), "{t}");
    }
}

#[test]
fn a_claim_told_to_a_villager_is_held() {
    let mut t = counter(1);
    let host = t.host;
    for line in ["My name is Ada.", "I am a baker.", "I come from Oakfield.", "I need work.", "I promise to bring bread tomorrow."] {
        t.say_to(host, line);
    }
    let kinds: Vec<Kind> = t.held(host).iter().map(|f| f.said.kind).collect();
    for k in [Kind::Name, Kind::Trade, Kind::Origin, Kind::Need, Kind::Promise] {
        assert!(kinds.contains(&k), "{k:?} in {kinds:?}");
    }
    // Kept as said: told by the player, not certain, and the player is the teller.
    for f in t.held(host) {
        assert_eq!((f.evidence, f.teller, f.hops), (Evidence::Told, t.player, 1), "{f:?}");
        assert!(f.percent < 95, "{f:?}");
    }
    // A need is also a `Held`, as before.
    assert!(t.soc.minds.held_of(host).iter().any(|h| h.claim.gist().verb == "Need"), "the need is a held claim too");
}

#[test]
fn a_false_claim_is_kept_as_said() {
    let mut t = counter(1);
    let host = t.host;
    t.say_to(host, "I am a baker.");
    t.say_to(host, "I am a farmer.");
    // A trade replaces the trade held (decision 307): the last one said is the one held, as said.
    let trades: Vec<_> = t.held(host).iter().filter_map(|f| f.said.concept).collect();
    assert_eq!(trades, vec![Concept::Farmer], "the last trade said, as said, not as true");
    assert!(t.held(host).iter().all(|f| f.evidence == Evidence::Told && f.percent < 95));
}

#[test]
fn hearsay_is_discounted_and_carries_the_teller() {
    let mut t = counter(1);
    let (a, b) = (t.host, PersonId((t.host.0 + 1) % 16));
    t.say_to(a, "I am a baker.");
    let told = t.held(a)[0].clone();
    let now = t.sim.now();
    let got = t.life.chat.facts_mut().pass_on(a, b, t.player, 0, now).expect("passed on");
    assert_eq!((got.evidence, got.teller, got.hops), (Evidence::Hearsay, a, 2));
    assert!(got.percent < told.percent, "{} < {}", got.percent, told.percent);
    // Told again, it is not doubled; a hop further it is thinner still.
    assert!(t.life.chat.facts_mut().pass_on(a, b, t.player, 0, now).is_none());
    let c = PersonId((b.0 + 1) % 16);
    let third = t.life.chat.facts_mut().pass_on(b, c, t.player, 0, now).expect("and on");
    assert_eq!(third.hops, 3);
    assert!(third.percent < got.percent);
    assert!(t.life.chat.facts_mut().pass_on(c, a, t.player, 0, now).is_none(), "a third hand is the last");
}

/// Two townsmen standing near each other, and the one they are standing by is `a`.
fn pair_near(t: &mut Town, idle: bool) -> (PersonId, PersonId) {
    for _ in 0..(48 * 60) {
        let st = crate::speech::resident_stands(&t.sim);
        for a in 0..16usize {
            for b in 0..16usize {
                if a != b && (!idle || t.sim.bodies()[a].activity != world::Activity::Work) && st[a].place.is_some() && st[a].place == st[b].place {
                    let d = (st[a].tile.x - st[b].tile.x).abs().max((st[a].tile.y - st[b].tile.y).abs());
                    if d <= 3 {
                        return (PersonId(a as u32), PersonId(b as u32));
                    }
                }
            }
        }
        t.sim.advance(60);
    }
    panic!("no two townsmen near each other");
}

/// A townsman who is awake, not at work and has no other townsman where it stands: news in hand goes first
/// (`src_people`), so the open question is looked for where there is nobody to tell news to but the visitor.
fn idle_alone(t: &mut Town) -> PersonId {
    for _ in 0..(48 * 60) {
        let st = crate::speech::resident_stands(&t.sim);
        for a in 0..16usize {
            let free = !matches!(t.sim.bodies()[a].activity, world::Activity::Work | world::Activity::Sleep);
            if free && st[a].place.is_some() && (0..16usize).all(|b| a == b || st[a].place != st[b].place) {
                return PersonId(a as u32);
            }
        }
        t.sim.advance(60);
    }
    panic!("no townsman alone and awake");
}

/// Tells `a` that the player is a farmer and lets `a` and `b`, who like each other, pass the hour; the lines said.
fn told_to_a_and_passed_to_b(t: &mut Town) -> (PersonId, PersonId, Vec<Spoken>) {
    let (a, b) = pair_near(t, false);
    // Both speak the language in full: hearsay is worded one of five ways, three of them reported speech ("I was told
    // that ..."), which a learner below B1 does not read. The game's residents are native speakers.
    let every = Concept::every();
    t.life.chat.set_vocab(a, &every, &every);
    t.life.chat.set_vocab(b, &every, &every);
    t.soc.minds.adjust(a, b, 40, 30, 10);
    t.soc.minds.adjust(b, a, 40, 30, 10);
    t.stand_by(a);
    t.say_to(a, "I am a farmer.");
    let mut lines = Vec::new();
    for _ in 0..180 {
        lines.extend(t.pass(20));
    }
    (a, b, lines)
}

#[test]
fn what_a_villager_was_told_is_passed_to_another_as_heard() {
    let mut t = counter(1);
    let (a, b, lines) = told_to_a_and_passed_to_b(&mut t);
    assert_eq!(t.held(a)[0].evidence, Evidence::Told);
    let got: Vec<Fact> = t.held(b).into_iter().filter(|f| f.said.kind == Kind::Trade).collect();
    let said: Vec<_> = lines.iter().filter(|s| s.utter.speaker == a).map(|s| (s.utter.to.map(|o| o.0), s.utter.text.as_str())).collect();
    assert_eq!(got.len(), 1, "B ({}) holds it once: {got:?}; A ({}) said in the hour: {said:?}", b.0, a.0);
    assert_eq!((got[0].evidence, got[0].teller, got[0].hops), (Evidence::Hearsay, a, 2));
    assert!(got[0].percent < t.held(a)[0].percent);
}

/// Whether a line says, as something its speaker heard, that somebody is a farmer, whichever wording of hearsay was
/// drawn ("I was told that ...", "Someone told me ...", "They say ...").
fn says_heard_farmer(line: &str) -> bool {
    let a = tongue().analyze(line, &LanguageContext::everything());
    a.readings.first().is_some_and(|r| r.certainty == lingua::mcl::Certainty::Heard) && line.contains("farmer")
}

#[test]
fn a_claim_made_to_one_villager_is_heard_back_from_another() {
    let mut t = counter(1);
    let (_, b, _) = told_to_a_and_passed_to_b(&mut t);
    let heard = t.to_player();
    let back: Vec<_> = heard.iter().filter(|(who, l)| *who == b.0 && says_heard_farmer(l)).collect();
    assert_eq!(back.len(), 1, "B says it back once, as heard: {heard:?}");
    assert!(t.held(b).iter().any(|f| f.voiced), "marked said");
    // Not said again.
    t.pass(1200);
    let again = t.to_player().iter().filter(|(who, l)| *who == b.0 && l.contains("farmer")).count();
    assert_eq!(again, 1);
}

#[test]
fn a_villager_who_knows_nothing_asks_one_open_question_a_day() {
    let mut t = counter(1);
    let a = idle_alone(&mut t);
    t.stand_by(a);
    t.pass(3 * 3600);
    let day = t.sim.now().day();
    let asked: Vec<_> = t.to_player().into_iter().filter(|(who, l)| *who == a.0 && l.ends_with('?')).collect();
    let said: Vec<_> = t.life.chat().emissions().iter().filter(|e| e.speaker == a).map(|e| (e.target, e.surface.clone())).collect();
    assert_eq!(asked.len(), 1, "{asked:?}; all it said in three hours: {said:?}");
    assert_eq!(t.life.chat().facts().asked(a, t.player).map(|q| q.day), Some(day as u32));
}

/// Each new kind is read from two wordings (decision 307); the first wording of each is in the lingua corpus.
#[test]
fn the_reader_reads_the_new_kinds() {
    let cases: [(&str, Kind); 14] = [
        ("I am new.", Kind::Arrival),
        ("I am new here.", Kind::Arrival),
        ("I am tired.", Kind::State),
        ("I am cold.", Kind::State),
        ("I am looking for work.", Kind::Need),
        ("I'm looking for work.", Kind::Need),
        ("I have a child.", Kind::Kin),
        ("I have a spouse.", Kind::Kin),
        ("I can sell bread.", Kind::Skill),
        ("I'm going to the shop.", Kind::Plan),
        ("I will go to the mill.", Kind::Plan),
        ("I know Mira.", Kind::Friend),
        ("I am 47 years old.", Kind::Age),
        ("I have 47 years.", Kind::Age),
    ];
    for (text, kind) in cases {
        let v = read_of(text);
        assert!(v.iter().any(|s| s.kind == kind), "{text}: {v:?}");
    }
    assert_eq!(read_of("I am tired.").iter().find(|s| s.kind == Kind::State).map(|s| s.text.clone()), Some("tired".to_string()));
    let work = read_of("I'm looking for work.");
    // the reader gives "looking for work" as the need of work (the older answers about work rest on it)
    assert_eq!(work.iter().find(|s| s.kind == Kind::Need).and_then(|s| s.concept), Some(Concept::Work));
    let child = read_of("I have a child.");
    assert_eq!(child.iter().find(|s| s.kind == Kind::Kin).and_then(|s| s.concept), Some(Concept::Child));
    let skill = read_of("I can sell bread.");
    assert_eq!(skill.iter().find(|s| s.kind == Kind::Skill).and_then(|s| s.pred), Some(Concept::Sell));
    let mill = read_of("I will go to the mill.");
    assert_eq!(mill.iter().find(|s| s.kind == Kind::Plan).and_then(|s| s.pred), Some(Concept::Go));
}

/// The lines of K1's card that the reader reads now (decision 307): each gives its fact, kind and word.
#[test]
fn the_reader_reads_the_card_lines() {
    let origin = |t: &str, text: &str| {
        let v = read_of(t);
        assert!(v.iter().any(|s| s.kind == Kind::Origin && s.text == text), "{t}: {v:?}");
    };
    origin("I'm from Varn.", "Varn");
    origin("I am from the north.", "north");
    origin("I come from the south.", "south");
    origin("I'm from the coast.", "coast");
    origin("I am from Ostrel.", "Ostrel");
    origin("I'm from the next town.", "town");
    origin("My family is from Varn.", "Varn");
    origin("I came here from the north with my cart.", "north");
    origin("I grew up by the river.", "river");
    origin("I lived in the forest.", "forest");
    for t in ["I came over the mountains.", "I've come a long way.", "I came by the road.", "I came from the east road."] {
        let v = read_of(t);
        assert!(v.iter().any(|s| s.kind == Kind::Arrival), "{t}: {v:?}");
        assert!(v.iter().all(|s| s.kind != Kind::Origin), "{t}: {v:?}");
    }
    let purpose = |t: &str, concept: Concept| {
        let v = read_of(t);
        assert!(v.iter().any(|s| s.kind == Kind::Purpose && s.concept == Some(concept)), "{t}: {v:?}");
    };
    purpose("I'm looking for my brother.", Concept::Brother);
    purpose("I want to settle here.", Concept::Live);
    purpose("I want to live here.", Concept::Live);
    let road = read_of("I'm on my way to Varn.");
    assert_eq!(road.iter().find(|s| s.kind == Kind::Plan).and_then(|s| s.pred), Some(Concept::Go), "{road:?}");
    assert!(road.iter().all(|s| s.kind != Kind::Origin), "{road:?}");
    let state = |t: &str, word: &str| {
        let v = read_of(t);
        assert!(v.iter().any(|s| s.kind == Kind::State && s.text == word), "{t}: {v:?}");
    };
    state("I'm fine.", "fine");
    state("I am well, thank you.", "well");
    state("I'm not well.", "sick");
    state("I'm sad.", "sad");
    state("I am angry.", "angry");
    state("I'm busy.", "busy");
    state("I am ready.", "ready");
    state("I am old.", "old");
    state("I'm young.", "young");
    let kin = read_of("I am Mira's brother.");
    assert!(kin.iter().any(|s| s.kind == Kind::Kin && s.concept == Some(Concept::Brother) && s.text == "Mira"), "{kin:?}");
    let like = read_of("I don't like fish.");
    assert!(like.iter().any(|s| s.kind == Kind::Like && s.pred == Some(Concept::Like) && s.concept == Some(Concept::Fish) && s.text == "not"), "{like:?}");
    assert_eq!(read_of("I'm twenty.").iter().find(|s| s.kind == Kind::Age).map(|s| s.text.clone()), Some("20".to_string()));
    assert!(read_of("I build houses.").iter().any(|s| s.kind == Kind::Trade && s.concept == Some(Concept::Builder)));
    // a name is not an origin, and a place where the visitor is ("at the mill") is not one either
    assert!(read_of("I am Mira.").iter().all(|s| s.kind != Kind::Origin));
    assert!(read_of("I am at the mill.").iter().all(|s| s.kind != Kind::Origin));
}

#[test]
fn a_name_or_a_trade_replaces_the_one_held_and_a_state_lapses_after_a_day() {
    let (l, s) = (PersonId(1), PersonId(2));
    let said = |kind: Kind, text: &str| Said { kind, pred: None, concept: None, text: text.to_string(), time: Time::None };
    let mut f = PlayerFacts::default();
    let t0 = GameTime(GameTime::DAY * 3);
    f.keep(l, s, said(Kind::Name, "Ada"), 0, t0);
    f.keep(l, s, said(Kind::Name, "Bea"), 0, t0);
    let names: Vec<String> = f.of(l, s).iter().filter(|x| x.said.kind == Kind::Name).map(|x| x.said.text.clone()).collect();
    assert_eq!(names, vec!["Bea".to_string()], "a second name replaces the first");
    // A state lasts a day, and a new state replaces the one held.
    f.keep(l, s, said(Kind::State, "tired"), 0, t0);
    assert_eq!(f.held_at(l, s, t0.plus(GameTime::DAY)).len(), 2, "a day is not over");
    assert_eq!(f.held_at(l, s, t0.plus(GameTime::DAY + 1)).iter().filter(|x| x.said.kind == Kind::State).count(), 0, "lapsed after a day");
    f.keep(l, s, said(Kind::State, "hungry"), 0, t0);
    let states: Vec<String> = f.of(l, s).iter().filter(|x| x.said.kind == Kind::State).map(|x| x.said.text.clone()).collect();
    assert_eq!(states, vec!["hungry".to_string()], "a new state replaces the held one");
}

#[test]
fn a_trade_is_a_trade_of_the_worlds_table() {
    assert!(is_trade(Concept::Baker));
    assert!(is_trade(Concept::Weaver), "a trade of the table, not one of the old eight");
    assert!(!is_trade(Concept::Newcomer), "a newcomer is an arrival");
    assert!(!is_trade(Concept::Friend));
}

#[test]
fn a_name_is_kept_once() {
    assert!(read_of("My name is Paul.").iter().all(|s| s.kind != Kind::About));
}

/// The host's reply to the last of `lines`, said in turn at the counter.
fn replied(lines: &[&str]) -> Vec<Spoken> {
    let mut t = counter(1);
    // What the game's full profile has on.
    t.life.set_organic(crate::features::Organic::all());
    let host = t.host;
    let mut out = Vec::new();
    for line in lines {
        out = t.say_to(host, line);
    }
    assert!(!out.is_empty(), "{lines:?} is answered");
    out
}

fn words(said: &[Spoken]) -> String {
    said.iter().map(|s| s.utter.text.as_str()).collect::<Vec<_>>().join(" ")
}

#[test]
fn pay_for_a_deed_with_no_request() {
    let said = words(&replied(&["What will you give me if I kill the boar?"]));
    assert!(said.contains("jobs"), "{said}");
}

#[test]
fn what_is_there_to_do_is_not_my_job() {
    let said = words(&replied(&["What's there to do around here?"]));
    assert!(!said.contains("your job"), "{said}");
}

#[test]
fn source_of_a_source_is_not_common_knowledge() {
    let said = words(&replied(&["Kana stole bread from the store.", "Don't tell anyone.", "Who told you that?", "Is it true?"]));
    assert!(!said.contains("Everyone knows"), "{said}");
}

#[test]
fn ill_do_it_with_nothing_open_is_accepted() {
    let said = replied(&["Sounds good, I'll do it."]);
    assert!(said.iter().any(|s| s.plan.utt.act == lingua::acts::Act::Accept), "{}", words(&said));
}

#[test]
fn which_god_is_not_the_trade() {
    let said = words(&replied(&["Which god do you pray to?"]));
    assert!(!said.contains("keeper"), "{said}");
}

#[test]
fn years_at_work() {
    // One hardly met is not told: the years are for those the host knows.
    let mut t = counter(1);
    t.life.set_organic(crate::features::Organic::all());
    let (host, player) = (t.host, t.player);
    t.soc.minds.adjust(host, player, 40, 0, 0);
    let said = words(&t.say_to(host, "How long have you worked here?"));
    assert!(said.contains("year"), "{said}");
}

#[test]
fn who_founded_is_not_an_exist() {
    let said = words(&replied(&["Who built this town?"]));
    assert!(!said.contains("There is a village"), "{said}");
}

#[test]
fn who_the_parents_are_is_no_tautology() {
    let said = words(&replied(&["Who are your parents?"]));
    assert!(!said.contains("my parent is my parent"), "{said}");
}

#[test]
fn friends_is_about_the_two() {
    let said = words(&replied(&["Can we be friends?"]));
    assert_eq!(said, "I don't know you.");
}

#[test]
fn what_i_just_told_is_said_back() {
    let said = words(&replied(&["I like fish.", "What did I just tell you?"]));
    assert!(said.contains("like fish"), "{said}");
}

#[test]
fn the_last_question_is_said_back_past_one_that_cannot_be_worded() {
    let said = words(&replied(&["What do you do?", "What did I just tell you?", "What did I ask you?"]));
    assert!(said.starts_with("You asked me"), "{said}");
}

#[test]
fn what_did_you_say_repeats_the_last_line() {
    let first = words(&replied(&["What do you sell?"]));
    let again = words(&replied(&["What do you sell?", "What did you just say?"]));
    // With an exchange to quote the line comes back as "I said, ...".
    assert!(again.contains(first.trim_end_matches('.')), "{first} | {again}");
}

#[test]
fn a_second_day_is_welcomed_with_the_promise() {
    let mut t = counter(1);
    t.life.set_organic(crate::features::Organic::all());
    let host = t.host;
    for line in ["My name is Paul.", "I will bring you hides.", "Goodbye."] {
        t.say_to(host, line);
    }
    t.sim.advance(GameTime::DAY as u32);
    t.pass(60);
    t.stand_by(host);
    let said = words(&t.say_to(host, "Hello."));
    let welcomed = ["Welcome back", "Good to see you again", "Nice to see you again"].iter().any(|w| said.starts_with(w));
    assert!(welcomed && said.contains("hides"), "{said}");
}

#[test]
fn a_promise_is_recalled_as_a_promise() {
    let said = words(&replied(&["I will bring you hides.", "What did I promise you?"]));
    assert!(said.contains("would bring") && !said.contains("brought"), "{said}");
}

#[test]
fn trouble_not_held_is_not_answered_with_other_news() {
    let said = words(&replied(&["Is there a boar?"]));
    assert!(!said.contains("helped"), "{said}");
}

#[test]
fn pay_of_no_job_spoken_of_asks_nothing_back() {
    for line in ["How much does it pay?", "How much do you pay?"] {
        let said = words(&replied(&[line]));
        assert!(!said.contains("Which job"), "{line}: {said}");
    }
}

#[test]
fn a_job_question_with_no_job_spoken_of_asks_nothing_back() {
    for line in ["What would I have to do?", "When do I start?"] {
        let said = words(&replied(&[line]));
        assert!(!said.contains("Which job"), "{line}: {said}");
    }
}

#[test]
fn why_not_after_another_line_gives_the_reason() {
    let said = words(&replied(&["Could you lend me a few coins?", "The weather is fine.", "Why not?"]));
    assert!(said.starts_with("Because"), "{said}");
}

#[test]
fn an_own_wrong_never_done_is_denied() {
    assert_eq!(words(&replied(&["Have you ever insulted anyone?"])), "No.");
}

#[test]
fn an_offer_to_bring_is_answered_from_the_need() {
    let said = words(&replied(&["Do you want me to bring you something from the forest?"]));
    assert!(!said.contains("don't know"), "{said}");
}

#[test]
fn the_askers_need_is_not_news_to_them() {
    let said = words(&replied(&["I'm looking for work.", "Who needs help?"]));
    assert!(!said.contains("you need"), "{said}");
}

mod guards;
