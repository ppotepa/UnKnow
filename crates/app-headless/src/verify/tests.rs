use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use kernel::PersonId;
use town::{Choice, ChoiceRecord, Intent, Rules, Vector, Weighing, Will, KINDS};
use crate::save::Options;
use town::living::Without;

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn path() -> String {
    std::env::temp_dir().join(format!("uknown-run-{}-{}.txt", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))).to_string_lossy().into_owned()
}
fn with_file(contents: &str, check: impl FnOnce(&str)) {
    let path = path();
    std::fs::write(&path, contents).unwrap();
    check(&path);
    let _ = std::fs::remove_file(path);
}
fn make_run(params: world::Params, days: u32, group_conversations: bool) -> (String, super::super::run_record::Receipt) {
    let path = path();
    let file = File::create_new(&path).unwrap();
    let setup = super::super::RunSetup { days, capture_choices: false, group_conversations, minds: None, middle: false, lived: 0 };
    let mut run = super::super::Town::start(&params, super::super::Journal::off(), None, None, Some(file), setup).unwrap();
    run.run_days(days);
    let receipt = run.end().unwrap().unwrap();
    let contents = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(path);
    (contents, receipt)
}
fn invalid(contents: &str) {
    with_file(contents, |path| {
        let err = verify_run(path).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidData);
        assert!(err.to_string().contains("line "), "{err}");
    });
}
fn active_params() -> world::Params { world::Params { seed: 1, size: 32, people: 12, ..world::Params::default() } }
fn legacy_choice() -> String {
    let weighing = Weighing { who: PersonId(0), claim: crate::claims::meat_given(PersonId(0), None, kernel::PlaceId(0), 0), press: [0; 5], pressure: [0; 5], vector: Vector { weight: [0; 5], bias: [0; KINDS] }, options: vec![Intent::Nothing], own: false, roll: 1 };
    let mut rules = Rules;
    let choices: Vec<Choice> = rules.choose(&weighing);
    ChoiceRecord { policy: rules.version().unwrap().to_string(), weighing, choices }.encode()
}

#[test]
fn record_modes_are_mutually_exclusive() {
    assert_eq!(super::super::ensure_record_modes(Some("legacy"), Some("run")).unwrap_err().kind(), ErrorKind::InvalidInput);
    assert!(super::super::ensure_record_modes(Some("legacy"), None).is_ok());
    assert!(super::super::ensure_record_modes(None, Some("run")).is_ok());
}

#[test]
fn producer_and_strict_verifier_roundtrip_a_complete_run() {
    let (contents, receipt) = make_run(active_params(), 1, false);
    assert!(contents.starts_with("TOWN-RUN-5|1|32|12|1|"));
    assert!(!receipt.group_conversations);
    assert_eq!(
        receipt.recorded_line(),
        format!(
            "recorded run seed:{} size:{} people:{} days:{} world:{:016x} state:{:016x} choices:{} digest:{:016x} policy:town-rules-1",
            receipt.seed, receipt.size, receipt.people, receipt.days, receipt.world,
            receipt.state, receipt.choices, receipt.digest
        )
    );
    assert!(contents.ends_with('\n'));
    assert_eq!(contents.lines().filter(|l| l.starts_with("TOWN-CHOICE-2|")).count() as u64, receipt.choices);
    with_file(&contents, |path| {
        assert!(verify_run(path).is_ok());
        assert!(verify(path).is_ok());
    });
}

#[test]
fn group_conversation_run_is_marked_and_strictly_replayed() {
    let (contents, receipt) = make_run(active_params(), 1, true);
    assert!(contents.starts_with("TOWN-RUN-5|1|32|12|1|"));
    assert!(contents.lines().next().unwrap().ends_with("|group-conversations-1"));
    assert!(receipt.group_conversations);
    assert!(receipt.recorded_line().ends_with("policy:town-rules-1 group-conversations:on"));
    with_file(&contents, |path| assert!(verify_run(path).is_ok()));
}

#[test]
fn strict_run_rejects_unknown_feature_markers() {
    let (contents, _) = make_run(active_params(), 1, false);
    invalid(&contents.replacen("|town-rules-1\n", "|town-rules-1|group-conversations\n", 1));
}

