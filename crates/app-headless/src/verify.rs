use std::fs::File;
use std::io::{self, BufRead, BufReader, Error, ErrorKind, Read};

use kernel::{Hash64, PersonId};
use world::{Mode, Ref};

const MAX_LINE_BYTES: usize = 1024 * 1024;

fn invalid(line: usize, why: impl std::fmt::Display) -> io::Error {
    Error::new(ErrorKind::InvalidData, format!("line {line}: {why}"))
}

/// Verify a legacy decision file, or dispatch a run envelope to the strict verifier.
pub(crate) fn verify(path: &str) -> io::Result<()> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let first = read_physical(&mut reader, 1, false)?.ok_or_else(|| invalid(1, "empty record file"))?;
    if first.starts_with("TOWN-RUN-") { return verify_run(path); }
    verify_legacy(reader, first)
}

fn verify_legacy(mut reader: impl BufRead, first: String) -> io::Result<()> {
    let mut family: Option<bool> = None;
    let mut count = 0usize;
    let mut start = None;
    let mut line_no = 0usize;
    let mut next = Some(first);
    loop {
        let text = if let Some(text) = next.take() {
            text
        } else {
            let Some(text) = read_physical(&mut reader, line_no + 1, false)? else { break; };
            text
        };
        line_no += 1;
        let town = *family.get_or_insert_with(|| text.starts_with("TOWN-CHOICE-1|"));
        if town {
            let record = town::ChoiceRecord::decode(&text).map_err(|e| invalid(line_no, e))?;
            if !record.replay(&mut town::Rules) { return Err(invalid(line_no, "town choice replay mismatch")); }
            count += 1;
        } else if start.is_none() && text.starts_with("SIT ") {
            start = Some(line_no);
        } else if start.is_some() && text.starts_with("  ") {
            // Legacy human-readable operation row; P1 is the typed source when present.
            continue;
        } else if start.is_some() && text.starts_with("P1|") {
            if overmind::replay_record_phase(&text).is_none() { return Err(invalid(line_no, "conversation policy replay mismatch or malformed P1 record")); }
            start = None;
            count += 1;
        } else {
            return Err(invalid(line_no, "unexpected, mixed or unsupported decision record"));
        }
    }
    if let Some(line) = start { return Err(invalid(line, "conversation block is missing its P1 decision record")); }
    let label = match family {
        Some(true) => "town choices",
        Some(false) => "conversation decisions",
        None => return Err(invalid(1, "empty record file")),
    };
    println!("verified {label}: {count}");
    Ok(())
}

fn read_physical(reader: &mut impl BufRead, line_no: usize, strict_lf: bool) -> io::Result<Option<String>> {
    let mut bytes = Vec::new();
    let mut ended = false;
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() { break; }
        let length = available.iter().position(|&b| b == b'\n').map_or(available.len(), |i| i + 1);
        if bytes.len().saturating_add(length) > MAX_LINE_BYTES { return Err(invalid(line_no, "physical line exceeds 1 MiB")); }
        ended = available[length - 1] == b'\n';
        bytes.extend_from_slice(&available[..length]);
        reader.consume(length);
        if ended { break; }
    }
    if bytes.is_empty() { return Ok(None); }
    if strict_lf && !ended { return Err(invalid(line_no, "missing final LF")); }
    if strict_lf {
        bytes.pop();
        if bytes.contains(&b'\r') { return Err(invalid(line_no, "CR is not canonical LF framing")); }
    } else if ended {
        bytes.pop();
        if bytes.last() == Some(&b'\r') { bytes.pop(); }
    }
    String::from_utf8(bytes).map(Some).map_err(|e| invalid(line_no, e))
}

fn read_lf(reader: &mut impl BufRead, line_no: usize) -> io::Result<Option<String>> { read_physical(reader, line_no, true) }

fn canonical_decimal<T: std::str::FromStr + ToString>(s: &str) -> Option<T> {
    let n: T = s.parse().ok()?;
    (n.to_string() == s).then_some(n)
}

fn lower_hash(s: &str) -> Option<u64> {
    if s.len() != 16 || !s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) { return None; }
    u64::from_str_radix(s, 16).ok()
}

