//! Player controls and player-heard transcript for public group conversations.

use crate::converse::{Conversation, Item, Pick, Stage};
use crate::game::{Bubble, Game};
use kernel::PersonId;
use talk::{Act, Move, Tone};
use town::{Cause, Ctx, What};
use know::claim::Claim;

const PLAYER_REACH: u32 = 5;
const MAX_TRANSCRIPT: usize = 48;

/// A group turn that the town explicitly reported to the player.
pub(crate) struct GroupLine {
    pub id: u32,
    pub from: PersonId,
    pub to: PersonId,
    pub claim: Claim,
    pub private: bool,
    pub text: String,
}

impl Game {
    /// An active group at this place with at least one member in reach.
    pub(crate) fn group_conversation_here(&self) -> Option<(u32, Vec<PersonId>)> {
        let inside_place = self.room_place();
        let (place, inside) = match inside_place {
            Some(place) => (place, true),
            None => (self.place_here(), false),
        };
        // a building may have a circle in each room: the one with a member by the player
        let near = |who: PersonId| who != self.player && self.with_player(who) && self.tile_of(who).steps_to(self.player_tile()) <= PLAYER_REACH;
        let (id, members) = self.life.group_with(place, inside, near)?;
        Some((id, members.to_vec()))
    }

    /// Opens the shared transcript and controls for a group in reach.
    pub(crate) fn begin_group_conversation(&mut self, id: u32) {
        let Some((here, members)) = self.group_conversation_here() else { return };
        if here != id { return; }
        let who = members.iter().copied().find(|&p| p != self.player).unwrap_or(self.player);
        self.held = [false; 4];
        self.conv = Some(Conversation {
            who,
            talk: talk::Talk::new(),
            stage: Stage::Group,
            cursor: 0,
            group: 1,
            act: Act::Tell,
            topic: None,
            said: String::new(),
            line: self.transcript(id),
            overheard: Vec::new(),
            trade: false,
            deal: None,
            town: false,
            reply: None,
            request: None,
            group_id: Some(id),
            group_target: None,
            group_claim: None,
            haggle: None,
            cart: crate::converse::Cart::default(),
        });
    }

    /// Records group words only when the town says the player heard them.
    pub(crate) fn observe_group_reports(&mut self, reports: &[town::Report]) {
        if !self.observing { return; }
        for report in reports {
            let What::GroupTold { id, from, to, private, primary, .. } = &report.what else { continue };
            if *to != self.player { continue; }
            let (id, from, to, private, primary) = (*id, *from, *to, *private, *primary);
            let claim = report.claim().expect("a group telling carries a claim");
            let text = self.words_claim(from, to, Act::Tell, Tone::Plain, Some(&claim), None);
            let label = self.mind_names().seen(from);
            self.note_line_claim(crate::lines::Thread::Group(id), crate::lines::Source::Heard, Some(from), text.clone(), Some(&claim));
            let line = GroupLine { id, from, to, claim: claim.clone(), private, text: format!("{label}: {text}") };
            self.group_lines.push(line);
            if self.group_lines.len() > MAX_TRANSCRIPT {
                self.group_lines.remove(0);
            }
            // Primary public turns already use the existing distance-aware
            // Hearing path; private and secondary turns need a local bubble.
            if private || !primary {
                self.bubbles.push(Bubble { who: from, text: format!("{label}: {text}"), until: self.age + 210 });
            }
            let transcript = self.transcript(id);
            if let Some(conv) = self.conv.as_mut().filter(|c| c.group_id == Some(id)) {
                conv.line = transcript;
            }
        }
    }

    fn transcript(&self, id: u32) -> String {
        let mut lines: Vec<_> = self.group_lines.iter().filter(|line| line.id == id)
            .rev().take(6).map(|line| line.text.as_str()).collect();
        lines.reverse();
        if lines.is_empty() { "You have heard no part of this conversation yet.".to_string() }
        else { lines.join("\n") }
    }

    /// Membership lasts only while a passive listener remains near the group.
    pub(crate) fn keep_group_reach(&mut self) {
        let Some(id) = self.listening_group else { return };
        let still_here = self.group_conversation_here().is_some_and(|(current, _)| current == id);
        if still_here { return; }
        self.life.leave_group(id, self.player, Cause::None);
        let reports = self.life.take();
        self.apply_group_reports(reports);
        self.listening_group = None;
    }
}

