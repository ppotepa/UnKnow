//! The mode of each family of answers, as data (packet P31c), so a family can be taken back without a code change.
//!
//! `Legacy`: the family is not asked; the older answers say the line. `Observe`: the new answer is made and recorded for
//! the lab, and the older one is said. `Selected`: the new answer is said, as it is today. The default is `Selected` for
//! every family, so a run that names nothing is the run from before. The table is a plain array over the families in
//! their order of asking: `Copy`, ordered, no map. It is not part of any hash: the modes decide which answer is said, not
//! what the world holds, and `Observe` writes only into the lab's trace.
//!
//! The lab scene sets `/families`, a copy kept by `Chat` and passed to `Trade`. `Organic` itself is `Copy` and compared, but its fields
//! are all off by default and are saved by name, so a table that is on by default does not belong in it.

use std::fmt;

/// What the town does with the answer of one family.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(crate) enum Mode {
    /// Not asked: the older answers say the line.
    Legacy,
    /// Asked and recorded; the older answer is said.
    Observe,
    /// Asked and said.
    Selected,
}

/// The families of answers `families::answer` asks, in the order it asks them; then the two it does not ask itself: the
/// sources of a claim (the forms `Held` and `DisputeMatter`) and the exchange of goods (`buying::answer`), which the
/// reply reads through `Modes::get` where it calls them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Family {
    Going,
    Caring,
    Common,
    Social,
    Quarrels,
    Owing,
    Ways,
    Sources,
    Exchange,
    /// Questions about the one asked, answered by the one query (`answers::query`, docs/lingua.md 22.16); only with `basis`.
    Own,
    /// Questions about other people, answered by the one query; only with `basis`.
    People,
    /// The other families of Z6b: where, what is going on, the time, what is held, plans; and the canon (`answers::canon`). Their
    /// questions are answered by their older arms; the mode is the lab's handle, and each arm that answers names its basis.
    Place,
    News,
    Time,
    Holdings,
    Plans,
    Canon,
}

/// What is known of one family, in one place: its place in the order, its name and whether `families::answer_traced`
/// itself asks it on an event. The other families are asked by their own entries (the forms, `buying::answer`, the query),
/// where the reply reads their mode through `Modes::get`. The order is the order of the enum and of the asking; it is not
/// sorted by name, because the order of asking decides which family answers first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Meta {
    pub family: Family,
    pub name: &'static str,
    /// Asked by `answer_traced` on an event, in the order of this table.
    pub asked: bool,
}

const fn meta(family: Family, name: &'static str, asked: bool) -> Meta {
    Meta { family, name, asked }
}

impl Family {
    /// How many families there are.
    pub(crate) const COUNT: usize = 17;
    /// How many of them `answer_traced` asks itself.
    pub(crate) const ASKED_COUNT: usize = 7;

    /// Every family once, in the order of the enum (the index of a family is its discriminant).
    pub(crate) const META: [Meta; Family::COUNT] = [
        meta(Family::Going, "going", true),
        meta(Family::Caring, "caring", true),
        meta(Family::Common, "common", true),
        meta(Family::Social, "social", true),
        meta(Family::Quarrels, "quarrels", true),
        meta(Family::Owing, "owing", true),
        meta(Family::Ways, "ways", true),
        meta(Family::Sources, "sources", false),
        meta(Family::Exchange, "exchange", false),
        meta(Family::Own, "own", false),
        meta(Family::People, "people", false),
        meta(Family::Place, "place", false),
        meta(Family::News, "news", false),
        meta(Family::Time, "time", false),
        meta(Family::Holdings, "holdings", false),
        meta(Family::Plans, "plans", false),
        meta(Family::Canon, "canon", false),
    ];

    /// The families in the order of the enum, read from `META`.
    pub(crate) const ALL: [Family; Family::COUNT] = {
        let mut out = [Family::Going; Family::COUNT];
        let mut i = 0;
        while i < Family::COUNT {
            assert!(Family::META[i].family as usize == i, "META must follow the order of the enum");
            out[i] = Family::META[i].family;
            i += 1;
        }
        out
    };

