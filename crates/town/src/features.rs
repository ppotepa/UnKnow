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
    /// A resident keeps a personal memory of events in one format (docs/lingua.md section 19).
    pub memory: bool,
    /// A line cut short is asked about by its open slot, an unknown word by the class of its slot (docs/lingua.md section 20.7).
    pub grammar: bool,
    /// A line of the player's is answered for what it means, by rules over its message (docs/lingua.md section 20.7).
    pub intent: bool,
    /// Residents hold beliefs about what lies beyond the town, and judge how likely a telling is (docs/lingua.md section 22.16).
    pub canon: bool,
    /// What is promised in talk binds: a duty is kept, settled and asked about (docs/lingua.md section 22.16).
    pub norms: bool,
    /// A resident learns words and ways of asking from the one it talks with (docs/lingua.md section 22.16).
    pub learning: bool,
    /// Every part of an answer that states something carries what it rests on (docs/lingua.md section 22.16).
    pub basis: bool,
    /// The graph of the world's concepts (`crates/worldgraph`, `world/`) is asked as well: a telling is weighed against the
    /// kinds it speaks of, a taught word may be a kind of any entry, and the questions about work are answered from the
    /// frames (step C3 to C8 of CONCEPTS/docs/WIRING.md). Turned on by its name and by `all` (the owner's order of
    /// 2026-12-19, see [`Organic::all`]); `none` and an absent `--organic` leave it off.
    pub worldgraph: bool,
    /// The player's words of talk ("so", a name, "then", "usually") are taken off the line before it is read, and a habit and
    /// "Who are you?" have answers of their own (docs/lingua.md section 22.18).
    pub peel: bool,
    /// Every understood line is appraised (what wrong it tells of, whose, how grave, whether it is news) and the reply and the bond
    /// follow from that (docs/overmind.md, `appraise.rs`).
    pub appraise: bool,
    /// A reply may end with one move of the resident's own: a question back, a tie, something related (`reply/own_move.rs`).
    pub initiative: bool,
    /// One order is held through a talk, with its good, measure and count (`sale_order.rs`).
    pub orders: bool,
    /// A line with no reading is answered from what was caught of it (`salvage.rs`).
    pub salvage: bool,
}

impl Organic {
    /// The names `--organic` takes, in the order of the fields.
    pub const NAMES: [&'static str; 27] = [
        "overhear", "episodes", "turns", "native-vocab", "idiolect", "ladder", "repair", "deceit", "presume", "infer",
        "wide-memory", "focus", "listening", "synonyms", "memory", "grammar", "intent",
        "canon", "norms", "learning", "basis", "worldgraph", "peel",
        "appraise", "initiative", "orders", "salvage",
    ];

