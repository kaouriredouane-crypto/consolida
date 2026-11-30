//! Deterministic pseudo-random generator (SplitMix64) for demo data.
//! Integer-only: no floating point is ever involved.

pub struct SplitMix64(u64);

impl SplitMix64 {
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform integer in `[-spread, spread]`.
    pub fn symmetric(&mut self, spread: i64) -> i64 {
        if spread <= 0 {
            return 0;
        }
        let width = (spread as u64) * 2 + 1;
        (self.next_u64() % width) as i64 - spread
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_deterministic_and_bounded() {
        let mut a = SplitMix64::new(42);
        let mut b = SplitMix64::new(42);
        for _ in 0..1000 {
            let x = a.symmetric(250);
            assert_eq!(x, b.symmetric(250));
            assert!((-250..=250).contains(&x));
        }
    }
}
