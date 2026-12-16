//! Packet 5S5: the eleven further traits come from their own stream, so every
//! other field of every person is what it was before them. This fingerprint of
//! the old fields over seeds 1 to 50 was taken on the tree before the traits
//! were added and must not move.

use genesis::generate;
use kernel::Hash64;
use world::Params;

#[test]
fn old_person_fields_are_unchanged_over_fifty_seeds() {
    let mut h = Hash64::new();
    for seed in 1..=50u64 {
        let w = generate(&Params { seed, ..Params::default() });
        for p in &w.people {
            h.bytes(p.name.as_bytes()).bytes(p.trade.as_bytes()).u8(p.age);
            h.u8(p.look.skin).u8(p.look.hair).u8(p.look.hair_style).u8(p.look.cloth).u8(p.look.build);
            let t = p.temperament;
            h.u16(t.openness.0).u16(t.discipline.0).u16(t.sociability.0).u16(t.warmth.0).u16(t.neuroticism.0);
            h.u32(p.home.index() as u32).u32(p.work.index() as u32);
            for s in &p.routine {
                h.u16(s.minute).u8(s.activity as u8).u32(s.place.index() as u32);
            }
            h.u16(p.rest.anxiety.0).u16(p.rest.irritability.0).u16(p.rest.suspicion.0);
            h.bytes(&p.sheet.attributes).bytes(&p.sheet.skills);
        }
    }

    assert_eq!(h.finish(), 0x634c8c16963b6b12);
}
