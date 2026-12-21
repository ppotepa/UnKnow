//! Tests of `frames_q` (moved out of it to keep the file within its limit; W44).

use super::*;
use crate::graph_view::fixture::fx;
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

fn bread_act() -> GraphNode {
    let g = graph();
    // Named by its id, so that another producer of bread in a pack cannot change which activity the tests mean; it must be one of them.
    let bake = g.look("bake").expect("the bake activity");
    let bread = legend_entry(legend::concept("Bread").unwrap()).unwrap();
    assert!(makers_of(g, bread).any(|a| a == bake), "bake makes bread");
    bake
}

#[test]
fn only_the_three_shapes_are_questions_about_work() {
    for line in ["Who bakes here?", "who bakes around here", "What do you need to bake bread?", "Where does flour come from?", "Who makes flour?"] {
        assert!(asks(line), "{line}");
    }
    for line in ["Who is the mayor?", "Who are you?", "What do you want?", "What is a crossbow?", "Where is the baker?", "Hello there.", ""] {
        assert!(!asks(line), "{line}");
    }
}

#[test]
fn the_reader_s_message_of_each_question_is_recognised() {
    let g = graph();
    let who = Say::new(Act::AskWh(Wh::Who), Concept::Make).agent(Np::Asked).thing(Np::Bare(Concept::Bread)).message();
    assert_eq!(from_message(&who), Some(Work::Who(bread_act())));
    let from = Say::new(Act::AskWh(Wh::Where), Concept::Come).agent(Np::Bare(Concept::Flour)).message();
    let flour = legend_entry(legend::concept("Flour").unwrap()).unwrap();
    assert_eq!(from_message(&from), Some(Work::Origin(flour)));
    // a yes-or-no question, a statement and another event are none of them
    let yes_no = Say::new(Act::AskIf, Concept::Make).agent(Np::The(Concept::Baker)).thing(Np::Bare(Concept::Bread)).message();
    let said = Say::new(Act::Assert, Concept::Make).agent(Np::The(Concept::Baker)).thing(Np::Bare(Concept::Bread)).message();
    let other = Say::new(Act::AskWh(Wh::Who), Concept::Sell).agent(Np::Asked).thing(Np::Bare(Concept::Bread)).message();
    for m in [yes_no, said, other] {
        assert_eq!(from_message(&m), None);
    }
    // a thing nobody makes in the files has no maker to name
    let none = Say::new(Act::AskWh(Wh::Who), Concept::Make).agent(Np::Asked).thing(Np::Bare(Concept::Wood)).message();
    assert_eq!(from_message(&none).is_some(), act_making(g, legend_entry(legend::concept("Wood").unwrap()).unwrap()).is_some());
}

#[test]
fn the_raw_line_is_read_only_where_the_reader_cannot() {
    assert_eq!(from_text("Who bakes here?"), Some(Work::Who(bread_act())));
    assert_eq!(from_text("Who makes bread?"), Some(Work::Who(bread_act())));
    assert!(matches!(from_text("What do you need to bake bread?"), Some(Work::Needs(_))));
    assert!(matches!(from_text("Where does flour come from?"), Some(Work::Origin(_))));
    for line in ["Who is the mayor?", "Hello there.", "How much is bread?", "Who flibbers here?"] {
        assert_eq!(from_text(line), None, "{line}");
    }
}

/// What a message says as the game words it, and what the reader makes of those words.
fn read_back(m: &Message) -> (String, Option<Message>) {
    let plan = tongue().plan_of(m, Register::Plain).expect("a plan");
    let text = tongue().realize(&plan, &cx()).text;
    let back = tongue().analyze(&text, &cx()).readings.first().map(|r| tongue().heard(r).0);
    (text, back)
}

#[test]
fn buyer_and_seller_need_different_resources_for_the_same_bread() {
    let f = fx();
    let ground = f.ground();
    let me = f.sim.world().people[0].id;
    for (line, resource) in [("What do I need to buy bread?", "coin"), ("What do I need to sell bread?", "bread")] {
        let (m, basis) = answer(from_text(line).unwrap(), me, &ground).unwrap();
        let Node::Ev { roles, .. } = &m.nodes[0] else { panic!("expected need") };
        let theme = roles.iter().find(|(role, _)| *role == Role::Theme).unwrap().1;
        assert_eq!(kind_entry(&m, theme), graph().look(resource));
        assert!(matches!(basis, Basis::World("frames")));
    }
}

