//! `readers FILE`: which reader reads each line of a file, and what it says, in the present order and with the constructions
//! before the older readers. A line only an older reader reads is listed with why the constructions that fit it do not.

use std::path::PathBuf;

use lingua::english::read::{graph_first, reader_of, set_graph_first, set_hold_back};
use lingua::english::{graph, peel, set_worldgraph, Engine, LanguageContext, LanguageEngine};

/// The file named by the options, given once.
pub fn parse(options: &[String]) -> Result<PathBuf, String> {
    match options {
        [file] if !file.starts_with("--") => Ok(PathBuf::from(file)),
        _ => Err("readers needs one FILE with a line of talk on each line".to_string()),
    }
}

/// The report: a tab between line, reader now, message now, reader with the constructions first, its message, and why.
pub fn text(lines: &str) -> String {
    let cx = LanguageContext::everything();
    let one = |line: &str| {
        let read = Engine.analyze(line, &cx);
        let message = read
            .readings
            .first()
            .filter(|_| read.unknown.is_empty() && read.unsupported.is_none())
            .map_or("-".to_string(), |r| lingua::english::speech::heard(r).0.spell());
        (reader_of(line, &cx), message)
    };
    // as the game reads
    peel::set_peel(true);
    set_worldgraph(true);
    set_hold_back(true);
    let mut out = String::from("line\tnow\tmessage\tfirst\tmessage first\twhy\n");
    for line in lines.lines().map(str::trim).filter(|l| !l.is_empty()) {
        // the present order is the switch as it stands: it is put back, so that every line is read as the first was
        let was = graph_first();
        let now = one(line);
        set_graph_first(true);
        let first = one(line);
        set_graph_first(was);
        let older = first.0.starts_with("fallback:") || first.1 == "-";
        let why = if !older {
            String::new()
        } else {
            let all: Vec<String> = graph::why::reasons(line, &cx).into_iter().map(|(name, why)| format!("{name}: {why}")).collect();
            if all.is_empty() { "no construction fits".to_string() } else { all.join(" | ") }
        };
        out.push_str(&format!("{line}\t{}\t{}\t{}\t{}\t{why}\n", now.0, now.1, first.0, first.1));
    }
    out
}

/// Prints the report of the file; the exit code is 2 when the file cannot be read.
pub fn run(file: &std::path::Path) -> i32 {
    match std::fs::read_to_string(file) {
        Ok(lines) => {
            print!("{}", text(&lines));
            0
        }
        Err(e) => {
            eprintln!("read {}: {e}", file.display());
            2
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_line_has_its_reader_in_both_orders() {
        let out = super::text("Where is the inn?\n");
        let row: Vec<&str> = out.lines().nth(1).expect("a row").split('\t').collect();
        assert_eq!(row.len(), 6, "{out}");
        assert!(!row[3].starts_with("fallback:"), "{out}");
    }
}
