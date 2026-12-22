//! The readers `Coins`, `Name` and `Poss` of a `bind` (bind_money.rs), on the words they read, and the messages of the
//! dialogue recipes that use them. The expected texts are the messages the older reader gives for the same lines.

use super::money::{coins, count, name, poss};
use crate::english::dialogue::{message_on, meant, set_message};
use crate::english::graph::classes::{classify, Word};
use crate::mcl::{legend, Ent, Node, NodeId};

/// The words of a phrase, without the mark that ends the line.
fn words(text: &str) -> Vec<Word> {
    let mut w = classify(text);
    w.pop();
    w
}

fn concept(name: &str) -> crate::mcl::Concept {
    legend::concept(name).unwrap_or_else(|| panic!("{name} is not in the legend"))
}

#[test]
fn a_sum_is_a_number_and_the_word_for_a_coin() {
    assert_eq!(coins(&words("three coins")), Some(Node::Nu { n: 3, coins: true }));
    assert_eq!(coins(&words("12 coins")), Some(Node::Nu { n: 12, coins: true }));
    assert_eq!(coins(&words("a coin")), Some(Node::Nu { n: 1, coins: true }));
    assert_eq!(coins(&words("two silver")), None, "silver names no coin");
    assert_eq!(coins(&words("three loaves")), None);
    assert_eq!(coins(&words("coins")), None, "no number");
    assert_eq!(coins(&words("zero coins")), None);
}

#[test]
fn a_number_alone_counts_without_a_coin() {
    assert_eq!(count(&words("two")), Some(Node::Nu { n: 2, coins: false }));
    assert_eq!(count(&words("12")), Some(Node::Nu { n: 12, coins: false }));
    assert_eq!(count(&words("zero")), None);
    assert_eq!(count(&words("two cups")), None, "a counted noun is a lot");
}

#[test]
fn a_name_is_the_whole_run_of_capitalised_words() {
    let mut names = Vec::new();
    assert_eq!(name(&words("Old Tom Miller"), &mut names), Some(Ent::Name(0)));
    assert_eq!(name(&words("The Ember Plow"), &mut names), Some(Ent::Name(1)));
    assert_eq!(name(&words("Old Tom Miller"), &mut names), Some(Ent::Name(0)), "the same name is the same entry");
    assert_eq!(names, ["Old Tom Miller", "The Ember Plow"]);
    assert_eq!(name(&words("old Tom"), &mut names), None, "a lower-case word is no part of a name");
    assert_eq!(name(&words("Old Tom Miller Junior"), &mut names), None, "four words are no name");
    assert_eq!(name(&words("Bread"), &mut names), None, "a lone noun stays a noun");
}

#[test]
fn a_possessive_is_the_possessor_and_the_thing_that_points_to_it() {
    let mut names = Vec::new();
    let desc = |c: &str, at: u8| Node::En(Ent::Desc { concept: concept(c), count: None, qualities: Vec::new(), of: Some(NodeId(at)), given: true });
    assert_eq!(poss(&words("my grain"), &mut names, 3), Some(vec![Node::En(Ent::Speaker), desc("Grain", 3)]));
    assert_eq!(poss(&words("your axe"), &mut names, 1), Some(vec![Node::En(Ent::Addressee), desc("Axe", 1)]));
    assert_eq!(poss(&words("Tom's axe"), &mut names, 2), Some(vec![Node::En(Ent::Name(0)), desc("Axe", 2)]));
    assert_eq!(names, ["Tom"]);
    assert_eq!(poss(&words("his axe"), &mut names, 1), None, "a third person is no one of the talk");
    assert_eq!(poss(&words("the axe"), &mut names, 1), None);
    assert_eq!(poss(&words("my"), &mut names, 1), None);
}

/// Switches the message switch on for a test and back to what it was.
struct Messages(bool);
impl Messages {
    fn on() -> Messages {
        let was = message_on();
        set_message(true);
        Messages(was)
    }
}
impl Drop for Messages {
    fn drop(&mut self) {
        set_message(self.0);
    }
}

