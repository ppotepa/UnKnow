//! The messages of the dialogue recipes (the recipes of `constructions/turns-*.ron`, round R3), one family of tags at a time: goods,
//! place, people, work, time, story and courtesy. Each asserts the act, the event and the roles of the message. Written by
//! reading the source; not compiled or run.

use super::*;
use crate::mcl::{legend, Ent, Node, NodeId, Role, Tense};

/// Switches the message switch for a test and back to the default at its end.
struct Messages(bool);
impl Messages {
    fn set(on: bool) -> Messages {
        let was = message_on();
        set_message(on);
        Messages(was)
    }
}
impl Drop for Messages {
    fn drop(&mut self) {
        set_message(self.0);
    }
}

/// The message the recipe of the construction gives to the line.
fn said(line: &str, construction: &str) -> Message {
    let _on = Messages::set(true);
    let found = meant(line);
    let (_, message) = found.into_iter().find(|(c, _)| c.name() == construction).unwrap_or_else(|| panic!("{line}: {construction} does not read it"));
    message.unwrap_or_else(|| panic!("{line}: {construction} gives no message"))
}

fn event(m: &Message) -> (&'static str, Vec<(Role, NodeId)>) {
    match &m.nodes[0] {
        Node::Ev { concept, roles, .. } => (legend::name_of(*concept), roles.clone()),
        other => panic!("no event at the root: {other:?}"),
    }
}

fn filler<'a>(m: &'a Message, role: Role) -> &'a Node {
    let (_, roles) = event(m);
    let id = roles.iter().find(|(r, _)| *r == role).unwrap_or_else(|| panic!("no {} in {}", role.name(), m.spell())).1;
    &m.nodes[usize::from(id.0)]
}

/// The concept a description names at a role, and whether it is given.
fn described(m: &Message, role: Role) -> (&'static str, bool, Option<u16>) {
    match filler(m, role) {
        Node::En(Ent::Desc { concept, given, count, .. }) => (legend::name_of(*concept), *given, *count),
        other => panic!("{} is no description: {other:?}", role.name()),
    }
}

fn is(m: &Message, role: Role, ent: Ent) -> bool {
    matches!(filler(m, role), Node::En(e) if *e == ent)
}

fn tense(m: &Message) -> Option<Tense> {
    match &m.nodes[0] {
        Node::Ev { attrs, .. } => attrs.tense.map(|t| t.0),
        _ => None,
    }
}

#[test]
fn goods_the_price_asked_for_a_ware_is_the_cost_of_that_ware() {
    let m = said("What do you charge for bread?", "ask-rate");
    assert_eq!((m.act, event(&m).0), (crate::mcl::Act::AskWh, "Cost"), "{}", m.spell());
    assert_eq!(described(&m, Role::Theme), ("Bread", false, None));
    assert!(is(&m, Role::Amount, Ent::Asked));
    let counted = said("How much for three loaves?", "counted-price");
    assert_eq!(described(&counted, Role::Theme), ("Bread", false, Some(3)), "{}", counted.spell());
}

#[test]
fn goods_the_stock_asked_of_the_listener_is_what_the_listener_has() {
    let m = said("How many loaves have you got?", "stock-count");
    assert_eq!((m.act, event(&m).0), (crate::mcl::Act::AskWh, "Have"), "{}", m.spell());
    assert!(is(&m, Role::Agent, Ent::Addressee));
    assert_eq!(described(&m, Role::Theme).0, "Bread");
    assert!(is(&m, Role::Amount, Ent::Asked));
    let any = said("Do you have any bread?", "stock-available");
    assert_eq!((any.act, event(&any).0), (crate::mcl::Act::AskIf, "Have"));
    let wish = said("I'd like one loaf, please.", "counted-wish");
    assert_eq!((wish.act, event(&wish).0), (crate::mcl::Act::Assert, "Want"));
    assert!(is(&wish, Role::Agent, Ent::Speaker));
    assert_eq!(described(&wish, Role::Theme), ("Bread", false, Some(1)));
}

