//! Bounded semantic admission checks. Every event and parent is visited once;
//! ordered indexes keep lookups logarithmic and avoid repeated graph walks.
use std::collections::{BTreeMap, BTreeSet};
use chronicle::{Event, Fault, Kind};

fn is(e: &Event, word: &str) -> bool {
    e.kind == Kind::World && e.text.split_whitespace().next() == Some(word)
}

fn incident(e: &Event) -> Option<u64> {
    let mut ids = e.text.split_whitespace().filter_map(|s| s.strip_prefix("incident:"));
    let id = ids.next()?.parse().ok()?;
    ids.next().is_none().then_some(id)
}

#[derive(Default)]
pub(super) struct Semantic {
    shocks: BTreeMap<u64, kernel::EventId>,
    talks: BTreeMap<kernel::EventId, Talk>,
    names: BTreeMap<String, usize>,
    has_ids: bool,
    missing: Vec<usize>,
    missing_count: usize,
    bowl: crate::bowl::Bowl,
    avoidances: BTreeMap<kernel::EventId, (usize, u32)>,
    groups: BTreeMap<u32, Group>,
    ended_groups: BTreeSet<u32>,
    /// The latest MOVE between two people, by the pair of their names in either order.
    last_move: BTreeMap<(usize, usize), kernel::EventId>,
}

struct Talk {
    at: kernel::GameTime,
    pair: Option<(usize, usize)>,
}

struct Group {
    place: kernel::PlaceId,
    anchor: kernel::EventId,
    members: BTreeSet<String>,
    turns: Vec<GroupTurn>,
}

struct GroupTurn {
    event: kernel::EventId,
    speaker: String,
    target: String,
    visibility: Visibility,
    heard_by: BTreeSet<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Visibility {
    Public,
    Private,
}

const MAX_GROUP_MEMBERS: usize = 6;
const MAX_GROUP_TURNS: u32 = 12;

fn decimal_id(token: &str) -> Option<u32> {
    (!token.is_empty() && token.bytes().all(|b| b.is_ascii_digit()))
        .then(|| token.parse().ok())
        .flatten()
}

fn group_place(e: &Event) -> Option<kernel::PlaceId> {
    e.place
}

impl Semantic {
    pub fn push(&mut self, e: &Event, line: usize) -> Vec<Fault> {
        let mut faults = Vec::new();
        let mut fault = |message: &str| faults.push(Fault { line, message: message.to_string() });
        if e.kind == Kind::Op && e.text.split_whitespace().next().is_some_and(|word| word.starts_with("GROUP_")) {
            if let Some(message) = self.group_event(e) { fault(message); }
        }
        if is(e, "shock") || is(e, "news") {
            match incident(e) {
                None => {
                    self.missing_count += 1;
                    if self.missing.len() < crate::MAX_DIAGNOSTICS { self.missing.push(line); }
                }
                Some(id) if is(e, "shock") => {
                    self.has_ids = true;
                    if let std::collections::btree_map::Entry::Vacant(slot) = self.shocks.entry(id) {
                        slot.insert(e.id);
                    } else {
                        fault("duplicate WORLD shock incident ID");
                    }
                }
                Some(id) => {
                    self.has_ids = true;
                    let matching = self.shocks.get(&id).is_some_and(|shock| e.causes.contains(&Some(*shock)));
                    if !matching { fault("WORLD news must name its WORLD shock with the same incident ID as a cause"); }
                }
            }
        }
        if e.kind == Kind::Move {
            let words: Vec<_> = e.text.split_whitespace().take(4).collect();
            if let [from, to, ..] = words.as_slice() {
                let (a, b) = (self.name(from), self.name(to));
                self.last_move.insert((a.min(b), a.max(b)), e.id);
            }
            if let [from, to, "tell", "plain"] = words.as_slice() {
                let talks: Vec<_> = e.causes.iter().flatten().filter_map(|c| self.talks.get(c)).collect();
                let pair = self.names.get(*from).copied().zip(self.names.get(*to).copied());
                if talks.len() > 1 { fault("calm telling must have only one WORLD talk cause"); }
                for talk in talks {
                    if e.at != talk.at { fault("calm telling must occur at the exact WORLD talk time"); }
                    if !matches!((talk.pair, pair), (Some((a, b)), Some((from, to))) if (a == from && b == to) || (a == to && b == from)) {
                        fault("calm telling participants must match the WORLD talk in either direction");
                    }
                    // Complete checks nondecreasing exact time and backward
                    // causes. Consequently all ancestors are available when
                    // this event is; no full causal graph need be retained.
                    if e.at > talk.at { fault("a telling source was not available at WORLD talk time"); }
                }
            }
        }
        if is(e, "talk") {
            let mut words = e.text.split_whitespace().skip(1);
            let pair = words.next().zip(words.next()).map(|(a, b)| (self.name(a), self.name(b)));
            self.talks.entry(e.id).or_insert(Talk { at: e.at, pair });
        }
        if e.kind == Kind::Op {
            let words: Vec<_> = e.text.split_whitespace().take(5).collect();
            match words.as_slice() {
                ["AVOID", who, place, _] => {
                    if let Some(place) = place_id(place) {
                        let who = self.name(who);
                        self.avoidances.entry(e.id).or_insert((who, place));
                    }
                }
                ["REVIEW", who, place, action] if matches!(*action, "keep-away" | "resume") && place_id(place).is_some() => {
                    let pair = (self.name(who), place_id(place).unwrap());
                    if !e.causes.iter().flatten().any(|cause| self.avoidances.get(cause) == Some(&pair)) {
                        faults.push(Fault { line, message: "REVIEW must name an earlier AVOID for the same resident and place as a cause".to_string() });
                    }
                }
                words if words.first() == Some(&"REVIEW") => faults.push(Fault { line, message: "invalid REVIEW resident, place or action".to_string() }),
                ["TALK_LEFT", who, with, why, waited]
                    if matches!(*why, "why:patience" | "why:sleep" | "why:called" | "why:bell")
                        && waited.strip_prefix("waited:").and_then(decimal_id).is_some()
                        && e.text.split_whitespace().count() == 5 =>
                {
                    let (a, b) = (self.name(who), self.name(with));
                    let talk = self.last_move.get(&(a.min(b), a.max(b))).copied();
                    if a == b || talk.is_none() || !e.causes.contains(&talk) {
                        faults.push(Fault { line, message: "TALK_LEFT must name the latest MOVE between the two as a cause".to_string() });
                    }
                }
                words if words.first() == Some(&"TALK_LEFT") => faults.push(Fault { line, message: "malformed TALK_LEFT person, reason or wait".to_string() }),
                _ => {}
            }
        }
        faults.extend(self.bowl.push(e, line));
        faults
    }