fn person_ok(person: PersonId, people: u16) -> bool { person.0 < people as u32 }
fn ref_ok(reference: Ref, people: u16) -> bool { !matches!(reference, Ref::Person(p) if !person_ok(p, people)) }
fn frame_ok(frame: world::Frame, people: u16) -> bool {
    ref_ok(frame.agent, people) && ref_ok(frame.patient, people) && match frame.mode { Mode::Wants(r) => ref_ok(r, people), _ => true }
}
fn intent_ok(intent: town::Intent, people: u16) -> bool {
    use town::Intent::*;
    match intent {
        Tell { to, claim } | Ask { of: to, claim } => person_ok(to, people) && frame_ok(claim, people),
        Warn { claim } | Post { claim } => frame_ok(claim, people),
        Avoid { .. } | Nothing => true,
        Request { want, .. } => frame_ok(want, people),
        Offer { to, .. } => person_ok(to, people),
    }
}

fn read_header(line: &str, line_no: usize) -> io::Result<(world::Params, u32, u64, bool)> {
    let p: Vec<_> = line.split('|').collect();
    if p.first() == Some(&"TOWN-RUN-1") { return Err(invalid(line_no, "historical domain v1 needs the original replay engine")); }
    let (seed, size, people, days, world, group_conversations) = match p.as_slice() {
        ["TOWN-RUN-2", seed, size, people, days, world, "town-rules-1"] => (*seed, *size, *people, *days, *world, false),
        ["TOWN-RUN-2", seed, size, people, days, world, "town-rules-1", "group-conversations-1"] => (*seed, *size, *people, *days, *world, true),
        _ => return Err(invalid(line_no, "malformed or unsupported run header")),
    };
    let seed = canonical_decimal::<u64>(seed).ok_or_else(|| invalid(line_no, "invalid canonical seed"))?;
    let size = canonical_decimal::<u16>(size).filter(|v| (32..=128).contains(v)).ok_or_else(|| invalid(line_no, "invalid size parameter"))?;
    let people = canonical_decimal::<u16>(people).filter(|v| (1..=200).contains(v)).ok_or_else(|| invalid(line_no, "invalid people parameter"))?;
    let days = canonical_decimal::<u32>(days).filter(|v| (1..=10_000).contains(v)).ok_or_else(|| invalid(line_no, "invalid days parameter"))?;
    let world = lower_hash(world).ok_or_else(|| invalid(line_no, "invalid world hash"))?;
    Ok((world::Params { seed, size, people }, days, world, group_conversations))
}

fn compare_rows(reader: &mut impl BufRead, line_no: &mut usize, expected: &[String], people: u16, count: &mut u64, hash: &mut Hash64) -> io::Result<()> {
    for wanted in expected {
        *line_no += 1;
        let row = read_lf(reader, *line_no)?.ok_or_else(|| invalid(*line_no, "missing expected choice row"))?;
        if !row.starts_with("TOWN-CHOICE-1|") { return Err(invalid(*line_no, "expected choice row before trailer")); }
        let record = town::ChoiceRecord::decode(&row).map_err(|e| invalid(*line_no, e))?;
        if record.encode() != row { return Err(invalid(*line_no, "noncanonical choice row")); }
        if record.policy != "town-rules-1" || !record.replay(&mut town::Rules) { return Err(invalid(*line_no, "choice policy replay mismatch")); }
        if !person_ok(record.weighing.who, people) || !frame_ok(record.weighing.frame, people) ||
            record.weighing.options.iter().any(|i| !intent_ok(*i, people)) || record.choices.iter().any(|c| !intent_ok(c.intent, people)) {
            return Err(invalid(*line_no, "choice participant outside run population"));
        }
        if row != *wanted { return Err(invalid(*line_no, "choice row missing, reordered or substituted")); }
        hash.bytes(row.as_bytes()).u8(b'\n');
        *count = count.checked_add(1).ok_or_else(|| invalid(*line_no, "choice count overflow"))?;
    }
    Ok(())
}