#[test]
fn each_answer_is_a_valid_message_worded_by_the_writer_and_resting_on_the_world() {
    let f = fx();
    let g = f.ground();
    let me = f.sim.world().people[0].id;
    let flour = legend_entry(legend::concept("Flour").unwrap()).unwrap();
    for work in [Work::Who(bread_act()), Work::Needs(bread_act()), Work::Origin(flour)] {
        let Some((m, basis)) = answer(work, me, &g) else { panic!("{work:?} has no answer") };
        assert!(m.validate().is_ok(), "{work:?}");
        assert_eq!(m.act, MAct::Assert);
        assert!(matches!(basis, Basis::World("frames") | Basis::SelfModel));
        // a conjunction (several inputs) has no plan of its own: the game words it through `plan`
        let text = if matches!(m.nodes[0], Node::Op { .. }) {
            let (p, _) = plan(work, me, &g, Register::Plain).expect("a plan");
            tongue().realize(&p, &cx()).text
        } else {
            read_back(&m).0
        };
        assert!(!text.is_empty(), "{work:?}");
        // the same question twice is answered the same
        assert_eq!(answer(work, me, &g).map(|a| a.0.spell()), Some(m.spell()));
    }
}

#[test]
fn an_answer_with_only_the_legend_in_it_reads_back_as_the_same_message() {
    let f = fx();
    let g = f.ground();
    let me = f.sim.world().people[0].id;
    let flour = legend_entry(legend::concept("Flour").unwrap()).unwrap();
    let mut checked = 0;
    for work in [Work::Who(bread_act()), Work::Needs(bread_act()), Work::Origin(flour)] {
        let (m, _) = answer(work, me, &g).expect("an answer");
        // a resident is named by the town and an entry has its word only with the graph's switch: those are checked for words
        let plain = m.nodes.iter().all(|n| !matches!(n, Node::En(Ent::Person(_) | Ent::Entry(_))));
        if !plain || matches!(m.nodes[0], Node::Op { .. }) {
            continue;
        }
        let (text, back) = read_back(&m);
        // reading a line fills the time and aspect it implies; the answer built from the legend alone has none of its own
        let unfilled = |mut m: lingua::mcl::Message| {
            if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
                attrs.tense = None;
                attrs.aspect = None;
            }
            m.spell()
        };
        assert_eq!(back.map(unfilled), Some(unfilled(m.clone())), "{text}");
        checked += 1;
    }
    assert!(checked > 0, "none of the three answers is made of the legend alone");
}

#[test]
fn an_entry_without_a_name_in_the_legend_is_said_as_an_entry_and_one_with_a_name_never_is() {
    let g = graph();
    let bread = legend_entry(legend::concept("Bread").unwrap()).unwrap();
    assert!(matches!(ent(g, bread, false), Some(Ent::Desc { .. })));
    let strange = (0..g.nodes.len() as GraphNode).find(|&n| g.names_of("legend", n).next().is_none() && g.words.noun(n).is_some());
    let strange = strange.expect("an entry with a noun and no name in the legend");
    assert_eq!(ent(g, strange, false), Some(Ent::Entry(g.key_of(strange))));
}

#[test]
fn the_one_who_makes_it_says_so_of_themselves_and_the_rest_name_them_or_their_kind() {
    let f = fx();
    let g = f.ground();
    let act = bread_act();
    let kind = graph().doer_of(&graph().resolve(act)).expect("a doer");
    let people = &f.sim.world().people;
    let maker = resident(&g, kind);
    let other = people.iter().find(|p| Some(p.id) != maker).expect("someone else").id;
    let (m, _) = answer(Work::Who(act), other, &g).expect("an answer");
    let agent = match &m.nodes[0] {
        Node::Ev { roles, .. } => roles.iter().find(|r| r.0 == Role::Agent).and_then(|r| node(&m, r.1)).cloned(),
        _ => None,
    };
    match (maker, agent) {
        (Some(id), Some(Node::En(e))) => assert_eq!(e, Ent::Person(id.0)),
        (None, Some(Node::En(Ent::Desc { given, .. }))) => assert!(given, "the baker, not a baker"),
        (None, Some(Node::En(Ent::Entry(_)))) => {}
        other => panic!("{other:?}"),
    }
    if let Some(id) = maker {
        let (m, basis) = answer(Work::Who(act), id, &g).expect("an answer");
        assert_eq!(basis, Basis::SelfModel);
        assert!(m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Speaker))));
    }
}