/// The message the recipe of the construction gives the line, printed.
fn said(line: &str, construction: &str) -> String {
    let _on = Messages::on();
    let (_, message) = meant(line).into_iter().find(|(c, _)| c.name() == construction).unwrap_or_else(|| panic!("{line}: {construction} does not read it"));
    message.unwrap_or_else(|| panic!("{line}: {construction} gives no message")).spell()
}

const HEAD: &str = "sp:speaker ad:addressee c:Sure s:None";

#[test]
fn a_sum_of_coins_is_the_amount_the_older_reader_gives() {
    let pay = "Ev Pay agent:n1 recipient:n2 amount:n3 | n1 En speaker | n2 En addressee | n3 Nu";
    assert_eq!(said("Would you take three coins?", "counteroffer"), format!("mcl1 Propose {HEAD} | n0 {pay} 3c"));
    assert_eq!(said("What about two coins?", "revise-sum"), format!("mcl1 Propose {HEAD} | n0 {pay} 2c"));
    assert_eq!(said("What about 12 coins?", "revise-sum"), format!("mcl1 Propose {HEAD} | n0 {pay} 12c"));
    assert_eq!(
        said("I'll give you two coins.", "offer-coins"),
        format!("mcl1 Promise {HEAD} | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:fut | n1 En speaker | n2 Nu 2c | n3 En addressee")
    );
}

#[test]
fn a_possessive_is_the_thing_with_its_owner_the_older_reader_gives() {
    assert_eq!(
        said("Would you buy my grain?", "ask-buyer-owned"),
        format!("mcl1 Request {HEAD} | n0 Ev Buy agent:n1 theme:n2 | n1 En addressee | n2 En D Grain of:n3 given | n3 En speaker")
    );
    assert_eq!(
        said("May I borrow your axe?", "ask-loan"),
        format!("mcl1 Request {HEAD} | n0 Ev Borrow agent:n1 theme:n2 source:n4 | n1 En speaker | n2 En D Axe of:n3 given | n3 En addressee | n4 En unknown")
    );
}

#[test]
fn a_name_of_several_words_is_one_named_entity() {
    let owner = said("Who owns The Ember Plow?", "named-owner");
    assert!(owner.starts_with("mcl1 AskWh") && owner.contains("Ev Own agent:n1 theme:n2") && owner.ends_with("| n1 En asked | n2 En name:0 | names The Ember Plow"), "{owner}");
    let when = said("When does Sarner Goods open?", "named-opens-when");
    assert!(when.contains("Ev BusinessOpen theme:n1 time:n2") && when.ends_with("| n1 En name:0 | n2 En asked | names Sarner Goods"), "{when}");
    assert!(said("Is The Ember Plow open?", "named-opening").ends_with("| n1 En name:0 | names The Ember Plow"));
    assert!(said("Who runs Sarner Goods?", "named-manager").ends_with("| n1 En asked | n2 En name:0 | names Sarner Goods"));
}

#[test]
fn a_phrase_the_reader_cannot_read_leaves_the_line_to_the_older_reader() {
    let _on = Messages::on();
    let none = |line: &str, construction: &str| meant(line).into_iter().find(|(c, _)| c.name() == construction).is_some_and(|(_, m)| m.is_none());
    assert!(none("May I borrow it?", "ask-loan"), "'it' is no possessive");
    assert!(meant("Is it open?").into_iter().all(|(c, _)| c.name() != "named-opening"));
}

#[test]
fn what_is_used_instead_is_not_said_so_the_theme_is_unknown() {
    assert_eq!(
        said("Can I use yours instead?", "ask-personal-use"),
        format!("mcl1 Request {HEAD} | n0 Ev Use agent:n1 theme:n2 | n1 En speaker | n2 En unknown")
    );
}
