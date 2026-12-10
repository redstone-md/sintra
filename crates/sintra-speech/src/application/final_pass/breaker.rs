//! Keeps a failing final recognizer out of the path for a while, so every
//! utterance does not wait for its timeout and a rate limit is not hammered.

use crate::domain::final_recognizer::FinalFailure;
use backon::{BackoffBuilder, ExponentialBuilder};
use std::time::{Duration, Instant};

/// Failures in a row that open the breaker; one timeout alone may be a
/// slow request, two are a slow service.
const FAILURES_TO_OPEN: u32 = 2;
/// Pause after a refused key: it will not start working by itself.
const REFUSED_PAUSE: Duration = Duration::from_secs(600);
/// First pause; doubles while the service keeps failing.
const MIN_PAUSE: Duration = Duration::from_secs(15);
/// Longest pause between attempts.
const MAX_PAUSE: Duration = Duration::from_secs(600);

/// Closed: calls go through. Open until a time: calls are skipped. After the
/// pause one call goes through; its failure opens the breaker for longer.
#[derive(Debug, Default)]
pub struct Breaker {
    failures: u32,
    openings: u32,
    open_until: Option<Instant>,
}

impl Breaker {
    /// Whether to call the recognizer now.
    pub fn allows(&self, now: Instant) -> bool {
        self.open_until.is_none_or(|until| now >= until)
    }

    /// A call succeeded: close and forget the failures.
    pub fn succeeded(&mut self) {
        *self = Self::default();
    }

    /// A call failed. Returns the pause when this failure opened the breaker.
    pub fn failed(&mut self, failure: &FinalFailure, now: Instant) -> Option<Duration> {
        self.failures += 1;
        let pause = match failure {
            FinalFailure::Refused(_) => REFUSED_PAUSE,
            FinalFailure::RateLimited(_) => self.next_pause(),
            FinalFailure::Timeout | FinalFailure::Unavailable(_)
                if self.failures >= FAILURES_TO_OPEN =>
            {
                self.next_pause()
            }
            FinalFailure::Timeout | FinalFailure::Unavailable(_) => return None,
        };
        self.open_until = Some(now + pause);
        Some(pause)
    }

    fn next_pause(&mut self) -> Duration {
        let mut pauses = ExponentialBuilder::new()
            .with_min_delay(MIN_PAUSE)
            .with_max_delay(MAX_PAUSE)
            .with_factor(2.0)
            .without_max_times()
            .build();
        let pause = pauses
            .nth(self.openings.min(16) as usize)
            .unwrap_or(MAX_PAUSE);
        self.openings += 1;
        pause
    }
}

#[cfg(test)]
mod tests {
    use super::{Breaker, MIN_PAUSE};
    use crate::domain::final_recognizer::FinalFailure;
    use std::time::{Duration, Instant};

    #[test]
    fn two_timeouts_open_it_with_a_growing_pause_and_a_success_closes_it() {
        let now = Instant::now();
        let mut breaker = Breaker::default();
        assert_eq!(breaker.failed(&FinalFailure::Timeout, now), None);
        assert!(breaker.allows(now));
        assert_eq!(breaker.failed(&FinalFailure::Timeout, now), Some(MIN_PAUSE));
        assert!(!breaker.allows(now + Duration::from_secs(1)));
        let later = now + MIN_PAUSE;
        assert!(breaker.allows(later), "one try after the pause");
        assert_eq!(
            breaker.failed(&FinalFailure::Timeout, later),
            Some(MIN_PAUSE * 2)
        );
        breaker.succeeded();
        assert!(breaker.allows(later));
    }
}
