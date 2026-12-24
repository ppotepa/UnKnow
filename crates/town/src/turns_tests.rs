//! Tests of the turns (packet OC): in a town with the inn's host at the counter, organic speech.
use crate::handle::Stand;
use crate::speech::{Spoken, Utter, Volume};
use crate::{Board, Ctx, Life};
use kernel::{GameTime, PersonId, PlaceId, Unit};
use overmind::{Persona, Society};
use sim::Sim;

struct Town {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
    inn: PlaceId,
    host: PersonId,
    player: PersonId,
}

fn counter(turns: bool) -> Town {
    town_at(turns, world::PlaceKind::Tavern)
}

/// A town where the resident met works at a workshop: it does not serve, so work calls it away from a visitor.
fn workshop(turns: bool) -> Town {
    town_at(turns, world::PlaceKind::Workshop)
}

fn town_at(turns: bool, kind: world::PlaceKind) -> Town {
    let h = Unit::HALF;
    let persona = Persona {
        sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
        temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
    };
    let mut world = genesis::generate(&world::Params { seed: 7, size: 44, people: 16, ..world::Params::default() });
    let board = Board::on_square(&world);
    let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
    let inn = world.places.iter().find(|p| p.kind == kind && jobs.contains(&p.id)).expect("a place of work").id;
    let host = if kind == world::PlaceKind::Tavern {
        crate::living::seller_of(&world, &jobs, inn).expect("a host")
    } else {
        world.people.iter().find(|p| jobs[p.id.index()] == inn).expect("a worker").id
    };
    // A talkative host who is not cold: by its bearing it adds to about one answer in two (decision 394).
    let mut v = world.people[host.index()].character.values();
    v[world::character::NAMES.iter().position(|n| n.ends_with("gossip")).expect("gossip")] = 100;
    v[world::character::NAMES.iter().position(|n| n.ends_with("suspicion")).expect("suspicion")] = 30;
    world.people[host.index()].character = world::Character::from_values(v);
    world.people[host.index()].temperament.sociability = Unit::from_percent(80);
    world.people[host.index()].temperament.warmth = Unit::from_percent(60);
    let player = PersonId(world.people.len() as u32);
    let sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.set_living(&sim);
    life.one_purse(&mut soc);
    life.set_speech_mode(crate::organic::SpeechMode::Organic);
    life.set_organic(crate::features::Organic { episodes: true, turns, ..Default::default() });
    let mut t = Town { sim, soc, board, life, inn, host, player };
    t.go_to_the_host();
    t
}

impl Town {
    /// Waits until the host is at work in the inn and puts the player by the host.
    fn go_to_the_host(&mut self) {
        for _ in 0..(24 * 60) {
            if self.sim.bodies()[self.host.index()].inside == Some(self.inn) {
                break;
            }
            self.sim.advance(60);
        }
        self.stand_by_the_host();
    }

    fn stand_by_the_host(&mut self) {
        let at = crate::speech::resident_stands(&self.sim)[self.host.index()];
        self.life.set_visitors(vec![Stand { who: self.player, place: at.place, tile: world::Pos::new(at.tile.x + 2, at.tile.y) }], 50);
    }

    /// Lets `seconds` pass, a second at a time; the lines the host says to the player, with the second.
    fn pass(&mut self, seconds: u32) -> Vec<(u32, String)> {
        let mut out = Vec::new();
        for s in 1..=seconds {
            self.sim.advance(1);
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.tick(&mut cx);
            let player = self.player;
            out.extend(self.life.take_speech().into_iter().filter(|x| x.0.utter.to == Some(player)).map(|x: (Spoken, _)| (s, x.0.utter.text)));
        }
        out
    }

    /// The player says `text` to the host and `seconds` pass.
    fn say(&mut self, text: &str, seconds: u32) -> Vec<(u32, String)> {
        let id = self.life.chat.fresh_id();
        let from = self.life.chat().visitors()[0];
        let u = Utter { id, speaker: self.player, from, text: text.to_string(), volume: Volume::Say, to: Some(self.host) };
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        self.life.say(u, &mut cx);
        let said = self.pass(seconds);
        println!("{text:?} -> {said:?}");
        said
    }

