//! A correction changes the one role it addresses and keeps the rest of the earlier move ("Two, sorry, three loaves";
//! "I meant five coins, not five loaves"). Pure, over typed messages: the role is found by the entity's type, never by
//! words. A correction that fits no role, or fits two, or would put a thing where coins stood, is not applied: the
//! caller asks instead (`Amend::Ask`).

use lingua::mcl::legend::{self, Class};
use lingua::mcl::select::{role, root_event};
use lingua::mcl::{Act as MAct, Ent, Message, Node, NodeId, Role};

/// What a correction came to.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Amend {
    /// The earlier move with the one addressed role changed.
    Changed(Message),
    /// The correction does not fit exactly one role by type: ask which is meant.
    Ask,
}

/// The type a filler has as a slot of a move.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Slot {
    Money,
    Count,
    Person,
    Place,
    Time,
    Thing,
}

fn slot_of_concept(c: lingua::mcl::Concept) -> Slot {
    match legend::get(c).map(|e| e.class) {
        Some(Class::Person) => Slot::Person,
        Some(Class::Place) => Slot::Place,
        Some(Class::Time) => Slot::Time,
        _ => Slot::Thing,
    }
}

fn slot(n: &Node) -> Option<Slot> {
    match n {
        Node::Nu { coins: true, .. } => Some(Slot::Money),
        Node::Nu { coins: false, .. } => Some(Slot::Count),
        Node::En(Ent::Person(_) | Ent::Name(_) | Ent::Speaker | Ent::Addressee) => Some(Slot::Person),
        Node::En(Ent::Place(_)) => Some(Slot::Place),
        Node::En(Ent::Thing(_)) => Some(Slot::Thing),
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => Some(slot_of_concept(*concept)),
        _ => None,
    }
}

/// A slot the earlier move left open takes any value.
fn open(n: &Node) -> bool {
    matches!(n, Node::En(Ent::Unknown | Ent::Asked))
}

/// The filler a leaf node of a correction message carries, if it is one the correction can move: an entity that points at
/// no other node, or a number.
fn leaf(n: &Node) -> Option<Node> {
    match n {
        Node::En(Ent::Desc { of: Some(_), .. }) => None,
        Node::En(_) | Node::Nu { .. } => Some(n.clone()),
        _ => None,
    }
}

/// The new filler for a slot that held `old`, when `new` may stand there: the same type, an open slot, or a bare count on
/// a counted description (only the count changes). `None` when it does not fit.
fn fitted(old: &Node, new: &Node) -> Option<Node> {
    if open(old) {
        return Some(new.clone());
    }
    if let (Node::En(Ent::Desc { concept, qualities, of, given, count: Some(_) }), Node::Nu { n, coins: false }) = (old, new) {
        let count = u16::try_from(*n).ok()?;
        return Some(Node::En(Ent::Desc { concept: *concept, count: Some(count), qualities: qualities.clone(), of: *of, given: *given }));
    }
    (slot(old)? == slot(new)?).then(|| new.clone())
}

/// The earlier move's roles with their fillers.
fn filled(earlier: &Message) -> Option<(lingua::mcl::NodeId, Vec<(Role, Node)>)> {
    let (ev, _) = root_event(earlier)?;
    let Some(Node::Ev { roles, .. }) = earlier.nodes.get(usize::from(ev.0)) else { return None };
    let rows = roles.iter().filter_map(|(r, _)| role(earlier, ev, *r).map(|n| (*r, n.clone()))).collect();
    Some((ev, rows))
}

/// The message with `role` of the event `ev` pointing at a new node holding `put`. The role is one the event already has,
/// so the move's own concept decides which roles exist; no table of verbs is consulted.
fn put_role(m: &Message, ev: NodeId, role: Role, put: Node) -> Message {
    let mut m = m.clone();
    let Ok(id) = u8::try_from(m.nodes.len()) else { return m };
    m.nodes.push(put);
    if let Some(Node::Ev { roles, .. }) = m.nodes.get_mut(usize::from(ev.0)) {
        for (r, at) in roles.iter_mut() {
            if *r == role {
                *at = NodeId(id);
            }
        }
    }
    m.canonical()
}

