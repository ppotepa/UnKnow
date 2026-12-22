//! The world written by hand: one entry per concept, words with their part of speech, the link from
//! a trade to its verb, a pack added with no code, the numbers and the names the game's code has, and
//! mistakes named by file and line.

use worldgraph::lexicon::{Lexeme, Pos};
use worldgraph::sample::World;
use worldgraph::source::Source;
use worldgraph::{Graph, Named};

fn core() -> Graph { worldgraph::load(Some(&["core"])).unwrap() }

fn forms(l: &Lexeme) -> String { l.forms().iter().map(|f| f.1.as_str()).collect::<Vec<_>>().join(" | ") }

#[test]
fn a_word_has_its_part_of_speech_and_its_forms() {
    let g = core();
    let read = |form: &str| -> Vec<String> {
        g.words.find(form).iter().map(|h| { let l = g.words.lexeme(h.lexeme); format!("{} {} {:?}{}", l.pos.code(), g.node(l.concept).id, h.form, if h.whole { "" } else { " first-word" }) }).collect()
    };
    // one spelling, two words, two concepts
    assert_eq!(read("cooks"), ["n cook Plural", "v craft_act.cook Third"]);
    assert_eq!(read("promise"), ["v promise Base", "n promise_idea Base"]);
    assert_eq!(read("mill"), ["n mill Base", "v mill_grain Base first-word"]);
    // a noun that is no verb: the blacksmith's work has its own
    assert_eq!(read("blacksmiths"), ["n blacksmith Plural"]);
    assert!(read("blacksmithing").is_empty());
    // forms no rule gives are written in the file
    assert_eq!(read("drank"), ["v drink_ale Past first-word"]);
    assert_eq!(read("wolves"), ["n wolf Plural"]);
    assert_eq!(read("monday"), ["n monday Base"]);
    let verb = |id: &str| forms(g.words.verb(g.look(id).unwrap()).unwrap());
    assert_eq!(verb("bake"), "bake | bakes | baked | baked | baking");
    assert_eq!(verb("go_fishing"), "go fishing | goes fishing | went fishing | gone fishing | going fishing");
    assert_eq!(verb("chop_wood"), "chop wood | chops wood | chopped wood | chopped wood | chopping wood");
    assert_eq!(verb("levy_tax"), "levy tax | levies tax | levied tax | levied tax | levying tax");
    assert_eq!(verb("lie"), "lie | lies | lied | lied | lying");
    assert_eq!(verb("craft_act.dye"), "dye | dyes | dyed | dyed | dyeing");
    assert_eq!(verb("forget"), "forget | forgets | forgot | forgotten | forgetting");
    let noun = |id: &str| forms(g.words.noun(g.look(id).unwrap()).unwrap());
    assert_eq!(noun("tax_collector"), "tax collector | tax collectors");
    assert_eq!(noun("midwife"), "midwife | midwives");
    assert_eq!(noun("flour"), "flour");
    assert_eq!(noun("tongs"), "tongs | tongs");
    assert_eq!(noun("fairy"), "fairy | fairies");
    // every activity has a verb and every other leaf a word: the build stops otherwise
    let count = |p: Pos| g.words.lexemes.iter().filter(|l| l.pos == p).count();
    assert_eq!((count(Pos::Noun), count(Pos::Verb), count(Pos::Adj), count(Pos::Adv), count(Pos::Phrase)), (906, 139, 83, 6, 10));
    for &n in &g.leaves {
        let l = g.words.first(n).unwrap_or_else(|| panic!("{} has no word", g.node(n).id));
        assert_eq!(l.lemma, g.node(n).word);
        assert_eq!(g.node(n).dom == "activity", l.pos == Pos::Verb, "{}", g.node(n).id);
    }
}

#[test]
fn a_trade_leads_to_its_verb() {
    let g = core();
    let w = World::load(&g);
    let n = |id: &str| g.look(id).unwrap();
    let ids = |v: Vec<u16>| v.into_iter().map(|x| g.node(x).id.clone()).collect::<Vec<_>>();
    assert_eq!(g.doer(n("bake")), Some(n("baker")));
    assert_eq!(ids(g.work_of(n("baker"))), ["bake"]);
    assert_eq!(ids(g.work_of(n("blacksmith"))), ["forge", "smelt"]);
    assert_eq!(ids(g.makers(n("flour"))), ["mill_grain"]);
    for (q, a) in [
        ("Who bakes here?", "Ask Ida, the baker."),
        ("What does the baker do?", "The baker bakes bread at the bakery."),
        ("What do you need to bake bread?", "You'll want some flour. Go to the bakery."),
        ("Where does bread come from?", "The baker bakes it at the bakery, from flour."),
        ("Where does flour come from?", "It comes from the miller, who mills grain at the mill."),
        ("Who makes flour?", "Ask Tom, the miller."),
        // the noun and the verb of one spelling are told apart by where they stand
        ("Who cooks here?", "Ask the cook."),
        ("What does the cook do?", "The cook cooks stew."),
        ("What does the blacksmith do?", "The blacksmith forges swords and smelts steel at the smithy."),
        ("Who levies tax?", "Ask the tax collector."),
        ("Where does honey come from?", "It comes from the beekeeper, who keeps bees."),
        ("Who drank ale?", "Ask the drunkard."),
    ] {
        assert_eq!(g.ask(&w, q).as_deref(), Some(a), "{q}");
    }
    assert_eq!(g.ask(&w, "Who glorps here?"), None);
    assert_eq!(g.ask(&w, "What does the ferryman do?"), None, "the core pack has no ferryman");
}

