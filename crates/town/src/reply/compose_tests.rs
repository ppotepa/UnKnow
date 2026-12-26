use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::{say_once, told_whether};
use crate::basis::Basis;
use crate::reply::Turn;

fn like(c: Concept) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(c)).plan()
}

#[test]
fn the_same_part_is_not_said_twice() {
    let mut turn = Turn::of(vec![like(Concept::Bread), like(Concept::Bread)], 1, None, 0);
    say_once(&mut turn, None, false);
    assert_eq!(turn.parts.len(), 1);
    assert_eq!(turn.main, 0);
}

#[test]
fn the_last_reply_is_left_out_only_when_something_else_is_said() {
    let last = like(Concept::Bread);
    let mut turn = Turn::of(vec![like(Concept::Bread), like(Concept::Fish)], 0, None, 0);
    say_once(&mut turn, Some(&last), false);
    assert_eq!(turn.parts.len(), 1);
    assert_eq!(turn.plan(), &like(Concept::Fish));
    let of_wheat = |c: Concept| Say::new(Act::Assert, c).agent(Np::Speaker).thing(Np::Bare(Concept::Wheat)).plan();
    let mut same = Turn::of(vec![of_wheat(Concept::Have), of_wheat(Concept::Make)], 0, None, 0);
    say_once(&mut same, Some(&of_wheat(Concept::Have)), false);
    assert_eq!(same.plan(), &of_wheat(Concept::Have));
    let mut alone = Turn::of(vec![like(Concept::Bread)], 0, None, 0);
    say_once(&mut alone, Some(&last), false);
    assert_eq!(alone.parts.len(), 1);
}

#[test]
fn a_greeting_returned_is_not_dropped_as_said_already() {
    let hello = Say::bare(Act::Greet).plan();
    let turn = || Turn::of(vec![hello.clone(), like(Concept::Bread)], 1, None, 0);
    let mut returned = turn();
    say_once(&mut returned, Some(&hello), true);
    assert_eq!(returned.parts.len(), 2);
    let mut unasked = turn();
    say_once(&mut unasked, Some(&hello), false);
    assert_eq!(unasked.parts.len(), 1);
}

#[test]
fn what_was_told_answers_whether_it_happened() {
    use lingua::mcl::Message;
    let asked = |act: &str| Message::parse(&format!("mcl1 {act} sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Give agent:n1 t:past | n1 En name:0 | names Jola")).unwrap();
    let told = Basis::Told(kernel::PersonId(1));
    assert!(told_whether(&asked("AskIf"), told));
    assert!(!told_whether(&asked("AskWh"), told));
    assert!(!told_whether(&asked("AskIf"), Basis::SelfModel));
}

#[test]
fn the_same_meaning_in_another_register_is_said_once() {
    let mut curt = like(Concept::Bread);
    curt.register = lingua::marks::Register::Curt;
    let mut turn = Turn::of(vec![like(Concept::Bread), curt], 0, None, 0);
    say_once(&mut turn, None, false);
    assert_eq!(turn.parts.len(), 1);
}

#[test]
fn an_answer_that_turns_the_told_line_round_contradicts_it() {
    use lingua::mcl::Message;
    let said = |roles: &str| Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sleep agent:n1 {roles}")).unwrap();
    let told = said("t:now | n1 En addressee");
    assert!(super::contradicts(&told, &said("t:now neg | n1 En speaker")));
    assert!(!super::contradicts(&told, &said("t:now | n1 En speaker")));
    assert!(!super::contradicts(&told, &said("t:now neg | n1 En addressee")));
}

#[test]
fn the_answer_to_why_is_led_as_its_ground() {
    let why = lingua::mcl::Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sleep agent:n1 cause:n2 t:now | n1 En addressee | n2 En asked").unwrap();
    let mut turn = Turn::of(vec![like(Concept::Bread)], 0, None, 0);
    super::grounded(&mut turn, &super::Heard { message: Some(&why), appraisal: None });
    assert_eq!(turn.parts[0].link, lingua::plan::Link::Reason);
}

