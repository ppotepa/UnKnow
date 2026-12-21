use super::*;
use crate::features::Organic;
use crate::organic::SpeechMode;
use crate::project::Projects;
use crate::speech::{Chat, Ground, Utter, Volume};
use lingua::english::{Engine, LanguageContext, LanguageEngine};
use overmind::{Persona, Society};
use sim::Sim;
use world::Activity;
use world::{Params, Pos, Sheet, Skill, Temperament};
use lingua::english::Concept;
use lingua::mcl::{Ent, Node, Role};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

/// A town at noon, three residents awake who know one another, the player and a line said by the player.
struct Scene {
    sim: Sim,
    soc: Society,
    projects: Projects,
    /// The one spoken to, the bystander, and the two the line is about.
    a: PersonId,
    b: PersonId,
    c: PersonId,
    d: PersonId,
    player: PersonId,
    chat: Chat,
    next: u64,
}

impl Scene {
    fn new(seed: u64, on: bool) -> Scene {
        let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
        let mut sim = Sim::new(world);
        sim.advance(6 * 3600);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let awake: Vec<PersonId> = (0..16u32).map(PersonId).filter(|p| sim.bodies()[p.index()].activity != Activity::Sleep).collect();
        assert!(awake.len() >= 4, "enough awake at noon");
        let (a, b, c, d) = (awake[0], awake[1], awake[2], awake[3]);
        for (x, y) in [(b, c), (b, d), (a, c), (a, d)] {
            soc.minds.adjust(x, y, 60, 0, 0);
        }
        let mut chat = Chat::new();
        chat.set_mode(SpeechMode::Organic);
        chat.set_organic(Organic { overhear: on, ..Organic::default() });
        let player = PersonId(sim.world().people.len() as u32);
        Scene { sim, soc, projects: Projects::new(), a, b, c, d, player, chat, next: 1 }
    }

    fn first(&self, who: PersonId) -> String {
        self.sim.world().people[who.index()].name.split_whitespace().next().unwrap().to_string()
    }

    /// Everyone in one room: `a` at the origin, `b` one tile off, the player `at` tiles from `b` on the far side;
    /// the rest are far away in another room.
    fn say(&mut self, text: &str, volume: Volume, to: Option<PersonId>, at: i32) -> Vec<(PersonId, Held)> {
        let room = Some(kernel::PlaceId(0));
        let mut stands = crate::speech::resident_stands(&self.sim);
        for s in stands.iter_mut() {
            s.place = Some(kernel::PlaceId(1));
            s.tile = Pos::new(40, 40);
        }
        stands[self.a.index()] = Stand { who: self.a, place: room, tile: Pos::new(10, 10) };
        stands[self.b.index()] = Stand { who: self.b, place: room, tile: Pos::new(11, 10) };
        let from = Stand { who: self.player, place: room, tile: Pos::new(11 + at, 10) };
        stands.push(from);
        let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands, quote: None, requests: &[] };
        let id = self.next;
        self.next += 1;
        let u = Utter { id, speaker: self.player, from, text: text.to_string(), volume, to };
        let now = self.sim.now();
        self.chat.say_with(u, now, &g, None);
        let heard = self.chat.take_heard();
        heard.into_iter().map(|(w, h)| (w, h.held)).collect()
    }
}

impl Scene {
    /// Residents awake at the start, in order.
    fn awake(&self) -> Vec<PersonId> {
        (0..16u32).map(PersonId).filter(|p| self.sim.bodies()[p.index()].activity != Activity::Sleep).collect()
    }

    /// The resident `a` says a line aloud (to `to`); `near` stand in the same room within a few tiles,
    /// everyone else is far. Returns what residents kept of it.
    fn resident_line(&mut self, text: &str, to: Option<PersonId>, near: &[PersonId]) -> Vec<(PersonId, Held)> {
        let room = Some(kernel::PlaceId(0));
        let mut stands = crate::speech::resident_stands(&self.sim);
        for s in stands.iter_mut() {
            s.place = Some(kernel::PlaceId(1));
            s.tile = Pos::new(40, 40);
        }
        let from = Stand { who: self.a, place: room, tile: Pos::new(10, 10) };
        stands[self.a.index()] = from;
        for (i, n) in near.iter().enumerate() {
            stands[n.index()] = Stand { who: *n, place: room, tile: Pos::new(11 + (i as i32 % 3), 10 + (i as i32 / 3)) };
        }
        let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands, quote: None, requests: &[] };
        let id = self.next;
        self.next += 1;
        let u = Utter { id, speaker: self.a, from, text: text.to_string(), volume: Volume::Say, to };
        let now = self.sim.now();
        self.chat.say_with(u, now, &g, None);
        self.chat.overheard.take_waiting()
    }
}

