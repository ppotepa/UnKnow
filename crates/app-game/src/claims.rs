//! The claims `app-game` builds: one builder for each deed and question the game makes itself,
//! and the helpers that turn a claim into what `world` still takes (docs/lingua.md 13.5, step
//! 3G1a). Each builder gives the claim of the frame the old expression gave, so its view equals
//! that frame; nothing here builds a message by hand. The later steps of 3G1 move the callers
//! onto it. `town`'s own builders are crate-private, so the one wrapper that `town` exports
//! (`attack_claim`) is called where it is needed and the rest are built here from `world::social`.

// The builders have no caller until the later steps of 3G1 move onto them.
#![allow(dead_code)]

use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::Held;
use overmind::{claim_from, claim_of};
use world::social::{asks_feeling_message, deed_message, feels_message, incident_message};
use world::{beast, Deed, Evidence, Feeling, Pos, Ref, Thing, Verb};

/// Board: the player's claim of a boar hunt, at a place on a day (`Game::hunt_claim`).
pub(crate) fn boar_kill(player: PersonId, place: PlaceId, day: u32) -> Claim {
    claim_from(&deed_message(Verb::Kill, player, Ref::Beast(beast::BOAR), Thing::None, place, day))
}

/// Wild: a giver gives meat to a person, or to the town when `to` is `None`.
pub(crate) fn meat_given(giver: PersonId, to: Option<PersonId>, place: PlaceId, day: u32) -> Claim {
    item_given(giver, to, place, day, world::items::Item::Meat)
}

/// Wild: a giver gives an item to a person, or to the town when `to` is `None`.
pub(crate) fn item_given(giver: PersonId, to: Option<PersonId>, place: PlaceId, day: u32, item: world::items::Item) -> Claim {
    let to = to.map_or(Ref::Town, Ref::Person);
    claim_from(&deed_message(Verb::Give, giver, to, Thing::Item(item as u8), place, day))
}

/// Room: a person insults the owner of a place by going in uninvited.
pub(crate) fn insulted(who: PersonId, owner: PersonId, place: PlaceId, day: u32) -> Claim {
    claim_from(&deed_message(Verb::Insult, who, Ref::Person(owner), Thing::None, place, day))
}

/// Room: a host rescues a person at the tavern.
pub(crate) fn rescued(host: PersonId, who: PersonId, place: PlaceId, day: u32) -> Claim {
    claim_from(&deed_message(Verb::Rescue, host, Ref::Person(who), Thing::None, place, day))
}

/// Converse: the question "how does `of` feel about `whom`?".
pub(crate) fn asks_about(of: PersonId, whom: PersonId) -> Claim {
    claim_from(&asks_feeling_message(of, whom))
}

/// Game: one person's feeling toward another, as the player sees a talk between them.
pub(crate) fn felt(who: PersonId, feeling: Feeling, toward: PersonId) -> Claim {
    claim_from(&feels_message(who, feeling, toward))
}

/// Game: the incident the player sees, of a kind code, at a place, on a day.
pub(crate) fn incident_seen(code: u8, place: PlaceId, day: u32) -> Claim {
    claim_from(&incident_message(code, place, day))
}

/// Game: a beast attacked a person at a tile, on a day (`town` exports the frame, not the claim).
pub(crate) fn attacked(sim: &sim::Sim, beast: u8, who: PersonId, at: Pos, day: u32) -> Claim {
    town::attack_claim(sim, beast, who, at, day)
}

/// What the player learns, as a belief to give a mind: no teller, no go-between, nothing worn.
pub(crate) fn learned(c: &Claim, percent: u8, evidence: Evidence, hops: u8, now: GameTime) -> Held {
    Held { claim: c.clone(), confidence: Unit::from_percent(percent), evidence, teller: None, via: None, hops, acquired: now, worn: 0 }
}

/// The deed of a claim, done at a tile: `world`'s `Deed` takes a frame.
pub(crate) fn deed_of(c: &Claim, at: Pos) -> Deed {
    Deed { frame: *c.view(), at }
}

