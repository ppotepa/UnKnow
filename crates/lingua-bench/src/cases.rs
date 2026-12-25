//! The sentence cases: "this line reads as that", held as rows of `languages/en/cases/*.tsv` so that a
//! case needs no Rust and one report (`cases.txt`) shows every result.
//!
//! A file has the columns `id`, `context`, `line` and `expect`, tab separated; empty lines and lines
//! starting with `#` are skipped, and so is a header row starting with `id`. The `context` is a name
//! (`everything`: the listener who knows and says every concept). `expect` is a list of checks
//! separated by `;`, each `key<op>value`:
//!
//! * the operator is `=` (equal), `!=` (not equal), `~=` (contains), `!~=` (does not contain), `^=` (starts
//!   with) or `!^=` (does not start with); a `?` before the key passes the check when the value is `none`;
//! * values are compared as text and never trimmed, so a value may start or end with a space.
//!
//! Keys (the first reading of the engine, or of the roles reader after `reader=roles`):
//! `act`, `pred`, `agent`, `patient`, `thing`, `place`, `owner`, `source`, `quality`, `qty`, `certainty`
//! (Debug text of the field, `none` when there is none), `content` (the act and the main fields on one
//! line), `debug` (Debug of the content), `reads` (the reading spelled as MCL), `mcl` (the chart's message),
//! `readings`, `unknown`, `class_only`, `missing`, `unsupported`, `sentences`, `alternatives`, `chart`,
//! `verdict`, `slips`, `trouble`, `certain`, `asked` (the question about the trouble), `tclass`, `expect`
//! (`,A,B,`), `repair`, `gap`, and of the roles: `roles`, `class`, `rasked`, `yes_no`, `subject`, `r:<Role>`.
//! `same:utt=<line>`, `same:content=<line>`, `same:act=<line>` and `same:pred=<line>` give the other line
//! when the first readings agree. A value of `none` stands for an empty list or no value.

use super::{join, par, Report};
use lingua::english::graph::verdict::{question, Kind, Verdict};
use lingua::english::graph::{expect, read as chart_read, trouble, view};
use lingua::english::read::{content_of, gap};
use lingua::english::roles::{assign, Roles};
use lingua::english::speech::heard;
use lingua::english::{repair, Analysis, Content, Engine, LanguageContext, LanguageEngine};
use std::fs;
use std::io;
use std::path::Path;

/// The report of the cases, by file name in `docs/bench/`.
pub const CASES_REPORT: &str = "cases.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Eq,
    Ne,
    Has,
    NotHas,
    Starts,
    NotStarts,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Check {
    key: String,
    op: Op,
    want: String,
    soft: bool,
}

/// One row, parsed.
#[derive(Clone, Debug)]
struct Case {
    id: String,
    context: String,
    line: String,
    expect: String,
    checks: Vec<Check>,
}

fn parse_check(text: &str) -> Result<Check, String> {
    let (left, want) = text.split_once('=').ok_or_else(|| format!("no `=` in {text:?}"))?;
    let (soft, left) = match left.strip_prefix('?') {
        Some(rest) => (true, rest),
        None => (false, left),
    };
    let (key, op) = if let Some(k) = left.strip_suffix("!~") {
        (k, Op::NotHas)
    } else if let Some(k) = left.strip_suffix("!^") {
        (k, Op::NotStarts)
    } else if let Some(k) = left.strip_suffix('~') {
        (k, Op::Has)
    } else if let Some(k) = left.strip_suffix('^') {
        (k, Op::Starts)
    } else if let Some(k) = left.strip_suffix('!') {
        (k, Op::Ne)
    } else {
        (left, Op::Eq)
    };
    if key.is_empty() {
        return Err(format!("no key in {text:?}"));
    }
    Ok(Check { key: key.to_string(), op, want: want.to_string(), soft })
}

fn parse_row(row: &str, at: &str) -> Result<Case, (String, String)> {
    let cols: Vec<&str> = row.splitn(4, '\t').collect();
    let id = cols.first().filter(|s| !s.is_empty()).map_or_else(|| at.to_string(), |s| s.to_string());
    if cols.len() != 4 {
        return Err((id, format!("{} column(s), 4 wanted", cols.len())));
    }
    let mut checks = Vec::new();
    for part in cols[3].split(';').filter(|p| !p.is_empty()) {
        checks.push(parse_check(part).map_err(|e| (id.clone(), e))?);
    }
    if checks.is_empty() {
        return Err((id, "no check in expect".into()));
    }
    Ok(Case { id, context: cols[1].to_string(), line: cols[2].to_string(), expect: cols[3].to_string(), checks })
}

