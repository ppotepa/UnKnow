//! The options of a run as a save writes them: the option lines, their reading and how they configure a town.

use std::io;

use town::features::Organic;
use town::living::Without;
use world::{Params, Scenario};

use crate::{leader_run, Town};

/// Every option that changes a run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// `rules`, `net` or `compare`.
    pub will: String,
    /// `off` or `bandit`.
    pub learn: String,
    pub affect: bool,
    /// The living world; on whenever there is a visitor or the road scenario.
    pub living: bool,
    pub group: bool,
    /// The learned social expectations (`--culture on`), moved only by what the people live.
    pub culture: bool,
    /// Whether a visitor stands in the town (the inputs go through it).
    pub visitor: bool,
    /// Organic speech (`--speech organic`); written only when on.
    pub speech: bool,
    pub features: Features,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Features {
    pub memory: bool,
    pub nested: bool,
    pub organic: Organic,
    pub leader: Option<leader_run::Kind>,
    pub leader_change: Option<u32>,
    pub council: Option<usize>,
    pub state: bool,
    pub collective: bool,
    pub attention: bool,
    pub person_reward: bool,
    pub no_talk: bool,
}

impl Features {
    const FLAGS: [&str; 7] = ["memory", "nested", "state-watch", "collective", "attention", "person-reward", "no-talk"];

    fn lines(&self) -> impl Iterator<Item = String> + '_ {
        let flags = [self.memory, self.nested, self.state, self.collective, self.attention, self.person_reward, self.no_talk];
        let organic = self.organic.enabled_names().collect::<Vec<_>>().join(",");
        Self::FLAGS.into_iter().zip(flags).filter(|(_, on)| *on).map(|(key, _)| format!("{key}=on"))
            .chain((!organic.is_empty()).then(|| format!("organic={organic}")))
            .chain(self.leader.map(|kind| format!("leader={}", kind.name())))
            .chain(self.leader_change.map(|day| format!("leader-change={day}")))
            .chain(self.council.map(|size| format!("council={size}")))
    }

    fn from_pairs(kv: &std::collections::BTreeMap<&str, &str>) -> Result<Self, String> {
        let flag = |name| match kv.get(name).copied() {
            None | Some("off") => Ok(false),
            Some("on") => Ok(true),
            Some(value) => Err(format!("bad {name} {value:?}")),
        };
        let [memory, nested, state, collective, attention, person_reward, no_talk] = Self::FLAGS.map(flag);
        let leader_change = kv.get("leader-change").map(|day| day.parse().map_err(|_| "bad leader-change".to_string())).transpose()?;
        let council = kv.get("council").map(|size| size.parse::<usize>().ok().filter(|n| (2..=9).contains(n))
            .ok_or_else(|| "bad council size".to_string())).transpose()?;
        Ok(Self {
            memory: memory?, nested: nested?, state: state?, collective: collective?, attention: attention?,
            person_reward: person_reward?, no_talk: no_talk?,
            organic: kv.get("organic").map_or_else(|| Ok(Organic::default()), |value| Organic::parse(value))?,
            leader: leader_run::parse_kind(kv.get("leader").copied())?, leader_change, council,
        })
    }
}

impl Options {
    /// The minds configuration these options ask for.
    pub(super) fn minds(&self) -> io::Result<Option<town::minds::Config>> {
        let word = |w: &str, off: &str| if w == off { None } else { Some(w.to_string()) };
        crate::run_options::minds_config(word(&self.will, "rules").as_deref(), word(&self.learn, "off").as_deref())
    }

    /// The identity of the minds configuration, `town-rules-1` when the rules alone choose.
    pub fn minds_version(&self) -> io::Result<String> {
        Ok(self.minds()?.map_or_else(|| "town-rules-1".to_string(), |c| c.version_with(self.affect)))
    }