    fn skip(&mut self, seconds: u64) {
        let mut left = seconds;
        while left > 0 {
            let n = left.min(60);
            self.sim.advance(n as u32);
            left -= n;
        }
        self.pass(1);
        self.go_to_the_host();
    }
}

/// Forty lines to say to a resident: where each of six places is, over and over.
fn questions() -> Vec<String> {
    let places = ["inn", "shrine", "forge", "well", "farm", "store"];
    (0..40).map(|i| format!("Where is the {}?", places[i % 6])).collect()
}

fn texts(v: &[(u32, String)]) -> Vec<&str> {
    v.iter().map(|x| x.1.as_str()).collect()
}

#[test]
fn a_question_left_unanswered_is_prompted_then_closed() {
    let mut t = counter(true);
    let said = t.say("Can I have some?", 1500);
    let t = texts(&said);
    assert_eq!(t[0], "Which one do you mean?");
    assert_eq!(&t[1..], ["Well?", "Never mind."], "{said:?}");
    assert!(said[1].0 > said[0].0 + 200 && said[2].0 > said[1].0 + 300, "a person has time to type: {said:?}");
}

#[test]
fn a_question_answered_in_time_is_not_prompted() {
    let mut t = counter(true);
    let first = t.say("Can I have some?", 8);
    assert_eq!(texts(&first), ["Which one do you mean?"]);
    t.say("The bread.", 8);
    let rest = t.pass(120);
    assert!(rest.is_empty(), "{rest:?}");
}

#[test]
fn with_the_switch_off_the_resident_says_nothing_of_its_own() {
    let mut t = counter(false);
    let said = t.say("Can I have some?", 120);
    assert_eq!(texts(&said), ["Which one do you mean?"]);
    assert!(t.life.chat().turns().is_empty());
}

#[test]
fn the_player_walking_away_ends_the_waiting() {
    let mut t = counter(true);
    t.say("Can I have some?", 8);
    t.life.set_visitors(vec![Stand { who: t.player, place: None, tile: world::Pos::new(0, 0) }], 0);
    assert!(t.pass(120).is_empty());
}

#[test]
fn a_resident_adds_what_it_holds_on_the_topic_after_its_answer() {
    let mut t = counter(true);
    // By its bearing a resident adds to about one answer in two (decision 394): the question is put until it does.
    let said = (0..8).map(|_| t.say("How much is the bread?", 30)).find(|said| said.len() == 2).expect("an afterthought within eight answers");
    assert!(said[0].1.contains("costs 2 coins"), "{said:?}");
    assert!(said[1].1.starts_with("Oh, and I have ") && said[1].1.ends_with(" loaves."), "{said:?}");
    assert!((3..=12).contains(&(said[1].0 - said[0].0)), "a few seconds after: {said:?}");
    // Once for the topic in a day.
    let again = t.say("How much is the bread?", 30);
    assert_eq!(again.len(), 1, "{again:?}");
}

#[test]
fn the_player_speaking_first_takes_the_afterthought_back() {
    let mut t = counter(true);
    let said = t.say("How much is the bread?", 5);
    assert_eq!(said.len(), 1);
    let next = t.say("Goodbye.", 20);
    assert!(next.iter().all(|x| !x.1.starts_with("Oh, and")), "{next:?}");
}

