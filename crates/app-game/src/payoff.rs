//! Being paid, told to the player. The town pays a request by itself once a backer holds that the
//! player did the deed (`town::request`); the player need not report. This file only narrates it:
//! a toast ("Alta paid you 20 coins for the boar. Alta saw it."), a line in the Journal tab, and a
//! "+20" beside the purse for a few seconds. Payment stays automatic; nothing here touches the town,
//! the simulation or any hash (the toast is set directly, so no "saw" line is written to the chat).

use crate::game::Game;
use kernel::PersonId;
use overmind::Op;
use town::{Act, Cause, Report, What};
use world::Evidence;

/// Frames the "+N" stays by the purse (about two and a half seconds).
const GAIN_FRAMES: u64 = 150;
/// Frames the toast stays up, as `say_toast` keeps it.
const TOAST_FRAMES: u64 = 240;

/// Coins the player was just paid, until a frame. In no hash.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Gain {
    pub coins: u32,
    pub until: u64,
}

/// The first letter of a sentence in capitals.
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

impl Game {
    /// The coins to show beside the purse now, if the player was paid a moment ago.
    pub(crate) fn gain_now(&self) -> Option<u32> {
        self.board_view.gain.filter(|g| g.until > self.age && g.coins > 0).map(|g| g.coins)
    }

    /// What a request was for, as the words after "for": "the boar", "the bread".
    fn request_object(&self, request: u32) -> Option<String> {
        let g = *self.life.request(request)?.want.gist();
        match (g.patient, g.thing) {
            (world::Who::Beast(b), _) if g.verb == "Kill" => Some(format!("the {}", world::beast::word(b))),
            (_, world::Stuff::Item(i)) => Some(format!("the {}", world::items::Item::ALL.get(i as usize).map_or("thing", |t| t.graph_name()).to_lowercase())),
            _ => None,
        }
    }

    /// How the one who paid came to know: seen, or heard (from whom, when that is known to the player).
    fn how_known(&self, known: PersonId, held: Option<&know::claim::Claim>) -> String {
        let name = capital(&self.mind_names().seen(known));
        let Some(belief) = held.and_then(|c| self.soc.minds.held(known, c)) else { return format!("{name} knew of it.") };
        match belief.evidence {
            Evidence::Witnessed | Evidence::Own => format!("{name} saw it."),
            _ => match belief.teller.filter(|t| self.known.named(*t)) {
                Some(t) => format!("{name} heard it from {}.", self.mind_names().seen(t)),
                None => format!("{name} heard of it."),
            },
        }
    }

    /// Tells the player of coins paid to them in these reports: a line for each request settled (its own
    /// payers, its own object, how its author knew), then one toast, the Journal lines and the "+N" mark.
    /// A `Pay` belongs to the `Done` it follows (its first cause is that report's mark); a `Pay` with no
    /// `Done` in the batch is told on its own, without a reason.
    pub(crate) fn narrate_pay(&mut self, reports: &[Report]) {
        let me = self.player;
        let pays = |mark: Option<u32>| -> (Vec<PersonId>, u32) {
            let mut payers: Vec<PersonId> = Vec::new();
            let mut total = 0u32;
            for r in reports {
                let What::Op { op: Op::Pay { from, to, n }, .. } = &r.what else { continue };
                let follows = match r.because[0] {
                    Cause::Mark(m) => Some(m),
                    _ => None,
                };
                let of_done = reports.iter().any(|d| matches!(d.what, What::Act(Act::Done { by, .. }) if by == me) && Some(d.mark) == follows);
                if *to == me && *n > 0 && (mark.is_some() && follows == mark || mark.is_none() && !of_done) {
                    total += *n;
                    if !payers.contains(from) {
                        payers.push(*from);
                    }
                }
            }
            (payers, total)
        };
        let mut lines: Vec<String> = Vec::new();
        let mut sum = 0u32;
        let mut tell = |g: &Game, payers: Vec<PersonId>, total: u32, done: Option<(u32, PersonId, Option<know::claim::Claim>)>| {
            if total == 0 {
                return;
            }
            let names: Vec<String> = payers.iter().map(|p| capital(&g.mind_names().seen(*p))).collect();
            let who = match names.as_slice() {
                [one] => one.clone(),
                [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
                [] => return,
            };
            let coins = if total == 1 { "1 coin".to_string() } else { format!("{total} coins") };
            let what = done.as_ref().and_then(|(id, _, _)| g.request_object(*id)).map(|o| format!(" for {o}")).unwrap_or_default();
            let mut line = format!("{who} paid you {coins}{what}.");
            if let Some((_, known, held)) = &done {
                line = format!("{line} {}", g.how_known(*known, held.as_ref()));
            }
            sum += total;
            lines.push(line);
        };
        for r in reports {
            if let What::Act(Act::Done { request, by, known }) = &r.what {
                if *by == me {
                    let (payers, total) = pays(Some(r.mark));
                    tell(self, payers, total, Some((*request, *known, r.because[0].claim().cloned())));
                }
            }
        }
        let (payers, total) = pays(None);
        tell(self, payers, total, None);
        if lines.is_empty() {
            return;
        }
        let day = crate::side::status::day_number(self, self.sim.now().day());
        for l in &lines {
            self.diary.push(format!("Day {day}: {l}"));
        }
        // Not `say_toast`: that would also write a "saw" line into the chat for what the town did.
        self.toast = Some((lines.join(" "), self.age + TOAST_FRAMES));
        let kept = self.gain_now().unwrap_or(0);
        self.board_view.gain = Some(Gain { coins: kept + sum, until: self.age + GAIN_FRAMES });
    }
}

/// Draws "+N" over the status strip `r` of the side, at its right end beside the coins.
pub(crate) fn draw_status_mark(p: &mut pane::Painter, font: &pane::Font, theme: &pane::Theme, g: &Game, r: pane::Rect) {
    let Some(n) = g.gain_now() else { return };
    let text = format!("+{n}");
    let w = font.measure_as(&text, pane::Role::Body);
    font.draw_as(p, r.x + r.w - 6 - w, r.y + 3, &text, theme.accent, pane::Role::Body);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        Game::new(&world::Params::default(), 16)
    }

