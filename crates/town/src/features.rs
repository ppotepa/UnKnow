//! The switches of organic talk (docs/dialogs/organic.md, the owner's request of 2026-12-16).
//!
//! Each feature of organic talk is built behind one switch here, off by default, so that a run
//! that names none is the run from before and no pin moves. `--organic LIST` turns on the named
//! ones (`all`, `none`, or names joined by commas); the `full` profile gives `--organic all`.
//! A feature reads its switch from [`crate::Life::organic`] or from the chat's copy; it adds no
//! option of its own to either binary.

/// Which features of organic talk are on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Organic {
    /// Bystanders keep what they overhear, with what they lost on the way (packet OA).
    pub overhear: bool,
    /// A resident remembers its past conversations (packet OB).
    pub episodes: bool,
    /// A resident goes on without waiting for its turn, and ends a talk itself (packet OC).
    pub turns: bool,
    /// A native resident understands every word of the language (packet OD).
    pub native_vocab: bool,
    /// Each resident has its own way of wording things (packet OD).
    pub idiolect: bool,
    /// A question with no ready answer is met step by step, not with "I don't know." (packet OF).
    pub ladder: bool,
    /// A line not understood is met with a question that names the trouble (packet OF).
    pub repair: bool,
    /// A resident may lie, deny or put the asker off (packet OG).
    pub deceit: bool,
    /// A request that rests on what the asker could not know is challenged (packet OG).
    pub presume: bool,
    /// What a speaker says of their state leads to an offer (packet OH).
    pub infer: bool,
    /// Memory holds any valid legend message and resident knowledge as claims (stage 9).
    pub wide_memory: bool,
    /// One focus and open-question store per talk, with givenness forms (stage 9).
    pub focus: bool,
    /// Dynamic listening level per member, gating sureness, doubt and leave-taking (stage 9).
    pub listening: bool,
    /// Stable personal synonyms chosen per speaker (stage 9).
    pub synonyms: bool,
}

impl Organic {
    /// The names `--organic` takes, in the order of the fields.
    pub const NAMES: [&'static str; 14] = [
        "overhear", "episodes", "turns", "native-vocab", "idiolect", "ladder", "repair", "deceit", "presume", "infer",
        "wide-memory", "focus", "listening", "synonyms",
    ];

    /// Every feature on.
    pub const fn all() -> Organic {
        Organic {
            overhear: true, episodes: true, turns: true, native_vocab: true, idiolect: true,
            ladder: true, repair: true, deceit: true, presume: true, infer: true,
            wide_memory: true, focus: true, listening: true, synonyms: true,
        }
    }

    fn field(&mut self, name: &str) -> Option<&mut bool> {
        Some(match name {
            "overhear" => &mut self.overhear,
            "episodes" => &mut self.episodes,
            "turns" => &mut self.turns,
            "native-vocab" => &mut self.native_vocab,
            "idiolect" => &mut self.idiolect,
            "ladder" => &mut self.ladder,
            "repair" => &mut self.repair,
            "deceit" => &mut self.deceit,
            "presume" => &mut self.presume,
            "infer" => &mut self.infer,
            "wide-memory" => &mut self.wide_memory,
            "focus" => &mut self.focus,
            "listening" => &mut self.listening,
            "synonyms" => &mut self.synonyms,
            _ => return None,
        })
    }

    /// The value of `--organic`: `all`, `none`, or feature names joined by commas.
    pub fn parse(list: &str) -> Result<Organic, String> {
        match list {
            "all" => return Ok(Organic::all()),
            "none" => return Ok(Organic::default()),
            _ => {}
        }
        let mut o = Organic::default();
        for name in list.split(',') {
            match o.field(name) {
                Some(f) => *f = true,
                None => return Err(format!("unknown --organic {name}; use all, none or any of {}", Organic::NAMES.join(", "))),
            }
        }
        Ok(o)
    }

    /// The switches among a program's arguments: nothing on when `--organic` is not given.
    pub fn from_args(args: &[String]) -> Result<Organic, String> {
        match args.iter().position(|a| a == "--organic") {
            None => Ok(Organic::default()),
            Some(i) => Organic::parse(args.get(i + 1).ok_or("Missing value for --organic")?),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_takes_all_none_and_names_and_refuses_an_unknown_one() {
        assert_eq!(Organic::parse("all"), Ok(Organic::all()));
        assert_eq!(Organic::parse("none"), Ok(Organic::default()));
        let two = Organic::parse("overhear,deceit").unwrap();
        assert!(two.overhear && two.deceit && !two.episodes && !two.infer);
        let e = Organic::parse("overhear,loud").unwrap_err();
        assert!(e.contains("loud") && e.contains("native-vocab"), "{e}");
        // Every name sets its own field, and together they are all of them.
        assert_eq!(Organic::parse(&Organic::NAMES.join(",")), Ok(Organic::all()));
    }

    #[test]
    fn nothing_is_on_without_the_option() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(Organic::from_args(&args(&["--seed", "1"])), Ok(Organic::default()));
        assert_eq!(Organic::from_args(&args(&["--organic", "turns"])).map(|o| o.turns), Ok(true));
        assert!(Organic::from_args(&args(&["--organic"])).is_err());
    }
}
