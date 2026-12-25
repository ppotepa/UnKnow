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

    let setup = super::RunSetup { days, capture_choices: true, group_conversations, minds: None, middle: false, lived: 0 };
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
        crate::chat_script::parse_script_at(&text, names, path, base)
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
    let params = world::Params { seed, size, people, scenario, tile_cm: world::TILE_CM, tempo: world::Tempo::DEFAULT };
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
mod tests;
