//! Tests of the memory of conversations (packet OB): in a town with the inn's host at the counter, organic speech.
use crate::handle::Stand;
use crate::speech::{Spoken, Utter, Volume};
use crate::{Board, Ctx, Life};
use kernel::{PersonId, PlaceId, Unit};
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

fn counter(on: bool) -> Town {
    let h = Unit::HALF;
    let persona = Persona {
        sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
        temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
    };
    let world = genesis::generate(&world::Params { seed: 7, size: 44, people: 16, ..world::Params::default() });
    let board = Board::on_square(&world);
    let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
    let inn = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").id;
    let host = crate::living::seller_of(&world, &jobs, inn).expect("a host");
    let player = PersonId(world.people.len() as u32);
    let sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.set_living(&sim);
    life.one_purse(&mut soc);
    life.set_speech_mode(crate::organic::SpeechMode::Organic);
    life.set_organic(crate::features::Organic { episodes: on, ..Default::default() });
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
        let at = crate::speech::resident_stands(&self.sim)[self.host.index()];
        self.life.set_visitors(vec![Stand { who: self.player, place: at.place, tile: world::Pos::new(at.tile.x + 2, at.tile.y) }], 0);
    }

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

    /// Skips `seconds` of game time with one look at the town at its end, and returns to the host's counter.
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

    /// The player says `text` to the host; what the host says to the player within the wait.
    fn say(&mut self, text: &str) -> String {
        let id = self.life.chat.fresh_id();
        let from = self.life.chat().visitors()[0];
        let u = Utter { id, speaker: self.player, from, text: text.to_string(), volume: Volume::Say, to: Some(self.host) };
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        self.life.say(u, &mut cx);
        let player = self.player;
        let said: Vec<String> = self.pass(14).into_iter().filter(|s| s.utter.to == Some(player)).map(|s| s.utter.text).collect();
        println!("{text:?} -> {said:?}");
        said.join(" ")
    }

    fn kept(&self) -> usize {
        self.life.chat().episodes().of(self.host, self.player).len()
    }
}

const STALE_WAIT: u64 = 11 * 60;
const HOUR: u64 = 3600;
const DAY: u64 = 86_400;

#[test]
fn an_episode_is_kept_when_the_talk_ends() {
    let mut t = counter(true);
    assert_eq!(t.kept(), 0);
    t.say("Hello.");
    t.say("How much is the bread?");
    assert_eq!(t.kept(), 0, "the talk is still going");
    t.skip(STALE_WAIT);
    // The chat looks at its talks when a line comes (nothing is due before).
    t.say("Hello.");
    assert_eq!(t.kept(), 1);
    let e = &t.life.chat().episodes().of(t.host, t.player)[0];
    assert_eq!(e.with, t.player);
    assert!(e.place.is_some(), "the place is kept");
    assert_eq!(e.asked.len(), 1);
    assert!(e.asked[0].answered);
    assert!(!e.topics.is_empty(), "the topics of the talk are kept");
    assert_eq!(e.ending, crate::episodes::Ending::WalkedAway);
}

#[test]
fn a_farewell_is_how_the_talk_ended() {
    let mut t = counter(true);
    t.say("Hello.");
    t.say("Goodbye.");
    t.skip(STALE_WAIT);
    t.say("Hello.");
    let e = &t.life.chat().episodes().of(t.host, t.player)[0];
    assert_eq!(e.ending, crate::episodes::Ending::Farewell);
}

#[test]
fn the_second_greeting_knows_the_person() {
    let mut t = counter(true);
    let first = t.say("Hello.");
    t.skip(HOUR);
    let again = t.say("Hello.");
    t.skip(DAY);
    let next = t.say("Hello.");
    assert!(!first.is_empty() && !again.is_empty() && !next.is_empty());
    assert_ne!(first, again);
    assert_eq!(again, "Back so soon?");
    assert!(next.starts_with("Good to see you again"), "{next}");
}

