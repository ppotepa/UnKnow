use super::*;
use crate::style::{FIRM, SLY, VOC};
use kernel::PlaceId;
use std::collections::BTreeSet;
use know::claim::build::{deed, feels};
use world::{beast, Feeling, Who, Facet, Stuff, Moment, Site};

struct N;
const P: [&str; 8] = ["Tom", "Anna", "Edda", "Boris", "Mira", "Joss", "Olga", "Finn"];
const L: [&str; 5] = ["the well", "the tavern", "the mill", "the square", "the store"];
impl Namer for N {
    fn person(&self, id: PersonId) -> String { P[id.index() % 8].into() }
    fn place(&self, id: PlaceId) -> String { L[id.index() % 5].into() }
    fn kind(&self, k: u8) -> String { world::kind_word(k).into() }
    fn beast(&self, b: u8) -> String { beast::word(b).into() }
    fn item(&self, i: u8) -> String { ["knife", "bread"][i as usize % 2].into() }
    fn feeling(&self, f: u8) -> String { Feeling::from_code(f).word().into() }
}

fn sp(wits: u8) -> Speaker { Speaker { id: PersonId(0), wits, warmth: 5, tension: Tension::default() } }
fn plain_of(f: &Claim, today: u32, names: &dyn Namer) -> String { plain(f, today, names) }
fn did(who: u32, to: Option<u32>) -> Claim { deed("Steal", PersonId(who), to.map_or(Who::Unknown, |t| Who::Person(PersonId(t))), Stuff::None, PlaceId(0), 8) }
fn fr(act: Act, claim: Option<Claim>) -> Utterance {
    Utterance { act, tone: Tone::Plain, claim: claim, evidence: Some(Evidence::Witnessed), source: None, confidence: Unit::ONE, about: Some(PersonId(3)) }
}

#[test]
fn the_town_question_names_who_is_heeded_and_who_speaks_for_the_town() {
    let h = Heed { first: PersonId(2), second: Some(PersonId(3)), office: Some(PersonId(4)), doubt: true };
    for seed in 0..4 {
        let s = heed(&h, PersonId(1), &N, seed);
        assert!(s.contains("Edda") && s.contains("Boris") && s.contains("Mira speaks for the town") && s.ends_with("Not that I would."), "{s}");
    }
    let me = heed(&Heed { first: PersonId(1), second: None, office: Some(PersonId(1)), doubt: false }, PersonId(1), &N, 0);
    assert_eq!(me, "Folk here come to me, mostly. I speak for the town as well.");
    assert!(greet_up("Edda", 3).contains("Edda"));
}

#[test]
fn every_act_ends_in_punctuation() {
    for wits in [2, 5, 9] {
        for tone in [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly] {
            for act in Act::ALL {
                for claim in [None, Some(did(3, Some(1)))] {
                    let mut f = fr(act, claim);
                    f.tone = tone;
                    let s = say(&f, &sp(wits), PersonId(1), 10, &N, 7);
                    assert!(s.chars().next().unwrap().is_uppercase(), "{s}");
                    assert!(s.ends_with(['.', '!', '?']), "{act:?}: {s}");
                }
            }
        }
    }
}

#[test]
fn i_and_you_replace_speaker_and_listener() {
    let f = fr(Act::Tell, Some(did(0, Some(1))));
    for seed in 0..12 {
        let s = say(&f, &sp(5), PersonId(1), 10, &N, seed);
        assert!(s.contains("I stole from you"), "{s}");
        assert!(!s.contains("Tom") && !s.contains("Anna"), "{s}");
    }
    let f = Utterance { claim: Some(feels(PersonId(0), Feeling::Trust, PersonId(2))), ..fr(Act::Tell, None) };
    assert!(say(&f, &sp(5), PersonId(1), 10, &N, 1).contains("I trust Edda"));
    let f = Utterance { claim: Some(feels(PersonId(2), Feeling::Trust, PersonId(1))), ..f };
    assert!(say(&f, &sp(5), PersonId(1), 10, &N, 1).contains("Edda trusts you"));
}