    /// Which switches the group-talk paths read (R5 card B06A): `overhear` (a third party keeps only the words its own
    /// ear caught, `speech/route.rs`), `turns` (open questions and who waits on whom, `turns.rs`), `listening` and
    /// `memory` (per-member attention and what a member remembers of a talk). The floor (`floor.rs`) and its look
    /// (`floor/life.rs`) run in organic mode whatever the switches; `Life::group_turn` (`conversation.rs`) is the
    /// legacy control and returns early in organic mode.
    ///
    /// Every feature on, `worldgraph` too (the owner turned it on, 2026-12-19): the recorded results of the `full` profile
    /// are to be recorded again with it.
    pub const fn all() -> Organic {
        Organic {
            overhear: true, episodes: true, turns: true, native_vocab: true, idiolect: true,
            ladder: true, repair: true, deceit: true, presume: true, infer: true,
            wide_memory: true, focus: true, listening: true, synonyms: true, memory: true,
            grammar: true, intent: true, canon: true, norms: true, learning: true, basis: true,
            worldgraph: true, peel: true, appraise: true, initiative: true, orders: true, salvage: true,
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
            "memory" => &mut self.memory,
            "grammar" => &mut self.grammar,
            "intent" => &mut self.intent,
            "canon" => &mut self.canon,
            "norms" => &mut self.norms,
            "learning" => &mut self.learning,
            "basis" => &mut self.basis,
            "worldgraph" => &mut self.worldgraph,
            "peel" => &mut self.peel,
            "appraise" => &mut self.appraise,
            "initiative" => &mut self.initiative,
            "orders" => &mut self.orders,
            "salvage" => &mut self.salvage,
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

    /// The enabled names in a stable order, suitable for a saved option.
    pub fn enabled_names(mut self) -> impl Iterator<Item = &'static str> {
        Self::NAMES.into_iter().filter(move |name| self.field(name).is_some_and(|on| *on))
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
        assert!(two.overhear && two.deceit && !two.episodes && !two.infer && !two.memory);
        assert!(Organic::parse("memory").unwrap().memory);
        let two = Organic::parse("grammar,intent").unwrap();
        assert!(two.grammar && two.intent && !two.memory && !two.overhear && !two.repair);
        let e = Organic::parse("overhear,loud").unwrap_err();
        assert!(e.contains("loud") && e.contains("native-vocab"), "{e}");
        // Every name sets its own field, and together they are all of them, `worldgraph` and `peel` included.
        assert_eq!(Organic::parse(&Organic::NAMES.join(",")), Ok(Organic::all()));
    }

    #[test]
    fn the_graph_of_the_world_is_on_by_its_name_and_by_all_and_off_by_default() {
        assert!(!Organic::default().worldgraph && Organic::all().worldgraph);
        assert!(Organic::parse("worldgraph").unwrap().worldgraph);
        let only = Organic::parse("worldgraph").unwrap();
        assert_eq!(only.enabled_names().collect::<Vec<_>>(), ["worldgraph"]);
        assert!(Organic::all().enabled_names().any(|n| n == "worldgraph"));
        assert_eq!(Organic::all().enabled_names().count(), Organic::NAMES.len());
        assert_eq!(Organic::NAMES.len(), 27);
        // The newest names are the last ones, so the saved options that do not have them read as before.
        assert_eq!(Organic::NAMES[21..], ["worldgraph", "peel", "appraise", "initiative", "orders", "salvage"]);
        let only = Organic::parse("peel").unwrap();
        assert!(only.peel && !only.worldgraph && !Organic::default().peel);
    }

    #[test]
    fn each_name_sets_only_its_own_field_in_the_order_of_names() {
        // `NAMES` order is the emission order of `enabled_names`; every name alone enables exactly itself.
        for name in Organic::NAMES {
            let only = Organic::parse(name).unwrap();
            assert_eq!(only.enabled_names().collect::<Vec<_>>(), [name], "{name}");
            assert_ne!(only, Organic::all(), "{name}");
        }
        assert_eq!(Organic::all().enabled_names().collect::<Vec<_>>(), Organic::NAMES);
        assert_eq!(Organic::default().enabled_names().count(), 0);
    }

    #[test]
    fn nothing_is_on_without_the_option() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(Organic::from_args(&args(&["--seed", "1"])), Ok(Organic::default()));
        assert_eq!(Organic::from_args(&args(&["--organic", "turns"])).map(|o| o.turns), Ok(true));
        assert!(Organic::from_args(&args(&["--organic"])).is_err());
    }

    #[test]
    fn the_full_set_turns_every_switch_on_and_the_default_and_none_turn_none_on() {
        // Read from the derived `Debug`, so a field added without a name in `NAMES` or in `all()` is caught here, not by luck.
        let all = format!("{:?}", Organic::all());
        assert!(all.contains("true") && !all.contains("false"), "a switch of the full set is off: {all}");
        let none = format!("{:?}", Organic::parse("none").unwrap());
        assert!(none.contains("false") && !none.contains("true"), "a switch of none is on: {none}");
        assert_eq!(Organic::all().enabled_names().count(), all.matches("true").count(), "every field has a name");
        // One name never switches on another: the names are asked for apart, as the full profile and a single switch are.
        for name in Organic::NAMES {
            assert_eq!(format!("{:?}", Organic::parse(name).unwrap()).matches("true").count(), 1, "{name}");
        }
    }
}