#[test]
fn legacy_record_keeps_crlf_and_missing_final_lf_compatibility() {
    let line = legacy_choice();
    with_file(&format!("{line}\r\n"), |path| assert!(verify(path).is_ok()));
    with_file(&line, |path| assert!(verify(path).is_ok()));
}

#[test]
fn strict_run_rejects_dropped_reordered_modified_and_duplicate_rows() {
    let (contents, receipt) = make_run(active_params(), 1, false);
    let rows = contents.lines().map(str::to_string).collect::<Vec<_>>();
    let indices = rows.iter().enumerate().filter_map(|(i, line)| line.starts_with("TOWN-CHOICE-2|").then_some(i)).collect::<Vec<_>>();
    assert!(indices.len() >= 2, "expected rows for mutation probes, got {}", receipt.choices);

    let mut mutation = rows.clone(); mutation.remove(indices[0]); invalid(&format!("{}\n", mutation.join("\n")));
    let mut mutation = rows.clone(); mutation.swap(indices[0], indices[1]); invalid(&format!("{}\n", mutation.join("\n")));
    let mut mutation = rows.clone(); mutation[indices[0]].push_str("|modified"); invalid(&format!("{}\n", mutation.join("\n")));
    let mut mutation = rows.clone(); mutation.insert(indices[1], mutation[indices[0]].clone()); invalid(&format!("{}\n", mutation.join("\n")));
}

#[test]
fn strict_run_requires_canonical_header_trailer_and_final_lf() {
    let (contents, _) = make_run(active_params(), 1, false);
    let rows = contents.lines().map(str::to_string).collect::<Vec<_>>();
    invalid(&contents.replacen("TOWN-RUN-5", "TOWN-RUN-1", 1));
    let mut mutation = contents.clone(); mutation.pop(); invalid(&mutation);
    let mut mutation = rows.clone(); mutation[0] = mutation[0].replace("TOWN-RUN-5|1|", "TOWN-RUN-5|2|"); invalid(&format!("{}\n", mutation.join("\n")));
    let mut mutation = rows.clone(); mutation[0] = mutation[0].replace("|32|", "|31|"); invalid(&format!("{}\n", mutation.join("\n")));
    for field in 1..=3 {
        let mut mutation = rows.clone();
        let mut trailer = mutation.last().unwrap().split('|').map(str::to_string).collect::<Vec<_>>();
        trailer[field] = match field { 1 => "999999".into(), _ => "0000000000000000".into() };
        *mutation.last_mut().unwrap() = trailer.join("|");
        invalid(&format!("{}\n", mutation.join("\n")));
    }
    invalid("");
}

#[test]
fn strict_run_accepts_a_valid_zero_choice_export() {
    let params = world::Params { seed: 1, size: 32, people: 1, ..world::Params::default() };
    let (contents, receipt) = make_run(params, 1, false);
    assert_eq!(receipt.choices, 0, "expected no town decisions for one person");
    with_file(&contents, |path| assert!(verify_run(path).is_ok()));
}

#[test]
fn both_verifiers_bound_physical_lines() {
    let line = "x".repeat(MAX_LINE_BYTES + 1);
    with_file(&line, |path| {
        assert_eq!(verify(path).unwrap_err().kind(), ErrorKind::InvalidData);
        assert_eq!(verify_run(path).unwrap_err().kind(), ErrorKind::InvalidData);
    });
}

fn options_run(params: &world::Params, opts: &Options, without: &[Without], script: Option<&str>, days: u32) -> String {
    let path = path();
    let file = File::create_new(&path).unwrap();
    write_options_run(file, params, opts, without, script, days).unwrap();
    let contents = std::fs::read_to_string(&path).unwrap();
    let _ = std::fs::remove_file(path);
    contents
}
fn everything() -> Options {
    Options { will: "net".into(), learn: "bandit".into(), affect: true, living: true, group: false, culture: true, visitor: false, speech: false, features: Default::default() }
}
fn road() -> world::Params { world::Params { seed: 1, scenario: world::Scenario::Road, ..world::Params::default() } }
fn rejected(contents: &str) -> String {
    let mut message = String::new();
    with_file(contents, |path| message = verify_run(path).unwrap_err().to_string());
    message
}