#[test]
fn a_resident_with_work_waiting_ends_a_talk_it_has_had_enough_of_and_walks_on() {
    let mut t = workshop(true);
    let (host, player) = (t.host, t.player);
    let mut said = Vec::new();
    for q in questions() {
        said.extend(t.say(&q, 10));
        if said.iter().any(|x| x.1 == "I should get back to work.") {
            break;
        }
    }
    let at = said.iter().position(|x| x.1 == "I should get back to work.").unwrap_or_else(|| panic!("no leave-taking in {said:?}"));
    assert!(at >= 7, "not at once: {said:?}");
    // It walked on: the talk is closed, and every line put to it gets one short answer, never silence.
    let after = t.say("And the mill?", 30);
    assert_eq!(texts(&after), ["Another time, perhaps."], "{after:?}");
    let after = t.say("And the mine?", 30);
    assert_eq!(texts(&after), ["Another time, perhaps."], "{after:?}");
    t.pass(WALKED);
    let later = t.say("Where is the well?", 20);
    assert!(!later.is_empty(), "answers again after a while");
    // The episode tells it apart from the other walking away.
    t.skip(11 * 60);
    t.say("Hello.", 10);
    let e = t.life.chat().episodes().of(host, player).first().expect("an episode").ending;
    assert_eq!(e, crate::episodes::Ending::Left);
}

const WALKED: u32 = 5 * 60;

#[test]
fn an_invitation_after_work_calls_gets_one_refusal_without_reopening_the_talk() {
    let mut t = workshop(true);
    t.life.set_organic(crate::features::Organic { grammar: true, intent: true, native_vocab: true, turns: true, episodes: true, ..Default::default() });
    let (host, player) = (t.host, t.player);
    let mut left = false;
    for q in questions() {
        if t.say(&q, 10).iter().any(|x| x.1 == "I should get back to work.") {
            left = true;
            break;
        }
    }
    assert!(left);
    // Each line put to it gets the one refusal and no more; none of them reopens the talk.
    let decline = t.say("And the mill?", 4);
    assert_eq!(decline.iter().map(|d| d.1.as_str()).collect::<Vec<_>>(), ["Another time, perhaps."]);
    assert_eq!(texts(&t.say("Barter?", 6)), ["Another time, perhaps."]);
    assert_eq!(texts(&t.say("Do you want to trade?", 6)), ["Another time, perhaps."]);
    assert_ne!(t.life.chat().engaged(host), Some(player));
    let episodes = t.life.chat().episodes().of(host, player);
    assert_eq!(episodes.len(), 1);
    assert_eq!(episodes[0].ending, crate::episodes::Ending::Left);
}

#[test]
fn a_new_question_after_leaving_is_deferred_once_without_restoring_attention() {
    let mut t = workshop(true);
    t.life.set_organic(crate::features::Organic { grammar: true, intent: true, native_vocab: true, turns: true, episodes: true, ..Default::default() });
    let (host, player) = (t.host, t.player);
    let left = questions()
        .iter().any(|q| t.say(&q, 10).iter().any(|x| x.1 == "I should get back to work."));
    assert!(left);
    assert_eq!(t.life.chat().engagement_of(host, player), None);
    // Each question put to one who has walked on is deferred once and none is taken up.
    let decline = t.say("And the mill?", 4);
    assert_eq!(decline.iter().map(|d| d.1.as_str()).collect::<Vec<_>>(), ["Another time, perhaps."]);
    assert_eq!(texts(&t.say("Any news?", 6)), ["Another time, perhaps."]);
    assert_eq!(t.life.chat().engagement_of(host, player), None);
    assert_eq!(texts(&t.say("Do you have any bread?", 6)), ["Another time, perhaps."]);
    assert_eq!(t.life.chat().counters().sales, 0);
}

#[test]
fn a_question_about_food_can_be_deferred_and_a_final_thank_you_acknowledged() {
    let mut t = workshop(true);
    t.life.set_organic(crate::features::Organic { grammar: true, intent: true, native_vocab: true, turns: true, episodes: true, ..Default::default() });
    let (host, player) = (t.host, t.player);
    let left = questions()
        .iter().any(|q| t.say(&q, 10).iter().any(|x| x.1 == "I should get back to work."));
    assert!(left);
    assert_eq!(texts(&t.say("Food at the inn?", 6)), ["Another time, perhaps."]);
    assert_eq!(texts(&t.say("Thanks for your time.", 6)), ["You're welcome."]);
    assert_eq!(texts(&t.say("What about bread?", 4)), ["Another time, perhaps."]);
    assert_eq!(t.life.chat().engagement_of(host, player), None);
    assert_eq!(t.life.chat().counters().sales, 0);
}

