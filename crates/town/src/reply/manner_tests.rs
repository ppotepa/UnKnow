use crate::test_tongue::tongue;
use super::*;
use lingua::mcl::Operation;

fn say(act: Act, k: Content) -> SpeechPlan {
    lingua::say::Say::of_content(act, &k).plan()
}

fn bread(pred: Concept) -> Content {
    let mut c = Content::new(pred);
    c.agent = Arg::Speaker;
    c.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
    c
}

fn ready() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Thing { concept: Concept::Bread, det: Det::The, referent: None };
    c.quality = Some(lingua::marks::Quality::Ready);
    c
}

fn plans() -> Vec<SpeechPlan> {
    vec![say(Act::Assert, bread(Concept::Need)), say(Act::Assert, ready())]
}

const RATTLED: Mood = Mood { anxiety: 85, fear: 70, ..Mood::CALM };
const LOW: Mood = Mood { sadness: 70, ..Mood::CALM };

#[test]
fn a_calm_speaker_is_whole_and_says_what_was_said_before() {
    let m = Mood::CALM.manner(Register::Plain);
    assert_eq!((m.brevity, m.broken, m.cut_off), (0, false, false));
    for p in plans() {
        assert_eq!(Said::of(p, None).in_manner(m).mannered(&|_| None), None, "a whole manner leaves the text to the realizer");
    }
}

#[test]
fn the_same_answer_from_a_calm_and_a_rattled_person_differs_in_manner_only() {
    for p in plans() {
        let calm = Said::of(p.clone(), Some(1)).in_manner(Mood::CALM.manner(p.register));
        let rattled = Said::of(p.clone(), Some(1)).in_manner(RATTLED.manner(p.register));
        let (Operation::Say { message: a, to: ta, delay: da, manner: ma }, Operation::Say { message: b, to: tb, delay: db, manner: mb }) = (&calm.op, &rattled.op) else { panic!() };
        // The content is the same bytes; only the manner differs.
        assert_eq!(a.to_bytes(), b.to_bytes());
        assert_eq!((ta, da, &calm.plan, &calm.lost), (tb, db, &rattled.plan, &rattled.lost));
        assert_ne!(ma, mb);
        assert_eq!(ma.register, mb.register);
        // The wording differs, and it is the whole line in the rattled form: broken restarts.
        let whole = tongue().say_manner(
            a,
            &lingua::voice::Who { speaker: &lingua::mcl::Ent::Speaker, addressee: &lingua::mcl::Ent::Addressee, sex: &|_| None, name: &lingua::voice::nobody },
            lingua::voice::Style { contract: true },
            *ma,
        )
        .unwrap();
        let broken = rattled.mannered(&|_| None).expect("a rattled speaker has a mannered text");
        assert_ne!(whole, broken);
        assert!(broken.contains(" - "), "{broken}");
        // It says the same: dropping the stammered first word leaves the whole line (the reader
        // does not read a restart yet, 5L10, so the words are compared, not the reading).
        let (_, rest) = broken.split_once(" - ").unwrap();
        assert_eq!(rest.to_lowercase(), whole.to_lowercase(), "{whole} / {broken}");
    }
}

#[test]
fn brevity_and_breaking_follow_the_feelings() {
    let m = |mood: Mood| mood.manner(Register::Plain);
    assert_eq!((m(LOW).brevity, m(LOW).broken), (1, false));
    assert_eq!((m(RATTLED).brevity, m(RATTLED).broken), (2, true));
    assert_eq!((m(Mood { hungry: true, ..Mood::CALM }).brevity, m(Mood::CALM).brevity), (1, 0));
    assert!(m(Mood { fear: 60, anxiety: 60, ..Mood::CALM }).broken);
    assert!(!m(Mood { fear: 60, ..Mood::CALM }).broken);
    let all = Mood { anxiety: 59, fear: 100, anger: 100, sadness: 100, shame: 100, hungry: true, ..Mood::CALM };
    assert_eq!(m(all).brevity, 3);
    let short_lines: Vec<String> = plans().into_iter().filter_map(|p| Said::of(p, None).in_manner(m(LOW)).mannered(&|_| None)).collect();
    assert_eq!(short_lines.len(), 2);
}

#[test]
fn character_leans_the_bar() {
    let edge = Mood { anger: 55, ..Mood::CALM };
    assert_eq!(edge.manner(Register::Plain).brevity, 0);
    assert_eq!(Mood { patience: 20, ..edge }.manner(Register::Plain).brevity, 1, "the short-tempered are short sooner");
    let sad = Mood { sadness: 65, ..Mood::CALM };
    assert_eq!(sad.manner(Register::Plain).brevity, 1);
    assert_eq!(Mood { gossip: 80, ..sad }.manner(Register::Plain).brevity, 0, "the talkative say the whole of it");
}

#[test]
fn a_woman_is_she_and_a_man_is_he() {
    use lingua::mcl::{Ent, Node};
    let world = genesis::generate(&world::Params { seed: 1, ..world::Params::default() });
    for (sex, pronoun) in [(world::Sex::Woman, "she"), (world::Sex::Man, "he")] {
        let who = world.people.iter().find(|p| p.sex == sex).expect("both sexes live here").id.0;
        let mut said = Said::of(say(Act::Assert, bread(Concept::Need)), None).in_manner(RATTLED.manner(Register::Plain));
        let Operation::Say { message, .. } = &mut said.op else { panic!("a line") };
        for node in &mut message.nodes {
            if *node == Node::En(Ent::Speaker) {
                *node = Node::En(Ent::Person(who));
            }
        }
        let text = said.mannered(&crate::answer::sex_of(&world)).expect("a rattled speaker has a mannered text").to_lowercase();
        assert!(text.split(|c: char| !c.is_alphabetic()).any(|w| w == pronoun), "{sex:?}: {text}");
    }
}