    /// Applies the stateful options in the order used by ordinary runs and replays.
    pub(crate) fn configure(&self, town: &mut Town, params: &Params, fixture: bool, without: &[Without]) {
        let flags = &self.features;
        if self.affect { town.enable_affect(); }
        if self.living && !fixture { town.enable_living(); town.set_without(without); }
        if self.culture { town.enable_culture(); }
        if self.speech { town.enable_organic_speech(); }
        if flags.state { town.enable_state(); }
        if flags.collective { town.enable_collective(); }
        if flags.memory { town.enable_memory(); }
        if flags.nested { town.life.set_nested(true); }
        town.life.set_organic(flags.organic);
        if flags.attention {
            let centre = i32::from(params.size) / 2;
            town.life.set_attention(Some(world::Pos { x: centre, y: centre }), town::attention::Config::DEFAULT);
        }
        if flags.person_reward { town.enable_person_reward(); }
        if let Some(kind) = flags.leader {
            town.enable_leader(kind, flags.leader_change);
            if let (Some(size), Some(run)) = (flags.council, town.leader.as_mut()) {
                run.council = leader_run::CouncilRun::new(&town.soc, town.sim.world(), size);
                if let Some(council) = &run.council {
                    run.chain.lead.leader.character = council.council.chair.character;
                }
            }
        }
        if flags.no_talk {
            town.life.set_mute(true);
            town.sim.set_contact(false);
            town.sim.set_tidings(false);
        }
    }
}

/// The keys of the option lines of a save (and of a run record that carries options).
pub(crate) fn option_key(key: &str) -> bool {
    matches!(key, "scenario" | "will" | "learn" | "affect" | "living" | "group" | "culture" | "without"
        | "visitor" | "speech" | "organic" | "leader" | "leader-change" | "council") || Features::FLAGS.contains(&key)
}

impl Options {
    /// The option lines as a save writes them: `culture` and `without` only when set.
    pub(crate) fn lines(&self, scenario: Scenario, without: &[Without]) -> Vec<String> {
        let mut v = vec![
            format!("scenario={}", match scenario { Scenario::Road => "road", Scenario::Towns => "towns", Scenario::Town => "town" }),
            format!("will={}", self.will),
            format!("learn={}", self.learn),
            format!("affect={}", onoff(self.affect)),
            format!("living={}", onoff(self.living)),
            format!("group={}", onoff(self.group)),
        ];
        if self.culture {
            v.push("culture=on".to_string());
        }
        if !without.is_empty() {
            v.push(format!("without={}", without.iter().map(|w| w.name()).collect::<Vec<_>>().join(",")));
        }
        v.push(format!("visitor={}", onoff(self.visitor)));
        if self.speech {
            v.push("speech=organic".to_string());
        }
        v.extend(self.features.lines());
        v
    }

    /// Reads the option lines back; absent optional settings retain their defaults.
    pub(crate) fn from_pairs(kv: &std::collections::BTreeMap<&str, &str>) -> Result<(Options, Scenario, Vec<Without>), String> {
        let get = |k: &str| kv.get(k).copied().ok_or_else(|| format!("missing {k}"));
        let flag = |k: &str| match get(k)? {
            "on" => Ok(true),
            "off" => Ok(false),
            o => Err(format!("bad {k} {o:?}")),
        };
        let scenario = match get("scenario")? {
            "town" => Scenario::Town,
            "road" => Scenario::Road,
            "towns" => Scenario::Towns,
            o => return Err(format!("unknown scenario {o:?}")),
        };
        let without = match kv.get("without") {
            None => Vec::new(),
            Some(v) => v.split(',').map(|w| Without::parse(w).ok_or_else(|| format!("unknown without {w:?}"))).collect::<Result<Vec<_>, _>>()?,
        };
        let culture = if kv.contains_key("culture") { flag("culture")? } else { false };
        let speech = match kv.get("speech").copied() {
            None | Some("old") => false,
            Some("organic") => true,
            Some(o) => return Err(format!("unknown speech {o:?}")),
        };
        let opts = Options { will: get("will")?.to_string(), learn: get("learn")?.to_string(), affect: flag("affect")?, living: flag("living")?, group: flag("group")?, culture, visitor: flag("visitor")?, speech, features: Features::from_pairs(kv)? };
        Ok((opts, scenario, without))
    }
}

fn onoff(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}
