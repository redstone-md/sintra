//! The `getUpdates` offset, kept across restarts of the adapter.

use std::sync::atomic::AtomicI32;
use std::sync::{Arc, Mutex};

/// A bot id and the next update id to ask it for.
type BotOffset = (String, Arc<AtomicI32>);

/// Next update id to ask for, per bot. A restarted poller resumes from it,
/// so updates it handled but never confirmed to Telegram are not answered twice.
#[derive(Debug, Default, Clone)]
pub(crate) struct UpdateOffsets {
    // Only one bot runs at a time; update ids of another bot mean nothing.
    current: Arc<Mutex<Option<BotOffset>>>,
}

impl UpdateOffsets {
    /// The offset of the bot with id `bot`; starts at 0 when the bot changed.
    pub(crate) fn for_bot(&self, bot: &str) -> Arc<AtomicI32> {
        let mut current = self.current.lock().unwrap_or_else(|p| p.into_inner());
        match &*current {
            Some((id, offset)) if id == bot => offset.clone(),
            _ => {
                let offset = Arc::new(AtomicI32::new(0));
                *current = Some((bot.to_owned(), offset.clone()));
                offset
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::UpdateOffsets;
    use std::sync::atomic::Ordering;

    #[test]
    fn a_restarted_bot_resumes_and_another_bot_starts_over() {
        let offsets = UpdateOffsets::default();
        offsets.for_bot("1").store(42, Ordering::SeqCst);
        assert_eq!(offsets.for_bot("1").load(Ordering::SeqCst), 42);
        assert_eq!(offsets.for_bot("2").load(Ordering::SeqCst), 0);
        assert_eq!(offsets.for_bot("1").load(Ordering::SeqCst), 0);
    }
}