#[test]
fn a_run_with_every_option_records_and_verifies_over_ten_days() {
    let contents = options_run(&road(), &everything(), &[], None, 10);
    assert!(contents.starts_with("TOWN-RUN-7|1|"), "{}", contents.lines().next().unwrap());
    for line in ["scenario=road", "will=net", "learn=bandit", "affect=on", "living=on", "culture=on"] {
        assert!(contents.lines().any(|l| l == line), "{line}");
    }
    assert_eq!(contents.lines().filter(|l| l.starts_with("TOWN-DAY-1|")).count(), 10);
    with_file(&contents, |path| {
        verify_run(path).unwrap();
        verify(path).unwrap();
    });
}

#[test]
fn a_run_without_a_tool_records_and_verifies() {
    let opts = Options { will: "rules".into(), learn: "off".into(), affect: false, living: true, group: false, culture: false, visitor: false, speech: false, features: Default::default() };
    let contents = options_run(&road(), &opts, &[Without::Axe], None, 4);
    assert!(contents.lines().any(|l| l == "without=axe"));
    with_file(&contents, |path| verify_run(path).unwrap());
    // The control differs from the plain road run.
    let plain = options_run(&road(), &opts, &[], None, 4);
    assert_ne!(contents.lines().last(), plain.lines().last());
}

#[test]
fn a_run_with_a_chat_script_records_its_inputs_and_verifies() {
    let script = path();
    std::fs::write(&script, "# a visitor\n08:00 say Good morning, everyone.\n+1 09:00 say Does anyone have an axe?\n+2 10:00 goto well\n").unwrap();
    let opts = Options { will: "rules".into(), learn: "off".into(), affect: false, living: true, group: false, culture: false, visitor: true, speech: false, features: Default::default() };
    let contents = options_run(&road(), &opts, &[], Some(&script), 4);
    let _ = std::fs::remove_file(&script);
    assert_eq!(contents.lines().filter(|l| l.starts_with("in\t")).count(), 3);
    with_file(&contents, |path| verify_run(path).unwrap());
    // A changed word of the visitor changes the run, and the record names the day it breaks.
    let changed = contents.replace("Does anyone have an axe?", "Does anyone have a spade?");
    let message = rejected(&changed);
    assert!(message.contains("day 2") || message.contains("choice") || message.contains("mismatch"), "{message}");
}

#[test]
fn a_changed_day_digest_fails_and_names_the_day() {
    let contents = options_run(&road(), &everything(), &[], None, 5);
    let mut rows: Vec<String> = contents.lines().map(str::to_string).collect();
    let at = rows.iter().position(|l| l.starts_with("TOWN-DAY-1|3|")).unwrap();
    let last = rows[at].pop().unwrap();
    rows[at].push(if last == '0' { '1' } else { '0' });
    let message = rejected(&format!("{}\n", rows.join("\n")));
    assert!(message.contains("day 3") && message.contains("does not equal the record"), "{message}");
}

#[test]
fn an_option_the_reader_does_not_know_is_refused_with_its_name() {
    let contents = options_run(&road(), &everything(), &[], None, 1);
    let message = rejected(&contents.replacen("culture=on", "weather=on", 1));
    assert!(message.contains("unknown option \"weather\""), "{message}");
    // An old reader refuses the new header outright.
    assert!(read_header(contents.lines().next().unwrap(), 1).is_err());
}

#[test]
fn a_plain_run_still_writes_the_old_record_and_it_verifies() {
    let (contents, _) = make_run(active_params(), 2, false);
    assert!(contents.starts_with("TOWN-RUN-5|"));
    assert!(!contents.contains("TOWN-DAY-1"));
    with_file(&contents, |path| verify(path).unwrap());
}

fn speech_options() -> Options {
    Options { will: "rules".into(), learn: "off".into(), affect: false, living: true, group: false, culture: false, visitor: false, speech: true, features: Default::default() }
}

