//! Hybrid logical clock. Orders operations across devices even with skewed wall clocks.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// Remote clocks further ahead than this do not drag the local clock forward
/// (a phone with a wrong date must not poison every other device).
pub const MAX_DRIFT_MS: u64 = 24 * 60 * 60 * 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub struct Hlc {
    /// Wall clock, milliseconds since the Unix epoch.
    pub ms: u64,
    /// Logical counter for events within the same millisecond.
    pub c: u32,
    /// Node (device) id, a tie-breaker so every replica agrees on one order.
    pub n: u64,
}

impl Ord for Hlc {
    fn cmp(&self, o: &Self) -> Ordering {
        (self.ms, self.c, self.n).cmp(&(o.ms, o.c, o.n))
    }
}
impl PartialOrd for Hlc {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Hlc {
    pub fn new(node: u64) -> Self {
        Hlc { ms: 0, c: 0, n: node }
    }

    /// Local event.
    pub fn tick(&mut self, now_ms: u64) -> Hlc {
        if now_ms > self.ms {
            self.ms = now_ms;
            self.c = 0;
        } else {
            self.c += 1;
        }
        *self
    }

    /// Merge a received timestamp.
    pub fn recv(&mut self, remote: Hlc, now_ms: u64) {
        let remote_ms = remote.ms.min(now_ms.saturating_add(MAX_DRIFT_MS));
        let max = self.ms.max(remote_ms).max(now_ms);
        self.c = if max == self.ms && max == remote_ms {
            self.c.max(remote.c) + 1
        } else if max == self.ms {
            self.c + 1
        } else if max == remote_ms {
            remote.c + 1
        } else {
            0
        };
        self.ms = max;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn monotonic_and_skew() {
        let mut a = Hlc::new(1);
        let t1 = a.tick(1000);
        let t2 = a.tick(1000);
        assert!(t2 > t1);
        // Remote clock 10 days ahead: we merge but cap the drift.
        a.recv(Hlc { ms: 1000 + 10 * 86_400_000, c: 0, n: 2 }, 2000);
        assert!(a.ms <= 2000 + MAX_DRIFT_MS);
        let t3 = a.tick(2000);
        assert!(t3 > t2);
    }
}
