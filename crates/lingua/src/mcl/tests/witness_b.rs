//! Semantic witnesses of MCL, part two (R5 B02A, rows O01.07 to O01.09): the thing a pronoun stands for, amounts and
//! prices, and what does not change a meaning (the numbering of nodes, the order of roles, the order of the
//! arguments of And and Or). See `witness.rs` for the method.

use super::witness::{args_of, built, concept, ent_at, event, held, held_id};
use super::*;
use crate::english as en;

// ---------------------------------------------------------------- O01.07

/// What the speaker's side has just been told was delivered: one thing, spoken of with a world id.
fn delivered(item: en::Concept, id: u32) -> en::Utterance {
    let mut k = en::Content::new(en::Concept::Give);
    k.agent = en::Arg::Speaker;
    k.thing = en::Arg::Thing { concept: item, det: en::Det::The, referent: Some(id) };
    en::Utterance { act: en::Act::Assert, content: Some(k), cue: None }
}

fn after_deliveries(items: &[(en::Concept, u32)]) -> en::LanguageContext {
    let mut cx = en::LanguageContext::everything();
    for (item, id) in items {
        let u = delivered(*item, *id);
        en::reference::note(&mut cx.mentions, &u);
        cx.last = Some(u);
    }
    cx
}

#[test]
fn it_is_bound_to_the_one_delivered_item_and_two_eligible_items_need_a_repair() {
    use en::LanguageEngine;
    let line = "I'll take it.";
    // one delivered item: "it" is that item, by its id, and nothing is asked
    let one = en::Engine.analyze(line, &after_deliveries(&[(en::Concept::Bread, 7)]));
    assert!(!one.ambiguous_ref);
    assert_eq!(en::repair(&one, &[]), None);
    let said = one.readings.first().and_then(|r| r.utt.content.as_ref()).expect("one reading of the line");
    assert_eq!(said.pred, en::Concept::Take);
    assert!(
        matches!(said.thing, en::Arg::Thing { concept: en::Concept::Bread, referent: Some(7), .. }),
        "{:?}",
        said.thing
    );

    // the same line with a second eligible item: the reading keeps both, and the repair asks which
    let two = en::Engine.analyze(line, &after_deliveries(&[(en::Concept::Bread, 7), (en::Concept::Axe, 8)]));
    assert!(two.ambiguous_ref);
    assert_eq!(en::repair(&two, &[]), Some(en::Repair::AmbiguousReferent));
    let choice = two.seq.choices.first().expect("the tie is a choice of the line");
    assert_eq!(choice.alternatives.len(), 2);
    let mut ids: Vec<Option<u32>> = choice
        .alternatives
        .iter()
        .map(|a| match &a.feature {
            en::sequence::Feature::Referent { is: en::Arg::Thing { referent, .. }, .. } => *referent,
            other => panic!("{other:?}"),
        })
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, [Some(7), Some(8)], "each eligible item, by id, and no third");
    assert_eq!(choice.question, "Which one do you mean?");

    // an item spoken of again is still one record: recency is no tie-breaker between two items
    let again = en::Engine.analyze(line, &after_deliveries(&[(en::Concept::Bread, 7), (en::Concept::Axe, 8), (en::Concept::Axe, 8)]));
    assert!(again.ambiguous_ref, "an item spoken of twice is still one item beside the other");
}

// ---------------------------------------------------------------- O01.08

fn sale(good: &str, count: u16, price: &str) -> Message {
    let nodes = format!("n0 Ev Sell agent:n1 theme:n2 amount:n3 t:fut | n1 En speaker | n2 En D {good} x{count} | n3 Nu {price}");
    built("I will sell loaves for coins.", "Offer", "Sure", "None", &nodes)
}

/// The good, how many of it, the price and whether the price is coins, each read from its own node.
fn terms(m: &Message) -> (Concept, Option<u16>, u32, bool) {
    let c = m.canonical();
    let Node::En(Ent::Desc { concept, count, qualities, of, given }) = held(&c, 0, Role::Theme) else {
        panic!("the theme is not a description: {}", c.spell())
    };
    assert_eq!((qualities.len(), of.is_some(), *given), (0, false, false));
    let Node::Nu { n, coins } = held(&c, 0, Role::Amount) else { panic!("the amount is not a number: {}", c.spell()) };
    (*concept, *count, *n, *coins)
}

