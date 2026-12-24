//! Tests of the command parser and of the help table.

use super::*;

fn cmd(line: &str) -> Command {
    parse(line).unwrap().unwrap()
}

#[test]
fn every_variant_parses_from_a_normal_line() {
    assert_eq!(cmd("hello there"), Command::Say("hello there".into()));
    assert_eq!(cmd("/to Anna Good morning."), Command::To { name: "Anna".into(), text: "Good morning.".into() });
    assert_eq!(cmd("/whisper psst"), Command::Whisper("psst".into()));
    assert_eq!(cmd("/wait 30m"), Command::Wait(Wait::Secs(1800)));
    assert_eq!(cmd("/seed 7"), Command::Seed(7));
    assert_eq!(cmd("/profile dev-talk"), Command::Profile("dev-talk".into()));
    assert_eq!(cmd("/time 09:30"), Command::Time(9 * 3600 + 1800));
    assert_eq!(cmd("/place tavern"), Command::Place(Some("tavern".into())));
    assert_eq!(cmd("/place any"), Command::Place(None));
    assert_eq!(cmd("/cast baker"), Command::Cast("baker".into()));
    assert_eq!(cmd("/add smith at 3"), Command::Add { sel: "smith".into(), at: 3 });
    assert_eq!(cmd("/remove smith"), Command::Remove("smith".into()));
    assert_eq!(cmd("/trait warmth=90 Openness=10"), Command::Trait(vec![("warmth".into(), 90), ("openness".into(), 10)]));
    assert_eq!(cmd("/leader neurotic"), Command::Leader(Leader::Neurotic));
    assert_eq!(cmd("/leader none"), Command::Leader(Leader::Off));
    assert_eq!(cmd("/switch Overhear off"), Command::Switch { name: "overhear".into(), on: false });
    assert_eq!(cmd("/mood anxiety=40"), Command::Mood(vec![("anxiety".into(), 40)]));
    assert_eq!(cmd("/hunger 80"), Command::Hunger(80));
    assert_eq!(
        cmd("/knows \"The bread is dear.\" from smith"),
        Command::Knows { text: "The bread is dear.".into(), from: Some("smith".into()) }
    );
    assert_eq!(cmd("/knows \"The bread is dear.\""), Command::Knows { text: "The bread is dear.".into(), from: None });
    assert_eq!(cmd("/offer bread 2 4"), Command::Offer { item: world::items::Item::Bread, count: 2, coins: 4 });
    assert!(parse("/offer bread 0 4").is_err() && parse("/offer stone 1 4").is_err());
    assert_eq!(cmd("/who"), Command::Who);
    assert_eq!(cmd("/people"), Command::People);
    assert_eq!(cmd("/why"), Command::Why);
    assert_eq!(cmd("/memory"), Command::Memory);
    assert_eq!(cmd("/mem"), Command::Mem(None));
    assert_eq!(cmd("/mem Anna"), Command::Mem(Some("Anna".into())));
    assert_eq!(cmd("/memdir out"), Command::MemDir("out".into()));
    assert_eq!(cmd("/focus"), Command::Focus);
    assert_eq!(cmd("/status"), Command::Status);
    assert_eq!(cmd("/help"), Command::Help);
    assert_eq!(cmd("/settings"), Command::Settings);
    assert_eq!(cmd("/choices profile"), Command::Choices("profile".into()));
    assert_eq!(cmd("/undo"), Command::Undo);
    assert_eq!(cmd("/reset"), Command::Reset);
    assert_eq!(cmd("/save talk.txt"), Command::Save("talk.txt".into()));
    assert_eq!(cmd("/load talk.txt"), Command::Load("talk.txt".into()));
    assert_eq!(cmd("/export talk.txt"), Command::Export("talk.txt".into()));
    assert_eq!(cmd("/compare /trait warmth=50"), Command::Compare("/trait warmth=50".into()));
    assert_eq!(cmd("/parse Where did you see"), Command::Parse("Where did you see".into()));
    assert_eq!(cmd("/expect Where is the"), Command::Expect("Where is the".into()));
    assert_eq!(cmd("/row"), Command::Row { head: false });
    assert_eq!(cmd("/row head"), Command::Row { head: true });
    assert_eq!(cmd("/heard"), Command::Heard);
    assert_eq!(cmd("/trouble boar"), Command::Trouble("boar".into()));
    assert_eq!(cmd("/request kill-boar Anna"), Command::Request("kill-boar Anna".into()));
    assert_eq!(cmd("/lang languages/en"), Command::Lang("languages/en".into()));
}

#[test]
fn empty_blank_and_comment_lines_do_nothing() {
    assert_eq!(parse(""), Ok(None));
    assert_eq!(parse("   "), Ok(None));
    assert_eq!(parse("# a note"), Ok(None));
    assert_eq!(parse("   # indented note"), Ok(None));
}

