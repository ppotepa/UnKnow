//! A line that asks in other words what the town answers under a plainer question: it is put as that question before any
//! source is asked ("I am looking for Bedre." is "Where is Bedre?", "How much do you want for it?" is "How much is it?").
//! Only typed messages are looked at, never the words.
use kernel::PersonId;
use lingua::marks::Register;
use lingua::mcl::{dict, legend, Act, Aspect, Attrs, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Tense};
use lingua::speech_plan::Reading;

use crate::speech::Ground;

/// One event of the line with its roles at hand.
struct Line<'a> {
    m: &'a Message,
    name: &'static str,
    roles: &'a [(Role, NodeId)],
    attrs: &'a Attrs,
}

impl Line<'_> {
    fn id(&self, r: Role) -> Option<NodeId> {
        self.roles.iter().find(|(x, _)| *x == r).map(|(_, id)| *id)
    }

    fn at(&self, r: Role) -> Option<&Ent> {
        match self.m.nodes.get(usize::from(self.id(r)?.0))? {
            Node::En(e) => Some(e),
            _ => None,
        }
    }

    fn is(&self, r: Role, e: &Ent) -> bool {
        self.at(r) == Some(e)
    }

    fn kind(&self, r: Role) -> Option<&'static str> {
        match self.at(r)? {
            Ent::Desc { concept, .. } | Ent::Kind(concept) => Some(legend::name_of(*concept)),
            _ => None,
        }
    }

    fn past(&self) -> bool {
        matches!(self.attrs.tense, Some((Tense::Past, _)))
    }
}

/// A new line of one event, its participants taken from `m` or given.
struct Put {
    m: Message,
}

impl Put {
    fn new(from: &Message, act: Act, event: &str, attrs: Attrs) -> Option<Put> {
        let certainty = lingua::mcl::Certainty::DontKnow;
        let nodes = vec![Node::Ev { concept: legend::concept(event)?, roles: Vec::new(), attrs }];
        Some(Put { m: Message { act, certainty, nodes, ..from.clone() } })
    }

    fn node(&mut self, n: Node) -> Option<NodeId> {
        self.m.nodes.push(n);
        Some(NodeId(u8::try_from(self.m.nodes.len() - 1).ok()?))
    }

    fn role(mut self, r: Role, e: Ent) -> Option<Put> {
        let id = self.node(Node::En(e))?;
        if let Some(Node::Ev { roles, .. }) = self.m.nodes.first_mut() {
            roles.push((r, id));
        }
        Some(self)
    }

    /// The participant `id` of the line it is taken from, with what it hangs on.
    fn taken(mut self, r: Role, from: &Message, id: NodeId) -> Option<Put> {
        let id = self.copy(from, id)?;
        if let Some(Node::Ev { roles, .. }) = self.m.nodes.first_mut() {
            roles.push((r, id));
        }
        Some(self)
    }

    fn copy(&mut self, from: &Message, id: NodeId) -> Option<NodeId> {
        let mut n = from.nodes.get(usize::from(id.0))?.clone();
        match &mut n {
            Node::En(Ent::Desc { of: Some(o), .. }) => *o = self.copy(from, *o)?,
            Node::Ev { roles, .. } => {
                for (_, id) in roles {
                    *id = self.copy(from, *id)?;
                }
            }
            Node::Op { args, .. } => {
                for id in args {
                    *id = self.copy(from, *id)?;
                }
            }
            _ => {}
        }
        self.node(n)
    }

    /// The clause `id` of a line as a question of its own: an open one when it asks for a role, else whether it is so.
    fn clause(from: &Message, id: NodeId) -> Option<Message> {
        Put::clause_of(from, id, true)
    }

    /// The same, where a participant nobody named is the word asked only when `opens`: after "what you ..." it is, after "do you
    /// think that she ..." it is one spoken of and not known.
    fn clause_of(from: &Message, id: NodeId, opens: bool) -> Option<Message> {
        let certainty = lingua::mcl::Certainty::DontKnow;
        // the root comes first: what the copy lays down after it is moved behind it
        let mut put = Put { m: Message { act: Act::AskIf, certainty, nodes: Vec::new(), ..from.clone() } };
        let root = put.copy(from, id)?;
        let last = put.m.nodes.len() - 1;
        if usize::from(root.0) != last {
            return None;
        }
        let moved = |id: &mut NodeId| id.0 += 1;
        for n in &mut put.m.nodes {
            match n {
                Node::En(Ent::Desc { of: Some(o), .. }) => moved(o),
                Node::Ev { roles, .. } => roles.iter_mut().for_each(|(_, id)| moved(id)),
                Node::Op { args, .. } => args.iter_mut().for_each(moved),
                _ => {}
            }
        }
        put.m.nodes.rotate_right(1);
        put.m.open_the_slot_left(opens);
        if put.m.nodes.contains(&Node::En(Ent::Asked)) {
            put.m.act = Act::AskWh;
        }
        put.done()
    }

    fn done(self) -> Option<Message> {
        let m = self.m.canonical();
        m.validate().ok()?;
        Some(m)
    }
}

/// A clause that stands as a question of its own.
trait Clause {
    fn open_the_slot_left(&mut self, opens: bool);
}

impl Clause for Message {
    /// "... what you sell": the word asked of the clause stands in it as the one participant left open; and the future of a wish is
    /// the wish's, not the clause's, unless the clause names its time.
    fn open_the_slot_left(&mut self, opens: bool) {
        let open: Vec<usize> = match self.nodes.first_mut() {
            Some(Node::Ev { roles, attrs, .. }) => {
                if matches!(attrs.tense, Some((Tense::Future, _))) && !roles.iter().any(|(r, _)| *r == Role::Time) {
                    attrs.tense = NOW.tense;
                }
                roles.iter().map(|(_, id)| usize::from(id.0)).collect()
            }
            _ => return,
        };
        let left: Vec<usize> = open.into_iter().filter(|i| opens && self.nodes.get(*i) == Some(&Node::En(Ent::Unknown))).collect();
        if let ([one], false) = (left.as_slice(), self.nodes.contains(&Node::En(Ent::Asked))) {
            self.nodes[*one] = Node::En(Ent::Asked);
        }
    }
}

const NOW: Attrs = Attrs { tense: Some((Tense::Now, None)), ..Attrs::NONE };
const STATE: Attrs = Attrs { aspect: Some(Aspect::State), ..NOW };

fn plain(name: &str) -> Option<Ent> {
    Some(Ent::Desc { concept: legend::concept(name)?, count: None, qualities: Vec::new(), of: None, given: false })
}

/// "What do you know about X?"
fn known_of(m: &Message, id: NodeId) -> Option<Message> {
    let mut put = Put::new(m, Act::AskWh, "Know", STATE)?.role(Role::Agent, Ent::Addressee)?;
    let what = put.copy(m, id)?;
    let asked = put.node(Node::En(Ent::Asked))?;
    let is = put.node(Node::Ev { concept: legend::concept("Be")?, roles: vec![(Role::Theme, what), (Role::Quality, asked)], attrs: STATE })?;
    if let Some(Node::Ev { roles, .. }) = put.m.nodes.first_mut() {
        roles.push((Role::Topic, is));
    }
    put.done()
}

/// A question of a participant alone, as the state asks it: "Where is X?" (`Place`), "What is the name of X?" (`Quality`).
fn asked_of(m: &Message, id: NodeId, role: Role) -> Option<Message> {
    Put::new(m, Act::AskWh, "Be", STATE)?.taken(Role::Theme, m, id)?.role(role, Ent::Asked)?.done()
}

