//! Tests of the constructions of simple clauses (packet 4L7).
//!
//! Corpus count (test `corpus_examples_compose`): 60 of 82 messages of docs/mcl-examples.txt compose;
//! the rest are two propositions (packet 4L8) or an attitude of the speaker (packet 4L9).

use super::*;
use crate::english::compose::Style;
use crate::mcl::{Act, Ent, Message};

const EXAMPLES: &str = include_str!("../../../../../docs/mcl-examples.txt");
// The table the compiler writes from languages/en/catalogue/*.ron (OUT_DIR/en/lingua-constructions.tsv).
const TABLE: &str = include_str!(concat!(env!("OUT_DIR"), "/en/lingua-constructions.tsv"));
const ON: Style = Style { contract: true };

/// The sex of the people of the tests: odd ids are men, even ids women.
fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

fn say_with(m: &Message, sex: &dyn Fn(&Ent) -> Option<bool>) -> Result<String, Gap> {
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex, name: &crate::english::constructions::nobody };
    say(m, &who, ON)
}

#[test]
fn a_sale_refused_with_a_stock_limit_words_the_bare_count() {
    use crate::english::say::{Np, Say};
    use crate::english::{Act as SpeechAct, Concept, Time};
    let refusal = || Say::new(SpeechAct::Refuse, Concept::Have).agent(Np::Speaker);
    for (n, expected) in [(2, "I only have two."), (8, "I only have eight.")] {
        let m = refusal().qty(n).message();
        assert_eq!(say_with(&m, &parity).unwrap(), expected, "{m:?}");
    }
    for other in [
        refusal().coins(8),
        refusal().qty(8).time(Time::Tomorrow),
        refusal().thing(Np::Bare(Concept::Bread)).qty(8),
        Say::new(SpeechAct::Assert, Concept::Have).agent(Np::Speaker).qty(8),
        Say::new(SpeechAct::Refuse, Concept::Have).agent(Np::Addressee).qty(8),
    ] {
        assert!(!matches!(say_with(&other.message(), &parity).as_deref(), Ok("I only have eight.")));
    }
}

fn say_text(text: &str) -> Result<String, Gap> {
    let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    say_with(&m, &parity)
}

/// Every message of the corpus: the line of each E block and each answer's `say`, with its id.
fn corpus() -> Vec<(String, Message)> {
    let mut out = Vec::new();
    let mut id = String::new();
    let mut k = 0;
    for line in EXAMPLES.lines() {
        if let Some(rest) = line.strip_prefix("# ") {
            id = rest.split_whitespace().next().unwrap_or("").to_string();
            k = 0;
            continue;
        }
        let text = if let Some(t) = line.strip_prefix("mcl: ") {
            Some(t)
        } else if line.trim_start().starts_with("say to:") {
            line.split_once("msg: ").map(|(_, t)| t)
        } else {
            None
        };
        if let Some(t) = text {
            k += 1;
            let m = Message::parse(t).unwrap_or_else(|e| panic!("{id}: {e:?}"));
            out.push((format!("{id}.{k}"), m));
        }
    }
    out
}

/// A row's example is written in full ("I am hungry.") unless it holds a contraction ("I don't have bread.").
fn say_row(text: &str, example: &str) -> Result<String, Gap> {
    let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
    say(&m, &who, Style { contract: example.contains('\'') })
}

const H: &str = "sp:speaker ad:addressee";