    /// The families `families::answer` asks on an event, in its order, read from `META`.
    pub(crate) const ASKED: [Family; Family::ASKED_COUNT] = {
        let mut out = [Family::Going; Family::ASKED_COUNT];
        let (mut i, mut j) = (0, 0);
        while i < Family::COUNT {
            if Family::META[i].asked {
                out[j] = Family::META[i].family;
                j += 1;
            }
            i += 1;
        }
        assert!(j == Family::ASKED_COUNT, "ASKED_COUNT must count the asked families of META");
        out
    };

    /// The names in the order of the enum, read from `META`.
    pub(crate) const NAMES: [&'static str; Family::COUNT] = {
        let mut out = [""; Family::COUNT];
        let mut i = 0;
        while i < Family::COUNT {
            out[i] = Family::META[i].name;
            i += 1;
        }
        out
    };

    pub fn name(self) -> &'static str {
        Self::META[self as usize].name
    }

    /// Whether `answer_traced` asks this family itself on an event.
    pub(crate) fn asked(self) -> bool {
        Self::META[self as usize].asked
    }

    /// The family of a name, exact (no case folding, no trimming); `None` for any other string.
    pub(crate) fn from_name(s: &str) -> Option<Family> {
        Self::META.iter().find(|m| m.name == s).map(|m| m.family)
    }
}

impl Mode {
    /// Every mode once, from the one that asks least to the one that says the answer.
    pub(crate) const ALL: [Mode; 3] = [Mode::Legacy, Mode::Observe, Mode::Selected];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Mode::Legacy => "legacy",
            Mode::Observe => "observe",
            Mode::Selected => "selected",
        }
    }

    /// The mode of a name, exact; `None` for any other string.
    pub(crate) fn from_name(s: &str) -> Option<Mode> {
        Self::ALL.into_iter().find(|m| m.name() == s)
    }
}

/// The mode of every family.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Modes([Mode; Family::COUNT]);

impl Default for Modes {
    fn default() -> Self {
        Self::SELECTED
    }
}

impl Modes {
    pub(crate) const SELECTED: Self = Self([Mode::Selected; Family::COUNT]);
    pub(crate) const LEGACY: Self = Self([Mode::Legacy; Family::COUNT]);

    pub(crate) fn get(&self, family: Family) -> Mode {
        self.0[family as usize]
    }

    pub(crate) fn with(mut self, family: Family, mode: Mode) -> Modes {
        self.0[family as usize] = mode;
        self
    }

    /// The value of `/families`: `all=legacy`, or `family=mode` pairs joined by commas (`going=legacy,ways=observe`),
    /// the later naming of a family over the earlier. `all` sets every family before the pairs after it.
    pub fn parse(list: &str) -> Result<Modes, String> {
        let mut modes = Modes::default();
        for part in list.split(',').filter(|p| !p.is_empty()) {
            let (name, mode) = part.split_once('=').ok_or_else(|| format!("/families {part}: use family=mode"))?;
            let mode = Mode::from_name(mode).ok_or_else(|| format!("unknown mode {mode}; use legacy, observe or selected"))?;
            if name == "all" {
                modes = Modes([mode; Family::COUNT]);
            } else {
                let family = Family::from_name(name)
                    .ok_or_else(|| format!("unknown family {name}; use all or any of {}", Family::NAMES.join(", ")))?;
                modes = modes.with(family, mode);
            }
        }
        Ok(modes)
    }

    /// The families that are not `Selected`, with their modes, in order: what a saved option or the lab prints.
    pub(crate) fn changed(&self) -> impl Iterator<Item = (Family, Mode)> + '_ {
        Family::ALL.into_iter().map(|f| (f, self.get(f))).filter(|&(_, m)| m != Mode::Selected)
    }
}