/// Moves a name of the correction into the earlier message's table and returns the filler pointing at it.
fn carried(base: &mut Message, from: &Message, n: Node) -> Option<Node> {
    let Node::En(Ent::Name(k)) = n else { return Some(n) };
    let name = from.names.get(usize::from(k))?.clone();
    let at = match base.names.iter().position(|x| *x == name) {
        Some(i) => i,
        None => {
            base.names.push(name);
            base.names.len() - 1
        }
    };
    Some(Node::En(Ent::Name(u8::try_from(at).ok()?)))
}

/// The earlier move with the correction applied to the one role it addresses.
///
/// `fix` is the correction: a message whose event names the corrected roles, or a bare filler (one entity or number node).
/// `wrong` is the value being taken back when the speaker said it ("not five loaves"): the role that holds exactly that
/// value is the one addressed, and its type may change. Without it the role is the one of the same type, and it must be
/// the only one; a role the earlier move does not have, a type that fits none or two, or a result the language will not
/// hold gives `Ask`.
pub fn amend(earlier: &Message, fix: &Message, wrong: Option<&Message>) -> Amend {
    let Some((_, rows)) = filled(earlier) else { return Amend::Ask };
    let mut base = earlier.clone();
    let mut edits: Vec<(Role, Node)> = Vec::new();
    match root_event(fix) {
        Some((fev, _)) => {
            let Some(Node::Ev { roles, .. }) = fix.nodes.get(usize::from(fev.0)) else { return Amend::Ask };
            for (r, _) in roles {
                // A role the correction leaves `unknown` is not addressed.
                if matches!(role(fix, fev, *r), Some(Node::En(Ent::Unknown))) {
                    continue;
                }
                let Some(new) = role(fix, fev, *r).and_then(leaf).and_then(|n| carried(&mut base, fix, n)) else { return Amend::Ask };
                let Some((_, old)) = rows.iter().find(|(x, _)| x == r) else { return Amend::Ask };
                let Some(put) = fitted(old, &new) else { return Amend::Ask };
                edits.push((*r, put));
            }
        }
        None => {
            let [only] = fix.nodes.as_slice() else { return Amend::Ask };
            let Some(new) = leaf(only).and_then(|n| carried(&mut base, fix, n)) else { return Amend::Ask };
            let taken_back = wrong.and_then(|w| match w.nodes.as_slice() {
                [n] => leaf(n),
                _ => None,
            });
            // The role a question asks for is what it wants to know: no filler replaces it.
            let stands = |n: &Node| !matches!(n, Node::En(Ent::Asked));
            let mut hits = rows.iter().filter(|(_, old)| match &taken_back {
                Some(w) => old == w,
                None => stands(old) && fitted(old, &new).is_some(),
            });
            let (r, old) = match (hits.next(), hits.next()) {
                (Some(hit), None) => hit,
                // A thing of another kind ("the smith" after the inn): the one thing the question names, when it names one.
                (None, _) if taken_back.is_none() && earlier.act == MAct::AskWh => {
                    let mut named = rows.iter().filter(|(_, o)| stands(o) && matches!(o, Node::En(e) if !matches!(e, Ent::Unknown | Ent::Speaker | Ent::Addressee)));
                    let (Some(only), None) = (named.next(), named.next()) else { return Amend::Ask };
                    only
                }
                _ => return Amend::Ask,
            };
            let put = if taken_back.is_some() { new } else { fitted(old, &new).unwrap_or(new) };
            edits.push((*r, put));
        }
    }
    if edits.is_empty() {
        return Amend::Ask;
    }
    let mut out = base;
    let Some((ev, _)) = filled(&out) else { return Amend::Ask };
    for (r, put) in &edits {
        out = put_role(&out, ev, *r, put.clone());
    }
    // Only the addressed roles may differ, and each must now hold what was put there.
    let Some((_, after)) = filled(&out) else { return Amend::Ask };
    let held = edits.iter().all(|(r, put)| after.iter().any(|(x, n)| x == r && n == put));
    let kept = rows.iter().filter(|(r, _)| !edits.iter().any(|(e, _)| e == r)).all(|row| after.contains(row));
    if held && kept && out.validate().is_ok() { Amend::Changed(out) } else { Amend::Ask }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(text: &str) -> Message {
        Message::parse(text).expect("valid MCL fixture")
    }

    fn buy(theme: &str, amount: &str) -> Message {
        msg(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 amount:n3 | n1 En speaker | n2 En {theme} | n3 Nu {amount}"))
    }

    /// A bare filler said as a correction: one entity or number node, no event around it.
    fn fragment(node: Node) -> Message {
        let mut m = msg("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 En D Bread");
        m.nodes = vec![node];
        m
    }

    fn number(n: u32, coins: bool) -> Message {
        fragment(Node::Nu { n, coins })
    }

    fn roles_of(m: &Message) -> Vec<(Role, Node)> {
        filled(m).expect("an event").1
    }

    #[test]
    fn two_sorry_three_loaves_changes_only_the_count_of_the_theme() {
        let earlier = buy("D Bread x2", "4c");
        let Amend::Changed(out) = amend(&earlier, &number(3, false), None) else { panic!("a count fits the one counted theme") };
        let (before, after) = (roles_of(&earlier), roles_of(&out));
        assert!(matches!(after.iter().find(|(r, _)| *r == Role::Theme), Some((_, Node::En(Ent::Desc { count: Some(3), .. })))));
        for role in [Role::Agent, Role::Amount] {
            assert_eq!(before.iter().find(|(r, _)| *r == role), after.iter().find(|(r, _)| *r == role), "{role:?} is kept");
        }
    }

    #[test]
    fn i_meant_five_coins_not_five_loaves_changes_only_the_amount() {
        let earlier = msg("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 amount:n3 | n1 En speaker | n2 En D Bread | n3 Nu 5");
        let Amend::Changed(out) = amend(&earlier, &number(5, true), Some(&number(5, false))) else { panic!("the taken-back value names the role") };
        let after = roles_of(&out);
        assert!(after.contains(&(Role::Amount, Node::Nu { n: 5, coins: true })));
        assert!(after.iter().any(|(r, n)| *r == Role::Theme && matches!(n, Node::En(Ent::Desc { count: None, .. }))), "the theme is kept");
        assert_eq!(roles_of(&earlier).len(), after.len());
    }

    #[test]
    fn a_correction_of_another_type_than_any_slot_asks_instead_of_overwriting() {
        let earlier = buy("D Bread x2", "4c");
        assert_eq!(amend(&earlier, &fragment(Node::En(Ent::Place(4))), None), Amend::Ask);
        // A thing-slot filler (a described bread) fits the theme alone, never the coins or the agent.
        let Amend::Changed(out) = amend(&earlier, &fragment(Node::En(Ent::Thing(9))), None) else { panic!("one thing slot") };
        assert!(roles_of(&out).contains(&(Role::Amount, Node::Nu { n: 4, coins: true })));
    }

    #[test]
    fn a_correction_naming_a_role_the_move_lacks_asks() {
        let earlier = msg("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 | n1 En speaker | n2 En D Bread");
        let fix = msg("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 amount:n3 | n1 En unknown | n2 En unknown | n3 Nu 5c");
        assert_eq!(amend(&earlier, &fix, None), Amend::Ask);
    }

    #[test]
    fn an_event_correction_changes_its_named_role_and_keeps_the_others() {
        let earlier = buy("D Bread x2", "4c");
        let fix = msg("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 amount:n3 | n1 En unknown | n2 En unknown | n3 Nu 6c");
        let Amend::Changed(out) = amend(&earlier, &fix, None) else { panic!("the amount is addressed") };
        let (before, after) = (roles_of(&earlier), roles_of(&out));
        assert!(after.contains(&(Role::Amount, Node::Nu { n: 6, coins: true })));
        for role in [Role::Agent, Role::Theme] {
            assert_eq!(before.iter().find(|(r, _)| *r == role), after.iter().find(|(r, _)| *r == role));
        }
    }

    #[test]
    fn a_thing_of_another_kind_takes_the_place_of_the_one_the_question_names() {
        let asked = msg("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Inn given | n2 En asked");
        let smith = Node::En(Ent::Desc { concept: legend::concept("Smith").unwrap(), count: None, qualities: Vec::new(), of: None, given: true });
        let Amend::Changed(m) = amend(&asked, &fragment(smith), None) else { panic!("no change") };
        assert!(m.spell().contains("Smith") && !m.spell().contains("Inn") && m.spell().contains("asked"));
    }
}
