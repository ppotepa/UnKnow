//! Tests of the looks: `/why`, `/row`, `/settings`, the choices and the chart looks.

use super::*;
use crate::chatlab::session::Scene;

fn has_error(events: &[Event]) -> bool {
    events.iter().any(|e| matches!(e, Event::Err(_)))
}

#[test]
fn after_hello_why_shows_the_choice_and_the_other_looks_answer() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("Hello.");
    let why = s.apply("/why");
    let keys: Vec<&str> = why.iter().filter_map(|e| match e {
        Event::Why { key, .. } => Some(key.as_str()),
        _ => None,
    }).collect();
    assert_eq!(keys, [
        "read", "heard_text", "reader", "chosen", "choice", "choice_schema", "turn_graph", "composition", "child_spans",
        "turns", "families", "earlier", "unknown", "verdict", "kept", "reply", "kind", "decision_meaning", "worded_text", "input_fingerprint", "deeds", "open_question",
        "delivered_parts", "change", "counterpart", "obligations", "thread", "listening", "focus",
        "stage.read", "stage.construction", "stage.message", "stage.intention", "stage.dialogue", "stage.source", "stage.plan", "stage.text",
        "chosen_moves", "limit", "observer_moves", "used_moves", "tied", "arm", "gate", "unread",
    ]);
    for line in ["/focus", "/memory", "/who"] {
        let events = s.apply(line);
        assert!(!has_error(&events), "{line}: {events:?}");
    }
    })
}

#[test]
fn a_sale_changes_the_visitors_purse_and_goods_once() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("/cast host");
    for (line, expected, other) in [
        ("How much for two loaves?", "none", "none"),
        ("I'll take both.", "coins -3, owned loaf +2", "resident coins +3, resident loaf -2"),
        ("How much did I pay?", "none", "none"),
    ] {
        s.apply(line);
        let why = s.apply("/why");
        assert!(why.iter().any(|e| matches!(e, Event::Why {key, value} if key == "change" && value == expected)),
            "{line}: {why:?}");
        assert!(why.iter().any(|e| matches!(e, Event::Why {key, value} if key == "counterpart" && value == other)),
            "{line}: {why:?}");
        assert!(why.iter().any(|e| matches!(e, Event::Why {key, value} if key == "obligations" && value == "none")),
            "{line}: {why:?}");
        let has_sale = why.iter().any(|e| matches!(e, Event::Why { key, value }
            if key == "deeds" && value.starts_with("applied sell thing=") && value.ends_with(" qty=2 coins=3")));
        assert_eq!(has_sale, expected != "none", "{line}: {why:?}");
        assert_eq!(why, s.apply("/why"));
    }
    })
}

#[test]
fn why_before_any_line_is_an_error() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    assert_eq!(s.apply("/why"), vec![Event::Err("nothing said yet".into())]);
    })
}

#[test]
fn settings_have_every_switch_on_and_a_changed_switch_shows_off() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    let switches = |events: &[Event]| -> Vec<(String, String)> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::Opt { key, value, .. } if key.starts_with("switch ") => Some((key.clone(), value.clone())),
                _ => None,
            })
            .collect()
    };
    let before = switches(&s.apply("/settings"));
    let all: Vec<(String, String)> = Organic::NAMES.iter().map(|n| (format!("switch {n}"), "on".to_string())).collect();
    assert_eq!(before, all);
    s.apply("/switch ladder off");
    let after = switches(&s.apply("/settings"));
    assert!(after.contains(&("switch ladder".to_string(), "off".to_string())), "{after:?}");
    })
}

#[test]
fn the_settings_list_the_peel_switch_after_worldgraph_and_it_is_on() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    let at = |name: &str| Organic::NAMES.iter().position(|n| *n == name).unwrap_or_else(|| panic!("no switch {name}"));
    assert_eq!(at("peel"), at("worldgraph") + 1);
    assert!(s.settings().contains(&opt("switch peel", "on".into(), words(&["on", "off"]))));
    let off = s.apply("/switch peel off");
    assert!(!has_error(&off), "{off:?}");
    assert!(s.settings().contains(&opt("switch peel", "off".into(), words(&["on", "off"]))));
    })
}

/// The columns of the row of the last line said, from `/row`.
fn row_columns(s: &mut Session) -> Vec<String> {
    let events = s.apply("/row");
    let text = events.iter().find_map(|e| match e {
        Event::Info(t) => Some(t.clone()),
        _ => None,
    });
    text.unwrap_or_else(|| panic!("no row in {events:?}")).split('\t').map(str::to_string).collect()
}

#[test]
fn the_row_of_a_line_with_talk_around_it_names_its_core_and_construction() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("So, what do you do then?");
    let row = row_columns(&mut s);
    assert_eq!(row.len(), ROW_HEAD.len());
    assert_eq!(row.len(), 9);
    assert_eq!((row[0].as_str(), row[1].as_str(), row[4].as_str()), ("So, what do you do then?", "What do you do?", "line-after-a-lead"), "{row:?}");
    let head = s.apply("/row head");
    assert_eq!(head.first(), Some(&Event::Info(ROW_HEAD.join("\t"))));
    assert_eq!(head.len(), 2, "{head:?}");
    })
}