/// The claim of a deed's true frame.
pub(crate) fn of_deed(d: &Deed) -> Claim {
    claim_of(&d.claim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::social;
    use world::{Frame, Mode, When, Where};

    const P: PersonId = PersonId(3);
    const Q: PersonId = PersonId(7);
    const PL: PlaceId = PlaceId(5);

    fn same(c: Claim, f: Frame) {
        assert_eq!(*c.view(), f);
        assert!(c.exact(), "{f:?}");
    }

    #[test]
    fn each_builder_equals_the_frame_it_twins() {
        for day in [0, 4, 31] {
            same(boar_kill(P, PL, day), social::deed(Verb::Kill, P, Ref::Beast(beast::BOAR), Thing::None, PL, day));
            same(meat_given(P, Some(Q), PL, day), social::deed(Verb::Give, P, Ref::Person(Q), Thing::Item(world::items::Item::Meat as u8), PL, day));
            same(meat_given(P, None, PL, day), social::deed(Verb::Give, P, Ref::Town, Thing::Item(world::items::Item::Meat as u8), PL, day));
            same(insulted(P, Q, PL, day), social::deed(Verb::Insult, P, Ref::Person(Q), Thing::None, PL, day));
            same(rescued(P, Q, PL, day), social::deed(Verb::Rescue, P, Ref::Person(Q), Thing::None, PL, day));
        }
        same(asks_about(P, Q), social::asks_feeling(P, Q));
        same(felt(P, Feeling::Contempt, Q), social::feels(P, Feeling::Contempt, Q));
        same(incident_seen(social::incident::THEFT, PL, 4), social::incident(social::incident::THEFT, PL, 4));
    }

    /// The builders also equal the frame written out field by field, not through `deed`.
    #[test]
    fn the_builders_equal_the_frames_written_out() {
        same(boar_kill(P, PL, 3), Frame::new(Verb::Kill).agent(Ref::Person(P)).patient(Ref::Beast(beast::BOAR)).at(Where::At(PL)).on(When::Day(3)));
        same(asks_about(P, Q), Frame::new(Verb::Feel).agent(Ref::Person(P)).patient(Ref::Person(Q)).mode(Mode::Asks(world::Role::Thing)));
    }

    #[test]
    fn learned_equals_the_old_literal_field_by_field() {
        let c = boar_kill(P, PL, 2);
        let now = GameTime(1234);
        for (percent, evidence, hops) in [(70, Evidence::Told, 1), (60, Evidence::Hearsay, 1), (90, Evidence::Witnessed, 0)] {
            let old = know::fx::Belief { claim: *c.view(), confidence: Unit::from_percent(percent), evidence, teller: None, via: None, hops, acquired: now, worn: 0 };
            let h = learned(&c, percent, evidence, hops, now);
            assert_eq!(h.claim, c);
            assert_eq!(know::fx::Belief::from(&h), old);
            assert_eq!(Held::from(&old), h);
        }
    }

    #[test]
    fn deed_of_then_of_deed_is_the_identity() {
        for c in [boar_kill(P, PL, 2), meat_given(P, None, PL, 9), insulted(P, Q, PL, 1), rescued(Q, P, PL, 6)] {
            let d = deed_of(&c, Pos::new(4, 9));
            assert_eq!(d.frame, *c.view());
            assert_eq!(d.at, Pos::new(4, 9));
            assert_eq!(of_deed(&d), c);
            assert_eq!(of_deed(&d).view(), &d.claim());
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

    /// 13.5, step 3G1k: outside `reads.rs`, `claims.rs`, the two files `app-headless` shares and
    /// the test modules, no file of `src` names the frame's types or `world::social`.
    #[test]
    fn only_the_four_files_name_the_frame() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        rs_files(&src, &mut files);
        let tests = test_files(&files);
        let mut named = Vec::new();
        let mut scanned = 0;
        for f in &files {
            let name = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if ["reads.rs", "claims.rs", "journal.rs", "scribe.rs"].contains(&name) && f.parent() == Some(src.as_path()) {
                continue;
            }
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
                    named.push(format!("{}:{n}: {w}: {line}", f.strip_prefix(&src).unwrap_or(f).display()));
                }
            }
        }
        assert!(scanned > 30, "the scan reached {scanned} files");
        assert!(named.is_empty(), "the frame is named outside its four files:\n{}", named.join("\n"));
    }
}
