//! Versioned domain digest, shared by both drivers. Reader flags and the
//! number of rows shown are interface state and are deliberately excluded.

use kernel::Hash64;
use overmind::Society;
use phrase::Notice;
use sim::Sim;
use crate::{Board, Life, Source};

fn text(h: &mut Hash64, s: &str) {
    h.u64(s.len() as u64).bytes(s.as_bytes());
}

fn notice(h: &mut Hash64, n: &Notice) {
    match n {
        &Notice::Trouble { place, since } => { h.u8(0).u32(place.0).u32(since); }
        Notice::Fact(f) => { h.u8(1); f.hash_into(h); }
        Notice::Talk(f) => { h.u8(2); f.hash_into(h); }
        &Notice::Quarrel { a, b, day } => { h.u8(3).u32(a.0).u32(b.0).u32(day); }
        &Notice::Price { item, place, before, now } => { h.u8(4).u32(place.0).u32(before).u32(now); text(h, item); }
        &Notice::Stores { days } => { h.u8(5).u16(days); }
        &Notice::Hours { place, open, close } => { h.u8(6).u32(place.0).u8(open).u8(close); }
        &Notice::Quiet { day } => { h.u8(7).u32(day); }
        &Notice::Folk { count } => { h.u8(8).u16(count); }
    }
}

/// Version 2 of the domain-state digest. Includes exact ordered board
/// contents and their sources, combined with simulation, society and life.
pub fn domain_hash(sim: &Sim, soc: &Society, life: &Life, board: &Board) -> u64 {
    with_life(sim, soc, life.hash(), board)
}

/// The layout of a headless-2 input checkpoint before the native Steal entry.
pub fn headless_2_domain_hash(sim: &Sim, soc: &Society, life: &Life, board: &Board) -> u64 {
    with_life(sim, soc, life.hash_with_vocab(true, false), board)
}

/// The layout of a headless-2 checkpoint written after the native Steal entry and before pending scheduler lines
/// entered the hash (S07).
pub fn headless_2_steal_domain_hash(sim: &Sim, soc: &Society, life: &Life, board: &Board) -> u64 {
    with_life(sim, soc, life.hash_with_vocab(false, false), board)
}

fn with_life(sim: &Sim, soc: &Society, life_hash: u64, board: &Board) -> u64 {
    let mut h = Hash64::new();
    h.bytes(b"town-domain").u32(2).u64(sim.hash()).u64(soc.hash()).u64(life_hash);
    h.i32(board.at.x).i32(board.at.y).u64(board.day).u32(board.next).u64(board.notes.len() as u64);
    for n in &board.notes {
        h.u32(n.id).u8(n.section as u8).u16(n.reward).u32(n.day);
        h.u8(n.author.is_some() as u8).u32(n.author.map_or(0, |p| p.0));
        h.u8(n.claim.is_some() as u8);
        if let Some(claim) = &n.claim { claim.hash_into(&mut h); }
        text(&mut h, &n.text);
        h.u64(n.backers.len() as u64);
        for who in &n.backers { h.u32(who.0); }
        match &n.source {
            Source::Town(n) => { h.u8(0); notice(&mut h, n); }
            &Source::Warning(mark) => { h.u8(1).u32(mark); }
            &Source::Request(id) => { h.u8(2).u32(id); }
            &Source::Hands(place, who) => { h.u8(3).u32(place.0).u32(who.0); }
            &Source::Help(who, mark) => { h.u8(4).u32(who.0).u32(mark); }
            &Source::Sells(place) => { h.u8(5).u32(place.0); }
            &Source::Lacks(place, item) => { h.u8(6).u32(place.0).u8(item as u8); }
        }
    }
    h.finish()
}
