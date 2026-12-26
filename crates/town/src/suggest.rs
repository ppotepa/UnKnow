//! Lines the visitor can say to a resident and be answered: offered at the talk box, sent as typed lines.
use kernel::PersonId;
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::Register;
use lingua::mcl::dict::{self, Rel};
use lingua::mcl::{legend, Ent, Message, Node, Source};
use lingua::say::{Np, Say};
use lingua::speech_plan::{LanguageContext, SpeechPlan};
use overmind::Society;
use sim::Sim;

use crate::answers::news;
use crate::player_facts::{question_plan, Kind};
use crate::speech::{default_tongue, Ground};
use crate::{Board, Life};

/// The most lines offered at once.
const MOST: usize = 4;

/// What an offered line is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Topic {
    Greet,
    Person,
    Place,
    Work,
    Trouble,
    News,
    Legend,
    Wares,
    King,
    Trade,
    Home,
    Need,
    Farewell,
}

/// One line to offer: its words and what they mean.
#[derive(Clone, Debug)]
pub struct Suggestion {
    pub topic: Topic,
    pub text: String,
    pub message: Message,
}

/// The names a line speaks of.
pub fn names_in(plan: &SpeechPlan) -> Vec<String> {
    default_tongue().said(plan).0.names
}

/// At most four lines `me` can say to `to` now. `named` holds the names of the last reply, `met` says whom the
/// visitor knows. Reads only.
#[allow(clippy::too_many_arguments)]
pub fn suggestions(life: &Life, sim: &Sim, soc: &Society, _board: &Board, me: PersonId, to: PersonId, named: &[String], met: &dyn Fn(PersonId) -> bool) -> Vec<Suggestion> {
    let world = sim.world();
    let Some(person) = world.people.get(to.index()) else { return Vec::new() };
    let g = Ground { sim, soc, needs: life.needs.as_ref(), living: life.living.as_ref(), projects: &life.projects, stands: life.chat_stands(sim), quote: None, requests: &life.requests };
    let ask = news::Ask { me: to, asker: me, now: sim.now(), reg: Register::Plain, g: &g, mentioned: &[] };
    let held = soc.minds.held_of(to);
    let talking = life.chat.engaged(to) == Some(me);
    let mut out = Vec::new();
    if !talking {
        out.extend(worded(Topic::Greet, Say::bare(Act::Greet).plan()));
    }

    // Someone the last reply named and the visitor has not met.
    let stranger = named.iter().find_map(|n| {
        let p = world.people.iter().find(|p| p.name == *n || p.name.split_whitespace().next() == Some(n.as_str()))?;
        (p.id != to && !met(p.id)).then(|| p.name.split_whitespace().next()).flatten()
    });
    if let Some(first) = stranger {
        out.extend(spelled(Topic::Person, "AskWh", &format!("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En name:0 | n2 En asked | names {first}")));
    }
    // A place the last reply named.
    if let Some(place) = named.iter().find_map(|n| world.places.iter().find(|p| p.name == *n)) {
        let kind = legend::name_of(crate::concepts::mcl_of_place_kind(place.kind));
        out.extend(spelled(Topic::Place, "AskWh", &format!("n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D {kind} given | n2 En asked")));
    }
    if news::work_request(&ask).is_some() {
        out.extend(spelled(Topic::Work, "AskIf", "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Work | n2 En unknown"));
    }
    let ruin = held.iter().any(|h| h.claim.gist().verb == "Ruin" && h.claim.gist().mode == world::Stance::Fact);
    if sim.trouble().is_some() && ruin {
        out.extend(spelled(Topic::Trouble, "AskIf", "n0 Ev Have agent:n1 theme:n2 t:now | n1 En unknown | n2 En D Trouble"));
    }
    if news::another(&ask, lingua::asked::Notice::News, &[]).is_some() {
        out.extend(spelled(Topic::News, "AskWh", "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D News given | n2 En asked"));
    }
    if held.iter().any(|h| h.claim.message().source == Source::Legend) {
        out.extend(spelled(Topic::Legend, "AskIf", "n0 Ev Know agent:n1 topic:n2 t:now a:state | n1 En addressee | n2 En D Legend q:Plural"));
    }

    if crate::concepts::mcl_of_trade(&person.trade).is_some_and(|c| !dict::inverse(c, Rel::SoldBy).is_empty()) {
        out.extend(worded(Topic::Wares, Say::new(Act::AskWh(Wh::What), Concept::Sell).agent(Np::Addressee).thing(Np::Asked).plan()));
    }
    let king = legend::concept("King");
    let knows_king = held.iter().any(|h| h.claim.message().nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if Some(*concept) == king)));
    if knows_king {
        out.extend(worded(Topic::King, Say::new(Act::AskWh(Wh::Who), Concept::Be).agent(Np::Asked).thing(Np::The(Concept::King)).plan()));
    }
    for (topic, kind) in [(Topic::Trade, Kind::Trade), (Topic::Home, Kind::Origin), (Topic::Need, Kind::Need)] {
        out.extend(question_plan(kind).and_then(|plan| worded(topic, plan)));
    }
    if talking {
        out.extend(worded(Topic::Farewell, Say::bare(Act::Farewell).plan()));
    }
    out.truncate(MOST);
    out
}

/// The line that words a plan, kept when it reads back as the same act about the same event.
fn worded(topic: Topic, plan: SpeechPlan) -> Option<Suggestion> {
    let tongue = default_tongue();
    let cx = LanguageContext::everything();
    let text = tongue.realize(&plan, &cx).text;
    let analysis = tongue.analyze(&text, &cx);
    let read = &analysis.readings.first()?.utt;
    let same = read.act == plan.utt.act && read.content.as_ref().map(|c| c.pred) == plan.utt.content.as_ref().map(|c| c.pred);
    same.then(|| Suggestion { topic, text, message: tongue.said(&plan).0 })
}

/// The line that words a message given in its text form, kept when it reads back as the same message.
fn spelled(topic: Topic, act: &str, body: &str) -> Option<Suggestion> {
    let message = Message::parse(&format!("mcl1 {act} sp:speaker ad:addressee c:DontKnow s:None | {body}")).ok()?;
    let tongue = default_tongue();
    let cx = LanguageContext::everything();
    let plan = tongue.plan_of(&message, Register::Plain)?;
    let text = tongue.realize(&plan, &cx).text;
    let analysis = tongue.analyze(&text, &cx);
    let read = tongue.heard(analysis.readings.first()?).0;
    (read.canonical() == message.canonical()).then_some(Suggestion { topic, text, message })
}
