//! The switches of a town and what a step of it keeps: culture, affect, speech mode, attention and the counts. Split out of `lib.rs` (card A03); the fields stay in `Life`.

use super::*;
use kernel::Unit;

/// Percent intensity of the insult in the mildest quarrel (two calm people): a third of the strongest.
const QUARREL_MILD: u8 = 20;
/// Percent intensity of the insult in the strongest quarrel (two people at the top of irritability),
/// about that of an insult in the other social events (60 to 80).
const QUARREL_STRONG: u8 = 60;
/// Hostility (percent) toward the other from which a quarrel adds less.
const QUARREL_DAMPED_FROM: u8 = 50;
/// Percent of the insult a quarrel keeps when the one who feels it already holds `QUARREL_DAMPED_FROM`.
const QUARREL_DAMPED: u8 = 25;

impl Life {
    /// Turns the learned expectations on: each person's start from temperament and a
    /// draw, the localities from the home doors. Off by default; call it once, at the start of a run.
    pub fn set_culture(&mut self, sim: &Sim) {
        let world = sim.world();
        let c = culture::Culture::new(world, &world::terrain::Terrain::new(world.map.clone()), self.seed);
        self.projects.set_norms(c.view());
        self.culture = Some(c);
    }

    /// Renews, each morning, who knows whom, for the culture's idea of a stranger.
    pub(crate) fn culture_known(&mut self, cx: &Ctx) {
        let Some(c) = self.culture.as_mut() else { return };
        let n = self.folk as u32;
        let mut pairs = Vec::new();
        for a in 0..n {
            for b in 0..n {
                if a != b && cx.soc.minds.relation(PersonId(a), PersonId(b)).familiarity >= culture::KNOWN {
                    pairs.push((a, b));
                }
            }
        }
        c.set_known(pairs);
    }

    /// A heated talk is a quarrel: each of the two feels an insult by the other, as strong as
    /// the two are irritable (`QUARREL_MILD` to `QUARREL_STRONG`), and less when each already
    /// holds hostility toward the other (`QUARREL_DAMPED`), so that hostility, which makes answers
    /// curt, cannot feed itself to a runaway. Bystanders feel nothing. Does nothing while the
    /// affect model is off.
    pub(crate) fn feel_quarrel(&mut self, a: PersonId, b: PersonId, cx: &mut Ctx) {
        if !self.affect || !cx.soc.affect_on() || a == b || a.index() >= self.folk || b.index() >= self.folk {
            return;
        }
        cx.soc.set_clock(cx.sim.now());
        let heat = u32::from(cx.sim.tension(a).irritability.0) + u32::from(cx.sim.tension(b).irritability.0);
        let span = u32::from(QUARREL_STRONG - QUARREL_MILD);
        let strong = u32::from(QUARREL_MILD) + span * heat / (2 * u32::from(u16::MAX));
        for (who, by) in [(a, b), (b, a)] {
            let holds = cx.soc.relation_view(who, by).is_some_and(|r| r.hostility >= Unit::from_percent(QUARREL_DAMPED_FROM));
            let percent = if holds { strong * u32::from(QUARREL_DAMPED) / 100 } else { strong };
            // The tension the insult would add is left out: the quarrel already raised irritability in
            // `sim`, and counting it twice makes quarrels breed quarrels.
            let before = cx.sim.tension(who);
            cx.soc.feel_social(who, overmind::affect::Social::Insult, Some(by), Unit::from_percent(percent as u8), before);
        }
    }

    /// Two residents spoke (a quarrel when `heated`): both live it, when the culture is on.
    pub(crate) fn culture_talk(&mut self, a: PersonId, b: PersonId, heated: bool, day: u32) {
        if let Some(c) = self.culture.as_mut() {
            c.feed_talk(a, b, heated, day);
        }
    }

    /// Chooses the speech system (`--speech old|organic`); call it right after the town starts.
    pub fn set_speech_mode(&mut self, mode: organic::SpeechMode) {
        self.speech_mode = mode;
        // Tastes and appraisal of gifts take part only in organic speech.
        self.chat.set_tastes(if mode == organic::SpeechMode::Organic { overmind::Tastes::on(self.seed) } else { overmind::Tastes::off() });
        // Every resident comes from the one settlement; travellers get their own origin on arrival.
        self.chat.set_variants(if mode == organic::SpeechMode::Organic { variants::Variants::new(self.seed, &vec![0; self.folk]) } else { variants::Variants::off() });
    }

    /// The speech system that runs.
    pub fn speech_mode(&self) -> organic::SpeechMode {
        self.speech_mode
    }

    /// The expectations, when on.
    pub fn culture(&self) -> Option<&culture::Culture> {
        self.culture.as_ref()
    }

    /// The expectations, for setting up a counterfactual.
    pub fn culture_mut(&mut self) -> Option<&mut culture::Culture> {
        self.culture.as_mut()
    }

    /// The shared projects, such as roads.
    pub fn projects(&self) -> &project::Projects {
        &self.projects
    }

