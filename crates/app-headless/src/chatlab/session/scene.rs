//! The scene a town is born in, as lines and as a fold of scene commands.

use kernel::GameTime;
use town::speech::FamilyModes;

use crate::chatlab::command::{Class, Command, Leader};

/// The scene a town is born in: what `/seed`, `/cast`, `/trait` and the other scene commands set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scene {
    pub seed: u64,
    /// The town of the game's size (`/town small`).
    pub small: bool,
    /// Days the town lived before the visitor came (`/lived 60`, as the game starts).
    pub lived: u32,
    pub profile: String,
    pub families: FamilyModes,
    pub time: u64,
    pub place: Option<String>,
    pub cast: String,
    pub others: Vec<(String, i32)>,
    pub traits: Vec<(String, u8)>,
    pub leader: Option<Leader>,
    pub switches: Vec<(String, bool)>,
}

impl Default for Scene {
    fn default() -> Self {
        Scene {
            seed: 1,
            small: false,
            lived: 0,
            profile: "full".into(),
            families: FamilyModes::default(),
            time: 10 * 3600,
            place: None,
            cast: "keeper".into(),
            others: Vec::new(),
            traits: Vec::new(),
            leader: None,
            switches: Vec::new(),
        }
    }
}

impl Scene {
    /// The scene as command lines, only what differs from `Scene::default()`; reading them in order makes the scene.
    pub fn lines(&self) -> Vec<String> {
        let d = Scene::default();
        let mut out = Vec::new();
        if self.seed != d.seed {
            out.push(format!("/seed {}", self.seed));
        }
        if self.small {
            out.push("/town small".into());
        }
        if self.lived > 0 {
            out.push(format!("/lived {}", self.lived));
        }
        if self.profile != d.profile {
            out.push(format!("/profile {}", self.profile));
        }
        if self.families != d.families {
            out.push(format!("/families {}", self.families));
        }
        if self.time != d.time {
            let day = self.time / GameTime::DAY;
            let time = self.time % GameTime::DAY;
            let prefix = if day == 0 { String::new() } else { format!("+{day} ") };
            out.push(format!("/time {prefix}{:02}:{:02}", time / 3600, time % 3600 / 60));
        }
        if let Some(place) = &self.place {
            out.push(format!("/place {place}"));
        }
        if self.cast != d.cast {
            out.push(format!("/cast {}", self.cast));
        }
        for (sel, at) in &self.others {
            out.push(format!("/add {sel} at {at}"));
        }
        if !self.traits.is_empty() {
            let pairs: Vec<String> = self.traits.iter().map(|(k, v)| format!("{k}={v}")).collect();
            out.push(format!("/trait {}", pairs.join(" ")));
        }
        match self.leader {
            Some(Leader::Calm) => out.push("/leader calm".into()),
            Some(Leader::Neurotic) => out.push("/leader neurotic".into()),
            Some(Leader::Off) => out.push("/leader none".into()),
            None => {}
        }
        for (name, on) in &self.switches {
            out.push(format!("/switch {name} {}", if *on { "on" } else { "off" }));
        }
        out
    }

    /// Folds a Scene-class command into the scene. Err for a command of another class.
    pub fn change(&mut self, c: &Command) -> Result<(), String> {
        if c.class() != Class::Scene {
            return Err(format!("{c:?} is not a scene line"));
        }
        match c {
            Command::Seed(n) => self.seed = *n,
            Command::Town(small) => self.small = *small,
            Command::Lived(days) => self.lived = *days,
            Command::Profile(name) => self.profile = name.clone(),
            Command::Families(modes) => self.families = *modes,
            Command::Time(t) => self.time = *t,
            Command::Place(p) => self.place = p.clone(),
            Command::Cast(word) => self.cast = word.clone(),
            Command::Add { sel, at } => {
                if self.others.len() >= 2 {
                    return Err("at most two others stand by".into());
                }
                self.others.push((sel.clone(), *at));
            }
            Command::Remove(name) => {
                let at = self
                    .others
                    .iter()
                    .position(|(sel, _)| sel.eq_ignore_ascii_case(name))
                    .ok_or_else(|| format!("no one standing by is {name:?}"))?;
                self.others.remove(at);
            }
            Command::Trait(pairs) => {
                for (name, v) in pairs {
                    replace(&mut self.traits, name, *v);
                }
            }
            Command::Leader(l) => self.leader = Some(*l),
            Command::Switch { name, on } => replace(&mut self.switches, name, *on),
            _ => return Err(format!("{c:?} is not a scene line")),
        }
        Ok(())
    }
}

/// Sets the pair of that name, or adds it when there is none.
fn replace<T>(list: &mut Vec<(String, T)>, name: &str, value: T) {
    match list.iter_mut().find(|(n, _)| n == name) {
        Some(pair) => pair.1 = value,
        None => list.push((name.to_string(), value)),
    }
}
