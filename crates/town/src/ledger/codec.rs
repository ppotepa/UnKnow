//! The saved form of the ledger: one entry as bytes, and back. The format is fixed by the saves
//! that keep it: a list is a length byte and `(kind, count)` pairs, a recipe is its one-byte index.

use super::*;

fn put_account(a: Account, o: &mut Vec<u8>) {
    match a {
        Account::Person(p) => {
            o.push(0);
            o.extend_from_slice(&p.0.to_le_bytes());
        }
        Account::Place(p) => {
            o.push(1);
            o.extend_from_slice(&p.0.to_le_bytes());
        }
        Account::Outside => o.push(2),
        Account::Pledged => o.push(3),
    }
}

fn put_owner(w: Owner, o: &mut Vec<u8>) {
    match w {
        Owner::Nobody => o.push(0),
        Owner::Person(p) => {
            o.push(1);
            o.extend_from_slice(&p.0.to_le_bytes());
        }
        Owner::Place(p) => {
            o.push(2);
            o.extend_from_slice(&p.0.to_le_bytes());
        }
    }
}

fn put_list(v: &[(Kind, u16)], o: &mut Vec<u8>) {
    // `Ledger::make` refuses a recipe with a longer list; a length that does not fit would cut the entry.
    o.push(u8::try_from(v.len()).expect("a list of an entry has at most 255 items"));
    for &(k, n) in v {
        o.push(k as u8);
        o.extend_from_slice(&n.to_le_bytes());
    }
}

pub(super) fn put_entry(e: &Entry, o: &mut Vec<u8>) {
    match e {
        Entry::Init { account, coins } => {
            o.push(0);
            put_account(*account, o);
            o.extend_from_slice(&coins.to_le_bytes());
        }
        Entry::Pay { from, to, coins, why } => {
            o.push(1);
            put_account(*from, o);
            put_account(*to, o);
            o.extend_from_slice(&coins.to_le_bytes());
            o.extend_from_slice(&why.to_le_bytes());
        }
        Entry::Mint { to, coins, why } => {
            o.push(2);
            put_account(*to, o);
            o.extend_from_slice(&coins.to_le_bytes());
            o.extend_from_slice(&why.to_le_bytes());
        }
        Entry::Sink { from, coins, why } => {
            o.push(3);
            put_account(*from, o);
            o.extend_from_slice(&coins.to_le_bytes());
            o.extend_from_slice(&why.to_le_bytes());
        }
        Entry::Made { recipe, by, inputs, outputs, tool, minutes } => {
            o.push(4);
            o.push(recipe.index());
            o.extend_from_slice(&by.0.to_le_bytes());
            put_list(inputs, o);
            put_list(outputs, o);
            match tool {
                None => o.push(0),
                Some(t) => {
                    o.push(1);
                    o.extend_from_slice(&t.0.to_le_bytes());
                }
            }
            o.extend_from_slice(&minutes.to_le_bytes());
        }
        Entry::Felled { by, at, wood } => {
            o.push(5);
            o.extend_from_slice(&by.0.to_le_bytes());
            o.extend_from_slice(&at.x.to_le_bytes());
            o.extend_from_slice(&at.y.to_le_bytes());
            o.extend_from_slice(&wood.to_le_bytes());
        }
        Entry::Eaten { by, kind, qty } => {
            o.push(6);
            o.extend_from_slice(&by.0.to_le_bytes());
            o.push(*kind as u8);
            o.extend_from_slice(&qty.to_le_bytes());
        }
        Entry::Spoiled { kind, qty } => {
            o.push(7);
            o.push(*kind as u8);
            o.extend_from_slice(&qty.to_le_bytes());
        }
        Entry::Import { kind, qty, to } => {
            o.push(8);
            o.push(*kind as u8);
            o.extend_from_slice(&qty.to_le_bytes());
            put_account(*to, o);
        }
        Entry::Taken { id, qty, from, by } => {
            o.push(11);
            o.extend_from_slice(&id.0.to_le_bytes());
            o.extend_from_slice(&qty.to_le_bytes());
            put_owner(*from, o);
            o.extend_from_slice(&by.0.to_le_bytes());
        }
        Entry::Crafted { by, wood, kind } => {
            o.push(12);
            o.extend_from_slice(&by.0.to_le_bytes());
            o.extend_from_slice(&wood.to_le_bytes());
            o.push(*kind as u8);
        }
        Entry::Moved { id, qty, from, to, delivered } => {
            o.push(if delivered.is_some() { 10 } else { 9 });
            o.extend_from_slice(&id.0.to_le_bytes());
            o.extend_from_slice(&qty.to_le_bytes());
            put_owner(*from, o);
            put_owner(*to, o);
            if let Some(kind) = delivered {
                o.push(*kind as u8);
            }
        }
    }
}

