//! When a room's fire burns (decision 350): a home's hearth in the evening, the tavern's while it is open, the
//! forge while the workshop works, and embers after them. Integers only; the evening of a house is a pure hash
//! of (seed, place, day), so the same evening always burns the same way. Also a colour in the form a window
//! takes it.

use platform::Rgb;

/// A fire indoors: a hearth, a smith's forge, or the embers a hearth or a forge leaves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fire {
    Hearth,
    Forge,
    Embers,
}

/// The kinds of room a fire is lit in, as the view maps the world's place kinds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoomKind {
    Home,
    Tavern,
    Workshop,
    Shrine,
    Store,
}

const DAY: u32 = 24 * 60;
const GOLDEN: u64 = 0x9e37_79b9_7f4a_7c15;

const fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A pure 64-bit draw of (seed, place, day, salt), in the style of the kernel's draws.
fn draw(seed: u64, place: u32, day: u64, salt: u64) -> u64 {
    let mut h = mix64(seed.wrapping_add(GOLDEN));
    h = mix64(h.wrapping_add(GOLDEN) ^ place as u64);
    h = mix64(h.wrapping_add(GOLDEN) ^ day);
    mix64(h.wrapping_add(GOLDEN) ^ salt)
}

/// A number below `n` from a draw.
fn below(r: u64, n: u32) -> u32 {
    (((r >> 32) * n as u64) >> 32) as u32
}

/// The closing minute of an opening window, counted from the midnight that starts the opening's day (past
/// 1440 when the room closes after midnight).
fn closing(open: (u32, u32)) -> u32 {
    let (from, to) = (open.0 % DAY, open.1 % DAY);
    if to <= from {
        to + DAY
    } else {
        to
    }
}

/// A fire lit at `on` and put out at `off` burns, then leaves embers for `embers` minutes.
fn span(on: u32, off: u32, embers: u32, t: u32) -> Option<Fire> {
    if t >= on && t < off {
        Some(Fire::Hearth)
    } else if t >= off && t < off + embers {
        Some(Fire::Embers)
    } else {
        None
    }
}

/// The fire of the evening (or opening day) `day` at `t` minutes after its midnight (past 1440 reaches into
/// the next morning).
fn evening(seed: u64, place: u32, kind: RoomKind, day: u64, t: u32, open: (u32, u32)) -> Option<Fire> {
    match kind {
        RoomKind::Home => {
            if below(draw(seed, place, day, 0), 8) == 0 {
                return None;
            }
            let on = 1050 + below(draw(seed, place, day, 1), 90);
            let off = 1290 + below(draw(seed, place, day, 2), 120);
            span(on, off, 60, t)
        }
        RoomKind::Tavern => {
            let on = (990 + below(draw(seed, place, day, 3), 61)).max(open.0 % DAY);
            span(on, closing(open), 60, t)
        }
        RoomKind::Workshop => span(open.0 % DAY, closing(open), 30, t).map(|f| if f == Fire::Hearth { Fire::Forge } else { f }),
        RoomKind::Shrine | RoomKind::Store => None,
    }
}

/// Whether the fire of the room of `place` burns at `minute` of `day` (seed-pure, D2-1), and which. A home
/// lights its hearth between 17:30 and 19:00 and puts it out between 21:30 and 23:30, each evening its own
/// times, and one evening in eight it stays cold. The tavern lights at 17:00 plus or minus 30 minutes (not
/// before it opens) and burns to its closing; a workshop's forge burns from its opening to its closing
/// (`open` is the opening and closing minute of the room; homes ignore it). After a fire goes out come
/// embers: 60 minutes for a hearth, 30 for the forge.
pub fn hearth_state(seed: u64, place: u32, kind: RoomKind, day: u64, minute: u32, open: (u32, u32)) -> Option<Fire> {
    let m = minute % DAY;
    evening(seed, place, kind, day, m, open).or_else(|| day.checked_sub(1).and_then(|d| evening(seed, place, kind, d, m + DAY, open)))
}