#[test]
fn a_part_that_names_nobody_is_no_reply() {
    use super::names_nothing;
    use lingua::mcl::Message;
    let says = |act: &str, sure: &str, nodes: &str| names_nothing(&Message::parse(&format!("mcl1 {act} sp:speaker ad:addressee c:{sure} s:None | {nodes}")).unwrap());
    for empty in [
        "n0 Ev Attack agent:n1 patient:n2 neg | n1 En unknown | n2 En unknown",
        "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Thing | n2 En D Fine",
        "n0 Ev Teach agent:n1 recipient:n2 topic:n3 t:past neg | n1 En D Person | n2 En speaker | n3 Ev Use agent:n2 theme:n4 t:now | n4 En D Bow",
        "n0 Ev Learn agent:n1 topic:n2 t:past neg | n1 En speaker | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En unknown | n4 En unknown",
        "n0 Ev Like agent:n1 theme:n2 t:now neg | n1 En speaker | n2 En D Thing q:Plural",
    ] {
        assert!(says("Assert", "Sure", empty), "{empty}");
    }
    for said in [
        "n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past neg | n1 En D Person | n2 En speaker | n3 En unknown",
        "n0 Ev Be theme:n1 quality:n2 | n1 En unknown | n2 En D Dangerous",
        "n0 Ev Aid agent:n1 recipient:n2 t:past | n1 En unknown | n2 En unknown",
        "n0 Ev Have agent:n1 theme:n2 neg | n1 En speaker | n2 En D Person q:Plural",
        "n0 Ev Say agent:n1 theme:n2 t:past neg | n1 En speaker | n2 En D Thing",
    ] {
        assert!(!says("Assert", "Sure", said), "{said}");
    }
    let blank = "n0 Ev Be theme:n1 | n1 En unknown";
    assert!(says("AskIf", "DontKnow", "n0 En unknown") == false && says("AskIf", "Sure", blank) && !says("Clarify", "Sure", blank) && !says("Exclaim", "Sure", blank));
}

#[test]
fn answer_covers_property_through_composition() {
    use kernel::{PersonId, Unit};
    use lingua::marks::{Certainty, Register};
    use lingua::mcl::Message;
    use super::{compose, Ground, Heard, Trade};

    let world = genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
    let asker = PersonId(world.people.len() as u32);
    let sim = sim::Sim::new(world);
    let h = Unit::HALF;
    let persona = overmind::Persona {
        sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
        temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
    };
    let soc = overmind::Society::from_world(sim.world(), persona, sim.now());
    let projects = crate::project::Projects::new();
    let g = Ground { sim: &sim, soc: &soc, needs: None, living: None, projects: &projects, stands: Vec::new(), quote: None, requests: &[] };
    let tr = Trade { basis: true, ladder: true, ..Trade::OLD };
    let ask = Message::parse("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 quality:n2 | n1 En addressee | n2 En D Alone").unwrap();
    let heard = Heard { message: Some(&ask), appraisal: None };
    let tongue = crate::speech::default_tongue();
    let answer = |nodes: &str, basis: Basis, tr: &Trade| {
        let m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {nodes}")).unwrap();
        let plan = tongue.plan_of(&m, Register::Plain).unwrap();
        assert_eq!(tongue.said(&plan).0, m);
        let turn = Turn::one(plan, None, 0).with_basis(basis);
        let mut ctx = know::context::Context::new(1);
        compose(turn, &heard, PersonId(0), asker, &mut ctx, &g, sim.now(), tr)
    };
    let house = "n0 Ev Live agent:n1 place:n2 | n1 En speaker | n2 En name:0 | names The Old Inn";
    let elsewhere = "n0 Ev Go agent:n1 place:n2 | n1 En speaker | n2 En name:0 | names The Old Inn";
    let busy = "n0 Ev Be theme:n1 quality:n2 | n1 En speaker | n2 En D Busy";
    let unknown = "n0 Ev Be theme:n1 quality:n2 | n1 En unknown | n2 En D Alone";
    let neighbor = "n0 Ev Be theme:n1 quality:n2 | n1 En P2 | n2 En D Alone";
    let alone = "n0 Ev Be theme:n1 quality:n2 | n1 En speaker | n2 En D Alone";
    let status = "n0 Ev Be theme:n1 quality:n2 neg | n1 En speaker | n2 En D Alone";
    for basis in [Basis::SelfModel, Basis::Told(PersonId(2))] {
        for wrong in [house, elsewhere, busy, neighbor, unknown] {
            let replaced = answer(wrong, basis, &tr);
            assert_eq!(replaced.parts[replaced.main].basis, Basis::Inferred("uncovered"), "{wrong}");
            assert_eq!(replaced.plan().certainty, Certainty::DontKnow, "{wrong}");
        }
        for right in [alone, status] {
            let kept = answer(right, basis, &tr);
            assert_eq!(kept.parts[kept.main].basis, basis);
            assert_eq!(kept.plan().certainty, Certainty::Sure);
            assert_eq!(tongue.said(kept.plan()).0.spell(), format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {right}"));
        }
    }
    let with_kin = "n0 Ev Live agent:n1 place:n2 side:n3 | n1 En speaker | n2 En unknown | n3 En D Spouse of:n4 given | n4 En speaker";
    let report = Basis::Told(PersonId(2));
    assert_eq!(answer(with_kin, report, &tr).parts[0].basis, report);
    assert_eq!(answer(elsewhere, Basis::SelfModel, &Trade::OLD).parts[0].basis, Basis::SelfModel);
}