pub(crate) fn menu(game: &Game, conv: &Conversation) -> Vec<Item> {
    let Some(id) = conv.group_id else { return Vec::new() };
    let members = game.group_conversation_here().filter(|(current, _)| *current == id)
        .map(|(_, members)| members).unwrap_or_default();
    let joined = members.contains(&game.player);
    match conv.stage {
        Stage::Group => {
            let mut rows = vec![Item { label: "Listen and return to the town".into(), pick: Pick::Listen }];
            if joined {
                rows.push(Item { label: "Address someone".into(), pick: Pick::Nothing });
                rows.push(Item { label: "Leave the conversation".into(), pick: Pick::LeaveGroup });
            } else {
                rows.push(Item { label: "Join the conversation".into(), pick: Pick::JoinGroup });
            }
            rows.push(Item { label: "Close".into(), pick: Pick::Close });
            rows
        }
        Stage::Act => {
            let mut rows: Vec<_> = members.into_iter().filter(|&p| p != game.player && game.with_player(p)
                && game.tile_of(p).steps_to(game.player_tile()) <= PLAYER_REACH)
                .map(|who| Item { label: format!("Address {}", game.mind_names().seen(who)), pick: Pick::GroupTarget(who) })
                .collect();
            if rows.is_empty() { rows.push(Item { label: "No one is within speaking distance".into(), pick: Pick::Nothing }); }
            rows
        }
        Stage::Topic => {
            let names = game.mind_names();
            let day = game.sim.now().day() as u32;
            let mut rows: Vec<_> = game.soc.minds.held_of(game.player).iter()
                .map(|held| Item { label: names.label_claim(&held.claim, day), pick: Pick::GroupClaim(held.claim.clone()) })
                .collect();
            if rows.is_empty() { rows.push(Item { label: "You know no claim to share".into(), pick: Pick::Nothing }); }
            rows
        }
        Stage::Tone => vec![
            Item { label: "Say it publicly".into(), pick: Pick::SharePublic },
            Item { label: "Tell only the addressee".into(), pick: Pick::SharePrivate },
        ],
        _ => vec![Item { label: "Return to the group".into(), pick: Pick::Close }],
    }
}

pub(crate) fn back(game: &mut Game) {
    let Some((stage, id)) = game.conv.as_ref().map(|conv| (conv.stage, conv.group_id)) else { return };
    match stage {
        Stage::Group => {
            let joined = id.and_then(|id| game.group_conversation_here()
                .filter(|(current, members)| *current == id && members.contains(&game.player)))
                .is_some();
            if joined { if let Some(id) = id { leave(game, id); } }
            else { game.conv = None; }
        }
        Stage::Act => if let Some(conv) = game.conv.as_mut() { conv.stage = Stage::Group; conv.cursor = 0; },
        Stage::Topic => if let Some(conv) = game.conv.as_mut() {
            conv.stage = if conv.group_target.is_some() { Stage::Act } else { Stage::Group };
            conv.cursor = 0;
        },
        Stage::Tone => if let Some(conv) = game.conv.as_mut() { conv.stage = Stage::Topic; conv.cursor = 0; },
        _ => game.conv = None,
    }
}

pub(crate) fn choose(game: &mut Game, pick: Pick) {
    let Some(id) = game.conv.as_ref().and_then(|c| c.group_id) else { return };
    match pick {
        Pick::Close => {
            if game.conv.as_ref().is_some_and(|conv| conv.stage == Stage::Group) {
                game.conv = None;
            } else if let Some(conv) = game.conv.as_mut() {
                conv.stage = Stage::Group;
                conv.cursor = 0;
            }
        }
        Pick::Listen => {
            game.listening_group = Some(id);
            game.conv = None;
            game.toast = Some(("Listening. The town clock continues.".into(), game.age + 180));
        }
        Pick::JoinGroup => {
            if game.group_conversation_here().is_none_or(|(current, _)| current != id) { return; }
            let joined = game.life.join_group(id, game.player, Cause::None);
            let reports = game.life.take();
            game.apply_group_reports(reports);
            if joined {
                game.listening_group = Some(id);
                if let Some(conv) = game.conv.as_mut() { conv.stage = Stage::Group; conv.cursor = 0; }
                game.toast = Some(("You joined the conversation.".into(), game.age + 180));
            }
        }
        Pick::LeaveGroup => {
            leave(game, id);
        }
        Pick::Nothing => {
            let Some(stage) = game.conv.as_ref().map(|c| c.stage) else { return };
            if let Some(conv) = game.conv.as_mut() {
                conv.cursor = 0;
                match stage {
                    Stage::Group => conv.stage = Stage::Act,
                    Stage::Act => conv.stage = Stage::Topic,
                    _ => {}
                }
            }
        }
        Pick::GroupTarget(target) => {
            if let Some(conv) = game.conv.as_mut() {
                conv.group_target = Some(target);
                conv.stage = Stage::Topic;
                conv.cursor = 0;
            }
        }
        Pick::GroupClaim(claim) => {
            if let Some(conv) = game.conv.as_mut() {
                conv.group_claim = Some(claim);
                conv.stage = Stage::Tone;
                conv.cursor = 0;
            }
        }
        Pick::SharePrivate => share(game, id, true),
        Pick::SharePublic => share(game, id, false),
        _ => {}
    }
}

