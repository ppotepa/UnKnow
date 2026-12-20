//! Questions about work, answered from the frames of the graph of the world's concepts (switch `worldgraph`, step C8 of
//! CONCEPTS/docs/WIRING.md): "Who bakes here?", "What do you need to bake bread?", "Where does flour come from?".
//!
//! Each answer is a message of the language, worded by the game's writer as the other answers are (`speech::plan_of_message`,
//! as `answers/query.rs` does), so that the line reads back as the same message:
//!
//! * who does it: "The baker makes bread." (the resident of that trade by name, "I make bread." when the one asked is them),
//! * what it needs: "You need flour and wood." (the inputs of the recipe the frame is, from `Recipe::info`; else the material,
//!   else the first tool the frame asks for). The oven of a bake is a station, not an input, and is not said here,
//! * where it comes from: "The miller makes flour from wheat at the mill.".
//!
//! The graph's own sentences (`who_does`, `needs_line`, `origin_line`) are finished English and cannot be read back, so only the
//! facts are taken from the graph: which activity, which kind of person, which thing, tool, material and place. Each of them is
//! said as the legend's concept when the entry has a name there (`Graph::names_of("legend", ..)`, exactly: the nearest kind with a
//! name would say "the place" for a bakery) and as `Ent::Entry` when it has none, which the writer says with the entry's own word.
//! The legend has no "bake" or "grind": the one verb is `Make`, which `table.rs` says is the legend's Bake. A frame that is not
//! `make`, an entry the writer cannot say, or a message that does not validate gives no answer, and the line goes on to the ladder.
//!
//! Two ways in: [`read_reply`] takes the message the reader made of the line (act AskWh, `Make` with the agent asked, `Come` with
//! its source asked, `Need` with its theme asked and the purpose a kind), and [`from_text`] takes the raw line, only where the reader
//! cannot read it: "bakes" is a word of the files of the world with no concept in the legend (`entry.rs`: `bake`, concept none), so
//! the reader never gives "Who bakes here?" a `Make`. Both end in the same answer.
use kernel::PersonId;
use lingua::english::{Register, SpeechPlan};
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{Act as MAct, Attrs, Certainty as MCertainty, Ent, Message, Node, NodeId, Role, Source as MSource};
use worldgraph::lexicon::Pos;
use world::things::Kind;
use worldgraph::{graph, Graph, Named, NodeId as GraphNode};

use super::making::missing;
use crate::basis::Basis;
use crate::graph_view::trade_entry;
use crate::ledger::Recipe;
use crate::reply::concept_of;
use crate::speech::Ground;

/// The words that follow "who" in a question that is no question about work: "Who is the mayor?", "Who are you?".
const NOT_WORK: [&str; 15] = ["is", "are", "was", "were", "am", "did", "do", "does", "can", "could", "will", "would", "has", "have", "had"];

/// What is asked, with the entries of the graph it names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Work {
    /// Who does this activity.
    Who(GraphNode),
    /// What this activity needs.
    Needs(GraphNode),
    /// A named activity and its explicit goods, without any claim about ownership.
    TradeNeeds(GraphNode, Option<GraphNode>),
    /// Where this thing comes from.
    Origin(GraphNode),
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

/// The entry of the legend's name of a concept of a message.
fn legend_entry(c: lingua::mcl::Concept) -> Option<GraphNode> {
    match graph().named("legend", legend::name_of(c)) {
        Some(Named::Concept(n)) => Some(n),
        _ => None,
    }
}

/// The entry a kind spoken of in a message stands for: "bread" is the bread, "the baker" the baker.
fn kind_entry(m: &Message, id: NodeId) -> Option<GraphNode> {
    match node(m, id)? {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => legend_entry(*concept),
        Node::En(Ent::Entry(key)) => graph().by_key(*key),
        _ => None,
    }
}

/// The first activity of the frame `make` that makes a thing and has someone who does it.
fn act_making(g: &Graph, thing: GraphNode) -> Option<GraphNode> {
    g.makers(thing).into_iter().find(|&a| g.act_spec(a).is_some_and(|x| x.0 == "make") && g.doer_of(&g.resolve(a)).is_some())
}

