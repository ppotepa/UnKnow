//! The state of a session and its construction: the town built from a scene, one line applied, the status.

use kernel::{GameTime, PersonId};

use super::names::{clock_text, first_name, genesis_world, person_of, profile_text, selector};
use super::{Event, Scene, Session};
use crate::chatlab::command::{parse, Class, Leader};
use crate::dialogs::play::{self, PURSE};
use crate::dialogs::scenario::{Edits, Scenario};
use crate::leader_run::Kind;

impl Session {
    /// A session of `scene` with no line said yet: the town built from the scene and the clock at its first line.
    pub fn new(scene: Scene) -> Result<Session, String> {
        let world = genesis_world(scene.seed, scene.small)?;
        let cast = selector(&world, &scene.cast, scene.seed)?;
        let mut others = Vec::new();
        for (word, at) in &scene.others {
            let sel = selector(&world, word, scene.seed)?;
            let id = person_of(&world, &sel).ok_or_else(|| format!("nobody matches {word:?} in the town of seed {}", scene.seed))?;
            others.push((sel, id, *at));
        }
        let sc = Scenario {
            name: "chat".into(),
            category: "chat".into(),
            seed: scene.seed,
            small: scene.small,
            lived: scene.lived,
            profile: None,
            sel: cast,
            place: scene.place.clone(),
            time: scene.time,
            edits: Edits { traits: scene.traits.clone(), mood: Vec::new(), needs: Vec::new() },
            bystanders: Vec::new(),
            steps: Vec::new(),
        };
        let profile = profile_text(&scene);
        let play::Ready { mut town, who, visitor, notes } = play::setup(&sc, &profile)?;
        town.life.set_family_modes(scene.families);
        town.life.watch_appraisals(true);
        town.life.watch_initiative(true);
        match scene.leader {
            Some(Leader::Calm) => town.enable_leader(Kind::Calm, None),
            Some(Leader::Neurotic) => town.enable_leader(Kind::Neurotic, None),
            Some(Leader::Off) => town.leader = None,
            None => {}
        }
        let mut by: Vec<(PersonId, i32)> = Vec::new();
        for (_, id, at) in others {
            if id == who || by.iter().any(|(b, _)| *b == id) {
                return Err(format!("the same person stands by twice or is the one spoken with (seed {})", scene.seed));
            }
            by.push((id, at));
        }
        let day0 = town.sim.now().0 / GameTime::DAY;
        let mut session = Session {
            base: scene.clone(),
            scene,
            log: Vec::new(),
            town,
            day0,
            who,
            visitor,
            by,
            pending: notes.into_iter().map(Event::Info).collect(),
            why: None,
            last_heard: None,
            reply_mcl: None,
            worded: Vec::new(),
            reply_parts: Vec::new(),
            evidence: None,
            memdir: None,
        };
        session.restand();
        Ok(session)
    }

    /// One line; the events it brought (no status).
    pub fn apply(&mut self, line: &str) -> Vec<Event> {
        let mut out = std::mem::take(&mut self.pending);
        let memdir = self.memdir.clone();
        let mut writes = false;
        match parse(line) {
            Err(e) => out.push(Event::Err(e)),
            Ok(None) => {}
            Ok(Some(cmd)) => {
                writes = cmd.class() != Class::Look;
                self.command(line, cmd, &mut out);
            }
        }
        // A rebuild makes a new session: the folder is kept.
        if self.memdir.is_none() {
            self.memdir = memdir;
        }
        if writes {
            if let Some(e) = self.write_memdir() {
                out.push(Event::Info(e));
            }
        }
        out
    }

    /// The row of the last line said that is still in the log (`/row`).
    pub(crate) fn last_row(&self) -> Option<&Vec<String>> {
        self.log.iter().rev().find_map(|e| e.evidence.as_ref().map(|ev| &ev.row.0))
    }

    /// Writes `DIR/ID-FIRSTNAME.mem` for every resident with records, and `DIR/rows.tsv`: the names of the columns
    /// and the row of each line said that is in the log. A note when that fails. Nothing without a folder.
    /// The folder is the picture of the session now: the files of an earlier export that the new one does not
    /// write are removed (`memexport`), so an undone line or a changed cast leaves no file of someone who is gone.
    pub(crate) fn write_memdir(&self) -> Option<String> {
        let dir = self.memdir.as_ref()?;
        let mem = self.town.life.chat().memory();
        let world = self.town.sim.world();
        let day = self.town.sim.now().day() as u32;
        let mut files: Vec<(String, String)> = mem.people().into_iter()
            .filter_map(|id| world.people.get(id.index()).map(|p| (format!("{}-{}.mem", id.0, first_name(&p.name)), mem.file(id, &p.name, day))))
            .collect();
        let mut rows = vec![crate::chatlab::inspect::ROW_HEAD.join("\t")];
        rows.extend(self.log.iter().filter_map(|e| e.evidence.as_ref()).map(|ev| ev.row.0.join("\t")));
        files.push(("rows.tsv".to_string(), rows.iter().map(|r| format!("{r}\n")).collect()));
        super::memexport::write(dir, &files)
    }

    pub(super) fn attention(&self, target: PersonId) -> (&'static str, String, String) {
        let chat = self.town.life.chat();
        let Some((_, _, mentions, closed)) = chat.thread_of(target, self.visitor) else {
            return ("none", "-".into(), "-".into());
        };
        if closed { return ("closed", "-".into(), "-".into()); }
        let level = chat.engagement_of(target, self.visitor).map_or_else(|| "-".into(), |e| e.to_string());
        let focus = mentions.first().map(play::mention_text).unwrap_or_else(|| "-".into());
        ("open", level, focus)
    }

    /// Status describes only the current conversation, even if an old one is remembered.
    pub fn status(&self) -> Vec<Event> {
        let p = &self.town.sim.world().people[self.who.index()];
        let (thread, listening, focus) = self.attention(self.who);
        let pairs = [
            ("seed", self.scene.seed.to_string()),
            ("profile", self.scene.profile.clone()),
            ("clock", clock_text(self.now(), self.day0)),
            ("place", self.scene.place.clone().unwrap_or_else(|| "any".into())),
            ("cast", format!("{}, {}", p.name, p.trade)),
            ("thread", thread.into()),
            ("listening", listening),
            ("focus", focus),
        ];
        pairs.into_iter().map(|(k, v)| Event::Status { key: k.into(), value: v }).collect()
    }

    pub(super) fn now(&self) -> u64 {
        self.town.sim.now().0
    }

    /// The person of the cast or of the others, by first name.
    pub(super) fn named(&self, name: &str) -> Option<PersonId> {
        let people = &self.town.sim.world().people;
        std::iter::once(self.who)
            .chain(self.by.iter().map(|(id, _)| *id))
            .find(|id| first_name(&people[id.index()].name).eq_ignore_ascii_case(name))
    }

    pub(super) fn restand(&mut self) {
        let stand = play::stand_of(&self.town, self.who, self.visitor);
        crate::spot::put_visitor(&mut self.town, stand, PURSE);
        if !self.by.is_empty() {
            let world = self.town.sim.world();
            let placed = self.by.iter().map(|(b, d)| crate::spot::beside(world, stand, *b, *d)).collect();
            self.town.life.place_residents(placed);
        }
    }
}
