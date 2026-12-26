use super::*;
use crate::project::Projects;
use crate::speech::resident_stands;
use kernel::Unit;
use lingua::speech_plan::LanguageContext;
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
    let sim = Sim::new(genesis::generate(&Params { seed: 1, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Town { sim, soc, projects: Projects::new(), stands }
}

fn with<T>(t: &Town, me: PersonId, f: &dyn Fn(&Query) -> T) -> T {
    let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade { basis: true, intent: true, ..Trade::OLD };
    f(&Query { me, asker: PersonId(t.sim.world().people.len() as u32), now: t.sim.now(), g: &g, tr: &tr })
}

fn asked(text: &str) -> Message {
    Message::parse(text).expect("a message")
}

/// The sentences of the nearest, and whether they answer.
fn said(t: &Town, me: PersonId, text: &str) -> Option<(Vec<String>, bool)> {
    let near = with(t, me, &|q| near(q, &asked(text), Register::Plain, &|_| true))?;
    let texts = near.plans.iter().map(|(p, _)| crate::test_tongue::tongue().realize(p, &LanguageContext::everything()).text).collect();
    Some((texts, near.answers))
}

fn spelled(t: &Town, me: PersonId, text: &str) -> Vec<(Coverage, String)> {
    with(t, me, &|q| candidates(q, &asked(text)).into_iter().map(|c| (c.cover, c.found.message.spell())).collect())
}

/// Somebody whose own facts say what they make, and the name of the ware.
fn maker(t: &Town) -> (PersonId, String) {
    (0..t.sim.world().people.len() as u32).map(PersonId).find_map(|me| {
        let made = with(t, me, &|q| super::super::super::selfmodel::facts(me, q.asker, q.now, q.g)).into_iter().find_map(|m| {
            let (c, roles, _) = event(&m)?;
            let ware = node(&m, roles.iter().find(|(r, _)| *r == Role::Theme)?.1)?;
            match ware {
                Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) if lingua::mcl::legend::name_of(c) == "Make" => Some(lingua::mcl::legend::name_of(*concept).to_string()),
                _ => None,
            }
        })?;
        Some((me, made))
    }).expect("somebody makes something")
}

const IF: &str = "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None";
const WH: &str = "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None";

fn make(ware: &str, more: &str, nodes: &str) -> String {
    format!("{IF} | n0 Ev Make agent:n1 theme:n2 {more}t:now | n1 En addressee | n2 En D {ware}{nodes}")
}

#[test]
fn a_restriction_nothing_is_held_of_is_left_out_and_owned_up_to() {
    let t = town();
    let (me, ware) = maker(&t);
    let (plain, answers) = said(&t, me, &make(&ware, "", "")).expect("it makes it");
    assert!(answers && plain.len() == 1, "{plain:?}");
    let (narrowed, answers) = said(&t, me, &make(&ware, "beneficiary:n3 ", " | n3 En D Farmer q:Plural")).expect("the same");
    assert!(answers);
    assert_eq!(narrowed, [plain[0].clone(), "I can't say about farmers.".to_string()]);
    // what is done now is done today: there is nothing to own up to
    assert_eq!(said(&t, me, &make(&ware, "time:n3 ", " | n3 En D Today")), Some((plain, true)));
}

#[test]
fn a_part_left_out_is_no_answer_to_the_callers_of_the_query() {
    let t = town();
    let (me, ware) = maker(&t);
    let narrowed = make(&ware, "beneficiary:n3 ", " | n3 En D Farmer q:Plural");
    let covers: Vec<Coverage> = spelled(&t, me, &narrowed).into_iter().map(|(c, _)| c).collect();
    assert_eq!(covers, [Coverage { met: 2, asked: true, dropped: vec![Role::Beneficiary] }]);
    assert!(with(&t, me, &|q| ask(q, &asked(&narrowed)).is_empty()));
    assert!(!with(&t, me, &|q| ask(q, &asked(&make(&ware, "", ""))).is_empty()));
}

#[test]
fn what_contradicts_the_question_is_no_candidate() {
    let t = town();
    let (me, _) = maker(&t);
    assert_eq!(spelled(&t, me, &make("Iron", "beneficiary:n3 ", " | n3 En D Farmer q:Plural")), []);
}

#[test]
fn the_role_asked_for_that_nothing_fills_leaves_the_fact_beside() {
    let t = town();
    let (me, ware) = maker(&t);
    let buyer = format!("{WH} | n0 Ev Sell agent:n1 theme:n2 recipient:n3 t:now | n1 En addressee | n2 En D {ware} | n3 En asked");
    let (texts, answers) = said(&t, me, &buyer).expect("what it sells is near");
    assert!(!answers && texts.len() == 1 && texts[0].starts_with("I sell"), "{texts:?}");
    // a fact that says only what the question gave is not said back to it
    let whom_for = format!("{WH} | n0 Ev Make agent:n1 theme:n2 beneficiary:n3 t:now | n1 En addressee | n2 En D {ware} | n3 En asked");
    assert_eq!(said(&t, me, &whom_for), None);
}

#[test]
fn what_kind_of_a_thing_takes_only_what_is_of_the_kind() {
    let t = town();
    let (me, _) = maker(&t);
    let kind = |noun: &str| format!("{WH} | n0 Op Rel n1 n4 | n1 Ev Be theme:n2 quality:n3 t:now a:state | n2 En D {noun} | n3 En asked | n4 Ev Make agent:n5 theme:n2 t:now | n5 En addressee");
    let food = said(&t, me, &kind("Food")).expect("a food it makes");
    assert!(food.1 && food.0[0].starts_with("I make"), "{food:?}");
    assert_eq!(said(&t, me, &kind("Stone")), None);
}

#[test]
fn a_ware_not_needed_is_denied_and_a_liking_not_listed_is_not() {
    let t = town();
    let (me, _) = maker(&t);
    let state = |event: &str, noun: &str| format!("{IF} | n0 Ev {event} agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D {noun}");
    let knife = said(&t, me, &state("Need", "Knife")).expect("the needs are whole");
    assert!(knife.1 && knife.0[0].starts_with("I don't need"), "{knife:?}");
    assert_eq!(said(&t, me, &state("Like", "Fish")), None, "the likings are the strong ones only");
    assert_eq!(said(&t, me, &state("Need", "Coin")), None, "money is on no list");
}

/// The sentences of the whole reply to a line of the visitor.
fn reply_to(t: &Town, me: PersonId, line: &str) -> Vec<String> {
    let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade { organic: true, basis: true, intent: true, canon: true, ladder: true, ..Trade::OLD };
    let mut ctx = know::context::Context::new(1);
    ctx.owner = Some(PersonId(t.sim.world().people.len() as u32));
    let heard = crate::test_tongue::tongue().analyze(line, &LanguageContext::everything());
    let turn = crate::reply::respond(me, &heard, &mut ctx, &g, t.sim.now(), 0, &tr).expect("a reply");
    turn.parts.iter().map(|p| crate::test_tongue::tongue().realize(&p.said.plan, &LanguageContext::everything()).text).collect()
}

#[test]
fn a_question_in_other_words_is_answered_the_same() {
    let t = town();
    let (me, _) = maker(&t);
    for (plain, other) in [
        ("What do you do?", "What kind of work do you do here?"),
        ("Do you need help?", "Do you need a helper?"),
        ("Do you need help?", "Are you looking for a helper?"),
    ] {
        assert_eq!(reply_to(&t, me, plain), reply_to(&t, me, other), "{other}");
    }
}

#[test]
fn tools_for_farmers_are_tools_and_farmers_are_owned_up_to() {
    let t = town();
    let smith = t.sim.world().people.iter().find(|p| p.trade == "smith").expect("a smith").id;
    let plain = reply_to(&t, smith, "Do you make tools?");
    let narrowed = reply_to(&t, smith, "Do you make tools for farmers?");
    assert!(plain[0].starts_with("I make"), "{plain:?}");
    assert_eq!(narrowed, [plain[0].clone(), "I can't say about farmers.".to_string()]);
}

#[test]
fn a_buyer_not_known_is_said_so_beside_what_is_sold() {
    let t = town();
    let (me, ware) = maker(&t);
    let said = reply_to(&t, me, &format!("Who do you sell {} to?", ware.to_lowercase()));
    assert!(said.len() == 2 && said[0].contains("know") && said[1].starts_with("I sell"), "{said:?}");
}

#[test]
fn a_deed_of_ones_own_with_no_record_is_denied_as_far_as_one_remembers() {
    let t = town();
    let me = PersonId(0);
    for (line, nodes, late) in [
        ("Did you swim in the river yesterday?", "n0 Ev Swim agent:n1 place:n2 time:n3 t:past | n1 En addressee | n2 En D River given | n3 En D Yesterday", true),
        ("Did you dance this morning?", "n0 Ev Dance agent:n1 time:n2 t:past | n1 En addressee | n2 En D Morning", true),
        ("Have you ever danced at the inn?", "n0 Ev Dance agent:n1 place:n2 t:now a:done | n1 En addressee | n2 En D Inn given", false),
        ("Did you swim in the river last winter?", "n0 Ev Swim agent:n1 place:n2 time:n3 t:past | n1 En addressee | n2 En D River given | n3 En D Earlier", false),
        ("Did you dance last week?", "n0 Ev Dance agent:n1 time:n2 t:past | n1 En addressee | n2 En D Earlier", false),
    ] {
        let (texts, answers) = said(&t, me, &format!("{IF} | {nodes}")).unwrap_or_else(|| panic!("{line}"));
        // what one did of late one knows; of the rest it is what comes to mind, and the no is of the thinking
        assert!(answers && texts.len() == 1 && !texts[0].contains("think I didn't") && !texts[0].contains("believe I didn't"), "{line}: {texts:?}");
        assert_eq!(texts[0].contains("I didn't"), late, "{line}: {texts:?}");
    }
    // Another's deed, a state, a wrong, and what is asked of the present: none of them is denied so.
    for nodes in [
        "n0 Ev Swim agent:n1 place:n2 t:past | n1 En D Smith given | n2 En D River given",
        "n0 Ev Own agent:n1 theme:n2 t:past a:state | n1 En addressee | n2 En D Horse",
        "n0 Ev Steal agent:n1 theme:n2 t:past | n1 En addressee | n2 En D Cart given",
        "n0 Ev Swim agent:n1 place:n2 t:now | n1 En addressee | n2 En D River given",
    ] {
        let said = said(&t, me, &format!("{IF} | {nodes}"));
        assert!(said.as_ref().is_none_or(|(texts, _)| texts.iter().all(|x| !x.contains("I think I"))), "{nodes}: {said:?}");
    }
}

#[test]
fn where_a_kind_of_thing_comes_from_is_said_from_the_files() {
    let t = town();
    for nodes in [
        "n0 Ev Make agent:n1 theme:n2 source:n3 t:now | n1 En unknown | n2 En entry:cheese | n3 En asked",
        "n0 Ev Come agent:n1 source:n2 goal:n3 t:now | n1 En D Seed given | n2 En asked | n3 En unknown",
    ] {
        let (texts, answers) = said(&t, PersonId(0), &format!("{WH} | {nodes}")).unwrap_or_else(|| panic!("{nodes}"));
        assert!(answers && texts[0].contains("comes from") && !texts[0].contains(" now"), "{texts:?}");
    }
    // where a person comes from is not the files' to say
    assert!(said(&t, PersonId(0), &format!("{WH} | n0 Ev Come agent:n1 source:n2 goal:n3 t:now | n1 En name:0 | n2 En asked | n3 En unknown | names Oda")).is_none());
}

#[test]
fn a_side_of_the_character_is_told_of_one_known_well_and_a_reproach_only_openly() {
    let t = town();
    let people = t.sim.world().people.len() as u32;
    let (mut told, mut kept) = (0, 0);
    for me in (0..people).map(PersonId) {
        for of in (0..people).map(PersonId).filter(|of| *of != me) {
            let name = t.sim.world().people[of.index()].name.clone();
            let known = t.soc.minds.relation(me, of).familiarity >= KNOWS_WELL;
            let answer = said(&t, me, &format!("{IF} | n0 Ev Rely agent:n1 patient:n2 t:now | n1 En name:0 | n2 En D Stranger q:Plural | names {name}"));
            let suspicious = traits_of(&t, of, "Suspicious");
            match answer {
                Some((texts, true)) => {
                    assert!(known && !suspicious && texts[0].contains("I think") && !texts[0].contains("n't"), "{texts:?}");
                    told += 1;
                }
                _ => kept += u32::from(known && suspicious),
            }
        }
    }
    assert!(told > 0 && kept > 0, "{told} {kept}");
    // of oneself it is known, not thought
    let (texts, _) = said(&t, PersonId(0), &format!("{IF} | n0 Ev Rely agent:n1 patient:n2 t:now | n1 En addressee | n2 En D Person q:Plural")).expect("a side of oneself");
    assert!(texts[0].starts_with("I ") && !texts[0].contains("think"), "{texts:?}");
}

fn traits_of(t: &Town, of: PersonId, quality: &str) -> bool {
    use super::super::super::selfmodel::traits;
    let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    traits::traits_of(traits::whose(&g, of).expect("a person")).into_iter().any(|x| x.quality == quality && x.holds)
}

#[test]
fn a_kind_with_no_use_of_its_own_is_kept_for_what_comes_from_it() {
    let t = town();
    let files = worldgraph::graph();
    for (kind, comes) in [("sheep", "wool"), ("cow", "beef")] {
        let key = files.key_of(files.by_name(kind).expect("an animal"));
        let asked = |event: &str| format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev {event} agent:n1 theme:n2 purpose:n3 | n1 En unknown | n2 En entry:{} | n3 En asked", files.node(files.by_key(key).expect("the entry")).id);
        let (texts, answers) = said(&t, PersonId(0), &asked("Use")).unwrap_or_else(|| panic!("{kind}"));
        assert!(answers && texts.join(" ").to_lowercase().contains(comes) && texts[0].contains(kind), "{texts:?}");
    }
}

#[test]
fn of_two_things_to_like_one_is_named_and_always_the_same() {
    let t = town();
    let key = |k: &str| worldgraph::graph().node(worldgraph::graph().by_name(k).expect("a drink")).id.clone();
    let line = format!("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Op Or n1 n4 | n1 Ev Want agent:n2 theme:n3 t:now a:state | n2 En addressee | n3 En entry:{} | n4 Ev Want agent:n2 theme:n5 t:now a:state | n5 En entry:{}", key("beer"), key("cider"));
    let all: Vec<String> = (0..12).map(|p| {
        let (texts, answers) = said(&t, PersonId(p), &line).expect("a taste");
        assert!(answers && texts[0].starts_with("I like ") && said(&t, PersonId(p), &line).map(|x| x.0) == Some(texts.clone()), "{texts:?}");
        texts[0].clone()
    }).collect();
    assert!(all.iter().any(|x| x.contains("beer")) && all.iter().any(|x| x.contains("cider")), "{all:?}");
}

#[test]
fn nobody_known_of_a_trade_is_said_so() {
    let t = town();
    let healer = worldgraph::graph().node(worldgraph::graph().by_name("healer").expect("a trade")).id.clone();
    let (texts, answers) = said(&t, PersonId(0), &format!("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Know agent:n1 topic:n2 t:now a:state | n1 En addressee | n2 En entry:{healer}")).expect("a no");
    assert!(answers && texts[0].starts_with("I don't know") && texts[0].contains("healer"), "{texts:?}");
}

#[test]
fn a_wrong_never_done_is_denied_and_nobody_elses_is_told_for_it() {
    let t = town();
    for p in 0..6 {
        let (texts, answers) = said(&t, PersonId(p), "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Steal agent:n1 theme:n2 source:n3 t:past | n1 En addressee | n2 En D Egg q:Plural | n3 En D Farm").expect("a no");
        assert!(answers && texts[0].starts_with("I didn't steal"), "{texts:?}");
    }
}

#[test]
fn a_place_one_has_hours_at_is_judged_and_no_other() {
    let t = town();
    let inn = t.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn");
    let host = t.sim.world().people.iter().find(|p| p.work == inn.id).expect("a host").id;
    let quiet = format!("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 time:n2 quality:n3 t:now a:state | n1 En name:0 | n2 En D Evening given | n3 En D Quiet | names {}", inn.name);
    let (texts, answers) = said(&t, host, &quiet).expect("a judgement");
    assert!(answers && texts[0].contains("quiet"), "{texts:?}");
    let food = "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 place:n2 quality:n3 t:now a:state | n1 En D Food given | n2 En D Inn given | n3 En asked";
    let (texts, answers) = said(&t, host, food).expect("a judgement");
    assert!(answers && texts[0].contains("food is good"), "{texts:?}");
}

#[test]
fn a_fear_the_gods_and_whom_to_tell_are_answered_of_ones_own_mind() {
    let t = town();
    let god = worldgraph::graph().node(worldgraph::graph().by_name("god").expect("an entry")).id.clone();
    const IF: &str = "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None";
    for p in [0, 1, 3, 5] {
        for (line, words) in [
            (format!("{IF} | n0 Ev Feel agent:n1 quality:n2 topic:n3 t:now a:state | n1 En addressee | n2 En D Afraid | n3 Ev Lose agent:n1 theme:n4 t:now | n4 En D Home of:n1"), "afraid"),
            (format!("{IF} | n0 Ev Believe agent:n1 topic:n2 t:now | n1 En addressee | n2 Ev Exist agent:n3 t:now a:state | n3 En entry:{god}"), "believe"),
            ("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:now m:should | n1 En speaker | n2 En asked | n3 En unknown".to_string(), "talk to the"),
        ] {
            let got = said(&t, PersonId(p), &line);
            assert!(got.as_ref().is_some_and(|(texts, answers)| *answers && texts[0].contains(words)), "{p} {line}: {got:?}");
        }
    }
}

#[test]
fn beside_unread_words_only_food_and_drink_are_a_matter_of_taste() {
    let or = |a: &str, b: &str| asked(&format!("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Op Or n1 n4 | n1 Ev Want agent:n2 theme:n3 t:now a:state | n2 En addressee | n3 En entry:{a} | n4 Ev Want agent:n2 theme:n5 t:now a:state | n5 En entry:{b}"));
    let (drinks, tools) = (or("beer", "cider"), or("hand", "wheel"));
    assert!(super::wants_either(&drinks) && super::eaten_or_drunk(&drinks));
    assert!(super::wants_either(&tools) && !super::eaten_or_drunk(&tools));
}