#[test]
fn wits_levels_differ() {
    let f = fr(Act::Tell, Some(did(2, Some(3))));
    let lines: BTreeSet<String> = [2, 5, 9].iter().map(|&w| say(&f, &sp(w), PersonId(1), 10, &N, 4)).collect();
    assert_eq!(lines.len(), 3);
    let g = fr(Act::Greet, None);
    let lines: BTreeSet<String> = [2, 5, 9].iter().map(|&w| say(&g, &sp(w), PersonId(1), 10, &N, 4)).collect();
    assert_eq!(lines.len(), 3);
}

#[test]
fn seeds_give_different_constructions() {
    let f = fr(Act::Tell, Some(did(2, Some(3))));
    for w in [2, 5, 9] {
        let lines: BTreeSet<String> = (0..20).map(|s| say(&f, &sp(w), PersonId(1), 10, &N, s)).collect();
        assert!(lines.len() >= 2, "wits {w}");
    }
    assert_eq!(say(&f, &sp(5), PersonId(1), 10, &N, 3), say(&f, &sp(5), PersonId(1), 10, &N, 3));
}

#[test]
fn no_place_without_a_place() {
    for act in Act::ALL {
        for c in [None, Some(feels(PersonId(2), Feeling::Fear, PersonId(3)))] {
            for seed in 0..6 {
                let s = say(&fr(act, c.clone()), &sp(5), PersonId(1), 10, &N, seed);
                assert!(L.iter().all(|l| !s.contains(l)), "{s}");
            }
        }
    }
}

#[test]
fn two_hundred_frames_are_mostly_distinct() {
    let acts = [Act::Tell, Act::Gossip, Act::Warn, Act::Confirm, Act::Vouch, Act::Ask, Act::Deny, Act::Insist];
    let kinds = ["Attack", "Steal", "Aid", "Give", "BreakPromise", "Insult", "Lie", "Kill"];
    let evs = [None, Some(Evidence::Hearsay), Some(Evidence::Told), Some(Evidence::Witnessed), Some(Evidence::Own)];
    let mut set = BTreeSet::new();
    for i in 0..200u32 {
        let to = if kinds[i as usize % 8] == "Kill" { Who::Beast(beast::BOAR) } else if i % 3 != 0 { Who::Person(PersonId(i % 7)) } else { Who::Unknown };
        let claim = deed(kinds[i as usize % 8], PersonId(i % 5 + 2), to, Stuff::None, PlaceId(i / 3), 10 - i % 9);
        let f = Utterance { evidence: evs[i as usize % 5], source: (i % 2 == 0).then_some(PersonId(i % 4 + 1)), confidence: Unit((i * 331 % 65535) as u16), ..fr(acts[i as usize % 8], Some(claim)) };
        set.insert(say(&f, &sp([2, 5, 9][i as usize % 3]), PersonId(1), 10, &N, i as u64));
    }
    assert!(set.len() >= 120, "{}", set.len());
}

#[test]
fn tension_shortens_and_repeats() {
    let f = fr(Act::Tell, Some(did(2, Some(3))));
    let calm = say(&f, &sp(9), PersonId(1), 10, &N, 1);
    let mut s = sp(9);
    s.tension.anxiety = Unit::ONE;
    let tense = say(&f, &s, PersonId(1), 10, &N, 1);
    assert!(tense.len() < calm.len() && tense.ends_with('!'), "{tense}");
}
fn words(s: &str) -> Vec<String> { s.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect() }
const TONES: [Tone; 4] = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];

