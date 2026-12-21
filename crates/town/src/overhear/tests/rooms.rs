use super::*;

// --- Independent conversations in one room (R5 card B06A, O10.01 to O10.03, O10.08) ------------------------------

use crate::floor::Role as Part;
use crate::organic::SpeechId;
use crate::speech::{Delivery, Reach};

impl Scene {
    /// The player says a line in a room where each of `near` stands `tiles` from the player; everyone else is far away in
    /// another room. Gives the id of the line and what became of it for each listener.
    fn said_to_room(&mut self, text: &str, volume: Volume, to: Option<PersonId>, near: &[(PersonId, i32)]) -> (u64, Vec<Delivery>) {
        let room = Some(kernel::PlaceId(0));
        let mut stands = crate::speech::resident_stands(&self.sim);
        for s in stands.iter_mut() {
            s.place = Some(kernel::PlaceId(1));
            s.tile = Pos::new(40, 40);
        }
        let from = Stand { who: self.player, place: room, tile: Pos::new(10, 10) };
        for &(who, tiles) in near {
            stands[who.index()] = Stand { who, place: room, tile: Pos::new(10 + tiles, 10) };
        }
        stands.push(from);
        let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands, quote: None, requests: &[] };
        let id = self.next;
        self.next += 1;
        let u = Utter { id, speaker: self.player, from, text: text.to_string(), volume, to };
        let now = self.sim.now();
        let out = self.chat.say_with(u, now, &g, None);
        (id, out)
    }

    /// The people who heard line `id` at all (as recorded for each ear).
    fn ears_of(&self, id: u64) -> Vec<PersonId> {
        self.chat.heard_log().iter().filter(|h| h.speech == SpeechId(id)).map(|h| h.listener).collect()
    }
}

#[test]
fn each_listener_catches_its_own_words_and_never_a_word_that_was_not_said() {
    let (mut lines, mut lost, mut pairs, mut differ) = (0usize, 0usize, 0usize, 0usize);
    for seed in 3..9u64 {
        for at in [4, 5] {
            let mut s = Scene::new(seed, true);
            let (a, b) = (s.a, s.b);
            let said = line(&s);
            let (id, out) = s.said_to_room(&said, Volume::Say, None, &[(b, at), (a, at + 1)]);
            lines += 1;
            let mut who: Vec<u32> = out.iter().map(|d| d.listener.0).collect();
            let n = who.len();
            who.sort_unstable();
            who.dedup();
            assert_eq!(who.len(), n, "one delivery per listener");
            let words: Vec<&str> = said.split_whitespace().collect();
            for d in out.iter().filter(|d| d.reach != Reach::OutOfRange) {
                // Only words of the line, or the gap that took one: never a word filled in from the plan or the full line.
                assert!(d.heard.split_whitespace().all(|w| w == "..." || words.contains(&w)), "{:?} of {said:?}", d.heard);
                let record = s.chat.heard_log().iter().find(|h| h.speech == SpeechId(id) && h.listener == d.listener).expect("what it caught is on record");
                assert_eq!(record.perceived_surface, d.heard, "the delivery is what its own ear caught");
                lost += usize::from(d.heard.contains("..."));
            }
            let caught = |w: PersonId| out.iter().find(|d| d.listener == w && d.reach != Reach::OutOfRange).map(|d| d.heard.clone());
            if let (Some(x), Some(y)) = (caught(a), caught(b)) {
                pairs += 1;
                differ += usize::from(x != y);
            }
        }
    }
    assert!(lost > 0, "some words were lost over {lines} lines");
    assert!(pairs > 0 && differ > 0, "two ears at different distances do not catch the same words: {differ} of {pairs}");
}