fn leave(game: &mut Game, id: u32) {
    game.life.leave_group(id, game.player, Cause::None);
    let reports = game.life.take();
    game.apply_group_reports(reports);
    game.listening_group = None;
    game.conv = None;
}

fn share(game: &mut Game, id: u32, private: bool) {
    let Some(conv) = game.conv.as_ref() else { return };
    let (Some(target), Some(claim)) = (conv.group_target, conv.group_claim.clone()) else { return };
    // The belief must be the exact claim: one that only covers it does not count (13.5 loss 3).
    if !game.soc.minds.held_of(game.player).iter().any(|held| held.claim == claim) {
        game.toast = Some(("You no longer know that claim.".into(), game.age + 180));
        return;
    }
    let Some((current, members)) = game.group_conversation_here() else { return };
    if current != id || !members.contains(&game.player) || !members.contains(&target)
        || !game.with_player(target) || game.tile_of(target).steps_to(game.player_tile()) > PLAYER_REACH {
        game.toast = Some(("The addressee is no longer within reach.".into(), game.age + 180));
        return;
    }
    if !game.life.group_ready(id, game.sim.now()) {
        game.toast = Some(("No turn is ready yet. Listen while the town carries on.".into(), game.age + 180));
        if let Some(conv) = game.conv.as_mut() { conv.stage = Stage::Group; conv.cursor = 0; }
        return;
    }
    let before = game.sim.now();
    let mv = Move::new(game.player, target, Act::Tell, Tone::Plain, Some(&claim));
    game.life.set_group_player_earshot(game.near_player(game.player));
    let mut cx = Ctx { sim: &mut game.sim, soc: &mut game.soc, board: &mut game.board };
    let spoke = game.life.group_turn(id, mv, private, &mut cx);
    let reports = game.life.take();
    game.apply_group_reports(reports);
    if spoke {
        let speaker = game.mind_names().seen(game.player);
        let recipient = game.mind_names().seen(target);
        let sentence = game.words_claim(game.player, target, Act::Tell, Tone::Plain, Some(&claim), None);
        // The player's own turn is a line of the group's thread in the chat.
        game.note_line_claim(crate::lines::Thread::Group(id), crate::lines::Source::Said, Some(game.player), sentence.clone(), Some(&claim));
        let transcript = game.transcript(id);
        if let Some(conv) = game.conv.as_mut() {
            conv.said = format!("{speaker} to {recipient}: {sentence}");
            conv.line = transcript;
            conv.group_target = None;
            conv.group_claim = None;
            conv.stage = Stage::Group;
            conv.cursor = 0;
        }
        // The player turn advances one game minute; the town's scheduled
        // reply remains due on the next minute of the deterministic clock.
        let _ = town::advance(game, 60);
        if game.sim.now() == before {
            game.toast = Some(("The conversation could not advance its clock.".into(), game.age + 180));
        }
    } else if let Some(conv) = game.conv.as_mut() {
        conv.stage = Stage::Group;
        conv.cursor = 0;
    }
}

#[cfg(test)]
mod tests {
    use know::fx::GistForms;
    use super::*;
    use crate::game::Offer;
    use kernel::Unit;
    use platform::Key;
    use know::fx::Belief;
    use world::{Evidence, Params};

    fn tap(game: &mut Game, key: Key) {
        game.key(key, true);
        game.key(key, false);
    }