#[test]
fn one_opener_and_one_closer_per_sentence() {
    let ops: Vec<&str> = HEDGE.iter().flatten().chain(INTRO.iter().flatten()).chain(&FIRM).chain(&SLY).copied().filter(|o| !o.is_empty()).collect();
    let closers = ["though i wish it were otherwise", "and i am glad of it", "whatever anyone may say", "as i saw for myself", "as i know first-hand", "or so they say", "as i was told"];
    for (wits, tone, act, seed) in (0..3).flat_map(|w| (0..4).flat_map(move |t| Act::ALL.into_iter().flat_map(move |a| (0..5).map(move |s| (w, t, a, s))))) {
        let conf = [60000, 30000, 10000][seed as usize % 3];
        let f = Utterance { tone: TONES[tone], confidence: Unit(conf), evidence: [Some(Evidence::Hearsay), Some(Evidence::Witnessed), None][seed as usize % 3], ..fr(act, Some(did(3, Some(1)))) };
        let line = say(&f, &sp([2, 5, 9][wits]), PersonId(1), 10, &N, seed);
        for sent in line.split(['.', '!', '?']) {
            let (mut t, mut n) = (sent.trim().to_lowercase(), 0);
            while let Some(o) = ops.iter().find(|o| t.starts_with(&o.to_lowercase())) {
                t = t[o.len()..].trim_start_matches([',', ' ', ':']).to_string();
                n += 1;
            }
            assert!(n <= 1, "{n} openers: {line}");
            let c = closers.iter().filter(|c| t.contains(*c)).count() + VOC.iter().any(|v| t.ends_with(&format!(", {v}"))) as usize;
            assert!(c <= 1, "{c} closers: {line}");
        }
    }
}

#[test]
fn nothing_points_at_nothing() {
    for (act, tone, wits, about) in Act::ALL.into_iter().flat_map(|a| (0..4).flat_map(move |t| [2, 5, 9].into_iter().flat_map(move |w| [None, Some(PersonId(3))].map(move |b| (a, t, w, b))))) {
        let f = Utterance { tone: TONES[tone], about, ..fr(act, None) };
        for seed in 0..4 {
            let s = say(&f, &sp(wits), PersonId(1), 10, &N, seed);
            assert!(words(&s).iter().all(|w| !["this", "that", "here"].contains(&w.as_str())), "{act:?}: {s}");
        }
    }
}

#[test]
fn when_reads_by_distance() {
    for (d, w) in [(0, "today"), (1, "yesterday"), (3, "three days ago"), (9, "a week ago"), (20, "some weeks ago"), (45, "long ago")] {
        let c = deed("Steal", PersonId(2), Who::Unknown, Stuff::None, PlaceId(0), 100 - d);
        for seed in 0..6 {
            let s = say(&fr(Act::Tell, Some(c.clone())), &sp(5), PersonId(1), 100, &N, seed).to_lowercase();
            assert!(s.contains(w), "{w}: {s}");
        }
    }
}

#[test]
fn every_act_uses_the_claim() {
    let c = deed("Aid", PersonId(1), Who::Person(PersonId(3)), Stuff::None, PlaceId(0), 8);
    for act in Act::ALL {
        for wits in [2, 5, 9] {
            for seed in 0..4 {
                let s = say(&fr(act, Some(c.clone())), &sp(wits), PersonId(1), 10, &N, seed);
                assert!(s.contains("Boris"), "{act:?}: {s}");
                if act == Act::Praise && wits == 5 {
                    assert!(s.contains("It was good of you to save Boris"), "{s}");
                }
            }
        }
    }
}
fn th(name: &str, count: u16, price: Option<u32>) -> Thing<'_> { Thing { name, count, price } }

