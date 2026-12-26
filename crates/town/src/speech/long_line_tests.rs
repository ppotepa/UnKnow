//! A line the port refused for its length never comes back as a question about work (card D41).
//! The fallback `frames_q::from_text` reads the first words of the raw text, so "Who bakes here" followed by
//! more words than the chart reads must not be answered, acted on or learnt from as "Who bakes here?" is.

use crate::test_tongue::tongue;
use super::*;
use crate::{Board, Ctx, Life};
use engage::LineRead;
use kernel::Unit;
use overmind::Persona;
use world::{Params, PlaceKind, Sheet, Skill, Temperament};

struct Scene {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
    host: PersonId,
    visitor: PersonId,
}

impl Scene {
    /// An inn with its host at work and a visitor beside them; `worldgraph` decides whether the frames are asked.
    fn new(worldgraph: bool) -> Scene {
        let h = Unit::HALF;
        let persona = Persona {
            sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
            temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
        };
        let world = genesis::generate(&Params { seed: 7, size: 44, people: 16, ..Params::default() });
        let board = Board::on_square(&world);
        let jobs: Vec<kernel::PlaceId> = world.people.iter().map(|p| p.work).collect();
        let inn = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("an inn").id;
        let host = crate::living::seller_of(&world, &jobs, inn).expect("a host");
        let visitor = PersonId(world.people.len() as u32);
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona, sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        for _ in 0..(24 * 60) {
            if sim.bodies()[host.index()].inside() == Some(inn) {
                break;
            }
            sim.advance(60);
        }
        assert_eq!(sim.bodies()[host.index()].inside(), Some(inn), "the host reaches the inn");
        life.set_speech_mode(SpeechMode::Organic);
        life.set_organic(crate::features::Organic { grammar: true, intent: true, learning: true, worldgraph, ..Default::default() });
        let at = resident_stands(&sim)[host.index()];
        life.set_visitors(vec![Stand { who: visitor, ..at }], 50);
        Scene { sim, soc, board, life, host, visitor }
    }

    fn say(&mut self, text: &str) {
        let id = self.life.chat.fresh_id();
        let from = self.life.chat().visitors()[0];
        let u = Utter { id, speaker: self.visitor, from, text: text.to_string(), volume: Volume::Say, to: Some(self.host) };
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        self.life.say(u, &mut cx);
    }

    fn wait(&mut self, seconds: u32) -> Vec<Spoken> {
        let mut out = Vec::new();
        for _ in 0..seconds {
            self.sim.advance(1);
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.tick(&mut cx);
            out.extend(self.life.take_speech().into_iter().map(|s| s.0));
        }
        out
    }

    /// The question about work the host holds for the visitor's line, if any.
    fn work_pending(&self) -> usize {
        self.life.chat.pending.iter().filter(|p| p.me == self.host && p.work.is_some()).count()
    }

    /// What the host has learnt or guessed from the line: nothing, for a line that was never read.
    fn learnt(&self) -> usize {
        let guesses = self.life.chat.convs.iter().filter(|c| c.guess.is_some()).count();
        guesses + self.life.chat.repertoires.get(&self.host.0).map_or(0, |r| r.learned_rules().len())
    }
}

/// "Who bakes here" and `n` times "bread", then the question mark: `n + 3` content words.
fn who_bakes(n: usize) -> String {
    format!("Who bakes here{}?", " bread".repeat(n))
}

fn read_of(f: &Scene, text: &str) -> LineRead {
    let cx = lingua::speech_plan::LanguageContext::everything();
    let facts = tongue().listener_facts(&cx);
    LineRead::of(&f.life.chat.language.read_for_listener(text, &lingua::mcl::Context::default(), &facts.view()).turns)
}

#[test]
fn the_port_refusal_for_length_is_told_from_a_line_it_did_not_understand() {
    let f = Scene::new(true);
    // 24 content words are read; the 25th is past the limit and the whole line is refused.
    assert_ne!(read_of(&f, &who_bakes(21)), LineRead::OverLimit, "24 words are within the limit");
    assert_eq!(read_of(&f, &who_bakes(22)), LineRead::OverLimit, "25 words are over it");
    assert!(read_of(&f, &who_bakes(21)).allows_raw_frame());
    assert!(!read_of(&f, &who_bakes(22)).allows_raw_frame());
    // A short question and a line nobody reads are no length refusal.
    for line in ["Who bakes here?", "Who flibbers here?", "Hello there."] {
        assert_ne!(read_of(&f, line), LineRead::OverLimit, "{line}");
        assert!(read_of(&f, line).allows_raw_frame(), "{line}");
    }
}

/// Fails on the old code: `from_text` matched the first words of the 25-word line and the host held a question about work.
#[test]
fn a_refused_long_line_holds_no_question_about_work() {
    let mut f = Scene::new(true);
    f.say(&who_bakes(22));
    assert_eq!(f.work_pending(), 0, "the first words of a refused line are no question");
    let spoken = f.wait(20);
    assert_eq!(f.learnt(), 0, "nothing is learnt from a line that was never read");
    assert!(spoken.iter().all(|s| s.plan.utt.act != Act::Assert), "no statement of who bakes: {:?}", spoken.iter().map(|s| &s.utter.text).collect::<Vec<_>>());
}