#[test]
fn a_line_that_is_none_of_them_is_left_alone() {
    let f = fx();
    let g = f.ground();
    let me = f.sim.world().people[0].id;
    for line in ["Who is the mayor?", "Hello there.", "How much is bread?", "Who flibbers here?"] {
        assert!(from_text(line).and_then(|work| plan(work, me, &g, Register::Plain)).is_none(), "{line}");
    }
    let said = Say::new(Act::Assert, Concept::Make).agent(Np::The(Concept::Baker)).thing(Np::Bare(Concept::Bread)).message();
    assert!(read_reply(&said, me, &g, Register::Plain).is_none());
}

#[test]
fn bake_is_the_recipe_of_the_bread_activity_and_makes_three_loaves_as_the_ledger_says() {
    assert_eq!(recipe_of(graph(), bread_act()), Some(Recipe::Bake));
    assert_eq!(Recipe::Bake.info().outputs, &[(Kind::Loaf, 3)]);
}

#[test]
fn bake_and_mill_grain_resolve_to_their_recipes_by_activity_id() {
    let g = graph();
    assert_eq!(recipe_of(g, g.look("bake").expect("the bake activity")), Some(Recipe::Bake));
    assert_eq!(recipe_of(g, g.look("mill_grain").expect("the mill_grain activity")), Some(Recipe::Mill));
}

#[test]
fn two_recipes_with_one_output_name_no_recipe_for_an_activity_that_has_none() {
    // W07: the output may stand for an activity only when it is the output of exactly one recipe. With two the
    // old code took the first, and said its inputs as if they were the activity's.
    assert_eq!(only_one([Recipe::Bake].into_iter()), Some(Recipe::Bake));
    assert_eq!(only_one([Recipe::Bake, Recipe::Stew].into_iter()), None);
    assert_eq!(only_one(std::iter::empty::<Recipe>()), None);
}

#[test]
fn an_activity_without_a_recipe_id_is_matched_by_its_output() {
    // "bake" is found by its id; the output match is the fallback for ids no recipe has, checked here on the bread activity
    assert_eq!(Recipe::of_activity("no_such_activity"), None);
    assert_eq!(recipe_by_output(graph(), bread_act()), Some(Recipe::Bake));
    assert_eq!(recipe_of(graph(), bread_act()), Some(Recipe::Bake));
}

#[test]
fn bake_names_flour_and_wood_and_not_the_oven() {
    let m = recipe_message(Recipe::Bake, &[]).expect("a message");
    assert!(m.validate().is_ok());
    let text = tongue().realize(&recipe_plan(Recipe::Bake, &[], Register::Plain).expect("a plan"), &cx()).text;
    assert!(text.contains("flour") && text.contains("wood"), "{text}");
    assert!(!text.contains("oven"), "{text}");
}

#[test]
fn a_baker_without_wood_is_told_of_wood_and_not_of_flour() {
    let m = recipe_message(Recipe::Bake, &[Kind::Wood]).expect("a message");
    assert!(m.validate().is_ok());
    let text = tongue().realize(&recipe_plan(Recipe::Bake, &[Kind::Wood], Register::Plain).expect("a plan"), &cx()).text;
    assert!(text.contains("wood") && !text.contains("flour"), "{text}");
}

#[test]
fn a_recipe_with_a_tool_names_the_tool_only_when_nothing_is_lacking() {
    assert_eq!(recipe_needs(Recipe::Saw, &[]), vec![(Kind::Wood, 2), (Kind::Saw, 1)]);
    assert_eq!(recipe_needs(Recipe::Saw, &[Kind::Wood]), vec![(Kind::Wood, 2)]);
}

/// W44: a product made by more than one activity names none of them for "What do you need to make it?": the answer must
/// not depend on which producer the pack lists first. Only a product with exactly one producer names it, and the choice
/// never depends on the order of the producers.
#[test]
fn a_product_with_several_producers_names_no_activity_and_the_order_never_decides() {
    let g = graph();
    let (mut single, mut several) = (0, 0);
    for act in g.activities() {
        let Some(thing) = g.fixed(act, "result") else { continue };
        let makers: Vec<GraphNode> = g.makers(thing).into_iter()
            .filter(|&a| g.act_spec(a).is_some_and(|x| x.0 == "make") && g.doer_of(&g.resolve(a)).is_some()).collect();
        let alone = act_making_alone(g, thing);
        let reversed = only_one(makers.iter().rev().copied());
        assert_eq!(alone, reversed, "the order of the producers decided");
        match makers.len() {
            0 => assert_eq!(alone, None),
            1 => { single += 1; assert_eq!(alone, Some(makers[0])); }
            _ => { several += 1; assert_eq!(alone, None, "{} producers, none to name", makers.len()); }
        }
    }
    assert!(single > 0, "the pack has a product with one producer ({several} with several)");
    // The pure rule, for a pack that has no such product: two producers name none, one names itself, none names none.
    assert_eq!(only_one([1, 2].into_iter()), None);
    assert_eq!(only_one([2, 1].into_iter()), None);
    assert_eq!(only_one([7].into_iter()), Some(7));
}

