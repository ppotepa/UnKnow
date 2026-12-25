//! The sound of a session between frames: the effects and the music's director.

use crate::game::Game;
use crate::music;
use audio::Music;

/// What the game sounds like between frames: the music, its director, and what was
/// last heard, so that each step, line and bell sounds once.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) struct Sound {
    pub(crate) music: Music,
    pub(crate) director: music::Director,
    pub(crate) breath: music::Breath,
    pub(crate) said: usize,
    pub(crate) last: kernel::GameTime,
    pub(crate) walked: u32,
}

#[cfg_attr(not(windows), allow(dead_code))]
impl Sound {
    pub(crate) fn new(game: &Game) -> Self {
        let seed = game.sim.world().params.seed;
        Sound { music: Music::new(seed), director: music::Director::new(), breath: music::Breath::new(seed), said: 0, last: game.sim.now(), walked: game.walked }
    }

    /// Turns what just happened in the game into notes: steps and speech on the effect
    /// voices, and the director's orders to the music (docs/music-knowledge.md).
    pub(crate) fn cues(&mut self, game: &Game) {
        let heard = game.audible;
        self.music.set_music(heard.music);
        self.music.set_volume((u32::from(audio::music::DEFAULT_VOLUME) * u32::from(heard.volume.min(100)) / 100) as u8);
        // A talk changes no theme: the music steps back under it.
        self.music.duck(if game.conv.is_some() { music::TALK_DUCK } else { 100 });
        // One footstep for every sixteen steps walked, however many of them a turn of the loop ran.
        if (game.walked + 15) / 16 > (self.walked + 15) / 16 && heard.effects {
            self.music.effect(0, audio::footstep(false));
        }
        self.walked = game.walked;
        // Only a line of the player's own talk blips. Every bubble of the town's chatter did
        // before, which in a living town was a blip every second or two.
        let said = game.conv.as_ref().map_or(0, |c| c.talk.exchanges() as usize);
        if said > self.said && heard.effects {
            self.music.blip(game.age as u32);
        }
        self.said = said;
        let now = music::situation(game, self.last);
        self.last = game.sim.now();
        for order in self.director.update(&now) {
            match order {
                music::Order::Cue(c) => self.music.cue(c),
                music::Order::Stinger(t) if heard.music => self.music.stinger(t),
                music::Order::Stinger(_) => {}
            }
        }
        let rest = self.breath.update(self.music.now().theme, self.music.passes());
        self.music.rest(rest);
    }
}