#[test]
fn trade_numbers_and_plurals() {
    for seed in 0..9 {
        let l = |t: &Thing| say_trade(Act::Offer, Tone::Plain, t, &sp(5), seed).to_lowercase();
        assert!(l(&th("loaf", 1, Some(2))).contains("one loaf for two coins"));
        assert!(l(&th("loaf", 3, Some(6))).contains("three loaves for six coins"));
        assert!(l(&th("knife", 2, Some(1))).contains("two knives for one coin"));
        assert!(l(&th("bread", 3, Some(0))).contains("three portions of bread for nothing"));
        assert!(l(&th("loaf of bread", 1, Some(2))).contains("one loaf of bread for two coins"));
        assert!(l(&th("loaf of bread", 2, None)).contains("two loaves of bread"));
        assert!(l(&th("cut of meat", 2, None)).contains("two cuts of meat"));
        let free = l(&th("loaf", 2, None));
        assert!(free.contains("two loaves") && !free.contains("coin") && !free.contains("for"), "{free}");
    }
    for (a, b) in [("pair of boots", "pairs of boots"), ("berry", "berries"), ("key", "keys"), ("brush", "brushes"), ("calming draught", "calming draughts"), ("man", "men")] {
        assert_eq!(plural(a), b);
    }
}

#[test]
fn trade_lines_are_well_formed_and_shaped_by_wits() {
    let acts = [Act::Offer, Act::Request, Act::Accept, Act::Refuse, Act::Give, Act::Thank, Act::Promise, Act::Greet];
    for (act, tone, wits, count) in acts.into_iter().flat_map(|a| TONES.into_iter().flat_map(move |t| [2, 5, 9].into_iter().flat_map(move |w| [1, 3].map(move |c| (a, t, w, c))))) {
        let priced = Some(2 * count as u32);
        for seed in 0..6 {
            let s = say_trade(act, tone, &th("loaf", count, priced), &sp(wits), seed);
            assert!(s.chars().next().unwrap().is_uppercase() && s.ends_with(['.', '!', '?']), "{s}");
            assert!(s.contains(if count == 1 { "loaf" } else { "loave" }), "{s}");
            assert!(!say_trade(act, tone, &th("loaf", count, None), &sp(wits), seed).contains("coin"));
        }
    }
    let t = th("loaf", 1, Some(2));
    let lines: BTreeSet<String> = [2, 5, 9].iter().map(|&w| say_trade(Act::Offer, Tone::Plain, &t, &sp(w), 4)).collect();
    assert_eq!(lines.len(), 3);
    let mut tense = sp(9);
    tense.tension.irritability = Unit::ONE;
    assert!(say_trade(Act::Offer, Tone::Plain, &t, &tense, 1).len() < say_trade(Act::Offer, Tone::Plain, &t, &sp(9), 1).len());
    assert_eq!(say_trade(Act::Give, Tone::Warm, &t, &sp(5), 3), say_trade(Act::Give, Tone::Warm, &t, &sp(5), 3));
}

#[test]
fn samples() {
    for i in 0..18u32 {
        let c = [did(2, Some(3)), feels(PersonId(2), Feeling::Fear, PersonId(0)), deed("Aid", PersonId(1), Who::Person(PersonId(3)), Stuff::None, PlaceId(2), 3)][i as usize % 3].clone();
        let acts = [Act::Tell, Act::Gossip, Act::Praise, Act::Warn, Act::Apologise, Act::Tease];
        let f = Utterance { tone: TONES[i as usize % 4], source: Some(PersonId(4)), confidence: Unit([60000, 30000][i as usize % 2]), ..fr(acts[i as usize % 6], Some(c)) };
        let w = [2, 5, 9][i as usize / 6];
        println!("wits {w}: {}", say(&f, &sp(w), PersonId(1), 10, &N, i as u64));
    }
    let goods = [th("loaf", 1, Some(2)), th("loaf", 3, Some(6)), th("pair of boots", 2, Some(12)), th("bread", 2, None)];
    for i in 0..12usize {
        let act = [Act::Offer, Act::Request, Act::Accept, Act::Refuse, Act::Give, Act::Thank, Act::Promise][i % 7];
        println!("trade wits {}: {}", [2, 5, 9][i / 4], say_trade(act, TONES[i % 4], &goods[i % 4], &sp([2, 5, 9][i / 4]), i as u64));
    }
}