#[test]
fn a_run_record_of_before_4l1a_is_refused_with_the_historical_message() {
    for tag in ["TOWN-RUN-2", "TOWN-RUN-3", "TOWN-RUN-4"] {
        with_file(&format!("{tag}|1|32|12|1|0000000000000000|town-rules-1\nTOWN-CHOICE-1|x\n"), |path| {
            let e = verify_run(path).unwrap_err().to_string();
            assert!(e.contains("historical domain"), "{tag}: {e}");
        });
    }
}

mod slow {
    use super::*;

    /// Ten days of speech of seed 1, recorded once: two tests read the record.
    fn speech_record_of_seed_one() -> &'static str {
        static RECORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        RECORD.get_or_init(|| speech_record(1))
    }

    fn speech_record(seed: u64) -> String {
        let params = world::Params { seed, ..world::Params::default() };
        options_run(&params, &speech_options(), &[], None, 10)
    }

    #[test]
    fn a_recorded_run_with_speech_verifies() {
        let counts = golden::par(vec![1u64, 2, 3], |seed| {
            let contents = if seed == 1 { speech_record_of_seed_one().to_string() } else { speech_record(seed) };
            assert!(contents.starts_with("TOWN-RUN-7|"));
            let rows: Vec<&str> = contents.lines().filter(|l| l.starts_with("TOWN-SAID-1|")).collect();
            assert!(rows.iter().any(|r| r.contains("|r|")) && rows.iter().any(|r| r.contains("|s|")), "seed {seed}: a reply and a self-started line are recorded");
            let said = rows.len();
            with_file(&contents, |path| {
                golden::par(vec![false, true], |both| if both { verify(path).map(drop).unwrap() } else { verify_run(path).map(drop).unwrap() });
            });
            said
        });
        let said: usize = counts.iter().sum();
        assert!(said > 100, "{said}");
    }

    #[test]
    fn a_changed_line_fails_verification() {
        let rows: Vec<String> = speech_record_of_seed_one().lines().map(str::to_string).collect();
        let at = rows.iter().enumerate().filter(|(_, l)| l.starts_with("TOWN-SAID-1|")).map(|(i, _)| i).nth(40).expect("forty lines said");
        let flip = |c: char| if c == '0' { '1' } else { '0' };
        // The words of one line changed: the fingerprint of the text (the seventh field).
        let mut changed = rows.clone();
        let fields: Vec<String> = changed[at].split('|').map(str::to_string).collect();
        let mut fields = fields;
        let last = fields[6].pop().unwrap();
        fields[6].push(flip(last));
        changed[at] = fields.join("|");
        let other_words = format!("{}\n", changed.join("\n"));
        // The context's fingerprint changed: named as such.
        let mut changed = rows.clone();
        let mut fields: Vec<String> = changed[at].split('|').map(str::to_string).collect();
        let last = fields[5].pop().unwrap();
        fields[5].push(flip(last));
        changed[at] = fields.join("|");
        let other_context = format!("{}\n", changed.join("\n"));
        // The register of the answer changed: the answer differs.
        let mut changed = rows.clone();
        let mut fields: Vec<String> = changed[at].split('|').map(str::to_string).collect();
        let mut parts: Vec<String> = fields[7].split(';').map(str::to_string).collect();
        let mut part: Vec<String> = parts[0].split(',').map(str::to_string).collect();
        part[1] = if part[1] == "0" { "2".into() } else { "0".into() };
        parts[0] = part.join(",");
        fields[7] = parts.join(";");
        changed[at] = fields.join("|");
        let other_register = format!("{}\n", changed.join("\n"));
        // A line dropped fails at it too.
        let mut changed = rows.clone();
        changed.remove(at);
        let dropped = format!("{}\n", changed.join("\n"));
        // Each changed record is verified on its own, all at once (decision 309).
        let messages = golden::par(vec![other_words, other_context, other_register, dropped], |changed| rejected(&changed));
        let [words, context, register, dropped] = [0, 1, 2, 3].map(|i| &messages[i]);
        let message = words;
        assert!(message.contains(&format!("line {}:", at + 1)) && message.contains("the line said differs"), "{message}");
        let message = context;
        assert!(message.contains(&format!("line {}:", at + 1)) && message.contains("the context fingerprint differs"), "{message}");
        let message = register;
        assert!(message.contains(&format!("line {}:", at + 1)) && message.contains("the answer differs"), "{message}");
        assert!(!dropped.is_empty());
    }

    #[test]
    fn a_run_record_of_before_the_speech_rows_still_verifies() {
        let params = world::Params { seed: 2, ..world::Params::default() };
        let path = path();
        write_options_run_as(File::create_new(&path).unwrap(), &params, &speech_options(), &[], None, 3, false).unwrap();
        let old = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(path);
        assert!(old.starts_with("TOWN-RUN-6|") && !old.contains("TOWN-SAID-1"));
        with_file(&old, |path| {
            golden::par(vec![false, true], |both| if both { verify(path).map(drop).unwrap() } else { verify_run(path).map(drop).unwrap() });
        });
        // The reader of a version does not take the other's rows or header.
        assert!(!rejected(&old.replacen("TOWN-RUN-6|", "TOWN-RUN-7|", 1)).is_empty());
    }

    #[test]
    fn t35_record_and_verify_run_with_organic_learning() {
        let script = path();
        std::fs::write(&script, "08:00 say Good morning, everyone.\n+1 09:00 say Does anyone have bread?\n").unwrap();
        // The same inputs twice, run at once: the same record, so the same trace and digest.
        let mut twice = golden::par(vec![(), ()], |()| {
            let opts = Options { will: "net".into(), learn: "bandit".into(), affect: false, living: true, group: false, culture: false, visitor: true, speech: true, features: Default::default() };
            let params = world::Params { seed: 3, ..world::Params::default() };
            options_run(&params, &opts, &[], Some(&script), 3)
        });
        let contents = twice.remove(0);
        assert_eq!(twice.remove(0), contents);
        let _ = std::fs::remove_file(&script);
        for line in ["will=net", "learn=bandit", "speech=organic"] {
            assert!(contents.lines().any(|l| l == line), "{line}");
        }
        assert_eq!(contents.lines().filter(|l| l.starts_with("in\t")).count(), 2);
        let options = [("learn=bandit", "learn=off"), ("speech=organic", "speech=old"), ("will=net", "will=rules")];
        // A truncated input (one input line removed, count kept honest) is rejected.
        let lines: Vec<&str> = contents.lines().collect();
        let first_in = lines.iter().position(|l| l.starts_with("in\t")).unwrap();
        let mut cut: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        cut.remove(first_in);
        let n: usize = cut[0].rsplit('|').next().unwrap().parse().unwrap();
        let head = cut[0].rsplit_once('|').unwrap().0.to_string();
        cut[0] = format!("{head}|{}", n - 1);
        let fewer_inputs = format!("{}\n", cut.join("\n"));
        // A truncated record (the last day and trailer cut).
        let short: Vec<&str> = lines[..lines.len() - 2].to_vec();
        let short = format!("{}\n", short.join("\n"));
        // The record as made, and each change of it, verified on its own, all at once (decision 309).
        let changed = options.iter().map(|&(from, to)| contents.replacen(from, to, 1)).chain([fewer_inputs, short]);
        let messages = golden::par(std::iter::once(None).chain(changed.map(Some)).collect(), |record| match record {
            None => {
                with_file(&contents, |path| verify_run(path).map(drop).unwrap());
                String::new()
            }
            Some(changed) => rejected(&changed),
        });
        // A changed option is rejected (the minds identity, or the days' digests, no longer agree).
        for ((from, to), message) in options.iter().zip(&messages[1..]) {
            assert!(!message.is_empty(), "{from} -> {to}");
        }
        let message = &messages[4];
        assert!(message.contains("mismatch") || message.contains("digest") || message.contains("choice") || message.contains("expected") || message.contains("speech decision"), "{message}");
        // A truncated record is rejected too.
        assert!(!messages[5].is_empty());
    }
}
