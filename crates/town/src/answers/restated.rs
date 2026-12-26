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
        if let Node::En(Ent::Desc { of: Some(o), .. }) = &mut n {
            *o = self.copy(from, *o)?;
        }
        self.node(n)
    }

    fn done(self) -> Option<Message> {
        let m = self.m.canonical();
        m.validate().ok()?;
        Some(m)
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

/// "What do you sell?"
fn wares_of(m: &Message) -> Option<Message> {
    Put::new(m, Act::AskWh, "Sell", NOW)?.role(Role::Agent, Ent::Addressee)?.role(Role::Theme, Ent::Asked)?.done()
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

/// Whether the noun of "what kind of X" says no more than the clause does: a thing at the top of the files' kinds, or an
/// activity under an event that stands over every deed ("What work do you do?").
fn says_no_more(kind: Concept, plain: &Message) -> bool {
    let files = worldgraph::graph();
    let Some(worldgraph::Named::Concept(entry)) = files.named("legend", legend::name_of(kind)) else { return false };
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
        return says_no_more(kind, &plain).then_some(plain);
    }
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    let l = Line { m, name: legend::name_of(*concept), roles, attrs };
    if attrs.negative {
        return None;
    }
    let you = l.is(Role::Agent, &Ent::Addressee);
    let i = l.is(Role::Agent, &Ent::Speaker);
    let asked = |r: Role| l.is(r, &Ent::Asked);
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
        // "How long have you been doing this?"
        (Act::AskWh, "Do") if you && asked(Role::Amount) && l.kind(Role::Time) == Some("Duration") => {
            Put::new(m, Act::AskWh, "Labour", Attrs { aspect: Some(Aspect::Done), ..NOW })?.role(Role::Agent, Ent::Addressee)?.role(Role::Place, Ent::Unknown)?
                .role(Role::Time, plain("Duration")?)?.role(Role::Amount, Ent::Asked)?.done()
        }
        // "Did you hear any gossip lately?"
        (Act::AskIf, "Hear" | "Know" | "Have") if you && [Role::Theme, Role::Topic].into_iter().any(|r| l.kind(r) == Some("News")) => {
            let news = Ent::Desc { concept: legend::concept("News")?, count: None, qualities: Vec::new(), of: None, given: true };
            Put::new(m, Act::AskWh, "Be", STATE)?.role(Role::Theme, news)?.role(Role::Quality, Ent::Asked)?.done()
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
            Ent::Desc { concept, qualities, of: Some(whose), .. } if m.nodes.get(usize::from(whose.0)) == Some(&Node::En(Ent::Addressee))
                && qualities.iter().any(|q| legend::name_of(*q) == "Best") && crate::concepts::item_of_mcl(*concept).is_some() =>
                wares_of(m),
            _ => None,
        },
        // "Where do you get your flour?", "Where do you buy iron?"
        (Act::AskWh, "Take" | "Buy" | "Find") if you && asked(Role::Place) && !l.past() => seller_of(m, ware(Role::Theme)?),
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

/// The reading put as its plainer question.
pub(crate) fn reading(r: &Reading, g: &Ground, me: PersonId) -> Option<Reading> {
    let tongue = crate::speech::default_tongue();
    let heard = tongue.heard(r).0;
    let here = g.stands.iter().find(|s| s.who == me).and_then(|s| s.place).map(|p| p.0);
    let put = order(&heard, g, me).or_else(|| question(&heard));
    let put = without_here(put.as_ref().unwrap_or(&heard), here).or(put)?;
    let utt = tongue.plan_of(&put, Register::Plain)?.utt;
    Some(Reading { utt, ..r.clone() })
}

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
        for place in ["unknown", "place:4", "D Town given"] {
            assert_eq!(far(&format!("{IF} | n0 Ev Sell agent:n1 theme:n2 place:n3 t:now | n1 En addressee | n2 En D Bread | n3 En {place}")).as_deref(), Some(plain.as_str()), "{place}");
        }
        assert_eq!(far(&format!("{IF} | n0 Ev Sell agent:n1 theme:n2 place:n3 t:now | n1 En addressee | n2 En D Bread | n3 En place:5")), None, "another place");
        assert_eq!(far(&format!("{IF} | n0 Ev Live agent:n1 place:n2 t:now | n1 En addressee | n2 En place:4")), None);
        assert_eq!(far(&format!("{IF} | n0 Ev Sleep agent:n1 place:n2 t:now | n1 En addressee | n2 En place:4")), None, "the place is what is asked");
    }

    #[test]
    fn a_line_denied_is_never_restated() {
        assert_eq!(put(&format!("{IF} | n0 Ev Need agent:n1 theme:n2 t:now a:state neg | n1 En addressee | n2 En D Thing")), None);
    }
}