/// "I'd like to hear the news.", "I want to know who rules the town.", "I wonder what you sell.": a wish of the speaker to learn is
/// the question of what is to be learnt. A clause is that question; a ware one would see is asked for as wares are, a person or
/// a place where it is; what belongs to another thing (its name, its price) and the news are asked after, and of anything else
/// what is known of it.
fn wished(m: &Message) -> Option<Message> {
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    let plainer = |q: Message| question(&q).unwrap_or(q);
    let mine = |id: &NodeId| node(*id) == Some(&Node::En(Ent::Speaker));
    let learning = match m.nodes.first()? {
        // "I want to know if you sell bread.": the condition of the wish is what is asked
        Node::Op { op: Op::If(_), args } => {
            let wish = args.get(1).and_then(|w| node(*w));
            let learnt = match wish? {
                Node::Op { op: Op::Wants, args } if args.first().is_some_and(mine) => node(*args.get(1)?)?,
                _ => return None,
            };
            let open = matches!(learnt, Node::Ev { concept, roles, .. } if legend::name_of(*concept) == "Know"
                && roles.iter().any(|(r, id)| *r == Role::Topic && node(*id) == Some(&Node::En(Ent::Unknown))));
            return (m.act == Act::Assert && open).then(|| Put::clause(m, *args.first()?)).flatten().map(plainer);
        }
        Node::Op { op: Op::Wants, args } if args.first().and_then(|a| node(*a)) == Some(&Node::En(Ent::Speaker)) => node(*args.get(1)?)?,
        wonder @ Node::Ev { concept, .. } if legend::name_of(*concept) == "Wonder" => wonder,
        _ => return None,
    };
    let (concept, roles, attrs) = match learning {
        Node::Ev { concept, roles, attrs } => (concept, roles, attrs),
        Node::Op { op: Op::Knows, args } if m.act == Act::Assert && args.first().is_some_and(mine) => return Put::clause(m, *args.get(1)?).map(plainer),
        _ => return None,
    };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    if m.act != Act::Assert || attrs.negative || l.past() || !l.is(Role::Agent, &Ent::Speaker) || !matches!(l.name, "Know" | "Hear" | "See" | "Wonder") {
        return None;
    }
    let id = l.id(Role::Topic).or_else(|| l.id(Role::Theme))?;
    match node(id)? {
        Node::Ev { .. } | Node::Op { .. } => Put::clause(m, id).map(plainer),
        Node::En(Ent::Unknown | Ent::Asked | Ent::Speaker) | Node::Nu { .. } | Node::Nx { .. } => None,
        Node::En(e) => match e {
            Ent::Desc { concept, .. } if l.name == "See" && crate::concepts::item_of_mcl(*concept).is_some() =>
                Put::new(m, Act::AskIf, "Sell", NOW)?.role(Role::Agent, Ent::Addressee)?.role(Role::Theme, plain(legend::name_of(*concept))?)?.done(),
            _ if l.name == "See" => asked_of(m, id, Role::Place),
            // the price of a ware is what it costs
            Ent::Desc { concept, of: Some(ware), .. } if legend::name_of(*concept) == "Price" =>
                Put::new(m, Act::AskWh, "Cost", STATE)?.taken(Role::Theme, m, *ware)?.role(Role::Amount, Ent::Asked)?.done(),
            Ent::Desc { concept, .. } if legend::name_of(*concept) == "Price" =>
                Put::new(m, Act::AskWh, "Cost", STATE)?.role(Role::Theme, Ent::Unknown)?.role(Role::Amount, Ent::Asked)?.done(),
            _ => asked_of(m, id, Role::Quality),
        },
    }
}

/// "What do you sell?"
fn wares_of(m: &Message) -> Option<Message> {
    Put::new(m, Act::AskWh, "Sell", NOW)?.role(Role::Agent, Ent::Addressee)?.role(Role::Theme, Ent::Asked)?.done()
}

/// Whether the world's files have a trade that sells or makes the kind.
fn dealt_in(kind: Concept) -> bool {
    let g = worldgraph::graph();
    let Some(worldgraph::Named::Concept(ware)) = g.named("legend", legend::name_of(kind)) else { return false };
    g.rels.iter().any(|r| (r.r == "sells" || r.r == "makes") && r.b == ware)
}

/// "What's the news?"
fn news_of(m: &Message) -> Option<Message> {
    let news = Ent::Desc { concept: legend::concept("News")?, count: None, qualities: Vec::new(), of: None, given: true };
    Put::new(m, Act::AskWh, "Be", STATE)?.role(Role::Theme, news)?.role(Role::Quality, Ent::Asked)?.done()
}

/// "What do you like doing when work is done?": a pastime is what one does when nothing has to be done, so the hour adds nothing.
fn at_leisure(m: &Message) -> Option<Message> {
    let Node::Op { op: Op::After, args } = m.nodes.first()? else { return None };
    let Node::Ev { concept, roles, attrs } = m.nodes.get(usize::from(args.first()?.0))? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    if l.name != "Be" || l.past() || l.kind(Role::Quality) != Some("Pastime") || !l.is(Role::Theme, &Ent::Asked) {
        return None;
    }
    Put::clause_of(m, *args.first()?, true)
}

/// "Who sells X?": the kind alone, whoever has it.
fn seller_of(m: &Message, kind: Concept) -> Option<Message> {
    let ware = Ent::Desc { concept: kind, count: None, qualities: Vec::new(), of: None, given: false };
    Put::new(m, Act::AskWh, "Sell", NOW)?.role(Role::Agent, Ent::Asked)?.role(Role::Theme, ware)?.done()
}

/// "What kind of wood do you sell?" as the question of the role the noun has in the clause ("What do you sell?"), and the kind the
/// noun restricts the answer to.
pub(crate) fn unwrapped(m: &Message) -> Option<(Message, Concept)> {
    let node = |id: &NodeId| m.nodes.get(usize::from(id.0));
    let Some(Node::Op { op: Op::Rel, args }) = m.nodes.first() else { return None };
    let [what, clause] = args.as_slice() else { return None };
    let (Node::Ev { concept: be, roles: said, .. }, Node::Ev { concept, roles, attrs }) = (node(what)?, node(clause)?) else { return None };
    let at = |r: Role| said.iter().find(|(x, _)| *x == r).map(|(_, id)| *id);
    let noun = at(Role::Theme)?;
    if m.act != Act::AskWh || attrs.negative || legend::name_of(*be) != "Be" || node(&at(Role::Quality)?) != Some(&Node::En(Ent::Asked)) {
        return None;
    }
    let Node::En(Ent::Desc { concept: kind, of: None, .. }) = node(&noun)? else { return None };
    let mut put = Put::new(m, Act::AskWh, legend::name_of(*concept), *attrs)?;
    let mut asked = 0;
    for (role, id) in roles {
        put = if *id == noun {
            asked += 1;
            put.role(*role, Ent::Asked)?
        } else if matches!(node(id)?, Node::En(_) | Node::Nu { .. }) {
            put.taken(*role, m, *id)?
        } else {
            return None;
        };
    }
    (asked == 1).then(|| put.done()).flatten().map(|plain| (plain, *kind))
}

/// "Who do you live with?"
fn with_whom(m: &Message) -> Option<Message> {
    Put::new(m, Act::AskWh, "Live", STATE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Place, Ent::Unknown)?.role(Role::Side, Ent::Asked)?.done()
}