#[test]
fn the_short_question_about_work_is_still_answered() {
    let mut f = Scene::new(true);
    f.say("Who bakes here?");
    let spoken = f.wait(20);
    assert!(!spoken.is_empty(), "the host answers a question about work");
    assert_eq!(f.learnt(), 0);
}

#[test]
fn without_the_world_graph_neither_line_holds_a_question_about_work() {
    for line in ["Who bakes here?".to_string(), who_bakes(22)] {
        let mut f = Scene::new(false);
        f.say(&line);
        assert_eq!(f.work_pending(), 0, "{line}");
        f.wait(20);
        assert_eq!(f.learnt(), 0, "{line}");
    }
}

/// "Sell me bread", then `n` times " bread": an order at the start, padded past the words the chart reads.
fn padded_order(n: usize) -> String {
    format!("Sell me bread{}.", " bread".repeat(n))
}

/// F221: an actionable start does not save a line the port refused whole for its length. Fails on a reader that clips
/// the line to its first words: the host would hold a pending order, and the ledger or the deed trace would move.
#[test]
fn a_refused_long_order_with_an_actionable_start_is_no_order_at_all() {
    // Control: the unpadded order is read, so the host reacts to it (speech or a deed). Without this the refused arm below could
    // pass on a reader that never acts on any order in this scene.
    {
        let mut c = Scene::new(true);
        c.say(&padded_order(0));
        let said = c.wait(30);
        let trace = c.life.take_deed_trace();
        assert!(!said.is_empty() || !trace.is_empty(), "the unpadded order draws a reply or a deed");
    }
    let mut f = Scene::new(true);
    let first_over = (0..60).find(|&n| read_of(&f, &padded_order(n)) == LineRead::OverLimit).expect("some padding goes over the limit");
    assert!(first_over > 0, "the bare order is within the limit");
    assert_ne!(read_of(&f, &padded_order(first_over - 1)), LineRead::OverLimit, "one word less is read");
    f.say(&padded_order(first_over));
    for p in f.life.chat.pending.iter().filter(|p| p.me == f.host) {
        assert!(p.heard.readings.is_empty() && p.heard.sentences.is_empty(), "no reading of any clause is kept for the refused line");
        assert!(!p.understood && p.work.is_none());
    }
    f.wait(30);
    assert_eq!(f.life.chat.counters().sales, 0, "nothing is sold on the words of a refused line");
    assert!(f.life.take_deed_trace().iter().all(|d| d.outcome != types::DeedOutcome::Applied), "no deed is applied");
}

/// What a script of two lines made of it: the words said back and the counters (never a lab record).
fn script(lab: bool) -> (Vec<String>, records::Counters, u64, u64) {
    let mut f = Scene::new(true);
    f.life.set_lab(lab);
    let mut said = Vec::new();
    for line in ["Hello.", "Who bakes here?", "Bread."] {
        f.say(line);
        said.extend(f.wait(20).into_iter().map(|s| s.utter.text));
    }
    (said, f.life.chat.counters(), f.life.hash(), f.sim.now().0)
}

/// The traces of the lab (`ReadTrace`, `BindTrace`, the stages of a reply) only read: with the lab on or off the same
/// lines give the same words and the same counts.
#[test]
fn interpret_trace_parity() {
    let (off, counts_off, hash_off, now_off) = script(false);
    let (on, counts_on, hash_on, now_on) = script(true);
    assert!(!off.is_empty(), "the host says something, so the comparison is not empty");
    assert_eq!(off, on);
    assert_eq!(counts_off, counts_on);
    assert_eq!(hash_off, hash_on);
    assert_eq!(now_off, now_on);
}

/// The verdict of `bind_fragment` is kept for each line, and it agrees with what happened to the open question.
#[test]
fn the_lab_keeps_why_a_bare_answer_did_or_did_not_complete_the_question() {
    let mut f = Scene::new(true);
    f.life.set_lab(true);
    f.say("Hello.");
    f.wait(20);
    let question = lingua::mcl::Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En asked",
    ).expect("a valid question");
    let open = expect::Open::of(&question, f.sim.now(), f.host, f.visitor).expect("a question for one role");
    let ci = f.life.chat.conv_of(f.host, f.visitor).expect("a talk after the greeting");
    f.life.chat.convs[ci].opens.push(open);
    f.say("Bread.");
    f.wait(20);
    let ci = f.life.chat.conv_of(f.host, f.visitor).expect("still talking");
    let last = f.life.chat.lab.as_ref().expect("the lab is on").binds.iter().rev().find(|b| b.listener == f.host).copied()
        .expect("the reply to the bare answer left a verdict");
    assert_eq!(last.speaker, f.visitor);
    assert_eq!(last.why, repair::BindWhy::Bound, "the bare answer fits the one open question");
    assert!(f.life.chat.convs[ci].opens.is_empty(), "the bound answer completes the question");
}