#[test]
fn a_resident_who_says_it_must_go_is_sent_to_work_and_not_before() {
    let mut t = workshop(true);
    let host = t.host;
    let work = t.sim.world().people[host.index()].work;
    assert!(t.sim.errand(host).is_none());
    let mut said = Vec::new();
    for q in questions() {
        said.extend(t.say(&q, 10));
        if said.iter().any(|x| x.1 == "I should get back to work.") {
            break;
        }
        assert!(t.sim.errand(host).is_none(), "no errand before the leave-taking: {said:?}");
    }
    assert!(said.iter().any(|x| x.1 == "I should get back to work."), "{said:?}");
    let e = t.sim.errand(host).expect("the body goes on an errand");
    assert_eq!(e.goal, sim::Goal::Place(work));
}

#[test]
fn hunger_and_a_grudge_and_the_hour_give_their_own_reasons() {
    let mut t = counter(true);
    let host = t.host;
    t.life.living_mut().expect("living").set_hunger(host, 95);
    let mut said = Vec::new();
    for q in ["Where is the inn?", "Where is the shrine?", "Where is the forge?"] {
        said.extend(t.say(&q, 10));
    }
    assert!(said.iter().any(|x| x.1 == "I must get something to eat."), "{said:?}");
}

#[test]
fn a_question_of_what_was_meant_is_not_put_again_after_another_line() {
    let mut t = counter(true);
    let a = t.say("Can I have some?", 8);
    assert_eq!(texts(&a), ["Which one do you mean?"]);
    let b = t.say("Where is the shrine?", 40);
    let c = t.pass(200);
    assert!(b.iter().chain(&c).all(|x| !x.1.starts_with("Anyway")), "{b:?}{c:?}");
}

#[test]
fn a_resident_woken_at_night_answers_once_curtly() {
    let mut t = counter(true);
    let host = t.host;
    for _ in 0..(30 * 60) {
        t.sim.advance(60);
        if t.sim.bodies()[host.index()].activity == world::Activity::Sleep {
            break;
        }
    }
    assert_eq!(t.sim.bodies()[host.index()].activity, world::Activity::Sleep, "the host sleeps at night");
    t.stand_by_the_host();
    let first = t.say("Hello.", 20);
    assert_eq!(texts(&first), ["Go away, I'm sleeping."], "{first:?}");
    let second = t.say("Hello?", 20);
    assert!(second.is_empty(), "{second:?}");
}

#[test]
fn two_residents_never_talk_over_one_another() {
    let mut t = counter(true);
    let player = t.player;
    // Two awake residents who stand within a few tiles of one another, found as the day goes by.
    let pair = loop {
        t.sim.advance(300);
        let stands = crate::speech::resident_stands(&t.sim);
        let close = |x: &Stand, y: &Stand| x.place.is_some() && x.place == y.place && (x.tile.x - y.tile.x).abs().max((x.tile.y - y.tile.y).abs()) <= 3;
        let awake = |x: &Stand| t.sim.bodies()[x.who.index()].activity != world::Activity::Sleep;
        let found = stands.iter().find_map(|x| stands.iter().find(|y| y.who.0 > x.who.0 && close(x, y) && awake(x) && awake(y)).map(|y| (*x, *y)));
        if let Some(p) = found {
            break p;
        }
        assert!(t.sim.now().0 < 3 * GameTime::DAY, "two residents never stood together");
    };
    let (host, other) = (pair.0.who, pair.1.who);
    t.life.set_visitors(vec![Stand { who: player, place: pair.0.place, tile: world::Pos::new(pair.0.tile.x + 1, pair.0.tile.y) }], 50);
    // One line is said so that the chat is in use.
    let id = t.life.chat.fresh_id();
    let from = t.life.chat().visitors()[0];
    let hello = Utter { id, speaker: player, from, text: "Hello.".into(), volume: Volume::Say, to: Some(host) };
    let mut cx = Ctx { sim: &mut t.sim, soc: &mut t.soc, board: &mut t.board };
    t.life.say(hello, &mut cx);
    t.pass(20);
    let now = t.sim.now();
    let wait = (14, 40);
    t.life.chat.turns_mut().asked(host, player, now, 1, "What do you need?", None, wait);
    t.life.chat.turns_mut().asked(other, player, now, 2, "What do you want?", None, wait);
    let mut spoken: Vec<(u32, PersonId, String)> = Vec::new();
    for s in 1..=60u32 {
        t.sim.advance(1);
        let mut cx = Ctx { sim: &mut t.sim, soc: &mut t.soc, board: &mut t.board };
        t.life.tick(&mut cx);
        spoken.extend(t.life.take_speech().into_iter().map(|x| (s, x.0.utter.speaker, x.0.utter.text)));
    }
    let prompts: Vec<&(u32, PersonId, String)> = spoken.iter().filter(|x| x.2 == "Well?").collect();
    assert_eq!(prompts.len(), 2, "{spoken:?}");
    assert!(prompts[0].0 + 1 <= prompts[1].0, "never in the same second: {spoken:?}");
    assert_ne!(prompts[0].1, prompts[1].1);
}

