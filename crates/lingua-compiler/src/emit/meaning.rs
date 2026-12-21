//! The recipe lines of a construction, and the recipe text of the dialogue (docs/lingua.md 22.22).

use super::lines::field;
use crate::schema::{Direction, Item, Recipe};
use crate::{Diag, Package};

/// The recipe as the fields of a block, in the order of the engine's text: `meaning`, `ignore`, `bind`, `fixed`,
/// `require`, `direction`. A recipe with no head holds a direction only, so it has no `meaning` line.
pub(super) fn fields(r: &Recipe) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = Vec::new();
    if let Some(head) = &r.head {
        out.push(("meaning", head.clone()));
    }
    if !r.ignore.is_empty() {
        out.push(("ignore", r.ignore.join(" ")));
    }
    for b in &r.bind {
        let opt = if b.opt { " opt" } else { "" };
        out.push(("bind", format!("{} <- {} : {}{opt}", b.role, b.from, b.read)));
    }
    for f in &r.fixed {
        out.push(("fixed", format!("{} = {}", f.role, f.value)));
    }
    for q in &r.require {
        let words: Vec<String> = q.words.iter().map(|w| format!("\"{w}\"")).collect();
        let opt = if q.opt { " opt" } else { "" };
        out.push(("require", format!("{} = {}{opt}", q.at, words.join("|"))));
    }
    if let Some(d) = &r.direction {
        let text = match d {
            Direction::Input => "input".to_string(),
            Direction::Output => "output".to_string(),
            Direction::Both => "both".to_string(),
            Direction::Lossy(reason) => format!("lossy {reason}"),
        };
        out.push(("direction", text));
    }
    out
}

/// The recipe text named `name`: a `recipe CONSTRUCTION` block for every construction that has a `meaning`, in the
/// grammars that name it (manifest order) and the order of their items. A recipe with no head cannot be a block,
/// because the engine reads a block by its `meaning` line.
pub(super) fn text(p: &Package, name: &str) -> Result<String, Vec<Diag>> {
    let mut out = String::new();
    let mut diags: Vec<Diag> = Vec::new();
    for g in p.grammars.iter().filter(|g| g.recipes.as_deref() == Some(name)) {
        for (path, file) in &g.files {
            for item in &file.items {
                let Item::Construction(b) = item else { continue };
                let Some(recipe) = &b.meaning else { continue };
                if recipe.head.is_none() {
                    diags.push(Diag {
                        file: path.clone(),
                        line: 0,
                        message: format!("construction {} has a recipe with no head, which the recipe text {name} cannot hold", b.name),
                    });
                    continue;
                }
                out.push_str("recipe ");
                out.push_str(&b.name);
                out.push('\n');
                for (key, value) in fields(recipe) {
                    field(&mut out, key, &value);
                }
            }
        }
    }
    if diags.is_empty() {
        Ok(out)
    } else {
        Err(diags)
    }
}