/// What the reader made of the line, when it is one of the three questions: an open question about a thing made.
pub(crate) fn from_message(m: &Message) -> Option<Work> {
    if m.act != MAct::AskWh {
        return None;
    }
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let role = |r: Role| roles.iter().find(|x| x.0 == r).map(|x| x.1);
    let asked = |r: Role| role(r).is_some_and(|id| matches!(node(m, id), Some(Node::En(Ent::Asked))));
    let g = graph();
    match legend::name_of(*concept) {
        "Make" if asked(Role::Agent) => Some(Work::Who(act_making(g, kind_entry(m, role(Role::Theme)?)?)?)),
        "Come" if [Role::Source, Role::Place, Role::Goal].into_iter().any(|r| asked(r)) => {
            Some(Work::Origin(kind_entry(m, role(Role::Agent).or(role(Role::Theme))?)?))
        }
        "Need" if asked(Role::Theme) && matches!(role(Role::Agent).and_then(|id| node(m, id)), Some(Node::En(Ent::Addressee | Ent::Speaker))) => {
            let purpose = role(Role::Purpose).or(role(Role::Goal))?;
            if let Some(Node::Ev { concept, roles, attrs }) = node(m, purpose) {
                if *attrs != lingua::mcl::Attrs::NONE || !roles.iter().all(|(r, id)| match r {
                    Role::Theme => true,
                    Role::Agent => node(m, *id) == role(Role::Agent).and_then(|owner| node(m, owner)),
                    _ => false,
                }) { return None; }
                let act = legend_entry(*concept)?;
                let (frame, _, _) = g.act_spec(act)?;
                if g.frame(&frame)?.contract.views.is_empty() { return None; }
                let theme = roles.iter().find(|(role, _)| *role == Role::Theme);
                let theme = match theme { Some((_, id)) => Some(kind_entry(m, *id)?), None => None };
                return Some(Work::TradeNeeds(act, theme));
            }
            Some(Work::Needs(act_making(g, kind_entry(m, purpose)?)?))
        }
        _ => None,
    }
}