#[test]
fn a_talk_where_the_resident_never_spoke_still_leaves_an_episode() {
    let mut t = counter(true);
    let (host, player) = (t.host, t.player);
    // The player says something and goes out of hearing before the host answers.
    let id = t.life.chat.fresh_id();
    let from = t.life.chat().visitors()[0];
    let u = Utter { id, speaker: player, from, text: "How much is the bread?".into(), volume: Volume::Say, to: Some(host) };
    let mut cx = Ctx { sim: &mut t.sim, soc: &mut t.soc, board: &mut t.board };
    t.life.say(u, &mut cx);
    t.life.set_visitors(vec![Stand { who: player, place: None, tile: world::Pos::new(0, 0) }], 50);
    assert!(t.pass(10).is_empty(), "the host did not answer");
    t.skip(11 * 60);
    t.say("Hello.", 10);
    let list = t.life.chat().episodes().of(host, player);
    assert_eq!(list.len(), 1, "an episode of the talk the host never spoke in");
    assert!(list[0].asked.is_empty() && !list[0].topics.is_empty(), "the topics of what the player said are kept: {:?}", list[0]);
    assert_eq!(list[0].ending, crate::episodes::Ending::WalkedAway);
}

#[test]
fn the_open_quote_comes_back_with_the_talk_so_that_the_cheaper_one_is_sold() {
    let mut t = counter(true);
    let (host, player) = (t.host, t.player);
    t.say("How much is the bread?", 8);
    t.say("How much is the grain?", 8);
    t.skip(15 * 60);
    let bought = t.say("I will take the cheaper one.", 20);
    println!("{bought:?}");
    let last = bought.last().map(|x| x.1.clone()).unwrap_or_default();
    assert_eq!(last, "Done.", "a sale, not a new quote: {bought:?}");
    assert!(t.life.chat().episodes().of(host, player).last().is_some_and(|e| !e.quotes.is_empty()), "the quotes were kept with the episode");
}

#[test]
fn nothing_of_turns_is_kept_or_said_with_the_switch_off() {
    let mut t = counter(false);
    t.say("How much is the bread?", 30);
    t.say("Can I have some?", 120);
    assert!(t.life.chat().turns().is_empty());
}

#[test]
fn a_question_of_what_was_meant_is_prompted_and_then_left() {
    let mut t = counter(true);
    let a = t.say("Can I have some?", 400);
    assert_eq!(texts(&a), ["Which one do you mean?", "Well?"]);
    let b = t.say("Where is the shrine?", 5);
    let b2 = t.pass(60);
    assert!(b.iter().chain(&b2).all(|x| !x.1.starts_with("Anyway")), "{b:?}{b2:?}");
}
