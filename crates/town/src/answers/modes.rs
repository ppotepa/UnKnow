//! The mode of each family of answers, as data (packet P31c), so a family can be taken back without a code change.
//!
//! `Legacy`: the family is not asked; the older answers say the line. `Observe`: the new answer is made and recorded for
//! the lab, and the older one is said. `Selected`: the new answer is said, as it is today. The default is `Selected` for
//! every family, so a run that names nothing is the run from before. The table is a plain array over the families in
//! their order of asking: `Copy`, ordered, no map. It is not part of any hash: the modes decide which answer is said, not
//! what the world holds, and `Observe` writes only into the lab's trace.
//!
//! The road of `Organic` (profile, then `Chat`, then `Trade`) is followed beside it: a `--families` option next to
//! `--organic`, a copy kept by `Chat`, and one field of `Trade`. `Organic` itself is `Copy` and compared, but its fields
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
pub(crate) enum Family {
    Going,
    Caring,
    Common,
    Social,
    Quarrels,
    Owing,
    Ways,
    Sources,
    Exchange,
}

impl Family {
    pub(crate) const ALL: [Family; 9] = [
        Family::Going, Family::Caring, Family::Common, Family::Social, Family::Quarrels,
        Family::Owing, Family::Ways, Family::Sources, Family::Exchange,
    ];

    /// The families `families::answer` asks on an event, in its order.
    pub(crate) const ASKED: [Family; 7] = [
        Family::Going, Family::Caring, Family::Common, Family::Social, Family::Quarrels, Family::Owing, Family::Ways,
    ];

    pub(crate) const NAMES: [&'static str; 9] =
        ["going", "caring", "common", "social", "quarrels", "owing", "ways", "sources", "exchange"];

    pub(crate) fn name(self) -> &'static str {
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
pub(crate) struct Modes([Mode; 9]);

impl Default for Modes {
    fn default() -> Self {
        Modes([Mode::Selected; 9])
    }
}

impl Modes {
    pub(crate) fn get(&self, family: Family) -> Mode {
        self.0[family as usize]
    }

    pub(crate) fn with(mut self, family: Family, mode: Mode) -> Modes {
        self.0[family as usize] = mode;
        self
    }

    /// The value of `--families`: `all=legacy`, or `family=mode` pairs joined by commas (`going=legacy,ways=observe`),
    /// the later naming of a family over the earlier. `all` sets every family before the pairs after it.
    pub(crate) fn parse(list: &str) -> Result<Modes, String> {
        let mut modes = Modes::default();
        for part in list.split(',').filter(|p| !p.is_empty()) {
            let (name, mode) = part.split_once('=').ok_or_else(|| format!("--families {part}: use family=mode"))?;
            let mode = Mode::from_name(mode).ok_or_else(|| format!("unknown mode {mode}; use legacy, observe or selected"))?;
            if name == "all" {
                modes = Modes([mode; 9]);
            } else {
                let family = Family::from_name(name)
                    .ok_or_else(|| format!("unknown family {name}; use all or any of {}", Family::NAMES.join(", ")))?;
                modes = modes.with(family, mode);
            }
        }
        Ok(modes)
    }

    /// The modes among a program's arguments: every family `Selected` when `--families` is not given.
    pub(crate) fn from_args(args: &[String]) -> Result<Modes, String> {
        match args.iter().position(|a| a == "--families") {
            None => Ok(Modes::default()),
            Some(i) => Modes::parse(args.get(i + 1).ok_or("Missing value for --families")?),
        }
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