#[test]
fn no_value_of_a_row_holds_a_tab_or_a_line_break_and_an_empty_one_is_a_dash() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("Hello\tthere.");
    let row = s.last_row().unwrap().clone();
    assert_eq!(row.len(), 9);
    assert_eq!(row[0], "Hello there.");
    for value in &row {
        assert!(!value.is_empty() && !value.contains(|c: char| matches!(c, '\t' | '\r' | '\n')), "{row:?}");
    }
    assert_eq!(cell("a\tb\r\nc"), "a b  c");
    assert_eq!(cell(""), "-");
    let none = row_of("x\ty", None, None, None, "");
    assert_eq!(none, ["x y", "-", "-", "-", "-", "-", "-", "-", "-"]);
    })
}

#[test]
fn a_row_before_any_line_is_an_error_but_its_head_is_not() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    assert_eq!(s.apply("/row"), vec![Event::Err("nothing said yet".into())]);
    assert_eq!(s.apply("/row head"), vec![Event::Info(ROW_HEAD.join("\t"))]);
    })
}

#[test]
fn the_cast_choices_contain_the_keeper() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    let choices = s.apply("/choices cast");
    assert!(choices.contains(&Event::Choice { value: "keeper".into(), label: "keeper".into() }), "{choices:?}");
    })
}

#[test]
fn no_look_changes_the_status_or_the_log() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("Hello.");
    let status = s.status();
    let log_len = s.log.len();
    for line in ["/who", "/people", "/why", "/memory", "/mem", "/focus", "/status", "/help", "/choices cast", "/settings", "/row", "/row head"] {
        s.apply(line);
    }
    assert_eq!(s.status(), status);
    assert_eq!(s.log.len(), log_len);
    })
}

#[test]
fn listening_is_a_number_after_a_line_in_the_full_profile() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("Hello.");
    let listening = s
        .status()
        .into_iter()
        .find_map(|e| match e {
            Event::Status { key, value } if key == "listening" => Some(value),
            _ => None,
        })
        .unwrap();
    assert!(listening.parse::<u8>().is_ok(), "listening is {listening:?}");
    })
}

#[test]
fn no_memory_line_of_the_default_scene_names_an_id() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("Hello.");
    s.apply("I gave the keeper the bread yesterday.");
    let lines: Vec<String> = s
        .apply("/memory")
        .into_iter()
        .filter_map(|e| match e {
            Event::Info(t) => Some(t),
            _ => None,
        })
        .collect();
    for t in &lines {
        assert!(!t.contains("PersonId(") && !t.contains("PlaceId("), "{t}");
    }
    assert!(!lines.is_empty(), "the resident remembers something after the talk");
    })
}

#[test]
fn parse_says_what_the_chart_makes_of_a_line_cut_short() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    let events = s.apply("/parse Where is");
    assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.contains("broken: Where is what?"))), "{events:?}");
    assert!(!has_error(&events), "{events:?}");
    })
}

#[test]
fn expect_names_the_classes_that_follow_where() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    let events = s.apply("/expect Where");
    assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.split_whitespace().any(|w| w == "COP"))), "{events:?}");
    assert!(!has_error(&events), "{events:?}");
    })
}

#[test]
fn the_chart_looks_change_nothing() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("Hello.");
    let status = s.status();
    let log_len = s.log.len();
    for line in ["/parse Where is", "/expect Where", "/parse Where did you see"] {
        s.apply(line);
    }
    assert_eq!(s.status(), status);
    assert_eq!(s.log.len(), log_len);
    })
}

#[test]
fn help_lists_every_command_of_the_table() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    let cmds = s.apply("/help").iter().filter(|e| matches!(e, Event::Cmd { .. })).count();
    assert_eq!(cmds, HELP.len());
    })
}
#[test]
fn digest_reports_domain_state_without_changing_it() {
    crate::kept_tests::on_kept(|| {
    let mut session = Session::new(Scene::default()).unwrap();
    let before = session.town.hash();
    let first = session.apply("/digest");
    assert!(first.contains(&Event::Why { key: "town_hash".into(), value: format!("{before:016x}") }));
    assert_eq!(session.town.hash(), before);
    session.apply("/parse Where?");
    session.apply("/expect Where");
    assert_eq!(session.apply("/digest"), first);
    session.apply("/wait 1m");
    assert_ne!(session.apply("/digest"), first);
    })
}

#[test]
fn why_names_the_arm_of_every_answer_and_the_gates_of_a_line() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("/cast host");
    for line in ["Hello.", "What do you do?", "How much for two loaves?", "Where is the well, and quux blah?"] {
        s.apply(line);
        let why = s.apply("/why");
        let value = |wanted: &str| why.iter().find_map(|e| match e {
            Event::Why { key, value } if key == wanted => Some(value.clone()),
            _ => None,
        }).unwrap_or_else(|| panic!("{line}: no {wanted} in {why:?}"));
        if value("kind") == "answer" {
            assert!(!["", "none", "unnamed", "unobserved"].contains(&value("arm").as_str()), "{line}: {why:?}");
        }
        assert!(!value("gate").is_empty() && !value("unread").is_empty(), "{line}: {why:?}");
    }
    })
}