pub(super) struct Reader<'a> {
    pub(super) b: &'a [u8],
    pub(super) i: usize,
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let s = self.b.get(self.i..self.i.checked_add(N)?)?;
        self.i += N;
        s.try_into().ok()
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take::<1>()?[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take()?))
    }
    pub(super) fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take()?))
    }
    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take()?))
    }
    fn kind(&mut self) -> Option<Kind> {
        KINDS.get(self.u8()? as usize).copied()
    }
    fn account(&mut self) -> Option<Account> {
        match self.u8()? {
            0 => Some(Account::Person(PersonId(self.u32()?))),
            1 => Some(Account::Place(PlaceId(self.u32()?))),
            2 => Some(Account::Outside),
            3 => Some(Account::Pledged),
            _ => None,
        }
    }
    fn owner(&mut self) -> Option<Owner> {
        match self.u8()? {
            0 => Some(Owner::Nobody),
            1 => Some(Owner::Person(PersonId(self.u32()?))),
            2 => Some(Owner::Place(PlaceId(self.u32()?))),
            _ => None,
        }
    }
    fn list(&mut self) -> Option<Vec<(Kind, u16)>> {
        let n = self.u8()?;
        (0..n).map(|_| Some((self.kind()?, self.u16()?))).collect()
    }
}

pub(super) fn get_entry(r: &mut Reader) -> Option<Entry> {
    Some(match r.u8()? {
        0 => Entry::Init { account: r.account()?, coins: r.u32()? },
        1 => Entry::Pay { from: r.account()?, to: r.account()?, coins: r.u32()?, why: r.u32()? },
        2 => Entry::Mint { to: r.account()?, coins: r.u32()?, why: r.u32()? },
        3 => Entry::Sink { from: r.account()?, coins: r.u32()?, why: r.u32()? },
        4 => Entry::Made {
            recipe: Recipe::from_u8(r.u8()?)?,
            by: PersonId(r.u32()?),
            inputs: r.list()?,
            outputs: r.list()?,
            tool: match r.u8()? {
                0 => None,
                1 => Some(ThingId(r.u32()?)),
                _ => return None,
            },
            minutes: r.u16()?,
        },
        5 => Entry::Felled { by: PersonId(r.u32()?), at: Pos::new(r.i32()?, r.i32()?), wood: r.u16()? },
        6 => Entry::Eaten { by: PersonId(r.u32()?), kind: r.kind()?, qty: r.u16()? },
        7 => Entry::Spoiled { kind: r.kind()?, qty: r.u16()? },
        8 => Entry::Import { kind: r.kind()?, qty: r.u16()?, to: r.account()? },
        tag @ (9 | 10) => Entry::Moved {
            id: ThingId(r.u32()?), qty: r.u16()?, from: r.owner()?, to: r.owner()?,
            delivered: if tag == 10 { Some(r.kind()?) } else { None },
        },
        11 => Entry::Taken { id: ThingId(r.u32()?), qty: r.u16()?, from: r.owner()?, by: PersonId(r.u32()?) },
        12 => Entry::Crafted { by: PersonId(r.u32()?), wood: r.u16()?, kind: r.kind()? },
        _ => return None,
    })
}