    /// Validate the compact GROUP_* journal while the chronicle is streamed.
    /// The active anchor is the start until the first turn, then the latest
    /// turn; hearing records point to the exact turn they describe.
    fn group_event(&mut self, e: &Event) -> Option<&'static str> {
        let words: Vec<_> = e.text.split_whitespace().collect();
        let op = words.first().copied()?;
        let malformed = || Some("malformed GROUP_* operation");
        match op {
            "GROUP_START" => {
                let [_, raw_id, a, b] = words.as_slice() else { return malformed() };
                let Some(id) = decimal_id(raw_id) else { return malformed() };
                if self.groups.contains_key(&id) || self.ended_groups.contains(&id) {
                    return Some("duplicate GROUP_START ID");
                }
                if a == b { return Some("GROUP_START requires two distinct members"); }
                let Some(place) = group_place(e) else { return Some("GROUP_* events require a concrete place"); };
                if e.causes.iter().all(Option::is_none) { return Some("GROUP_START requires an earlier cause"); }
                let members = BTreeSet::from([a.to_string(), b.to_string()]);
                self.groups.insert(id, Group {
                    place,
                    anchor: e.id,
                    members,
                    turns: Vec::new(),
                });
                None
            }
            "GROUP_JOIN" | "GROUP_LEAVE" | "GROUP_END" | "GROUP_TURN" | "GROUP_HEAR" => {
                let Some(raw_id) = words.get(1) else { return malformed() };
                let Some(id) = decimal_id(raw_id) else { return malformed() };
                if self.ended_groups.contains(&id) { return Some("GROUP_* event follows GROUP_END"); }
                let Some(group) = self.groups.get(&id) else { return Some("GROUP_* event names an unknown group"); };
                let Some(place) = group_place(e) else { return Some("GROUP_* events require a concrete place"); };
                if place != group.place { return Some("GROUP_* event changes the group's place"); }

                match op {
                    "GROUP_JOIN" => {
                        let [_, _, person] = words.as_slice() else { return malformed() };
                        if !e.causes.contains(&Some(group.anchor)) { return Some("GROUP_JOIN must cause from the group's start or latest turn"); }
                        if group.members.contains(*person) { return Some("GROUP_JOIN requires a nonmember"); }
                        if group.members.len() >= MAX_GROUP_MEMBERS { return Some("GROUP_JOIN exceeds the six-member bound"); }
                        self.groups.get_mut(&id).unwrap().members.insert(person.to_string());
                        None
                    }
                    "GROUP_LEAVE" => {
                        let [_, _, person] = words.as_slice() else { return malformed() };
                        if !e.causes.contains(&Some(group.anchor)) { return Some("GROUP_LEAVE must cause from the group's start or latest turn"); }
                        if !group.members.contains(*person) { return Some("GROUP_LEAVE requires a current member"); }
                        self.groups.get_mut(&id).unwrap().members.remove(*person);
                        None
                    }
                    "GROUP_TURN" => {
                        let [_, _, raw_ordinal, speaker, target, raw_visibility] = words.as_slice() else { return malformed() };
                        let Some(ordinal) = decimal_id(raw_ordinal) else { return malformed() };
                        let expected = group.turns.len() as u32 + 1;
                        if ordinal != expected || ordinal == 0 { return Some("GROUP_TURN ordinals must be contiguous from 1"); }
                        if ordinal > MAX_GROUP_TURNS { return Some("GROUP_TURN exceeds the twelve-turn bound"); }
                        if !e.causes.contains(&Some(group.anchor)) { return Some("GROUP_TURN must cause from the group's start or latest turn"); }
                        if speaker == target || !group.members.contains(*speaker) || !group.members.contains(*target) {
                            return Some("GROUP_TURN speaker and target must be distinct current members");
                        }
                        let visibility = match *raw_visibility {
                            "public" => Visibility::Public,
                            "private" => Visibility::Private,
                            _ => return malformed(),
                        };
                        let group = self.groups.get_mut(&id).unwrap();
                        group.turns.push(GroupTurn {
                            event: e.id,
                            speaker: speaker.to_string(),
                            target: target.to_string(),
                            visibility,
                            heard_by: BTreeSet::new(),
                        });
                        group.anchor = e.id;
                        None
                    }
                    "GROUP_HEAR" => {
                        let [_, _, raw_ordinal, person] = words.as_slice() else { return malformed() };
                        let Some(ordinal) = decimal_id(raw_ordinal) else { return malformed() };
                        let index = ordinal.wrapping_sub(1) as usize;
                        let Some(turn) = self.groups.get_mut(&id).and_then(|group| group.turns.get_mut(index)) else {
                            return Some("GROUP_HEAR names an unknown group turn");
                        };
                        if !e.causes.contains(&Some(turn.event)) { return Some("GROUP_HEAR must cause from the exact named GROUP_TURN"); }
                        if person == &turn.speaker { return Some("GROUP_HEAR cannot name the speaker"); }
                        if turn.visibility == Visibility::Private && person != &turn.target {
                            return Some("private GROUP_TURN may be heard only by its target");
                        }
                        if !turn.heard_by.insert(person.to_string()) { return Some("duplicate GROUP_HEAR recipient for one turn"); }
                        None
                    }
                    "GROUP_END" => {
                        let [_, _] = words.as_slice() else { return malformed() };
                        if !e.causes.contains(&Some(group.anchor)) { return Some("GROUP_END must cause from the group's start or latest turn"); }
                        self.groups.remove(&id);
                        self.ended_groups.insert(id);
                        None
                    }
                    _ => unreachable!(),
                }
            }
            _ => Some("unknown GROUP_* operation"),
        }
    }

