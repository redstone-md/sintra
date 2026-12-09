//! Token buckets per principal, so no one but the owner can spend the LLM
//! quota faster than a person types.

use sintra_identity::{GUEST_PREFIX, Principal};
use sintra_shared::PrincipalId;
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tokio::time::Instant;

/// Turns a principal may start in a burst, and how fast that allowance refills.
#[derive(Debug, Clone, Copy)]
struct Rate {
    burst: f64,
    refill_every: Duration,
}

/// People listed in `acl.toml`: 10 turns at once, then one every 6 seconds.
const PERSON: Rate = Rate {
    burst: 10.0,
    refill_every: Duration::from_secs(6),
};
/// Guests: 3 turns at once, then one every 20 seconds.
const GUEST: Rate = Rate {
    burst: 3.0,
    refill_every: Duration::from_secs(20),
};

struct Bucket {
    rate: Rate,
    tokens: f64,
    at: Instant,
}

impl Bucket {
    fn refill(&mut self, now: Instant) {
        let earned =
            now.duration_since(self.at).as_secs_f64() / self.rate.refill_every.as_secs_f64();
        self.tokens = (self.tokens + earned).min(self.rate.burst);
        self.at = now;
    }
}

/// Turn allowances of the principals that used some recently.
#[derive(Default)]
pub(crate) struct TurnRates {
    buckets: Mutex<HashMap<PrincipalId, Bucket>>,
}

impl TurnRates {
    /// Takes one turn from the principal's allowance, or returns `false` when
    /// it is spent. The owner is never limited.
    pub(crate) fn allow(&self, principal: &Principal) -> bool {
        if principal.has_role("owner") {
            return true;
        }
        let rate = if principal.id.as_str().starts_with(GUEST_PREFIX) {
            GUEST
        } else {
            PERSON
        };
        let now = Instant::now();
        let mut buckets = self.buckets.lock().unwrap_or_else(PoisonError::into_inner);
        // A full bucket is the same as none, so the map holds only active senders.
        buckets.retain(|_, bucket| {
            bucket.refill(now);
            bucket.tokens < bucket.rate.burst
        });
        let bucket = buckets
            .entry(principal.id.clone())
            .or_insert_with(|| Bucket {
                rate,
                tokens: rate.burst,
                at: now,
            });
        if bucket.tokens < 1.0 {
            return false;
        }
        bucket.tokens -= 1.0;
        true
    }
}