#[test]
fn a_bystander_keeps_what_a_resident_says_to_another_resident_and_with_the_switch_off_nothing() {
    for on in [false, true] {
        let mut s = Scene::new(3, on);
        let (b, c) = (s.b, s.c);
        let text = line(&s);
        let kept = s.resident_line(&text, Some(c), &[b, c]);
        if on {
            let (_, held) = kept.iter().find(|(w, _)| *w == b).expect("the bystander keeps it");
            assert_eq!(held.evidence, Evidence::Hearsay);
            assert_eq!(held.teller, Some(s.a), "the resident is the source");
            println!("resident line overheard: confidence {}", held.confidence.0);
            assert!(held.confidence.0 < Unit::from_percent(70).0, "lower than a telling");
            assert!(!kept.iter().any(|(w, _)| *w == c), "the one spoken to is not a bystander");
            assert_eq!(s.chat.overheard.entries().last().map(|e| (e.listener, e.speaker)), Some((b, s.a)));
        } else {
            assert!(kept.is_empty(), "off: residents keep nothing of each other");
            assert!(s.chat.overheard.entries().is_empty());
        }
    }
}

#[test]
fn a_resident_line_is_kept_by_a_few_bystanders_at_most() {
    let mut s = Scene::new(3, true);
    let awake = s.awake();
    let near: Vec<PersonId> = awake.iter().copied().filter(|p| *p != s.a).take(7).collect();
    assert!(near.len() >= 5, "enough people awake");
    let text = line(&s);
    let kept = s.resident_line(&text, None, &near);
    assert!(!kept.is_empty() && kept.len() <= crate::overhear::PER_LINE as usize, "{}", kept.len());
}

#[test]
fn a_rumour_spreads_a_bystander_who_overheard_it_holds_it_with_the_resident_as_source() {
    let mut s = Scene::new(3, true);
    let (b, c) = (s.b, s.c);
    let text = line(&s);
    let kept = s.resident_line(&text, Some(c), &[b, c]);
    let (_, held) = kept.into_iter().find(|(w, _)| *w == b).expect("kept");
    let now = s.sim.now();
    s.soc.minds.hear_held(b, held.clone(), now);
    let mine = s.soc.minds.all_held(b).into_iter().find(|h| h.claim == held.claim).expect("held in the bystander's mind");
    assert_eq!((mine.evidence, mine.teller), (Evidence::Hearsay, Some(s.a)));
}

#[test]
fn a_group_member_who_is_not_the_addressee_overhears_in_organic_mode() {
    let held_by = |on: bool| {
        let mut s = Scene::new(3, on);
        let (a, b) = (s.a, s.b);
        // b is in talk with the player first: engaged, so b attends to the player's later lines
        s.say("Hello.", Volume::Say, Some(b), 1);
        let text = line(&s);
        let kept = s.say(&text, Volume::Say, Some(a), 1);
        let of_b = kept.into_iter().find(|(w, _)| *w == b).map(|(_, h)| h);
        (of_b, s.chat.overheard.entries().to_vec())
    };
    let (off, log_off) = held_by(false);
    let (on, log_on) = held_by(true);
    assert!(log_off.is_empty());
    println!("group member off {off:?}\n on {on:?}");
    let on = on.expect("the member keeps what was said to another");
    assert_eq!(on.evidence, Evidence::Hearsay, "overheard, not told");
    assert_eq!(log_on.last().map(|e| e.kind), Some(Kind::Clear));
    if let Some(off) = off {
        assert!(on.confidence.0 < off.confidence.0, "a telling to another weighs less than one to the member");
    }
}

fn line(s: &Scene) -> String {
    format!("{} gave {} the bread yesterday.", s.first(s.c), s.first(s.d))
}