    fn pay(from: PersonId, to: PersonId, n: u32) -> Report {
        Report { mark: 1, place: None, what: What::Op { op: Op::Pay { from, to, n }, before: 30, after: 30 - n as i32 }, because: [Cause::None, Cause::None] }
    }

    #[test]
    fn coins_paid_to_the_player_are_told_written_and_marked() {
        let mut g = game();
        let (me, payer) = (g.player, PersonId(0));
        g.toast = None;
        g.narrate_pay(&[pay(payer, me, 20)]);
        let toast = g.toast.as_ref().map(|t| t.0.clone()).unwrap_or_default();
        assert!(toast.contains("paid you 20 coins"), "{toast}");
        assert!(g.diary.last().is_some_and(|l| l.contains("paid you 20 coins")), "{:?}", g.diary);
        assert_eq!(g.gain_now(), Some(20));
        g.age += GAIN_FRAMES;
        assert_eq!(g.gain_now(), None, "the mark runs out by the frame count");
    }

    #[test]
    fn coins_paid_to_someone_else_say_nothing() {
        let mut g = game();
        let (me, payer) = (g.player, PersonId(0));
        g.toast = None;
        g.narrate_pay(&[pay(payer, PersonId(1), 5), pay(me, payer, 3)]);
        assert!(g.toast.is_none() && g.diary.is_empty() && g.gain_now().is_none());
    }

    #[test]
    fn two_payers_are_one_toast_and_the_sum() {
        let mut g = game();
        let me = g.player;
        g.narrate_pay(&[pay(PersonId(0), me, 20), pay(PersonId(1), me, 5)]);
        assert_eq!(g.gain_now(), Some(25));
        let toast = g.toast.as_ref().map(|t| t.0.clone()).unwrap_or_default();
        assert!(toast.contains(" and ") && toast.contains("25 coins"), "{toast}");
    }
}

#[cfg(test)]
mod pairing_tests {
    use super::*;

    fn pay(from: u32, to: PersonId, n: u32, done: u32) -> Report {
        Report { mark: 10 + from, place: None, what: What::Op { op: Op::Pay { from: PersonId(from), to, n }, before: 30, after: 30 - n as i32 }, because: [Cause::Mark(done), Cause::None] }
    }

    fn done(mark: u32, request: u32, me: PersonId) -> Report {
        Report { mark, place: None, what: What::Act(Act::Done { request, by: me, known: PersonId(0) }), because: [Cause::None, Cause::None] }
    }

    #[test]
    fn two_requests_settled_in_one_batch_are_two_lines_each_with_its_own_payer_and_sum() {
        let mut g = Game::new(&world::Params::default(), 16);
        let me = g.player;
        let batch = [done(1, 1, me), pay(0, me, 20, 1), done(2, 2, me), pay(1, me, 5, 2)];
        g.narrate_pay(&batch);
        assert_eq!(g.diary.len(), 2, "{:?}", g.diary);
        assert!(g.diary[0].contains("20 coins") && !g.diary[0].contains("5 coins"), "{:?}", g.diary);
        assert!(g.diary[1].contains("5 coins") && !g.diary[1].contains("20 coins"), "{:?}", g.diary);
        assert_eq!(g.gain_now(), Some(25));
    }
}
