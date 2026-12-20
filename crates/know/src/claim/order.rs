//! The order key of a claim: the bytes its order, equality and hash are read from.

use super::*;

/// An enum tag, then its payload big-endian in a fixed width, so that bytes compare as the derived
/// `Ord` of the enum does (a payload is only compared when the tags are equal).
pub(super) fn put(key: &mut [u8; KEY], at: &mut usize, tag: u8, payload: u32, width: usize) {
    key[*at] = tag;
    let b = payload.to_be_bytes();
    key[*at + 1..*at + 1 + width].copy_from_slice(&b[4 - width..]);
    *at += 1 + width;
}

pub(super) fn put_ref(key: &mut [u8; KEY], at: &mut usize, r: Who) {
    let (tag, p) = match r {
        Who::Unknown => (0, 0),
        Who::Someone => (1, 0),
        Who::Kind(k) => (2, u32::from(k)),
        Who::Person(p) => (3, p.0),
        Who::Beast(b) => (4, u32::from(b)),
        Who::Town => (5, 0),
        Who::SomeBeast => (6, 0),
        Who::Unspecified => (7, 0),
    };
    put(key, at, tag, p, 4);
}

/// The order key: what the claim's frame sorts by, as bytes.
pub(super) fn order_key(f: &Gist) -> [u8; KEY] {
    let mut key = [0u8; KEY];
    let mut at = 1;
    key[at] = f.verb_index();
    at += 1;
    put_ref(&mut key, &mut at, f.agent);
    put_ref(&mut key, &mut at, f.patient);
    let (tag, p, w) = match f.thing {
        Stuff::None => (0, 0, 2),
        Stuff::Item(k) => (1, u32::from(k), 2),
        Stuff::Coins(n) => (2, u32::from(n), 2),
        Stuff::Fields => (3, 0, 2),
        Stuff::Stores => (4, 0, 2),
        Stuff::Help => (5, 0, 2),
        Stuff::Work => (6, 0, 2),
        Stuff::Feeling(k) => (7, u32::from(k), 2),
    };
    put(&mut key, &mut at, tag, p, w);
    let (tag, p) = match f.place {
        Site::Unknown => (0, 0),
        Site::Outside => (1, 0),
        Site::InTown => (2, 0),
        Site::Wild(n) => (3, u32::from(n)),
        Site::Near(p) => (4, p.0),
        Site::At(p) => (5, p.0),
    };
    put(&mut key, &mut at, tag, p, 4);
    let (tag, p) = match f.time {
        Moment::Unknown => (0, 0),
        Moment::LongAgo => (1, 0),
        Moment::Lately => (2, 0),
        Moment::About(d) => (3, d),
        Moment::Day(d) => (4, d),
        Moment::ClockHour(hour) => (5, u32::from(hour)),
    };
    put(&mut key, &mut at, tag, p, 4);
    match f.mode {
        Stance::Fact => key[at] = 0,
        Stance::Not => key[at] = 1,
        Stance::Maybe => key[at] = 2,
        Stance::Wants(r) => {
            key[at] = 3;
            at += 1;
            put_ref(&mut key, &mut at, r);
        }
        Stance::Asks(role) => {
            key[at] = 4;
            key[at + 1] = role as u8;
        }
        Stance::AsksIf => key[at] = 5,
    }
    key
}

impl PartialEq for Claim {
    fn eq(&self, o: &Claim) -> bool {
        self.canon == o.canon
    }
}

impl Eq for Claim {}

impl PartialOrd for Claim {
    fn partial_cmp(&self, o: &Claim) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Claim {
    fn cmp(&self, o: &Claim) -> Ordering {
        self.key.cmp(&o.key).then_with(|| self.canon.cmp(&o.canon))
    }
}

impl Hash for Claim {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let mut h = Hash64::new();
        h.bytes(&self.canon);
        state.write_u64(h.finish());
    }
}
