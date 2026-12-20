use super::*;

#[test]
fn dev_report() {
    let (read, total) = score(DEV, true);
    assert!(read >= FLOOR, "read {read} of {total}, below the floor {FLOOR}");
}

#[test]
fn dev_is_well_formed() {
    let mut seen = std::collections::BTreeSet::new();
    let mut bad = Vec::new();
    for line in DEV {
        if !known_act(line.act) {
            bad.push(format!("{}: act {}", line.text, line.act));
        }
        if !known_pred(line.pred) {
            bad.push(format!("{}: pred {}", line.text, line.pred));
        }
        if !SETS.contains(&line.set) {
            bad.push(format!("{}: set {}", line.text, line.set));
        }
        if !REPLIES.contains(&line.reply) {
            bad.push(format!("{}: reply {}", line.text, line.reply));
        }
        if line.function.is_empty() || line.construction.is_empty() || line.meaning.is_empty() {
            bad.push(format!("{}: empty field", line.text));
        }
        if !seen.insert(line.text) {
            bad.push(format!("{}: duplicate text", line.text));
        }
    }
    assert!(bad.is_empty(), "malformed lines:\n{}", bad.join("\n"));
}

/// Prints every DEV line as TSV for the chat corpus script (run with --nocapture).
#[test]
fn dev_tsv() {
    for line in DEV {
        println!(
            "DEVTSV\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            line.set, line.function, line.construction, line.text, line.act, line.pred, line.reply
        );
    }
}

#[test]
fn dev_sets_are_large_enough() {
    let mut n: BTreeMap<&str, usize> = BTreeMap::new();
    for line in DEV {
        *n.entry(line.set).or_default() += 1;
    }
    for s in SETS {
        assert!(n.get(s).copied().unwrap_or(0) >= 20, "set {s} has {:?} lines", n.get(s));
    }
    assert!(n["grammar-b2"] + n["grammar-c1"] >= 60);
    assert!(DEV.len() >= 290, "{} lines", DEV.len());
}