#[test]
fn the_board_names_everyone_and_ends_each_line() {
    let hunt = deed("Kill", PersonId(1), Who::Beast(beast::BOAR), Stuff::None, PlaceId(2), 9);
    let all = [
        Notice::Trouble { place: PlaceId(2), since: 7 },
        Notice::fact(&hunt),
        Notice::talk(&did(2, Some(3))),
        Notice::Quarrel { a: PersonId(4), b: PersonId(5), day: 9 },
        Notice::Price { item: "loaf of bread", place: PlaceId(3), before: 2, now: 3 },
        Notice::Stores { days: 4 },
        Notice::Hours { place: PlaceId(3), open: 9, close: 17 },
        Notice::Quiet { day: 9 },
        Notice::Folk { count: 16 },
    ];
    for (i, n) in all.iter().enumerate() {
        let line = notice(n, 10, &N, i as u64);
        println!("{line}");
        assert!(line.ends_with('.') && line.len() < 90, "{line}");
        assert!(!words(&line).iter().any(|w| w == "i" || w == "you" || w == "me"), "{line}");
    }
    assert!(notice(&all[1], 10, &N, 0).contains("Anna killed the boar at the mill"));
    assert_eq!(notice(&all[4], 10, &N, 0), "A loaf of bread costs three coins at the square, up from two.");
}

#[test]
fn a_hunt_is_praised_as_a_good_deed() {
    let hunt = deed("Kill", PersonId(1), Who::Beast(beast::BOAR), Stuff::None, PlaceId(2), 9);
    let line = say(&Utterance { tone: Tone::Plain, ..fr(Act::Praise, Some(hunt)) }, &sp(5), PersonId(1), 10, &N, 3);
    assert!(line.contains("good of you to kill the boar"), "{line}");
}

const EDDA: PersonId = PersonId(2);
const STORE: PlaceId = PlaceId(4);

#[test]
fn frames_of_every_detail_and_mode_read_as_sentences() {
    let farmer = world::kind_code("farmer");
    let attacked = Claim::event("Attack").patient(Who::Someone).at(Site::Outside).on(Moment::Lately);
    assert_eq!(plain_of(&attacked, 10, &N), "Someone was attacked outside the town, not long ago.");
    let stole = Claim::event("Steal").agent(Who::Kind(farmer)).patient(Who::Person(EDDA)).thing(Stuff::Item(1)).at(Site::At(STORE)).on(Moment::Day(9));
    assert_eq!(plain_of(&stole, 10, &N), "A farmer stole bread from Edda at the store yesterday.");
    let kill = Claim::event("Kill").agent(Who::Someone).patient(Who::Beast(beast::BOAR));
    assert_eq!(plain_of(&kill.mode(Stance::Wants(Who::Person(EDDA))), 10, &N), "Edda wants someone to kill the boar.");
    let who = Claim::event("Attack").patient(Who::Person(EDDA)).mode(Stance::Asks(Facet::Agent));
    assert_eq!(plain_of(&who, 10, &N), "Who attacked Edda?");
    assert_eq!(plain_of(&stole.mode(Stance::Not), 10, &N), "A farmer did not steal bread from Edda at the store yesterday.");
    assert_eq!(plain_of(&stole.mode(Stance::AsksIf), 10, &N), "Did a farmer steal bread from Edda at the store yesterday?");
    assert_eq!(plain_of(&stole.mode(Stance::Asks(Facet::Thing)), 10, &N), "What did a farmer steal from Edda at the store yesterday?");
    assert_eq!(plain_of(&stole.mode(Stance::Asks(Facet::Place)), 10, &N), "Where did a farmer steal bread from Edda yesterday?");
    assert_eq!(plain_of(&stole.mode(Stance::Maybe), 10, &N), "Perhaps a farmer stole bread from Edda at the store yesterday.");
    let fear = feels(EDDA, Feeling::Fear, PersonId(0));
    assert_eq!(plain_of(&fear.mode(Stance::Asks(Facet::Thing)), 10, &N), "How does Edda feel about Tom?");
    assert_eq!(plain_of(&fear.mode(Stance::Not), 10, &N), "Edda does not fear Tom.");
    let ruin = know::claim::build::incident(world::social::incident::BOAR, PlaceId(2), 10);
    assert_eq!(plain_of(&ruin, 10, &N), "The boar ruined the fields at the mill today.");
    assert_eq!(plain_of(&know::claim::build::incident(world::social::incident::THEFT, STORE, 8), 10, &N), "Someone stole something at the store two days ago.");
}

