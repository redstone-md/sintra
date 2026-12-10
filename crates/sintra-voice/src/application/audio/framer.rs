//! Cuts a sample stream into fixed-size frames.

/// Collects samples and hands out whole frames; the remainder waits for the
/// next push, so frame boundaries do not depend on how input was chunked.
#[derive(Debug, Clone)]
pub struct Framer {
    size: usize,
    pending: Vec<i16>,
}

impl Framer {
    /// A framer for frames of `size` samples.
    pub fn new(size: usize) -> Self {
        Self {
            size: size.max(1),
            pending: Vec::with_capacity(size * 2),
        }
    }

    /// Adds samples and returns every frame they complete.
    pub fn push(&mut self, samples: &[i16]) -> Vec<Vec<i16>> {
        self.pending.extend_from_slice(samples);
        let whole = self.pending.len() / self.size * self.size;
        let frames = self.pending[..whole]
            .chunks(self.size)
            .map(<[i16]>::to_vec)
            .collect();
        self.pending.drain(..whole);
        frames
    }

    /// Samples waiting for a full frame.
    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// Drops the remainder, for example when a speaker falls silent.
    pub fn clear(&mut self) {
        self.pending.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::Framer;

    #[test]
    fn frames_do_not_depend_on_chunking() {
        let mut framer = Framer::new(320);
        assert!(framer.push(&[1; 300]).is_empty());
        let frames = framer.push(&[2; 400]);
        assert_eq!(frames.len(), 2);
        assert!(frames.iter().all(|f| f.len() == 320));
        assert_eq!(frames[0][299], 1);
        assert_eq!(frames[0][300], 2);
        assert_eq!(framer.pending(), 60);
    }
}
