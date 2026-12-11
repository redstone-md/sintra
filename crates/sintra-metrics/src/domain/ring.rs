//! A fixed ring of time slots: memory stays the same however long Sintra
//! runs, and a slot is reused once its time falls out of the window.

/// What a ring slot holds: something that starts empty and can absorb
/// another slot of the same kind.
pub trait Slot: Default {
    /// Adds `other` into this slot.
    fn merge(&mut self, other: &Self);
}

/// Slots of `step` seconds; the newest slot number is `head`.
#[derive(Debug)]
pub struct Ring<S> {
    step: u64,
    slots: Vec<S>,
    head: Option<u64>,
}

impl<S: Slot> Ring<S> {
    /// A ring of `len` slots of `step` seconds each.
    pub fn new(step: u64, len: usize) -> Self {
        Self {
            step: step.max(1),
            slots: (0..len.max(1)).map(|_| S::default()).collect(),
            head: None,
        }
    }

    /// Seconds per slot.
    pub fn step(&self) -> u64 {
        self.step
    }

    /// Seconds the ring covers.
    pub fn span(&self) -> u64 {
        self.step * self.slots.len() as u64
    }

    /// The slot for unix second `t`, clearing the slots skipped since the
    /// last write; `None` when `t` is older than the ring holds.
    pub fn slot_mut(&mut self, t: u64) -> Option<&mut S> {
        let n = t / self.step;
        let len = self.slots.len() as u64;
        match self.head {
            Some(head) if n <= head => {
                if head - n >= len {
                    return None;
                }
            }
            Some(head) => {
                for k in 0..(n - head).min(len) {
                    self.slots[((n - k) % len) as usize] = S::default();
                }
                self.head = Some(n);
            }
            None => self.head = Some(n),
        }
        Some(&mut self.slots[(n % len) as usize])
    }

    /// The slot numbered `n`, if the ring still holds it.
    fn get(&self, n: u64) -> Option<&S> {
        let head = self.head?;
        let len = self.slots.len() as u64;
        (n <= head && head - n < len).then(|| &self.slots[(n % len) as usize])
    }

    /// `count` buckets of `bucket` seconds (a multiple of the step) ending
    /// with the one that holds `now`, oldest first, each with the merge of
    /// its slots. Empty buckets are included, so charts show gaps.
    pub fn buckets(&self, now: u64, bucket: u64, count: u64) -> Vec<(u64, S)> {
        let bucket = bucket.max(self.step) / self.step * self.step;
        let last = now - now % bucket;
        let first = last.saturating_sub(bucket * count.saturating_sub(1));
        (0..count)
            .map(|i| first + i * bucket)
            .filter(|start| *start <= last)
            .map(|start| {
                let mut merged = S::default();
                for n in start / self.step..(start + bucket) / self.step {
                    if let Some(slot) = self.get(n) {
                        merged.merge(slot);
                    }
                }
                (start, merged)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{Ring, Slot};

    #[derive(Default, Debug, PartialEq)]
    struct Sum(u64);

    impl Slot for Sum {
        fn merge(&mut self, other: &Self) {
            self.0 += other.0;
        }
    }

    #[test]
    fn old_slots_are_cleared_and_buckets_merge_slots() {
        let mut ring: Ring<Sum> = Ring::new(10, 6);
        for t in [1000, 1005, 1010, 1030] {
            ring.slot_mut(t).unwrap().0 += 1;
        }
        let buckets: Vec<u64> = ring
            .buckets(1030, 10, 4)
            .into_iter()
            .map(|b| b.1.0)
            .collect();
        assert_eq!(buckets, vec![2, 1, 0, 1]);
        let pairs: Vec<u64> = ring
            .buckets(1030, 20, 2)
            .into_iter()
            .map(|b| b.1.0)
            .collect();
        assert_eq!(pairs, vec![3, 1]);
        // A minute later the ring has wrapped: only the newest write is left.
        ring.slot_mut(1090).unwrap().0 += 5;
        let total: u64 = ring.buckets(1090, 10, 6).iter().map(|b| b.1.0).sum();
        assert_eq!(total, 5);
        assert!(ring.slot_mut(1000).is_none(), "too old for the ring");
    }
}
