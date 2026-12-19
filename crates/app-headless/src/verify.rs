use std::fs::File;
use std::io::{self, BufRead, BufReader, Error, ErrorKind, Read};

use kernel::{Hash64, PersonId};
use know::claim::Claim;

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
        let town = *family.get_or_insert_with(|| text.starts_with("TOWN-CHOICE-1|") || text.starts_with("TOWN-CHOICE-2|"));
        if town {
            let record = town::ChoiceRecord::decode(&text).map_err(|e| invalid(line_no, e))?;
            if !record.replay(&mut town::Rules) { return Err(invalid(line_no, "town choice replay mismatch")); }
            count += 1;
        } else if start.is_none() && text.starts_with("SIT ") {
            start = Some(line_no);
        } else if start.is_some() && text.starts_with("  ") {
            // Legacy human-readable operation row; P1 is the typed source when present.
            continue;
        } else if start.is_some() && (text.starts_with("P1|") || text.starts_with("P2|")) {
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
/// Every person a claim names (who did it, to whom, who wants it) belongs to the run.
fn claim_ok(claim: &Claim, people: u16) -> bool { crate::reads::persons_of(claim).into_iter().all(|p| person_ok(p, people)) }
fn intent_ok(intent: &town::Intent, people: u16) -> bool {
    use town::Intent::*;
    match intent {
        Tell { to, claim } | Ask { of: to, claim } => person_ok(*to, people) && claim_ok(claim, people),
        Warn { claim } | Post { claim } => claim_ok(claim, people),
        Avoid { .. } | Nothing => true,
        Request { want, .. } => claim_ok(want, people),
        Offer { to, .. } => person_ok(*to, people),
    }
}

fn read_header(line: &str, line_no: usize) -> io::Result<(world::Params, u32, u64, bool)> {
    let p: Vec<_> = line.split('|').collect();
    if matches!(p.first(), Some(&("TOWN-RUN-1" | "TOWN-RUN-2"))) { return Err(invalid(line_no, "historical domain v1 needs the original replay engine")); }
    let (seed, size, people, days, world, group_conversations) = match p.as_slice() {
        ["TOWN-RUN-5", seed, size, people, days, world, "town-rules-1"] => (*seed, *size, *people, *days, *world, false),
        ["TOWN-RUN-5", seed, size, people, days, world, "town-rules-1", "group-conversations-1"] => (*seed, *size, *people, *days, *world, true),
        _ => return Err(invalid(line_no, "malformed or unsupported run header")),
    };
    let seed = canonical_decimal::<u64>(seed).ok_or_else(|| invalid(line_no, "invalid canonical seed"))?;
    let size = canonical_decimal::<u16>(size).filter(|v| (32..=128).contains(v)).ok_or_else(|| invalid(line_no, "invalid size parameter"))?;
    let people = canonical_decimal::<u16>(people).filter(|v| (1..=200).contains(v)).ok_or_else(|| invalid(line_no, "invalid people parameter"))?;
    let days = canonical_decimal::<u32>(days).filter(|v| (1..=10_000).contains(v)).ok_or_else(|| invalid(line_no, "invalid days parameter"))?;
    let world = lower_hash(world).ok_or_else(|| invalid(line_no, "invalid world hash"))?;
    Ok((world::Params { seed, size, people, ..world::Params::default() }, days, world, group_conversations))
}

fn compare_rows(reader: &mut impl BufRead, line_no: &mut usize, expected: &[String], people: u16, count: &mut u64, hash: &mut Hash64) -> io::Result<()> {
    compare_rows_for(reader, line_no, expected, people, true, count, hash)
}

/// With `rules_only` every row must be the rules' own choice. Otherwise (a run with minds) a row
/// may carry the net's policy name, which cannot be re-chosen from the row alone; it must still
/// equal the re-run's row exactly, which the comparison below requires.
fn compare_rows_for(reader: &mut impl BufRead, line_no: &mut usize, expected: &[String], people: u16, rules_only: bool, count: &mut u64, hash: &mut Hash64) -> io::Result<()> {
    for wanted in expected {
        *line_no += 1;
        let row = read_lf(reader, *line_no)?.ok_or_else(|| invalid(*line_no, "missing expected choice row"))?;
        if !row.starts_with("TOWN-CHOICE-2|") { return Err(invalid(*line_no, "expected choice row before trailer")); }
        let record = town::ChoiceRecord::decode(&row).map_err(|e| invalid(*line_no, e))?;
        if record.encode() != row { return Err(invalid(*line_no, "noncanonical choice row")); }
        if (rules_only && record.policy != "town-rules-1") || (record.policy == "town-rules-1" && !record.replay(&mut town::Rules)) { return Err(invalid(*line_no, "choice policy replay mismatch")); }
        if !person_ok(record.weighing.who, people) || !claim_ok(&record.weighing.claim, people) ||
            record.weighing.options.iter().any(|i| !intent_ok(i, people)) || record.choices.iter().any(|c| !intent_ok(&c.intent, people)) {
            return Err(invalid(*line_no, "choice participant outside run population"));
        }
        if row != *wanted { return Err(invalid(*line_no, "choice row missing, reordered or substituted")); }
        hash.bytes(row.as_bytes()).u8(b'\n');
        *count = count.checked_add(1).ok_or_else(|| invalid(*line_no, "choice count overflow"))?;
    }
    Ok(())
}

/// Compares the speech decisions of the re-run with the record's, one for one. A row that is not a
/// canonical `TOWN-SAID-1` row, names a person outside the town, or differs from the re-run's is
/// refused at its line, with what differs: the context, the answer or the words.
fn compare_said(reader: &mut impl BufRead, line_no: &mut usize, expected: &[String], people: u16, hash: &mut Hash64) -> io::Result<()> {
    use town::said_record::SaidRecord;
    for wanted in expected {
        *line_no += 1;
        let row = read_lf(reader, *line_no)?.ok_or_else(|| invalid(*line_no, "missing expected speech decision row"))?;
        if !row.starts_with("TOWN-SAID-1|") { return Err(invalid(*line_no, "expected a speech decision row")); }
        let record = SaidRecord::decode(&row).ok_or_else(|| invalid(*line_no, "malformed or noncanonical speech decision row"))?;
        if !person_ok(record.who, people) || record.to.is_some_and(|p| !person_ok(p, people)) { return Err(invalid(*line_no, "speech decision participant outside run population")); }
        if row != *wanted {
            let actual = SaidRecord::decode(wanted);
            let what = match actual {
                Some(a) if a.who != record.who || a.to != record.to || a.at != record.at || a.source != record.source => "another speaker, listener or time",
                Some(a) if a.print != record.print => "the context fingerprint differs",
                Some(a) if a.parts != record.parts => "the answer differs",
                Some(a) if a.text != record.text => "the line said differs",
                _ => "the row differs",
            };
            return Err(invalid(*line_no, format!("speech decision of person {} at {}: {what}", record.who.0, record.at)));
        }
        hash.bytes(row.as_bytes()).u8(b'\n');
    }
    Ok(())
}

/// Strictly verifies a complete run by replaying the simulation and comparing every row.
pub(crate) fn verify_run(path: &str) -> io::Result<()> {
    let mut reader = BufReader::new(File::open(path)?);
    let mut line_no = 1usize;
    let header = read_lf(&mut reader, line_no)?.ok_or_else(|| invalid(1, "empty run file"))?;
    // Records of 2 to 4 were made before 4L1a, when a claim's bytes were the frame's: their day
    // digests cannot be taken again, so they are refused (the choice rows alone would still decode).
    if ["TOWN-RUN-3|", "TOWN-RUN-4|"].iter().any(|t| header.starts_with(t)) { return Err(invalid(1, "historical domain v1 needs the original replay engine")); }
    if header.starts_with("TOWN-RUN-6|") { return verify_options_run(reader, header, false); }
    if header.starts_with("TOWN-RUN-7|") { return verify_options_run(reader, header, true); }
    let (params, days, world_hash, group_conversations) = read_header(&header, line_no)?;
    let mut hash = Hash64::new();
    hash.bytes(header.as_bytes()).u8(b'\n');

    let setup = super::RunSetup { days, capture_choices: true, group_conversations, minds: None };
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


// ---- Run records that carry options (TOWN-RUN-6) ----
//
// Since 4L1a the three records are `TOWN-RUN-5` (plain), `-6` (options) and `-7` (with the speech
// decisions): their rows are `TOWN-CHOICE-2` and their day digests are taken over the new bytes.
// What this section says of `TOWN-RUN-3` and `-4` is now said of `-6` and `-7`; a record of `-2`
// to `-4` is refused at its header, as `TOWN-RUN-1` is, because its digests cannot be taken again.
//
// A plain run keeps the plain record, so old readers refuse the others. A run
// made with `--will`, `--learn`, `--affect`, `--living`, `--culture`, `--scenario road`,
// `--without` or `--script` is written as `TOWN-RUN-3`, which an old reader refuses at the header:
//
//   TOWN-RUN-3|seed|size|people|days|world|minds|N
//   N lines: the option lines of a save (`will=net`, `culture=on`, `without=axe`, ...) and the
//            visitor's inputs (`in<TAB>...`), written and read by save.rs
//   choice rows, and after each day `TOWN-DAY-1|day|state hash` (days 1 to `days`)
//   TOWN-END-2|rows|digest|state
//
// A key the reader does not know is refused, not skipped.
//
// `TOWN-RUN-4` (packet 3S9) is the same record with the speech decisions: after each day's choice
// rows come that day's `TOWN-SAID-1` rows, one for each reply and each self-started line (the
// context's fingerprint, the answer, the fingerprint of the words), and then the day's digest.
// The trailer is the same and its digest covers the said rows. A `TOWN-RUN-3` record, which has
// none, still verifies as it did.

use std::collections::BTreeMap;

use crate::chat_script::Cmd;
use crate::save::{input_line, option_key, parse_input, Options, Session, START};
use town::living::Without;

enum Step<'a> {
    Start { world: u64, inputs: &'a [Cmd] },
    Rows(Vec<String>),
    /// The rows of the lines said since the last step (only in a record that keeps them).
    Said(Vec<String>),
    Day(u32, u64),
}

/// Runs the town as a record describes it and tells `sink` what happens, in order. The writer and
/// the verifier both go through here, so they cannot differ.
fn drive(params: &world::Params, opts: &Options, without: &[Without], days: u32, said: bool, script: &mut dyn FnMut(&[String]) -> io::Result<Vec<Cmd>>, sink: &mut dyn FnMut(Step) -> io::Result<()>) -> io::Result<u64> {
    let mut s = Session::new_without(params, opts, without, false)?;
    s.town.life.record_said(said);
    let names = s.stage.as_ref().map(|g| g.names().to_vec()).unwrap_or_default();
    let inputs = script(&names)?;
    if !inputs.is_empty() && s.stage.is_none() { return Err(Error::new(ErrorKind::InvalidData, "the record holds inputs but no visitor")); }
    sink(Step::Start { world: s.world, inputs: &inputs })?;
    sink(Step::Rows(s.town.take_captured_choices()))?;
    if said { sink(Step::Said(s.town.life.take_said_records()))?; }
    let mut next = 0;
    for day in 1..=days {
        let end = START + day as u64 * kernel::GameTime::DAY;
        while next < inputs.len() && inputs[next].due() <= end {
            s.input(inputs[next].clone());
            next += 1;
        }
        s.advance_to(end);
        sink(Step::Rows(s.town.take_captured_choices()))?;
        if said { sink(Step::Said(s.town.life.take_said_records()))?; }
        sink(Step::Day(day, s.town.hash()))?;
    }
    Ok(s.town.hash())
}

/// Writes a `TOWN-RUN-3` record of a run with these options (and the script's inputs) to `file`.
pub(crate) fn write_options_run(file: File, params: &world::Params, opts: &Options, without: &[Without], script: Option<&str>, days: u32) -> io::Result<super::run_record::Receipt> {
    write_options_run_as(file, params, opts, without, script, days, true)
}

/// `write_options_run`, as a `TOWN-RUN-4` record (with the speech decisions) or, with `said` false,
/// as the `TOWN-RUN-3` record of before 3S9 (kept so that its reader stays tested).
pub(crate) fn write_options_run_as(file: File, params: &world::Params, opts: &Options, without: &[Without], script: Option<&str>, days: u32, said: bool) -> io::Result<super::run_record::Receipt> {
    use std::io::Write;
    let mut out = io::BufWriter::new(file);
    let mut hash = Hash64::new();
    let mut count = 0u64;
    let mut world_hash = 0u64;
    let mut opts = opts.clone();
    opts.living |= opts.visitor || params.scenario == world::Scenario::Road;
    let minds = opts.minds_version()?;
    let mut read_script = |names: &[String]| -> io::Result<Vec<Cmd>> {
        let Some(path) = script else { return Ok(Vec::new()) };
        let text = std::fs::read_to_string(path)?;
        // The visitor's day starts with the run: times in a script count from that midnight.
        let base = START / kernel::GameTime::DAY * kernel::GameTime::DAY;
        Ok(crate::chat_script::parse_script(&text, names, path)?.into_iter().map(|c| c.shifted(base)).collect())
    };
    let version = if said { 7 } else { 6 };
    let state = drive(params, &opts, without, days, said, &mut read_script, &mut |step| {
        match step {
            Step::Start { world, inputs } => {
                world_hash = world;
                let mut lines = opts.lines(params.scenario, without);
                lines.extend(inputs.iter().map(input_line));
                let header = format!("TOWN-RUN-{version}|{}|{}|{}|{}|{:016x}|{}|{}", params.seed, params.size, params.people, days, world, minds, lines.len());
                for line in std::iter::once(&header).chain(lines.iter()) {
                    writeln!(out, "{line}")?;
                    hash.bytes(line.as_bytes()).u8(b'\n');
                }
            }
            Step::Rows(rows) => {
                for row in rows {
                    if !row.starts_with("TOWN-CHOICE-2|") || row.contains(['\n', '\r']) { return Err(Error::new(ErrorKind::InvalidData, "noncanonical town decision row")); }
                    writeln!(out, "{row}")?;
                    hash.bytes(row.as_bytes()).u8(b'\n');
                    count += 1;
                }
            }
            Step::Said(rows) => {
                for row in rows {
                    if town::said_record::SaidRecord::decode(&row).is_none() { return Err(Error::new(ErrorKind::InvalidData, "noncanonical speech decision row")); }
                    writeln!(out, "{row}")?;
                    hash.bytes(row.as_bytes()).u8(b'\n');
                }
            }
            Step::Day(day, state) => {
                let line = format!("TOWN-DAY-1|{day}|{state:016x}");
                writeln!(out, "{line}")?;
                hash.bytes(line.as_bytes()).u8(b'\n');
            }
        }
        Ok(())
    })?;
    let digest = hash.u64(state).finish();
    writeln!(out, "TOWN-END-2|{count}|{digest:016x}|{state:016x}")?;
    out.flush()?;
    Ok(super::run_record::Receipt { seed: params.seed, size: params.size, people: params.people, days, world: world_hash, state, choices: count, digest, group_conversations: opts.group })
}

/// `--record-run PATH` for a run with options.
pub(crate) fn record_options_run(params: &world::Params, opts: &Options, without: &[Without], script: Option<&str>, days: u32, path: &str) -> io::Result<()> {
    let file = File::create_new(path)?;
    let r = write_options_run(file, params, opts, without, script, days)?;
    println!("recorded run seed:{} size:{} people:{} days:{} world:{:016x} state:{:016x} choices:{} digest:{:016x} policy:{} options:on", r.seed, r.size, r.people, r.days, r.world, r.state, r.choices, r.digest, opts.minds_version()?);
    Ok(())
}

fn verify_options_run(mut reader: BufReader<File>, header: String, said: bool) -> io::Result<()> {
    let mut line_no = 1usize;
    let p: Vec<_> = header.split('|').collect();
    let [tag, seed, size, people, days, world, minds, n] = p.as_slice() else { return Err(invalid(1, "malformed run header")); };
    if *tag != if said { "TOWN-RUN-7" } else { "TOWN-RUN-6" } { return Err(invalid(1, "malformed run header")); }
    let seed = canonical_decimal::<u64>(seed).ok_or_else(|| invalid(1, "invalid canonical seed"))?;
    let size = canonical_decimal::<u16>(size).filter(|v| (32..=128).contains(v)).ok_or_else(|| invalid(1, "invalid size parameter"))?;
    let people = canonical_decimal::<u16>(people).filter(|v| (1..=200).contains(v)).ok_or_else(|| invalid(1, "invalid people parameter"))?;
    let days = canonical_decimal::<u32>(days).filter(|v| (1..=10_000).contains(v)).ok_or_else(|| invalid(1, "invalid days parameter"))?;
    let world_hash = lower_hash(world).ok_or_else(|| invalid(1, "invalid world hash"))?;
    let n = canonical_decimal::<usize>(n).filter(|v| *v <= 100_000).ok_or_else(|| invalid(1, "invalid option line count"))?;
    let mut hash = Hash64::new();
    hash.bytes(header.as_bytes()).u8(b'\n');
    let mut lines = Vec::with_capacity(n);
    for _ in 0..n {
        line_no += 1;
        let line = read_lf(&mut reader, line_no)?.ok_or_else(|| invalid(line_no, "missing option line"))?;
        hash.bytes(line.as_bytes()).u8(b'\n');
        lines.push(line);
    }
    let mut kv: BTreeMap<&str, &str> = BTreeMap::new();
    let mut inputs: Vec<Cmd> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let at = 2 + i;
        if let Some(rest) = line.strip_prefix("in\t") {
            let cmd = parse_input(inputs.len(), rest).map_err(|e| invalid(at, e))?;
            if inputs.last().is_some_and(|prev| cmd.due() < prev.due()) { return Err(invalid(at, "inputs out of order")); }
            inputs.push(cmd);
        } else if let Some((k, v)) = line.split_once('=') {
            if !option_key(k) { return Err(invalid(at, format!("unknown option {k:?}: this build cannot replay a record that uses it"))); }
            if kv.insert(k, v).is_some() { return Err(invalid(at, format!("option {k:?} given twice"))); }
        } else {
            return Err(invalid(at, format!("unreadable option line {line:?}")));
        }
    }
    let (opts, scenario, without) = Options::from_pairs(&kv).map_err(|e| invalid(2, e))?;
    if opts.minds_version()? != *minds { return Err(invalid(1, format!("minds configuration mismatch: the record has {minds}, the options make {}", opts.minds_version()?))); }
    let params = world::Params { seed, size, people, scenario };
    let visible = people + opts.visitor as u16;
    let mut count = 0u64;
    let mut script = |_: &[String]| -> io::Result<Vec<Cmd>> { Ok(inputs.clone()) };
    let state = drive(&params, &opts, &without, days, said, &mut script, &mut |step| {
        match step {
            Step::Start { world, .. } => {
                if world != world_hash { return Err(invalid(1, "world hash does not match parameters")); }
            }
            Step::Rows(rows) => compare_rows_for(&mut reader, &mut line_no, &rows, visible, false, &mut count, &mut hash)?,
            Step::Said(rows) => compare_said(&mut reader, &mut line_no, &rows, visible, &mut hash)?,
            Step::Day(day, state) => {
                line_no += 1;
                let row = read_lf(&mut reader, line_no)?.ok_or_else(|| invalid(line_no, format!("missing digest of day {day}")))?;
                let p: Vec<_> = row.split('|').collect();
                let ["TOWN-DAY-1", d, recorded] = p.as_slice() else { return Err(invalid(line_no, format!("expected the digest of day {day}"))); };
                if canonical_decimal::<u32>(d) != Some(day) { return Err(invalid(line_no, format!("expected the digest of day {day}, found day {d}"))); }
                let recorded = lower_hash(recorded).ok_or_else(|| invalid(line_no, format!("invalid digest of day {day}")))?;
                if recorded != state { return Err(invalid(line_no, format!("day {day}: digest {state:016x} does not equal the record {recorded:016x}"))); }
                hash.bytes(row.as_bytes()).u8(b'\n');
            }
        }
        Ok(())
    })?;
    line_no += 1;
    let trailer = read_lf(&mut reader, line_no)?.ok_or_else(|| invalid(line_no, "missing run trailer"))?;
    let p: Vec<_> = trailer.split('|').collect();
    let ["TOWN-END-2", rows, digest, recorded_state] = p.as_slice() else { return Err(invalid(line_no, "malformed run trailer or extra choice rows")); };
    let rows = canonical_decimal::<u64>(rows).ok_or_else(|| invalid(line_no, "invalid trailer count"))?;
    let digest = lower_hash(digest).ok_or_else(|| invalid(line_no, "invalid trailer digest"))?;
    let recorded_state = lower_hash(recorded_state).ok_or_else(|| invalid(line_no, "invalid trailer state hash"))?;
    let actual_digest = hash.u64(state).finish();
    if rows != count { return Err(invalid(line_no, "trailer count mismatch")); }
    if digest != actual_digest { return Err(invalid(line_no, "run digest mismatch")); }
    if recorded_state != state { return Err(invalid(line_no, "final state hash mismatch")); }
    let mut extra = [0u8; 1];
    if reader.read(&mut extra)? != 0 { return Err(invalid(line_no + 1, "data after run trailer")); }
    println!("verified run seed:{seed} size:{size} people:{people} days:{days} world:{world_hash:016x} state:{state:016x} choices:{count} digest:{digest:016x} policy:{minds} options:on");
    Ok(())
}

#[cfg(test)]
mod tests {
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
        let setup = super::super::RunSetup { days, capture_choices: false, group_conversations, minds: None };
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
    fn a_recorded_run_with_speech_verifies() {
        let mut said = 0;
        for seed in 1..=3u64 {
            let params = world::Params { seed, ..world::Params::default() };
            let contents = options_run(&params, &speech_options(), &[], None, 10);
            assert!(contents.starts_with("TOWN-RUN-7|"));
            let rows: Vec<&str> = contents.lines().filter(|l| l.starts_with("TOWN-SAID-1|")).collect();
            assert!(rows.iter().any(|r| r.contains("|r|")) && rows.iter().any(|r| r.contains("|s|")), "seed {seed}: a reply and a self-started line are recorded");
            said += rows.len();
            with_file(&contents, |path| {
                verify_run(path).unwrap();
                verify(path).unwrap();
            });
        }
        assert!(said > 100, "{said}");
    }

    #[test]
    fn a_changed_line_fails_verification() {
        let params = world::Params { seed: 1, ..world::Params::default() };
        let contents = options_run(&params, &speech_options(), &[], None, 10);
        let rows: Vec<String> = contents.lines().map(str::to_string).collect();
        let at = rows.iter().enumerate().filter(|(_, l)| l.starts_with("TOWN-SAID-1|")).map(|(i, _)| i).nth(40).expect("forty lines said");
        let flip = |c: char| if c == '0' { '1' } else { '0' };
        // The words of one line changed: the fingerprint of the text (the seventh field).
        let mut changed = rows.clone();
        let fields: Vec<String> = changed[at].split('|').map(str::to_string).collect();
        let mut fields = fields;
        let last = fields[6].pop().unwrap();
        fields[6].push(flip(last));
        changed[at] = fields.join("|");
        let message = rejected(&format!("{}\n", changed.join("\n")));
        assert!(message.contains(&format!("line {}:", at + 1)) && message.contains("the line said differs"), "{message}");
        // The context's fingerprint changed: named as such.
        let mut changed = rows.clone();
        let mut fields: Vec<String> = changed[at].split('|').map(str::to_string).collect();
        let last = fields[5].pop().unwrap();
        fields[5].push(flip(last));
        changed[at] = fields.join("|");
        let message = rejected(&format!("{}\n", changed.join("\n")));
        assert!(message.contains(&format!("line {}:", at + 1)) && message.contains("the context fingerprint differs"), "{message}");
        // The register of the answer changed: the answer differs.
        let mut changed = rows.clone();
        let mut fields: Vec<String> = changed[at].split('|').map(str::to_string).collect();
        let mut parts: Vec<String> = fields[7].split(';').map(str::to_string).collect();
        let mut part: Vec<String> = parts[0].split(',').map(str::to_string).collect();
        part[1] = if part[1] == "0" { "2".into() } else { "0".into() };
        parts[0] = part.join(",");
        fields[7] = parts.join(";");
        changed[at] = fields.join("|");
        let message = rejected(&format!("{}\n", changed.join("\n")));
        assert!(message.contains(&format!("line {}:", at + 1)) && message.contains("the answer differs"), "{message}");
        // A line dropped fails at it too.
        let mut changed = rows.clone();
        changed.remove(at);
        assert!(!rejected(&format!("{}\n", changed.join("\n"))).is_empty());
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

    #[test]
    fn a_run_record_of_before_the_speech_rows_still_verifies() {
        let params = world::Params { seed: 2, ..world::Params::default() };
        let path = path();
        write_options_run_as(File::create_new(&path).unwrap(), &params, &speech_options(), &[], None, 3, false).unwrap();
        let old = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(path);
        assert!(old.starts_with("TOWN-RUN-6|") && !old.contains("TOWN-SAID-1"));
        with_file(&old, |path| {
            verify_run(path).unwrap();
            verify(path).unwrap();
        });
        // The reader of a version does not take the other's rows or header.
        assert!(!rejected(&old.replacen("TOWN-RUN-6|", "TOWN-RUN-7|", 1)).is_empty());
    }

    #[test]
    fn t35_record_and_verify_run_with_organic_learning() {
        let script = path();
        std::fs::write(&script, "08:00 say Good morning, everyone.\n+1 09:00 say Does anyone have bread?\n").unwrap();
        let opts = Options { will: "net".into(), learn: "bandit".into(), affect: false, living: true, group: false, culture: false, visitor: true, speech: true, features: Default::default() };
        let params = world::Params { seed: 3, ..world::Params::default() };
        let contents = options_run(&params, &opts, &[], Some(&script), 3);
        // The same inputs twice: the same record, so the same trace and digest.
        assert_eq!(options_run(&params, &opts, &[], Some(&script), 3), contents);
        let _ = std::fs::remove_file(&script);
        for line in ["will=net", "learn=bandit", "speech=organic"] {
            assert!(contents.lines().any(|l| l == line), "{line}");
        }
        assert_eq!(contents.lines().filter(|l| l.starts_with("in\t")).count(), 2);
        with_file(&contents, |path| verify_run(path).unwrap());
        // A changed option is rejected (the minds identity, or the days' digests, no longer agree).
        for (from, to) in [("learn=bandit", "learn=off"), ("speech=organic", "speech=old"), ("will=net", "will=rules")] {
            let changed = contents.replacen(from, to, 1);
            let message = rejected(&changed);
            assert!(!message.is_empty(), "{from} -> {to}");
        }
        // A truncated input (one input line removed, count kept honest) is rejected.
        let lines: Vec<&str> = contents.lines().collect();
        let first_in = lines.iter().position(|l| l.starts_with("in\t")).unwrap();
        let mut cut: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
        cut.remove(first_in);
        let n: usize = cut[0].rsplit('|').next().unwrap().parse().unwrap();
        let head = cut[0].rsplit_once('|').unwrap().0.to_string();
        cut[0] = format!("{head}|{}", n - 1);
        let message = rejected(&format!("{}\n", cut.join("\n")));
        assert!(message.contains("mismatch") || message.contains("digest") || message.contains("choice") || message.contains("expected") || message.contains("speech decision"), "{message}");
        // A truncated record (the last day and trailer cut) is rejected too.
        let short: Vec<&str> = lines[..lines.len() - 2].to_vec();
        assert!(!rejected(&format!("{}\n", short.join("\n"))).is_empty());
    }
}