    #[test]
    fn normal_keys_listen_join_address_share_and_leave() {
        let mut game = Game::start(&Params { seed: 122, size: 44, people: 16, ..Params::default() }, crate::journal::Journal::off());
        game.life.enable_group_conversations();
        game.catch_up_town(6 * 3600 + 70 * 60);
        game.place_player("board");
        let (id, _) = game.group_conversation_here().expect("the seeded town has a group in earshot at its board");
        let claim = game.hunt_claim();
        game.soc.minds.learn(game.player, Belief {
            claim, confidence: Unit::ONE, evidence: Evidence::Own, teller: None, via: None,
            hops: 0, acquired: game.sim.now(), worn: 0,
        });

        // Use the ordinary confirm/offer/menu keys, not a direct group API call.
        let target = game.target().expect("the group and its board are in reach");
        tap(&mut game, Key::Confirm);
        let offers = game.offers(target);
        let listen = offers.iter().position(|offer| *offer == Offer::Listen).expect("Listen is offered");
        for _ in 0..listen { tap(&mut game, Key::Down); }
        tap(&mut game, Key::Confirm);
        assert_eq!(game.conv.as_ref().and_then(|c| c.group_id), Some(id));

        // The group's Listen command returns to ordinary play, so background
        // turns keep advancing on the game clock.
        tap(&mut game, Key::Confirm);
        assert!(game.conv.is_none());
        assert_eq!(game.listening_group, Some(id));
        let before_listen = game.sim.now();
        game.step();
        assert!(game.sim.now() > before_listen);
        tap(&mut game, Key::Confirm);
        let target = game.offer.as_ref().unwrap().target;
        let listen = game.offers(target).iter().position(|offer| *offer == Offer::Listen).unwrap();
        for _ in 0..listen { tap(&mut game, Key::Down); }
        tap(&mut game, Key::Confirm);
        assert_eq!(game.conv.as_ref().and_then(|c| c.group_id), Some(id));

        // Join, select an addressee, share a claim the player's mind holds.
        tap(&mut game, Key::Down);
        tap(&mut game, Key::Confirm);
        assert!(game.life.group_at(game.place_here(), false).unwrap().1.contains(&game.player));
        tap(&mut game, Key::Down);
        tap(&mut game, Key::Confirm);
        tap(&mut game, Key::Confirm);
        // The claim is selected from the player's actual belief list.
        let rows = game.menu();
        let claim_row = rows.iter().position(|row| matches!(&row.pick, Pick::GroupClaim(c) if *c.gist() == claim))
            .expect("the composer offers a claim from the player's own mind");
        for _ in 0..claim_row { tap(&mut game, Key::Down); }
        let before = game.sim.now().0;
        tap(&mut game, Key::Confirm);
        tap(&mut game, Key::Confirm);
        let conv = game.conv.as_ref().unwrap();
        assert!(conv.said.starts_with("you to "), "{}", conv.said);
        assert_eq!(game.sim.now().0 - before, 60, "a committed group turn advances one game minute");

        // X at the root releases the player from the circle.
        tap(&mut game, Key::Cancel);
        assert!(game.conv.is_none());
        assert!(!game.life.group_at(game.place_here(), false).unwrap().1.contains(&game.player));
    }
}

#[cfg(test)]
mod claim_tests {
    use know::fx::GistForms;
    use super::*;
    use kernel::Unit;
    use know::fx::Belief;
    use world::{Evidence, Params, Site};

    /// A claim that only a covering belief holds is refused; the exact claim is not (13.5 loss 3).
    #[test]
    fn share_refuses_a_claim_that_only_a_covering_belief_holds() {
        let mut game = Game::start(&Params { seed: 122, size: 44, people: 16, ..Params::default() }, crate::journal::Journal::off());
        game.life.enable_group_conversations();
        game.catch_up_town(6 * 3600 + 70 * 60);
        game.place_player("board");
        let (id, members) = game.group_conversation_here().expect("a group in earshot at the board");
        let whole = game.hunt_claim();
        let part = world::Gist { place: Site::Unknown, ..whole };
        assert!(whole.covers(&part) && whole != part);
        game.soc.minds.learn(game.player, Belief { claim: whole, confidence: Unit::ONE, evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: game.sim.now(), worn: 0 });
        assert!(game.soc.minds.holds(game.player, &part).is_some(), "the mind holds the part by covering");
        game.begin_group_conversation(id);
        let target = members.into_iter().find(|&p| p != game.player).unwrap();
        let refusal = "You no longer know that claim.";
        let set = |game: &mut Game, claim| {
            let conv = game.conv.as_mut().expect("the group is open");
            conv.group_target = Some(target);
            conv.group_claim = Some(overmind::claim_of(&claim));
            game.toast = None;
        };
        set(&mut game, part);
        share(&mut game, id, false);
        assert_eq!(game.toast.as_ref().map(|t| t.0.as_str()), Some(refusal));
        set(&mut game, whole);
        share(&mut game, id, false);
        assert_ne!(game.toast.as_ref().map(|t| t.0.as_str()), Some(refusal));
    }
}
