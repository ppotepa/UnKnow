//! Questions about the one asked, answered from what the world models of them (masterplan 4S4; docs/lingua.md
//! 13.6): their trade, where they live, sleep and work, and whether they have children. The world models a
//! person's name, trade, age, home, workplace, daily routine, temperament and tension; it does not model kin,
//! how long they have lived in the town, or what they like, so those are never invented: a question of kin
//! is refused ("I won't say.": the realizer has no "I would rather not say.", and a bare refusal reads "No.").
//!
//! Gaps, for the language lane: the reader gives no reading for "What are you doing?" or "What do you like?"
//! (the verbs are unsupported), and has no word for "family" or "long" ("Do you have a family?" and "How long
//! have you lived here?" are asked about as unknown words), so those lines are not answered here. "How are you?"
//! is answered by `reply.rs` (`how_i_am`), from hunger, tension and the hour.
use kernel::PersonId;
use lingua::english::{Act, Arg, Certainty, Concept, Content, Det, Register, SpeechPlan, Utterance, Wh};

use crate::speech::Ground;

/// The one asked and the register of the answer.
pub struct Ask<'a> {
    pub me: PersonId,
    pub reg: Register,
    pub g: &'a Ground<'a>,
}

/// What a question wants to know of the one asked.
enum Want {
    /// "What do you do?": the trade, or the workplace when the trade has no word.
    Trade,
    /// "Where do you live?", "Where is your home?": the home.
    Home,
    /// "Where do you sleep?": the home, where one sleeps.
    Sleep,
    /// "Where do you work?": the workplace.
    Workplace,
    /// "Do you have a child?": kin, which the world does not model.
    Kin,
}

fn want(act: Act, c: &Content) -> Option<Want> {
    match (act, c.pred) {
        (Act::AskWh(Wh::What), Concept::Do) if c.agent == Arg::Addressee && c.thing == Arg::Asked => Some(Want::Trade),
        (Act::AskWh(Wh::Where), Concept::Live) if c.agent == Arg::Addressee && c.place == Arg::Asked => Some(Want::Home),
        (Act::AskWh(Wh::Where), Concept::Be)
            if c.place == Arg::Asked && c.owner == Arg::Addressee && matches!(c.agent, Arg::Thing { concept: Concept::Home, .. }) =>
        {
            Some(Want::Home)
        }
        (Act::AskWh(Wh::Where), Concept::Sleep) if c.agent == Arg::Addressee && c.place == Arg::Asked => Some(Want::Sleep),
        (Act::AskWh(Wh::Where), Concept::WorkV) if c.agent == Arg::Addressee && c.place == Arg::Asked => Some(Want::Workplace),
        (Act::AskIf, Concept::Have) if c.agent == Arg::Addressee && matches!(c.patient, Arg::Thing { concept: Concept::Child, .. }) => {
            Some(Want::Kin)
        }
        _ => None,
    }
}

/// Whether the line is a question of this file's.
pub fn asks(act: Act, c: Option<&Content>) -> bool {
    c.is_some_and(|c| want(act, c).is_some())
}

/// The concept of a person's trade, when the language has a word for it (as in `people.rs`).
fn trade_concept(trade: &str) -> Option<Concept> {
    Some(match trade {
        "baker" => Concept::Baker,
        "smith" => Concept::Smith,
        "farmer" => Concept::Farmer,
        "carpenter" => Concept::Builder,
        "warden" => Concept::Guard,
        "stallkeeper" => Concept::Trader,
        "cook" => Concept::Cook,
        _ => return None,
    })
}

fn plan(act: Act, content: Option<Content>, certainty: Certainty, reg: Register) -> SpeechPlan {
    SpeechPlan { utt: Utterance { act, content, cue: None }, certainty, register: reg, emoji: false }
}

fn assert(content: Content, reg: Register) -> SpeechPlan {
    plan(Act::Assert, Some(content), Certainty::Sure, reg)
}

/// "I live at X.", "I sleep at X.", "I work at X.": the predicate, with the place of the one asked.
fn at(a: &Ask, pred: Concept, place: Arg) -> SpeechPlan {
    let mut k = Content::new(pred);
    k.agent = Arg::Speaker;
    k.place = place;
    assert(k, a.reg)
}

/// "I am a builder.": the trade of the one asked, or else where they work.
fn trade(a: &Ask) -> SpeechPlan {
    let world = a.g.sim.world();
    let p = &world.people[a.me.index()];
    match trade_concept(&p.trade) {
        Some(c) => {
            let mut k = Content::new(Concept::Be);
            k.agent = Arg::Speaker;
            k.thing = Arg::Thing { concept: c, det: Det::A, referent: None };
            assert(k, a.reg)
        }
        None => at(a, Concept::WorkV, Arg::Name(world.place(p.work).name.clone())),
    }
}

/// "I won't say.": kin is not in the world, so it is not told.
fn refuse_kin(_a: &Ask) -> SpeechPlan {
    let mut say = Content::new(Concept::Say);
    say.agent = Arg::Speaker;
    plan(Act::Refuse, Some(say), Certainty::Sure, Register::Polite)
}