#[test]
fn place_where_a_place_is_asks_the_place_of_that_place() {
    let m = said("Where is the forge?", "locate-place");
    assert_eq!((m.act, event(&m).0), (crate::mcl::Act::AskWh, "Be"), "{}", m.spell());
    assert_eq!(described(&m, Role::Theme), ("Forge", true, None));
    assert!(is(&m, Role::Place, Ent::Asked));
    let near = said("Is the inn nearby?", "near-place");
    assert_eq!((near.act, event(&near).0), (crate::mcl::Act::AskIf, "Be"));
    assert_eq!(described(&near, Role::Quality).0, "Near");
    let home = said("Where is your home?", "where-home");
    assert_eq!(event(&home).0, "Live");
    assert!(is(&home, Role::Agent, Ent::Addressee) && is(&home, Role::Place, Ent::Asked));
}

#[test]
fn people_what_the_listener_needs_or_has_of_kin() {
    let need = said("What do you need?", "ask-personal-need");
    assert_eq!((need.act, event(&need).0), (crate::mcl::Act::AskWh, "Need"), "{}", need.spell());
    assert!(is(&need, Role::Agent, Ent::Addressee) && is(&need, Role::Theme, Ent::Asked));
    let help = said("Do you need a hand?", "ask-personal-help");
    assert_eq!(described(&help, Role::Theme).0, "Help");
    let kin = said("Have you got any children?", "children");
    assert_eq!((kin.act, event(&kin).0), (crate::mcl::Act::AskIf, "Have"));
    assert_eq!(described(&kin, Role::Theme).0, "Child");
}

#[test]
fn work_a_shop_is_open_or_a_person_keeps_it() {
    let open = said("Is the shop open now?", "opening");
    assert_eq!((open.act, event(&open).0), (crate::mcl::Act::AskIf, "BusinessOpen"), "{}", open.spell());
    assert_eq!(described(&open, Role::Theme), ("Shop", true, None));
    // the night is not said by this recipe: a line it does not hold has no message and the form stays
    let _on = Messages::set(true);
    let night = meant("Is the shop open at night?");
    assert!(night.iter().any(|(c, _)| c.name() == "opening") && night.iter().all(|(_, m)| m.is_none()));
    let keeper = said("Who runs the inn?", "run-site");
    assert_eq!((keeper.act, event(&keeper).0), (crate::mcl::Act::AskWh, "Own"));
    assert!(is(&keeper, Role::Agent, Ent::Asked));
    assert_eq!(described(&keeper, Role::Theme), ("Inn", true, None));
}

#[test]
fn time_what_was_done_on_a_day_and_when_a_payment_can_be_made() {
    let day = said("What did you do yesterday?", "day-account");
    assert_eq!((day.act, event(&day).0, tense(&day)), (crate::mcl::Act::AskWh, "Do", Some(Tense::Past)), "{}", day.spell());
    assert_eq!(described(&day, Role::Time).0, "Yesterday");
    assert!(is(&day, Role::Theme, Ent::Asked));
    let pay = said("Can I pay tomorrow?", "deferred-pay");
    assert_eq!((pay.act, event(&pay).0), (crate::mcl::Act::AskIf, "Pay"));
    assert!(is(&pay, Role::Agent, Ent::Speaker) && is(&pay, Role::Recipient, Ent::Addressee));
    assert_eq!(described(&pay, Role::Time).0, "Tomorrow");
}

#[test]
fn story_a_question_about_the_story_has_a_form_and_no_message() {
    let _on = Messages::set(true);
    let found = meant("What was the last thing?");
    assert!(found.iter().any(|(c, _)| c.form == Form::Story(Story::Last)), "the form of story navigation stays");
    assert!(found.iter().all(|(_, m)| m.is_none()), "it refers to the story told before and says nothing of its own");
}

