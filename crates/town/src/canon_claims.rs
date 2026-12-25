//! The canon of the world as claims: each typed fact of `world::canon` as the message a resident would hold, and the
//! step that turns an entry into a real person (docs/lingua.md section 22.16). Nothing here decides who knows what; that
//! is `lore_seed::seed_canon`.
use kernel::{PersonId, Unit};
use know::claim::Claim;
use lingua::mcl::{legend, Act, Attrs, Certainty, Concept, Ent, Message, Node, NodeId, Role, Source, Tense};
use world::canon::{Canon, CanonId, CanonKind, Fact, Rel, Subject};
use world::{Activity, Bio, Character, Look, Person, PlaceKind, Sex, Sheet, Skill, Slot, Temperament, Tension, World};

pub use world::canon::appears;

/// A message under construction: the event is node 0, the entities follow.
struct Frame {
    nodes: Vec<Node>,
    roles: Vec<(Role, NodeId)>,
}

impl Frame {
    fn new() -> Frame {
        Frame { nodes: vec![Node::Nx { start: 0, len: 0 }], roles: Vec::new() }
    }

    /// Adds an entity node that no role names (the holder of a description).
    fn push(&mut self, ent: Ent) -> Option<NodeId> {
        let id = NodeId(u8::try_from(self.nodes.len()).ok()?);
        self.nodes.push(Node::En(ent));
        Some(id)
    }

    /// Adds an entity under a role of the event.
    fn role(&mut self, role: Role, ent: Ent) -> Option<()> {
        let id = self.push(ent)?;
        self.roles.push((role, id));
        Some(())
    }

    /// The statement of the event, sure and without a source.
    fn finish(self, event: &str, attrs: Attrs) -> Option<Message> {
        let Frame { mut nodes, roles } = self;
        nodes[0] = Node::Ev { concept: legend::concept(event)?, roles, attrs };
        Some(
            Message {
                act: Act::Assert,
                speaker: Ent::Speaker,
                addressee: Ent::Addressee,
                certainty: Certainty::Sure,
                source: Source::None,
                nodes,
                names: Vec::new(),
            }
            .canonical(),
        )
    }
}

fn desc(concept: Concept, of: Option<NodeId>, given: bool) -> Ent {
    Ent::Desc { concept, count: None, qualities: Vec::new(), of, given }
}

/// How an entry is spoken of: a creature as its kind (`K Dragon`), anything else as the entry (`C 4`).
fn ent_of_entry(canon: &Canon, id: CanonId) -> Option<Ent> {
    let entry = canon.entry(id)?;
    if entry.kind == CanonKind::Creature {
        Some(Ent::Kind(legend::concept(entry.concept)?))
    } else {
        Some(Ent::Canon(id.0))
    }
}

fn ent_of(canon: &Canon, subject: Subject) -> Option<Ent> {
    match subject {
        Subject::Canon(id) => ent_of_entry(canon, id),
        Subject::Person(p) => Some(Ent::Person(p.0)),
    }
}

/// The message of a fact, as the shapes of docs/lingua.md section 22.16 give them; none when the fact names an entry that is
/// not there.
pub fn message_of(canon: &Canon, f: &Fact) -> Option<Message> {
    let who = ent_of(canon, f.subject)?;
    let mut fr = Frame::new();
    match f.rel {
        Rel::Exists => {
            fr.role(Role::Agent, who)?;
            fr.finish("Exist", Attrs::NONE)
        }
        Rel::Rules => {
            let capital = ent_of_entry(canon, f.object?)?;
            let ruler = match f.subject {
                Subject::Canon(id) => legend::concept(canon.entry(id)?.concept)?,
                Subject::Person(_) => legend::concept("King")?,
            };
            // Who is is the theme of "be", and what they are its quality (the signature of `Be`).
            fr.role(Role::Theme, who)?;
            let of = fr.push(capital)?;
            fr.role(Role::Quality, desc(ruler, Some(of), true))?;
            fr.finish("Be", Attrs::NONE)
        }
        Rel::LivesIn => {
            let place = ent_of_entry(canon, f.object?)?;
            fr.role(Role::Agent, who)?;
            fr.role(Role::Place, place)?;
            fr.finish("Live", Attrs::NONE)
        }
        Rel::LiesToward(dir) => {
            let toward = legend::concept(dir.concept())?;
            fr.role(Role::Theme, who)?;
            fr.role(Role::Place, desc(toward, None, true))?;
            fr.finish("Be", Attrs::NONE)
        }
        Rel::Saw => {
            let seen = ent_of_entry(canon, f.object?)?;
            fr.role(Role::Agent, who)?;
            fr.role(Role::Theme, seen)?;
            fr.finish("See", Attrs { tense: Some((Tense::Past, None)), ..Attrs::NONE })
        }
        Rel::KinOf { who: of_whom, .. } => {
            let Subject::Canon(id) = f.subject else { return None };
            let forebear = legend::concept(canon.entry(id)?.concept)?;
            fr.role(Role::Theme, who)?;
            let of = fr.push(Ent::Person(of_whom.0))?;
            fr.role(Role::Quality, desc(forebear, Some(of), false))?;
            fr.finish("Be", Attrs::NONE)
        }
        Rel::CameTo => done(canon, fr, who, Some((Role::Goal, f.object?)), "Come"),
        Rel::Fought => done(canon, fr, who, Some((Role::Patient, f.object?)), "Fight"),
        Rel::Killed => done(canon, fr, who, Some((Role::Patient, f.object?)), "Kill"),
        Rel::FledFrom => done(canon, fr, who, Some((Role::Source, f.object?)), "Flee"),
        Rel::Died => done(canon, fr, who, f.object.map(|o| (Role::Place, o)), "Die"),
        Rel::BornIn => done(canon, fr, who, Some((Role::Place, f.object?)), "Born"),
        Rel::Left => done(canon, fr, who, Some((Role::Source, f.object?)), "Leave"),
    }
}