#[test]
fn every_act_has_a_wording() {
    // One entry for each act, in order, then the joined constructions of packet 4L8.
    let (per_act, joined) = CONSTRUCTIONS.split_at(Act::ALL.len());
    assert_eq!(shapes().iter().map(|s| s.act).collect::<Vec<_>>(), Act::ALL.to_vec(), "the table gives every act, in order");
    for (c, a) in per_act.iter().zip(Act::ALL) {
        assert_eq!(c.act, a, "{}", c.id);
        assert!(!c.example.is_empty() && !c.level.is_empty());
    }
    assert!(joined.iter().all(|c| c.level == "B1" && !c.example.is_empty()));
    let formula = [Act::Greet, Act::Farewell, Act::Thank, Act::Apologise, Act::NotUnderstood, Act::Dismiss, Act::Cancel];
    for act in Act::ALL {
        let name = act.name();
        let text = if formula.contains(&act) {
            format!("mcl1 {name} {H} c:Sure s:None | n0 En unknown")
        } else {
            let agent = if matches!(act, Act::Order | Act::Forbid | Act::Invite | Act::Request) { "addressee" } else { "speaker" };
            let (cert, who) = match act {
                Act::AskWh => ("DontKnow", "asked"),
                Act::AskIf | Act::Clarify => ("DontKnow", "addressee"),
                _ => ("Sure", "addressee"),
            };
            format!(
                "mcl1 {name} {H} c:{cert} s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:now | n1 En {agent} | n2 En D Bread | n3 En {who}"
            )
        };
        let out = say_text(&text).unwrap_or_else(|g| panic!("{name}: {g:?}"));
        assert!(!out.is_empty(), "{name}");
        // The same act with no proposition at all: a formula, or no construction.
        let bare = format!("mcl1 {name} {H} c:Sure s:None | n0 En unknown");
        let m = Message::parse(&bare).unwrap();
        if let Ok(t) = say_with(&m, &parity) {
            assert!(!t.is_empty(), "{name}");
        }
    }
}

#[test]
fn corpus_examples_compose() {
    const EXPECTED: [(&str, &str); 24] = [
        ("E07.1", "Is the smith working today?"),
        ("E13.1", "Can you give me bread?"),
        ("E22.1", "May I stay here?"),
        ("E24.1", "How much can you sell it for?"),
        ("E25.1", "Good morning."),
        ("E28.1", "How are you?"),
        ("E29.1", "What is your name?"),
        ("E30.1", "My name is Ilka."),
        ("E33.1", "Where am I?"),
        ("E35.1", "Where can I find the smith?"),
        ("E36.1", "Where is the well?"),
        ("E37.1", "Do you have bread?"),
        ("E40.1", "Can you sell it to me for three coins?"),
        ("E41.1", "I'm looking for work."),
        ("E42.1", "I can help you."),
        ("E43.1", "Who needs help?"),
        ("E45.1", "What is in the town?"),
        ("E48.1", "Who is the mayor?"),
        ("E52.1", "I'm hungry."),
        ("E54.1", "I don't have my axe."),
        ("E56.1", "Thank you."),
        ("E57.1", "I'll buy two loaves."),
        ("A04.1", "I won't sell it for one coin."),
        ("A13.2", "I'll pay you four coins."),
    ];
    let all = corpus();
    let mut done = 0;
    let mut failures = Vec::new();
    for (id, m) in &all {
        match say_with(m, &parity) {
            Ok(text) => {
                done += 1;
                if let Some((_, want)) = EXPECTED.iter().find(|(i, _)| i == id) {
                    assert_eq!(&text, want, "{id}");
                }
            }
            Err(g) => failures.push(format!("{id}: {g:?}")),
        }
    }
    println!("{done} of {} compose", all.len());
    for f in &failures {
        println!("{f}");
    }
    assert!(done >= 40, "only {done} compose");
    for (id, _) in EXPECTED {
        assert!(all.iter().any(|(i, _)| i == id), "{id} is not in the corpus");
    }
}

#[test]
fn pronouns_follow_who() {
    let give = |agent: &str, to: &str| {
        format!(
            "mcl1 Assert {H} c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:now | n1 En {agent} | n2 En D Bread | n3 En {to}"
        )
    };
    assert_eq!(say_text(&give("speaker", "addressee")).unwrap(), "I give you bread.");
    assert_eq!(say_text(&give("addressee", "speaker")).unwrap(), "You give me bread.");
    // P1 is a woman and P2 a man here; a person of unknown sex is "they".
    let sex = |e: &Ent| match e {
        Ent::Person(1) => Some(false),
        Ent::Person(2) => Some(true),
        _ => None,
    };
    let m = Message::parse(&give("P1", "P2")).unwrap();
    assert_eq!(say_with(&m, &sex).unwrap(), "She gives him bread.");
    let m = Message::parse(&give("P3", "P1")).unwrap();
    assert_eq!(say_with(&m, &sex).unwrap(), "They give her bread.");
    // A speaker that is a person of the world is still "I".
    let m = Message::parse(&give("P2", "addressee")).unwrap();
    let who = Who { speaker: &Ent::Person(2), addressee: &Ent::Addressee, sex: &sex, name: &crate::english::constructions::nobody };
    assert_eq!(say(&m, &who, ON).unwrap(), "I give you bread.");
}

