//! Progressive delay after failed logins (ARCHITECTURE §6.2): 1 s, 2 s,
//! 4 s… capped at 5 minutes. The host provides the clock (milliseconds).

use std::collections::HashMap;

pub const MAX_DELAY_MS: i64 = 5 * 60 * 1000;

/// Delay imposed after `failures` consecutive failures.
pub fn delay_ms(failures: u32) -> i64 {
    if failures == 0 {
        return 0;
    }
    let exponent = (failures - 1).min(20);
    (1_000i64 << exponent).min(MAX_DELAY_MS)
}

#[derive(Debug, Default)]
pub struct Throttle {
    state: HashMap<String, (u32, i64)>,
}

impl Throttle {
    /// Milliseconds to wait before `login` may try again (0 = allowed).
    pub fn retry_after(&self, login: &str, now_ms: i64) -> i64 {
        self.state
            .get(&login.to_lowercase())
            .map(|(_, until)| (until - now_ms).max(0))
            .unwrap_or(0)
    }

    pub fn failures(&self, login: &str) -> u32 {
        self.state
            .get(&login.to_lowercase())
            .map(|(f, _)| *f)
            .unwrap_or(0)
    }

    /// Records a failure and returns the imposed delay.
    pub fn fail(&mut self, login: &str, now_ms: i64) -> i64 {
        let entry = self.state.entry(login.to_lowercase()).or_insert((0, 0));
        entry.0 = entry.0.saturating_add(1);
        let delay = delay_ms(entry.0);
        entry.1 = now_ms + delay;
        delay
    }

    pub fn succeed(&mut self, login: &str) {
        self.state.remove(&login.to_lowercase());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delay_grows_exponentially_and_is_capped() {
        let delays: Vec<i64> = (0..=10).map(delay_ms).collect();
        assert_eq!(&delays[..6], &[0, 1_000, 2_000, 4_000, 8_000, 16_000]);
        assert_eq!(delay_ms(30), MAX_DELAY_MS);
    }

    #[test]
    fn five_wrong_passwords_impose_a_growing_wait() {
        let mut t = Throttle::default();
        let mut now = 0;
        let mut last = 0;
        for _ in 0..5 {
            let d = t.fail("Admin", now);
            assert!(d > last);
            last = d;
            assert_eq!(t.retry_after("admin", now), d);
            now += d;
        }
        assert_eq!(last, 16_000);
        t.succeed("ADMIN");
        assert_eq!(t.retry_after("admin", now), 0);
    }
}