/// One extra producer of bread, as the files of a pack say it: an activity of the frame `make`, its verb, and a recipe
/// line when it has one.
fn producer(id: &str, verb: &str, recipe: Option<&str>) -> (String, String, String) {
    let concepts = format!("{id}\n  is: craft_act\n  frame: make\n    agent: baker\n    material: flour\n    place: bakery\n    result: bread\n");
    let words = format!("v {verb} = {id}\n");
    let game = recipe.map_or(String::new(), |r| format!("recipe {id} = {r}\n"));
    (concepts, words, game)
}

/// The graph of the core with two more producers of bread in two packs, `first` in the pack read first.
fn graph_with(first: &(String, String, String), second: &(String, String, String)) -> Graph {
    let mut files: Vec<(&str, &str)> = worldgraph::FILES.iter().copied()
        .filter(|f| !f.0.starts_with("packs/") || f.0.starts_with("packs/core/")).collect();
    for (pack, p) in [("packs/addon_a", first), ("packs/addon_b", second)] {
        let names = [format!("{pack}/concepts/a.txt"), format!("{pack}/en/words.txt"), format!("{pack}/game.txt")];
        let names: &'static [String; 3] = Box::leak(Box::new(names));
        files.push((names[0].as_str(), p.0.as_str()));
        files.push((names[1].as_str(), p.1.as_str()));
        if !p.2.is_empty() {
            files.push((names[2].as_str(), p.2.as_str()));
        }
    }
    let src = worldgraph::source::Source::read(&files, None)
        .unwrap_or_else(|e| panic!("{}", e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n")));
    Graph::from_source(&src, &worldgraph::SOURCES).expect("the graph of the core and the two packs")
}

/// W44 with a graph built here: the core's bake, a second producer of bread with a recipe of its own (other inputs) and a
/// third with no recipe. "What do you need to make bread?" names none of them, and the three questions give the same
/// Message, SpeechPlan and words whichever of the two extra producers the packs list first.
#[test]
fn three_producers_of_bread_in_either_order_give_the_same_message_plan_and_words() {
    let rolls = producer("bake_rolls", "bake rolls", Some("flour*1>loaf*2;minutes=30"));
    let buns = producer("bake_buns", "bake buns", None);
    let f = fx();
    let ground = f.ground();
    let me = f.sim.world().people[0].id;
    let need = tongue().analyze("What do you need to make bread?", &cx()).readings.first()
        .map(|r| tongue().heard(r).0).expect("the reader reads the question");
    let who = Say::new(Act::AskWh(Wh::Who), Concept::Make).agent(Np::Asked).thing(Np::Bare(Concept::Bread)).message();
    let origin = Say::new(Act::AskWh(Wh::Where), Concept::Come).agent(Np::Bare(Concept::Bread)).message();
    let outcome = |g: &Graph| {
        let bread = legend_entry_in(g, legend::concept("Bread").unwrap()).unwrap();
        let makers: Vec<String> = makers_of(g, bread).map(|a| g.node(a).id.clone()).collect();
        assert_eq!(makers.len(), 3, "bake and the two packs' producers: {makers:?}");
        assert_eq!(act_making_alone(g, bread), None, "three producers, none to name");
        assert_eq!(from_message_in(g, &need), None, "the needs of making bread belong to no one producer");
        let said: Vec<Option<(String, String, String)>> = [&who, &origin].into_iter().map(|m| {
            let work = from_message_in(g, m)?;
            let (message, _) = answer_in(g, work, me, &ground)?;
            let (plan, _) = plan_in(g, work, me, &ground, Register::Plain)?;
            let words = tongue().realize(&plan, &cx()).text;
            Some((message.spell(), format!("{plan:?}"), words))
        }).collect();
        (makers, said)
    };
    let (one, said_one) = outcome(&graph_with(&rolls, &buns));
    let (two, said_two) = outcome(&graph_with(&buns, &rolls));
    println!("{one:?} / {two:?}\n{said_one:?}");
    assert_ne!(one, two, "the packs swapped the order of the producers");
    assert_eq!(said_one, said_two, "the order of the producers decided an answer");
}
