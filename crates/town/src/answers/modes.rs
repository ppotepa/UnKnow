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
    /// Questions about the one asked, answered by the one query (`answers::query`, docs/lingua.md#contracts-of-reading); only with `basis`.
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

impl Family {
    pub(crate) const ALL: [Family; 17] = [
        Family::Going, Family::Caring, Family::Common, Family::Social, Family::Quarrels,
        Family::Owing, Family::Ways, Family::Sources, Family::Exchange, Family::Own, Family::People,
        Family::Place, Family::News, Family::Time, Family::Holdings, Family::Plans, Family::Canon,
    ];

    /// The families `families::answer` asks on an event, in its order.
    pub(crate) const ASKED: [Family; 7] = [
        Family::Going, Family::Caring, Family::Common, Family::Social, Family::Quarrels, Family::Owing, Family::Ways,
    ];

    pub(crate) const NAMES: [&'static str; 17] =
        ["going", "caring", "common", "social", "quarrels", "owing", "ways", "sources", "exchange", "own", "people", "place", "news", "time", "holdings", "plans", "canon"];

    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    pub(crate) fn from_name(s: &str) -> Option<Family> {
        Self::NAMES.iter().position(|n| *n == s).map(|i| Self::ALL[i])
    }
}

impl Mode {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Mode::Legacy => "legacy",
            Mode::Observe => "observe",
            Mode::Selected => "selected",
        }
    }

    pub(crate) fn from_name(s: &str) -> Option<Mode> {
        [Mode::Legacy, Mode::Observe, Mode::Selected].into_iter().find(|m| m.name() == s)
    }
}

/// The mode of every family.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Modes([Mode; 17]);

impl Default for Modes {
    fn default() -> Self {
        Self::SELECTED
    }
}

impl Modes {
    pub(crate) const SELECTED: Self = Self([Mode::Selected; 17]);
    pub(crate) const LEGACY: Self = Self([Mode::Legacy; 17]);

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
                modes = Modes([mode; 17]);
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