/// A deed that is over: who did it, and the one other role it takes.
fn done(canon: &Canon, mut fr: Frame, who: Ent, other: Option<(Role, CanonId)>, event: &str) -> Option<Message> {
    fr.role(Role::Agent, who)?;
    if let Some((role, object)) = other {
        fr.role(role, ent_of_entry(canon, object)?)?;
    }
    fr.finish(event, Attrs { tense: Some((Tense::Past, None)), ..Attrs::NONE })
}

/// The parts of the tale of a legend in the order of telling, without a source.
pub fn tale_messages(canon: &Canon, legend: CanonId) -> Vec<Message> {
    let Some(tale) = canon.tale_of(legend) else { return Vec::new() };
    tale.facts.iter().filter_map(|&id| canon.facts.iter().find(|f| f.id == id)).filter_map(|f| message_of(canon, f)).collect()
}

/// The legend whose tale a message is a part of, and its place in the telling, whoever it was heard from.
pub fn tale_part(canon: &Canon, m: &Message) -> Option<(CanonId, usize)> {
    let sought = Message { source: Source::None, ..m.clone() }.canonical();
    canon.tales.iter().find_map(|t| tale_messages(canon, t.legend).iter().position(|part| *part == sought).map(|i| (t.legend, i)))
}

/// The claim of a fact, when the town can hold its message.
pub fn claim_of(canon: &Canon, f: &Fact) -> Option<Claim> {
    Claim::try_from_message_wide(&message_of(canon, f)?).ok()
}

/// Makes a person of an entry of the canon without a contradiction: the entry leaves the canon, the person has its name, and
/// every fact about the entry is now about the person. The world must hold a home; the person lives there and works on a
/// farm when there is one. Nothing in the game calls this yet.
pub fn instantiate_person(world: &mut World, id: CanonId) -> Option<PersonId> {
    let entry = world.canon.entry(id)?;
    if entry.kind != CanonKind::Person {
        return None;
    }
    let name = entry.name.clone()?;
    // Only a grandmother is told apart by her entry; nothing calls this yet, so every other entry is a man.
    let sex = if entry.concept == "Grandmother" { Sex::Woman } else { Sex::Man };
    let home = world.places.iter().find(|p| p.kind == PlaceKind::Home)?.id;
    let work = world.places.iter().find(|p| p.kind == PlaceKind::Farm).map_or(home, |p| p.id);
    let pid = PersonId(world.people.len() as u32);
    let person = Person {
        id: pid,
        name,
        trade: "farmer".to_string(),
        age: 60,
        sex,
        look: Look::default(),
        temperament: Temperament { openness: Unit::HALF, discipline: Unit::HALF, sociability: Unit::HALF, warmth: Unit::HALF, neuroticism: Unit::HALF },
        home,
        work,
        routine: vec![Slot { minute: 0, activity: Activity::Home, place: home }],
        rest: Tension::ZERO,
        sheet: Sheet::new([5; 7], [Skill::Read, Skill::Speak, Skill::Charm]),
        character: Character::MID,
    };
    if world.bios.len() == world.people.len() {
        world.bios.push(Bio::default());
    }
    world.people.push(person);
    world.canon.entries.retain(|e| e.id != id);
    for f in &mut world.canon.facts {
        if f.subject == Subject::Canon(id) {
            f.subject = Subject::Person(pid);
        }
    }
    Some(pid)
}
