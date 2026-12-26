//! The meaning a recipe gives a parse, completed with what only the line's context and its modal say: the act of the speaker's own
//! deed, the place "here" and "there" stand for, and whether the listener knows the words of a general clause.

use super::acts::{favour, taken_up};
use super::bind::{lower, recipe, Lowered, Recipe};
use super::classes::Word;
use super::meaning::{fill_line, stands};
use crate::english::reference::Kind;
use crate::english::LanguageContext;
use crate::mcl::{self, legend, Ent, Message, Node, Role};
use grammar::{Grammar, Parse, Tree};

/// The message of the parse by the recipe, or why there is none.
pub(super) fn message(recipe: &Recipe, tree: &Tree, words: &[Word], cx: &LanguageContext) -> Lowered {
    let m = match lower(recipe, tree, words) {
        Lowered::Meaning(m) => m,
        none => return none,
    };
    // under a modal the clause of the speaker's own deed promises, offers or refuses it
    let m = match (recipe.modal(tree, words), fill_line("{S}", tree, words)) {
        // "I would not blame you.": what would be is told, and binds nobody
        _ if m.act == mcl::Act::Assert && recipe.supposes(tree, words) => m,
        (Some(modal), Some(who)) if m.act == mcl::Act::Assert => taken_up(&m, modal, &[who]).unwrap_or(m),
        // "Would you ever leave the town?": whether it would be so at any time is asked, and no favour
        (Some(_), _) if m.act == mcl::Act::AskIf && !words.iter().any(|w| w.text == "ever") => favour(m),
        _ => m,
    };
    let m = super::tables::tidied(m, words);
    if !recipe.binds_clause() {
        return Lowered::Meaning(m);
    }
    let m = placed(m, words, cx);
    // a word the listener does not know is a gap, which the older readers show
    if stands(&m, cx) { Lowered::Meaning(m) } else { Lowered::NoMatch }
}

/// Whether a general clause itself gives the message of the parse to this listener. It then bound every word or refused, so no word of
/// it is a gap.
pub(super) fn bound(g: &Grammar, p: &Parse, words: &[Word], cx: &LanguageContext) -> bool {
    let recipe = recipe(&g.constructions()[p.construction]);
    matches!(&*recipe, Ok(Some(r)) if r.binds_clause() && matches!(message(r, &p.tree, words, cx), Lowered::Meaning(_)))
}

/// The message with the place "here" or "there" stands for in the talk, where the context has one.
fn placed(mut m: Message, words: &[Word], cx: &LanguageContext) -> Message {
    let mut said = words.iter().filter(|w| matches!(w.text.as_str(), "here" | "there"));
    let (Some(word), None) = (said.next(), said.next()) else { return m };
    let mentioned = || cx.mentions.iter().filter(|x| x.kind == Kind::Place && x.id.is_some());
    let place = if word.text == "here" {
        cx.here
    } else {
        // a named place over a kind of place
        mentioned().find(|x| x.concept != crate::concepts::Concept::Place).or_else(|| mentioned().next()).and_then(|x| x.id)
    };
    let (Some(place), Some(Node::Ev { concept, roles, .. })) = (place, m.nodes.first()) else { return m };
    let goal = legend::signature(*concept).needs.iter().any(|need| need.contains(&Role::Goal));
    let role = if goal { Role::Goal } else { Role::Place };
    let Some(at) = roles.iter().find(|(r, _)| *r == role).map(|(_, id)| usize::from(id.0)) else { return m };
    if m.nodes.get(at) == Some(&Node::En(Ent::Unknown)) {
        m.nodes[at] = Node::En(Ent::Place(place));
    }
    m
}