/// The entry of the world's files a thing is of, and the kind alone, whichever of it was named.
pub(crate) fn kind_of(thing: &Ent) -> Option<(worldgraph::NodeId, Ent)> {
    let files = worldgraph::graph();
    match thing {
        Ent::Entry(key) => Some((files.by_key(*key)?, thing.clone())),
        Ent::Desc { concept, of: None, .. } | Ent::Kind(concept) => match files.named("legend", legend::name_of(*concept))? {
            worldgraph::Named::Concept(n) => Some((n, plain(legend::name_of(*concept))?)),
            _ => None,
        },
        _ => None,
    }
}

/// "When does the market open?", "When do you open?": the place whose hours are asked, and which of them.
pub(crate) fn hours_asked(m: &Message) -> Option<(lingua::concepts::Concept, lingua::asked::Hours)> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    let when = match l.name {
        "BusinessOpen" | "Open" => lingua::asked::Hours::Opening,
        "BusinessClose" | "Close" => lingua::asked::Hours::Closing,
        _ => return None,
    };
    if m.act != Act::AskWh || attrs.negative || l.past() || attrs.modality != Modality::None || !l.is(Role::Time, &Ent::Asked) {
        return None;
    }
    if l.is(Role::Agent, &Ent::Addressee) || l.is(Role::Theme, &Ent::Addressee) {
        return Some((lingua::concepts::Concept::Work, when));
    }
    [Role::Agent, Role::Theme].into_iter().find_map(|r| match l.at(r)? {
        Ent::Desc { concept, of: None, .. } if !crate::concepts::place_kinds_of_mcl(*concept).is_empty() => lingua::concepts::from_mcl(*concept),
        _ => None,
    }).map(|place| (place, when))
}

/// "Do you walk to the shrine?": going somewhere, said of the present with no day, is what one does as a habit.
pub(crate) fn as_habit(m: &Message) -> Option<Message> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    let now = matches!(attrs.tense, Some((Tense::Now, _))) && attrs.aspect.is_none() && attrs.modality == Modality::None && !attrs.negative;
    // "every morning" says when, not another thing
    let hours = usize::from(l.kind(Role::Time).and_then(crate::answers::plans::part_range).is_some() || matches!(l.kind(Role::Time), Some("Day" | "Week")));
    if m.act != Act::AskIf || !now || !matches!(l.name, "Go" | "Walk" | "Come") || !l.is(Role::Agent, &Ent::Addressee)
        || !matches!(l.at(Role::Goal)?, Ent::Desc { .. } | Ent::Name(_) | Ent::Place(_)) || crate::answers::extra::core(m, roles) != 2 + hours {
        return None;
    }
    Put::new(m, Act::AskIf, "Go", Attrs { aspect: Some(Aspect::Habit), ..NOW })?.role(Role::Agent, Ent::Addressee)?.taken(Role::Goal, m, l.id(Role::Goal)?)?.done()
}

/// "What is X used for?", or "What does X make?" of a kind the files give no use but something it makes.
fn use_of(m: &Message, l: &Line, core: usize) -> Option<Message> {
    let thing = l.at(Role::Theme).or_else(|| l.at(Role::Patient))?;
    let files = worldgraph::graph();
    let (entry, kind) = kind_of(thing)?;
    if files.linked(entry, "used_for").is_empty() {
        let made = files.node(entry).eff.iter().any(|&(f, w)| w > 0 && files.feats[usize::from(f)].dim == "makes");
        return made.then(|| Put::new(m, Act::AskWh, "Make", NOW)?.role(Role::Agent, kind)?.role(Role::Theme, Ent::Asked)?.done()).flatten();
    }
    // said plainly already
    if l.name == "Use" && l.at(Role::Agent) == Some(&Ent::Unknown) && l.at(Role::Theme) == Some(&kind) && core == 3 {
        return None;
    }
    Put::new(m, Act::AskWh, "Use", NOW)?.role(Role::Agent, Ent::Unknown)?.role(Role::Theme, kind)?.role(Role::Purpose, Ent::Asked)?.done()
}

/// Whether what is called safe or dangerous is going about in the town. A road, a forest or another place asked about by
/// itself is answered of that place.
fn over_the_ways(m: &Message, l: &Line) -> bool {
    let place = |e: &Ent| match e {
        Ent::Place(_) => true,
        Ent::Desc { concept, .. } | Ent::Kind(concept) => legend::name_of(*concept) == "Road" || legend::get(*concept).is_some_and(|c| c.class == legend::Class::Place),
        _ => false,
    };
    let going = |id: NodeId| match m.nodes.get(usize::from(id.0)) {
        Some(Node::Ev { concept, roles, .. }) => legend::signature(*concept).needs.iter().flatten().chain(&legend::signature(*concept).may).any(|r| matches!(r, Role::Goal | Role::Place))
            && roles.iter().all(|(r, id)| *r == Role::Agent || matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(e)) if place(e) || *e == Ent::Unknown || matches!(e, Ent::Desc { concept, .. } if legend::get(*concept).is_some_and(|x| x.class == legend::Class::Time)))),
        _ => false,
    };
    l.id(Role::Topic).is_some_and(going)
}

/// People of no kind in particular and none that were spoken of.
fn at_large(e: &Ent) -> bool {
    matches!(e, Ent::Kind(_)) || matches!(e, Ent::Desc { count: None, of: None, given: false, .. })
}

/// Whether the noun of "what kind of X" says no more than the clause does: a thing at the top of the files' kinds, or an
/// activity under an event that stands over every deed ("What work do you do?").
fn says_no_more(kind: Concept, plain: &Message) -> bool {
    let files = worldgraph::graph();
    let Some(worldgraph::Named::Concept(entry)) = files.named("legend", legend::name_of(kind)) else { return false };
    // "Which town do you come from?": a kind of place asked as a place is only where
    let as_a_place = matches!(plain.nodes.first(), Some(Node::Ev { roles, .. }) if roles.iter().any(|(r, id)| matches!(r, Role::Place | Role::Source | Role::Goal)
        && plain.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Asked))));
    if as_a_place && matches!(legend::name_of(kind), "Town" | "Place") {
        return true;
    }
    let over_deeds = matches!(plain.nodes.first(), Some(Node::Ev { concept, .. }) if crate::answers::query::general(*concept));
    let activity = |n| files.under(n, "activity");
    files.node(entry).parent.is_none() || over_deeds && (activity(entry) || files.linked(entry, "used_for").into_iter().any(activity))
}

/// What a person of a kind is wanted for by the world's files, as a thing one can need: "a helper" is help.
fn wanted_for(e: &Ent) -> Option<Ent> {
    let Ent::Desc { concept, of: None, given: false, .. } = e else { return None };
    if legend::get(*concept).map(|x| x.class) != Some(legend::Class::Person) {
        return None;
    }
    let files = worldgraph::graph();
    let Some(worldgraph::Named::Concept(entry)) = files.named("legend", legend::name_of(*concept)) else { return None };
    let thing = files.linked(entry, "used_for").into_iter().flat_map(|n| files.names_of("legend", n)).filter_map(legend::concept)
        .find(|c| legend::get(*c).map(|x| x.class) == Some(legend::Class::Thing))?;
    plain(legend::name_of(thing))
}

/// "Do you think Yora trusts me?": what the one asked thinks of a thing is asked by the question of the thing.
fn thought(m: &Message) -> Option<Message> {
    let Node::Op { op: Op::Believes, args } = m.nodes.first()? else { return None };
    let [who, what] = args.as_slice() else { return None };
    let yours = m.act == Act::AskIf && m.nodes.get(usize::from(who.0)) == Some(&Node::En(Ent::Addressee));
    yours.then(|| Put::clause_of(m, *what, false)).flatten()
}