/// Strictly verifies a complete run by replaying the simulation and comparing every row.
pub(crate) fn verify_run(path: &str) -> io::Result<()> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut line_no = 1usize;
    let header = read_lf(&mut reader, line_no)?.ok_or_else(|| invalid(1, "empty run file"))?;
    let (params, days, world_hash, group_conversations) = read_header(&header, line_no)?;
    let mut hash = Hash64::new();
    hash.bytes(header.as_bytes()).u8(b'\n');

    let setup = super::RunSetup { days, capture_choices: true, group_conversations };
    let mut run = super::Town::start(&params, super::Journal::off(), None, None, None, setup)?;
    let actual_world = run.sim.world().hash();
    if actual_world != world_hash { return Err(invalid(1, "world hash does not match parameters")); }
    let mut count = 0u64;
    let mut tally = super::Tally::default();
    compare_rows(&mut reader, &mut line_no, &run.take_captured_choices(), params.people, &mut count, &mut hash)?;

    for _ in 0..days {
        for seconds in [6 * 3600, 27_000, 18 * 3600 - 27_000] {
            run.advance(seconds, &mut tally)?;
            compare_rows(&mut reader, &mut line_no, &run.take_captured_choices(), params.people, &mut count, &mut hash)?;
        }
    }
    line_no += 1;
    let trailer = read_lf(&mut reader, line_no)?.ok_or_else(|| invalid(line_no, "missing run trailer"))?;
    let p: Vec<_> = trailer.split('|').collect();
    let ["TOWN-END-2", rows, digest, state] = p.as_slice() else { return Err(invalid(line_no, "malformed run trailer or extra choice rows")); };
    let rows = canonical_decimal::<u64>(rows).ok_or_else(|| invalid(line_no, "invalid trailer count"))?;
    let digest = lower_hash(digest).ok_or_else(|| invalid(line_no, "invalid trailer digest"))?;
    let state = lower_hash(state).ok_or_else(|| invalid(line_no, "invalid trailer state hash"))?;
    let actual_state = run.hash();
    let actual_digest = hash.u64(actual_state).finish();
    if rows != count { return Err(invalid(line_no, "trailer count mismatch")); }
    if digest != actual_digest { return Err(invalid(line_no, "run digest mismatch")); }
    if state != actual_state { return Err(invalid(line_no, "final state hash mismatch")); }
    let mut extra = [0u8; 1];
    if reader.read(&mut extra)? != 0 { return Err(invalid(line_no + 1, "data after run trailer")); }
    let mode = if group_conversations { " group-conversations:on" } else { "" };
    println!("verified run seed:{} size:{} people:{} days:{} world:{:016x} state:{:016x} choices:{} digest:{:016x} policy:town-rules-1{mode}", params.seed, params.size, params.people, days, world_hash, state, count, digest);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use kernel::PersonId;
    use town::{Choice, ChoiceRecord, Intent, Rules, Vector, Weighing, Will, KINDS};
    use world::{Frame, Verb};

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
        let setup = super::super::RunSetup { days, capture_choices: false, group_conversations };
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
    fn active_params() -> world::Params { world::Params { seed: 1, size: 32, people: 12 } }
    fn legacy_choice() -> String {
        let weighing = Weighing { who: PersonId(0), frame: Frame::new(Verb::Give), press: [0; 5], pressure: [0; 5], vector: Vector { weight: [0; 5], bias: [0; KINDS] }, options: vec![Intent::Nothing], own: false, roll: 1 };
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
        assert!(contents.starts_with("TOWN-RUN-2|1|32|12|1|"));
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
        assert_eq!(contents.lines().filter(|l| l.starts_with("TOWN-CHOICE-1|")).count() as u64, receipt.choices);
        with_file(&contents, |path| {
            assert!(verify_run(path).is_ok());
            assert!(verify(path).is_ok());
        });
    }

    #[test]
    fn group_conversation_run_is_marked_and_strictly_replayed() {
        let (contents, receipt) = make_run(active_params(), 1, true);
        assert!(contents.starts_with("TOWN-RUN-2|1|32|12|1|"));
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
        let indices = rows.iter().enumerate().filter_map(|(i, line)| line.starts_with("TOWN-CHOICE-1|").then_some(i)).collect::<Vec<_>>();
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
        invalid(&contents.replacen("TOWN-RUN-2", "TOWN-RUN-1", 1));
        let mut mutation = contents.clone(); mutation.pop(); invalid(&mutation);
        let mut mutation = rows.clone(); mutation[0] = mutation[0].replace("TOWN-RUN-2|1|", "TOWN-RUN-2|2|"); invalid(&format!("{}\n", mutation.join("\n")));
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
        let params = world::Params { seed: 1, size: 32, people: 1 };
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
}
