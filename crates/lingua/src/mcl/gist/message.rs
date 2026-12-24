//! The message of a gist and its events.

use super::*;

pub(super) fn near_far(name: &str) -> Vec<Concept> {
    vec![cn(name)]
}

pub(super) fn who_ent(r: Who) -> Option<Ent> {
    Some(match r {
        Who::Unknown => return None,
        Who::Someone => plain("Person"),
        Who::Kind(k) => TRADES.encode(k),
        Who::Person(p) => Ent::Person(p.0),
        Who::Beast(b) => ANIMALS.encode(b),
        Who::Town => plain("Town"),
        Who::SomeBeast => counted("Boar", 0),
        Who::Unspecified => plain("Thing"),
    })
}

pub(super) fn thing_node(t: Stuff) -> Option<Node> {
    Some(match t {
        Stuff::None => return None,
        Stuff::Item(k) => Node::En(ITEMS.encode(k)),
        Stuff::Coins(n) => Node::Nu { n: u32::from(n), coins: true },
        Stuff::Fields => Node::En(plain("Field")),
        Stuff::Stores => Node::En(plain("Stores")),
        Stuff::Help => Node::En(plain("Help")),
        Stuff::Work => Node::En(plain("Work")),
        Stuff::Feeling(k) => Node::En(FEELINGS.encode(k)),
    })
}

pub(super) fn value(f: &Gist, fr: Facet, b: &mut B) -> Option<NodeId> {
    let ent = |r: Who, b: &mut B| who_ent(r).map(|e| b.push(Node::En(e)));
    match fr {
        Facet::Agent => ent(f.agent, b),
        Facet::Patient => ent(f.patient, b),
        Facet::Thing => thing_node(f.thing).map(|n| b.push(n)),
        Facet::Place => match f.place {
            Site::Unknown => None,
            Site::Outside => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Place"),
                count: None,
                qualities: near_far("Far"),
                of: None,
                given: false,
            }))),
            // the town of the talk is the one both know
            Site::InTown => Some(b.push(Node::En(Ent::Desc { concept: cn("Town"), count: None, qualities: Vec::new(), of: None, given: true }))),
            Site::Wild(n) => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Place"),
                count: Some(u16::from(n)),
                qualities: near_far("Far"),
                of: None,
                given: false,
            }))),
            Site::Near(p) => {
                let x = b.push(Node::En(Ent::Place(p.0)));
                Some(b.push(Node::En(Ent::Desc {
                    concept: cn("Place"),
                    count: None,
                    qualities: near_far("Near"),
                    of: Some(x),
                    given: false,
                })))
            }
            Site::At(p) => Some(b.push(Node::En(Ent::Place(p.0)))),
        },
        Facet::Time => match f.time {
            Moment::Unknown => None,
            Moment::Day(d) => Some(b.push(Node::Nu { n: d, coins: false })),
            Moment::ClockHour(hour) => Some(b.push(Node::En(counted("ClockHour", u16::from(hour))))),
            Moment::About(d) => Some(b.push(Node::En(counted("Day", u16::try_from(d).unwrap_or(u16::MAX))))),
            Moment::Lately => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Day"),
                count: None,
                qualities: near_far("Near"),
                of: None,
                given: false,
            }))),
            Moment::LongAgo => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Day"),
                count: None,
                qualities: near_far("Far"),
                of: None,
                given: false,
            }))),
        },
    }
}

pub(super) fn build_event(f: &Gist, b: &mut B, at: usize) {
    let name = f.verb;
    let concept = cn(name);
    let (patient_role, thing_role) = verb_info(name).unwrap_or((None, None));
    let asked = match f.mode {
        Stance::Asks(r) => Some(r),
        _ => None,
    };
    let mut roles: Vec<(Role, NodeId)> = Vec::new();
    for fr in Facet::ALL {
        if !takes(f.verb, fr) {
            continue;
        }
        let role = match fr {
            Facet::Agent => Some(Role::Agent),
            Facet::Patient => patient_role,
            Facet::Thing => thing_role,
            Facet::Place => Some(Role::Place),
            Facet::Time => Some(Role::Time),
        };
        let Some(role) = role else { continue };
        let id = if asked == Some(fr) { Some(b.push(Node::En(Ent::Asked))) } else { value(f, fr, b) };
        if let Some(id) = id {
            roles.push((role, id));
        }
    }
    for alt in legend::signature(concept).needs {
        if !alt.iter().any(|r| roles.iter().any(|(k, _)| k == r)) {
            let r = alt[0];
            let id = if r == Role::Topic { b.push(Node::Nx { start: 0, len: 0 }) } else { b.push(Node::En(Ent::Unknown)) };
            roles.push((r, id));
        }
    }
    let attrs = Attrs { negative: f.mode == Stance::Not, ..Attrs::NONE };
    b.nodes[at] = Node::Ev { concept, roles, attrs };
}

