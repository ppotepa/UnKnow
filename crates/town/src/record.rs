//! Lossless, versioned town decisions. This is separate from conversation
//! decisions: the complete ordered input to Will and its ordered output.

use know::claim::Claim;
use kernel::{PersonId, PlaceId};
use world::{Frame, Verb};
use crate::{Choice, Drive, Intent, Vector, Weighing, Will};

/// The token of a frame: wrapped once as a claim here, at the door, and written as the claim's token.
fn token(f: &Frame) -> String {
    Claim::from_frame(f).encode()
}

/// The frame a token holds, read as a claim: its view.
fn frame_of(t: &str) -> Option<Frame> {
    Claim::decode(t).map(|c| *c.view())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceRecord {
    pub policy: String,
    pub weighing: Weighing,
    pub choices: Vec<Choice>,
}

fn list<T: ToString>(values: &[T]) -> String {
    values.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")
}

fn intent(i: Intent) -> String {
    match i {
        Intent::Tell { to, claim } => format!("0,{},{}", to.0, token(&claim)),
        Intent::Warn { claim } => format!("1,{}", token(&claim)),
        Intent::Avoid { place, until } => format!("2,{},{}", place.0, until),
        Intent::Ask { of, claim } => format!("3,{},{}", of.0, token(&claim)),
        Intent::Post { claim } => format!("4,{}", token(&claim)),
        Intent::Request { want, reward } => format!("5,{},{}", reward, token(&want)),
        Intent::Offer { to, thing } => format!("6,{},{}", to.0, token(&Frame::new(Verb::Give).thing(thing))),
        Intent::Nothing => "7".to_string(),
    }
}

fn number<T: std::str::FromStr>(s: &str) -> Option<T> { s.parse().ok() }

fn array<T: std::str::FromStr, const N: usize>(s: &str) -> Option<[T; N]> {
    s.split(',').map(number).collect::<Option<Vec<T>>>()?.try_into().ok()
}

fn read_intent(s: &str) -> Option<Intent> {
    let p: Vec<_> = s.split(',').collect();
    Some(match p.as_slice() {
        ["0", to, claim] => Intent::Tell { to: PersonId(number(to)?), claim: frame_of(claim)? },
        ["1", claim] => Intent::Warn { claim: frame_of(claim)? },
        ["2", place, until] => Intent::Avoid { place: PlaceId(number(place)?), until: number(until)? },
        ["3", of, claim] => Intent::Ask { of: PersonId(number(of)?), claim: frame_of(claim)? },
        ["4", claim] => Intent::Post { claim: frame_of(claim)? },
        ["5", reward, want] => Intent::Request { reward: number(reward)?, want: frame_of(want)? },
        ["6", to, thing] => Intent::Offer { to: PersonId(number(to)?), thing: frame_of(thing)?.thing },
        ["7"] => Intent::Nothing,
        _ => return None,
    })
}

impl ChoiceRecord {
    pub fn encode(&self) -> String {
        let w = &self.weighing;
        let options = w.options.iter().map(|&i| intent(i)).collect::<Vec<_>>().join(";");
        let choices = self.choices.iter().map(|c| format!("{},{},{}", c.score, c.drive as u8, intent(c.intent))).collect::<Vec<_>>().join(";");
        format!("TOWN-CHOICE-2|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}", self.policy, w.who.0, token(&w.frame), list(&w.press), list(&w.pressure), list(&w.vector.weight), list(&w.vector.bias), u8::from(w.own), w.roll, options, choices)
    }

    pub fn decode(line: &str) -> Result<Self, String> {
        Self::read(line).ok_or_else(|| "invalid or unsupported town choice record".to_string())
    }

    fn read(line: &str) -> Option<Self> {
        let p: Vec<_> = line.split('|').collect();
        // Version 2 (4L1a) holds claims as the message's text in hex; version 1 held the frame's
        // token, which `Claim::decode` still reads, and the row re-encodes as version 2.
        let [tag @ ("TOWN-CHOICE-1" | "TOWN-CHOICE-2"), policy, who, frame, press, pressure, weight, bias, own, roll, options, choices] = p.as_slice() else { return None };
        let _ = tag;
        if policy.is_empty() || !policy.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') { return None; }
        let options = if options.is_empty() { Vec::new() } else { options.split(';').map(read_intent).collect::<Option<Vec<_>>>()? };
        let choices = if choices.is_empty() { Vec::new() } else {
            choices.split(';').map(|s| {
                let mut fields = s.splitn(3, ',');
                let score: u8 = number(fields.next()?)?;
                let drive = *Drive::ALL.get(number::<usize>(fields.next()?)?)?;
                Some(Choice { score, drive, intent: read_intent(fields.next()?)? })
            }).collect::<Option<Vec<_>>>()?
        };
        let own = match *own { "0" => false, "1" => true, _ => return None };
        let weighing = Weighing { who: PersonId(number(who)?), frame: frame_of(frame)?, press: array(press)?, pressure: array(pressure)?, vector: Vector { weight: array(weight)?, bias: array(bias)? }, own, roll: number(roll)?, options };
        Some(Self { policy: policy.to_string(), weighing, choices })
    }

    /// Admission requires the same identified policy and every ordered
    /// choice, score and drive to match. Unknown policies fail closed.
    pub fn replay(&self, will: &mut dyn Will) -> bool {
        will.version() == Some(self.policy.as_str()) && will.choose(&self.weighing) == self.choices
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Rules, KINDS};
    use world::{Mode, Ref, Role, Thing, When};

    #[test]
    fn every_intent_and_complete_weighing_round_trip_and_replay() {
        let frame = Frame::new(Verb::Give).agent(Ref::Person(PersonId(77))).patient(Ref::Beast(3)).thing(Thing::Coins(65535)).on(When::About(65535)).mode(Mode::Asks(Role::Place));
        let options = vec![
            Intent::Tell { to: PersonId(8), claim: frame }, Intent::Warn { claim: frame },
            Intent::Avoid { place: PlaceId(2), until: u32::MAX }, Intent::Ask { of: PersonId(7), claim: frame },
            Intent::Post { claim: frame }, Intent::Request { want: frame, reward: u16::MAX },
            Intent::Offer { to: PersonId(42), thing: Thing::Feeling(255) }, Intent::Nothing,
        ];
        let weighing = Weighing { who: PersonId(123), frame, press: [0, 100, 1, 25, 99], pressure: [100, 0, 42, 17, 81], vector: Vector { weight: [1, 2, 3, 4, 5], bias: [-10; KINDS] }, options, own: true, roll: u64::MAX };
        let mut rules = Rules;
        let record = ChoiceRecord { policy: "town-rules-1".into(), choices: rules.choose(&weighing), weighing };
        let line = record.encode();
        assert_eq!(ChoiceRecord::decode(&line).unwrap(), record);
        assert!(record.replay(&mut rules));
        let mut wrong = record.clone();
        wrong.choices[0].score ^= 1;
        assert!(!wrong.replay(&mut rules));
        wrong.policy = "unknown-policy".into();
        assert!(!wrong.replay(&mut rules));
        assert!(ChoiceRecord::decode(&line.replace("TOWN-CHOICE-2", "TOWN-CHOICE-3")).is_err());
        assert!(ChoiceRecord::decode(&(line.clone() + "|extra")).is_err());
        assert!(ChoiceRecord::decode(&line.replace("|1|18446744073709551615|", "|2|18446744073709551615|")).is_err());
        for i in &record.weighing.options { assert_eq!(read_intent(&intent(*i)), Some(*i)); }
    }

    /// A line `main` wrote with the encoder before 3S4b (a constant: the frames' tokens of version 1).
    const MAIN_LINE: &str = "TOWN-CHOICE-1|town-rules-1|123|61736b286167656e742067697665286167656e743a5037372070617469656e743a626561737433207468696e673a636f696e73363535333520706c6163653a6e656172287039292074696d653a61626f7574286434323934393637323935292929|0,100,1,25,99|100,0,42,17,81|1,2,3,4,5|-10,-10,-10,-10,-10,-10,-10,-10|1|18446744073709551615|0,8,61736b286167656e742067697665286167656e743a5037372070617469656e743a626561737433207468696e673a636f696e73363535333520706c6163653a6e656172287039292074696d653a61626f7574286434323934393637323935292929;1,61736b286167656e742067697665286167656e743a5037372070617469656e743a626561737433207468696e673a636f696e73363535333520706c6163653a6e656172287039292074696d653a61626f7574286434323934393637323935292929;2,2,4294967295;3,7,61736b286167656e742067697665286167656e743a5037372070617469656e743a626561737433207468696e673a636f696e73363535333520706c6163653a6e656172287039292074696d653a61626f7574286434323934393637323935292929;4,61736b286167656e742067697665286167656e743a5037372070617469656e743a626561737433207468696e673a636f696e73363535333520706c6163653a6e656172287039292074696d653a61626f7574286434323934393637323935292929;5,65535,61736b286167656e742067697665286167656e743a5037372070617469656e743a626561737433207468696e673a636f696e73363535333520706c6163653a6e656172287039292074696d653a61626f7574286434323934393637323935292929;6,42,67697665287468696e673a6665656c696e6732353529;7|34,4,3,7,61736b286167656e742067697665286167656e743a5037372070617469656e743a626561737433207468696e673a636f696e73363535333520706c6163653a6e656172287039292074696d653a61626f7574286434323934393637323935292929";

    #[test]
    fn a_line_from_main_decodes_re_encodes_to_the_same_bytes_and_replays() {
        // 4L1a: a row of version 1 still decodes and replays, and is written again as version 2.
        let record = ChoiceRecord::decode(MAIN_LINE).unwrap();
        let again = record.encode();
        assert!(again.starts_with("TOWN-CHOICE-2|") && again != MAIN_LINE);
        assert_eq!(ChoiceRecord::decode(&again).unwrap(), record);
        assert_eq!(ChoiceRecord::decode(&again).unwrap().encode(), again);
        assert!(record.replay(&mut Rules));
    }

    #[test]
    fn fifty_malformed_lines_are_refused() {
        let parts: Vec<String> = MAIN_LINE.split('|').map(str::to_string).collect();
        let with = |i: usize, v: &str| {
            let mut p = parts.clone();
            p[i] = v.to_string();
            p.join("|")
        };
        let without = |i: usize| {
            let mut p = parts.clone();
            p.remove(i);
            p.join("|")
        };
        // Fields: 0 tag, 1 policy, 2 who, 3 frame, 4 press, 5 pressure, 6 weight, 7 bias, 8 own, 9 roll, 10 options, 11 choices.
        let mut cases: Vec<String> = Vec::new();
        for v in ["2", "3", "4", "5", "6", "7", "8", "9", "-1", "true", "x"] { cases.push(with(8, v)); }
        for i in 0..12 { cases.push(without(i)); }
        for v in ["-5", "4294967296", "abc"] { cases.push(with(2, v)); }
        for v in ["zz", ""] { cases.push(with(3, v)); }
        for v in ["256,0,1,25,99", "1,2,3,4,5,6"] { cases.push(with(4, v)); }
        cases.push(with(5, "100,0,42,17"));
        cases.push(with(6, "1,2,3,4,5,6"));
        cases.push(with(7, "x,-10,-10,-10,-10,-10,-10,-10"));
        for v in ["-1", "18446744073709551616", ""] { cases.push(with(9, v)); }
        cases.push(with(10, "9"));
        cases.push(with(10, "5,1"));
        cases.push(with(10, &format!("{};", parts[10])));
        cases.push(with(11, "1,2"));
        cases.push(with(11, "99,9,7"));
        cases.push(with(11, "1,2,3,x"));
        cases.push(with(11, &format!("{};", parts[11])));
        cases.push(with(1, "bad policy"));
        cases.push(with(1, ""));
        for v in ["TOWN-CHOICE-3", "TOWN-CHOICE-0", "town-choice-1"] { cases.push(with(0, v)); }
        cases.push(format!("{MAIN_LINE}|x"));
        cases.push(String::new());
        assert_eq!(cases.len(), 50);
        for (k, line) in cases.iter().enumerate() {
            assert_ne!(line, MAIN_LINE);
            assert!(ChoiceRecord::decode(line).is_err(), "case {k} was accepted: {line}");
        }
    }
}