#[test]
fn two_loaves_for_three_coins_is_not_three_loaves_for_two_coins() {
    let bread = concept("Bread");
    let base = sale("Bread", 2, "3c");
    let swapped = sale("Bread", 3, "2c");
    assert_eq!(terms(&base), (bread, Some(2), 3, true));
    assert_eq!(terms(&swapped), (bread, Some(3), 2, true));
    assert_ne!(base.canonical().nodes, swapped.canonical().nodes);
    // each of the four fields varies alone, and the other three stay where they were
    let alone = [
        (sale("Bread", 3, "3c"), (bread, Some(3), 3, true)),
        (sale("Bread", 2, "2c"), (bread, Some(2), 2, true)),
        (sale("Meal", 2, "3c"), (concept("Meal"), Some(2), 3, true)),
        (sale("Bread", 2, "3"), (bread, Some(2), 3, false)),
    ];
    let mut prints = vec![base.fingerprint(), swapped.fingerprint()];
    for (m, want) in alone {
        assert_eq!(terms(&m), want);
        assert!(!prints.contains(&m.fingerprint()), "{want:?} is a message of its own");
        prints.push(m.fingerprint());
        let back = Message::from_bytes(&m.to_bytes()).expect("a valid witness decodes");
        assert_eq!(terms(&back), want, "the bytes keep the four fields apart");
    }
    // the roles are what they were said to be: the good is the theme, the price is the amount
    let c = base.canonical();
    assert_eq!(ent_at(&c, 0, Role::Agent), &Ent::Speaker);
    assert_ne!(held_id(&c, 0, Role::Theme), held_id(&c, 0, Role::Amount));
}

#[test]
fn zero_and_the_largest_amounts_are_kept_and_the_next_one_is_refused() {
    // zero and the maximum are valid, in both forms, and nothing wraps
    for (count, price, want) in [(0u16, "0c", (Some(0), 0)), (u16::MAX, "4294967295c", (Some(u16::MAX), u32::MAX))] {
        let m = sale("Bread", count, price);
        assert_eq!((terms(&m).1, terms(&m).2), want);
        let back = Message::from_bytes(&m.to_bytes()).expect("a valid witness decodes");
        assert_eq!((terms(&back).1, terms(&back).2), want, "{price}");
        assert_eq!(Message::parse(&m.spell()).map(|p| terms(&p)), Ok(terms(&m)));
    }
    // one past them is refused where the number is read, not narrowed
    for text in [
        "n0 Ev Sell agent:n1 theme:n2 amount:n3 t:fut | n1 En speaker | n2 En D Bread x65536 | n3 Nu 3c",
        "n0 Ev Sell agent:n1 theme:n2 amount:n3 t:fut | n1 En speaker | n2 En D Bread x2 | n3 Nu 4294967296c",
        "n0 Ev Sell agent:n1 theme:n2 amount:n3 t:fut | n1 En speaker | n2 En D Bread x2 | n3 Nu 99999999999999999999",
        "n0 Ev Sell agent:n1 theme:n2 amount:n3 t:fut | n1 En speaker | n2 En D Bread x-1 | n3 Nu 3c",
        "n0 Ev Sell agent:n1 theme:n2 amount:n3 t:fut | n1 En speaker | n2 En D Bread x2 | n3 Nu -3c",
    ] {
        let line = format!("mcl1 Offer sp:speaker ad:addressee c:Sure s:None | {text}");
        assert!(matches!(Message::parse(&line), Err(Error::Syntax { .. })), "{text}");
    }
    // and in the bytes: the largest count with its last group raised by one, and the same for a price
    let patched = |m: &Message, from: &[u8], to: &[u8]| {
        let mut b = m.to_bytes();
        let at = b.windows(from.len()).position(|w| w == from).expect("the number is in the bytes");
        b[at..at + from.len()].copy_from_slice(to);
        b
    };
    let big_count = sale("Bread", u16::MAX, "3c");
    let b = patched(&big_count, &[0xff, 0xff, 0x03], &[0x80, 0x80, 0x04]);
    assert_eq!(Message::from_bytes(&b), Err(Error::Bytes("an integer is too large")));
    let big_price = sale("Bread", 2, "4294967295c");
    let b = patched(&big_price, &[0xff, 0xff, 0xff, 0xff, 0x0f], &[0x80, 0x80, 0x80, 0x80, 0x10]);
    assert_eq!(Message::from_bytes(&b), Err(Error::Bytes("an integer is too large")));
}

// ---------------------------------------------------------------- O01.09