#[test]
fn every_verb_in_every_mode_at_every_detail_is_well_formed() {
    let modes = [Stance::Fact, Stance::Not, Stance::Maybe, Stance::Wants(Who::Person(EDDA)), Stance::AsksIf, Stance::Asks(Facet::Agent), Stance::Asks(Facet::Patient), Stance::Asks(Facet::Thing), Stance::Asks(Facet::Place), Stance::Asks(Facet::Time)];
    let mut seen = BTreeSet::new();
    for verb in world::Gist::VERBS {
        let mut f = Claim::event(verb).agent(Who::Person(PersonId(0))).at(Site::At(STORE)).on(Moment::Day(7));
        if world::takes(verb, Facet::Patient) {
            f = f.patient(Who::Person(PersonId(3)));
        }
        if world::takes(verb, Facet::Thing) {
            f = f.thing(if verb == "Feel" { Stuff::Feeling(1) } else { Stuff::Item(0) });
        }
        for steps in 0..12u32 {
            let order = [Facet::Time, Facet::Agent, Facet::Place, Facet::Patient, Facet::Thing];
            let blurred = (0..steps).fold(f.clone(), |g, k| g.blur(order[k as usize % 5], &|_| 9, 10));
            for mode in modes {
                if let Stance::Asks(r) = mode {
                    if !world::takes(verb, r) {
                        continue;
                    }
                }
                let line = plain_of(&blurred.mode(mode), 10, &N);
                assert!(line.chars().next().unwrap().is_uppercase(), "{line}");
                let mark = if matches!(mode, Stance::Asks(_) | Stance::AsksIf) { '?' } else { '.' };
                assert!(line.ends_with(mark) && !line.contains("  ") && !line.contains(" ,"), "{line}");
                for w in ["unknown", "None", "kind", "place 4"] {
                    assert!(!line.contains(w), "{line}");
                }
                seen.insert(line);
            }
        }
    }
    assert!(seen.len() > 1500, "{}", seen.len());
}

#[test]
fn the_speaker_still_shapes_the_words_of_a_frame() {
    let f = Claim::event("Attack").agent(Who::Beast(beast::BOAR)).patient(Who::Person(EDDA)).at(Site::Near(PlaceId(2))).on(Moment::Lately);
    let lines: BTreeSet<String> = [2, 5, 9].iter().flat_map(|&w| (0..6).map(move |s| (w, s))).map(|(w, s)| say(&fr(Act::Tell, Some(f.clone())), &sp(w), PersonId(1), 10, &N, s)).collect();
    assert!(lines.len() >= 6, "{lines:?}");
    assert!(lines.iter().all(|l| l.contains("Edda") && l.contains("boar")), "{lines:?}");
    assert!(lines.iter().any(|l| l.contains("assaulted")) && lines.iter().any(|l| l.contains("attacked")), "{lines:?}");
    let q = say(&fr(Act::Ask, Some(f.mode(Stance::Asks(Facet::Agent)))), &sp(5), PersonId(1), 10, &N, 1);
    assert_eq!(q, "Who attacked Edda near the mill, not long ago?");
}

