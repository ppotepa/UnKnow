//! Lossless, versioned town decisions. This is separate from conversation
//! decisions: the complete ordered input to Will and its ordered output.

use kernel::{PersonId, PlaceId};
use world::{Frame, Verb};
use crate::{Choice, Drive, Intent, Vector, Weighing, Will};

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
        Intent::Tell { to, claim } => format!("0,{},{}", to.0, claim.encode()),
        Intent::Warn { claim } => format!("1,{}", claim.encode()),
        Intent::Avoid { place, until } => format!("2,{},{}", place.0, until),
        Intent::Ask { of, claim } => format!("3,{},{}", of.0, claim.encode()),
        Intent::Post { claim } => format!("4,{}", claim.encode()),
        Intent::Request { want, reward } => format!("5,{},{}", reward, want.encode()),
        Intent::Offer { to, thing } => format!("6,{},{}", to.0, Frame::new(Verb::Give).thing(thing).encode()),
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
        ["0", to, claim] => Intent::Tell { to: PersonId(number(to)?), claim: Frame::decode(claim)? },
        ["1", claim] => Intent::Warn { claim: Frame::decode(claim)? },
        ["2", place, until] => Intent::Avoid { place: PlaceId(number(place)?), until: number(until)? },
        ["3", of, claim] => Intent::Ask { of: PersonId(number(of)?), claim: Frame::decode(claim)? },
        ["4", claim] => Intent::Post { claim: Frame::decode(claim)? },
        ["5", reward, want] => Intent::Request { reward: number(reward)?, want: Frame::decode(want)? },
        ["6", to, thing] => Intent::Offer { to: PersonId(number(to)?), thing: Frame::decode(thing)?.thing },
        ["7"] => Intent::Nothing,
        _ => return None,
    })
}

impl ChoiceRecord {
    pub fn encode(&self) -> String {
        let w = &self.weighing;
        let options = w.options.iter().map(|&i| intent(i)).collect::<Vec<_>>().join(";");
        let choices = self.choices.iter().map(|c| format!("{},{},{}", c.score, c.drive as u8, intent(c.intent))).collect::<Vec<_>>().join(";");
        format!("TOWN-CHOICE-1|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}", self.policy, w.who.0, w.frame.encode(), list(&w.press), list(&w.pressure), list(&w.vector.weight), list(&w.vector.bias), u8::from(w.own), w.roll, options, choices)
    }

    pub fn decode(line: &str) -> Result<Self, String> {
        Self::read(line).ok_or_else(|| "invalid or unsupported town choice record".to_string())
    }

    fn read(line: &str) -> Option<Self> {
        let p: Vec<_> = line.split('|').collect();
        let ["TOWN-CHOICE-1", policy, who, frame, press, pressure, weight, bias, own, roll, options, choices] = p.as_slice() else { return None };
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
        let weighing = Weighing { who: PersonId(number(who)?), frame: Frame::decode(frame)?, press: array(press)?, pressure: array(pressure)?, vector: Vector { weight: array(weight)?, bias: array(bias)? }, own, roll: number(roll)?, options };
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
    use world::{Mode, Ref, Role, Thing, When, Where};

    #[test]
    fn every_intent_and_complete_weighing_round_trip_and_replay() {
        let frame = Frame::new(Verb::Give).agent(Ref::Person(PersonId(77))).patient(Ref::Beast(3)).thing(Thing::Coins(65535)).at(Where::Near(PlaceId(9))).on(When::About(u32::MAX)).mode(Mode::Asks(Role::Agent));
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
        assert!(ChoiceRecord::decode(&line.replace("TOWN-CHOICE-1", "TOWN-CHOICE-2")).is_err());
        assert!(ChoiceRecord::decode(&(line.clone() + "|extra")).is_err());
        assert!(ChoiceRecord::decode(&line.replace("|1|18446744073709551615|", "|2|18446744073709551615|")).is_err());
        for i in &record.weighing.options { assert_eq!(read_intent(&intent(*i)), Some(*i)); }
    }
}