#[test]
fn a_line_heard_whole_by_a_bystander_keeps_its_claim_below_a_telling() {
    let mut s = Scene::new(3, true);
    let (a, b) = (s.a, s.b);
    let text = line(&s);
    let kept = s.say(&text, Volume::Say, Some(a), 1);
    let told = kept.iter().find(|(w, _)| *w == a).map(|(_, h)| h.clone()).expect("the addressee keeps it");
    let over = kept.iter().find(|(w, _)| *w == b).map(|(_, h)| h.clone()).expect("the bystander keeps it too");
    assert_eq!(told.evidence, Evidence::Told);
    assert_eq!(over.evidence, Evidence::Hearsay);
    assert_eq!(over.teller, Some(s.player));
    assert_eq!(over.claim, told.claim, "the same claim");
    assert!(over.confidence.0 < told.confidence.0, "{:?} < {:?}", over.confidence, told.confidence);
    let e = s.chat.overheard.entries().last().copied().unwrap();
    assert_eq!((e.listener, e.kind, e.lost), (b, Kind::Clear, 0));
}

#[test]
fn with_the_switch_off_the_bystander_keeps_nothing() {
    let mut s = Scene::new(3, false);
    let (a, b) = (s.a, s.b);
    let text = line(&s);
    let kept = s.say(&text, Volume::Say, Some(a), 1);
    assert!(kept.iter().any(|(w, _)| *w == a));
    assert!(!kept.iter().any(|(w, _)| *w == b));
    assert!(s.chat.overheard.entries().is_empty());
    assert_eq!(s.chat.kept_of(b), None);
}

#[test]
fn a_whisper_to_someone_keeps_nothing_for_others() {
    let mut s = Scene::new(3, true);
    let (a, b) = (s.a, s.b);
    let text = line(&s);
    let kept = s.say(&text, Volume::Whisper, Some(a), 0);
    assert!(kept.iter().any(|(w, _)| *w == a), "the one whispered to keeps it");
    assert!(!kept.iter().any(|(w, _)| *w == b), "a bystander within reach does not");
    assert_eq!(s.chat.kept_of(b), None);
    assert!(s.chat.overheard.entries().is_empty());
}

#[test]
fn a_line_from_afar_keeps_a_partial_claim_and_the_same_seed_loses_the_same_words() {
    let run = |seed: u64| {
        let mut out = Vec::new();
        for at in 4..=6 {
            let mut s = Scene::new(seed, true);
            let b = s.b;
            let text = line(&s);
            let kept = s.say(&text, Volume::Say, None, at);
            let held = kept.into_iter().find(|(w, _)| *w == b).map(|(_, h)| h);
            out.push((at, held.map(|h| (h.claim.gist().agent, h.claim.gist().patient, h.confidence.0)), s.chat.overheard.entries().to_vec()));
        }
        out
    };
    let one: Vec<_> = (3..9).flat_map(run).collect();
    assert_eq!(one, (3..9).flat_map(run).collect::<Vec<_>>(), "the same seed, the same loss");
    let partial = one.iter().flat_map(|(_, _, e)| e.iter()).filter(|e| e.kind != Kind::Clear).count();
    for (at, held, es) in &one {
        println!("AFAR at {at}: held {held:?} log {:?}", es.iter().map(|e| (e.listener.0, e.kind, e.lost, e.confidence.0)).collect::<Vec<_>>());
    }
    assert!(partial > 0, "some distance gives a partial or misheard claim");
    // the farther the fewer words: confidence never rises with the loss
    for (_, held, es) in &one {
        if let (Some((_, _, c)), Some(e)) = (held, es.last()) {
            if e.lost > 0 {
                assert!(*c < OVERHEARD_PCT as u16 * 655, "{c}");
            }
        }
    }
}

#[test]
fn a_blurred_line_keeps_the_facets_that_came_through_and_the_rest_unknown() {
    let s = Scene::new(3, true);
    let (b, c) = (s.b, s.c);
    let name = s.first(c);
    let read = |t: &str| Engine.analyze(t, &LanguageContext::everything());
    let (other, text) = (s.first(s.d), format!("{name} gave {} ... yesterday.", s.first(s.d)));
    let _ = other;
    let mut log = Log::default();
    let l = Line { id: 9, seed: 3, listener: b, speaker: s.player, heard: &text, clarity: Unit(20_000), trust: 0, now: s.sim.now(), people: &s.sim.world().people, minds: &s.soc.minds };
    let got = keep(&mut log, &l, &read(&text), &read);
    println!("{text:?} -> {got:?}");
    let heard = got.expect("a partial claim").remove(0);
    let g = *heard.held.claim.gist();
    assert_eq!(g.agent, world::Who::Person(c));
    assert_eq!(g.patient, world::Who::Person(s.d), "who was given to came through");
    assert_eq!(g.thing, world::Stuff::None, "what was given went with the lost word");
    let whole = Unit::from_percent(70).0 as i32 * OVERHEARD_PCT / 100;
    assert!(i32::from(heard.held.confidence.0) < whole, "lower than a whole overhearing");
    assert_eq!(log.entries()[0].kind, Kind::Partial);
    // a line of nothing but gaps says nothing and is not kept
    let nothing = "Vamon gave ... ... yesterday.";
    let l = Line { heard: nothing, ..l };
    assert!(keep(&mut log, &l, &read(nothing), &read).is_err());
}