#[test]
fn frame_samples() {
    let farmer = world::kind_code("farmer");
    let samples = [
        Claim::event("Flee").agent(Who::Person(EDDA)).patient(Who::Beast(beast::BOAR)).at(Site::Wild(2)),
        Claim::event("Owe").agent(Who::Person(PersonId(3))).patient(Who::Person(EDDA)).thing(Stuff::Coins(5)),
        Claim::event("Need").agent(Who::Town).thing(Stuff::Help),
        Claim::event("Give").agent(Who::Person(PersonId(0))).patient(Who::Town).thing(Stuff::Item(1)).on(Moment::Day(9)),
        Claim::event("Lie").agent(Who::Kind(farmer)).patient(Who::Person(PersonId(1))).on(Moment::About(5)),
        Claim::event("Live").agent(Who::Person(EDDA)).at(Site::At(PlaceId(1))),
        Claim::event("Quarrel").agent(Who::Someone).patient(Who::Someone).at(Site::At(PlaceId(0))).on(Moment::Day(9)),
    ];
    for f in samples {
        for mode in [Stance::Fact, Stance::Not, Stance::AsksIf, Stance::Asks(Facet::Agent)] {
            println!("{}", plain_of(&f.mode(mode), 10, &N));
        }
    }
}

#[test]
fn a_keeper_puts_work_with_its_pay() {
    for seed in 0..9 {
        for wits in [2, 5, 9] {
            let w = Work { wants: Some(th("sack of flour", 3, None)), place: Some("the mill"), pay: Some(12), heard_of: None };
            let s = say_work(&w, Tone::Plain, &sp(wits), seed);
            assert!(s.to_lowercase().contains("three sacks of flour") && s.contains("the mill") && s.contains("twelve coins"), "{s}");
            assert_eq!(s, say_work(&w, Tone::Plain, &sp(wits), seed), "the same seed says the same line");
            let free = say_work(&Work { pay: None, ..w }, Tone::Plain, &sp(wits), seed);
            assert!(free.contains("three sacks of flour") && !free.contains("coin"), "{free}");
        }
    }
    let lines: BTreeSet<String> = (0..9).map(|seed| say_work(&Work { wants: Some(th("sack of flour", 3, None)), place: Some("the mill"), pay: Some(12), heard_of: None }, Tone::Plain, &sp(5), seed)).collect();
    assert!(lines.len() >= 2, "the seed varies the wording: {lines:?}");
}

#[test]
fn a_third_party_names_the_issuer_but_not_the_pay() {
    for seed in 0..9 {
        for wits in [2, 5, 9] {
            // The pay is held in the frame, and still not said: the one who only heard of the work knows no terms.
            let w = Work { wants: None, place: Some("the mill"), pay: Some(12), heard_of: Some("Edwin") };
            let s = say_work(&w, Tone::Plain, &sp(wits), seed);
            assert!(s.contains("Edwin") && s.contains("the mill") && s.contains("pay"), "{s}");
            assert!(!s.contains("coin") && !s.contains("12") && !s.contains("twelve"), "{s}");
        }
    }
}

#[test]
fn a_keeper_who_wants_more_counters_in_one_line() {
    let loaves = th("loaf", 2, None);
    for seed in 0..9 {
        for wits in [2, 5, 9] {
            for tone in [Tone::Plain, Tone::Warm] {
                let s = say_counter(20, Some(&loaves), tone, &sp(wits), seed);
                assert!(s.contains("20 coins") && s.contains("we have a deal"), "{s}");
                assert_eq!(s.matches(['.', '!', '?']).count(), 1, "one line: {s}");
                assert_eq!(s, say_counter(20, Some(&loaves), tone, &sp(wits), seed), "the same seed says the same line");
            }
        }
    }
    let lines: BTreeSet<String> = (0..9).map(|seed| say_counter(20, Some(&loaves), Tone::Plain, &sp(5), seed)).collect();
    assert!(lines.len() >= 2, "the seed varies the wording: {lines:?}");
}