/// "Do you need anyone to carry the grain?": whoever is needed for a work of the one asked is help. Not put as the plain question,
/// whose answer tells of any work there is: this asks of that work alone.
pub(crate) fn hand_needed(m: &Message) -> Option<Message> {
    let Node::Op { op: Op::SoThat, args } = m.nodes.first()? else { return None };
    let Node::Ev { concept, roles, attrs } = m.nodes.get(usize::from(args.first()?.0))? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    let anyone = l.at(Role::Theme).is_some_and(|e| at_large(e) && l.kind(Role::Theme) == Some("Person"));
    if m.act != Act::AskIf || attrs.negative || l.past() || l.name != "Need" || !l.is(Role::Agent, &Ent::Addressee) || !anyone {
        return None;
    }
    Put::new(m, Act::AskIf, "Need", STATE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Theme, plain("Help")?)?.done()
}

/// "Do you need a helper?", "Are you looking for a helper at the forge?": what the person is for is what is needed. A ware looked
/// for is needed too.
fn need_of(l: &Line) -> Option<Message> {
    let need = l.name == "Need";
    let sought = [Role::Theme, Role::Purpose, Role::Patient].into_iter().filter(|r| !need || *r == Role::Theme).find_map(|r| l.at(r))?;
    let ware = matches!(sought, Ent::Desc { concept, of: None, given: false, .. } if crate::concepts::item_of_mcl(*concept).is_some());
    let thing = wanted_for(sought).or_else(|| (!need && ware).then(|| sought.clone()))?;
    let put = Put::new(l.m, l.m.act, "Need", STATE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Theme, thing)?;
    match l.id(Role::Place) {
        Some(place) => put.taken(Role::Place, l.m, place)?.done(),
        None => put.done(),
    }
}

/// "Do you sell bread here?": where the one asked stands or lives narrows nothing they do, so the question is the one without it.
/// Not for an event whose own meaning has a place (to live, to be), nor where nothing but the place is asked of the subject.
fn without_here(m: &Message, here: Option<u32>) -> Option<Message> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    let now = matches!(attrs.tense, None | Some((Tense::Now, _))) && attrs.aspect != Some(Aspect::Done);
    if !matches!(m.act, Act::AskWh | Act::AskIf) || attrs.negative || !now || attrs.modality != Modality::None || !l.is(Role::Agent, &Ent::Addressee) {
        return None;
    }
    let close = match l.at(Role::Place)? {
        Ent::Unknown => true,
        Ent::Place(p) => here == Some(*p),
        Ent::Desc { concept, given: true, .. } => legend::name_of(*concept) == "Town",
        _ => false,
    };
    let own = legend::signature(*concept);
    if !close || own.needs.iter().flatten().chain(&own.may).any(|r| *r == Role::Place) || roles.len() < 3 {
        return None;
    }
    let mut put = Put::new(m, m.act, l.name, *attrs)?;
    for (role, id) in roles.iter().filter(|(r, _)| *r != Role::Place) {
        if !matches!(m.nodes.get(usize::from(id.0))?, Node::En(_) | Node::Nu { .. }) {
            return None;
        }
        put = put.taken(*role, m, *id)?;
    }
    put.done()
}