#[test]
fn a_name_half_heard_may_be_taken_for_one_that_sounds_alike() {
    let mut s = Scene::new(3, true);
    let (b, c, d) = (s.b, s.c, s.d);
    // two known names within two letters of each other
    let mut people = s.sim.world().people.clone();
    let first = |p: &mut world::Person, n: &str| p.name = n.to_string();
    first(&mut people[c.index()], "Bran Aldo");
    first(&mut people[d.index()], "Bram Orlo");
    s.soc.minds.adjust(b, c, 60, 0, 0);
    s.soc.minds.adjust(b, d, 60, 0, 0);
    let read = |t: &str| Engine.analyze(t, &LanguageContext::everything());
    let text = "Bran gave Bram the bread yesterday.";
    let mut taken = [0u32; 2];
    for id in 1..200u64 {
        let mut log = Log::default();
        let l = Line { id, seed: 3, listener: b, speaker: s.player, heard: text, clarity: Unit(16_000), trust: 0, now: s.sim.now(), people: &people, minds: &s.soc.minds };
        if let Ok(hs) = keep(&mut log, &l, &read(text), &read) {
            if log.entries()[0].kind == Kind::Misheard {
                assert!(log.entries()[0].confidence.0 > 0);
                taken[0] += 1;
                let g = hs[0].held.claim.gist();
                // a rumour changed: the claim names two people but not the ones said
                assert!(matches!(g.agent, world::Who::Person(_)));
            } else {
                taken[1] += 1;
            }
        }
    }
    println!("misheard {} of {}", taken[0], taken[0] + taken[1]);
    assert!(taken[0] > 0 && taken[1] > 0, "{taken:?}: sometimes, not always");
    // a clear line is never taken for another name
    let mut log = Log::default();
    let l = Line { id: 1, seed: 3, listener: b, speaker: s.player, heard: text, clarity: Unit::ONE, trust: 0, now: s.sim.now(), people: &people, minds: &s.soc.minds };
    keep(&mut log, &l, &read(text), &read).unwrap();
    assert_eq!(log.entries()[0].kind, Kind::Clear);
}

#[test]
fn crowd_and_work_cost_clarity_and_ears_differ_by_person() {
    let at = |who: u32, x: i32| Stand { who: PersonId(who), place: Some(kernel::PlaceId(0)), tile: Pos::new(x, 0) };
    let listener = at(1, 0);
    let alone = noise(&listener, PersonId(0), &[at(0, 3), listener], false);
    let crowd: Vec<Stand> = (2..12).map(|w| at(w, 1)).chain([at(0, 3), listener]).collect();
    let busy = noise(&listener, PersonId(0), &crowd, false);
    let working = noise(&listener, PersonId(0), &crowd, true);
    assert_eq!(alone, Unit::ZERO);
    assert!(busy > alone && working > busy);
    assert!(working.0 <= Unit::ONE.0 / 4, "never more than a quarter");
    let ears: std::collections::BTreeSet<u16> = (0..30).map(|p| ear(5, PersonId(p)).0).collect();
    assert!(ears.len() > 3 && ear(5, PersonId(2)) == ear(5, PersonId(2)));
    assert!(ears.iter().all(|e| u32::from(*e) <= KEEN));
}

// --- Every clause of an overheard line is kept, in the order said (R5 card B01B) -------------------------------

/// Whether a claim says a thing is none: a negated `Have`, or one counted at zero (as in `speech/tests/hearing_listener.rs`).
fn says_none(c: &know::claim::Claim) -> bool {
    let m = c.message();
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    if *concept != Concept::Have.mcl() {
        return false;
    }
    let theme = roles.iter().find(|(r, _)| *r == Role::Theme).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    attrs.negative || matches!(theme, Some(Node::En(Ent::Desc { count: Some(0), .. })))
}