/// What one case sees: the line, the listener, the engine's analysis and the roles of the line.
struct Env {
    line: String,
    cx: LanguageContext,
    a: Analysis,
    roles: Option<Roles>,
    from_roles: bool,
}

fn context(name: &str) -> Result<LanguageContext, String> {
    match name {
        "everything" => Ok(LanguageContext::everything()),
        other => Err(format!("unknown context {other:?}")),
    }
}

fn env_of(line: &str, cx: LanguageContext, from_roles: bool) -> Env {
    let a = Engine.analyze(line, &cx);
    Env { line: line.to_string(), roles: assign(line), cx, a, from_roles }
}

/// The act (Debug) and content of the first reading, of the engine or of the roles reader.
fn subject(env: &Env) -> Option<(String, Option<Content>)> {
    if env.from_roles {
        return env.roles.as_ref().and_then(|r| content_of(r, &env.cx)).map(|(a, c)| (format!("{a:?}"), Some(c)));
    }
    env.a.readings.first().map(|r| (format!("{:?}", r.utt.act), r.utt.content.clone()))
}

fn none() -> String {
    "none".to_string()
}

fn count<T>(v: &[T]) -> String {
    if v.is_empty() {
        none()
    } else {
        v.len().to_string()
    }
}

fn one_line(s: String) -> String {
    s.replace('\n', " ")
}

fn field(c: &Content, f: &str) -> Option<String> {
    Some(match f {
        "pred" => format!("{:?}", c.pred),
        "agent" => format!("{:?}", c.agent),
        "patient" => format!("{:?}", c.patient),
        "thing" => format!("{:?}", c.thing),
        "place" => format!("{:?}", c.place),
        "owner" => format!("{:?}", c.owner),
        "source" => format!("{:?}", c.source),
        "quality" => format!("{:?}", c.quality),
        "qty" => format!("{:?}", c.qty),
        _ => return None,
    })
}

/// The act and the main fields on one line, as the older tests wrote them.
fn content_line(env: &Env) -> String {
    match subject(env) {
        Some((act, Some(c))) => format!("{act} {:?} agent:{:?} thing:{:?}", c.pred, c.agent, c.thing),
        _ => none(),
    }
}

fn same_key(rest: &str, other: &str, env: &Env) -> Result<String, String> {
    let model = env_of(other, LanguageContext::everything(), env.from_roles);
    let equal = match rest {
        "utt" => match (env.a.readings.first(), model.a.readings.first()) {
            (Some(x), Some(y)) => x.utt == y.utt,
            _ => false,
        },
        "content" => content_line(env) != "none" && content_line(env) == content_line(&model),
        "act" => subject(env).map(|s| s.0).is_some_and(|x| Some(x) == subject(&model).map(|s| s.0)),
        "pred" => {
            let p = |e: &Env| subject(e).and_then(|s| s.1).map(|c| format!("{:?}", c.pred));
            p(env).is_some() && p(env) == p(&model)
        }
        _ => return Err(format!("unknown key same:{rest}")),
    };
    Ok(if equal { other.to_string() } else { format!("differs from {other}") })
}

fn roles_key(key: &str, env: &Env) -> Option<String> {
    let r = env.roles.as_ref();
    Some(match key {
        "roles" => if r.is_some() { "some".into() } else { none() },
        "class" => r.and_then(|r| r.class).map_or_else(none, |c| format!("{c:?}")),
        "rasked" => r.and_then(|r| r.asked.clone()).map_or_else(none, |a| format!("{a:?}")),
        "yes_no" => r.map_or_else(none, |r| r.yes_no.to_string()),
        "subject" => if r.is_some_and(|r| r.subject.is_some()) { "some".into() } else { none() },
        _ => {
            let name = key.strip_prefix("r:")?;
            let r = r?;
            r.filled.iter().find(|f| format!("{:?}", f.role) == name).map_or_else(none, |f| r.text(&f.span))
        }
    })
}

