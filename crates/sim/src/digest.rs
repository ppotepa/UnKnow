//! Typed hashing of immutable identity and pending output.
use super::*;

pub(super) fn world_hash(world: &World) -> u64 {
    let mut h = Hash64::new();
    h.u64(world.hash()).i32(world.map.size()).u64(world.name.len() as u64);
    h.u64(world.places.len() as u64).u64(world.people.len() as u64).u64(world.wild.len() as u64);
    for p in &world.places { h.u32(p.id.0).u64(p.name.len() as u64); }
    for p in &world.people {
        h.u32(p.id.0).u64(p.name.len() as u64).u64(p.trade.len() as u64).u64(p.routine.len() as u64);
        h.bytes(&p.sheet.practice);
    }
    h.finish()
}

impl Sim {
    /// Exact ordered digest of buffered happenings, separate from domain
    /// state because an output consumer may drain at any time.
    pub fn pending_hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.bytes(b"sim-pending").u32(1).u64(self.out.len() as u64);
        for t in &self.out {
            h.u64(t.at.0);
            match t.what {
                Happening::Talk { a, b, heated } => { h.u8(0).u32(a.0).u32(b.0).u8(heated as u8); }
                Happening::Startle { who } => { h.u8(1).u32(who.0); }
                Happening::Incident { kind, at } => { h.u8(2).u8(kind as u8); hash_pos(&mut h, at); }
                Happening::News { from, to, incident } => { h.u8(3).u32(from.0).u32(to.0).u64(incident); }
                Happening::Strain { rising } => { h.u8(4).u8(rising as u8); }
                Happening::Tidings { rising } => { h.u8(5).u8(rising as u8); }
                Happening::Shock { kind, at, strength, incident } => { h.u8(6).u8(kind as u8).u16(strength.0).u64(incident); hash_pos(&mut h, at); }
                Happening::Hit { who, kind, gain } => { h.u8(7).u32(who.0).u8(kind as u8).u16(gain.0); }
                Happening::Relief { place, count, mood } => { h.u8(8).u32(place.0).u8(count).u8(mood as u8); }
                Happening::Eased { who, place } => { h.u8(9).u32(who.0).u32(place.0); }
                Happening::TroubleBegan { kind, lair, severity } => { h.u8(10).u8(kind as u8).u8(severity); hash_pos(&mut h, lair); }
                Happening::TroubleEnded { kind } => { h.u8(11).u8(kind as u8); }
                Happening::Stores { before, after, why } => { h.u8(12).u16(before).u16(after).u8(why as u8); }
                Happening::DayTurned { day } => { h.u8(13).u64(day); }
                Happening::Departed { who, place } => { h.u8(14).u32(who.0).u32(place.0); }
                Happening::Arrived { who, place } => { h.u8(15).u32(who.0).u32(place.0); }
                Happening::Attacked { who, beast, at, hurt } => { h.u8(16).u32(who.0).u8(beast).u8(hurt); hash_pos(&mut h, at); }
                Happening::Shunned { who, place } => { h.u8(17).u32(who.0).u32(place.0); }
            }
        }
        h.finish()
    }
}