/// Three deeds that share the speaker, the listener and what is given and taken: a Give, a Pay and a Take.
pub(super) const LEDGER: &str = "n0 Op And n1 n2 n3 | n1 Ev Give agent:n4 theme:n5 recipient:n6 t:past a:done | n2 Ev Pay agent:n4 recipient:n6 amount:n7 t:past a:done | n3 Ev Take agent:n6 theme:n8 source:n4 t:past a:done | n4 En speaker | n5 En D Bread x2 | n6 En addressee | n7 Nu 3c | n8 En D Axe given";

/// The message with node `old` moved to number `new_of[old]` (the root stays), its roles and its And/Or arguments
/// written in the opposite order when asked.
fn rewritten(m: &Message, new_of: &[u8], roles_reversed: bool, args_reversed: bool) -> Message {
    let map = |id: &NodeId| NodeId(new_of[id.0 as usize]);
    let mut slots: Vec<Option<Node>> = vec![None; m.nodes.len()];
    for (old, node) in m.nodes.iter().enumerate() {
        let moved = match node {
            Node::Ev { concept, roles, attrs } => {
                let mut r: Vec<(Role, NodeId)> = roles.iter().map(|(role, id)| (*role, map(id))).collect();
                if roles_reversed {
                    r.reverse();
                }
                Node::Ev { concept: *concept, roles: r, attrs: *attrs }
            }
            Node::Op { op, args } => {
                let mut a: Vec<NodeId> = args.iter().map(&map).collect();
                if args_reversed && matches!(op, Op::And | Op::Or) {
                    a.reverse();
                }
                Node::Op { op: *op, args: a }
            }
            Node::En(Ent::Desc { concept, count, qualities, of, given }) => Node::En(Ent::Desc {
                concept: *concept,
                count: *count,
                qualities: qualities.clone(),
                of: of.map(|o| map(&o)),
                given: *given,
            }),
            other => other.clone(),
        };
        slots[new_of[old] as usize] = Some(moved);
    }
    Message { nodes: slots.into_iter().map(|n| n.expect("a permutation")).collect(), ..m.clone() }
}

/// The numberings tried: every rotation of the non-root nodes, and the reversal.
fn numberings(n: usize) -> Vec<Vec<u8>> {
    let mut all = Vec::new();
    for k in 1..n - 1 {
        all.push((0..n).map(|old| if old == 0 { 0 } else { (1 + (old - 1 + k) % (n - 1)) as u8 }).collect());
    }
    all.push((0..n).map(|old| if old == 0 { 0 } else { (n - old) as u8 }).collect());
    all
}

/// What the ledger says, read from the canonical form: the three deeds in their canonical order, who does each to
/// whom, and which nodes are one node.
fn check_ledger(m: &Message) {
    let c = m.canonical();
    assert_eq!(c.nodes.len(), 9, "{}", c.spell());
    assert!(matches!(&c.nodes[0], Node::Op { op: Op::Or | Op::And, .. }));
    let deeds: Vec<usize> = args_of(&c, 0);
    let names: Vec<Concept> = deeds.iter().map(|d| event(&c, *d).0).collect();
    assert_eq!(names, [concept("Give"), concept("Pay"), concept("Take")], "the order of the arguments is the canonical one");
    let (give, pay, take) = (deeds[0], deeds[1], deeds[2]);
    // who does what to whom: the directional roles stay where they were put
    assert_eq!(ent_at(&c, give, Role::Agent), &Ent::Speaker);
    assert_eq!(ent_at(&c, give, Role::Recipient), &Ent::Addressee);
    assert_eq!(ent_at(&c, pay, Role::Agent), &Ent::Speaker);
    assert_eq!(ent_at(&c, pay, Role::Recipient), &Ent::Addressee);
    assert_eq!(ent_at(&c, take, Role::Agent), &Ent::Addressee);
    assert_eq!(ent_at(&c, take, Role::Source), &Ent::Speaker);
    assert_eq!(held(&c, give, Role::Theme), &Node::En(super::witness::loaf(2)));
    assert_eq!(held(&c, pay, Role::Amount), &Node::Nu { n: 3, coins: true });
    // the shared referents are shared nodes: one speaker, one listener
    assert_eq!(held_id(&c, give, Role::Agent), held_id(&c, pay, Role::Agent));
    assert_eq!(held_id(&c, give, Role::Agent), held_id(&c, take, Role::Source));
    assert_eq!(held_id(&c, give, Role::Recipient), held_id(&c, pay, Role::Recipient));
    assert_eq!(held_id(&c, give, Role::Recipient), held_id(&c, take, Role::Agent));
}