/// The actual value of a key for a case.
fn actual(key: &str, env: &Env) -> Result<String, String> {
    if key.starts_with("same:") {
        return Err(format!("{key} needs the other line as its value"));
    }
    if let Some(v) = roles_key(key, env) {
        return Ok(v);
    }
    Ok(match key {
        "act" => subject(env).map_or_else(none, |s| s.0),
        "pred" | "agent" | "patient" | "thing" | "place" | "owner" | "source" | "quality" | "qty" => {
            subject(env).and_then(|s| s.1).and_then(|c| field(&c, key)).unwrap_or_else(none)
        }
        "certainty" => env.a.readings.first().map_or_else(none, |r| format!("{:?}", r.certainty)),
        "content" => content_line(env),
        "debug" => subject(env).map_or_else(none, |s| format!("{:?}", s.1)),
        "reads" => env.a.readings.first().map_or_else(none, |r| one_line(heard(r).0.spell())),
        "mcl" => view(&env.line, &env.cx).message.map_or_else(none, one_line),
        "readings" => if env.a.readings.is_empty() { none() } else { "some".into() },
        "unknown" => count(&env.a.unknown),
        "class_only" => count(&env.a.class_only),
        "missing" => count(&env.a.missing),
        "sentences" => count(&env.a.sentences),
        "alternatives" => count(&env.a.alternatives),
        "unsupported" => if env.a.unsupported.is_some() { "some".into() } else { none() },
        "chart" => if chart_read(&env.line, &env.cx).is_some() { "some".into() } else { none() },
        "verdict" => match view(&env.line, &env.cx).verdict {
            Verdict::Correct => "Correct".into(),
            Verdict::Slip(_) => "Slip".into(),
            Verdict::Broken(_) => "Broken".into(),
            Verdict::Unread => "Unread".into(),
        },
        "slips" => match view(&env.line, &env.cx).verdict {
            Verdict::Slip(s) => s.iter().map(|x| format!("{:?}", x.kind)).collect::<Vec<_>>().join(","),
            _ => none(),
        },
        "trouble" => if trouble(&env.line, &env.a).is_some() { "some".into() } else { none() },
        "certain" => if trouble(&env.line, &env.a).is_some_and(|t| t.certain) { "yes".into() } else { "no".into() },
        "asked" => trouble(&env.line, &env.a).and_then(|t| question(&t, &env.line)).unwrap_or_else(none),
        "tclass" => match trouble(&env.line, &env.a).map(|t| t.kind) {
            Some(Kind::Unknown { class, .. }) => class,
            _ => none(),
        },
        "expect" => format!(",{},", expect(&env.line).join(",")),
        "repair" => repair(&env.a, &[]).map_or_else(none, |r| format!("{r:?}").split('(').next().unwrap_or("").to_string()),
        "gap" => match env.roles.as_ref() {
            Some(r) => gap(r, &env.cx).map_or_else(none, |g| g.to_string()),
            None => none(),
        },
        other => return Err(format!("unknown key {other:?}")),
    })
}

fn passes(c: &Check, got: &str) -> bool {
    if c.soft && got == "none" {
        return true;
    }
    match c.op {
        Op::Eq => got == c.want,
        Op::Ne => got != c.want,
        Op::Has => got.contains(&c.want),
        Op::NotHas => !got.contains(&c.want),
        Op::Starts => got.starts_with(&c.want),
        Op::NotStarts => !got.starts_with(&c.want),
    }
}

fn cut(s: &str) -> String {
    s.chars().take(160).collect()
}

/// Runs a parsed case: whether it holds, and what was got, key by key.
fn run_case(c: &Case) -> (bool, String) {
    let cx = match context(&c.context) {
        Ok(cx) => cx,
        Err(e) => return (false, format!("error: {e}")),
    };
    let from_roles = c.checks.iter().any(|k| k.key == "reader" && k.want == "roles");
    let env = env_of(&c.line, cx, from_roles);
    let (mut ok, mut got) = (true, Vec::new());
    for k in c.checks.iter().filter(|k| k.key != "reader") {
        let value = if k.key.starts_with("same:") { same_key(&k.key["same:".len()..], &k.want, &env) } else { actual(&k.key, &env) };
        match value {
            Ok(v) => {
                ok &= passes(k, &v);
                got.push(format!("{}={}", k.key, cut(&v)));
            }
            Err(e) => return (false, format!("error: {e}")),
        }
    }
    (ok, got.join(";"))
}

/// The report line of one row of a file.
fn row_line(row: &str, at: &str) -> (String, bool) {
    match parse_row(row, at) {
        Ok(c) => {
            let (ok, got) = run_case(&c);
            (format!("{} | {} | {} | {}", c.id, if ok { "ok" } else { "FAIL" }, c.expect, got), ok)
        }
        Err((id, why)) => (format!("{id} | FAIL | {row} | malformed: {why}"), false),
    }
}

