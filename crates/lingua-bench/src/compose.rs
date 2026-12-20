//! The worked examples of `docs/mcl-examples.txt`, parsed and composed into English.

use super::*;

/// One message of `docs/mcl-examples.txt`: a line of an E block, or a `say` of an answer block.
pub struct Example {
    /// `E01` for an example line, `A01.2` for the second `say` of answer A01.
    pub id: String,
    pub msg: Message,
    /// The English of the example, or `-` when the block gives none.
    pub english: String,
    pub composed: Result<String, Gap>,
}

/// Sex for pronouns: odd person ids are men, even ids women (as the constructions' own tests).
/// The world's names: the speaker of the worked answers is Tomas (A08).
fn name(e: &Ent) -> Option<String> {
    (*e == Ent::Speaker).then(|| "Tomas".to_string())
}

fn sex(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

const STYLE: Style = Style { contract: true };

/// The messages of `docs/mcl-examples.txt` in file order: each `mcl:` line of an E block and
/// each `say` of an answer block, with the English of its block.
pub(crate) fn examples(text: &str) -> io::Result<Vec<Example>> {
    let mut out = Vec::new();
    let (mut block, mut english, mut k) = (String::new(), String::from("-"), 0);
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("# ") {
            block = rest.split_whitespace().next().unwrap_or("").to_string();
            english = String::from("-");
            k = 0;
            continue;
        }
        if let Some(en) = line.strip_prefix("en: ") {
            english = en.to_string();
            continue;
        }
        let (id, body) = if let Some(t) = line.strip_prefix("mcl: ") {
            (block.clone(), t)
        } else if line.trim_start().starts_with("say to:") {
            let Some((_, t)) = line.split_once("msg: ") else { continue };
            k += 1;
            (format!("{block}.{k}"), t)
        } else {
            continue;
        };
        let msg = Message::parse(body).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{id}: {e:?}")))?;
        let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &sex, name: &name };
        let composed = say(&msg, &who, STYLE);
        out.push(Example { id, msg, english: english.clone(), composed });
    }
    Ok(out)
}

pub(crate) fn compose_lines(examples: &[Example]) -> Vec<String> {
    let mut out = Vec::new();
    let (mut composed, mut total) = (0, 0);
    for ex in examples {
        total += 1;
        let said = match &ex.composed {
            Ok(text) => {
                composed += 1;
                text.clone()
            }
            Err(gap) => format!("gap: {gap:?}"),
        };
        out.push(format!("{} | {} | {said} | en: {}", ex.id, ex.msg.spell(), ex.english));
    }
    out.push(format!("composed {composed} of {total} messages"));
    out
}