#[test]
fn only_the_one_addressed_may_answer_whoever_stands_nearer_and_with_ids_swapped() {
    for (to_a, a_tiles, b_tiles) in [(true, 1, 2), (true, 2, 1), (false, 1, 2), (false, 2, 1)] {
        let mut s = Scene::new(3, true);
        let (a, b, c) = (s.a, s.b, s.c);
        let (target, other) = if to_a { (a, b) } else { (b, a) };
        let (id, out) = s.said_to_room("Do you have bread?", Volume::Say, Some(target), &[(a, a_tiles), (b, b_tiles), (c, 2)]);
        let reach = |w: PersonId| out.iter().find(|d| d.listener == w).map(|d| d.reach).expect("a delivery for each");
        assert!(reach(target) != Reach::OutOfRange, "the one addressed heard it");
        for bystander in [other, c] {
            assert!(!matches!(reach(bystander), Reach::Attentive | Reach::Responding), "{bystander:?} is no addressee: {:?}", reach(bystander));
        }
        // The floor knows the part each one played in the line.
        let roles = s.chat.floor().roles_of(id).expect("the line has its roles");
        assert_eq!(roles.addressee, Some(target));
        assert!(roles.of(other).is_some() && roles.of(c).is_some() && roles.of(target) == Some(Part::Addressee));
    }
}

#[test]
fn a_whisper_is_heard_by_the_one_whispered_to_alone_at_equal_distance_and_with_ids_swapped() {
    for to_a in [true, false] {
        let mut s = Scene::new(3, true);
        let (a, b, c) = (s.a, s.b, s.c);
        let (target, others) = if to_a { (a, [b, c]) } else { (b, [a, c]) };
        let text = line(&s);
        // Everyone stands the same distance from the whisperer.
        let (id, out) = s.said_to_room(&text, Volume::Whisper, Some(target), &[(a, 1), (b, 1), (c, 1)]);
        assert!(s.ears_of(id).contains(&target), "the one whispered to heard it");
        for w in others {
            let d = out.iter().find(|d| d.listener == w).expect("a delivery for each");
            assert_eq!((d.reach, d.understood, d.heard.as_str()), (Reach::OutOfRange, false, ""), "{w:?}");
            assert!(!s.ears_of(id).contains(&w), "no ear of {w:?} caught a word");
            assert_eq!(s.chat.kept_of(w), None);
            assert!(s.chat.take_heard().iter().all(|(who, _)| *who != w), "nothing kept for {w:?}");
            assert_eq!(s.chat.floor().roles_of(id).and_then(|r| r.of(w)), None, "no part in a line it never heard");
        }
    }
}

#[test]
fn one_who_arrives_after_a_whisper_has_nothing_of_it() {
    let mut s = Scene::new(3, true);
    let (a, b, d) = (s.a, s.b, s.d);
    let secret = line(&s);
    // The player whispers to `a`, with `b` beside it; `d` is not there yet.
    let (whisper, _) = s.said_to_room(&secret, Volume::Whisper, Some(a), &[(a, 1), (b, 1)]);
    assert!(s.chat.take_heard().iter().all(|(w, _)| *w != b && *w != d));
    // `d` arrives, and the next thing said in the open is a question to `a`.
    let (open, out) = s.said_to_room("Do you have bread?", Volume::Say, Some(a), &[(a, 1), (b, 1), (d, 1)]);
    assert!(s.ears_of(whisper).iter().all(|w| *w != d && *w != b), "the whisper reached no ear but its own");
    assert!(s.ears_of(open).contains(&d), "it heard the open line");
    let late = out.iter().find(|x| x.listener == d).expect("a delivery for the newcomer");
    assert!(!matches!(late.reach, Reach::Attentive | Reach::Responding), "{:?}", late.reach);
    let floor = s.chat.floor();
    assert_eq!(floor.roles_of(whisper).and_then(|r| r.of(d)), None, "no part in the whisper");
    assert_eq!(floor.roles_of(open).and_then(|r| r.of(d)), Some(Part::Bystander), "a bystander of the open line");
    assert_eq!(floor.member_since(d), None, "standing near makes no one a member of the talk");
}
