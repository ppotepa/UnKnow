use know::fx::GistForms;
use super::*;
use crate::journal::Journal;
use know::fx::Belief;
use overmind::claim_of;
use world::{Gist, Params, Pos, Who, Stuff, Moment};

/// The old `loudness` on a frame: the oracle of `reads::loudness`.
fn loudness(f: &Gist) -> i32 {
    match f.verb {
        "Attack" | "Kill" | "Flee" | "Frighten" | "Ruin" | "Quarrel" | "Insult" | "Aid" => 1,
        "Feel" | "Owe" | "Steal" | "Lie" | "BreakPromise" | "Trespass" => -1,
        _ => 0,
    }
}

pub(super) fn noon(seed: u64) -> Game {
    let mut g = Game::start(&Params { seed, size: 44, people: 16, scenario: world::Scenario::Town, tile_cm: world::TILE_CM }, 32, Journal::on("test"));
    g.sim.advance(6 * 3600);
    g.prejot();
    g
}

pub(super) fn pair(g: &Game) -> (PersonId, PersonId) {
    let out: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside.is_none()).collect();
    for &a in &out {
        for &b in &out {
            if a != b && g.tile_of(a).steps_to(g.tile_of(b)) <= 3 {
                return (a, b);
            }
        }
    }
    panic!("nobody stands near anybody");
}

/// Deeds whole and blurred, feelings, a warning and a confidence.
fn set(a: PersonId, b: PersonId) -> Vec<Gist> {
    let place = kernel::PlaceId(1);
    let mut out = vec![
        world::social::deed("Kill", a, Who::Beast(world::beast::BOAR), Stuff::None, place, 3),
        world::social::deed("Attack", b, Who::Person(a), Stuff::None, place, 2),
        world::social::deed("Give", a, Who::Person(b), Stuff::Item(world::items::Item::Meat as u8), place, 4),
        world::social::deed("Steal", b, Who::Person(a), Stuff::Item(world::items::Item::Meat as u8), place, 4),
        world::social::asks_feeling(a, b),
        Gist::new("Feel").agent(Who::Person(a)).patient(Who::Person(b)),
        Gist::new("Lie").agent(Who::Person(b)).patient(Who::Person(a)).on(Moment::Day(1)),
    ];
    let blurred: Vec<Gist> = out.iter().map(|f| Gist { place: world::Site::Unknown, time: Moment::Unknown, ..*f }).collect();
    out.extend(blurred);
    out
}

#[test]
fn the_words_of_a_telling_are_the_same_over_the_set_and_three_seeds() {
    for seed in 1..=3 {
        let mut g = noon(seed);
        let (a, b) = pair(&g);
        for (i, f) in set(a, b).iter().enumerate() {
            if i % 2 == 0 {
                let belief = Belief { claim: *f, confidence: Unit::from_percent(70), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 };
                g.soc.minds.learn(a, belief);
            }
            for mark in [0, 7, 31] {
                assert_eq!(g.tell_words_claim(a, b, &claim_of(f), mark), g.tell_words_claim(a, b, &claim_of(f), mark), "seed {seed} {f:?}");
                assert_eq!(loudness(f), reads::loudness(&claim_of(f)));
            }
        }
    }
}

#[test]
fn of_claim_equals_the_frames_cover_over_a_set_with_blurred_claims() {
    let mut g = noon(1);
    let (a, b) = pair(&g);
    let fs = set(a, b);
    for (i, f) in fs.iter().enumerate().filter(|(i, _)| i % 3 != 2) {
        g.hearing.heard.push(Overheard { claim: claim_of(f), from: (i % 2 == 0).then_some(a), mark: i as u32 });
    }
    let old = |g: &Game, f: &Gist| g.hearing.heard.iter().rev().find(|o| o.claim.gist().covers(f)).map(|o| o.from);
    for f in &fs {
        assert_eq!(old(&g, f), g.hearing.of_claim(&claim_of(f)));
    }
    assert!(fs.iter().any(|f| old(&g, f).is_some()) && fs.iter().any(|f| old(&g, f).is_none()));
}