/// A colour as 0x00RRGGBB, the form `platform::Frame::rgb` takes.
pub const fn rgb32(c: Rgb) -> u32 {
    (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAVERN: (u32, u32) = (10 * 60, 23 * 60 + 30);
    const SHRINE: (u32, u32) = (6 * 60, 21 * 60);
    const SHOP: (u32, u32) = (7 * 60, 18 * 60);

    /// The state of a home at the absolute minute `abs` of the world.
    fn home(place: u32, abs: u64) -> Option<Fire> {
        hearth_state(7, place, RoomKind::Home, abs / 1440, (abs % 1440) as u32, (0, 0))
    }

    #[test]
    fn hearths_burn_only_in_the_evening() {
        for place in 0..6 {
            for day in 1..40u64 {
                for m in (0..1440u32).step_by(7) {
                    for (kind, open) in [(RoomKind::Home, (0, 0)), (RoomKind::Tavern, TAVERN)] {
                        if hearth_state(7, place, kind, day, m, open).is_some() {
                            assert!(m >= 990 || m < 90, "{kind:?} burns at minute {m}");
                        }
                    }
                }
                assert_eq!(home(place, day * 1440 + 12 * 60), None);
            }
        }
    }

    #[test]
    fn houses_light_their_hearths_at_their_own_times() {
        let first = |place: u32, day: u64| (1000..1200u32).find(|&m| home(place, day * 1440 + m as u64) == Some(Fire::Hearth));
        let mut times = Vec::new();
        for place in 0..8 {
            for day in 1..20u64 {
                if let Some(m) = first(place, day) {
                    assert!((1050..1140).contains(&m), "lit at {m}");
                    times.push(m);
                }
            }
        }
        times.sort_unstable();
        times.dedup();
        assert!(times.len() >= 20, "only {} different times", times.len());
        // The same evening of the same house is the same twice, and two houses differ.
        assert_eq!(first(3, 9), first(3, 9));
        assert!((0..20u64).any(|d| first(1, d) != first(2, d)));
    }

    #[test]
    fn one_evening_in_eight_a_hearth_stays_cold() {
        let cold = (1..=800u64).filter(|&day| home(5, day * 1440 + 20 * 60).is_none()).count();
        assert!((70..=130).contains(&cold), "{cold} cold evenings of 800");
    }

    #[test]
    fn embers_follow_the_fire_for_an_hour() {
        let mut checked = 0;
        for day in 1..40u64 {
            let base = day * 1440;
            let Some(off) = (1290..1500u64).find(|&m| home(2, base + m) == Some(Fire::Embers)) else { continue };
            assert_eq!(home(2, base + off - 1), Some(Fire::Hearth));
            assert_eq!(home(2, base + off + 59), Some(Fire::Embers));
            assert_eq!(home(2, base + off + 60), None);
            checked += 1;
        }
        assert!(checked > 20, "{checked} evenings with embers");
        // The forge burns while the workshop is open and leaves embers for half an hour after closing.
        let forge = |m: u32| hearth_state(7, 1, RoomKind::Workshop, 5, m, SHOP);
        assert_eq!(forge(9 * 60), Some(Fire::Forge));
        assert_eq!(forge(18 * 60), Some(Fire::Embers));
        assert_eq!(forge(18 * 60 + 29), Some(Fire::Embers));
        assert_eq!(forge(18 * 60 + 30), None);
        assert_eq!(forge(3 * 60), None);
        // The tavern burns to its closing, then embers for an hour, across midnight.
        let tavern = |m: u32| hearth_state(7, 1, RoomKind::Tavern, 5, m, TAVERN);
        assert_eq!(tavern(22 * 60), Some(Fire::Hearth));
        assert_eq!(tavern(23 * 60 + 29), Some(Fire::Hearth));
        assert_eq!(tavern(23 * 60 + 30), Some(Fire::Embers));
        assert_eq!(tavern(29), Some(Fire::Embers));
        assert_eq!(tavern(30), None);
        assert_eq!(hearth_state(7, 1, RoomKind::Shrine, 5, 20 * 60, SHRINE), None);
    }
}