/// The plainer question the line asks, or none when it is said plainly already.
pub(crate) fn question(m: &Message) -> Option<Message> {
    if let Some((plain, kind)) = unwrapped(m) {
        return match plain.nodes.first() {
            // "Which house is yours?"
            Some(Node::Ev { concept, roles, .. }) if legend::name_of(*concept) == "Belong" => {
                let yours = roles.iter().any(|(r, id)| *r == Role::Recipient && plain.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee)));
                (yours && legend::name_of(kind) == "Home").then(|| {
                    Put::new(m, Act::AskWh, "Live", STATE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Place, Ent::Asked)?.done()
                }).flatten()
            }
            _ => says_no_more(kind, &plain).then(|| question(&plain).unwrap_or(plain)),
        };
    }
    if let Some(put) = thought(m) {
        return Some(question(&put).unwrap_or(put));
    }
    if let Some(put) = wished(m).or_else(|| at_leisure(m)) {
        return Some(put);
    }
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    if attrs.negative {
        return None;
    }
    let you = l.is(Role::Agent, &Ent::Addressee);
    let i = l.is(Role::Agent, &Ent::Speaker);
    let asked = |r: Role| l.is(r, &Ent::Asked);
    let of_yours = |r: Role, kind: &str| matches!(l.at(r), Some(Ent::Desc { concept, of: Some(of), .. })
        if legend::name_of(*concept) == kind && m.nodes.get(usize::from(of.0)) == Some(&Node::En(Ent::Addressee)));
    let ware = |r: Role| match l.at(r) {
        Some(Ent::Desc { concept, .. } | Ent::Kind(concept)) => Some(*concept),
        _ => None,
    };
    match (m.act, l.name) {
        // "I am looking for Bedre."
        (Act::Assert, "Look") if i && !l.past() && crate::answers::extra::core(m, roles) == 2 => {
            let theme = l.id(Role::Theme).or_else(|| l.id(Role::Patient))?;
            if matches!(m.nodes.get(usize::from(theme.0)), Some(Node::En(Ent::Unknown))) || l.kind(Role::Theme) == Some("Work") {
                return None;
            }
            Put::new(m, Act::AskWh, "Be", STATE)?.taken(Role::Theme, m, theme)?.role(Role::Place, Ent::Asked)?.done()
        }
        // "Where have you been all day?": where one was in the day that is still going on
        (Act::AskWh, "Be") if l.is(Role::Theme, &Ent::Addressee) && asked(Role::Place) && attrs.aspect == Some(Aspect::Done) => {
            Put::new(m, Act::AskWh, "Be", Attrs { tense: Some((Tense::Past, None)), ..STATE })?.role(Role::Theme, Ent::Addressee)?.role(Role::Place, Ent::Asked)?
                .role(Role::Time, plain("Today")?)?.done()
        }
        // "What would you do about the boar?": what is to be done about a beast is whether one dares to kill it
        (Act::AskWh, "Do") if you && !l.past() && asked(Role::Theme) && ware(Role::Patient).zip(legend::concept("Animal")).is_some_and(|(a, b)| dict::is_a(a, b)) => {
            Put::new(m, Act::AskIf, "Kill", Attrs { modality: Modality::Can, ..Attrs::NONE })?.role(Role::Agent, Ent::Addressee)?.taken(Role::Patient, m, l.id(Role::Patient)?)?.done()
        }
        // "Would you walk with me to the forge?": to go beside the one who asks is to come along
        (Act::Request | Act::AskIf, "Walk" | "Go" | "Run") if you && !l.past() && l.is(Role::Side, &Ent::Speaker) => {
            Put::new(m, Act::Propose, "Go", Attrs::NONE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Goal, Ent::Unknown)?.role(Role::Side, Ent::Speaker)?.done()
        }
        // "What's the food like at the tavern?": what is to be told of a thing at a place is how it is there
        (Act::Request, "Tell") if you && l.is(Role::Recipient, &Ent::Speaker) && l.at(Role::Place).is_some() && matches!(l.at(Role::Topic), Some(Ent::Desc { of: None, .. } | Ent::Kind(_) | Ent::Entry(_))) => {
            Put::new(m, Act::AskWh, "Be", STATE)?.taken(Role::Theme, m, l.id(Role::Topic)?)?.taken(Role::Place, m, l.id(Role::Place)?)?.role(Role::Quality, Ent::Asked)?.done()
        }
        // "What did you say about the well?": what one has to say of it is what one knows of it
        (Act::AskWh, "Say" | "Tell") if you && asked(Role::Topic) && matches!(l.at(Role::Recipient), Some(Ent::Desc { concept, .. })
            if legend::get(*concept).is_some_and(|e| matches!(e.class, legend::Class::Place | legend::Class::Thing | legend::Class::Material))) => known_of(m, l.id(Role::Recipient)?),
        // "Which town do you come from?"
        (Act::AskWh, "Come") if you && !l.past() && asked(Role::Source) => {
            Put::new(m, Act::AskWh, "Come", NOW)?.role(Role::Agent, Ent::Addressee)?.role(Role::Goal, Ent::Unknown)?.role(Role::Place, Ent::Asked)?.done()
        }
        // "What is barley grown for?", "What do people here use the well for?": what a kind of thing is for, whatever is done to it
        // and by whom, is its use; a beast that has none is kept for what it gives
        (Act::AskWh, _) if asked(Role::Purpose) && !l.past() && l.at(Role::Agent).is_none_or(|a| *a == Ent::Unknown || l.kind(Role::Agent) == Some("Person") && at_large(a)) => {
            use_of(m, &l, crate::answers::extra::core(m, roles))
        }
        // "Is it safe to walk the roads after dark?": the safety of going about in the town is that of the town
        (Act::AskIf, "Seem" | "Be" | "Feel") if !l.past() && matches!(l.kind(Role::Quality), Some("Safe" | "Dangerous")) && over_the_ways(m, &l) => {
            let town = Ent::Desc { concept: legend::concept("Town")?, count: None, qualities: Vec::new(), of: None, given: true };
            Put::new(m, Act::AskIf, "Be", STATE)?.role(Role::Theme, town)?.role(Role::Quality, plain(l.kind(Role::Quality)?)?)?.done()
        }
        // "How much do you pay for a day?"
        (Act::AskWh, "Pay") if you && !l.past() && asked(Role::Amount) && l.kind(Role::Time) == Some("Day") => {
            let job = Ent::Desc { concept: legend::concept("Job")?, count: None, qualities: Vec::new(), of: None, given: true };
            Put::new(m, Act::AskWh, "Pay", NOW)?.role(Role::Agent, job)?.role(Role::Amount, Ent::Asked)?.done()
        }
        // "Do you live near here?": near is no place of its own, so where one lives is the answer
        (Act::AskIf, "Live") if you && !l.past() && l.at(Role::Place) == Some(&Ent::Unknown) => {
            Put::new(m, Act::AskWh, "Live", STATE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Place, Ent::Asked)?.done()
        }
        // "Can I trust her?", "Would you trust her with a few coins?": the trust of the one asked is the answer
        (Act::AskIf | Act::Request, "Rely") if !l.past() && matches!(l.at(Role::Patient), Some(Ent::Name(_) | Ent::Person(_)))
            && (you && !(attrs.modality == Modality::None && crate::answers::extra::core(m, roles) == 2 && attrs.tense == NOW.tense) || l.is(Role::Agent, &Ent::Speaker) && attrs.modality == Modality::Can) => {
            Put::new(m, Act::AskIf, "Rely", NOW)?.role(Role::Agent, Ent::Addressee)?.taken(Role::Patient, m, l.id(Role::Patient)?)?.done()
        }
        // "Who lives with you?", "Who do you share the house with?"
        (Act::AskWh, "Live") if asked(Role::Agent) && !l.past() && (l.is(Role::Side, &Ent::Addressee) || of_yours(Role::Place, "Home")) => with_whom(m),
        (Act::AskWh, "Give") if you && !l.past() && asked(Role::Recipient) && l.kind(Role::Theme) == Some("Home") => with_whom(m),
        // "How did you spend yesterday?": a time spent is what was done in it
        (Act::AskWh, "Spend") if you && (asked(Role::Instrument) || asked(Role::Quality)) => {
            let put = Put::new(m, Act::AskWh, "Do", *attrs)?.role(Role::Agent, Ent::Addressee)?.role(Role::Theme, Ent::Asked)?;
            match l.id(Role::Time) {
                Some(time) => put.taken(Role::Time, m, time)?.done(),
                // "How do you spend your days?": days of one's own are any day
                None if l.kind(Role::Theme).and_then(legend::concept).and_then(legend::get).is_some_and(|e| e.class == legend::Class::Time) => put.done(),
                None => None,
            }
        }
        // "Who runs things around here?", "Who leads this place?": who is over the town holds its office
        (Act::AskWh, "Run" | "Lead" | "Manage" | "Rule") if asked(Role::Agent) && !l.past() && l.id(Role::Goal).is_none() && l.id(Role::Source).is_none()
            && [Role::Theme, Role::Patient].into_iter().all(|r| l.at(r).is_none_or(|e| *e == Ent::Unknown) || matches!(l.kind(r), Some("Town" | "Thing" | "Place"))) => {
            let office = Ent::Desc { concept: legend::concept("Mayor")?, count: None, qualities: Vec::new(), of: None, given: true };
            Put::new(m, Act::AskWh, "Be", STATE)?.role(Role::Theme, Ent::Asked)?.role(Role::Quality, office)?.done()
        }
        // "Where do people eat around here?": where anyone does a thing is where the one who asks can do it
        (Act::AskWh, _) if asked(Role::Place) && !l.past() && l.kind(Role::Agent) == Some("Person") && at_large(l.at(Role::Agent)?)
            && !legend::signature(*concept).needs.iter().flatten().any(|r| *r == Role::Place) => {
            let mut put = Put::new(m, Act::AskWh, l.name, *attrs)?.role(Role::Agent, Ent::Speaker)?;
            for (role, id) in roles.iter().filter(|(r, _)| *r != Role::Agent) {
                put = put.taken(*role, m, *id)?;
            }
            put.done()
        }
        // "How long have you been doing this?"
        (Act::AskWh, "Do") if you && asked(Role::Amount) && l.kind(Role::Time) == Some("Duration") => {
            Put::new(m, Act::AskWh, "Labour", Attrs { aspect: Some(Aspect::Done), ..NOW })?.role(Role::Agent, Ent::Addressee)?.role(Role::Place, Ent::Unknown)?
                .role(Role::Time, plain("Duration")?)?.role(Role::Amount, Ent::Asked)?.done()
        }
        // "Why do you stay at the inn so late?", "Why do you go to the mill?": why one is there
        (Act::AskWh, "Stay" | "Go" | "Come") if you && !l.past() && attrs.modality == Modality::None && asked(Role::Cause) => {
            let there = [Role::Place, Role::Goal].into_iter().find(|r| matches!(l.at(*r), Some(Ent::Name(_) | Ent::Place(_))))?;
            Put::new(m, Act::AskWh, "Be", STATE)?.role(Role::Theme, Ent::Addressee)?.taken(Role::Place, m, l.id(there)?)?.role(Role::Cause, Ent::Asked)?.done()
        }
        // "What's new around the square?", "Is anything else going on?": what is new, or goes on, is the news
        (Act::AskWh, "Be") if asked(Role::Theme) && !l.past() && l.kind(Role::Quality) == Some("New") => news_of(m),
        (Act::AskIf, "Go") if !l.past() && attrs.aspect == Some(Aspect::Ongoing) && l.is(Role::Agent, &Ent::Unknown) && l.at(Role::Goal).is_none_or(|e| *e == Ent::Unknown)
            && roles.iter().all(|(r, _)| matches!(r, Role::Agent | Role::Goal | Role::Place | Role::Time)) => news_of(m),
        // "Did you hear any gossip lately?"
        (Act::AskIf, "Hear" | "Know" | "Have") if you && [Role::Theme, Role::Topic].into_iter().any(|r| l.kind(r) == Some("News")) => {
            news_of(m)
        }
        // "Did you hear about the boar?", "Have you heard anything about my sister?"
        (Act::AskIf, "Hear") if you => match m.nodes.get(usize::from(l.id(Role::Topic)?.0))? {
            Node::En(Ent::Unknown | Ent::Asked) | Node::Ev { .. } | Node::Op { .. } | Node::Nx { .. } => None,
            _ => known_of(m, l.id(Role::Topic)?),
        },
        // "What do people say about Vad?"
        (Act::AskWh, "Say") if asked(Role::Topic) && l.kind(Role::Agent) == Some("Person") => known_of(m, l.id(Role::Recipient)?),
        // "How much do you want for the table?"
        (Act::AskWh, "Want") if you && asked(Role::Amount) => {
            Put::new(m, Act::AskWh, "Cost", STATE)?.taken(Role::Theme, m, l.id(Role::Theme)?)?.role(Role::Amount, Ent::Asked)?.done()
        }
        // "What is your best dish?"
        (Act::AskWh, "Be") if asked(Role::Quality) => match l.at(Role::Theme)? {
            // "Your house?", "Your wares?": what is one's own, asked alone, is where it is or what it is
            Ent::Desc { concept, of: Some(of), .. } if m.nodes.get(usize::from(of.0)) == Some(&Node::En(Ent::Addressee)) && legend::name_of(*concept) == "Home" =>
                Put::new(m, Act::AskWh, "Live", STATE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Place, Ent::Asked)?.done(),
            Ent::Desc { concept, of: Some(of), .. } if m.nodes.get(usize::from(of.0)) == Some(&Node::En(Ent::Addressee)) && legend::name_of(*concept) == "Thing" => wares_of(m),
            Ent::Desc { concept, qualities, of: Some(whose), .. } if m.nodes.get(usize::from(whose.0)) == Some(&Node::En(Ent::Addressee))
                && qualities.iter().any(|q| legend::name_of(*q) == "Best") && crate::concepts::item_of_mcl(*concept).is_some() =>
                wares_of(m),
            _ => None,
        },
        // "Where do you get your flour?", "Where do you buy iron?"
        (Act::AskWh, "Take" | "Buy" | "Find") if you && asked(Role::Place) && !l.past() => seller_of(m, ware(Role::Theme)?),
        // "Who did you get the new barrels from?", "Who brings you the iron?": whoever one has it from sells it
        (Act::AskWh, "Take" | "Buy") if you && asked(Role::Source) => seller_of(m, ware(Role::Theme).filter(|w| dealt_in(*w))?),
        (Act::AskWh, "Bring" | "Give" | "Sell") if asked(Role::Agent) && l.is(Role::Recipient, &Ent::Addressee) => seller_of(m, ware(Role::Theme).filter(|w| dealt_in(*w))?),
        // "Do you know about the boar near the town?"
        (Act::AskIf, "Know") if you && !l.past() && ware(Role::Topic).and_then(legend::get).is_some_and(|e| e.class == legend::Class::Animal) => known_of(m, l.id(Role::Topic)?),
        // "Is it hard on the back?", "Is it hard work?": what is hard on the body is the work of the one asked
        (Act::AskIf, "Be") if l.is(Role::Theme, &Ent::Unknown) && (l.kind(Role::Quality) == Some("Work") || l.kind(Role::Quality) == Some("Hard")
            && l.at(Role::Place).and_then(kind_of).is_some_and(|(part, _)| worldgraph::graph().under(part, "body_part"))) => {
            let mut put = Put::new(m, Act::AskIf, "Be", STATE)?;
            let you = put.node(Node::En(Ent::Addressee))?;
            put.role(Role::Theme, Ent::Desc { concept: legend::concept("Work")?, count: None, qualities: Vec::new(), of: Some(you), given: true })?.role(Role::Quality, plain("Hard")?)?.done()
        }
        // "Where does your iron come from?"
        (Act::AskWh, "Come") if asked(Role::Place) && matches!(l.at(Role::Agent), Some(Ent::Desc { of: Some(o), .. }) if m.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Addressee))) =>
            seller_of(m, ware(Role::Agent)?),
        // "Do you need anything else?"
        (Act::AskIf, "Need") if you && l.kind(Role::Theme) == Some("Thing") => {
            Put::new(m, Act::AskWh, "Need", STATE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Theme, Ent::Asked)?.done()
        }
        // "Do you need a helper?", "Are you looking for a helper?"
        (Act::AskIf, "Need" | "Look") if you && !l.past() => need_of(&l),
        // "Are you hiring?"
        (Act::AskIf, "Hire") if you && !l.past() && crate::answers::extra::core(m, roles) == 1 => {
            Put::new(m, Act::AskIf, "Need", STATE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Theme, plain("Help")?)?.done()
        }
        // "Do you owe anyone money?"
        (Act::AskIf, "Owe") if you && l.kind(Role::Recipient) == Some("Person") => {
            Put::new(m, Act::AskWh, "Owe", NOW)?.role(Role::Agent, Ent::Addressee)?.taken(Role::Theme, m, l.id(Role::Theme)?)?.role(Role::Recipient, Ent::Asked)?.done()
        }
        // "Are you still mad at me?"
        (Act::AskIf, "Be") if l.is(Role::Theme, &Ent::Addressee) && l.kind(Role::Quality) == Some("Mad") => {
            Put::new(m, Act::AskIf, "Feel", NOW)?.role(Role::Agent, Ent::Addressee)?.role(Role::Patient, Ent::Speaker)?.role(Role::Quality, plain("Angry")?)?.done()
        }
        // "Do you have anything sweet?", "What sells best?"
        (Act::AskIf, "Have") if you && matches!(l.at(Role::Theme), Some(Ent::Desc { concept, qualities, .. }) if legend::name_of(*concept) == "Thing" && !qualities.is_empty()) => wares_of(m),
        (Act::AskWh, "Sell") if asked(Role::Agent) && l.is(Role::Theme, &Ent::Unknown) => wares_of(m),
        // "Show me the candles."
        (Act::Request, "Show") if you && l.is(Role::Recipient, &Ent::Speaker) && attrs.modality != Modality::Must => {
            Put::new(m, Act::AskIf, "Sell", NOW)?.role(Role::Agent, Ent::Addressee)?.role(Role::Theme, plain(legend::name_of(ware(Role::Theme).filter(|w| crate::concepts::item_of_mcl(*w).is_some())?))?)?.done()
        }
        _ => None,
    }
}

