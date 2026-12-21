//! The game's one set of names for what frames refer to (split from converse.rs).

use super::*;

/// The game's one set of names for what frames refer to: people, places,
/// kinds of people (trades), beasts, items and feelings. In speech the player
/// is "the stranger"; in menus and the chronicle, "you".
pub struct Names<'a> {
    pub world: &'a World,
    pub player: PersonId,
    pub style: Style,
    /// The chronicle's short names, for `Style::Log`.
    pub log: Option<&'a crate::journal::Journal>,
    /// What the player knows of people; when set, menus and the player's mind use only known names.
    pub known: Option<&'a crate::known::Known>,
}

impl world::Namer for Names<'_> {
    fn person(&self, id: PersonId) -> String {
        if let (Style::Log, Some(j)) = (self.style, self.log) {
            return j.name(id);
        }
        if let Some(k) = self.known.filter(|k| matches!(self.style, Style::Menu | Style::Mind) && !k.named(id)) {
            if self.world.people.get(id.index()).is_some() {
                return k.describe(self.world, id);
            }
        }
        let full = match self.world.people.get(id.index()) {
            Some(p) => p.name.as_str(),
            None if id == self.player && self.style == Style::Speech => "the stranger",
            None if id == self.player => "you",
            None => "someone",
        };
        match self.style {
            Style::Speech => full.to_string(),
            Style::Mind => full.split(' ').next().unwrap_or(full).to_string(),
            _ => full.split(' ').next().unwrap_or(full).to_lowercase(),
        }
    }

    fn place(&self, id: PlaceId) -> String {
        match self.style {
            Style::Log => format!("p{}", id.0),
            _ => self.world.places.get(id.index()).map_or("somewhere".to_string(), |p| p.name.clone()),
        }
    }

    fn kind(&self, k: u8) -> String {
        world::kind_word(k).to_string()
    }

    fn beast(&self, b: u8) -> String {
        world::beast::word(b).to_string()
    }

    fn item(&self, i: u8) -> String {
        Stuff::ALL.get(i as usize).map_or("thing", |t| t.name()).to_string()
    }

    fn feeling(&self, f: u8) -> String {
        Feeling::from_code(f).word().to_string()
    }
}

impl Names<'_> {
    /// How the player may call someone met: the first name once the face is
    /// tied to it, else what can be seen of them ("a stranger", "a smith").
    pub fn seen(&self, id: PersonId) -> String {
        match self.known {
            Some(k) if id != self.player => k.short_label(self.world, id),
            _ => self.short(id),
        }
    }

    /// A first name, or "you" for the player, for menus.
    pub fn short(&self, id: PersonId) -> String {
        if id == self.player {
            return "you".to_string();
        }
        let name = world::Namer::person(self, id);
        name.split(' ').next().unwrap_or(&name).to_string()
    }

    /// A frame in a few words, for a menu row: the plain sentence with short
    /// names and no closing mark.
    #[cfg(test)]
    pub fn label(&self, c: &Gist, today: u32) -> String {
        self.label_claim(&overmind::claim_of(c), today)
    }

    /// `label`, on a claim.
    pub fn label_claim(&self, c: &Claim, today: u32) -> String {
        let short = Names { style: Style::Menu, ..*self };
        let line = phrase::plain(c, today, &short);
        line.trim_end_matches(['.', '?']).to_string()
    }
}