impl Game {
    /// `catch_up` as it was on frames: the oracle.
    fn old_catch_up(&mut self, i: usize) {
        let t = &self.hearing.talks[i];
        let band = self.band(t);
        if band <= t.caught {
            return;
        }
        let (speaker, other, claim, mark, event, began) = (t.speaker, t.other, *t.claim.gist(), t.mark, t.event, t.began);
        self.hearing.talks[i].caught = band;
        if band < Band::Middle {
            if band == Band::Far {
                self.note_catch(began, crate::lines::Source::TooFar, speaker, String::new(), None);
            }
            return;
        }
        let now = self.sim.now();
        let seed = self.sim.world().params.seed;
        let frame = if band == Band::Near {
            claim
        } else {
            let steps = 1 + draw_below(seed, stream::TALK, self.player.0 as u64, mark as u64, 0x4845_4152, 2);
            let d = know::Draw { seed, who: self.player, salt: mark as u64 };
            self.soc.minds.lower(&claim, steps, d, now.day() as u32)
        };
        self.hear_spoken_claim(&frame, speaker, other, How::Overheard, false);
        let words = self.shown(&self.hearing.talks[i], band);
        self.note_catch(began, crate::lines::Source::Heard, speaker, words, Some(frame));
        if self.soc.minds.holds(self.player, &frame).is_some() {
            return;
        }
        let belief = Belief { claim: frame, confidence: Unit::from_percent(60), evidence: Evidence::Hearsay, teller: None, via: None, hops: 1, acquired: now, worn: 0 };
        self.soc.minds.absorb(self.player, belief);
        let from = self.known.get(speaker).filter(|a| a.face.is_some()).map(|_| speaker);
        self.hearing.heard.push(Overheard { claim: claim_of(&frame), from, mark });
        let how = format!("overheard:{}{}", if band == Band::Near { "near" } else { "middle" }, from.map_or(String::new(), |p| format!(" from:{}", self.journal.name(p))));
        self.jot_learnt(self.player, &frame, &how, &[event]);
    }
}

/// After the same scripted talks, heard from every distance, the hearing, its hash, the
/// mind, the chat's lines and the chronicle are what the frame form made.
#[test]
fn catch_up_leaves_what_the_frame_form_left() {
    let mut bands = [0u32; 4];
    for seed in 1..=3 {
        let (mut old, mut new) = (noon(seed), noon(seed));
        let (a, b) = pair(&old);
        let fs = set(a, b);
        let at = old.tile_of(a);
        for (k, f) in fs.iter().enumerate() {
            // Walk the player out from the speaker, one tile at a time, as the player approaches.
            for dx in [14, 9, 6, 3, 1] {
                for g in [&mut old, &mut new] {
                    let p = Pos::new(at.x + dx, at.y);
                    (g.x, g.y) = (p.x * g.tile + g.tile / 2, p.y * g.tile + g.tile * 3 / 4);
                    if dx == 14 {
                        let (began, mark) = (g.sim.now(), 100 + k as u32);
                        let sentence = g.tell_words_claim(a, b, &claim_of(f), mark);
                        g.hearing.talks.push(Talk { speaker: a, other: b, claim: claim_of(f), sentence, born: 0, until: 1 << 40, began, mark, event: None, caught: Band::Out });
                    }
                }
                let i = old.hearing.talks.len() - 1;
                bands[old.band(&old.hearing.talks[i]) as usize] += 1;
                old.old_catch_up(i);
                new.catch_up(i);
                assert_eq!(old.hearing.talks[i].caught, new.hearing.talks[i].caught);
            }
        }
        let hash = |g: &Game| {
            let mut h = kernel::Hash64::new();
            g.hearing.hash_into(&mut h);
            h.finish()
        };
        assert_eq!(hash(&old), hash(&new), "seed {seed}");
        assert_eq!(old.hearing.heard, new.hearing.heard);
        assert_eq!(old.soc.minds.beliefs(old.player), new.soc.minds.beliefs(new.player));
        assert_eq!(old.lines.today().len(), new.lines.today().len());
        assert_eq!(old.journal.lines_from(0), new.journal.lines_from(0));
        assert!(!old.hearing.heard.is_empty());
    }
    assert!(bands[Band::Near as usize] > 0 && bands[Band::Middle as usize] > 0, "{bands:?}");
}