/// "I'll have a stew.", "Can I get a beer?", "Give me a loaf.": a ware asked of one who deals in it is an order.
fn order(m: &Message, g: &Ground, me: PersonId) -> Option<Message> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    let asks = match m.act {
        Act::Request => matches!(attrs.modality, Modality::None | Modality::Can | Modality::May),
        Act::AskIf => matches!(attrs.modality, Modality::Can | Modality::May),
        _ => false,
    };
    if attrs.negative || l.past() || !asks {
        return None;
    }
    let theme = match l.at(Role::Theme)? {
        Ent::Desc { concept, .. } | Ent::Kind(concept) => *concept,
        _ => return None,
    };
    let trade = g.sim.world().people.get(me.index()).and_then(|p| crate::concepts::mcl_of_trade(&p.trade));
    let dealt = trade.is_some_and(|t| dict::related(theme, dict::Rel::SoldBy).contains(&t));
    let taken = matches!(l.name, "Have" | "Take" | "Get") && l.is(Role::Agent, &Ent::Speaker) && (dealt || crate::concepts::item_of_mcl(theme).is_some());
    let given = matches!(l.name, "Give" | "Bring" | "Sell") && l.is(Role::Agent, &Ent::Addressee) && dealt
        && [Role::Recipient, Role::Beneficiary].into_iter().any(|r| l.is(r, &Ent::Speaker));
    // "Show me the candles." of one who deals in them begins an order
    let shown = l.name == "Show" && dealt && l.is(Role::Agent, &Ent::Addressee) && l.is(Role::Recipient, &Ent::Speaker);
    if !taken && !given && !shown {
        return None;
    }
    Put::new(m, Act::Request, "Buy", Attrs::NONE)?.role(Role::Agent, Ent::Speaker)?.taken(Role::Theme, m, l.id(Role::Theme)?)?.done()
}

