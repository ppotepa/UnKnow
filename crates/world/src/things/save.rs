//! The saved form of the things: digest, encode and decode, with their byte readers.

use super::*;

impl Things {
    pub fn digest(&self, h: &mut Hash64) {
        h.u32(self.slots.len() as u32);
        for t in self.slots.iter().flatten() {
            h.u32(t.id.0).u8(t.kind as u8);
            put_at(t.at, &mut |b| {
                h.u8(b);
            });
            h.u16(t.qty).u8(t.condition).u8(t.open as u8);
            put_owner(t.owner, &mut |b| {
                h.u8(b);
            });
        }
    }

    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&(self.slots.len() as u32).to_le_bytes());
        for s in &self.slots {
            match s {
                None => out.push(0),
                Some(t) => {
                    out.push(1);
                    out.push(t.kind as u8);
                    put_at(t.at, &mut |b| out.push(b));
                    out.extend_from_slice(&t.qty.to_le_bytes());
                    out.push(t.condition);
                    out.push(t.open as u8);
                    put_owner(t.owner, &mut |b| out.push(b));
                }
            }
        }
    }

    pub fn decode(b: &[u8]) -> Option<Things> {
        let mut r = Reader { b, i: 0 };
        let n = r.u32()? as usize;
        let mut things = Things::new();
        for i in 0..n {
            match r.u8()? {
                0 => things.slots.push(None),
                1 => {
                    let kind = Kind::from_u8(r.u8()?)?;
                    let at = match r.u8()? {
                        0 => At::Tile(Pos::new(r.i32()?, r.i32()?)),
                        1 => At::Floor { place: PlaceId(r.u32()?), level: r.u8()? as i8, x: r.i32()?, y: r.i32()? },
                        2 => At::In(ThingId(r.u32()?)),
                        3 => At::On(ThingId(r.u32()?)),
                        4 => At::Held(PersonId(r.u32()?)),
                        _ => return None,
                    };
                    let qty = r.u16()?;
                    let condition = r.u8()?;
                    let open = match r.u8()? {
                        0 => false,
                        1 => true,
                        _ => return None,
                    };
                    let owner = match r.u8()? {
                        0 => Owner::Nobody,
                        1 => Owner::Person(PersonId(r.u32()?)),
                        2 => Owner::Place(PlaceId(r.u32()?)),
                        _ => return None,
                    };
                    things.slots.push(Some(Thing { id: ThingId(i as u32), kind, at, qty, condition, owner, open }));
                }
                _ => return None,
            }
        }
        if r.i != b.len() {
            return None;
        }
        things.rebuild_index();
        things.check().ok()?;
        Some(things)
    }
}

pub(super) fn put_at(at: At, f: &mut dyn FnMut(u8)) {
    let mut w = |v: &[u8]| v.iter().for_each(|&b| f(b));
    match at {
        At::Tile(p) => {
            w(&[0]);
            w(&p.x.to_le_bytes());
            w(&p.y.to_le_bytes());
        }
        At::Floor { place, level, x, y } => {
            w(&[1]);
            w(&place.0.to_le_bytes());
            w(&level.to_le_bytes());
            w(&x.to_le_bytes());
            w(&y.to_le_bytes());
        }
        At::In(t) => {
            w(&[2]);
            w(&t.0.to_le_bytes());
        }
        At::On(t) => {
            w(&[3]);
            w(&t.0.to_le_bytes());
        }
        At::Held(pe) => {
            w(&[4]);
            w(&pe.0.to_le_bytes());
        }
    }
}

pub(super) fn put_owner(o: Owner, f: &mut dyn FnMut(u8)) {
    let mut w = |v: &[u8]| v.iter().for_each(|&b| f(b));
    match o {
        Owner::Nobody => w(&[0]),
        Owner::Person(p) => {
            w(&[1]);
            w(&p.0.to_le_bytes());
        }
        Owner::Place(p) => {
            w(&[2]);
            w(&p.0.to_le_bytes());
        }
    }
}

pub(super) struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    pub(super) fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let s = self.b.get(self.i..self.i + N)?;
        self.i += N;
        s.try_into().ok()
    }
    pub(super) fn u8(&mut self) -> Option<u8> {
        Some(self.take::<1>()?[0])
    }
    pub(super) fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take()?))
    }
    pub(super) fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take()?))
    }
    pub(super) fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take()?))
    }
}
