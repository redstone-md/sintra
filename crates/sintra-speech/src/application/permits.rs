//! A counting semaphore for blocking threads.
//!
//! Each recognition stream runs on its own blocking thread. On a Pi 4 more
//! parallel ONNX runs than cores only add cache thrashing, so decode calls take
//! a permit; a stream that has to wait keeps its audio in its queue and catches
//! up when a permit frees.

use std::sync::{Condvar, Mutex, PoisonError};

/// Limits how many closures run at once.
#[derive(Debug)]
pub struct Permits {
    free: Mutex<usize>,
    freed: Condvar,
}

impl Permits {
    /// Allows `count` concurrent runs (at least one).
    pub fn new(count: usize) -> Self {
        Self {
            free: Mutex::new(count.max(1)),
            freed: Condvar::new(),
        }
    }

    /// Runs `work` once a permit is free, blocking the thread until then.
    pub fn run<T>(&self, work: impl FnOnce() -> T) -> T {
        {
            let mut free = self.free.lock().unwrap_or_else(PoisonError::into_inner);
            while *free == 0 {
                free = self
                    .freed
                    .wait(free)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            *free -= 1;
        }
        // Give the permit back even if `work` panics, so other streams go on.
        struct Release<'a>(&'a Permits);
        impl Drop for Release<'_> {
            fn drop(&mut self) {
                *self.0.free.lock().unwrap_or_else(PoisonError::into_inner) += 1;
                self.0.freed.notify_one();
            }
        }
        let _release = Release(self);
        work()
    }
}

#[cfg(test)]
mod tests {
    use super::Permits;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn no_more_than_the_permits_run_at_once() {
        let permits = Arc::new(Permits::new(2));
        let running = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let threads: Vec<_> = (0..6)
            .map(|_| {
                let (p, r, k) = (permits.clone(), running.clone(), peak.clone());
                std::thread::spawn(move || {
                    p.run(|| {
                        let now = r.fetch_add(1, Ordering::SeqCst) + 1;
                        k.fetch_max(now, Ordering::SeqCst);
                        std::thread::sleep(std::time::Duration::from_millis(10));
                        r.fetch_sub(1, Ordering::SeqCst);
                    })
                })
            })
            .collect();
        threads.into_iter().for_each(|t| t.join().unwrap());
        assert_eq!(peak.load(Ordering::SeqCst), 2);
    }
}