/// "How long have you been a smith?" of a smith: how long it has done its work.
fn of_ones_trade(m: &Message, g: &Ground, me: PersonId) -> Option<Message> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    let trade = g.sim.world().people.get(me.index()).and_then(|p| crate::concepts::mcl_of_trade(&p.trade))?;
    if m.act != Act::AskWh || l.name != "Be" || attrs.negative || !l.is(Role::Theme, &Ent::Addressee) || !l.is(Role::Amount, &Ent::Asked) || l.kind(Role::Quality) != Some(legend::name_of(trade)) {
        return None;
    }
    Put::new(m, Act::AskWh, "Labour", Attrs { aspect: Some(Aspect::Done), ..NOW })?.role(Role::Agent, Ent::Addressee)?.role(Role::Place, Ent::Unknown)?
        .role(Role::Time, plain("Duration")?)?.role(Role::Amount, Ent::Asked)?.done()
}

/// "Do you have a wife or children?": alternatives that are all one's kin ask after the family.
fn kin_of_any(r: &Reading) -> Option<Message> {
    use lingua::concepts::Concept as Word;
    use lingua::say::Arg;
    let c = r.utt.content.as_ref().filter(|_| r.utt.act == lingua::acts::Act::AskIf)?;
    let link = c.link.as_ref().filter(|l| l.op == Op::Or)?;
    let of_kin = |w: Word| matches!(w.kin(), Word::Family | Word::Spouse | Word::Child | Word::Parent | Word::Sibling)
        || matches!(worldgraph::graph().named("legend", legend::name_of(w.mcl())), Some(worldgraph::Named::Concept(n)) if worldgraph::graph().under(n, "kin"));
    let kin = |c: &lingua::speech_plan::Content| c.pred == Word::Have && c.agent == Arg::Addressee && !c.neg
        && [&c.patient, &c.thing].into_iter().any(|x| matches!(x, Arg::Thing { concept, .. } if of_kin(*concept)));
    if !(kin(c) && link.others.iter().all(kin)) {
        return None;
    }
    let as_heard = crate::speech::default_tongue().heard(r).0;
    Put::new(&as_heard, Act::AskIf, "Have", STATE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Theme, plain("Family")?)?.done()
}

/// The person a question asks what it is of.
fn named_asked(m: &Message) -> Option<&str> {
    let Node::Ev { concept, roles, .. } = m.nodes.first()? else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    match at(Role::Theme)? {
        Node::En(Ent::Name(n)) if m.act == Act::AskWh && legend::name_of(*concept) == "Be" && at(Role::Quality) == Some(&Node::En(Ent::Asked)) => m.names.get(usize::from(*n)).map(String::as_str),
        _ => None,
    }
}

/// The person one asks to be told of.
fn told_of(m: &Message) -> Option<&str> {
    let Node::Ev { concept, roles, .. } = m.nodes.first()? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs: &NOW };
    match l.at(Role::Topic)? {
        Ent::Name(n) if m.act == Act::Request && l.name == "Tell" && l.is(Role::Agent, &Ent::Addressee) && l.is(Role::Recipient, &Ent::Speaker) => m.names.get(usize::from(*n)).map(String::as_str),
        _ => None,
    }
}

/// Whether the name in the line is of a person of the town, not of a place.
fn of_a_person(m: &Message, g: &Ground) -> bool {
    m.names.iter().any(|n| g.sim.world().people.iter().any(|p| p.name == *n || p.name.split_whitespace().next() == Some(n.as_str())))
}

/// "Is Kan a good man?": whether a person is good or bad is what one thinks of them.
fn good_or_bad(m: &Message) -> Option<Message> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    if m.act != Act::AskIf || l.name != "Be" || l.past() || attrs.negative || !matches!(l.kind(Role::Quality), Some("Good" | "Bad"))
        || !matches!(l.at(Role::Theme), Some(Ent::Name(_))) || crate::answers::extra::core(m, roles) != 2 {
        return None;
    }
    Put::new(m, Act::Request, "Tell", Attrs::NONE)?.role(Role::Agent, Ent::Addressee)?.role(Role::Recipient, Ent::Speaker)?.taken(Role::Topic, m, l.id(Role::Theme)?)?.done()
}

/// "What's the smith like?", "Is the baker a good man?": the one of a trade, where the one asked knows just one of it, is that person.
fn of_one_known(m: &Message, g: &Ground, me: PersonId) -> Option<Message> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    let role = match (m.act, l.name) {
        (Act::Request, "Tell") => Role::Topic,
        (Act::AskIf, "Be") if l.at(Role::Quality).is_some() => Role::Theme,
        (Act::AskIf, "Feel") if l.at(Role::Quality).is_some() => Role::Agent,
        (Act::AskIf, "Rely" | "Like") => Role::Patient,
        _ => return None,
    };
    let id = l.id(role)?;
    let Ent::Desc { concept: trade, of: None, given: true, count: None, .. } = l.at(role)? else { return None };
    let mut of_it = g.sim.world().people.iter()
        .filter(|p| crate::concepts::mcl_of_trade(&p.trade) == Some(*trade) && (p.id == me || g.soc.minds.relation(me, p.id).familiarity > 0));
    let (one, None) = (of_it.next()?, of_it.next()) else { return None };
    let mut put = m.clone();
    let who = if one.id == me {
        Ent::Addressee
    } else {
        put.names.push(one.name.clone());
        Ent::Name(u8::try_from(put.names.len() - 1).ok()?)
    };
    put.nodes[usize::from(id.0)] = Node::En(who);
    let put = put.canonical();
    put.validate().ok()?;
    Some(put)
}

/// The reading put as its plainer question.
pub(crate) fn reading(r: &Reading, g: &Ground, me: PersonId) -> Option<Reading> {
    let tongue = crate::speech::default_tongue();
    let heard = tongue.heard(r).0;
    let here = g.stands.iter().find(|s| s.who == me).and_then(|s| s.place).map(|p| p.0);
    let put = kin_of_any(r).or_else(|| order(&heard, g, me)).or_else(|| of_ones_trade(&heard, g, me)).or_else(|| question(&heard));
    let put = of_one_known(put.as_ref().unwrap_or(&heard), g, me).or(put);
    let put = put.as_ref().or(Some(&heard)).filter(|m| of_a_person(m, g)).and_then(good_or_bad).or(put);
    let put = without_here(put.as_ref().unwrap_or(&heard), here).or(put)?;
    let utt = match told_of(&put) {
        // of a person one asks to be told, as of a thing talked of
        Some(name) => {
            use lingua::say::{Np, Say};
            Say::new(lingua::acts::Act::Request, lingua::concepts::Concept::Tell).agent(Np::Addressee).patient(Np::Speaker).thing(Np::Name(name.to_string())).plan().utt
        }
        None => match named_asked(&put) {
        // of a person one asks who it is, never what
        Some(name) => {
            use lingua::say::{Np, Say};
            Say::new(lingua::acts::Act::AskWh(lingua::acts::Wh::Who), lingua::concepts::Concept::Be).agent(Np::Name(name.to_string())).thing(Np::Asked).plan().utt
        }
        None => tongue.plan_of(&put, Register::Plain)?.utt,
        },
    };
    let mut plainer = Reading { utt, ..r.clone() };
    // the flat clause of a "be" with a place has no tense: the question goes along as it is meant
    let past = |m: &Message| matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if matches!(attrs.tense, Some((Tense::Past, _))));
    if past(&put) && !past(&tongue.heard(&plainer).0) {
        let c = plainer.utt.content.as_mut()?;
        c.frame = Some(lingua::speech_plan::Frame { tense: Some(Tense::Past), aspect: None, modality: Modality::None, act: None, message: Some(Box::new(put)) });
    }
    Some(plainer)
}