#[test]
fn tense_aspect_modality() {
    let one = |act: &str, ev: &str, extra: &str| {
        format!("mcl1 {act} {H} c:Sure s:None | n0 Ev {ev} | n1 En speaker | n2 En D Bread | n3 En addressee{extra}")
    };
    let cases = [
        // past
        (one("Assert", "Give agent:n1 theme:n2 recipient:n3 t:past", ""), "I gave you bread."),
        // future
        (one("Assert", "Give agent:n1 theme:n2 recipient:n3 t:fut", ""), "I'll give you bread."),
        // ongoing
        (one("Assert", "Eat agent:n1 theme:n2 t:now a:ong", ""), "I'm eating bread."),
        // done
        (one("Assert", "Eat agent:n1 theme:n2 t:now a:done", ""), "I've eaten bread."),
        // can
        (one("Assert", "Sell agent:n1 theme:n2 m:can", ""), "I can sell bread."),
        // must
        (one("Assert", "Sell agent:n1 theme:n2 m:must", ""), "I must sell bread."),
        // negative past
        (one("Assert", "Eat agent:n1 theme:n2 t:past neg", ""), "I didn't eat bread."),
    ];
    for (text, want) in cases {
        assert_eq!(say_text(&text).unwrap(), want, "{text}");
    }
}

/// The A1 and A2 rows that the new path composes, each with the message that says it.
pub(super) const ROWS: &[(&str, &str)] = &[
    ("Hello.", "mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown"),
    ("Goodbye.", "mcl1 Farewell sp:speaker ad:addressee c:Sure s:None | n0 En unknown"),
    ("Thank you.", "mcl1 Thank sp:speaker ad:addressee c:Sure s:None | n0 En unknown"),
    ("Sorry.", "mcl1 Apologise sp:speaker ad:addressee c:Sure s:None | n0 En unknown"),
    ("Yes.", "mcl1 Accept sp:speaker ad:addressee c:Sure s:None | n0 En unknown"),
    ("No.", "mcl1 Refuse sp:speaker ad:addressee c:Sure s:None | n0 En unknown"),
    ("My name is Anna.", "mcl1 Introduce sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En name:0 | names Anna"),
    ("How are you?", "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Feel agent:n1 quality:n2 t:now a:state | n1 En addressee | n2 En asked"),
    ("The bread is good.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Good"),
    ("I am hungry.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Feel agent:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Hunger"),
    ("The axe is at the inn.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Axe given | n2 En D Inn given"),
    ("I have bread.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Bread"),
    ("He eats bread.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Eat agent:n1 theme:n2 t:now | n1 En P1 | n2 En D Bread"),
    ("I don't have bread.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state neg | n1 En speaker | n2 En D Bread"),
    ("Give me bread.", "mcl1 Order sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 | n1 En addressee | n2 En D Bread | n3 En speaker"),
    ("I can sell bread.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 m:can | n1 En speaker | n2 En D Bread"),
    ("Do you have bread?", "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Bread"),
    ("Where is the inn?", "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Inn given | n2 En asked"),
    ("What is your name?", "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En asked"),
    ("Who has the axe?", "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En asked | n2 En D Axe given"),
    ("How much is the bread?", "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Cost theme:n1 amount:n2 t:now a:state | n1 En D Bread given | n2 En asked"),
    ("I have two loaves.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Bread x2"),
    ("I need your help.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Need agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Help of:n3 | n3 En addressee"),
    ("I need an axe.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Need agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Axe"),
    ("I have fresh bread.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Bread q:Fresh"),
    ("She has the key.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En P2 | n2 En D Key given"),
    ("I go tomorrow.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Go agent:n1 goal:n2 time:n3 t:now | n1 En speaker | n2 En unknown | n3 En D Tomorrow"),
    ("I went to the farm yesterday.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Go agent:n1 goal:n2 time:n3 t:past | n1 En speaker | n2 En D Farm given | n3 En D Yesterday"),
    ("The bread was good yesterday.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 time:n3 t:past a:state | n1 En D Bread given | n2 En D Good | n3 En D Yesterday"),
    ("I didn't eat yesterday.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Eat agent:n1 theme:n2 time:n3 t:past neg | n1 En speaker | n2 En unknown | n3 En D Yesterday"),
    ("I will bring bread tomorrow.", "mcl1 Promise sp:speaker ad:addressee c:Sure s:None | n0 Ev Bring agent:n1 theme:n2 goal:n3 time:n4 t:fut | n1 En speaker | n2 En D Bread | n3 En unknown | n4 En D Tomorrow"),
    ("I am looking for work.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Look agent:n1 theme:n2 t:now a:ong | n1 En speaker | n2 En D Work"),
    ("I won't lend it.", "mcl1 Refuse sp:speaker ad:addressee c:Sure s:None | n0 Ev Lend agent:n1 theme:n2 recipient:n3 | n1 En speaker | n2 En T1 | n3 En unknown"),
    ("Can I borrow an axe?", "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Borrow agent:n1 theme:n2 source:n3 m:can | n1 En speaker | n2 En D Axe | n3 En unknown"),
    ("When do you open?", "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Open agent:n1 theme:n2 time:n3 t:now | n1 En addressee | n2 En unknown | n3 En asked"),
    ("I buy bread from the baker.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:now | n1 En speaker | n2 En D Bread | n3 En D Baker given"),
    ("I pay five coins for the axe.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Pay agent:n1 recipient:n2 amount:n3 purpose:n4 t:now | n1 En speaker | n2 En unknown | n3 Nu 5c | n4 En D Axe given"),
    ("The key is on the table.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Key given | n2 En D Table given"),
    ("I will come on day three.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Come agent:n1 goal:n2 time:n3 t:fut | n1 En speaker | n2 En unknown | n3 Nu 2"),
    ("Give it to me.", "mcl1 Order sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 | n1 En addressee | n2 En T1 | n3 En speaker"),
    ("Is the bread good?", "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Good"),
    // The B1 rows that the joined constructions (packet 4L8) and the simple ones compose exactly.
    ("She said that she was tired.", "mcl1 Report sp:speaker ad:addressee c:Heard s:Told(P2) | n0 Op Says n1 n2 | n1 En P2 | n2 Ev Feel agent:n1 quality:n3 t:now a:state | n3 En D Rest"),
    ("I want you to help me.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En speaker | n2 Ev Aid agent:n3 recipient:n1 t:now | n3 En addressee"),
    ("I can help you.", "mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Ev Aid agent:n1 recipient:n2 m:can | n1 En speaker | n2 En addressee"),
    ("You must see the baker.", "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 m:must | n1 En addressee | n2 En D Baker given"),
];