pub(in super::super) fn gist_message(f: &Gist) -> Message {
    let mut b = B { nodes: vec![Node::Nx { start: 0, len: 0 }] };
    let (act, certainty) = match f.mode {
        Stance::Asks(_) => (Act::AskWh, Certainty::Sure),
        Stance::AsksIf => (Act::AskIf, Certainty::Sure),
        Stance::Maybe => (Act::Assert, Certainty::Guess),
        _ => (Act::Assert, Certainty::Sure),
    };
    if let Stance::Wants(r) = f.mode {
        let h = b.push(Node::En(who_ent(r).unwrap_or(Ent::Unknown)));
        let ev = b.push(Node::Nx { start: 0, len: 0 });
        build_event(f, &mut b, ev.0 as usize);
        b.nodes[0] = Node::Op { op: Op::Wants, args: vec![h, ev] };
    } else {
        build_event(f, &mut b, 0);
    }
    Message {
        act,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty,
        source: Source::None,
        nodes: b.nodes,
        names: Vec::new(),
    }
    .canonical()
}

impl Gist {
    /// One line of ids, the facets that say nothing left out: `attack(agent:beast0 patient:P12
    /// place:near(p4) time:d61)`, `not(...)`, `maybe(...)`, `wants(P12 ...)`, `ask(agent ...)`,
    /// `askif(...)`. The town's pins print it.
    pub fn spell(&self) -> String {
        let mut args: Vec<String> = Vec::new();
        let mut add = |f: Facet, v: String| {
            if !self.is_absent(f) {
                args.push(format!("{}:{v}", f.name()));
            }
        };
        add(Facet::Agent, self.agent.spell());
        add(Facet::Patient, self.patient.spell());
        add(
            Facet::Thing,
            match self.thing {
                Stuff::None => "none".into(),
                Stuff::Item(k) => format!("item{k}"),
                Stuff::Coins(n) => format!("coins{n}"),
                Stuff::Fields => "fields".into(),
                Stuff::Stores => "stores".into(),
                Stuff::Help => "help".into(),
                Stuff::Work => "work".into(),
                Stuff::Feeling(k) => format!("feeling{k}"),
            },
        );
        add(
            Facet::Place,
            match self.place {
                Site::Unknown => "unknown".into(),
                Site::Outside => "outside".into(),
                Site::InTown => "intown".into(),
                Site::Wild(d) => format!("wild{d}"),
                Site::Near(p) => format!("near(p{})", p.0),
                Site::At(p) => format!("at(p{})", p.0),
            },
        );
        add(
            Facet::Time,
            match self.time {
                Moment::Unknown => "unknown".into(),
                Moment::LongAgo => "longago".into(),
                Moment::Lately => "lately".into(),
                Moment::About(d) => format!("about(d{d})"),
                Moment::Day(d) => format!("d{d}"),
                Moment::ClockHour(hour) => format!("{hour}:00"),
            },
        );
        let name = old_name(self.verb).to_ascii_lowercase();
        let body = format!("{name}({})", args.join(" "));
        match self.mode {
            Stance::Fact => body,
            Stance::Not => format!("not({body})"),
            Stance::Maybe => format!("maybe({body})"),
            Stance::Wants(r) => format!("wants({} {body})", r.spell()),
            Stance::Asks(f) => format!("ask({} {body})", f.name()),
            Stance::AsksIf => format!("askif({body})"),
        }
    }
}

impl B {
    pub(super) fn push(&mut self, n: Node) -> NodeId {
        self.nodes.push(n);
        NodeId((self.nodes.len() - 1) as u8)
    }
}