#[cfg(test)]
#[path = "restated_tests.rs"]
mod reply_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn put(text: &str) -> Option<String> {
        let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        question(&m).map(|m| m.spell())
    }

    fn same(asked: &str, plain: &str) {
        let plain = Message::parse(plain).expect("a plain question").canonical().spell();
        assert_eq!(put(asked).as_deref(), Some(plain.as_str()), "{asked}");
    }

    const IF: &str = "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None";
    const WH: &str = "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None";

    #[test]
    fn one_who_looks_for_a_person_asks_where_they_are() {
        same("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Look agent:n1 theme:n2 t:now a:ong | n1 En speaker | n2 En name:0 | names Bedre",
            &format!("{WH} | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En name:0 | n2 En asked | names Bedre"));
        assert_eq!(put("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Look agent:n1 theme:n2 t:now a:ong | n1 En speaker | n2 En D Work"), None, "work is no person or place");
    }

    #[test]
    fn a_question_of_the_goods_in_other_words_is_the_question_of_what_is_sold() {
        let sells = format!("{WH} | n0 Ev Sell agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked");
        same(&format!("{IF} | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Thing q:Sweet"), &sells);
        same(&format!("{WH} | n0 Ev Sell agent:n1 theme:n2 t:now | n1 En asked | n2 En unknown"), &sells);
        assert_eq!(put(&sells), None, "the plain question stays as it is");
    }

    #[test]
    fn gossip_asked_for_is_the_question_of_the_news() {
        same(&format!("{IF} | n0 Ev Hear agent:n1 theme:n2 t:past | n1 En addressee | n2 En D News"),
            &format!("{WH} | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D News given | n2 En asked"));
    }

    #[test]
    fn what_kind_of_work_is_the_question_of_what_is_done() {
        let rel = |noun: &str, clause: &str| format!("{WH} | n0 Op Rel n1 n4 | n1 Ev Be theme:n2 quality:n3 t:now a:state | n2 En D {noun} | n3 En asked | n4 Ev {clause} t:now | n5 En addressee");
        same(&rel("Work", "Do agent:n5 theme:n2"), &format!("{WH} | n0 Ev Do agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked"));
        assert_eq!(put(&rel("Wood", "Sell agent:n5 theme:n2")), None, "the wood narrows what is asked: only the query may take it");
        let (plain, kind) = unwrapped(&Message::parse(&rel("Wood", "Sell agent:n5 theme:n2")).expect("a message")).expect("the role the noun has");
        assert_eq!((plain.spell(), legend::name_of(kind)), (Message::parse(&format!("{WH} | n0 Ev Sell agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked")).expect("a message").canonical().spell(), "Wood"));
    }

    #[test]
    fn a_helper_needed_is_help_needed_and_a_person_of_no_use_is_not_put_so() {
        let need = |what: &str| format!("{IF} | n0 Ev Need agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D {what}");
        same(&need("Helper"), &need("Help"));
        assert_eq!(put(&need("Help")), None);
        assert_eq!(put(&need("Person")), None);
        assert_eq!(put(&need("Bread")), None);
        same(&format!("{IF} | n0 Ev Look agent:n1 place:n2 purpose:n3 t:now a:ong | n1 En addressee | n2 En D Forge given | n3 En D Helper"),
            &format!("{IF} | n0 Ev Need agent:n1 theme:n2 place:n3 t:now a:state | n1 En addressee | n2 En D Help | n3 En D Forge given"));
        same(&format!("{IF} | n0 Ev Hire agent:n1 t:now a:ong | n1 En addressee"), &need("Help"));
    }

    #[test]
    fn here_narrows_a_doing_and_not_a_living_or_a_being() {
        let far = |text: &str| without_here(&Message::parse(text).expect("a message"), Some(4)).map(|m| m.spell());
        let plain = Message::parse(&format!("{IF} | n0 Ev Sell agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Bread")).expect("a message").canonical().spell();
        for place in ["unknown", "L4", "D Town given"] {
            assert_eq!(far(&format!("{IF} | n0 Ev Sell agent:n1 theme:n2 place:n3 t:now | n1 En addressee | n2 En D Bread | n3 En {place}")).as_deref(), Some(plain.as_str()), "{place}");
        }
        assert_eq!(far(&format!("{IF} | n0 Ev Sell agent:n1 theme:n2 place:n3 t:now | n1 En addressee | n2 En D Bread | n3 En L5")), None, "another place");
        assert_eq!(far(&format!("{IF} | n0 Ev Live agent:n1 place:n2 t:now | n1 En addressee | n2 En L4")), None);
        assert_eq!(far(&format!("{IF} | n0 Ev Sleep agent:n1 place:n2 t:now | n1 En addressee | n2 En L4")), None, "the place is what is asked");
    }

    #[test]
    fn a_line_denied_is_never_restated() {
        assert_eq!(put(&format!("{IF} | n0 Ev Need agent:n1 theme:n2 t:now a:state neg | n1 En addressee | n2 En D Thing")), None);
    }

    #[test]
    fn a_wish_over_knowing_hearing_or_seeing_is_its_question() {
        const TOLD: &str = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None";
        // "I'd like to know what you grow.": the slot left open is the one asked
        same(&format!("{TOLD} | n0 Op Wants n1 n2 | n1 En speaker | n2 Op Knows n1 n3 | n3 Ev Grow agent:n4 theme:n5 t:fut | n4 En addressee | n5 En unknown"),
            &format!("{WH} | n0 Ev Grow agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked"));
        // "I want to know if you grow wheat."
        same(&format!("{TOLD} | n0 Op If.open n1 n4 | n1 Ev Grow agent:n2 theme:n3 t:now | n2 En addressee | n3 En D Wheat | n4 Op Wants n5 n6 | n5 En speaker | n6 Ev Know agent:n5 topic:n7 t:fut | n7 En unknown"),
            &format!("{IF} | n0 Ev Grow agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Wheat"));
        // "He wants to know the news.", "I want bread.": another's wish, and a wish for a thing, are no questions
        assert_eq!(put(&format!("{TOLD} | n0 Op Wants n1 n2 | n1 En name:0 | n2 Ev Know agent:n1 topic:n3 t:fut | n3 En D News given | names Oda")), None);
        assert_eq!(put(&format!("{TOLD} | n0 Ev Want agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Bread")), None);
    }

    #[test]
    fn who_runs_or_leads_the_place_is_its_mayor() {
        let mayor = format!("{WH} | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En asked | n2 En D Mayor given");
        same(&format!("{WH} | n0 Ev Run agent:n1 t:now | n1 En asked"), &mayor);
        same(&format!("{WH} | n0 Ev Lead agent:n1 theme:n2 t:now | n1 En asked | n2 En D Town given"), &mayor);
        // "Who runs to the mill?" is a race
        assert_eq!(put(&format!("{WH} | n0 Ev Run agent:n1 goal:n2 t:now | n1 En asked | n2 En D Mill given")), None);
    }
}