/// Whether a claim says a thing is there: a `Have` that is not none.
fn says_some(c: &know::claim::Claim) -> bool {
    let m = c.message();
    matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if *concept == Concept::Have.mcl()) && !says_none(c)
}

/// What a listener keeps of one line: every claim `keep` returns, in the order said. The clauses of a line are
/// returned, never held for `take_waiting` (asserted here: nothing of the line may wait there).
fn kept_of_line(got: Result<Vec<Heard>, &'static str>, log: &mut Log) -> Vec<Held> {
    assert!(log.take_waiting().is_empty(), "the clauses of a line are returned, not held for later");
    got.unwrap_or_default().into_iter().map(|h| h.held).collect()
}

#[test]
fn a_shortage_said_in_the_second_sentence_of_an_overheard_line_is_kept() {
    let s = Scene::new(3, true);
    let (b, c) = (s.b, s.c);
    let read = |t: &str| Engine.analyze(t, &LanguageContext::everything());
    let text = "I am well. I have no bread.";
    let mut log = Log::default();
    let l = Line { id: 11, seed: 3, listener: b, speaker: c, heard: text, clarity: Unit::ONE, trust: 0, now: s.sim.now(), people: &s.sim.world().people, minds: &s.soc.minds };
    let kept = kept_of_line(keep_wide(&mut log, &l, &read(text), &read, true), &mut log);
    assert!(kept.iter().any(|h| says_none(&h.claim)), "the shortage of the second sentence is kept: {} claims", kept.len());
    assert!(kept.iter().all(|h| h.teller == Some(c) && h.evidence == Evidence::Hearsay), "each is overheard from the speaker");
}

#[test]
fn the_shortage_is_kept_whichever_sentence_of_the_line_it_is_in() {
    let s = Scene::new(3, true);
    let (b, c) = (s.b, s.c);
    let read = |t: &str| Engine.analyze(t, &LanguageContext::everything());
    for text in ["I have no bread. I am well.", "I am well. I have no bread."] {
        let mut log = Log::default();
        let l = Line { id: 12, seed: 3, listener: b, speaker: c, heard: text, clarity: Unit::ONE, trust: 0, now: s.sim.now(), people: &s.sim.world().people, minds: &s.soc.minds };
        let kept = kept_of_line(keep_wide(&mut log, &l, &read(text), &read, true), &mut log);
        assert!(kept.iter().any(|h| says_none(&h.claim)), "{text}: the shortage is kept");
    }
}

#[test]
fn a_question_as_a_clause_asserts_nothing_and_takes_the_other_clause_with_it_not() {
    let s = Scene::new(3, true);
    let (b, c) = (s.b, s.c);
    let read = |t: &str| Engine.analyze(t, &LanguageContext::everything());
    for text in ["I have no bread. Do you have bread?", "Do you have bread? I have no bread."] {
        let mut log = Log::default();
        let l = Line { id: 13, seed: 3, listener: b, speaker: c, heard: text, clarity: Unit::ONE, trust: 0, now: s.sim.now(), people: &s.sim.world().people, minds: &s.soc.minds };
        let kept = kept_of_line(keep_wide(&mut log, &l, &read(text), &read, true), &mut log);
        assert!(kept.iter().any(|h| says_none(&h.claim)), "{text}: the shortage beside the question is kept");
        assert_eq!(kept.len(), 1, "{text}: the question clause is refused alone, so only the shortage is kept");
        assert!(!kept.iter().any(|h| says_some(&h.claim)), "{text}: the question says no positive bread");
    }
}

#[test]
fn the_same_claim_said_twice_in_an_overheard_line_is_kept_once() {
    let s = Scene::new(3, true);
    let (b, c) = (s.b, s.c);
    let read = |t: &str| Engine.analyze(t, &LanguageContext::everything());
    let text = "I have no bread. I have no bread.";
    let mut log = Log::default();
    let l = Line { id: 14, seed: 3, listener: b, speaker: c, heard: text, clarity: Unit::ONE, trust: 0, now: s.sim.now(), people: &s.sim.world().people, minds: &s.soc.minds };
    let kept = kept_of_line(keep_wide(&mut log, &l, &read(text), &read, true), &mut log);
    assert_eq!(kept.len(), 1, "one claim for two equal clauses");
    assert_eq!(log.entries().len(), 1, "one entry for it");
    assert!(kept.iter().any(|h| says_none(&h.claim)));
}

