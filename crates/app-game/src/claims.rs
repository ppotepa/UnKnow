//! The claims `app-game` builds: one builder for each deed and question the game makes itself,
//! and the two helpers that turn a claim into what `world` still takes and back (docs/lingua.md
//! 13.5 and 13.9, step 4L1f). Each builder is a message in the text form of lingua.md 7.4, filled
//! with the people, places and days it is given; its text is pinned in the tests below, where it
//! equals what the frame's builders gave before the frame went. Nothing here names a frame.
//!
//! Both `app-game` and `app-headless` include this file (the chronicle's two shared files build
//! incidents and read claims), so it names nothing of either crate.

// A builder has no caller in some of the programs that include this file.
#![allow(dead_code)]

use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::Held;
use lingua::mcl::Message;
use overmind::claim_from;
use world::{Deed, Evidence, Feeling, Pos};

/// The items, by the code a claim carries: the order of `lingua::mcl::frame_conv`'s table, which
/// is not the order of `world::items::Item` (a gift of bread is worded as a tonic: the old
/// frames' mistake, kept so that every hash stays; docs/lingua.md 13.9, 4L1f).
const ITEMS: [&str; 10] = ["Bread", "Knife", "Spear", "Bow", "Jerkin", "Coat", "Draught", "Tonic", "Meat", "Hide"];
/// The feelings, by the code a claim carries.
const FEELINGS: [&str; 16] = [
    "Joy", "Relief", "Hope", "Gratitude", "Pride", "Fear", "Anxiety", "Suspicion", "Surprise", "Sadness",
    "Frustration", "Anger", "Shame", "Guilt", "Interest", "Boredom",
];

/// The codes of the incidents the sim reports (those of `world::social::incident`).
const FRIGHT: u8 = 0;
const QUARREL: u8 = 1;
const THEFT: u8 = 2;

/// The claim of an event: the header of an asserted sure message over `nodes`.
fn asserted(nodes: &str) -> Claim {
    said("Assert", nodes)
}

fn said(act: &str, nodes: &str) -> Claim {
    let text = format!("mcl1 {act} sp:speaker ad:addressee c:Sure s:None | {nodes}");
    claim_from(&Message::parse(&text).expect("a builder's text is in the grammar"))
}

/// Board: the player's claim of a boar hunt, at a place on a day (`Game::hunt_claim`).
pub(crate) fn boar_kill(player: PersonId, place: PlaceId, day: u32) -> Claim {
    asserted(&format!("n0 Ev Kill agent:n1 patient:n2 place:n3 time:n4 | n1 En P{} | n2 En D Boar | n3 En L{} | n4 Nu {day}", player.0, place.0))
}

/// Wild: a giver gives meat to a person, or to the town when `to` is `None`.
pub(crate) fn meat_given(giver: PersonId, to: Option<PersonId>, place: PlaceId, day: u32) -> Claim {
    item_given(giver, to, place, day, world::items::Item::Meat)
}

/// Wild: a giver gives an item to a person, or to the town when `to` is `None`.
pub(crate) fn item_given(giver: PersonId, to: Option<PersonId>, place: PlaceId, day: u32, item: world::items::Item) -> Claim {
    let to = to.map_or("D Town".to_string(), |p| format!("P{}", p.0));
    let item = ITEMS.get(item as usize).copied().unwrap_or("Thing");
    asserted(&format!(
        "n0 Ev Give agent:n1 theme:n2 recipient:n3 place:n4 time:n5 | n1 En P{} | n2 En D {item} | n3 En {to} | n4 En L{} | n5 Nu {day}",
        giver.0, place.0
    ))
}

/// Room: a person insults the owner of a place by going in uninvited.
pub(crate) fn insulted(who: PersonId, owner: PersonId, place: PlaceId, day: u32) -> Claim {
    asserted(&format!("n0 Ev Insult agent:n1 patient:n2 place:n3 time:n4 | n1 En P{} | n2 En P{} | n3 En L{} | n4 Nu {day}", who.0, owner.0, place.0))
}

