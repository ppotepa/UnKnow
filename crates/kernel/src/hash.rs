//! FNV-1a hashing with a final avalanche.

const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;

/// Incremental 64-bit FNV-1a hasher with an avalanche step at the end.
#[derive(Clone, Copy, Debug)]
pub struct Hash64 {
    state: u64,
}

impl Default for Hash64 {
    fn default() -> Self {
        Self::new()
    }
}

impl Hash64 {
    /// Starts a new hash.
    pub const fn new() -> Self {
        Hash64 { state: OFFSET }
    }

    /// Feeds one byte.
    pub fn u8(&mut self, v: u8) -> &mut Self {
        self.state ^= v as u64;
        self.state = self.state.wrapping_mul(PRIME);
        self
    }

    /// Feeds a `u16`, little-endian.
    pub fn u16(&mut self, v: u16) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }

    /// Feeds a `u32`, little-endian.
    pub fn u32(&mut self, v: u32) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }

    /// Feeds a `u64`, little-endian.
    pub fn u64(&mut self, v: u64) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }

    /// Feeds an `i32`, little-endian.
    pub fn i32(&mut self, v: i32) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }

    /// Feeds a byte slice.
    pub fn bytes(&mut self, v: &[u8]) -> &mut Self {
        for &b in v {
            self.u8(b);
        }
        self
    }

    /// Returns the hash with a final avalanche step; the hasher stays usable.
    pub fn finish(&self) -> u64 {
        let mut z = self.state;
        z ^= z >> 33;
        z = z.wrapping_mul(0xff51_afd7_ed55_8ccd);
        z ^= z >> 33;
        z = z.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        z ^ (z >> 33)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let a = Hash64::new().u32(1).u64(2).finish();
        let b = Hash64::new().u32(1).u64(2).finish();
        assert_eq!(a, b);
    }

    #[test]
    fn order_matters() {
        let a = Hash64::new().u32(1).u32(2).finish();
        let b = Hash64::new().u32(2).u32(1).finish();
        assert_ne!(a, b);
        let c = Hash64::new().u8(1).u8(2).finish();
        let d = Hash64::new().u8(2).u8(1).finish();
        assert_ne!(c, d);
    }

    #[test]
    fn widths_and_bytes_agree() {
        let a = Hash64::new().u16(0x0201).finish();
        let b = Hash64::new().bytes(&[1, 2]).finish();
        assert_eq!(a, b);
        let c = Hash64::new().i32(-1).finish();
        let d = Hash64::new().u32(u32::MAX).finish();
        assert_eq!(c, d);
        assert_ne!(Hash64::new().finish(), Hash64::new().u8(0).finish());
    }

    #[test]
    fn small_change_flips_many_bits() {
        let a = Hash64::new().u64(1000).finish();
        let b = Hash64::new().u64(1001).finish();
        let d = (a ^ b).count_ones();
        assert!((16..=48).contains(&d), "{d}");
    }
}