/// `world/packs/demo` is eight entries and eight words written by hand. No code names them.
#[test]
fn a_pack_adds_to_the_world_with_no_code() {
    let (core, g) = (core(), worldgraph::load(None).unwrap());
    let w = World::load(&g);
    assert_eq!((core.nodes.len(), g.nodes.len()), (1116, 1124));
    // what the core says of its own concepts stays; a new activity may add to it: the river is
    // where one ferries
    for (i, n) in core.nodes.iter().enumerate() {
        let m = g.look(&n.id).unwrap();
        for &(f, w) in &n.eff {
            assert_eq!(g.w(m, core.key(f)), w, "{} {}", n.id, core.key(f));
        }
        assert_eq!(g.key_of(m), core.key_of(i as u16), "{}", n.id);
    }
    assert!(g.w(g.look("river").unwrap(), "used:ferry_across") > 0);
    for (q, a) in [
        ("Who ferries here?", "Ask the ferryman."),
        ("What does the ferryman do?", "The ferryman ferries at the river."),
        ("What does the glassblower do?", "The glassblower blows glass at the glassworks."),
        ("What do you need to blow glass?", "You'll want a blowpipe and some sand. Go to the glassworks."),
        ("Where do bottles come from?", "It comes from the glassblower, who blows glass at the glassworks."),
        ("Who blew glass?", "Ask the glassblower."),
    ] {
        assert_eq!(g.ask(&w, q).as_deref(), Some(a), "{q}");
    }
    let readings: Vec<String> = g.words.find("ferries").iter().map(|h| { let l = g.words.lexeme(h.lexeme); format!("{} {} {:?}", l.pos.code(), g.node(l.concept).id, h.form) }).collect();
    assert_eq!(readings, ["n ferry Plural", "v ferry_across Third"]);
    assert_eq!(g.describe(g.look("ferry").unwrap(), 2, &[]), "a big wooden thing that is used for crossing and floats");
    assert_eq!(g.understand("a big wooden thing that floats and is used for crossing").res.first().map(|h| g.node(h.id).id.as_str()), Some("ferry"));
}

#[test]
fn ancestry_uses_canonical_ids_and_participation_is_not_employment() {
    let g = core();
    for (specific, homonym) in [
        ("meat.chicken", "chicken"), ("meat.goose", "goose"), ("craft_act.cook", "cook"),
        ("tree.oak", "oak"), ("crop.wheat", "wheat"), ("daily_act.dress", "dress"),
    ] {
        let subject = g.look(specific).unwrap();
        assert!(g.under(subject, specific));
        assert!(!g.under(subject, homonym), "{specific} is not a subtype of {homonym}");
    }
    let customer = g.look("customer").unwrap();
    assert!(g.w(customer, "does:buy") > 0);
    assert_eq!(g.w(customer, "works_at:market"), 0);
    assert!(g.w(g.look("baker").unwrap(), "works_at:bakery") > 0);
}

/// A fact is written once. What an activity says of its roles is read off it, and a link also
/// describes the concept it starts from.
#[test]
fn a_fact_is_written_once() {
    let g = core();
    let n = |id: &str| g.look(id).unwrap();
    let entry = worldgraph::FILES.iter().find_map(|(_, t)| t.split("\n\n").find(|e| e.lines().next() == Some("baker"))).unwrap();
    assert!(!entry.contains("bakery") && !entry.contains("flour"), "the entry of the baker repeats what `bake` says:\n{entry}");
    for key in ["does:bake", "makes:bread", "uses:flour", "works_at:bakery"] {
        assert!(g.w(n("baker"), key) > 0, "{key}");
    }
    assert!(g.w(n("bakery"), "used:bake") > 0);
    assert!(g.w(n("dragon"), "lives:cave") > 0, "a link describes");
    assert!(g.rels.iter().any(|r| r.a == n("baker") && r.r == "works_at" && r.b == n("bakery")), "and what an activity gives is a link too");
}