/// Room: a host rescues a person at the tavern.
pub(crate) fn rescued(host: PersonId, who: PersonId, place: PlaceId, day: u32) -> Claim {
    asserted(&format!("n0 Ev Aid agent:n1 recipient:n2 place:n3 time:n4 | n1 En P{} | n2 En P{} | n3 En L{} | n4 Nu {day}", host.0, who.0, place.0))
}

/// Converse: the question "how does `of` feel about `whom`?".
pub(crate) fn asks_about(of: PersonId, whom: PersonId) -> Claim {
    said("AskWh", &format!("n0 Ev Feel agent:n1 patient:n2 quality:n3 | n1 En P{} | n2 En P{} | n3 En asked", of.0, whom.0))
}

/// Game: one person's feeling toward another, as the player sees a talk between them.
pub(crate) fn felt(who: PersonId, feeling: Feeling, toward: PersonId) -> Claim {
    let word = FEELINGS.get(feeling.code() as usize).copied().unwrap_or("Joy");
    asserted(&format!("n0 Ev Feel agent:n1 patient:n2 quality:n3 | n1 En P{} | n2 En P{} | n3 En D {word}", who.0, toward.0))
}

/// Game and the chronicle: the incident the player sees, of a kind code, at a place, on a day.
pub(crate) fn incident_seen(code: u8, place: PlaceId, day: u32) -> Claim {
    let (event, nodes) = match code {
        FRIGHT => ("Frighten agent:n1 patient:n2", "n1 En unknown | n2 En D Person"),
        QUARREL => ("Quarrel agent:n1 patient:n2", "n1 En D Person | n2 En D Person"),
        THEFT => ("Steal agent:n1 theme:n2 source:n3", "n1 En D Person | n2 En unknown | n3 En unknown"),
        _ => ("Ruin agent:n1 theme:n2", "n1 En D Boar | n2 En D Field"),
    };
    // The place and the day ride after the roles of the kind, in the next two nodes.
    let k = nodes.matches(" | ").count() + 2;
    asserted(&format!("n0 Ev {event} place:n{} time:n{} | {nodes} | n{} En L{} | n{} Nu {day}", k, k + 1, k, place.0, k + 1))
}

/// Game: a beast attacked a person at a tile, on a day (`town` builds it from the world).
pub(crate) fn attacked(sim: &sim::Sim, beast: u8, who: PersonId, at: Pos, day: u32) -> Claim {
    town::attack_claim(sim, beast, who, at, day)
}

/// What the player learns, as a belief to give a mind: no teller, no go-between, nothing worn.
pub(crate) fn learned(c: &Claim, percent: u8, evidence: Evidence, hops: u8, now: GameTime) -> Held {
    Held { claim: c.clone(), confidence: Unit::from_percent(percent), evidence, teller: None, via: None, hops, acquired: now, worn: 0 }
}

/// The deed of a claim, done at a tile.
pub(crate) fn deed_of(c: &Claim, at: Pos) -> Deed {
    Deed::new(c.message().clone(), at)
}