#[test]
fn renumbering_and_reordering_leave_the_canonical_form_alone() {
    for joiner in ["Op And", "Op Or"] {
        let base = built("I gave you bread, paid three coins and you took the axe.", "Assert", "Sure", "Did", &LEDGER.replace("Op And", joiner));
        check_ledger(&base);
        let want = base.canonical();
        let mut moved = 0;
        for (roles_reversed, args_reversed) in [(true, false), (false, true), (true, true), (false, false)] {
            for new_of in numberings(base.nodes.len()) {
                let m = rewritten(&base, &new_of, roles_reversed, args_reversed);
                m.validate().unwrap_or_else(|e| panic!("{e:?}: {}", m.spell()));
                if m.nodes != base.nodes {
                    moved += 1;
                }
                check_ledger(&m);
                assert_eq!(m.canonical().nodes, want.nodes);
                assert_eq!(m.spell(), base.spell());
                assert_eq!(m.fingerprint(), base.fingerprint());
                assert_eq!(m.to_bytes(), base.to_bytes());
                assert_eq!(Message::from_bytes(&m.to_bytes()).map(|b| b.canonical().nodes), Ok(want.nodes.clone()));
            }
        }
        assert!(moved >= 20, "the rewriting must change the numbers it is meant to survive: {moved}");
    }
}

#[test]
fn a_changed_intent_a_swapped_direction_or_a_split_referent_is_another_meaning() {
    let base = built("ledger", "Assert", "Sure", "Did", LEDGER);
    // the intent only: the nodes are the same, the message is not
    let asked = Message { act: Act::Request, ..base.clone() };
    assert_eq!(asked.canonical().nodes, base.canonical().nodes);
    assert_eq!((asked.canonical().act, base.canonical().act), (Act::Request, Act::Assert));
    assert_ne!(asked, base);
    assert_ne!(asked.fingerprint(), base.fingerprint());
    // the direction of one deed: the Give turned round
    let turned = built("ledger", "Assert", "Sure", "Did", &LEDGER.replace("Ev Give agent:n4 theme:n5 recipient:n6", "Ev Give agent:n6 theme:n5 recipient:n4"));
    assert_ne!(turned.canonical().nodes, base.canonical().nodes);
    let c = turned.canonical();
    let give = args_of(&c, 0).into_iter().find(|d| event(&c, *d).0 == concept("Give")).expect("the Give is still there");
    assert_eq!((ent_at(&c, give, Role::Agent), ent_at(&c, give, Role::Recipient)), (&Ent::Addressee, &Ent::Speaker));
    // the order of the arguments of a Before is a direction, not a set
    let pair = "n0 Op Before n1 n2 | n1 Ev Pay agent:n3 recipient:n4 | n2 Ev Take agent:n4 theme:n5 | n3 En speaker | n4 En addressee | n5 En D Axe";
    let (fwd, back) = (
        built("before", "Assert", "Sure", "None", pair),
        built("before", "Assert", "Sure", "None", &pair.replace("Op Before n1 n2", "Op Before n2 n1")),
    );
    assert_ne!(fwd.canonical().nodes, back.canonical().nodes);
    // a referent said once is not two referents: one unknown shared by two deeds, and two unknowns
    let shared = "n0 Op And n1 n2 | n1 Ev Sleep agent:n3 | n2 Ev Labour agent:n3 | n3 En unknown";
    let split = "n0 Op And n1 n2 | n1 Ev Sleep agent:n3 | n2 Ev Labour agent:n4 | n3 En unknown | n4 En unknown";
    let (one, two) = (built("shared", "Assert", "Sure", "None", shared), built("split", "Assert", "Sure", "None", split));
    assert_ne!(one.canonical().nodes, two.canonical().nodes);
    assert_eq!(one.canonical().nodes.len() + 1, two.canonical().nodes.len());
}

/// Two deeds of one shape, one of them sharing its unknown with a third deed: which of the two is written first in the
/// And must not decide the canonical form.
pub(super) const TIE: &str = "n0 Op And n1 n2 n3 | n1 Ev Sleep agent:n4 | n2 Ev Sleep agent:n5 | n3 Ev Labour agent:n4 | n4 En unknown | n5 En unknown";
const TIE_SWAPPED: &str = "n0 Op And n2 n1 n3 | n1 Ev Sleep agent:n4 | n2 Ev Sleep agent:n5 | n3 Ev Labour agent:n4 | n4 En unknown | n5 En unknown";
/// The same, the tied pair inside an And of their own and the third deed beside it.
pub(super) const TIE_NESTED: &str = "n0 Op And n1 n2 | n1 Op And n3 n4 | n2 Ev Labour agent:n5 | n3 Ev Sleep agent:n5 | n4 Ev Sleep agent:n6 | n5 En unknown | n6 En unknown";
const TIE_NESTED_SWAPPED: &str = "n0 Op And n1 n2 | n1 Op And n4 n3 | n2 Ev Labour agent:n5 | n3 Ev Sleep agent:n5 | n4 Ev Sleep agent:n6 | n5 En unknown | n6 En unknown";
/// No sharing at all: three unknowns.
const TIE_APART: &str = "n0 Op And n1 n2 n3 | n1 Ev Sleep agent:n4 | n2 Ev Sleep agent:n5 | n3 Ev Labour agent:n6 | n4 En unknown | n5 En unknown | n6 En unknown";