#[test]
fn plain_text_is_said_trimmed() {
    assert_eq!(parse("  Good day.  "), Ok(Some(Command::Say("Good day.".into()))));
}

#[test]
fn a_command_with_a_missing_or_bad_argument_gives_usage() {
    let lines = [
        "/to", "/to Anna", "/whisper", "/wait", "/seed", "/seed x", "/profile", "/time", "/time 25:00", "/place",
        "/cast", "/add", "/add smith at", "/remove", "/trait", "/mood", "/hunger", "/hunger 101", "/knows",
        "/knows \"\"", "/leader", "/leader kind", "/switch", "/switch overhear", "/switch overhear maybe",
        "/who extra", "/memdir", "/mem a b", "/compare", "/choices", "/save", "/load", "/export", "/parse",
        "/expect", "/lang", "/row x", "/row head now", "/heard now", "/trouble", "/trouble wolf", "/request",
        "/request kill-boar",
    ];
    for line in lines {
        let e = parse(line).unwrap_err();
        assert!(e.starts_with("usage: /"), "{line}: {e}");
    }
}

#[test]
fn an_unknown_command_is_refused_with_a_pointer_to_help() {
    assert_eq!(parse("/xyz"), Err("unknown command /xyz; try /help".to_string()));
}

#[test]
fn bad_names_bad_values_and_bad_switches_are_errors() {
    assert!(parse("/trait nope=5").unwrap_err().contains("openness"));
    assert!(parse("/mood calm=5").unwrap_err().contains("suspicion"));
    assert!(parse("/trait warmth=101").is_err());
    assert!(parse("/hunger 101").is_err());
    assert!(parse("/switch all on").is_err());
    assert!(parse("/compare hello").is_err());
    assert!(parse("/add smith at 0").is_err());
}

#[test]
fn each_class_has_its_commands() {
    assert_eq!(Command::Say("x".into()).class(), Class::Live);
    assert_eq!(Command::Seed(1).class(), Class::Scene);
    assert_eq!(Command::Who.class(), Class::Look);
    assert_eq!(Command::Undo.class(), Class::Session);
    assert_eq!(Command::Parse("x".into()).class(), Class::Look);
    assert_eq!(Command::Expect("x".into()).class(), Class::Look);
    assert_eq!(Command::Row { head: true }.class(), Class::Look);
    assert_eq!(Command::Heard.class(), Class::Look);
    assert_eq!(Command::Trouble("boar".into()).class(), Class::Live);
    assert_eq!(Command::Request("kill-boar Anna".into()).class(), Class::Live);
    assert_eq!(Command::Lang("x".into()).class(), Class::Session);
}

/// A sample line for each name of HELP; a new name without one fails the test.
fn sample(name: &str) -> &'static str {
    match name {
        "/to" => "/to Anna Hi.",
        "/whisper" => "/whisper hi",
        "/wait" => "/wait 30m",
        "/seed" => "/seed 3",
        "/town" => "/town small",
        "/profile" => "/profile dev-talk",
        "/families" => "/families going=observe",
        "/time" => "/time 10:00",
        "/place" => "/place tavern",
        "/cast" => "/cast baker",
        "/add" => "/add smith at 2",
        "/remove" => "/remove smith",
        "/trait" => "/trait warmth=50",
        "/leader" => "/leader calm",
        "/switch" => "/switch overhear on",
        "/mood" => "/mood anxiety=10",
        "/hunger" => "/hunger 20",
        "/coins" => "/coins 5",
        "/believe" => "/believe Loaf 2",
        "/stock" => "/stock Loaf 3",
        "/offer" => "/offer Bread 2 4",
        "/open" => "/open Hello.",
        "/knows" => "/knows \"hi\"",
        "/who" => "/who",
        "/people" => "/people",
        "/requests" => "/requests",
        "/why" => "/why",
        "/memory" => "/memory",
        "/mem" => "/mem",
        "/parse" => "/parse Where is",
        "/expect" => "/expect Where",
        "/row" => "/row head",
        "/heard" => "/heard",
        "/trouble" => "/trouble boar",
        "/request" => "/request kill-boar Anna",
        "/lang" => "/lang languages/en",
        "/memdir" => "/memdir out",
        "/focus" => "/focus",
        "/status" => "/status",
        "/digest" => "/digest",
        "/undo" => "/undo",
        "/reset" => "/reset",
        "/save" => "/save a.txt",
        "/load" => "/load a.txt",
        "/export" => "/export a.txt",
        "/compare" => "/compare /seed 4",
        "/help" => "/help",
        "/settings" => "/settings",
        "/choices" => "/choices profile",
        other => panic!("no sample for {other}"),
    }
}

#[test]
fn every_name_in_help_is_a_command_the_parser_takes() {
    for (name, _, _) in HELP {
        let line = sample(name);
        assert!(matches!(parse(line), Ok(Some(_))), "{line}: {:?}", parse(line));
    }
}