/// The claim of a deed's true event.
pub(crate) fn of_deed(d: &Deed) -> Claim {
    claim_from(d.claim())
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: PersonId = PersonId(3);
    const Q: PersonId = PersonId(7);
    const PL: PlaceId = PlaceId(5);

    /// What each builder gave before the frame went: the spelling of the message of
    /// `world::social`'s twin of the old frame, recorded at 4L1f.
    #[test]
    fn each_builder_is_the_message_the_frames_twin_gave() {
        let spells = [
            (boar_kill(P, PL, 3), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Kill agent:n1 patient:n2 place:n3 time:n4 | n1 En P3 | n2 En D Boar | n3 En L5 | n4 Nu 3"),
            (meat_given(P, Some(Q), PL, 4), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 place:n4 time:n5 | n1 En P3 | n2 En D Meat | n3 En P7 | n4 En L5 | n5 Nu 4"),
            (meat_given(P, None, PL, 4), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 place:n4 time:n5 | n1 En P3 | n2 En D Meat | n3 En D Town | n4 En L5 | n5 Nu 4"),
            (item_given(P, None, PL, 4, world::items::Item::Bread), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 place:n4 time:n5 | n1 En P3 | n2 En D Tonic | n3 En D Town | n4 En L5 | n5 Nu 4"),
            (insulted(P, Q, PL, 1), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Insult agent:n1 patient:n2 place:n3 time:n4 | n1 En P3 | n2 En P7 | n3 En L5 | n4 Nu 1"),
            (rescued(P, Q, PL, 1), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Aid agent:n1 recipient:n2 place:n3 time:n4 | n1 En P3 | n2 En P7 | n3 En L5 | n4 Nu 1"),
            (asks_about(P, Q), "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Feel agent:n1 patient:n2 quality:n3 | n1 En P3 | n2 En P7 | n3 En asked"),
            (felt(P, Feeling::Contempt, Q), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Feel agent:n1 patient:n2 quality:n3 | n1 En P3 | n2 En P7 | n3 En D Hope"),
            (incident_seen(FRIGHT, PL, 4), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Frighten agent:n1 patient:n2 place:n3 time:n4 | n1 En unknown | n2 En D Person | n3 En L5 | n4 Nu 4"),
            (incident_seen(QUARREL, PL, 4), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Quarrel agent:n1 patient:n2 place:n3 time:n4 | n1 En D Person | n2 En D Person | n3 En L5 | n4 Nu 4"),
            (incident_seen(THEFT, PL, 4), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Steal agent:n1 theme:n2 source:n3 place:n4 time:n5 | n1 En D Person | n2 En unknown | n3 En unknown | n4 En L5 | n5 Nu 4"),
            (incident_seen(3, PL, 4), "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Ruin agent:n1 theme:n2 place:n3 time:n4 | n1 En D Boar | n2 En D Field | n3 En L5 | n4 Nu 4"),
        ];
        for (claim, text) in spells {
            assert_eq!(claim.message().spell(), text);
            assert!(claim.exact(), "{text}");
        }
    }

    /// The builders still equal the frame's twins of `world::social`, which 4L1g removes.
    #[test]
    fn the_builders_equal_the_messages_of_the_worlds_twins() {
        use world::social::{self, incident};
        use world::{beast, Ref, Thing, Verb};
        let c = |m: Message| claim_from(&m);
        // The frame's own way to a message is the oracle (`event_message`); `deed` is it for a deed of a person.
        let deed = |v: Verb, who: PersonId, to: Ref, thing: Thing, place: PlaceId, day: u32| lingua::mcl::frame_conv::event_message(v, Ref::Person(who), to, thing, Some(place), Some(day), None);
        for day in [0, 4, 31] {
            let meat = Thing::Item(world::items::Item::Meat as u8);
            assert_eq!(boar_kill(P, PL, day), c(deed(Verb::Kill, P, Ref::Beast(beast::BOAR), Thing::None, PL, day)));
            assert_eq!(meat_given(P, Some(Q), PL, day), c(deed(Verb::Give, P, Ref::Person(Q), meat, PL, day)));
            assert_eq!(meat_given(P, None, PL, day), c(deed(Verb::Give, P, Ref::Town, meat, PL, day)));
            assert_eq!(insulted(P, Q, PL, day), c(deed(Verb::Insult, P, Ref::Person(Q), Thing::None, PL, day)));
            assert_eq!(rescued(P, Q, PL, day), c(deed(Verb::Rescue, P, Ref::Person(Q), Thing::None, PL, day)));
            for what in 0..incident::COUNT {
                assert_eq!(incident_seen(what, PL, day), c(social::incident_message(what, PL, day)), "incident {what}");
            }
        }
        for item in world::items::Item::ALL {
            assert_eq!(
                item_given(P, Some(Q), PL, 2, item),
                c(deed(Verb::Give, P, Ref::Person(Q), Thing::Item(item as u8), PL, 2)),
                "{item:?}"
            );
        }
        for feeling in Feeling::ALL {
            assert_eq!(felt(P, feeling, Q), c(social::feels_message(P, feeling, Q)));
        }
        assert_eq!(asks_about(P, Q), c(social::asks_feeling_message(P, Q)));
        assert_eq!((FRIGHT, QUARREL, THEFT), (incident::FRIGHT, incident::QUARREL, incident::THEFT));
    }

    #[test]
    fn learned_holds_the_claim_with_no_teller_and_nothing_worn() {
        let c = boar_kill(P, PL, 2);
        let now = GameTime(1234);
        for (percent, evidence, hops) in [(70, Evidence::Told, 1), (60, Evidence::Hearsay, 1), (90, Evidence::Witnessed, 0)] {
            let h = learned(&c, percent, evidence, hops, now);
            assert_eq!(h.claim, c);
            assert_eq!((h.confidence, h.evidence, h.teller, h.via, h.hops, h.acquired, h.worn), (Unit::from_percent(percent), evidence, None, None, hops, now, 0));
        }
    }

    #[test]
    fn deed_of_then_of_deed_is_the_identity() {
        for c in [boar_kill(P, PL, 2), meat_given(P, None, PL, 9), insulted(P, Q, PL, 1), rescued(Q, P, PL, 6)] {
            let d = deed_of(&c, Pos::new(4, 9));
            assert_eq!(d.at, Pos::new(4, 9));
            assert_eq!(of_deed(&d), c);
        }
    }

    // ---- the scan of 3G1k (docs/lingua.md 13.5): who names the frame ----

    use std::path::{Path, PathBuf};

    /// Every `.rs` file under `dir`, in a fixed order.
    fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir).expect("src is readable").map(|e| e.expect("an entry").path()).collect();
        entries.sort();
        for p in entries {
            if p.is_dir() {
                rs_files(&p, out);
            } else if p.extension().is_some_and(|e| e == "rs") {
                out.push(p);
            }
        }
    }

    /// The files that are wholly test code: a `#[cfg(test)]` before a `mod name;` of any file.
    fn test_files(files: &[PathBuf]) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for f in files {
            let text = std::fs::read_to_string(f).expect("a file reads");
            let lines: Vec<&str> = text.lines().map(str::trim).collect();
            let stem = f.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let dir = f.parent().expect("a parent");
            let home = if stem == "main" || stem == "mod" { dir.to_path_buf() } else { dir.join(stem) };
            for w in lines.windows(2) {
                if w[0] != "#[cfg(test)]" {
                    continue;
                }
                if let Some(name) = w[1].strip_prefix("mod ").and_then(|r| r.strip_suffix(';')).or_else(|| w[1].strip_prefix("pub mod ").and_then(|r| r.strip_suffix(';'))) {
                    out.push(home.join(format!("{name}.rs")));
                    out.push(home.join(name).join("mod.rs"));
                }
            }
        }
        out
    }

    /// The code of a file that ships: comments and strings blanked, every `#[cfg(test)]` item and
    /// every `mod ...` of tests left out.
    fn shipped_code(text: &str) -> Vec<(usize, String)> {
        let mut out = Vec::new();
        let (mut skipping, mut depth, mut opened, mut in_block) = (false, 0i32, false, false);
        let mut pending_test_attr = false;
        for (n, raw) in text.lines().enumerate() {
            // Blank the strings and the comments.
            let mut line = String::new();
            let chars: Vec<char> = raw.chars().collect();
            let mut i = 0;
            let mut in_str = false;
            while i < chars.len() {
                let c = chars[i];
                if in_block {
                    if c == '*' && chars.get(i + 1) == Some(&'/') {
                        in_block = false;
                        i += 1;
                    }
                } else if in_str {
                    if c == '\\' {
                        i += 1;
                    } else if c == '"' {
                        in_str = false;
                        line.push('"');
                    }
                } else if c == '/' && chars.get(i + 1) == Some(&'/') {
                    break;
                } else if c == '/' && chars.get(i + 1) == Some(&'*') {
                    in_block = true;
                    i += 1;
                } else if c == '"' {
                    in_str = true;
                    line.push('"');
                } else if c == '\'' && chars.get(i + 2) == Some(&'\'') {
                    i += 2;
                } else {
                    line.push(c);
                }
                i += 1;
            }
            let t = line.trim();
            if skipping {
                for c in t.chars() {
                    match c {
                        '{' => {
                            depth += 1;
                            opened = true;
                        }
                        '}' => depth -= 1,
                        _ => {}
                    }
                }
                if (opened && depth <= 0) || (!opened && t.ends_with(';')) {
                    skipping = false;
                }
                continue;
            }
            if t == "#[cfg(test)]" {
                pending_test_attr = true;
                continue;
            }
            if pending_test_attr {
                if t.starts_with("#[") {
                    continue;
                }
                pending_test_attr = false;
                skipping = true;
                depth = 0;
                opened = false;
                for c in t.chars() {
                    match c {
                        '{' => {
                            depth += 1;
                            opened = true;
                        }
                        '}' => depth -= 1,
                        _ => {}
                    }
                }
                if (opened && depth <= 0) || (!opened && t.ends_with(';')) {
                    skipping = false;
                }
                continue;
            }
            out.push((n + 1, t.to_string()));
        }
        out
    }

    /// The places of a line that name the frame's types, other than the pixel frame and the minds'
    /// own `Mode`.
    fn names_of_the_frame(line: &str) -> Vec<String> {
        const WORDS: [&str; 7] = ["Frame", "Belief", "Verb", "Ref", "Mode", "Where", "When"];
        let mut found = Vec::new();
        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let word = &line[start..i];
                let before = &line[..start];
                if WORDS.contains(&word) && !before.ends_with("platform::") && !before.ends_with("minds::") {
                    found.push(word.to_string());
                }
            } else {
                i += 1;
            }
        }
        if line.contains("world::social::") || line.contains("social::") {
            found.push("world::social".to_string());
        }
        found
    }

    /// 13.9, step 4L1f: no file of `app-game` and of `app-headless` names the frame's types or
    /// `world::social` in the code that ships (the test modules may, until the types go: 4L1h).
    /// Both crates include this file, so the test reads the two folders from either. The files of
    /// other crates (`town`, `overmind`, `world`, `know`, `lingua`...) are the steps 4L1e, 4L1g and
    /// 4L1h's, and are not read here.
    #[test]
    fn no_file_of_app_game_or_app_headless_names_the_frame() {
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut files = Vec::new();
        for name in ["app-game", "app-headless"] {
            rs_files(&crates.join(name).join("src"), &mut files);
        }
        let tests = test_files(&files);
        let mut named = Vec::new();
        let mut scanned = 0;
        for f in &files {
            if tests.contains(f) {
                continue;
            }
            scanned += 1;
            let text = std::fs::read_to_string(f).expect("a file reads");
            let code = shipped_code(&text);
            // A file that imports the pixel frame or the minds' own `Mode` by name uses those.
            let imports = |from: &str, word: &str| code.iter().any(|(_, l)| l.starts_with(from) && l.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == word));
            let (pixel, minds_mode) = (imports("use platform::", "Frame"), imports("use town::minds::", "Mode"));
            for (n, line) in code {
                for w in names_of_the_frame(&line) {
                    if (pixel && w == "Frame") || (minds_mode && w == "Mode") {
                        continue;
                    }
                    named.push(format!("{}:{n}: {w}: {line}", f.strip_prefix(&crates).unwrap_or(f).display()));
                }
            }
        }
        assert!(scanned > 40, "the scan reached {scanned} files");
        assert!(named.is_empty(), "the frame is named in shipped code:\n{}", named.join("\n"));
    }
}