/// Packet H2: a resident who knows the visitor greets them on several days in more than one wording; the same seed
/// gives the same words; with the switch `intent` off every greeting is the first wording (as before).
#[test]
fn a_known_visitor_is_greeted_in_more_than_one_wording_and_the_same_seed_says_the_same() {
    let greetings = |intent: bool| -> Vec<String> {
        let mut t = counter(true);
        t.life.set_organic(crate::features::Organic { episodes: true, intent, ..Default::default() });
        let mut words = Vec::new();
        for _ in 0..5 {
            words.push(t.say("Hello."));
            t.skip(STALE_WAIT);
            t.skip(DAY);
        }
        // The first meeting has no greeting of its own; each later one is a known greeting.
        words.split_off(1)
    };
    let on = greetings(true);
    assert_eq!(on.len(), 4);
    assert!(on.iter().all(|w| w.starts_with("Good to see you again") || w.starts_with("Welcome back") || w.starts_with("Nice to see you again")), "{on:?}");
    let distinct: std::collections::BTreeSet<&String> = on.iter().collect();
    assert!(distinct.len() > 1, "every greeting is the same: {on:?}");
    assert_eq!(greetings(true), on, "the same seed says the same words");
    let off = greetings(false);
    assert!(off.iter().all(|w| w.starts_with("Good to see you again")), "{off:?}");
}

#[test]
fn a_greeting_in_the_same_talk_is_not_the_second_meeting() {
    let mut t = counter(true);
    let first = t.say("Hello.");
    let second = t.say("Hello again.");
    assert!(!first.contains("again") && !second.contains("Back so soon"), "{first} / {second}");
}

#[test]
fn a_repeated_question_is_marked() {
    let mut t = counter(true);
    let first = t.say("How much is the bread?");
    let second = t.say("How much is the bread?");
    assert!(!first.is_empty());
    assert_eq!(second, format!("As I said, {}", first.chars().next().map(|c| c.to_lowercase().collect::<String>()).unwrap() + &first[1..]), "{first} / {second}");
    t.skip(DAY + STALE_WAIT);
    let next = t.say("How much is the bread?");
    assert!(next.starts_with("You asked me that yesterday."), "{next}");
    t.skip(4 * DAY);
    let later = t.say("How much is the bread?");
    assert!(later.starts_with("You asked me that the other day."), "{later}");
    let other = t.say("How much is the cheese?");
    assert!(!other.contains("You asked me that") && !other.contains("As I said"), "{other}");
}

#[test]
fn a_promise_is_recalled_the_next_day() {
    let mut t = counter(true);
    let r = t.say("I promise to bring bread tomorrow.");
    assert!(!r.is_empty());
    t.skip(DAY);
    let hello = t.say("Hello.");
    assert!(hello.contains("You said you would bring bread."), "{hello}");
    t.skip(HOUR);
    let again = t.say("Hello.");
    assert!(!again.contains("You said"), "once is enough: {again}");
}

#[test]
fn with_the_switch_off_nothing_is_kept_and_nothing_changes() {
    let mut off = counter(false);
    let mut on = counter(true);
    let a = off.say("How much is the bread?");
    let b = on.say("How much is the bread?");
    assert_eq!(a, b, "the first asking is worded alike");
    let a2 = off.say("How much is the bread?");
    assert!(!a2.starts_with("As I said"));
    off.skip(STALE_WAIT);
    off.say("Hello.");
    assert!(off.life.chat().episodes().is_empty());
    assert_eq!(off.kept(), 0);
    let hello = off.say("Hello.");
    assert!(!hello.contains("again") && !hello.contains("so soon"), "{hello}");
}

#[test]
fn the_state_is_hashed_only_while_the_switch_is_on() {
    let h = |t: &Town| {
        let mut h = kernel::Hash64::new();
        t.life.chat().hash_into(&mut h);
        h.finish()
    };
    let mut off = counter(false);
    let before = h(&off);
    off.say("How much is the bread?");
    off.skip(STALE_WAIT);
    // Nothing of episodes is in the hash: the same run with the switch on differs only by what it holds.
    let mut on = counter(true);
    on.say("How much is the bread?");
    on.skip(STALE_WAIT);
    assert_ne!(h(&on), h(&off));
    assert_ne!(before, h(&off));
}
