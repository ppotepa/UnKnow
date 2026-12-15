//! Registers, certainty and source as wording (packet 4L9, docs/lingua.md sections 2 and 7.4).
//!
//! A register is how a line is worded, never what it means: plain, warm, curt or polite. The
//! wordings are families of paraphrase, one per register, written as data in the `FAM` rows of
//! docs/lingua-constructions.tsv: `FAM`, the area, `key/register` and the template. The areas:
//! * `act`: the wording of a bare act (its key is the act's name, lower case in the table's
//!   comparison). The plain row is the act's formula; the other registers replace it. The
//!   request and the offer have templates with a slot `{vp}` (the verb phrase: "give me bread").
//! * `certainty`: the hedge of a message that is not sure, with a slot `{cl}` (the clause).
//! * `source`: where the speaker has it from ("I saw that", "{who} told me that"), with `{cl}`
//!   and, for a told source, `{who}`. A source has one row, for the register `all`.
//!
//! The choice is a pure function of the message, the style and the register: no draws, no state.
//! The table is read at compile time (`include_str!`), so the crate reads no file at run time.

use crate::english::Register;
use crate::mcl::Act;

const TABLE: &str = include_str!("../../../../../docs/lingua-constructions.tsv");

/// The name of a register in the table.
pub(super) fn register_name(reg: Register) -> &'static str {
    match reg {
        Register::Plain => "plain",
        Register::Warm => "warm",
        Register::Curt => "curt",
        Register::Polite => "polite",
    }
}

/// One row of a family.
pub(super) struct Row {
    pub area: &'static str,
    pub key: &'static str,
    pub register: &'static str,
    pub template: &'static str,
}

/// The `FAM` rows of the table, in the table's order.
pub(super) fn rows() -> impl Iterator<Item = Row> {
    TABLE.lines().filter_map(|line| {
        let mut f = line.split('\t');
        if f.next()? != "FAM" {
            return None;
        }
        let area = f.next()?;
        let (key, register) = f.next()?.split_once('/')?;
        let template = f.next()?;
        Some(Row { area, key, register, template })
    })
}

/// The template of an area and a key in a register: the register's own row, else the row for all.
pub(super) fn template(area: &str, key: &str, reg: Register) -> Option<&'static str> {
    let own = register_name(reg);
    let mut all = None;
    for r in rows() {
        if r.area == area && r.key.eq_ignore_ascii_case(key) {
            if r.register == own {
                return Some(r.template);
            }
            if r.register == "all" {
                all = Some(r.template);
            }
        }
    }
    all
}

/// The wording of a bare act in a register. The family replaces the formula only where the plain
/// row of the family is that formula, so a greeting "Good morning." is not changed.
pub(super) fn formula(act: Act, plain: &'static str, reg: Register) -> &'static str {
    match template("act", act.name(), Register::Plain) {
        Some(p) if p == plain => template("act", act.name(), reg).unwrap_or(plain),
        _ => plain,
    }
}

/// Puts the slot texts into a template: `{cl}` and `{vp}` take `slot`, `{who}` takes `who`.
pub(super) fn fill(template: &str, slot: &str, who: &str) -> String {
    template.replace("{cl}", slot).replace("{vp}", slot).replace("{who}", who)
}

/// The text of a filled template, as English: contractions where the style asks, a capital "I",
/// the first letter capital and a full stop unless the text ends in a mark already.
pub(super) fn sentence_text(text: &str, contract: bool) -> String {
    let words: Vec<String> = text.split_whitespace().map(str::to_string).collect();
    let words = if contract { crate::english::compose::contract(&words) } else { words };
    let words: Vec<String> = words.into_iter().map(capital_i).collect();
    let mut out = words.join(" ");
    if !out.ends_with(['.', '?', '!']) {
        out.push('.');
    }
    let mut chars = out.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => out,
    }
}

/// "I" is always a capital, alone or at the start of a contraction ("i'm").
fn capital_i(w: String) -> String {
    if w == "i" {
        "I".to_string()
    } else if let Some(rest) = w.strip_prefix("i'") {
        format!("I'{rest}")
    } else {
        w
    }
}