/// What a saved game holds is made from the name, so no entry put before another moves it.
#[test]
fn a_number_does_not_move() {
    use worldgraph::source::key;
    let g = core();
    assert_eq!(key(""), 0x811c_9dc5);
    assert_eq!(key("a"), 0xe40c_292c);
    for i in 0..g.nodes.len() as u16 {
        assert_eq!(g.by_key(g.key_of(i)), Some(i));
    }
    assert_eq!(g.by_key(1), None);
    let renamed = ENTRIES.replace("baker\n  is: person", "baker\n  was: bread_maker\n  is: person");
    assert_eq!(said(&renamed, WORDS), "fine");
    let files = [("schema.txt", SCHEMA), ("packs/t/frames.txt", FRAMES), ("packs/t/concepts/a.txt", renamed.as_str()), ("packs/t/en/words.txt", WORDS)];
    let g = Graph::from_source(&Source::read(&files, None).unwrap(), &worldgraph::SOURCES).unwrap();
    assert_eq!(g.by_key(key("bread_maker")), g.look("baker"));
    assert_eq!(said(&ENTRIES.replace("baker\n  is: person", "baker\n  was: bakery\n  is: person"), WORDS),
        "packs/t/concepts/a.txt:14: `bakery` is the name of a concept now, so it cannot be an earlier name of `baker`");
}

const SCHEMA: &str = "scale size: small big\nfeature made used\nflag magic\nrelation works_at: person -> place\n";
const FRAMES: &str = "frame make make | made\n  role agent person\n  role result thing\n";
const ENTRIES: &str = "thing\n  reality: sim\n\nperson\n  is: thing\n\nplace\n  is: thing\n\nactivity\n  is: thing\n\nbaker\n  is: person\n  has: size:big, magic\n  works_at: bakery\n\nbakery\n  is: place\n\nbake\n  is: activity\n  frame: make\n    agent: baker\n";
const WORDS: &str = "n baker = baker\nn bakery = bakery\nv bake = bake\n";

#[test]
fn frame_bindings_follow_ancestors_and_stop_at_a_new_frame() {
    let entries = format!("{ENTRIES}\noven_bake\n  is: bake\n\nbake_rolls\n  is: oven_bake\n  frame: make\n    result: bakery\n\nwatch_oven\n  is: bake\n  frame: wait\n");
    let frames = format!("{FRAMES}frame wait wait | waited\n");
    let words = format!("{WORDS}v bake rolls = bake_rolls\nv watch oven = watch_oven\n");
    let files = [("schema.txt", SCHEMA), ("packs/t/frames.txt", &frames), ("packs/t/concepts/a.txt", &entries), ("packs/t/en/words.txt", &words)];
    let g = Graph::from_source(&Source::read(&files, None).unwrap(), &worldgraph::SOURCES).unwrap();
    let n = |id| g.look(id).unwrap();
    assert_eq!(g.act_spec(n("oven_bake")), Some(("make".into(), vec![("agent".into(), n("baker"))], true)));
    let fixed = g.act_spec(n("bake_rolls")).unwrap().1;
    assert!(fixed.contains(&("agent".into(), n("baker"))) && fixed.contains(&("result".into(), n("bakery"))));
    assert_eq!(g.act_spec(n("watch_oven")), Some(("wait".into(), vec![], false)));
}


/// Reads a world of seven entries with one line changed, and gives what the reader says of it.
fn said(entries: &str, words: &str) -> String {
    let files = [("schema.txt", SCHEMA), ("packs/t/frames.txt", FRAMES), ("packs/t/concepts/a.txt", entries), ("packs/t/en/words.txt", words)];
    match Source::read(&files, None) {
        Ok(_) => "fine".into(),
        Err(e) => e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n"),
    }
}