    fn name(&mut self, word: &str) -> usize {
        let next = self.names.len();
        *self.names.entry(word.to_string()).or_insert(next)
    }

    pub fn finish(self, diagnostics: &mut crate::Diagnostics) {
        let message = if self.has_ids {
            "incident schema is incomplete or mixed: WORLD shock/news needs one valid incident ID"
        } else {
            "incomplete legacy schema: WORLD shock/news has no valid incident ID; semantic admission unavailable"
        };
        diagnostics.total += self.missing_count - self.missing.len();
        for line in self.missing { diagnostics.push(Fault { line, message: message.to_string() }); }
    }
}

fn place_id(token: &str) -> Option<u32> {
    let number = token.strip_prefix('p')?;
    if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) { return None; }
    number.parse().ok()
}

#[cfg(test)]
mod tests {

    fn finished(lines: &[&str]) -> String {
        let mut text = String::new();
        for (i, line) in lines.iter().enumerate() { text.push_str(&format!("#{i} {line}\n")); }
        text.push_str(&format!("#{} d1 00:01 - END hash:0123456789abcdef events:{}\n", lines.len(), lines.len() + 1));
        text
    }

    fn sample() -> Vec<&'static str> {
        vec!["d1 00:00 - RUN seed:1", "d1 00:00 - WORLD shock fright incident:7", "d1 00:00 - WORLD news a b incident:7 because:#1", "d1 00:00:01 - WORLD talk a b", "d1 00:00:01 - MOVE b a tell plain attack() because:#3,#2"]
    }

    fn group_sample() -> Vec<&'static str> {
        vec![
            "d1 00:00 - RUN seed:1",
            "d1 00:00 p7 KEY Z",
            "d1 00:00 p7 OP GROUP_START 4 mara tom because:#1",
            "d1 00:00 p7 OP GROUP_JOIN 4 edda because:#2",
            "d1 00:00 p7 OP GROUP_TURN 4 1 mara tom public because:#2,#3",
            "d1 00:00 p7 OP GROUP_HEAR 4 1 edda because:#4",
            "d1 00:00 p7 OP GROUP_HEAR 4 1 nora because:#4",
            "d1 00:00 p7 OP GROUP_LEAVE 4 edda because:#4,#5",
            "d1 00:00 p7 OP GROUP_TURN 4 2 tom mara private because:#4,#7",
            "d1 00:00 p7 OP GROUP_HEAR 4 2 mara because:#8",
            "d1 00:00 p7 OP GROUP_END 4 because:#8",
        ]
    }

    fn group_text(lines: &[&str]) -> String { finished(lines) }

    #[test]
    fn exact_incident_sources_and_either_teller_pass() {
        let text = finished(&sample());
        assert_eq!(crate::run("complete", &text, &[]).unwrap().code, 0);
        assert_eq!(crate::run("complete", &text.replace("MOVE b a", "MOVE a b"), &[]).unwrap().code, 0);
    }

    #[test]
    fn structural_prefix_remains_permissive_but_semantics_fail_closed() {
        let text = finished(&sample());
        for bad in [
            text.replace("news a b incident:7", "news a b incident:8"),
            text.replace("news a b incident:7", "news a b"),
            text.replace("shock fright incident:7", "shock fright incident:no"),
            text.replace("WORLD talk a b", "WORLD talk a c"),
            text.replace("00:00:01 - MOVE", "00:00:02 - MOVE"),
            text.replace("because:#3,#2", "because:#3,#1").replace("00:00 - WORLD shock", "00:00:02 - WORLD shock"),
        ] {
            assert_ne!(crate::run("complete", &bad, &[]).unwrap().code, 0, "{bad}");
            assert_eq!(crate::run("check", &bad, &[]).unwrap().code, 0, "{bad}");
        }
    }

    #[test]
    fn duplicate_shocks_and_legacy_schema_are_explicit_faults() {
        let mut lines = sample();
        lines[2] = "d1 00:00 - WORLD shock fright incident:7";
        let out = crate::run("complete", &finished(&lines), &[]).unwrap();
        assert!(out.text.contains("duplicate WORLD shock incident ID"));
        let old = finished(&sample()).replace(" incident:7", "");
        let out = crate::run("complete", &old, &[]).unwrap();
        assert!(out.text.contains("incomplete legacy schema"));
    }

    #[test]
    fn reviews_name_the_restriction_being_reviewed() {
        let text = "#0 d1 00:00 - RUN seed:1\n#1 d1 00:00 p0 OP AVOID kana p15 until:d2 because:#0\n#2 d1 00:01 p3 OP REVIEW kana p15 resume because:#1,#0\n#3 d1 00:01 - END hash:0123456789abcdef events:4\n";
        assert_eq!(crate::run("complete", text, &[]).unwrap().code, 0);
        assert_eq!(crate::run("complete", &text.replace("p15 resume", "p15 keep-away"), &[]).unwrap().code, 0);
        for bad in [text.replace("REVIEW kana", "REVIEW another"), text.replace("p15 resume", "p16 resume"),
                    text.replace("p15 resume", "p15 unknown"), text.replace("because:#1,#0", "because:#0"),
                    text.replace("p15 resume", "p15 resume extra"), text.replace("p15 resume", "p4294967296 resume")] {
            assert_ne!(crate::run("complete", &bad, &[]).unwrap().code, 0, "{bad}");
            assert_eq!(crate::run("check", &bad, &[]).unwrap().code, 0);
        }
    }

    #[test]
    fn a_person_who_leaves_a_talk_names_its_latest_move() {
        let text = "#0 d1 00:00 - RUN seed:1\n#1 d1 00:00 p2 MOVE you edda greet plain - because:#0\n#2 d1 00:01 p2 MOVE you edda ask plain - because:#1\n#3 d1 00:08 p2 OP TALK_LEFT edda you why:patience waited:420 because:#2\n#4 d1 00:08 - END hash:0123456789abcdef events:5\n";
        assert_eq!(crate::run("complete", text, &[]).unwrap().code, 0);
        for why in ["sleep", "called", "bell"] {
            assert_eq!(crate::run("complete", &text.replace("why:patience", &format!("why:{why}")), &[]).unwrap().code, 0);
        }
        for bad in [text.replace("because:#2\n#4", "because:#1\n#4"), text.replace("TALK_LEFT edda", "TALK_LEFT bram"),
                    text.replace("why:patience", "why:bored"), text.replace("waited:420", "waited:-1"),
                    text.replace("waited:420", "waited:420 extra"), text.replace("TALK_LEFT edda you", "TALK_LEFT you you")] {
            assert_ne!(crate::run("complete", &bad, &[]).unwrap().code, 0, "{bad}");
            assert_eq!(crate::run("check", &bad, &[]).unwrap().code, 0);
        }
    }

    #[test]
    fn unversioned_tale_and_shift_text_remains_opaque() {
        let text = "#0 d1 00:00 - RUN seed:1\n#1 d1 00:00 p0 OP TALE future record because:#0\n#2 d1 00:00 p0 OP SHIFT future record because:#0\n#3 d1 00:00 - END hash:0123456789abcdef events:4\n";
        assert_eq!(crate::run("complete", text, &[]).unwrap().code, 0);
    }

    #[test]
    fn group_turn_hearing_is_per_recipient_and_private_turns_are_scoped() {
        let text = group_text(&group_sample());
        assert_eq!(crate::run("complete", &text, &[]).unwrap().code, 0, "two distinct listeners may hear one public turn");

        let repeated = text.replace("GROUP_HEAR 4 1 nora", "GROUP_HEAR 4 1 edda");
        let out = crate::run("complete", &repeated, &[]).unwrap();
        assert!(out.text.contains("duplicate GROUP_HEAR recipient for one turn"), "{}", out.text);

        let private_bystander = text.replace("GROUP_HEAR 4 2 mara", "GROUP_HEAR 4 2 nora");
        let out = crate::run("complete", &private_bystander, &[]).unwrap();
        assert!(out.text.contains("private GROUP_TURN may be heard only by its target"), "{}", out.text);
    }

    #[test]
    fn group_events_keep_turn_and_leave_cause_identity() {
        let text = group_text(&group_sample());
        let stale_leave = text.replace("GROUP_LEAVE 4 edda because:#4,#5", "GROUP_LEAVE 4 edda because:#2,#5");
        let out = crate::run("complete", &stale_leave, &[]).unwrap();
        assert!(out.text.contains("GROUP_LEAVE must cause from the group's start or latest turn"), "{}", out.text);

        let wrong_turn = text.replace("GROUP_HEAR 4 2 mara because:#8", "GROUP_HEAR 4 2 mara because:#4");
        let out = crate::run("complete", &wrong_turn, &[]).unwrap();
        assert!(out.text.contains("GROUP_HEAR must cause from the exact named GROUP_TURN"), "{}", out.text);

        let wrong_place = text.replace("#8 d1 00:00 p7 OP GROUP_TURN", "#8 d1 00:00 p8 OP GROUP_TURN");
        let out = crate::run("complete", &wrong_place, &[]).unwrap();
        assert!(out.text.contains("GROUP_* event changes the group's place"), "{}", out.text);
    }

    #[test]
    fn group_turns_are_contiguous_bounded_and_historic_ops_stay_opaque() {
        let text = group_text(&group_sample());
        let gap = text.replace("GROUP_TURN 4 2", "GROUP_TURN 4 3");
        let out = crate::run("complete", &gap, &[]).unwrap();
        assert!(out.text.contains("GROUP_TURN ordinals must be contiguous from 1"), "{}", out.text);

        let mut open = group_sample();
        open.pop();
        assert_eq!(crate::run("complete", &group_text(&open), &[]).unwrap().code, 0, "an open group is valid at end of trace");

        let legacy = "#0 d1 00:00 - RUN seed:1\n#1 d1 00:00 p7 OP GROUP future schema because:#0\n#2 d1 00:00 - END hash:0123456789abcdef events:3\n";
        assert_eq!(crate::run("complete", legacy, &[]).unwrap().code, 0);
    }

    #[test]
    fn finished_group_keeps_only_its_identity() {
        let mut lines = group_sample();
        lines.push("d1 00:00 p7 OP GROUP_HEAR 4 2 mara because:#8");
        lines.push("d1 00:00 p7 OP GROUP_START 4 mara tom because:#1");
        let output = crate::run("complete", &group_text(&lines), &[]).unwrap();
        assert!(output.text.contains("GROUP_* event follows GROUP_END"));
        assert!(output.text.contains("duplicate GROUP_START ID"));
    }

}