impl fmt::Display for Modes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for (family, mode) in self.changed() {
            write!(f, "{}{}={}", if first { "" } else { "," }, family.name(), mode.name())?;
            first = false;
        }
        if first { write!(f, "selected")?; }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_family_is_listed_once_in_the_order_of_the_enum() {
        assert_eq!(Family::META.len(), Family::COUNT);
        for (i, m) in Family::META.iter().enumerate() {
            assert_eq!(m.family as usize, i, "{}", m.name);
            assert_eq!(Family::ALL[i], m.family);
            assert_eq!(Family::NAMES[i], m.name);
        }
        let mut names: Vec<&str> = Family::NAMES.to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Family::COUNT, "a name is used by two families");
    }

    #[test]
    fn names_and_indexes_go_both_ways() {
        for (i, f) in Family::ALL.into_iter().enumerate() {
            assert_eq!(f.name(), Family::NAMES[i]);
            assert_eq!(Family::from_name(f.name()), Some(f));
            assert_eq!(Family::ALL[f as usize], f);
        }
        for m in Mode::ALL {
            assert_eq!(Mode::from_name(m.name()), Some(m));
        }
        assert_eq!(Mode::ALL.map(|m| m as usize), [0, 1, 2]);
    }

    #[test]
    fn the_asked_families_are_the_first_seven_in_their_order() {
        assert_eq!(Family::ASKED.len(), 7);
        let flagged: Vec<Family> = Family::ALL.into_iter().filter(|f| f.asked()).collect();
        assert_eq!(flagged, Family::ASKED.to_vec());
        assert_eq!(Family::ASKED[0], Family::Going);
        assert_eq!(Family::ASKED[6], Family::Ways);
        // The order is the order of asking, not an alphabetical one.
        assert_ne!(Family::ASKED.map(Family::name), { let mut n = Family::ASKED.map(Family::name); n.sort_unstable(); n });
    }

    #[test]
    fn unknown_values_name_nothing() {
        for s in ["", " ", "Going", "GOING", " going", "going ", "going,ways", "all", "selected", "unknown"] {
            assert_eq!(Family::from_name(s), None, "{s:?}");
        }
        for s in ["", "Legacy", "OBSERVE", " selected", "all", "going"] {
            assert_eq!(Mode::from_name(s), None, "{s:?}");
        }
    }

    #[test]
    fn the_default_table_selects_every_family_and_the_legacy_one_none() {
        for f in Family::ALL {
            assert_eq!(Modes::default().get(f), Mode::Selected);
            assert_eq!(Modes::SELECTED.get(f), Mode::Selected);
            assert_eq!(Modes::LEGACY.get(f), Mode::Legacy);
        }
        assert_eq!(Modes::default().changed().count(), 0);
        assert_eq!(Modes::LEGACY.changed().count(), Family::COUNT);
    }

    #[test]
    fn parse_takes_the_later_naming_and_lets_all_reset_the_earlier_ones() {
        let m = Modes::parse("going=legacy,ways=observe,going=observe").unwrap();
        assert_eq!((m.get(Family::Going), m.get(Family::Ways), m.get(Family::Caring)), (Mode::Observe, Mode::Observe, Mode::Selected));
        let m = Modes::parse("going=legacy,all=observe,ways=selected").unwrap();
        assert_eq!((m.get(Family::Going), m.get(Family::Ways), m.get(Family::Canon)), (Mode::Observe, Mode::Selected, Mode::Observe));
        assert_eq!(Modes::parse("").unwrap(), Modes::default());
        assert_eq!(Modes::parse("all=legacy").unwrap(), Modes::LEGACY);
    }

    #[test]
    fn parse_refuses_an_unknown_family_or_mode_and_a_part_without_a_mode() {
        assert!(Modes::parse("goings=legacy").unwrap_err().contains("unknown family goings"));
        assert!(Modes::parse("going=quiet").unwrap_err().contains("unknown mode quiet"));
        assert!(Modes::parse("going").unwrap_err().contains("use family=mode"));
        // One bad part spoils the whole list: nothing half-applied.
        assert!(Modes::parse("going=legacy,nobody=legacy").is_err());
    }

    #[test]
    fn what_is_printed_is_read_back_for_every_family_and_mode() {
        for f in Family::ALL {
            for m in [Mode::Legacy, Mode::Observe] {
                let table = Modes::default().with(f, m);
                assert_eq!(table.to_string(), format!("{}={}", f.name(), m.name()));
                assert_eq!(Modes::parse(&table.to_string()).unwrap(), table);
            }
        }
        // The default table prints as the word `selected`, which `parse` does not take as a list.
        assert_eq!(Modes::default().to_string(), "selected");
        assert_eq!(Modes::LEGACY.to_string().split(',').count(), Family::COUNT);
    }
}