#[test]
fn courtesy_a_greeting_a_thanks_and_the_short_answers_are_acts_with_no_event() {
    for (line, construction, act) in [
        ("Hello there, friend.", "greeting", crate::mcl::Act::Greet),
        ("Good night to you.", "farewell", crate::mcl::Act::Farewell),
        ("Thank you.", "gratitude", crate::mcl::Act::Thank),
        ("Yes, please.", "affirmation", crate::mcl::Act::Accept),
        ("No.", "denial", crate::mcl::Act::Refuse),
    ] {
        let m = said(line, construction);
        assert_eq!(m.act, act, "{line}");
        assert!(matches!(m.nodes[0], Node::En(Ent::Unknown)), "{line}: {}", m.spell());
    }
}

#[test]
fn the_message_is_given_only_with_the_switch_on_and_the_form_is_the_same() {
    let line = "What do you charge for bread?";
    let on = { let _on = Messages::set(true); meant(line) };
    let off = { let _off = Messages::set(false); meant(line) };
    assert!(on.iter().any(|(_, m)| m.is_some()));
    assert!(off.iter().all(|(_, m)| m.is_none()));
    let forms = |v: &[(Candidate, Option<Message>)]| v.iter().map(|(c, _)| c.form.clone()).collect::<Vec<_>>();
    assert_eq!(forms(&on), forms(&off));
    let _off = Messages::set(false);
    assert_eq!(candidates(line).into_iter().map(|c| c.form).collect::<Vec<_>>(), forms(&on));
}

#[test]
fn the_recipes_of_the_dialogue_grammar_compile_and_name_real_constructions() {
    let done = recipes::all();
    assert!(done.faults.is_empty(), "every recipe of the turns is sound: {:#?}", done.faults);
    assert_eq!(done.recipes.len(), grammar().constructions().len());
    assert_eq!(done.recipes.iter().filter(|r| r.is_some()).count(), 197);
}

#[test]
fn a_faulty_block_is_skipped_and_named_and_the_others_still_read() {
    let text = "recipe no-such-construction\n  meaning Greet graph n0 En unknown\nrecipe greeting\n  meaning Greet graph n0 En unknown\n  ignore opening listener\nrecipe farewell\n  meaning Farewell graph n0 En unknown\n  ignore nothing-of-the-seq\n";
    let done = recipes::compile_all(grammar().constructions(), text);
    assert_eq!(done.faults.len(), 2, "{:?}", done.faults);
    assert!(done.faults[0].contains("no-such-construction") && done.faults[1].contains("farewell"), "{:?}", done.faults);
    let at = |name: &str| grammar().constructions().iter().position(|c| c.name == name).unwrap();
    assert!(done.recipes[at("greeting")].is_some() && done.recipes[at("farewell")].is_none());
}

#[test]
fn a_labelled_literal_of_the_seq_is_an_item_a_recipe_may_name() {
    // "i":seller and "today":time? are literals with labels: `ignore seller` and a bind at `time` must pass `check`
    let done = recipes::all();
    let at = |name: &str| grammar().constructions().iter().position(|c| c.name == name).unwrap();
    assert!(done.recipes[at("player-sells")].is_some(), "{:?}", done.faults);
    assert!(done.recipes[at("refuse-item")].is_some(), "{:?}", done.faults);
}

#[test]
fn every_recipe_reads_the_examples_of_its_construction() {
    let recipes = &recipes::all().recipes;
    let mut failures = Vec::new();
    for (c, r) in grammar().constructions().iter().zip(recipes) {
        if r.is_none() {
            continue;
        }
        for example in &c.examples {
            let _on = Messages::set(true);
            let ok = meant(example).into_iter().any(|(cand, m)| cand.name() == c.name && m.is_some());
            if !ok {
                failures.push(format!("{}: {example}", c.name));
            }
        }
    }
    assert!(failures.is_empty(), "examples with no message from their own recipe: {failures:#?}");
}