#[test]
fn arguments_of_an_equal_shape_are_ordered_by_what_they_share_not_by_how_they_were_written() {
    let make = |text: &str| built("someone sleeps, someone else sleeps and that one works", "Assert", "Sure", "None", text);
    let (a, b) = (make(TIE), make(TIE_SWAPPED));
    assert_eq!(a.canonical().nodes, b.canonical().nodes);
    assert_eq!(a.spell(), b.spell());
    assert_eq!(a.fingerprint(), b.fingerprint());
    // written out: the deed that shares nothing comes before the one that shares its unknown with the Labour
    let want = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op And n1 n3 n5 | n1 Ev Labour agent:n2 | n2 En unknown | n3 Ev Sleep agent:n4 | n4 En unknown | n5 Ev Sleep agent:n2";
    assert_eq!(a.spell(), want);
    let (c, d) = (make(TIE_NESTED), make(TIE_NESTED_SWAPPED));
    assert_eq!(c.canonical().nodes, d.canonical().nodes);
    assert_eq!(c.spell(), d.spell());
    // the sharing is meaning: with none of it, the message is another one
    assert_ne!(make(TIE_APART).canonical().nodes, a.canonical().nodes);
    // the canonical form is its own canonical form, and the bytes of it read back to it
    assert_eq!(a.canonical().canonical().nodes, a.canonical().nodes);
    assert_eq!(Message::from_bytes(&a.to_bytes()).map(|m| m.canonical().nodes), Ok(a.canonical().nodes));
}

/// Every valid witness of this file and of `witness.rs`, with a name: the messages the bounds tests round-trip.
pub(super) fn all_witnesses() -> Vec<(&'static str, Message)> {
    use super::witness::*;
    let told = |nodes: &str| built("told", "Report", "Heard", "Told(P4)", nodes);
    let plain = |nodes: &str| built("plain", "Assert", "Sure", "None", nodes);
    vec![
        ("O01.01 I gave you a loaf", built("gave", "Assert", "Sure", "Did", GAVE)),
        ("O01.01 you gave me a loaf", built("gave back", "Assert", "Sure", "Did", GAVE_BACK)),
        ("O01.02 he said I did not pay", told(SAID_NOT_PAID)),
        ("O01.02 he said I paid", told(SAID_PAID)),
        ("O01.02 he did not say I paid", plain(NOT_SAID_PAID)),
        ("O01.02 he said: I did not pay", told(QUOTED_NOT_PAID)),
        ("O01.02 I paid", built("paid", "Assert", "Sure", "Did", PAID)),
        ("O01.02 I did not pay", built("not paid", "Assert", "Sure", "Did", NOT_PAID)),
        ("O01.03 if I sell it, I will pay", built("plan", "Promise", "Sure", "None", IF_SELL_THEN_PAY)),
        ("O01.03 if I pay, will you deliver", built("ask", "AskIf", "DontKnow", "None", IF_PAY_THEN_BRING)),
        ("O01.03 if I sold it, I paid", plain(IF_SOLD_PAID)),
        ("O01.04 I paid before I left", plain(PAY_THEN_LEAVE)),
        ("O01.04 I left before I paid", plain(LEAVE_THEN_PAY)),
        ("O01.04 I left after I paid", plain(LEFT_AFTER_PAYING)),
        ("O01.05 I may have given you a loaf", plain(&GAVE_HELD.replace("{m}", " m:may"))),
        ("O01.05 I must have given you a loaf", plain(&GAVE_HELD.replace("{m}", " m:must"))),
        ("O01.06 Mara told me the smith took my axe", told(TOOK)),
        ("O01.08 two loaves for three coins", sale("Bread", 2, "3c")),
        ("O01.09 the ledger", plain(LEDGER)),
        ("O01.09 the tied sleepers", plain(TIE)),
        ("O01.09 the nested tied sleepers", plain(TIE_NESTED)),
    ]
}