/// The plan of the answer to a question of this file's (`asks`), or none when it is not one.
pub fn reply(a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    Some(match want(act, c)? {
        Want::Trade => trade(a),
        Want::Home => at(a, Concept::Live, Arg::Name(world.place(p.home).name.clone())),
        Want::Sleep => at(a, Concept::Sleep, Arg::Name(world.place(p.home).name.clone())),
        Want::Workplace => at(a, Concept::WorkV, Arg::Name(world.place(p.work).name.clone())),
        Want::Kin => refuse_kin(a),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Projects;
    use crate::speech::resident_stands;
    use kernel::Unit;
    use lingua::english::{Engine, LanguageContext, LanguageEngine};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use world::{Params, Pos, Sheet, Skill, Temperament};

    struct Town {
        sim: Sim,
        soc: Society,
        projects: Projects,
        stands: Vec<Stand>,
    }

    fn town() -> Town {
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let sim = Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = resident_stands(&sim);
        stands.push(Stand { who: PersonId(sim.world().people.len() as u32), place: None, tile: Pos::new(0, 0) });
        Town { sim, soc, projects: Projects::new(), stands }
    }

    impl Town {
        /// What `me` says when `line` is said to them: the answer of this file, or "(not a question of this file)".
        fn ask(&self, me: PersonId, line: &str) -> String {
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None };
            let analysis = Engine.analyze(line, &LanguageContext::everything());
            let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
            let a = Ask { me, reg: Register::Plain, g: &g };
            match r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c)) {
                Some(p) => Engine.realize(&p, &LanguageContext::everything()).text,
                None => "(not a question of this file)".to_string(),
            }
        }

        fn is_question(&self, line: &str) -> bool {
            let analysis = Engine.analyze(line, &LanguageContext::everything());
            analysis.readings.first().and_then(|r| r.utt.content.as_ref().map(|c| asks(r.utt.act, Some(c)))).unwrap_or(false)
        }
    }

    /// The residents of seed 1 whose trade has a word in the language, with the word the answer uses.
    fn with_trade(t: &Town) -> Vec<(PersonId, &'static str)> {
        t.sim
            .world()
            .people
            .iter()
            .filter_map(|p| {
                let word = match p.trade.as_str() {
                    "carpenter" => "builder",
                    "smith" => "smith",
                    "farmer" => "farmer",
                    "warden" => "guard",
                    "stallkeeper" => "trader",
                    "cook" => "cook",
                    "baker" => "baker",
                    _ => return None,
                };
                Some((p.id, word))
            })
            .collect()
    }

    #[test]
    fn what_do_you_do_is_the_trade_when_the_language_has_it() {
        let t = town();
        let known = with_trade(&t);
        assert!(!known.is_empty(), "seed 1 has a trade with a word");
        for (who, word) in known {
            let said = t.ask(who, "What do you do?");
            let article = if word.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
            assert_eq!(said, format!("I am {article} {word}."), "{:?}", t.sim.world().people[who.index()].trade);
        }
    }

    #[test]
    fn what_do_you_do_is_the_workplace_when_the_trade_has_no_word() {
        let t = town();
        let host = t.sim.world().people.iter().find(|p| trade_concept(&p.trade).is_none()).expect("a trade without a word");
        let work = t.sim.world().place(host.work).name.clone();
        assert_eq!(t.ask(host.id, "What do you do?"), format!("I work at {work}."), "trade {}", host.trade);
    }

    #[test]
    fn where_do_you_live_is_the_home() {
        let t = town();
        let p = &t.sim.world().people[0];
        let home = t.sim.world().place(p.home).name.clone();
        assert_eq!(t.ask(p.id, "Where do you live?"), format!("I live at {home}."));
        assert_eq!(t.ask(p.id, "Where is your home?"), format!("I live at {home}."));
        assert_eq!(t.ask(p.id, "Where do you sleep?"), format!("I sleep at {home}."));
    }

    #[test]
    fn where_do_you_work_is_the_workplace() {
        let t = town();
        let p = &t.sim.world().people[1];
        let work = t.sim.world().place(p.work).name.clone();
        assert_eq!(t.ask(p.id, "Where do you work?"), format!("I work at {work}."));
    }

    #[test]
    fn kin_is_not_invented() {
        let t = town();
        let p = &t.sim.world().people[0];
        let said = t.ask(p.id, "Do you have a child?");
        assert_eq!(said, "I won't say.");
        assert!(!said.contains("child") && !said.contains("son") && !said.contains("daughter"), "{said}");
    }

    #[test]
    fn the_name_and_the_unread_are_not_this_files() {
        let t = town();
        let p = &t.sim.world().people[0];
        // "What is your name?" is answered by `reply.rs`; a line the reader has no reading of is no question of this file.
        assert_eq!(t.ask(p.id, "What is your name?"), "(not a question of this file)");
        assert!(!t.is_question("What are you doing?"));
        assert!(!t.is_question("How long have you lived here?"));
        // 5L3: the roles of these lines are read, and the concept each lacks is named; the answers wait for it.
        for (line, lacks) in [
            ("What are you doing?", "progressive"),
            ("What do you like?", "like"),
            ("Do you have a family?", "family"),
            ("How long have you lived here?", "duration"),
        ] {
            let r = lingua::english::roles::assign(line).unwrap_or_else(|| panic!("no roles of {line}"));
            let why = lingua::english::read::gap(&r, &LanguageContext::everything()).unwrap_or_else(|| panic!("no gap named for {line}"));
            assert!(why.contains(lacks), "{line}: {why}");
        }
    }

    /// Two residents of seed 1 are asked about themselves: the lines are printed for the record.
    #[test]
    fn two_villagers_are_asked_about_themselves() {
        let t = town();
        for i in [0usize, 2] {
            let p = &t.sim.world().people[i];
            let lines = ["What do you do?", "Where do you live?", "Where do you work?", "Do you have a child?"];
            for line in lines {
                println!("{} ({}): {line} -> {}", p.name, p.trade, t.ask(p.id, line));
            }
        }
    }
}