#[test]
fn a_mistake_is_named_with_its_file_and_line() {
    assert_eq!(said(ENTRIES, WORDS), "fine");
    let entry = |from: &str, to: &str| { assert!(ENTRIES.contains(from)); said(&ENTRIES.replace(from, to), WORDS) };
    let word = |from: &str, to: &str| { assert!(WORDS.contains(from)); said(ENTRIES, &WORDS.replace(from, to)) };
    assert_eq!(entry("baker\n  is: person", "baker\n  is: persn"), "packs/t/concepts/a.txt:14: there is no concept `persn`; did you mean `person`?");
    assert_eq!(entry("size:big", "sise:big"), "packs/t/concepts/a.txt:15: there is no dimension `sise`; did you mean `size`?");
    assert_eq!(entry("size:big", "weight:heavy"), "packs/t/concepts/a.txt:15: there is no dimension `weight`; world/schema.txt lists them");
    assert_eq!(entry("size:big", "size:huge"), "packs/t/concepts/a.txt:15: `huge` is not a value of `size`; they are: small, big");
    assert_eq!(entry("size:big", "size:big 101"), "packs/t/concepts/a.txt:15: `size:big 101` is not a name with a weight of 0 to 100");
    assert_eq!(entry(", magic", ", magic:much"), "packs/t/concepts/a.txt:15: `magic` is a mark and takes no value");
    assert_eq!(entry("works_at: bakery", "works_at: baker"), "packs/t/concepts/a.txt:16: `works_at` points to: place; `baker` is none of them");
    assert_eq!(entry("works_at: bakery", "work_at: bakery"), "packs/t/concepts/a.txt:16: there is no line or relation `work_at`; did you mean `works_at`?");
    assert_eq!(entry("agent: baker", "agnt: baker"), "packs/t/concepts/a.txt:24: the frame `make` has no role `agnt`; its roles are: agent, result");
    assert_eq!(entry("frame: make", "frame: mak"), "packs/t/concepts/a.txt:23: there is no frame `mak`; did you mean `make`?");
    assert_eq!(entry("bakery\n  is: place", "bakery\n  is: place\n  frame: make"), "packs/t/concepts/a.txt:20: `bakery` is not an activity, so it follows no frame");
    assert_eq!(entry("bakery\n  is: place", "baker\n  is: place"), "packs/t/concepts/a.txt:18: `baker` is written twice; the first is at packs/t/concepts/a.txt:13");
    assert_eq!(entry("person\n  is: thing", "person\n  is: baker"), "packs/t/concepts/a.txt:5: `person` is a kind of itself, through baker");
    assert_eq!(entry("agent: baker", "agent: bakery"), "packs/t/concepts/a.txt:24: the frame `make` wants for `agent`: person; `bakery` is none of them");
    // a fact in the wrong place, or in two places
    assert_eq!(entry("size:big", "works_at:bakery"), "packs/t/concepts/a.txt:15: `bakery` is a concept; write `works_at:bakery` as the link `works_at: bakery`");
    assert_eq!(entry("size:big", "size:big, size:big"), "packs/t/concepts/a.txt:15: `size:big` is written twice for `baker`");
    let schema = format!("{SCHEMA}doer agent\ngives doer works_at place 90\n");
    let frames = FRAMES.replace("  role result thing", "  role place place\n  role result thing");
    let twice = ENTRIES.replace("    agent: baker\n", "    agent: baker\n    place: bakery\n");
    let files = [("schema.txt", schema.as_str()), ("packs/t/frames.txt", frames.as_str()), ("packs/t/concepts/a.txt", twice.as_str()), ("packs/t/en/words.txt", WORDS)];
    let wrong = Source::read(&files, None).err().unwrap();
    assert_eq!(wrong.iter().map(|p| p.to_string()).collect::<Vec<_>>(), ["packs/t/concepts/a.txt:16: `works_at: bakery` is already said by the activity `bake`, where `baker` has a role; take it out here"]);
    // a meaning
    let meant = |m: &str| {
        let files = [("schema.txt", SCHEMA), ("packs/t/frames.txt", FRAMES), ("packs/t/concepts/a.txt", ENTRIES), ("packs/t/en/words.txt", WORDS), ("packs/t/en/meanings.txt", m)];
        Source::read(&files, None).err().map(|e| e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n")).unwrap_or_else(|| "fine".into())
    };
    assert_eq!(meant("baker = someone who makes loaves\n"), "fine");
    assert_eq!(meant("bakr = someone who makes loaves\n"), "packs/t/en/meanings.txt:1: there is no concept `bakr`; did you mean `baker`?");
    assert_eq!(meant("bakery = where the baker works\nbaker = a baker\n"), "packs/t/en/meanings.txt:2: the meaning of `baker` uses its own word, `baker`");
    // a verb is not a noun that happens to be spelt the same
    assert_eq!(word("v bake = bake", "v bake = baker"), "packs/t/en/words.txt:3: a verb names an activity, and `baker` is not one; write the activity as its own concept and name it here\npacks/t/concepts/a.txt:21: `bake` has no word in `en`; add a line to packs/t/en/words.txt");
    assert_eq!(word("v bake = bake", "n bake = bake"), "packs/t/concepts/a.txt:21: the activity `bake` has no verb in `en`; add a `v` line to packs/t/en/words.txt");
    assert_eq!(word("n bakery = bakery\n", ""), "packs/t/concepts/a.txt:18: `bakery` has no word in `en`; add a line to packs/t/en/words.txt");
    assert_eq!(word("n baker = baker", "n baker (bakers, bakerz) = baker"), "packs/t/en/words.txt:1: too many forms in ( ) for `baker`; a noun takes one: its plural");
    assert_eq!(word("n baker = baker", "noun baker = baker"), "packs/t/en/words.txt:1: `noun` is not a part of speech; use n, v, adj, adv or phr");
}

const COUNTED: &str = "scale size: small big\nchoice value: cheap dear\nfeature made used\nflag magic\nrelation works_at: person -> place\nnumber coins: thing\nyesno opens: place\nband value from coins: cheap 0-5 40, dear 50- 80\nlist item place\n";

/// The same seven entries in a world that counts, with one line changed and a game file.
fn counted(from: &str, to: &str, game: &str) -> Result<Graph, String> {
    assert!(ENTRIES.contains(from));
    let entries = ENTRIES.replacen(from, to, 1);
    let files = [("schema.txt", COUNTED), ("packs/t/frames.txt", FRAMES), ("packs/t/concepts/a.txt", entries.as_str()), ("packs/t/en/words.txt", WORDS), ("packs/t/game.txt", game)];
    let src = Source::read(&files, None).map_err(|e| e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n"))?;
    Graph::from_source(&src, &worldgraph::SOURCES)
}

#[test]
fn a_number_comes_from_the_kind_and_is_spoken_of() {
    let of = |g: &Graph, id: &str| { let n = g.look(id).unwrap(); (g.number(n, "coins"), g.yes(n, "opens"), g.w(n, "value:dear"), g.w(n, "value:cheap")) };
    let place = "place\n  is: thing\n";
    let g = counted(place, "place\n  is: thing\n  coins: 60\n  opens: yes\n", "").unwrap();
    assert_eq!(of(&g, "place"), (Some(60), true, 80, 0));
    assert_eq!(of(&g, "bakery"), (Some(60), true, 80, 0), "a concept has its kind's number, and what is said of it");
    assert_eq!(of(&g, "baker"), (None, false, 0, 0));
    // its own number takes the place of the kind's, and so does what is said of it
    let own = |line: &str| {
        let both = ENTRIES.replacen(place, "place\n  is: thing\n  coins: 60\n  opens: yes\n", 1).replacen("bakery\n  is: place\n", &format!("bakery\n  is: place\n{line}"), 1);
        counted(ENTRIES, &both, "").unwrap()
    };
    assert_eq!(of(&own("  coins: 3\n"), "bakery"), (Some(3), true, 0, 40));
    assert_eq!(of(&own("  coins: 20\n  opens: no\n"), "bakery"), (Some(20), false, 0, 0), "neither cheap nor dear");
}

#[test]
fn a_wrong_number_is_named_with_its_file_and_line() {
    let said = |from: &str, to: &str| counted(from, to, "").err().unwrap_or_else(|| "fine".into());
    assert_eq!(said("size:big", "value:dear"), "packs/t/concepts/a.txt:15: `value` is read from a number; write `coins: ...`");
    let bakery = |line: &str| said("bakery\n  is: place\n", &format!("bakery\n  is: place\n  {line}\n"));
    assert_eq!(bakery("coins: 12"), "fine");
    assert_eq!(bakery("coins: many"), "packs/t/concepts/a.txt:20: `coins:` takes one whole number, or yes or no");
    assert_eq!(bakery("coin: 12"), "packs/t/concepts/a.txt:20: there is no number `coin`; did you mean `coins`?");
    assert_eq!(bakery("opens: 2"), "packs/t/concepts/a.txt:20: `opens:` is yes or no");
    assert_eq!(said("works_at: bakery", "opens: yes"), "packs/t/concepts/a.txt:16: `opens` is for: place; `baker` is none of them");
    assert_eq!(said("works_at: bakery", "works_at: 3"), "packs/t/concepts/a.txt:16: `works_at:` takes no number");
}

#[test]
fn the_code_has_names_for_what_the_files_describe() {
    let names = |game: &str| counted("baker", "baker", game);
    let g = names("# what the code calls them\nitem Loaf = bakery\nplace Shop = place\nitem Big = size:big\nin_code item Rope\n").unwrap();
    let n = |id: &str| g.look(id).unwrap();
    assert_eq!(g.named("item", "Loaf"), Some(Named::Concept(n("bakery"))));
    assert_eq!(g.named("item", "Big"), g.feat("size:big").map(Named::Feature));
    assert_eq!(g.named("item", "Rope"), Some(Named::InCode));
    assert_eq!((g.named("item", "Hat"), g.named("place", "Loaf")), (None, None));
    assert_eq!(g.names_of("item", n("bakery")).collect::<Vec<_>>(), ["Loaf"]);
    // a bakery is no shop to the code, but it is a place, and that has a name
    assert_eq!(g.known_as("place", n("bakery")), Some(("Shop", n("place"))));
    assert_eq!(g.known_as("item", n("baker")), None);
    let wrong = |game: &str| names(game).err().unwrap_or_else(|| "fine".into());
    assert_eq!(wrong("itm Loaf = bakery\n"), "packs/t/game.txt:1: there is no list `itm`; did you mean `item`?");
    assert_eq!(wrong("item Loaf = bakry\n"), "packs/t/game.txt:1: there is no concept `bakry`; did you mean `bakery`?");
    assert_eq!(wrong("item Big = size:huge\n"), "packs/t/game.txt:1: `huge` is not a value of `size`; they are: small, big");
    assert_eq!(wrong("item Loaf = bakery\n\nitem Loaf = place\n"), "packs/t/game.txt:3: `item Loaf` is written twice; the first is on line 1");
    assert_eq!(wrong("item Loaf bakery\n"), "packs/t/game.txt:1: a name of the game is written `item Knife = knife`, `legend Big = size:big` or `in_code legend Be Have`");
}

/// The numbers and the names of the game as they are in its code today (world::items, world::things,
/// the legend of the messages). When the game reads them from here, its own tables go.
#[test]
fn the_core_pack_fits_the_game() {
    let g = core();
    let lists = [("legend", 435), ("thing", 22), ("material", 7), ("item", 12), ("trade", 17), ("place", 8), ("beast", 4), ("kin", 4), ("doing", 7)];
    for (list, many) in lists { assert_eq!(g.names_in(list).count(), many, "{list}"); }
    let of = |list: &str, name: &str| match g.named(list, name) { Some(Named::Concept(n)) => n, x => panic!("{list} {name}: {x:?}") };
    for (name, coins, attack, defence, calms, heals) in [
        ("Knife", 12, 3, 0, 0, 0), ("Spear", 18, 5, 0, 0, 0), ("Bow", 24, 6, 0, 0, 0), ("Jerkin", 20, 0, 3, 0, 0), ("Coat", 30, 0, 5, 0, 0),
        ("Draught", 8, 0, 0, 25, 0), ("Tonic", 10, 0, 0, 0, 30), ("Bread", 2, 0, 0, 0, 5), ("Meat", 4, 0, 0, 0, 10), ("Hide", 5, 0, 0, 0, 0), ("Wood", 2, 0, 0, 0, 0), ("Herbs", 2, 0, 0, 0, 0),
    ] {
        let n = of("item", name);
        let is = ["coins", "attack", "defence", "calms", "heals"].map(|k| g.number(n, k).unwrap_or(0));
        assert_eq!(is, [coins, attack, defence, calms, heals], "{name}");
        assert_eq!(g.price(n, worldgraph::price::USUAL, false).price as u32, coins, "{name} costs its worth when nothing is going on");
    }
    for (name, room, surface, opens) in [("Table", 8, true, false), ("Shelf", 12, true, false), ("Counter", 8, true, false), ("Barrel", 8, false, true), ("Chest", 12, false, true), ("Basket", 6, false, false), ("Bowl", 4, false, false), ("Cup", 2, false, false)] {
        let n = of("thing", name);
        assert_eq!((g.number(n, "room"), g.yes(n, "surface"), g.yes(n, "opens")), (Some(room), surface, opens), "{name}");
    }
    // every trade is a person and every kind of place a place
    for (name, to) in g.names_in("trade") { assert!(matches!(to, Named::Concept(n) if g.node(n).dom == "person"), "{name}"); }
    for (name, to) in g.names_in("place") { assert!(matches!(to, Named::Concept(n) if g.node(n).dom == "place"), "{name}"); }
    // what can be held and has no name in the code is at least a thing to it, and a place a place
    for &n in &g.leaves {
        let known = g.known_as("legend", n).map(|x| x.0);
        match g.node(n).dom.as_str() {
            "creature" | "person" | "place" | "item" | "material" | "food" | "plant" => assert!(known.is_some(), "{}", g.node(n).id),
            _ => {}
        }
    }
    let known = |id: &str| g.known_as("legend", g.look(id).unwrap()).map(|x| x.0);
    assert_eq!([known("stag"), known("pie"), known("sword"), known("bakery"), known("drought")], [Some("Animal"), Some("Food"), Some("Thing"), Some("Place"), None]);
}

#[test]
fn a_wrong_line_of_hints_is_named_with_its_file_and_line() {
    let with = |hints: &str| {
        let files = [("schema.txt", SCHEMA), ("packs/t/frames.txt", FRAMES), ("packs/t/concepts/a.txt", ENTRIES), ("packs/t/en/words.txt", WORDS), ("packs/t/en/hints.txt", hints)];
        match Source::read(&files, None) {
            Ok(_) => "fine".into(),
            Err(e) => e.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("\n"),
        }
    };
    assert_eq!(with("baker = bread loaf dough\n"), "fine");
    assert_eq!(with("bakr = bread\n"), "packs/t/en/hints.txt:1: there is no concept `bakr`; did you mean `baker`?");
    assert_eq!(with("baker bread\n"), "packs/t/en/hints.txt:1: hints are written `drought = crops wither thirsty`");
    assert_eq!(with("baker = bread\nbaker = dough\n"), "packs/t/en/hints.txt:2: `baker` has two lines of hints; put them on one");
    assert_eq!(with("bakery = bread bakery\n"), "packs/t/en/hints.txt:1: the line of hints of `bakery` uses its own word, `bakery`");
}


#[test]
fn trade_contracts_distinguish_what_each_participant_needs_and_predicts() {
    let g = core();
    for (activity, owned, expected_moves) in [
        ("buy", Some("price"), vec![("theme", "seller", "buyer"), ("price", "buyer", "seller")]),
        ("sell", Some("theme"), vec![("theme", "seller", "buyer"), ("price", "buyer", "seller")]),
        ("barter", Some("theme"), vec![("theme", "seller", "partner"), ("consideration", "partner", "seller")]),
        ("haggle", None, vec![]),
    ] {
        let r = g.resolve(g.look(activity).unwrap());
        let (frame, actor) = g.contract_view(&r).unwrap();
        let wanted = frame.contract.requires.iter().filter_map(|c| match *c {
            worldgraph::source::Condition::Owns { actor: holder, object } if holder == actor => Some(frame.roles[object].name.as_str()),
            _ => None,
        }).collect::<Vec<_>>();
        assert_eq!(wanted, owned.into_iter().collect::<Vec<_>>(), "{activity}");
        let moves: Vec<_> = frame.contract.transfers().map(|t|
            (frame.roles[t.object].name.as_str(), frame.roles[t.from].name.as_str(), frame.roles[t.to].name.as_str())
        ).collect();
        assert_eq!(moves, expected_moves, "{activity}");
        let after = g.gain_line(&r).unwrap().1;
        if activity == "haggle" { assert!(after.contains("Nothing changes hands")); }
        else { assert!(after.starts_with("If the exchange goes through"), "{after}"); }
        let answer = g.needs_line(&r).1;
        assert!(answer.contains("willing partner"), "{activity}: {answer}");
        if activity != "buy" { assert!(!answer.contains("coin"), "{activity}: {answer}"); }
    }
}


#[test]
fn frame_contract_rejects_bad_endpoints_at_the_rule() {
    let entries = "thing\nbeing\n  is: thing\nperson\n  is: being\nobject\n  is: thing\nactivity\n  is: thing\nplace\n  is: thing\n";
    for (rule, error) in [
        ("pre actor has the lot", "is not one of"),
        ("eff something happens", "is not one of"),
        ("requires alive place", "only descendants of"),
        ("requires alive mixed", "only descendants of"),
        ("predicts sated place", "only descendants of"),
        ("predicts knows actor lot", "only descendants of"),
        ("predicts at place place", "invalid frame rule"),
        ("requires alive missing", "invalid frame rule"),
        ("predicts repaired missing", "invalid frame rule"),
        ("predicts at lot actor", "only descendants of "),
        ("predicts knows actor actor", "invalid frame rule"),
        ("requires owns lot actor", "only descendants of `being`"),
        ("requires consents lot", "only descendants of `being`"),
        ("predicts transfer actor lot partner", "only descendants of `object`"),
        ("predicts transfer lot actor actor", "invalid frame rule"),
        ("predicts transfer lot actor partner\npredicts transfer lot actor partner", "same object role twice"),
        ("requires owns mixed lot", "only descendants of `being`"),
    ] {
        let frames = format!("frame example act | acted\n  role actor person\n  role partner being\n  role lot object\n  role mixed being|object\n  role place place\n{rule}");
        let files = [("packs/t/frames.txt", frames.as_str()), ("packs/t/concepts/a.txt", entries)];
        let errors = Source::read(&files, None).err().expect("bad contract");
        assert!(errors.iter().any(|e| e.file == "packs/t/frames.txt" && e.line as usize == frames.lines().count()
            && e.text.contains(error)), "{rule}: {errors:?}");
    }
}

#[test]
fn collection_of_tax_does_not_inherit_the_buyers_requirements() {
    let g = core();
    let r = g.resolve(g.look("levy_tax").unwrap());
    assert!(g.contract_view(&r).is_none());
    assert_eq!(g.needs_line(&r).1, "I do not know what you need.");
}

#[test]
fn a_new_kind_of_purchase_inherits_its_frame_view_and_bindings() {
    let mut files = worldgraph::FILES.to_vec();
    files.push(("packs/extra/concepts/test-purchase.txt", "bulk_purchase\n  is: buy\n"));
    files.push(("packs/extra/en/words.txt", "v bulk purchase = bulk_purchase\n"));
    let source = Source::read(&files, None).expect("a subclass of buy");
    let g = Graph::from_source(&source, &worldgraph::SOURCES).unwrap();
    let child = g.look("bulk_purchase").unwrap();
    let r = g.resolve(child);
    let (frame, viewpoint) = g.contract_view(&r).unwrap();
    assert_eq!(frame.roles[viewpoint].name, "buyer");
    assert_eq!(g.fixed(child, "buyer"), g.look("customer"));
    assert_eq!(g.gain_line(&r), g.gain_line(&g.resolve(g.look("buy").unwrap())));
}


#[test]
fn a_hypothetical_delivery_moves_the_theme_to_the_place_only_under_its_premise() {
    use worldgraph::source::{Condition, Outcome, RoleRelation};
    let graph = core();
    let frame = graph.frame("deliver").unwrap();
    let contract = &frame.contract;
    let role = |name| frame.roles.iter().position(|r| r.name == name).unwrap();
    let owns = Condition::Owns { actor: role("carrier"), object: role("theme") };
    assert_eq!(contract.evaluate(|_| None), Err(None));
    assert_eq!(contract.evaluate(|_| Some(false)), Err(Some(&owns)));
    let predicted = contract.evaluate(|rule| (rule == &owns).then_some(true)).unwrap();
    assert_eq!(predicted, &[Outcome::Relation {
        subject: role("theme"), object: role("place"), relation: RoleRelation::At,
    }]);
    assert_eq!(contract.evaluate(|_| None), Err(None));
}

#[test]
fn exchange_needs_both_consents_even_when_ownership_is_unknown() {
    use worldgraph::source::{Condition, Outcome};
    let graph = core();
    for activity in ["trade", "barter"] {
        let contract = &graph.frame(activity).unwrap().contract;
        assert_eq!(contract.evaluate(|_| None), Err(None));
        let consent = contract.requires.iter().filter(|c| matches!(c, Condition::Consents { .. })).collect::<Vec<_>>();
        assert_eq!(consent.len(), 2);
        for participant in consent {
            assert_eq!(contract.evaluate(|p| (p == participant).then_some(false)), Err(Some(participant)));
            assert_eq!(contract.evaluate(|p| (p != participant).then_some(true)), Err(None));
        }
        let effects = contract.evaluate(|_| Some(true)).unwrap();
        assert!(matches!(effects, [Outcome::Transfer(a), Outcome::Transfer(b)]
            if a.to == b.from && a.from == b.to && a.object != b.object));
    }
}

#[test]
fn the_audience_is_the_beneficiary_of_a_performance() {
    use worldgraph::source::{Change, Outcome};
    let graph = core();
    let frame = graph.frame("perform").unwrap();
    let audience = frame.roles.iter().position(|role| role.name == "audience").unwrap();
    assert_eq!(frame.contract.effects, [Outcome::State { role: audience, change: Change::Happy }]);
}

#[test]
fn owing_is_a_state_and_moves_no_coin() {
    let graph = core();
    let owe = graph.frame("owe").unwrap();
    assert!(owe.contract.transfers().next().is_none());
    assert!(owe.contract.requires.is_empty());
    assert!(owe.contract.evaluate(|_| None).is_ok());
}

#[test]
fn paying_moves_the_coin_from_payer_to_payee_and_clears_the_debt() {
    use worldgraph::source::{Condition, Outcome, RoleRelation, Transfer};
    let graph = core();
    let pay = graph.frame("pay").unwrap();
    let at = |name: &str| pay.roles.iter().position(|r| r.name == name).unwrap();
    assert_eq!(pay.contract.effects, [
        Outcome::Transfer(Transfer { object: at("coin"), from: at("payer"), to: at("payee") }),
        // what `lend` set, `pay` clears
        Outcome::Clears { subject: at("payer"), object: at("coin"), relation: RoleRelation::Owes },
    ]);
    let owns = Condition::Owns { actor: at("payer"), object: at("coin") };
    assert_eq!(pay.contract.evaluate(|_| None), Err(None));
    assert_eq!(pay.contract.evaluate(|c| (c == &owns).then_some(false)), Err(Some(&owns)));
}

#[test]
fn lending_moves_the_coin_and_makes_the_borrower_owe_it_and_needs_ownership_and_consent() {
    use worldgraph::source::{Condition, Outcome, RoleRelation, Transfer};
    let graph = core();
    let lend = graph.frame("lend").unwrap();
    let at = |name: &str| lend.roles.iter().position(|r| r.name == name).unwrap();
    assert_eq!(lend.contract.effects, [
        Outcome::Transfer(Transfer { object: at("coin"), from: at("lender"), to: at("borrower") }),
        Outcome::Relation { subject: at("borrower"), object: at("coin"), relation: RoleRelation::Owes },
    ]);
    let owns = Condition::Owns { actor: at("lender"), object: at("coin") };
    let consents = Condition::Consents { actor: at("lender") };
    assert_eq!(lend.contract.requires, vec![owns.clone(), consents.clone()]);
    assert_eq!(lend.contract.evaluate(|_| None), Err(None));
    assert_eq!(lend.contract.evaluate(|c| (c == &owns).then_some(false)), Err(Some(&owns)));
    assert_eq!(lend.contract.evaluate(|c| (c == &consents).then_some(false)), Err(Some(&consents)));
    assert!(lend.contract.evaluate(|_| Some(true)).is_ok());
    // the borrower's side of the same frame
    assert!(lend.contract.views.iter().any(|(activity, role, _)| activity.as_str() == "borrow" && *role == at("borrower")));
}

#[test]
fn stealing_an_ordinary_unguarded_object_needs_no_value_or_guard_and_gives_no_suspicion() {
    use worldgraph::source::{Outcome, Transfer};
    let graph = core();
    let steal = graph.frame("steal").unwrap();
    let at = |name: &str| steal.roles.iter().position(|r| r.name == name).unwrap();
    assert!(steal.contract.requires.is_empty());
    assert_eq!(steal.contract.evaluate(|_| None), Ok(&[Outcome::Transfer(Transfer {
        object: at("theme"), from: at("victim"), to: at("thief"),
    })][..]));
}

#[test]
fn a_clears_line_needs_a_known_relation_and_two_different_roles() {
    use worldgraph::source::{Outcome, RoleRelation};
    let graph = core();
    let lend = graph.frame("lend").unwrap();
    let pay = graph.frame("pay").unwrap();
    // the relation lend sets is the one pay clears
    let set = lend.contract.effects.iter().find_map(|e| match e { Outcome::Relation { relation, .. } => Some(*relation), _ => None });
    let cleared = pay.contract.effects.iter().find_map(|e| match e { Outcome::Clears { relation, .. } => Some(*relation), _ => None });
    assert_eq!(set, Some(RoleRelation::Owes));
    assert_eq!(set, cleared);
}
