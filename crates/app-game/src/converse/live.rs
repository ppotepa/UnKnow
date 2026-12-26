//! The pace of a talk that is open: when the town's clock runs at the talk's pace and when a talk is left.

use super::*;

/// Frames in one second at the player's desk: a frame is a sixtieth of a second.
const FRAMES_PER_SECOND: u32 = 60;
/// Frames per game second while a talk is open, from the talk's pace (`town::wait::DESK_SECOND`).
const TALK_FRAMES: u64 = (FRAMES_PER_SECOND / town::wait::DESK_SECOND) as u64;

impl Game {
    /// True while the town's clock runs at the talk's pace: a talk or a group talk is open,
    /// not a trade, or the player talks with somebody face to face, and nothing else has the keys.
    pub(super) fn talk_runs(&self) -> bool {
        (self.conv.as_ref().is_some_and(|c| !c.trade) || self.say.face.is_some()) && self.winter_cursor().is_none() && self.reading.is_none() && self.offer.is_none()
    }

    /// True on the frames of a talk on which the town moves a game second.
    pub(crate) fn talk_due(&self) -> bool {
        self.talk_runs() && self.age.is_multiple_of(TALK_FRAMES)
    }

    /// Lets the person addressed go once their talk is over, and cuts the talk short when
    /// the winter register takes the keys at the bell or at dawn.
    pub(crate) fn keep_talk(&mut self) {
        let Some(w) = self.life.waiting().copied() else { return };
        let open = self.conv.as_ref().is_some_and(|c| c.who == w.who && c.group_id.is_none() && !c.trade && c.stage != Stage::Over) || self.say.face == Some(w.who);
        let mut cx = town::Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        if open && self.winter.as_ref().is_some_and(|s| s.cursor.is_some()) {
            self.life.leave_talk(town::wait::Why::Bell, &mut cx);
            self.talk_left(w.who, town::wait::Why::Bell);
        } else if !open {
            self.life.end_talk(&mut cx);
        }
    }

    /// After the town moved during a talk: the person addressed may grow restless, be
    /// called away, or leave when the wait runs out.
    pub(crate) fn watch_talk(&mut self) {
        let Some(who) = self.life.waiting().map(|w| w.who) else { return };
        let mut cx = town::Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        if let Some(town::wait::Watch::Left(why)) = self.life.watch_talk(&mut cx) {
            self.talk_left(who, why);
        }
    }

    /// The person addressed left the talk: the report goes into the chronicle, a line into
    /// their thread, and the composer closes.
    pub(super) fn talk_left(&mut self, who: PersonId, why: town::wait::Why) {
        let reports = self.life.take();
        self.write_town(&reports);
        let seen = self.mind_names().seen(who);
        let mut name = seen.chars();
        let name = name.next().map_or(String::new(), |c| c.to_uppercase().chain(name).collect());
        let text = match why {
            town::wait::Why::Patience => format!("{name} has waited long enough and walks away."),
            town::wait::Why::Sleep => format!("{name} goes off to bed."),
            town::wait::Why::Called => format!("{name} is wanted elsewhere and goes."),
            town::wait::Why::Bell => format!("The bell rings, and {name} goes."),
        };
        self.note_line_claim(crate::lines::Thread::Person(who), crate::lines::Source::Saw, Some(who), text.clone(), None);
        self.toast = Some((text, self.age + 180));
        self.conv = None;
        self.say.face = None;
    }
}