    /// The minds of the residents, when on (research views and saves).
    pub fn minds(&self) -> Option<&minds::Minds> {
        self.minds.as_ref()
    }

    /// The minds to change, for the trainer's tap and the wide read (packet 7S4).
    pub fn minds_mut(&mut self) -> Option<&mut minds::Minds> {
        self.minds.as_mut()
    }

    /// The living world, when on.
    pub fn living(&self) -> Option<&living::Living> {
        self.living.as_ref()
    }

    /// The living world to change, for a driver that acts as a person (the scripted player of
    /// `app-headless`): what it does goes through the ledger's and the handle's own operations.
    pub fn living_mut(&mut self) -> Option<&mut living::Living> {
        self.living.as_mut()
    }

    /// Turns the affect model on or off for this town and its society (packet E1, see
    /// `overmind::affect`). Off, nothing is appraised, recovered or changed in what people do,
    /// and every digest is as it was. Call it once, at the start of a run.
    pub fn set_affect(&mut self, on: bool, soc: &mut Society) {
        self.affect = on;
        if on {
            soc.enable_affect();
            let now = self.next_tick.0 / GameTime::HOUR * GameTime::HOUR;
            self.feel_next = GameTime(now + GameTime::HOUR);
            if let Some(m) = self.minds.as_mut() {
                m.enable_affect(self.seed, self.folk);
            }
        }
    }

    /// True when the affect model is on.
    pub fn affect_on(&self) -> bool {
        self.affect
    }

    /// Once per game hour, every person whose feelings are not at rest recovers an hour. Tension
    /// recovers in `sim` by itself, so only `Feelings` move here.
    pub(crate) fn feel_hour(&mut self, cx: &mut Ctx) {
        if let Some(n) = self.needs.as_mut() {
            n.step(cx.sim);
        }
        self.heal_hours(cx);
        self.chat_tick(cx);
        if self.speech_mode == organic::SpeechMode::Organic {
            self.motive_tick(cx);
        }
        let now = cx.sim.now();
        // Every social event felt from here until the next hour is dated by this clock.
        cx.soc.set_clock(now);
        if !self.affect || now < self.feel_next {
            return;
        }
        let hours = 1 + now.since(self.feel_next) / GameTime::HOUR;
        self.feel_next = self.feel_next.plus(hours * GameTime::HOUR);
        for i in 0..self.folk as u32 {
            if cx.soc.stirred(PersonId(i)) {
                cx.soc.recover_feelings(PersonId(i), (hours * 60) as u32);
            }
        }
    }

    /// What the run has used so far (packet 7S6). In no hash.
    pub fn usage(&self) -> &usage::Usage {
        &self.usage
    }

    /// Turns the levels of cognitive detail on around `focus` (the player's tile), or off with
    /// `None`. Off by default; on, far residents take their once-a-minute turn less often.
    pub fn set_attention(&mut self, focus: Option<world::Pos>, cfg: attention::Config) {
        self.attention = focus.map(|f| attention::Attention::new(f, cfg, self.folk));
    }

    /// A person leaves the town (`--remove-person`, E-08): their work, meals and own talk stop. The
    /// living world must be on (it holds the work); with it off nothing happens.
    pub fn remove_person(&mut self, who: kernel::PersonId) {
        if let Some(l) = self.living.as_mut() {
            l.remove_person(who);
        }
    }

    /// A resident returns with the same hunger and possessions they left with.
    pub fn return_person(&mut self, who: kernel::PersonId) {
        if let Some(l) = self.living.as_mut() {
            l.return_person(who);
        }
    }

    /// Turns residents' own talk off (`--no-talk`, E-09): the motive pass says nothing, so nothing is
    /// asked, offered or told by choice; replies to a player and the old talk paths are not touched.
    pub fn set_mute(&mut self, on: bool) {
        self.mute = on;
    }

    /// Turns belief about belief on (`--nested on`, 5S9): chains are noted from tellings and the asking step uses them.
    pub fn set_nested(&mut self, on: bool) {
        self.nested = on;
    }

    /// Sets the switches of organic talk (`--organic LIST`, `features.rs`); all off by default. An option, in no hash.
    pub fn set_organic(&mut self, o: features::Organic) {
        self.chat.set_organic(o);
    }

    /// The switches of organic talk now set (the chat holds them).
    pub fn organic(&self) -> features::Organic {
        self.chat.organic()
    }

    /// Moves the focus of the levels to where the player now stands; nothing when they are off.
    pub fn move_focus(&mut self, to: world::Pos) {
        if let Some(a) = self.attention.as_mut() {
            a.set_focus(to);
        }
    }

    /// The levels, when on (their counts and the longest span between turns).
    pub fn attention(&self) -> Option<&attention::Attention> {
        self.attention.as_ref()
    }

    /// The kept needs of tiredness and cold, when the living world is on (read by the person's reward, 7S2).
    pub fn kept_needs(&self) -> Option<&drive::Needs> {
        self.needs.as_ref()
    }
}