/// What a bystander (`b`) keeps of one line said by `c`, as a line in its own right.
fn kept_by_bystander(s: &Scene, text: &str) -> Vec<Held> {
    let read = |t: &str| Engine.analyze(t, &LanguageContext::everything());
    let mut log = Log::default();
    let l = Line { id: 15, seed: 3, listener: s.b, speaker: s.c, heard: text, clarity: Unit::ONE, trust: 0, now: s.sim.now(), people: &s.sim.world().people, minds: &s.soc.minds };
    kept_of_line(keep_wide(&mut log, &l, &read(text), &read, true), &mut log)
}

#[test]
fn both_clauses_of_a_two_clause_line_come_back_in_the_order_said() {
    let s = Scene::new(3, true);
    let bread = kept_by_bystander(&s, "I have no bread.");
    let salt = kept_by_bystander(&s, "I have no salt.");
    assert_eq!(bread.len(), 1, "the bread clause alone is one claim");
    assert_eq!(salt.len(), 1, "the salt clause alone is one claim");
    let claims = |v: &[Held]| v.iter().map(|h| h.claim.clone()).collect::<Vec<_>>();
    let both = kept_by_bystander(&s, "I have no bread. I have no salt.");
    assert_eq!(claims(&both), vec![bread[0].claim.clone(), salt[0].claim.clone()], "both claims, bread first");
    let reversed = kept_by_bystander(&s, "I have no salt. I have no bread.");
    assert_eq!(claims(&reversed), vec![salt[0].claim.clone(), bread[0].claim.clone()], "both claims, salt first");
}

#[test]
fn a_statement_of_stock_is_overheard_by_a_wide_listener_and_refused_with_its_cause_by_a_narrow_one() {
    let s = Scene::new(3, true);
    let read = |t: &str| Engine.analyze(t, &LanguageContext::everything());
    let text = "I have no bread.";
    let mut log = Log::default();
    let l = Line { id: 16, seed: 3, listener: s.b, speaker: s.c, heard: text, clarity: Unit::ONE, trust: 0, now: s.sim.now(), people: &s.sim.world().people, minds: &s.soc.minds };
    let wide = keep_wide(&mut log, &l, &read(text), &read, true).expect("a wide listener keeps the shortage");
    assert!(wide.iter().any(|h| says_none(&h.held.claim)), "the shortage is the claim kept");
    let narrow = keep(&mut log, &l, &read(text), &read);
    assert!(matches!(narrow, Err("stock" | "concept")), "a narrow listener holds no stock as a claim, and says why: {:?}", narrow.map(|v| v.len()));
}

#[test]
fn one_who_joins_after_a_residents_claim_keeps_nothing_of_it_and_the_one_who_was_there_does() {
    let mut s = Scene::new(3, true);
    let (b, c, d) = (s.b, s.c, s.d);
    let text = line(&s);
    let first = s.resident_line(&text, Some(c), &[b, c]);
    assert!(first.iter().any(|(w, _)| *w == b), "the bystander who was there kept it");
    assert!(first.iter().all(|(w, _)| *w != d), "no claim for one who was not there");
    let on_record = |s: &Scene, who: PersonId| s.chat.overheard.entries().iter().filter(|e| e.listener == who).count();
    let of_b_first = on_record(&s, b);
    assert!(of_b_first > 0, "the one who was there has the first line on record");
    // `d` joins and the same kind of line is said again where `d` can hear it: `d` keeps this one, and only this one.
    let second = s.resident_line(&text, Some(c), &[b, c, d]);
    eprintln!("DBG {:?} entries {:?}", second.iter().map(|x| x.0).collect::<Vec<_>>(), s.chat.overheard.entries().iter().map(|e| (e.line, e.listener, e.kind)).collect::<Vec<_>>());
    assert!(second.iter().any(|(w, _)| *w == d), "the late joiner keeps the line said in its hearing");
    let of_b_second = on_record(&s, b) - of_b_first;
    assert!(of_b_second > 0, "the earlier listener heard the second line too");
    assert_eq!(on_record(&s, d), of_b_second, "the late joiner holds the second line alone, nothing of the first");
}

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