/// The line as lower-case words: letters, hyphens and apostrophes.
fn words(line: &str) -> Vec<String> {
    line.to_lowercase().split(|c: char| !(c.is_ascii_alphabetic() || c == '\'' || c == '-')).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// The activity a verb names (as `Graph::ask` takes it): the first word of several verbs ("make pots", "make shoes") names none.
fn verb_at(g: &Graph, tokens: &[&str]) -> Option<GraphNode> {
    let (hits, _) = g.words.at(tokens, Pos::Verb)?;
    if hits.len() > 1 && !hits[0].whole {
        return None;
    }
    hits.first().map(|h| g.words.lexeme(h.lexeme).concept)
}

/// The thing a noun names, after "the", "some" and the like.
fn noun_at(g: &Graph, tokens: &[&str]) -> Option<GraphNode> {
    let skip = tokens.iter().take_while(|t| ["the", "a", "an", "some", "your", "my"].contains(t)).count();
    let (hits, _) = g.words.at(&tokens[skip..], Pos::Noun)?;
    hits.first().map(|h| g.words.lexeme(h.lexeme).concept)
}

/// Whether a line has the shape of one of the three questions: "Who bakes ...", "What do you need to ...", "Where does ... come from".
pub(crate) fn asks(line: &str) -> bool {
    let w = words(line);
    let w: Vec<&str> = w.iter().map(String::as_str).collect();
    match w.as_slice() {
        ["who", second, ..] => !NOT_WORK.contains(second),
        ["what", "do", "you" | "i" | "we", "need", "to", _, ..] => true,
        ["where", "does" | "do", _, .., "come", "from"] => true,
        _ => false,
    }
}

/// What the raw line asks, for a line the reader cannot read; the words go through the lexicon of the graph.
pub(crate) fn from_text(line: &str) -> Option<Work> {
    if !asks(line) {
        return None;
    }
    let g = graph();
    let owned = words(line);
    let toks: Vec<&str> = owned.iter().map(String::as_str).collect();
    match toks.as_slice() {
        ["who", "makes" | "make", rest @ ..] if verb_at(g, &toks[1..]).is_none() => Some(Work::Who(act_making(g, noun_at(g, rest)?)?)),
        ["who", rest @ ..] => Some(Work::Who(verb_at(g, rest)?)),
        ["what", "do", "you" | "i" | "we", "need", "to", rest @ ..] => {
            let act = verb_at(g, rest)?;
            let (frame, _, _) = g.act_spec(act)?;
            if g.frame(&frame)?.contract.views.is_empty() { return Some(Work::Needs(act)); }
            let (_, verb_len) = g.words.at(rest, Pos::Verb)?;
            let mut goods = &rest[verb_len..];
            if matches!(goods.first(), Some(&"a" | &"an" | &"the" | &"some")) { goods = &goods[1..]; }
            let theme = if goods.is_empty() { None } else {
                let (hits, len) = g.words.at(goods, Pos::Noun)?;
                let [hit] = hits.as_slice() else { return None };
                if len != goods.len() { return None; }
                Some(g.words.lexeme(hit.lexeme).concept)
            };
            Some(Work::TradeNeeds(act, theme))
        }
        ["where", "does" | "do", mid @ .., "come", "from"] => Some(Work::Origin(noun_at(g, mid)?)),
        _ => None,
    }
}

/// How an entry is said: as the legend's concept when the entry has a name there, else as itself. An entry whose name in the legend
/// is an event cannot be said as either.
fn ent(g: &Graph, n: GraphNode, given: bool) -> Option<Ent> {
    if let Some(c) = g.names_of("legend", n).find_map(legend::concept) {
        let ok = legend::get(c).is_some_and(|e| e.class != Class::Event);
        return ok.then_some(Ent::Desc { concept: c, count: None, qualities: Vec::new(), of: None, given });
    }
    Some(Ent::Entry(g.key_of(n)))
}

/// A statement of one event with the entities in their roles, canonical and valid, or none.
fn statement(event: &str, roles: Vec<(Role, Ent)>) -> Option<Message> {
    let mut nodes = vec![Node::Ev { concept: legend::concept(event)?, roles: Vec::new(), attrs: Attrs::NONE }];
    let mut placed = Vec::new();
    for (role, e) in roles {
        nodes.push(Node::En(e));
        placed.push((role, NodeId(u8::try_from(nodes.len() - 1).ok()?)));
    }
    if let Node::Ev { roles, .. } = &mut nodes[0] {
        *roles = placed;
    }
    let m = Message { act: MAct::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: MCertainty::Sure, source: MSource::None, nodes, names: Vec::new() }.canonical();
    m.validate().ok()?;
    Some(m)
}

/// The recipe of an activity, by the activity's id: the node id "bake" is `Recipe::Bake`, "mill_grain" is `Recipe::Mill`
/// (`Recipe::of_activity`), as the ledger finds it. When no recipe has that id, the output decides only when the pack has
/// exactly one recipe that makes it (`recipe_by_output`): then the activity is that recipe under another name. When two
/// recipes make the same thing the output cannot tell them apart, and no recipe is named: the answer is the general one
/// the frame gives, and never the requirements of whichever recipe comes first.
fn recipe_of(g: &Graph, act: GraphNode) -> Option<Recipe> {
    Recipe::of_activity(&g.node(act).id).or_else(|| recipe_by_output(g, act))
}

/// The one recipe whose output is the result of the activity: "bake" makes bread, the loaf that `Recipe::Bake` outputs.
/// `None` when no recipe makes it, and when more than one does.
fn recipe_by_output(g: &Graph, act: GraphNode) -> Option<Recipe> {
    let result = g.fixed(act, "result")?;
    let c = g.names_of("legend", result).find_map(legend::concept)?;
    only_one(Recipe::all().filter(|r| r.info().outputs.iter().any(|&(k, _)| concept_of(k).map(|x| x.mcl()) == Some(c))))
}

/// The one item of a sequence; none when it is empty or has several.
fn only_one<T>(mut items: impl Iterator<Item = T>) -> Option<T> {
    let first = items.next()?;
    items.next().is_none().then_some(first)
}

/// A kind of thing as the frame says it: its legend concept, with the quantity when it is more than one.
fn input_ent(k: Kind, n: u16) -> Option<Ent> {
    let concept = concept_of(k)?.mcl();
    if legend::get(concept)?.class == Class::Event {
        return None;
    }
    Some(Ent::Desc { concept, count: (n > 1).then_some(n), qualities: Vec::new(), of: None, given: false })
}

/// The inputs a recipe needs of the one asked, from `RecipeInfo::inputs`, in their order. When some are lacking, only those
/// are named. When none is, the recipe's tool (if it has one) is named too. The station is not in `inputs` and is never named.
fn recipe_needs(recipe: Recipe, lacking: &[Kind]) -> Vec<(Kind, u16)> {
    let info = recipe.info();
    if !lacking.is_empty() {
        return info.inputs.iter().copied().filter(|(k, _)| lacking.contains(k)).collect();
    }
    let mut all = info.inputs.to_vec();
    if let Some(tool) = info.tool {
        all.push((tool, 1));
    }
    all
}

/// The message of a recipe's needs: one "You need ..." statement per input, joined into one answer when there are several
/// (`asserted_together` keeps every statement in one message, so no input is dropped).
fn recipe_message(recipe: Recipe, lacking: &[Kind]) -> Option<Message> {
    let mut statements = Vec::new();
    for (k, n) in recipe_needs(recipe, lacking) {
        statements.push(statement("Need", vec![(Role::Agent, Ent::Addressee), (Role::Theme, input_ent(k, n)?)])?);
    }
    if statements.len() == 1 {
        return statements.pop();
    }
    let plans = statements.iter().map(|m| lingua::english::speech::plan_of_message(m, Register::Plain)).collect::<Option<Vec<SpeechPlan>>>()?;
    lingua::english::speech::asserted_together(&plans)
}

/// The resident of a kind of person, if the town has one.
fn resident(g: &Ground, kind: GraphNode) -> Option<PersonId> {
    g.sim.world().people.iter().find(|p| trade_entry(&p.trade) == Some(kind)).map(|p| p.id)
}

/// The answer to a question about work as a message, with what it rests on. `me` is the one asked.
pub(crate) fn answer(work: Work, me: PersonId, g: &Ground) -> Option<(Message, Basis)> {
    let gr = graph();
    match work {
        Work::Who(act) => {
            if !gr.act_spec(act).is_some_and(|a| a.0 == "make") {
                return None;
            }
            let thing = ent(gr, gr.fixed(act, "result")?, false)?;
            let kind = gr.doer_of(&gr.resolve(act))?;
            let (agent, basis) = match resident(g, kind) {
                Some(id) if id == me => (Ent::Speaker, Basis::SelfModel),
                Some(id) => (Ent::Person(id.0), Basis::World("frames")),
                None => (ent(gr, kind, true)?, Basis::World("frames")),
            };
            Some((statement("Make", vec![(Role::Agent, agent), (Role::Theme, thing)])?, basis))
        }
        Work::Needs(act) => {
            gr.act_spec(act)?;
            if let Some(recipe) = recipe_of(gr, act) {
                return Some((recipe_message(recipe, &lacking_of(recipe, me, g)?)?, Basis::World("frames")));
            }
            let r = gr.resolve(act);
            let tool = r.roles.iter().find(|x| (x.role == "instrument" || x.role == "by") && x.sure).and_then(|x| x.cand.first().copied());
            let needed = r.value("material").or(tool)?;
            Some((statement("Need", vec![(Role::Agent, Ent::Addressee), (Role::Theme, ent(gr, needed, false)?)])?, Basis::World("frames")))
        }
        Work::TradeNeeds(act, theme) => {
            let resolved = gr.resolve(act);
            let (frame, actor) = gr.contract_view(&resolved)?;
            let good = frame.contract.requires.iter().find_map(|rule| {
                let worldgraph::source::Condition::Owns { actor: owner, object } = rule else { return None };
                if *owner != actor { return None; }
                let role = &frame.roles[*object];
                if role.name == "theme" {
                    theme.filter(|&n| role.ty.iter().any(|ty| gr.under(n, ty)))
                } else {
                    resolved.value(&role.name)
                }
            })?;
            Some((statement("Need", vec![(Role::Agent, Ent::Addressee), (Role::Theme, ent(gr, good, false)?)])?, Basis::World("frames")))
        }
        Work::Origin(thing) => {
            let act = act_making(gr, thing)?;
            let kind = gr.doer_of(&gr.resolve(act))?;
            let mut roles = vec![(Role::Agent, ent(gr, kind, true)?), (Role::Theme, ent(gr, thing, false)?)];
            if let Some(m) = gr.fixed(act, "material") {
                roles.push((Role::Source, ent(gr, m, false)?));
            }
            if let Some(p) = gr.fixed(act, "place") {
                roles.push((Role::Place, ent(gr, p, true)?));
            }
            Some((statement("Make", roles)?, Basis::World("frames")))
        }
    }
}

/// The inputs of the recipe that those `making::missing` finds lacking at the place the one asked works.
fn lacking_of(recipe: Recipe, me: PersonId, g: &Ground) -> Option<Vec<Kind>> {
    Some(match g.living {
        Some(l) => missing(l, recipe, g.sim.world().people.get(me.index())?.work, me),
        None => Vec::new(),
    })
}

/// The plan of what a recipe needs: "You need flour." for one input, the statements linked with "and" for several (the
/// message of the answer is a conjunction, which the adapter has no plan for, so the writer is given the statements).
fn recipe_plan(recipe: Recipe, lacking: &[Kind], reg: Register) -> Option<SpeechPlan> {
    use lingua::english::say::{Np, Say};
    let mut says = Vec::new();
    for (k, _) in recipe_needs(recipe, lacking) {
        says.push(Say::new(lingua::english::Act::Assert, lingua::english::Concept::Need)
            .agent(Np::Addressee).thing(Np::Bare(concept_of(k)?)));
    }
    let mut rest = says.split_off(1.min(says.len()));
    let first = says.pop()?;
    let say = if rest.is_empty() { first } else { first.link(lingua::mcl::Op::And, std::mem::take(&mut rest), None) };
    Some(say.register(reg).plan())
}

/// The plan of the answer to a work, worded from its message by the game's writer.
pub(crate) fn plan(work: Work, me: PersonId, g: &Ground, reg: Register) -> Option<(SpeechPlan, Basis)> {
    if let Work::Needs(act) = work {
        if let Some(recipe) = recipe_of(graph(), act) {
            graph().act_spec(act)?;
            return Some((recipe_plan(recipe, &lacking_of(recipe, me, g)?, reg)?, Basis::World("frames")));
        }
    }
    let (m, basis) = answer(work, me, g)?;
    Some((lingua::english::speech::plan_of_message(&m, reg)?, basis))
}

/// The answer to a line the reader read: `m` is its message. `None` for any other question.
pub(crate) fn read_reply(m: &Message, me: PersonId, g: &Ground, reg: Register) -> Option<(SpeechPlan, Basis)> {
    plan(from_message(m)?, me, g, reg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph_view::fixture::fx;
    use lingua::english::say::{Np, Say};
    use lingua::english::{Act, Concept, Engine, LanguageContext, LanguageEngine, Wh};

    fn cx() -> LanguageContext {
        LanguageContext::everything()
    }

    fn bread_act() -> GraphNode {
        let g = graph();
        act_making(g, legend_entry(legend::concept("Bread").unwrap()).unwrap()).expect("an activity of the frame make that makes bread")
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
        let plan = lingua::english::speech::plan_of_message(m, Register::Plain).expect("a plan");
        let text = Engine.realize(&plan, &cx()).text;
        let back = Engine.analyze(&text, &cx()).readings.first().map(|r| lingua::english::speech::heard(r).0);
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
                Engine.realize(&p, &cx()).text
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
            assert_eq!(back.map(|b| b.spell()), Some(m.spell()), "{text}");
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
        // every core output is made by one recipe only, so the core keeps the recipe it had for each of them
        for r in Recipe::all() {
            for &(k, _) in r.info().outputs {
                let makers = Recipe::all().filter(|x| x.info().outputs.iter().any(|&(o, _)| o == k)).count();
                assert_eq!(makers, 1, "{k:?} is made by {makers} recipes: the output no longer tells an activity's recipe");
            }
        }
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
        let text = Engine.realize(&recipe_plan(Recipe::Bake, &[], Register::Plain).expect("a plan"), &cx()).text;
        assert!(text.contains("flour") && text.contains("wood"), "{text}");
        assert!(!text.contains("oven"), "{text}");
    }

    #[test]
    fn a_baker_without_wood_is_told_of_wood_and_not_of_flour() {
        let m = recipe_message(Recipe::Bake, &[Kind::Wood]).expect("a message");
        assert!(m.validate().is_ok());
        let text = Engine.realize(&recipe_plan(Recipe::Bake, &[Kind::Wood], Register::Plain).expect("a plan"), &cx()).text;
        assert!(text.contains("wood") && !text.contains("flour"), "{text}");
    }

    #[test]
    fn a_recipe_with_a_tool_names_the_tool_only_when_nothing_is_lacking() {
        assert_eq!(recipe_needs(Recipe::Saw, &[]), vec![(Kind::Wood, 2), (Kind::Saw, 1)]);
        assert_eq!(recipe_needs(Recipe::Saw, &[Kind::Wood]), vec![(Kind::Wood, 2)]);
    }
}
