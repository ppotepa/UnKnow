//! A question of the one asked's own deeds, or of what was done to them, that nothing they hold answers with yes: a plain no.
use lingua::acts::Act;
use lingua::marks::Register;
use lingua::say::Say;
use lingua::speech_plan::SpeechPlan;
use lingua::mcl::{legend, Act as MAct, Aspect, Certainty, Ent, Message, Node, NodeId, Role, Tense};

use super::query::{self, Query};
use super::Said as _;
use crate::basis::Basis;
use crate::reply::Turn;

/// Daily doings, states and turns of a life: what the resident holds no record of is not thereby false.
const NOT_DENIED: [&str; 14] = ["Come", "Go", "Eat", "Drink", "Work", "WorkV", "Labour", "Make", "Happen", "Say", "See", "Lose", "Die", "Marry"];

/// Who the question is about on the side of the one asked.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Doer,
    DoneTo,
}

fn side(m: &Message, roles: &[(Role, NodeId)]) -> Option<Side> {
    let ent = |role: Role| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let me = Node::En(Ent::Addressee);
    if ent(Role::Agent) == Some(&me) {
        // "Did you do it?" asks of something named before; "Have you stolen anything?" names what is asked about.
        return roles.iter().any(|(r, _)| !matches!(r, Role::Agent | Role::Time | Role::Place | Role::Quality | Role::Purpose)).then_some(Side::Doer);
    }
    [Role::Patient, Role::Recipient, Role::Theme, Role::Goal].into_iter().any(|r| ent(r) == Some(&me)).then_some(Side::DoneTo)
}

/// "Did you kill a boar?", "Did anyone help you?", "Who has robbed you?" with nothing held: no.
pub(crate) fn denied(q: &Query, m: &Message, reg: Register) -> Option<Turn> {
    let m = &query::ever(m);
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let past = matches!(attrs.tense, Some((Tense::Past, _)));
    if !matches!(m.act, MAct::AskIf | MAct::AskWh) || attrs.negative || !past || attrs.aspect == Some(Aspect::Habit) {
        return None;
    }
    if lingua::mcl::implied::is_state(*concept) || NOT_DENIED.contains(&legend::name_of(*concept)) {
        return None;
    }
    let side = side(m, roles)?;
    let asked = roles.iter().find(|(_, id)| m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Asked))).map(|(r, _)| *r);
    // "When did you ...?" takes the deed as done: with none held it stays unknown.
    if m.act == MAct::AskWh && !matches!(asked, Some(Role::Agent | Role::Patient | Role::Recipient | Role::Theme | Role::Place)) {
        return None;
    }
    let any = legend::name_of(*concept) == "Do";
    let held = query::beliefs(q, true).any(|h| {
        let mine = match side {
            Side::Doer => h.claim.doer() == Some(q.me),
            Side::DoneTo => h.claim.done_to() == Some(q.me),
        };
        mine && ((any && h.claim.is_deed()) || matches!(h.claim.message().nodes.first(), Some(Node::Ev { concept: c, .. }) if c == concept))
    });
    if held || !query::ask(q, m).is_empty() {
        return None;
    }
    let plan = match (m.act, asked) {
        // "Have you ever insulted anyone?" names nobody: the no is bare
        (MAct::AskIf, _) if side == Side::Doer && !of_any(m, roles) => negated(m, None, reg),
        (MAct::AskWh, Some(Role::Agent)) => negated(m, Some(Role::Agent), reg),
        _ => None,
    };
    let plan = plan.unwrap_or_else(|| Say::bare(Act::Refuse).register(reg).said());
    Some(super::canon::turn(vec![(plan, Basis::Inferred("own-past"))]))
}

/// Whether a deed is asked of with no more than anyone or anything it was done to.
fn of_any(m: &Message, roles: &[(Role, NodeId)]) -> bool {
    let mut whom = roles.iter().filter(|(r, _)| matches!(r, Role::Patient | Role::Theme | Role::Recipient)).filter_map(|(_, id)| m.nodes.get(usize::from(id.0))).peekable();
    whom.peek().is_some() && whom.all(|n| matches!(n, Node::En(Ent::Unknown))
        || matches!(n, Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false }) if qualities.is_empty() && matches!(legend::name_of(*concept), "Person" | "Thing")))
}

/// The question as a denied statement from the resident's side; with `nobody`, that role is filled by no person.
fn negated(m: &Message, nobody: Option<Role>, reg: Register) -> Option<SpeechPlan> {
    let mut no = m.clone();
    no.act = MAct::Assert;
    no.certainty = Certainty::Sure;
    let open = nobody.and_then(|role| match no.nodes.first() {
        Some(Node::Ev { roles, .. }) => roles.iter().find(|(r, _)| *r == role).map(|(_, id)| usize::from(id.0)),
        _ => None,
    });
    if let Some(at) = open {
        let person = Node::En(Ent::Desc { concept: legend::concept("Person")?, count: None, qualities: Vec::new(), of: None, given: false });
        *no.nodes.get_mut(at)? = person;
    }
    for n in &mut no.nodes {
        match n {
            Node::En(e @ Ent::Addressee) => *e = Ent::Speaker,
            Node::En(e @ Ent::Speaker) => *e = Ent::Addressee,
            _ => {}
        }
    }
    if let Some(Node::Ev { attrs, .. }) = no.nodes.first_mut() {
        attrs.negative = true;
    }
    let no = no.canonical();
    no.validate().ok()?;
    crate::speech::default_tongue().plan_of(&no, reg)
}