/// The report lines of the text of a case file (`name` is for rows without an id), and the failures.
fn file_lines(name: &str, text: &str) -> (Vec<String>, usize) {
    let (mut lines, mut failed) = (Vec::new(), 0);
    let rows: Vec<(usize, &str)> = text
        .lines()
        .enumerate()
        .map(|(i, row)| (i, row.trim_end_matches('\r')))
        .filter(|(_, row)| !(row.trim().is_empty() || row.starts_with('#') || row.starts_with("id\t")))
        .collect();
    for (line, ok) in par::map(&rows, |(i, row)| row_line(row, &format!("{name}:{}", i + 1))) {
        failed += usize::from(!ok);
        lines.push(line);
    }
    (lines, failed)
}

/// The report `cases.txt` over every `*.tsv` of `dir` in the order of the names, and the number of cases
/// that fail. The last line is the summary.
pub fn cases_report(dir: &Path) -> io::Result<(Report, usize)> {
    let mut files: Vec<_> = fs::read_dir(dir)?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "tsv")).collect();
    files.sort();
    let (mut lines, mut failed) = (Vec::new(), 0);
    for f in &files {
        let name = f.file_name().and_then(|n| n.to_str()).unwrap_or("?").to_string();
        let (l, n) = file_lines(&name, &fs::read_to_string(f)?);
        lines.extend(l);
        failed += n;
    }
    let total = lines.len();
    lines.push(format!("{total} cases in {} file(s): {} ok, {failed} FAIL", files.len(), total - failed));
    Ok((Report { file: CASES_REPORT, text: join(&lines) }, failed))
}

/// The failing lines of a cases report, with the expectation and what was got.
pub fn failing_cases(report: &Report) -> Vec<String> {
    report.text.lines().filter(|l| l.contains(" | FAIL | ")).map(str::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(row: &str) -> (String, bool) {
        row_line(row, "t:1")
    }

    #[test]
    fn a_passing_case_is_ok() {
        let (l, ok) = line("t#1\teverything\tIs it winter?\tact=AskIf;pred=Be;readings=some;unknown=none");
        assert!(ok, "{l}");
        assert!(l.starts_with("t#1 | ok | act=AskIf;pred=Be;readings=some;unknown=none | act=AskIf;pred=Be;"), "{l}");
    }

    #[test]
    fn a_failing_case_names_what_was_got() {
        let (l, ok) = line("t#2\teverything\tIs it winter?\tact=Greet");
        assert!(!ok);
        assert_eq!(l, "t#2 | FAIL | act=Greet | act=AskIf");
    }

    #[test]
    fn operators_and_soft_checks() {
        for (row, want) in [
            ("a\teverything\tHello.\tact!=AskIf", true),
            ("a\teverything\tHello.\tact~=Gre", true),
            ("a\teverything\tHello.\tact^=Gre", true),
            ("a\teverything\tHello.\tact!~=Gre", false),
            ("a\teverything\tHello.\tact!^=Gre", false),
            ("a\teverything\tHello.\t?qty^=Some", true),
        ] {
            assert_eq!(line(row).1, want, "{row}");
        }
    }

    #[test]
    fn a_malformed_row_is_an_error_line_and_never_a_panic() {
        for row in ["only\tthree\tcolumns", "m\tnowhere\tHello.\tact=Greet", "m\teverything\tHello.\tbogus=1", "m\teverything\tHello.\tno equals", "m\teverything\tHello.\t", "\teverything\tHello.\tact"] {
            let (l, ok) = line(row);
            assert!(!ok && l.contains(" | FAIL | "), "{row}: {l}");
        }
        assert!(line("m\teverything\tHello.\tbogus=1").0.contains("unknown key"));
        assert!(line("only\tthree\tcolumns").0.contains("malformed"));
    }

    #[test]
    fn a_file_skips_comments_and_the_header_and_counts_failures() {
        let text = "id\tcontext\tline\texpect\n# a comment\n\nok#1\teverything\tHello.\tact=Greet\nbad#1\teverything\tHello.\tact=Thank\n";
        let (lines, failed) = file_lines("f.tsv", text);
        assert_eq!((lines.len(), failed), (2, 1));
        assert!(lines[0].starts_with("ok#1 | ok | "), "{}", lines[0]);
        assert!(lines[1].starts_with("bad#1 | FAIL | "), "{}", lines[1]);
    }

    #[test]
    fn the_roles_reader_and_the_other_line_keys_work() {
        let (l, ok) = line("r#1\teverything\tIs it winter?\treader=roles;act=AskIf;pred=Be;same:act=Is it winter?;roles=some");
        assert!(ok, "{l}");
        assert!(line("r#2\teverything\tHello.\tsame:act=Is it winter?").0.contains("differs from"));
    }
}