#[test]
fn table_rows_marked_written_are_composed() {
    let mut yes = 0;
    for line in TABLE.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        // Column 7, "composed", is the new composer's; column 6, "written", records the old one.
        if f.len() < 7 || !matches!(f[0], "A1" | "A2" | "B1") {
            continue;
        }
        let (example, written) = (f[3], f[6]);
        let row = ROWS.iter().find(|(e, _)| *e == example);
        if written == "yes" {
            yes += 1;
            let (_, mcl) = row.unwrap_or_else(|| panic!("no message for the row {example:?}"));
            assert_eq!(say_row(mcl, example).unwrap(), example);
        } else if let Some((_, mcl)) = row {
            // A row left at "no" is not composed exactly, or the table is behind.
            assert_ne!(say_row(mcl, example).ok().as_deref(), Some(example), "row {example:?} is composed: mark it composed");
        }
    }
    assert!(yes >= 30, "only {yes} rows are marked written");
}

#[test]
fn the_clock_hour_keeps_at_and_until_distinct() {
    use crate::mcl::{Node, Role};
    let mut message = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Go agent:n1 goal:n2 time:n3 t:now | n1 En speaker | n2 En unknown | n3 En D Tomorrow").unwrap();
    message.nodes[3] = Node::En(Ent::Desc {
        concept: crate::mcl::legend::concept("ClockHour").unwrap(),
        count: Some(18), qualities: Vec::new(), of: None, given: false,
    });
    assert_eq!(say_with(&message, &parity).unwrap(), "I go at 18:00.");
    let Node::Ev { roles, .. } = &mut message.nodes[0] else { panic!("Go event"); };
    roles.iter_mut().find(|(role, _)| *role == Role::Time).unwrap().0 = Role::Until;
    assert_eq!(say_with(&message, &parity).unwrap(), "I go until 18:00.");
}
